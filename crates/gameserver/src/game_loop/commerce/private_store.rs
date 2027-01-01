//! Private stores for selling and buying. The owner picks items and prices, then sits down
//! with a title above the head. Other players click on the owner to trade. The items stay
//! in the owner's bag until they are sold.
//!
//! There are three types: sell (1), buy (3) and package sale (8). A package can only be
//! bought as a whole. Workshops are in `crafting`.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::character::sit_stand;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{is_dead, player};
use crate::game_loop::helpers::{
    player_name_or_empty, player_of, send_sm_bare_to_client, send_sm_to_player,
};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::commerce::{PrivateStore, StoreItem};
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self as sp, StoreLine};
use crate::world::World;

const STORE_TYPE_SELL: u8 = 1;
/// Everything in the store is sold as one package.
const STORE_TYPE_PACKAGE_SELL: u8 = 8;

fn is_sell_store(store_type: u8) -> bool {
    store_type == STORE_TYPE_SELL || store_type == STORE_TYPE_PACKAGE_SELL
}

fn instance(object_id: i32, item_id: i32, count: i64, enchant: i32) -> ItemInstance {
    ItemInstance::detached(object_id, item_id, count, enchant)
}

/// Opens the window to set up a sell store.
pub(crate) fn open_manage(world: &mut World, client_id: u32) {
    open_manage_kind(world, client_id, false);
}

fn open_manage_kind(world: &mut World, client_id: u32, packaged: bool) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    if !can_open_private_store(world, client_id, owner) {
        return;
    }
    send_manage_sell_window(world, client_id, packaged);
}

/// `PrivateStoreManageListSell`: the setup window itself, with no check on
/// whether a store may be opened (a refused list gets its window back).
fn send_manage_sell_window(world: &mut World, client_id: u32, packaged: bool) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
        return;
    };
    let in_store = store_lines(world, owner);
    let sellable: Vec<StoreLine> = inv
        .unequipped_with_templates(&world.data.item_data)
        // Items that cannot be traded are not shown.
        .filter(|(it, t)| {
            !t.is_quest_item
                && t.is_tradable()
                && crate::game_loop::items::augment_trade_allowed(world, it)
                && !crate::game_loop::items::is_in_use(world, owner, it.object_id)
                && t.price > 0
        })
        .filter_map(|(it, t)| {
            // Of a stack that is already in the store, only the rest is offered.
            let mut item = *it;
            if t.is_stackable
                && let Some(stored) = in_store.iter().find(|l| l.item.item_id == it.item_id)
            {
                if item.count <= stored.item.count {
                    return None;
                }
                item.count -= stored.item.count;
            }
            Some(StoreLine {
                item,
                template: t,
                price: 0,
            })
        })
        .collect();
    let packet = sp::manage_list_sell(
        owner,
        inventory::adena(world, owner),
        &sellable,
        &in_store,
        packaged,
    );
    send_to_client(world, client_id, packet);
}

/// How many items a store can have. Dwarves have more, and the skill Expand Trade adds
/// some.
fn store_slot_limit(world: &World, owner: i32, sell: bool) -> usize {
    let race = world
        .objects
        .get_component::<crate::model::Player>(&owner)
        .map_or(0, |p| p.race);
    let is_dwarf = race == crate::enums::Race::Dwarf as i32;
    let (stat, base) = if sell {
        (
            crate::model::stats::Stat::TradeSell,
            if is_dwarf { 4 } else { 3 },
        )
    } else {
        (
            crate::model::stats::Stat::TradeBuy,
            if is_dwarf { 5 } else { 4 },
        )
    };
    world
        .objects
        .get_component::<crate::model::components::stats::StatModifiers>(&owner)
        .map_or(base, |m| {
            crate::model::stat_finalize::finalize(m, stat, f64::from(base)) as i32
        })
        .max(0) as usize
}

pub(crate) fn handle_set_list(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    // The list cannot be read.
    let Some((packaged, pkt)) = cp::commerce::PrivateStoreItemList::read_set_list(body) else {
        send_to_client(
            world,
            client_id,
            sp::system_message_with(sp::sm_ids::INCORRECT_ITEM_COUNT, &[]),
        );
        if let Some(p) = world
            .objects
            .get_component_mut::<crate::model::Player>(&owner)
        {
            p.store_type = 0;
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, owner);
        return;
    };
    if pkt.items.iter().any(|&(_, _, price)| price < 1) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::INCORRECT_ITEM_PRICE);
        send_manage_sell_window(world, client_id, packaged);
        return;
    }
    if !may_confirm_store(world, client_id, owner) {
        send_manage_sell_window(world, client_id, packaged);
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    if pkt.items.len() > store_slot_limit(world, owner, true) {
        send_manage_sell_window(world, client_id, packaged);
        send_to_client(
            world,
            client_id,
            sp::system_message_with(
                sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
                &[],
            ),
        );
        return;
    }
    // Neither a line nor the whole store may be worth more than the adena limit. What the
    // seller already has counts too.
    let mut total: i64 = world
        .objects
        .get_component::<Inventory>(&owner)
        .map(|inv| inv.count_of(ADENA_ID))
        .unwrap_or(0);
    for (_, count, price) in &pkt.items {
        if (*count > 0 && (MAX_ADENA / count) < *price) || {
            total = total.saturating_add(count.saturating_mul(*price));
            total > MAX_ADENA
        } {
            send_to_client(
                world,
                client_id,
                sp::system_message_with(
                    sp::sm_ids::YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT,
                    &[],
                ),
            );
            return;
        }
    }
    let mut items = Vec::new();
    for (obj_id, count, price) in pkt.items {
        let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
            return;
        };
        let Some(inst) = inv.by_object_id(obj_id) else {
            continue;
        };
        // Can't sell equipped/quest/untradable items, or more than held.
        if inv.paperdoll_slot_of(obj_id).is_some()
            || world
                .data
                .item_data
                .get(inst.item_id)
                .is_some_and(|t| t.is_quest_item || !t.is_tradable())
            || !crate::game_loop::items::augment_trade_allowed(world, inst)
            || crate::game_loop::items::is_in_use(world, owner, obj_id)
        {
            continue;
        }
        let count = count.min(inst.count);
        items.push(StoreItem {
            object_id: obj_id,
            item_id: inst.item_id,
            count,
            price,
            enchant: inst.enchant_level,
        });
    }
    if items.is_empty() {
        return;
    }
    let title = world
        .objects
        .get_component::<PrivateStore>(&owner)
        .map(|s| s.title.clone())
        .unwrap_or_default();
    world.objects.add_components(
        &owner,
        PrivateStore {
            items,
            title: title.clone(),
            packaged,
        },
    );
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner)
    {
        p.store_type = if packaged {
            STORE_TYPE_PACKAGE_SELL
        } else {
            STORE_TYPE_SELL
        };
    }
    sit_stand::sit_down(world, owner);
    broadcast_store(world, owner, &title, packaged);
}

/// `RequestPrivateStoreQuitSell`: close the store.
pub(crate) fn handle_quit(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    close_store(world, owner);
}

/// A customer clicked the store owner (`Action`): show them the store.
pub(crate) fn open_buyer_view(world: &mut World, client_id: u32, buyer: i32, seller: i32) {
    if !world
        .objects
        .get_component::<crate::model::Player>(&seller)
        .is_some_and(|p| is_sell_store(p.store_type))
    {
        return;
    }
    let packaged = world
        .objects
        .get_component::<PrivateStore>(&seller)
        .is_some_and(|s| s.packaged);
    let lines = store_lines(world, seller);
    let packet = sp::list_sell(seller, inventory::adena(world, buyer), &lines, packaged);
    send_to_client(world, client_id, packet);
}

/// `RequestPrivateStoreBuy`: a customer buys from a store. It closes when everything is
/// sold.
pub(crate) fn handle_buy(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::PrivateStoreItemList::read_buy(body) else {
        return;
    };
    let Some(buyer) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, buyer) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // Whoever holds a cursed weapon cannot buy.
    if crate::game_loop::items::cursed_weapon::is_cursed(world, buyer) {
        return;
    }
    let seller = pkt.target_object_id;
    if seller == buyer || is_dead(world, buyer) || is_dead(world, seller) {
        return;
    }
    if !crate::geo::distance::within_3d(
        world,
        buyer,
        seller,
        crate::game_loop::combat::target::INTERACTION_DISTANCE,
    ) {
        return;
    }
    if !player(world, seller).is_some_and(|p| is_sell_store(p.store_type)) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::PRIVATE_STORE_ALREADY_CLOSED);
        return;
    }
    // A package must be bought as a whole. The client does not offer anything else, so this
    // request is forged.
    let package_short = world
        .objects
        .get_component::<PrivateStore>(&seller)
        .is_some_and(|s| s.packaged && s.items.len() > pkt.items.len());
    if package_short {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            buyer,
            &format!(
                "[RequestPrivateStoreBuy] player {buyer} tried to buy less items than sold by package-sell, ban this player for bot usage!"
            ),
        );
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    // If the packet names an item twice, the two are added up.
    let mut requested: Vec<(i32, i64, i64)> = Vec::new(); // (obj_id, price, count)
    for &(obj_id, count, price) in &pkt.items {
        match requested
            .iter_mut()
            .find(|(o, p, _)| *o == obj_id && *p == price)
        {
            Some(line) => line.2 = line.2.saturating_add(count),
            None => requested.push((obj_id, price, count)),
        }
    }
    let mut buys: Vec<(i32, i32, i64, i64)> = Vec::new(); // (obj_id, item_id, count, price)
    let mut total: i64 = 0;
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for &(obj_id, price, count) in &requested {
        let Some(store) = world.objects.get_component::<PrivateStore>(&seller) else {
            return;
        };
        let Some(line) = store
            .items
            .iter()
            .find(|s| s.object_id == obj_id && s.price == price)
        else {
            continue;
        };
        let item_id = line.item_id;
        let held = world
            .objects
            .get_component::<Inventory>(&seller)
            .and_then(|inv| inv.by_object_id(obj_id))
            .map_or(0, |it| it.count);
        let is_part_of_package = store.packaged && count < line.count;
        if count > line.count || is_part_of_package {
            send_sm_bare_to_client(world, client_id, sp::sm_ids::INCORRECT_ITEM_COUNT);
            return;
        }
        let n = count.min(held);
        if n <= 0 {
            continue;
        }
        total = total.saturating_add(price.saturating_mul(n));
        if MAX_ADENA / n < price || total > MAX_ADENA {
            send_to_client(world, client_id, sp::action_failed());
            return;
        }
        if inventory::overflows_stack(world, buyer, item_id, n) {
            send_sm_bare_to_client(
                world,
                client_id,
                sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
            );
            return;
        }
        if let Some(t) = world.data.item_data.get(item_id) {
            weight = weight.saturating_add(n.saturating_mul(i64::from(t.weight)));
        }
        slots += crate::game_loop::stats::weight::slots_needed(world, buyer, item_id, n);
        buys.push((obj_id, item_id, n, price));
    }
    if buys.is_empty() || inventory::adena(world, buyer) < total {
        send_to_client(
            world,
            client_id,
            sp::system_message_with(sp::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]),
        );
        return;
    }
    let refusal = if inventory::overflows_stack(world, seller, ADENA_ID, total) {
        Some(sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED)
    } else if !crate::game_loop::stats::weight::validate_weight(world, buyer, weight) {
        Some(sp::sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT)
    } else if !crate::game_loop::stats::weight::validate_capacity(world, buyer, slots) {
        Some(sp::sm_ids::YOUR_INVENTORY_IS_FULL)
    } else {
        None
    };
    if let Some(message) = refusal {
        send_sm_bare_to_client(world, client_id, message);
        return;
    }
    // The buyer only pays for what was really moved.
    let mut paid: i64 = 0;
    for &(obj_id, item_id, n, price) in &buys {
        let enchant = world
            .objects
            .get_component::<Inventory>(&seller)
            .and_then(|inv| inv.by_object_id(obj_id))
            .map_or(0, |it| it.enchant_level);
        if !inventory::transfer_item(world, seller, buyer, obj_id, n) {
            continue;
        }
        tell_sale(world, buyer, seller, (item_id, enchant, n));
        paid += price * n;
        if let Some(store) = world.objects.get_component_mut::<PrivateStore>(&seller) {
            if let Some(line) = store.items.iter_mut().find(|s| s.object_id == obj_id) {
                line.count -= n;
            }
            store.items.retain(|s| s.count > 0);
        }
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&buyer) {
        inv.remove_item(ADENA_ID, paid);
    }
    inventory::add_inventory_item(world, seller, ADENA_ID, paid);

    // Refresh both inventories.
    inventory::send_inventory_item_list(world, buyer);
    inventory::send_inventory_item_list(world, seller);

    // Close the store if empty, else re-show the buyer view.
    let empty = world
        .objects
        .get_component::<PrivateStore>(&seller)
        .is_none_or(|s| s.items.is_empty());
    if empty {
        close_store(world, seller);
    } else {
        open_buyer_view(world, client_id, buyer, seller);
    }
    super::offline_trade::on_transaction(world, seller);
}

// --- helpers ---

/// Tells both players what changed hands: the item id, its enchantment and the count.
fn tell_sale(world: &World, buyer: i32, seller: i32, sold: (i32, i32, i64)) {
    use sp::{SmParam, sm_ids};
    let (item_id, enchant, count) = sold;
    let item = SmParam::ItemName(item_id);
    let is_stackable = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_stackable);
    let (to_buyer, to_seller, params) = if is_stackable {
        (
            sm_ids::YOU_HAVE_PURCHASED_S3_S2_S_FROM_S1,
            sm_ids::S1_PURCHASED_S3_S2_S,
            vec![item, SmParam::Int(count.min(MAX_ADENA) as i32)],
        )
    } else if enchant > 0 {
        (
            sm_ids::YOU_HAVE_PURCHASED_S2_S3_FROM_S1,
            sm_ids::S1_PURCHASED_S2_S3,
            vec![SmParam::Int(enchant), item],
        )
    } else {
        (
            sm_ids::YOU_HAVE_PURCHASED_S2_FROM_S1,
            sm_ids::S1_PURCHASED_S2,
            vec![item],
        )
    };
    for (reader, partner, message) in [(buyer, seller, to_buyer), (seller, buyer, to_seller)] {
        let mut all = vec![SmParam::Text(player_name_or_empty(world, partner))];
        all.extend(params.iter().cloned());
        send_sm_to_player(world, reader, message, &all);
    }
}

/// Why the player cannot take the items: too heavy or no free slot.
fn cannot_carry_message(world: &World, player: i32, item_id: i32, count: i64) -> Option<i16> {
    use crate::game_loop::stats::weight;
    let item_weight = world
        .data
        .item_data
        .get(item_id)
        .map_or(0, |t| i64::from(t.weight));
    let slots = weight::slots_needed(world, player, item_id, count);
    if !weight::validate_weight(world, player, count.saturating_mul(item_weight)) {
        Some(sp::sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT)
    } else if !weight::validate_capacity(world, player, slots) {
        Some(sp::sm_ids::YOUR_INVENTORY_IS_FULL)
    } else {
        None
    }
}

/// Build the store's item lines (instance + template + price) for a packet.
fn store_lines(world: &World, owner: i32) -> Vec<StoreLine<'_>> {
    world
        .objects
        .get_component::<PrivateStore>(&owner)
        .map(|store| {
            store
                .items
                .iter()
                .filter_map(|s| {
                    let t = world.data.item_data.get(s.item_id)?;
                    Some(StoreLine {
                        item: instance(s.object_id, s.item_id, s.count, s.enchant),
                        template: t,
                        price: s.price,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Activate the store visually: the store title to self + nearby, and a CharInfo
/// re-send so the store byte / sitting shows on other clients.
fn broadcast_store(world: &mut World, owner: i32, title: &str, packaged: bool) {
    // Interlude has no separate packet for the title of a package sale.
    let _ = packaged;
    let packet = sp::msg_sell(owner, title);
    broadcast::broadcast_including_self(world, owner, &packet);
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
}

/// Closes whatever store the player has, for example because the owner was hit.
pub(crate) fn close_any_store(world: &mut World, owner: i32) {
    if is_buy_store_owner(world, owner)
        || world
            .objects
            .get_component::<crate::model::Player>(&owner)
            .is_some_and(|p| p.store_type == STORE_TYPE_BUY_MANAGE)
    {
        close_buy_store(world, owner);
    } else {
        close_store(world, owner);
    }
}

fn close_store(world: &mut World, owner: i32) {
    world.objects.remove_component::<PrivateStore>(&owner);
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner)
    {
        p.store_type = 0;
    }
    broadcast::broadcast_including_self(world, owner, &sp::msg_sell(owner, ""));
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
    sit_stand::stand_up(world, owner);
    super::offline_trade::on_store_type_cleared(world, owner);
}

/// Whether the object is a store owner (for `Action` routing).
pub(crate) fn is_store_owner(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .map(|p| p.store_type)
        == Some(STORE_TYPE_SELL)
}

// Buy stores: the owner posts what they want, and other players sell it to them. The
// owner's adena is checked when the store opens and again at every sale, because the owner
// may have spent it.

use crate::game_loop::space::position::region_cell_of;
use crate::model::components::commerce::{PrivateBuyStore, WantedItem};

const STORE_TYPE_BUY: u8 = 3;
const STORE_TYPE_BUY_MANAGE: u8 = 4;
/// The most adena a player can have.
const MAX_ADENA: i64 = 2_000_000_000;

/// `RequestPrivateStoreManageBuy`: opens the window to set up a buy store.
pub(crate) fn open_manage_buy(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    if !can_open_private_store(world, client_id, owner) {
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    // Opening the setup window closes a store that is already open.
    if world
        .objects
        .get_component::<crate::model::Player>(&owner)
        .map(|p| p.store_type)
        == Some(STORE_TYPE_BUY)
    {
        close_buy_store(world, owner);
    }
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner)
    {
        p.store_type = STORE_TYPE_BUY_MANAGE;
    }
    send_manage_buy_window(world, client_id);
}

/// Sends the setup window again after a list was refused.
fn send_manage_buy_window(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let packet = {
        let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
            return;
        };
        // One row per item id, without adena and without items that cannot be traded.
        let mut seen = std::collections::HashSet::new();
        let inventory: Vec<StoreLine> = inv
            .items()
            .iter()
            .filter(|it| it.item_id != crate::data::item_data::ADENA_ID)
            .filter_map(|it| {
                let t = world.data.item_data.get(it.item_id)?;
                (!t.is_quest_item
                    && t.is_tradable()
                    && crate::game_loop::items::augment_trade_allowed(world, it)
                    && seen.insert(it.item_id))
                .then_some(StoreLine {
                    item: *it,
                    template: t,
                    price: 0,
                })
            })
            .collect();
        let wanted = wanted_lines(world, owner);
        sp::manage_list_buy(owner, inventory::adena(world, owner), &inventory, &wanted)
    };
    send_to_client(world, client_id, packet);
}

/// Opens a buy store. The owner must be able to pay for everything on the list.
pub(crate) fn handle_set_list_buy(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let Some(lines) = cp::commerce::PrivateStoreItemList::read_set_list_buy(body) else {
        close_buy_store(world, owner);
        return;
    };
    if lines.iter().any(|line| line.price < 1) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::INCORRECT_ITEM_PRICE);
        send_manage_buy_window(world, client_id);
        return;
    }
    if !may_confirm_store(world, client_id, owner) {
        send_manage_buy_window(world, client_id);
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    let limit = private_store_limit(world, owner);
    if lines.len() as i32 > limit {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
        );
        send_manage_buy_window(world, client_id);
        return;
    }

    let mut items = Vec::with_capacity(lines.len());
    let mut total: i64 = 0;
    for line in &lines {
        if world.data.item_data.get(line.item_id).is_none() {
            continue;
        }
        // Prices beyond the adena limit are only possible with a forged packet.
        if line.count > 0 && (MAX_ADENA / line.count) < line.price {
            crate::game_loop::moderation::punishment::illegal_action(
                world,
                owner,
                &format!(
                    "Player {owner} tried to set price more than {MAX_ADENA} adena in Private Store - Buy."
                ),
            );
            return;
        }
        total = total.saturating_add(line.count.saturating_mul(line.price));
        if total > MAX_ADENA {
            crate::game_loop::moderation::punishment::illegal_action(
                world,
                owner,
                &format!(
                    "Player {owner} tried to set total price more than {MAX_ADENA} adena in Private Store - Buy."
                ),
            );
            return;
        }
        items.push(WantedItem {
            item_id: line.item_id,
            enchant: line.enchant,
            count: line.count,
            price: line.price,
        });
    }
    if items.is_empty() {
        close_buy_store(world, owner);
        return;
    }
    // "The purchase price is higher than the amount of money that you have."
    if total > inventory::adena(world, owner) {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::THE_PURCHASE_PRICE_IS_HIGHER_THAN_THE_AMOUNT_OF_MONEY_THAT_YOU_HAVE_AND_SO_YOU_CANNOT_OPEN_A_PERSONAL_STORE,
        );
        send_manage_buy_window(world, client_id);
        return;
    }

    let title = world
        .objects
        .get_component::<PrivateBuyStore>(&owner)
        .map(|s| s.title.clone())
        .unwrap_or_default();
    world.objects.add_components(
        &owner,
        PrivateBuyStore {
            items,
            title: title.clone(),
        },
    );
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner)
    {
        p.store_type = STORE_TYPE_BUY;
    }
    sit_stand::sit_down(world, owner);
    broadcast::broadcast_including_self(world, owner, &sp::msg_buy(owner, &title));
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
}

/// `RequestPrivateStoreQuitBuy`.
pub(crate) fn handle_quit_buy(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    close_buy_store(world, owner);
}

/// `SetPrivateStoreMsgBuy` and `SetPrivateStoreMsgSell`: sets the title of the store.
pub(crate) fn handle_set_msg(world: &mut World, client_id: u32, body: &[u8], buy: bool) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let title = commons::network::PacketReader::new(body)
        .read_string()
        .unwrap_or_default();
    // The client does not allow longer titles.
    if title.chars().count() > 29 {
        let store = if buy { "buy" } else { "sell" };
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            owner,
            &format!("Player {owner} tried to overflow private store {store} message"),
        );
        return;
    }
    if buy {
        if let Some(store) = world.objects.get_component_mut::<PrivateBuyStore>(&owner) {
            store.title = title.clone();
        }
        broadcast::broadcast_including_self(world, owner, &sp::msg_buy(owner, &title));
    } else {
        if let Some(store) = world.objects.get_component_mut::<PrivateStore>(&owner) {
            store.title = title.clone();
        }
        broadcast::broadcast_including_self(world, owner, &sp::msg_sell(owner, &title));
    }
}

/// Shows a customer what the store buys. All wanted items are listed, with the number the
/// customer could sell. It is 0 if the customer has none.
pub(crate) fn open_seller_view(world: &mut World, client_id: u32, viewer: i32, owner: i32) {
    if world
        .objects
        .get_component::<crate::model::Player>(&owner)
        .map(|p| p.store_type)
        != Some(STORE_TYPE_BUY)
    {
        return;
    }
    let lines: Vec<(StoreLine, i64)> = wanted_lines(world, owner)
        .into_iter()
        .map(|mut line| {
            let wanted = line.item.count;
            let held = world
                .objects
                .get_component::<Inventory>(&viewer)
                .and_then(|inv| {
                    inv.items()
                        .iter()
                        .find(|it| {
                            it.item_id == line.item.item_id
                                && it.enchant_level == line.item.enchant_level
                                && inv.paperdoll_slot_of(it.object_id).is_none()
                                && !crate::game_loop::items::is_in_use(world, viewer, it.object_id)
                        })
                        .copied()
                });
            match held {
                Some(it) => {
                    line.item.object_id = it.object_id;
                    line.item.count = wanted.min(it.count);
                }
                None => line.item.count = 0,
            }
            (line, wanted)
        })
        .collect();
    let packet = sp::list_buy(owner, inventory::adena(world, viewer), &lines);
    send_to_client(world, client_id, packet);
}

/// `RequestPrivateStoreSell`: a customer sells to a buy store. It closes when the owner has
/// everything.
pub(crate) fn handle_store_sell(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::PrivateStoreItemList::read_store_sell(body) else {
        return;
    };
    let Some(seller) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, seller) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // Whoever holds a cursed weapon cannot sell.
    if crate::game_loop::items::cursed_weapon::is_cursed(world, seller) {
        return;
    }
    let owner = pkt.store_player;
    if owner == seller || is_dead(world, seller) || is_dead(world, owner) {
        return;
    }
    if !crate::game_loop::combat::target::can_interact(world, seller, owner) {
        return;
    }
    if !is_buy_store_owner(world, owner) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::PRIVATE_STORE_ALREADY_CLOSED);
        return;
    }

    // Each line is handled on its own, and the owner only pays for what was sold.
    let mut paid: i64 = 0;
    let is_wanted_line = |w: &WantedItem, line: &cp::commerce::StoreSellLine| {
        w.item_id == line.item_id && w.price == line.price && w.enchant == line.enchant
    };
    for line in &pkt.items {
        let Some(wanted_count) = world
            .objects
            .get_component::<PrivateBuyStore>(&owner)
            .and_then(|store| store.items.iter().find(|w| is_wanted_line(w, line)))
            .map(|w| w.count)
        else {
            continue;
        };
        let n = line.count.min(wanted_count);
        if n <= 0 {
            continue;
        }
        if world
            .data
            .item_data
            .get(line.item_id)
            .is_some_and(|t| !t.is_tradable())
        {
            continue;
        }
        let paid_after = paid.saturating_add(n.saturating_mul(line.price));
        if MAX_ADENA / n < line.price || paid_after > MAX_ADENA {
            break;
        }
        if inventory::adena(world, owner) < paid_after {
            send_sm_bare_to_client(world, client_id, sp::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
            continue;
        }
        if inventory::overflows_stack(world, owner, line.item_id, n)
            || inventory::overflows_stack(world, seller, ADENA_ID, paid_after)
        {
            send_sm_bare_to_client(
                world,
                client_id,
                sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
            );
            continue;
        }
        let Some(object_id) = sellable_instance(world, seller, line, n) else {
            continue;
        };
        if let Some(message) = cannot_carry_message(world, owner, line.item_id, n) {
            send_sm_bare_to_client(world, client_id, message);
            continue;
        }
        if !inventory::transfer_item(world, seller, owner, object_id, n) {
            continue;
        }
        tell_sale(world, owner, seller, (line.item_id, line.enchant, n));
        paid = paid_after;
        if let Some(store) = world.objects.get_component_mut::<PrivateBuyStore>(&owner) {
            // A store may want one item at two prices.
            if let Some(w) = store.items.iter_mut().find(|w| is_wanted_line(w, line)) {
                w.count -= n;
            }
            store.items.retain(|w| w.count > 0);
        }
    }
    if paid == 0 {
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&owner) {
        inv.remove_item(ADENA_ID, paid);
    }
    inventory::add_inventory_item(world, seller, ADENA_ID, paid);

    inventory::send_inventory_item_list(world, seller);
    inventory::send_inventory_item_list(world, owner);

    let empty = world
        .objects
        .get_component::<PrivateBuyStore>(&owner)
        .is_none_or(|s| s.items.is_empty());
    if empty {
        close_buy_store(world, owner);
    } else {
        open_seller_view(world, client_id, seller, owner);
    }
    super::offline_trade::on_transaction(world, owner);
}

/// The item that a customer sells: the one named in the packet, or else another one of the
/// same kind. Worn items are never sold, and augmented ones only if `AltAllowAugmentTrade`
/// is on.
fn sellable_instance(
    world: &World,
    seller: i32,
    line: &cp::commerce::StoreSellLine,
    count: i64,
) -> Option<i32> {
    let inv = world.objects.get_component::<Inventory>(&seller)?;
    let can_sell = |it: &&ItemInstance| {
        it.item_id == line.item_id
            && it.enchant_level == line.enchant
            && it.count >= count
            && inv.paperdoll_slot_of(it.object_id).is_none()
            && crate::game_loop::items::augment_trade_allowed(world, it)
            && !crate::game_loop::items::is_in_use(world, seller, it.object_id)
    };
    inv.by_object_id(line.object_id)
        .filter(can_sell)
        .or_else(|| inv.items().iter().find(can_sell))
        .map(|it| it.object_id)
}

/// Whether the object is a buy-store owner (for `Action` routing).
pub(crate) fn is_buy_store_owner(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .map(|p| p.store_type)
        == Some(STORE_TYPE_BUY)
}

/// What the store wants to buy, for the packet. The items do not exist yet, so their object
/// id is 0.
fn wanted_lines(world: &World, owner: i32) -> Vec<StoreLine<'_>> {
    world
        .objects
        .get_component::<PrivateBuyStore>(&owner)
        .map(|store| {
            store
                .items
                .iter()
                .filter_map(|w| {
                    let t = world.data.item_data.get(w.item_id)?;
                    Some(StoreLine {
                        item: instance(0, w.item_id, w.count, w.enchant),
                        template: t,
                        price: w.price,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// How many items a buy store can have.
fn private_store_limit(world: &World, owner: i32) -> i32 {
    let dwarf = crate::game_loop::helpers::player_race(world, owner)
        .is_some_and(|r| r == crate::enums::Race::Dwarf);
    if dwarf {
        world.cfg.character.max_pvtstore_buy_slots_dwarf
    } else {
        world.cfg.character.max_pvtstore_buy_slots_other
    }
}

fn close_buy_store(world: &mut World, owner: i32) {
    world.objects.remove_component::<PrivateBuyStore>(&owner);
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner)
    {
        p.store_type = 0;
    }
    broadcast::broadcast_including_self(world, owner, &sp::msg_buy(owner, ""));
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
    sit_stand::stand_up(world, owner);
    super::offline_trade::on_store_type_cleared(world, owner);
}

/// Whether the player may open a store here. Tells the player if not.
///
/// A store needs some distance to NPCs and to the stores of other players
/// (`ShopMinRangeFromNpc` and `ShopMinRangeFromPlayer`). Players without a store do not
/// count. Some zones forbid stores.
pub(crate) fn can_open_private_store(world: &World, client_id: u32, owner: i32) -> bool {
    if super::sell_buffs::is_selling(world, owner) {
        return false;
    }
    if super::trade::is_trading(world, owner) {
        return false;
    }
    let cfg = &world.cfg.custom_misc;
    if cfg.shop_min_range_from_npc > 0 || cfg.shop_min_range_from_player > 0 {
        let Some(pos) = maybe_position(world, owner) else {
            return false;
        };
        let too_close = |other: i32, min_distance: i32| {
            if min_distance <= 0 {
                return false;
            }
            crate::geo::distance::within_3d_xyz(
                world,
                other,
                pos.x,
                pos.y,
                pos.z,
                f64::from(min_distance),
            )
        };
        let Some(region) = region_cell_of(world, owner) else {
            return false;
        };
        let nearby_npcs = world.npcs_visible_from(region);
        for npc in nearby_npcs {
            if too_close(npc, cfg.shop_min_range_from_npc) {
                send_cannot_open_here(world, client_id);
                return false;
            }
        }
        for cs in world.clients.values() {
            let crate::session::ClientSession::InGame(s) = cs else {
                continue;
            };
            let other = s.player_object_id();
            // Only the distance to sitting players counts.
            let seated = world
                .objects
                .get_component::<crate::model::Player>(&other)
                .is_some_and(|p| p.sitting);
            if other != owner && seated && too_close(other, cfg.shop_min_range_from_player) {
                send_cannot_open_here(world, client_id);
                return false;
            }
        }
    }
    if is_store_forbidden_here(world, owner) {
        send_cannot_open_here(world, client_id);
        return false;
    }
    world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&owner)
        .is_some_and(|v| !v.dead)
        && !world
            .objects
            .get_component::<crate::model::Player>(&owner)
            .is_some_and(crate::model::Player::is_mounted)
        && !crate::game_loop::olympiad::in_match(world, owner)
        && !world
            .objects
            .has_component::<crate::model::components::combat::Casting>(&owner)
}

/// Stores can be opened everywhere except in the prison.
pub(crate) fn is_store_forbidden_here(world: &World, owner: i32) -> bool {
    maybe_position(world, owner)
        .is_some_and(|pos| world.data.zone_data.in_jail_zone(pos.x, pos.y, pos.z))
}

/// Whether the store may open when the owner confirms the list. This is checked again,
/// because the owner can walk around and start a fight while the setup window is open.
/// Tells the owner if not.
fn may_confirm_store(world: &World, client_id: u32, owner: i32) -> bool {
    if crate::game_loop::combat::has_attack_stance(world, owner)
        || crate::game_loop::combat::duel::is_in_duel(world, owner)
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::WHILE_YOU_ARE_ENGAGED_IN_COMBAT_YOU_CANNOT_OPERATE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP,
        );
        return false;
    }
    can_open_private_store(world, client_id, owner)
}

fn send_cannot_open_here(world: &World, client_id: u32) {
    send_to_client(
        world,
        client_id,
        sp::system_message_with(sp::sm_ids::YOU_CANNOT_OPEN_A_PRIVATE_STORE_HERE, &[]),
    );
}
