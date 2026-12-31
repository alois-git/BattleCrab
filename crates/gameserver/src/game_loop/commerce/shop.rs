//! Shops of merchants: buying, selling and trying on items. It also counts the items of
//! which a shop only has a few, and fills them up again after a while. The lists themselves
//! are in [`crate::data::buy_list_data`].

use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::npc::npc_template;
use tracing::warn;

use crate::data::buy_list_data::Product;
use crate::data::item_data::ADENA_ID;
use crate::data::merchant_price_config::price_with_tax;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::helpers::send_message;
use crate::model::inventory::Inventory;
use crate::network::client_packets as cp;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::network::trade;
use crate::scheduler::ScheduledTask;
use crate::world::World;

use crate::game_loop::combat::target;
use crate::game_loop::helpers::send_sm_and_action_failed;
use crate::game_loop::moderation::punishment::illegal_action;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::siege::treasury::{MerchantTax, merchant_tax, pay_castle_of_npc};
use crate::game_loop::stats::weight::{validate_capacity, validate_weight};

/// The most adena a player can have.
const MAX_ADENA: i64 = 2_000_000_000;

/// What is left of an item that a shop only has a few of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductStock {
    pub count: i64,
    /// When the shop gets the item again, in milliseconds since 1970. 0 means it is not
    /// waiting.
    pub next_restock_time: i64,
}

/// How many the shop still has. An item without an entry was never sold, so all are there.
pub(crate) fn stock_left(world: &World, list_id: i32, product: &Product) -> i64 {
    if !product.has_limited_stock() {
        // The client shows no number for 0, which means that there is no limit.
        return 0;
    }
    world
        .buy_list_stock
        .get(&(list_id, product.item_id))
        .map_or(product.max_count, |s| s.count.max(0))
}

/// Takes items from the shop's stock. The first sale starts the time until the shop is
/// filled up again. Returns false if there were not enough.
fn decrease_count(world: &mut World, list_id: i32, product: &Product, value: i64) -> bool {
    let key = (list_id, product.item_id);
    let mut stock = world
        .buy_list_stock
        .get(&key)
        .copied()
        .unwrap_or(ProductStock {
            count: product.max_count,
            next_restock_time: 0,
        });
    // The time starts at the first sale and is not extended by later ones.
    if stock.next_restock_time == 0 {
        stock.next_restock_time = world.now_millis() + product.restock_delay_ms;
        world.scheduler.schedule(
            world.tick + restock_ticks(product.restock_delay_ms),
            ScheduledTask::BuyListRestock {
                list_id,
                item_id: product.item_id,
            },
        );
    }
    stock.count -= value;
    let ok = stock.count >= 0;
    world.buy_list_stock.insert(key, stock);
    save_stock(world, list_id, product.item_id, stock);
    ok
}

/// The shop has all of the item again.
pub(crate) fn handle_restock(world: &mut World, list_id: i32, item_id: i32) {
    let Some(product) = world
        .data
        .buy_lists
        .get(list_id)
        .and_then(|l| l.product(item_id))
    else {
        return;
    };
    let max_count = product.max_count;
    world.buy_list_stock.remove(&(list_id, item_id));
    save_stock(
        world,
        list_id,
        item_id,
        ProductStock {
            count: max_count,
            next_restock_time: 0,
        },
    );
}

/// Continues the waiting time after a restart, or fills up the shop at once if it is over.
pub(crate) fn restart_restock_task(world: &mut World, list_id: i32, item_id: i32, deadline: i64) {
    let remaining = deadline - world.now_millis();
    if remaining > 0 {
        world.scheduler.schedule(
            world.tick + restock_ticks(remaining),
            ScheduledTask::BuyListRestock { list_id, item_id },
        );
    } else {
        handle_restock(world, list_id, item_id);
    }
}

fn restock_ticks(delay_ms: i64) -> u64 {
    (delay_ms.max(0) as u64 * crate::game_loop::time::TICKS_PER_SECOND).div_ceil(1000)
}

fn save_stock(world: &mut World, list_id: i32, item_id: i32, stock: ProductStock) {
    let _ = world.db.send(crate::db::DbCommand::SaveBuyListStock {
        list_id,
        item_id,
        count: stock.count.max(0),
        next_restock_time: stock.next_restock_time,
    });
}

/// Whether the NPC runs a shop. Fishermen do too.
pub(crate) fn is_merchant(world: &World, npc_object_id: i32) -> bool {
    npc_template(world, npc_object_id).is_some_and(|t| {
        matches!(
            t.type_name.as_str(),
            "Merchant" | "Fisherman" | "ClanHallManager"
        )
    })
}

/// The merchant the player has selected, if it is near enough. The shop packets rely on
/// this and not on their own data, so nobody can buy from far away.
fn targeted_merchant(world: &World, player: i32) -> Option<i32> {
    target::current(world, player)
        .filter(|&t| is_merchant(world, t) && target::can_interact(world, player, t))
}

/// Opens the window to buy from a list. The caller has checked the NPC and the distance.
pub(crate) fn show_buy_window(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    list_id: i32,
) {
    let npc_id = npc_id_of(world, npc_oid).unwrap_or(0);
    let Some(list) = world.data.buy_lists.get(list_id) else {
        warn!("Shop: buylist {list_id} not found.");
        send_action_failed(world, client_id);
        return;
    };
    if !list.is_npc_allowed(npc_id) {
        warn!("Shop: npc {npc_id} not allowed in buylist {list_id}.");
        send_action_failed(world, client_id);
        return;
    }
    let tax_percent = merchant_tax(world, npc_oid).total_percent();
    let packet = trade::buy_list(
        list,
        inventory::adena(world, player),
        &world.data,
        tax_percent,
        world.cfg.rates.rate_siege_guards_price,
        |p| stock_left(world, list_id, p),
    );
    inventory::block_inventory(world, player);
    helpers::send_to_client(world, client_id, packet);
    send_action_failed(world, client_id);
}

pub(crate) fn show_sell_window(world: &mut World, client_id: u32, player: i32) {
    let collar = crate::game_loop::servitor::active_pet_collar(world, player);
    if let Some(inv) = world.objects.get_component::<Inventory>(&player) {
        let packet = trade::sell_list(inv, &world.data, collar);
        helpers::send_to_client(world, client_id, packet);
    }
    send_action_failed(world, client_id);
}

/// Opens the window to try on items of a list, limited to the grades the player can wear.
pub(crate) fn show_wear_window(world: &mut World, client_id: u32, player: i32, list_id: i32) {
    if !world.cfg.general.allow_wear {
        return;
    }
    let Some(list) = world.data.buy_lists.get(list_id) else {
        warn!("Shop: buylist {list_id} not found.");
        send_action_failed(world, client_id);
        return;
    };
    // The highest grade that the player can use.
    let expertise = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&player)
        .and_then(|s| s.0.get(&239).copied())
        .unwrap_or(0)
        .max(0);
    let packet = trade::shop_preview_list(
        list,
        inventory::adena(world, player),
        expertise,
        &world.data,
        world.cfg.general.wear_price,
    );
    inventory::block_inventory(world, player);
    helpers::send_to_client(world, client_id, packet);
}

/// Ends every purchase and sale: sends the new weight, the item list and the message.
fn send_transaction_complete(world: &World, client_id: u32, player: i32) {
    if let Some(load) = inventory::load_status_update(world, player) {
        helpers::send_to_client(world, client_id, load);
    }
    if let Some(inv) = world.objects.get_component::<Inventory>(&player) {
        helpers::send_to_client(
            world,
            client_id,
            crate::network::enter_world::item_list(inv, &world.data, true),
        );
    }
    helpers::send_sm_bare_to_client(world, client_id, sm_ids::THE_TRANSACTION_IS_COMPLETE);
}

/// Sells the lines of the buy window to the player. Nothing is taken or given
/// unless every line is valid, fits in the inventory and can be paid.
pub(crate) fn handle_request_buy_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::RequestBuyItem::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player) {
        send_action_failed(world, client_id);
        return;
    }
    let Some(merchant_oid) = targeted_merchant(world, player) else {
        send_action_failed(world, client_id);
        return;
    };
    if !merchant_uses_list(world, client_id, player, merchant_oid, pkt.list_id) {
        return;
    }
    let tax = merchant_tax(world, merchant_oid);
    let Some(total_price) = checked_total_price(world, client_id, player, &pkt, tax) else {
        return;
    };
    if !has_room_for_purchase(world, client_id, player, &pkt.items) {
        return;
    }
    let is_paid = inventory::adena(world, player) >= total_price
        && (total_price == 0
            || inventory::take_items(world, client_id, player, ADENA_ID, total_price));
    if !is_paid {
        send_sm_and_action_failed(world, client_id, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]);
        return;
    }
    let refunded = deliver_purchase(world, client_id, player, &pkt, tax);
    let castle_income = (total_price - refunded) * i64::from(tax.castle_percent) / 100;
    pay_castle_of_npc(world, merchant_oid, castle_income);
    send_transaction_complete(world, client_id, player);
}

fn punish_cheater(world: &mut World, player: i32, what_they_did: &str) {
    illegal_action(world, player, &format!("Player {player} {what_they_did}"));
}

/// Whether the buy list exists and belongs to this merchant.
fn merchant_uses_list(
    world: &mut World,
    client_id: u32,
    player: i32,
    merchant_oid: i32,
    list_id: i32,
) -> bool {
    let merchant_id = npc_id_of(world, merchant_oid).unwrap_or(0);
    let Some(list) = world.data.buy_lists.get(list_id) else {
        punish_cheater(
            world,
            player,
            &format!("sent a false BuyList list_id {list_id}"),
        );
        return false;
    };
    let is_allowed = list.is_npc_allowed(merchant_id);
    if !is_allowed {
        send_action_failed(world, client_id);
    }
    is_allowed
}

/// The price of the whole purchase, or `None` when a line is refused.
fn checked_total_price(
    world: &mut World,
    client_id: u32,
    player: i32,
    pkt: &cp::commerce::RequestBuyItem,
    tax: MerchantTax,
) -> Option<i64> {
    let list_id = pkt.list_id;
    let mut total_price: i64 = 0;
    for line in &pkt.items {
        let item_id = line.item_id;
        let Some(product) = world
            .data
            .buy_lists
            .get(list_id)
            .and_then(|list| list.product(item_id))
        else {
            punish_cheater(
                world,
                player,
                &format!("sent a false BuyList list_id {list_id} and item_id {item_id}"),
            );
            return None;
        };
        let template = world.data.item_data.get(item_id);
        let is_stackable = template.is_some_and(|t| t.is_stackable);
        let unit_price = template.map_or(product.price, |t| {
            product.price_at(t, world.cfg.rates.rate_siege_guards_price)
        });
        let is_sold_out =
            product.has_limited_stock() && line.count > stock_left(world, list_id, product);

        if !is_stackable && line.count > 1 {
            punish_cheater(
                world,
                player,
                "tried to purchase invalid quantity of items at the same time.",
            );
            send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
                &[],
            );
            return None;
        }
        if unit_price < 0 {
            warn!("Shop: no price for item {item_id} on buylist {list_id}.");
            send_action_failed(world, client_id);
            return None;
        }
        if world.cfg.general.only_gm_items_free && unit_price == 0 && !helpers::is_gm(world, player)
        {
            send_message(
                world,
                client_id,
                "Ohh Cheat dont work? You have a problem now!",
            );
            punish_cheater(world, player, "tried buy item for 0 adena.");
            return None;
        }
        if is_sold_out {
            send_action_failed(world, client_id);
            return None;
        }
        let overflows = MAX_ADENA / line.count < unit_price;
        if !overflows {
            total_price += line.count * price_with_tax(unit_price, tax.total_percent());
        }
        if overflows || total_price > MAX_ADENA {
            punish_cheater(
                world,
                player,
                &format!("tried to purchase over {MAX_ADENA} adena worth of goods."),
            );
            return None;
        }
    }
    Some(total_price)
}

/// Whether the player can carry the items. Game masters always can. A line needs one slot
/// if the player has none of the item, whatever the count.
fn has_room_for_purchase(
    world: &mut World,
    client_id: u32,
    player: i32,
    lines: &[cp::commerce::BuyLine],
) -> bool {
    if helpers::is_gm(world, player) {
        return true;
    }
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for line in lines {
        let unit_weight = world
            .data
            .item_data
            .get(line.item_id)
            .map_or(0, |t| i64::from(t.weight));
        weight = weight.saturating_add(line.count.saturating_mul(unit_weight));
        let holds_none = world
            .objects
            .get_component::<Inventory>(&player)
            .is_none_or(|i| i.count_of(line.item_id) == 0);
        slots += i64::from(holds_none);
    }
    let refusal = if weight < 0 || !validate_weight(world, player, weight) {
        sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT
    } else if !validate_capacity(world, player, slots) {
        sm_ids::YOUR_INVENTORY_IS_FULL
    } else {
        return true;
    };
    send_sm_and_action_failed(world, client_id, refusal, &[]);
    false
}

/// Gives the items and returns the adena refunded for goods that sold out since
/// the check, for example by an earlier line of the same purchase.
fn deliver_purchase(
    world: &mut World,
    client_id: u32,
    player: i32,
    pkt: &cp::commerce::RequestBuyItem,
    tax: MerchantTax,
) -> i64 {
    let mut total_refund = 0;
    for line in &pkt.items {
        let Some(product) = world
            .data
            .buy_lists
            .get(pkt.list_id)
            .and_then(|list| list.product(line.item_id))
            .cloned()
        else {
            continue;
        };
        if product.has_limited_stock() && !decrease_count(world, pkt.list_id, &product, line.count)
        {
            let refund = price_with_tax(product.price, tax.total_percent()) * line.count;
            total_refund += refund;
            inventory::add_inventory_item_changes(world, player, ADENA_ID, refund);
            helpers::send_sm_to_client(
                world,
                client_id,
                sm_ids::YOU_HAVE_EARNED_S1_ADENA,
                &[SmParam::Long(refund)],
            );
            continue;
        }
        inventory::add_inventory_item_changes(world, player, line.item_id, line.count);
    }
    total_refund
}

/// `RequestSellItem`: sells items to the selected merchant for half of their price. A
/// merchant buys everything that can be sold. Worn items are refused, and augmented ones
/// too unless `AltAllowAugmentTrade` is on.
pub(crate) fn handle_request_sell_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::RequestSellItem::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player) {
        send_action_failed(world, client_id);
        return;
    }

    let Some(merchant_oid) = targeted_merchant(world, player) else {
        send_action_failed(world, client_id);
        return;
    };
    if pkt.list_id != 0 && !merchant_uses_list(world, client_id, player, merchant_oid, pkt.list_id)
    {
        return;
    }

    // Add up all prices first, so that nothing is sold if the player would get too much
    // adena.
    let adena_room = MAX_ADENA - inventory::adena(world, player);
    let mut list_price: i64 = 0;
    for &(obj_id, item_id, count) in &pkt.items {
        if let Some((_, unit_price)) = sellable_item(world, player, obj_id, item_id, count) {
            list_price = list_price.saturating_add(unit_price.saturating_mul(count));
        }
    }
    if list_price > adena_room {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT,
            &[],
        );
        return;
    }

    let mut total_price: i64 = 0;
    let mut sold: Vec<crate::model::inventory::ItemInstance> = Vec::new();
    for (obj_id, item_id, count) in pkt.items {
        let Some((inst, unit_price)) = sellable_item(world, player, obj_id, item_id, count) else {
            continue;
        };
        if let Some(change) = inventory::remove_inventory_item_change(world, player, obj_id, count)
        {
            total_price += unit_price * count;
            // If only a part of a stack is sold, that part needs a new object id.
            let mut refund_inst = inst;
            refund_inst.count = count;
            match change {
                crate::model::inventory::ItemChange::Removed(_) => sold.push(refund_inst),
                crate::model::inventory::ItemChange::Modified(_) => {
                    if let Some(new_oid) = world.alloc_object_id() {
                        refund_inst.object_id = new_oid;
                        sold.push(refund_inst);
                    }
                }
                // `remove_by_object_id` never produces an `Added`.
                crate::model::inventory::ItemChange::Added(_) => {}
            }
        }
    }

    // With `AllowRefund` the sold items are kept for a while, otherwise they are gone.
    // Interlude has no window to buy them back.
    if !sold.is_empty() && world.cfg.general.allow_refund {
        if world
            .objects
            .get_component::<crate::model::inventory::Refund>(&player)
            .is_none()
        {
            world
                .objects
                .add_components(&player, crate::model::inventory::Refund::default());
        }
        if let Some(refund) = world
            .objects
            .get_component_mut::<crate::model::inventory::Refund>(&player)
        {
            for inst in sold {
                refund.push(inst);
            }
        }
    }

    if total_price > 0 {
        inventory::add_inventory_item(world, player, ADENA_ID, total_price);
    }
    send_transaction_complete(world, client_id, player);
}

/// The item of a sale and its price, or `None` if it cannot be sold: the id is wrong, there
/// are too few, or it is worn or not for sale.
fn sellable_item(
    world: &World,
    player: i32,
    object_id: i32,
    item_id: i32,
    count: i64,
) -> Option<(crate::model::inventory::ItemInstance, i64)> {
    let inv = world.objects.get_component::<Inventory>(&player)?;
    let item = inv
        .by_object_id(object_id)
        .filter(|it| it.item_id == item_id && (1..=it.count).contains(&count))?;
    if inv.paperdoll_slot_of(object_id).is_some()
        || crate::game_loop::items::is_in_use(world, player, object_id)
    {
        return None;
    }
    let template = world.data.item_data.get(item_id)?;
    let sellable = template.is_sellable
        && !template.is_quest_item
        && crate::game_loop::items::augment_trade_allowed(world, item);
    sellable.then(|| (*item, template.sell_price()))
}

/// `RequestPreviewItem`: tries on items. The player only looks as if wearing them for
/// `WearDelay` seconds. It costs `WearPrice` per item.
pub(crate) fn handle_request_preview_item(world: &mut World, client_id: u32, body: &[u8]) {
    use crate::model::inventory::PaperdollSlot;
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player) {
        send_action_failed(world, client_id);
        return;
    }
    let mut r = commons::network::PacketReader::new(body);
    let Some([_unk, list_id, count]) = r.read_i32_array::<3>() else {
        return;
    };
    if count > 100 {
        return;
    }
    let count = count.max(0);
    let mut wanted = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let Some(id) = r.read_i32() else { return };
        wanted.push(id);
    }

    // With `AltKarmaPlayerCanShop` off, a chaotic player cannot even try on items.
    let karma = world
        .objects
        .get_component::<crate::model::Player>(&player)
        .map_or(0, |p| p.karma);
    if !world.cfg.character.alt_karma_player_can_shop && karma > 0 {
        return;
    }
    // Game masters need no merchant, because they can open the window with `//gmshop`.
    let is_merchant_target = targeted_merchant(world, player).is_some();
    if !helpers::is_gm(world, player) && !is_merchant_target {
        return;
    }
    if count < 1 || list_id >= 4_000_000 {
        send_action_failed(world, client_id);
        return;
    }
    let Some(list) = world.data.buy_lists.get(list_id) else {
        punish_cheater(
            world,
            player,
            &format!("sent a false BuyList list_id {list_id}"),
        );
        return;
    };

    let mut outfit: std::collections::HashMap<PaperdollSlot, i32> =
        std::collections::HashMap::new();
    let mut total_price: i64 = 0;
    let wear_price = i64::from(world.cfg.general.wear_price);
    for &item_id in &wanted {
        if list.product(item_id).is_none() {
            punish_cheater(
                world,
                player,
                &format!("sent a false BuyList list_id {list_id} and item_id {item_id}"),
            );
            return;
        }
        let Some(template) = world.data.item_data.get(item_id) else {
            continue;
        };
        // Things that cannot be worn are skipped and cost nothing.
        let Some(slot) = Inventory::primary_slot(template.body_part) else {
            continue;
        };
        if outfit.contains_key(&slot) {
            send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::YOU_CAN_NOT_TRY_THOSE_ITEMS_ON_AT_THE_SAME_TIME,
                &[],
            );
            return;
        }
        outfit.insert(slot, item_id);
        total_price += wear_price;
        if total_price > MAX_ADENA {
            punish_cheater(
                world,
                player,
                &format!("tried to purchase over {MAX_ADENA} adena worth of goods."),
            );
            return;
        }
    }

    // "a Try On is not Free".
    if !inventory::pay_adena(world, client_id, player, total_price) {
        send_sm_and_action_failed(world, client_id, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]);
        return;
    }
    if outfit.is_empty() {
        return;
    }
    let two_handed_weapon = outfit
        .values()
        .copied()
        .find(|&item_id| {
            let template = world.data.item_data.get(item_id);
            template.is_some_and(|t| t.body_part == crate::data::item_data::SLOT_LR_HAND)
        })
        .unwrap_or(0);
    helpers::send_to_client(
        world,
        client_id,
        crate::network::server_packets::shop_preview_info(&outfit, two_handed_weapon),
    );
    let delay =
        (world.cfg.general.wear_delay.max(0) as u64) * crate::game_loop::time::TICKS_PER_SECOND;
    world.scheduler.schedule(
        world.tick + delay,
        ScheduledTask::RemoveWornPreview { player_oid: player },
    );
}

/// The items that were tried on disappear again. The client draws the character anew from
/// this packet.
pub(crate) fn handle_remove_worn_preview(world: &mut World, player_oid: i32) {
    if !world
        .objects
        .has_component::<crate::model::Player>(&player_oid)
    {
        return;
    }
    helpers::send_sm_to_player(
        world,
        player_oid,
        sm_ids::YOU_ARE_NO_LONGER_TRYING_ON_EQUIPMENT,
        &[],
    );
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}
