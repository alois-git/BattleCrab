//! Packet handlers: the setup gates, set_seed/set_crop writes and the
//! buy-seed / procure-crop trades.

use super::persist::store_manor;
use super::{reference_price, reject_under_maintenance};
use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::helpers::send_sm_to_client;
use crate::game_loop::helpers::send_to_client;
/// Java `RequestSetSeed`/`RequestSetCrop`'s shared owner gate. Returns the
/// player object id when: the manor is in its **modifiable** period, the
/// player's clan owns castle `manor_id`, they hold `CS_MANOR_ADMIN`, and they
/// are in range of the chamberlain (last folk NPC). Otherwise sends
/// `ActionFailed` and returns `None`, mirroring Java's early-outs.
use crate::game_loop::npc::npc_template;
use crate::model::Player;
use crate::model::clan::CS_MANOR_ADMIN;
use crate::model::components::player::LastFolkNpc;
use crate::model::inventory::Inventory;
use crate::model::manor::CropProcure;
use crate::model::manor::SeedProduction;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use commons::network::PacketReader;

fn manor_setup_gate(world: &mut World, client_id: u32, manor_id: i32) -> Option<i32> {
    let player_oid = match world.clients.get(&client_id) {
        Some(crate::session::ClientSession::InGame(s)) => s.player_object_id(),
        _ => return None,
    };
    let ok = world.manor.is_modifiable_period() && {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return fail(world, client_id);
        };
        let owns = p.clan_id != 0
            && world.clans.get(&p.clan_id).is_some_and(|c| {
                c.castle_id == manor_id && c.has_privilege(player_oid, p.clan_privs, CS_MANOR_ADMIN)
            });
        // The last folk NPC (the chamberlain) must be in interaction range.
        let in_range = world
            .objects
            .get_component::<LastFolkNpc>(&player_oid)
            .is_some_and(|&LastFolkNpc(npc)| {
                crate::game_loop::combat::target::can_interact(world, player_oid, npc)
            });
        owns && in_range
    };
    if ok {
        Some(player_oid)
    } else {
        fail(world, client_id)
    }
}

/// Send `ActionFailed` and yield `None` (the gate's rejection path).
fn fail(world: &World, client_id: u32) -> Option<i32> {
    send_action_failed(world, client_id);
    None
}

/// The `(manorId, count)` header every batched manor packet opens with, with
/// Java's `if ((count < 1) || (count > MAX) || ((count * BATCH) != available))`
/// sanity check folded in: a count that doesn't match the bytes actually on the
/// wire is a hand-built packet, and reading it would either truncate the batch
/// or spin allocating 2³¹ empty lines.
fn read_batch_header(r: &mut PacketReader, batch: usize) -> Option<(i32, i32)> {
    /// Java `Config.ALT_MANOR_MAX_ITEMS` / the client's own list cap.
    const MAX_LINES: i32 = 1000;

    let (manor_id, count) = (r.read_i32()?, r.read_i32()?);
    (count > 0 && count <= MAX_LINES && r.remaining() == count as usize * batch)
        .then_some((manor_id, count))
}

/// Port of `clientpackets/RequestSetSeed` — the owner submits the next-period
/// seed setup. Reads `manorId, count, [seedId, sales, price]*` (CT_0: all
/// `int`); keeps only the castle's own seeds within their limit/price band;
/// replaces the castle's next-period seed production. Lines with 0 are left out,
/// so a list of zeros clears the plan.
pub(crate) fn handle_request_set_seed(world: &mut World, client_id: u32, body: &[u8]) {
    const BATCH: usize = 4 + 4 + 4; // seedId + sales + price
    let mut r = PacketReader::new(body);
    let Some((manor_id, count)) = read_batch_header(&mut r, BATCH) else {
        return;
    };
    let mut items = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (Some(item_id), Some(sales), Some(price)) = (r.read_i32(), r.read_i32(), r.read_i32())
        else {
            return;
        };
        if item_id < 1 || sales < 0 || price < 0 {
            return;
        }
        if sales > 0 {
            items.push((item_id, i64::from(sales), i64::from(price)));
        }
    }
    let Some(_player) = manor_setup_gate(world, client_id, manor_id) else {
        return;
    };
    // Filter to known seeds within the setup limit/price band.
    let rate = world.cfg.rates.rate_drop_manor;
    let list: Vec<SeedProduction> = items
        .into_iter()
        .filter_map(|(seed_id, sales, price)| {
            let seed = world.data.manor.seed(manor_id, seed_id)?;
            let ref_price = reference_price(world, seed_id);
            let min = (ref_price as f64 * 0.6) as i64;
            let max = ref_price as i64 * 10;
            (sales <= (seed.limit_seeds * rate) as i64 && price >= min && price <= max).then_some(
                SeedProduction {
                    seed_id,
                    amount: sales,
                    price,
                    start_amount: sales,
                },
            )
        })
        .collect();
    world.manor.set_next_seed_production(manor_id, list);
    store_manor(world, manor_id);
}

/// Port of `clientpackets/RequestSetCrop` — the owner submits the next-period
/// crop setup. Like [`handle_request_set_seed`] plus a per-line reward-type
/// byte; keeps only crops the castle farms, within their limit/price band.
pub(crate) fn handle_request_set_crop(world: &mut World, client_id: u32, body: &[u8]) {
    const BATCH: usize = 4 + 4 + 4 + 1; // cropId + sales + price + type
    let mut r = PacketReader::new(body);
    let Some((manor_id, count)) = read_batch_header(&mut r, BATCH) else {
        return;
    };
    let mut items = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (Some(item_id), Some(sales), Some(price), Some(reward_type)) =
            (r.read_i32(), r.read_i32(), r.read_i32(), r.read_u8())
        else {
            return;
        };
        if item_id < 1 || sales < 0 || price < 0 {
            return;
        }
        if sales > 0 {
            items.push((
                item_id,
                i64::from(sales),
                i64::from(price),
                reward_type as i32,
            ));
        }
    }
    let Some(_player) = manor_setup_gate(world, client_id, manor_id) else {
        return;
    };
    let rate = world.cfg.rates.rate_drop_manor;
    let list: Vec<CropProcure> = items
        .into_iter()
        .filter_map(|(crop_id, sales, price, reward_type)| {
            // Java `getSeedByCrop(cropId, castleId)` — the crop must be one this
            // castle actually farms.
            let seed = world
                .data
                .manor
                .seeds_for_castle(manor_id)
                .iter()
                .find(|s| s.crop_id == crop_id)?;
            let ref_price = reference_price(world, crop_id);
            let min = (ref_price as f64 * 0.6) as i64;
            let max = ref_price as i64 * 10;
            (sales <= (seed.limit_crops * rate) as i64 && price >= min && price <= max).then_some(
                CropProcure {
                    crop_id,
                    amount: sales,
                    price,
                    start_amount: sales,
                    reward_type,
                },
            )
        })
        .collect();
    world.manor.set_next_crop_procure(manor_id, list);
    store_manor(world, manor_id);
}

/// CT_0 `Inventory.MAX_ADENA` (`MaxAdena` default 2 000 000 000 — Interlude
/// adena amounts are `int` on the wire).
const MAX_ADENA: i64 = 2_000_000_000;

/// The Manor Manager's `manor_id` NPC parameter, if the player's last folk NPC
/// is a Merchant in interaction range whose `manor_id` matches (Java's
/// `manager instanceof Merchant && canInteract && getParameters().getInt(...)`).
fn manor_manager_castle(world: &World, player_oid: i32) -> Option<i32> {
    let &LastFolkNpc(npc) = world.objects.get_component::<LastFolkNpc>(&player_oid)?;
    if !crate::game_loop::commerce::shop::is_merchant(world, npc)
        || !crate::game_loop::combat::target::can_interact(world, player_oid, npc)
    {
        return None;
    }
    let castle = npc_template(world, npc).map(|t| t.ai_param_i32("manor_id", -1))?;
    (castle >= 0).then_some(castle)
}

/// Port of `clientpackets/RequestBuySeed` — a player buys seeds from a Manor
/// Manager's current-period production. Reads `manorId, count, [seedId, cnt]*`
/// (CT_0: all `int`); validates the seeds (price/stock/adena) against
/// `ManorState`, takes the adena and decrements the manor's stock, and hands
/// over the seeds.
pub(crate) fn handle_request_buy_seed(world: &mut World, client_id: u32, body: &[u8]) {
    const BATCH: usize = 4 + 4; // itemId + count
    let mut r = PacketReader::new(body);
    let Some((manor_id, count)) = read_batch_header(&mut r, BATCH) else {
        return;
    };
    let mut items = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (Some(item_id), Some(cnt)) = (r.read_i32(), r.read_i32()) else {
            return;
        };
        if cnt < 1 || item_id < 1 {
            return;
        }
        items.push((item_id, i64::from(cnt)));
    }

    let player_oid = match world.clients.get(&client_id) {
        Some(crate::session::ClientSession::InGame(s)) => s.player_object_id(),
        _ => return,
    };
    if reject_under_maintenance(world, client_id) {
        send_action_failed(world, client_id);
        return;
    }
    // The castle exists, and the last folk NPC is its Manor Manager in range.
    if !world.data.manor.manor_castle_ids().contains(&manor_id)
        || manor_manager_castle(world, player_oid) != Some(manor_id)
    {
        send_action_failed(world, client_id);
        return;
    }

    // Validate every line against the live production, summing the price —
    // and, as Java does in the same loop, the weight and slots the purchase
    // would add.
    let mut total_price = 0i64;
    let mut total_weight = 0i64;
    let mut slots = 0i64;
    for &(item_id, cnt) in &items {
        let ok = world
            .manor
            .seed_product(manor_id, item_id, false)
            .is_some_and(|sp| sp.price > 0 && sp.amount >= cnt && MAX_ADENA / cnt >= sp.price);
        if !ok {
            send_action_failed(world, client_id);
            return;
        }
        let price = world
            .manor
            .seed_product(manor_id, item_id, false)
            .map_or(0, |sp| sp.price);
        total_price += price * cnt;
        if total_price > MAX_ADENA {
            crate::game_loop::moderation::punishment::illegal_action(
                world,
                player_oid,
                &format!(
                    "Player {player_oid} tried to purchase over {MAX_ADENA} adena worth of goods."
                ),
            );
            return;
        }
        total_weight += cnt
            * world
                .data
                .item_data
                .get(item_id)
                .map_or(0, |tpl| i64::from(tpl.weight));
        slots += crate::game_loop::stats::weight::slots_needed(world, player_oid, item_id, cnt);
    }

    // Java's order is weight, then slots, then adena — and it matters: an
    // overloaded player with no money is told about the weight, not the money.
    if !crate::game_loop::stats::weight::validate_weight(world, player_oid, total_weight) {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT, &[]),
        );
        return;
    }
    if !crate::game_loop::stats::weight::validate_capacity(world, player_oid, slots) {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(sm_ids::YOUR_INVENTORY_IS_FULL, &[]),
        );
        return;
    }

    let adena = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&player_oid)
        .map_or(0, |i| i.adena());
    if adena < total_price {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]),
        );
        return;
    }
    if total_price > 0
        && !inventory::take_items(world, client_id, player_oid, ADENA_ID, total_price)
    {
        return;
    }

    // Deliver: decrement each seed's stock and add it to the buyer.
    let mut added: Vec<crate::model::inventory::ItemChange> = Vec::new();
    for &(item_id, cnt) in &items {
        // A concurrent overdraw can't happen on the single game thread, but the
        // `decrease_amount` guard mirrors Java's per-line refund-on-failure.
        if world.manor.decrease_seed_amount(manor_id, item_id, cnt)
            && let Some(changes) =
                inventory::add_inventory_item_changes(world, player_oid, item_id, cnt)
        {
            added.extend(changes);
        }
    }
    crate::game_loop::siege::treasury::earn_seed_income(world, manor_id, total_price);
    store_manor(world, manor_id);
    inventory::send_inventory_update(world, player_oid, added);
    if total_price > 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_ADENA_DISAPPEARED,
            &[SmParam::Long(total_price)],
        );
    }
}

/// One line of `RequestProcureCropList`.
struct CropSale {
    crop_object_id: i32,
    crop_id: i32,
    /// The castle that buys the crops.
    castle_id: i32,
    count: i64,
}

/// What a player gets for a [`CropSale`].
struct CropReward {
    item_id: i32,
    count: i64,
    /// The value of the crops in adena.
    crops_price: i64,
}

fn read_crop_sales(body: &[u8]) -> Option<Vec<CropSale>> {
    const LINE_BYTES: usize = 4 * 4;
    const MAX_LINES: i32 = 1000;
    let mut r = PacketReader::new(body);
    let count = r.read_i32()?;
    if count <= 0 || count > MAX_LINES || r.remaining() != count as usize * LINE_BYTES {
        return None;
    }
    (0..count)
        .map(|_| {
            let sale = CropSale {
                crop_object_id: r.read_i32()?,
                crop_id: r.read_i32()?,
                castle_id: r.read_i32()?,
                count: i64::from(r.read_i32()?),
            };
            let is_valid = sale.crop_object_id > 0
                && sale.crop_id > 0
                && sale.castle_id >= 0
                && sale.count >= 0;
            is_valid.then_some(sale)
        })
        .collect()
}

/// A player sells crops to a Manor Manager and gets the material that the castle
/// offers for them. A castle other than the manager's own takes a fee of 5 %.
pub(crate) fn handle_request_procure_crop_list(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(sales) = read_crop_sales(body) else {
        return;
    };
    let Some(player_oid) = world.player_oid(client_id) else {
        return;
    };
    if reject_under_maintenance(world, client_id) {
        send_action_failed(world, client_id);
        return;
    }
    let Some(managers_castle_id) = manor_manager_castle(world, player_oid) else {
        send_action_failed(world, client_id);
        return;
    };
    if !sales
        .iter()
        .all(|sale| can_be_sold(world, player_oid, sale))
    {
        send_action_failed(world, client_id);
        return;
    }
    let sales: Vec<(CropSale, CropReward)> = sales
        .into_iter()
        .filter(|sale| sale.count > 0)
        .filter_map(|sale| roll_crop_reward(world, &sale).map(|reward| (sale, reward)))
        .collect();
    let rewards: Vec<&CropReward> = sales.iter().map(|(_, reward)| reward).collect();
    if let Err(message_id) = has_room_for_rewards(world, player_oid, &rewards) {
        send_sm_to_client(world, client_id, message_id, &[]);
        return;
    }
    for (sale, reward) in &sales {
        sell_crops(
            world,
            client_id,
            player_oid,
            managers_castle_id,
            sale,
            reward,
        );
    }
}

fn can_be_sold(world: &World, player_oid: i32, sale: &CropSale) -> bool {
    let has_crops = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|i| i.item_by_object_id(sale.crop_object_id))
        .is_some_and(|(id, held)| id == sale.crop_id && held >= sale.count);
    let castle_buys = world
        .manor
        .crop_procure_for(sale.castle_id, sale.crop_id, false)
        .is_some_and(|procure| procure.amount >= sale.count);
    has_crops && castle_buys
}

/// The crops are seldom worth a whole number of rewards. The rest is the chance
/// for one more: crops worth 250 adena give 2 rewards of 100 adena each, and a
/// third one half of the time.
fn roll_crop_reward(world: &mut World, sale: &CropSale) -> Option<CropReward> {
    let procure = world
        .manor
        .crop_procure_for(sale.castle_id, sale.crop_id, false)?;
    let crops_price = sale.count * procure.price;
    let item_id = world
        .data
        .manor
        .seed_by_crop(sale.crop_id)?
        .reward(procure.reward_type);
    let reward_price = reference_price(world, item_id);
    if reward_price == 0 {
        return None;
    }
    let rest = crops_price % i64::from(reward_price);
    let has_one_more = i64::from(world.roll(reward_price)) < rest;
    Some(CropReward {
        item_id,
        count: crops_price / i64::from(reward_price) + i64::from(has_one_more),
        crops_price,
    })
}

fn has_room_for_rewards(
    world: &World,
    player_oid: i32,
    rewards: &[&CropReward],
) -> Result<(), i16> {
    use crate::game_loop::stats::weight;
    let mut count_by_item = std::collections::HashMap::<i32, i64>::new();
    for reward in rewards {
        *count_by_item.entry(reward.item_id).or_default() += reward.count;
    }
    count_by_item.retain(|_, count| *count > 0);
    let total_weight = count_by_item
        .iter()
        .map(|(&item_id, count)| {
            let template = world.data.item_data.get(item_id);
            count * template.map_or(0, |t| i64::from(t.weight))
        })
        .sum();
    if !weight::validate_weight(world, player_oid, total_weight) {
        return Err(sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT);
    }
    let slots = count_by_item
        .iter()
        .map(|(&item_id, &count)| weight::slots_needed(world, player_oid, item_id, count))
        .sum();
    if !weight::validate_capacity(world, player_oid, slots) {
        return Err(sm_ids::YOUR_INVENTORY_IS_FULL);
    }
    Ok(())
}

fn sell_crops(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    managers_castle_id: i32,
    sale: &CropSale,
    reward: &CropReward,
) {
    // The same crops can be in the packet twice.
    if !can_be_sold(world, player_oid, sale) {
        return;
    }
    let crop_and_count = [SmParam::ItemName(sale.crop_id), SmParam::Long(sale.count)];
    let fee = if managers_castle_id == sale.castle_id {
        0
    } else {
        reward.crops_price / 20
    };
    if fee > inventory::adena(world, player_oid) {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::FAILED_IN_TRADING_S2_OF_CROP_S1,
            &crop_and_count,
        );
        send_sm_to_client(world, client_id, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]);
        return;
    }
    let Some(taken_crops) =
        inventory::remove_inventory_item_change(world, player_oid, sale.crop_object_id, sale.count)
    else {
        return;
    };
    world
        .manor
        .decrease_crop_amount(sale.castle_id, sale.crop_id, sale.count);
    store_manor(world, sale.castle_id);
    inventory::send_inventory_update(world, player_oid, vec![taken_crops]);
    if fee > 0 {
        inventory::take_items(world, client_id, player_oid, ADENA_ID, fee);
    }
    if reward.count > 0 {
        inventory::give_item_with_earned_message(
            world,
            client_id,
            player_oid,
            reward.item_id,
            reward.count,
        );
    }
    send_sm_to_client(
        world,
        client_id,
        sm_ids::TRADED_S2_OF_CROP_S1,
        &crop_and_count,
    );
    if fee > 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_ADENA_HAS_BEEN_WITHDRAWN_TO_PAY_FOR_PURCHASING_FEES,
            &[SmParam::Long(fee)],
        );
    }
}
