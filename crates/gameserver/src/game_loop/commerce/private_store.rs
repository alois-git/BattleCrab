//! Private sell and buy stores: a player opens a manage window, sets a list of
//! items+prices, and sits with a titled store; other players click the owner to
//! see the store and trade with it. Items stay in the owner's inventory until
//! sold.
//!
//! Three of Java's `PrivateStoreType`s live here — `SELL` (1), `BUY` (3) and
//! **`PACKAGE_SELL` (8)**, the `/packagesale` store whose whole list is one lot:
//! the client must buy every line at once, the window carries a "packaged" flag,
//! and its title rides `ExPrivateStoreSetWholeMsg` instead of
//! `PrivateStoreMsgSell`. Manufacture (workshop) stores belong to `crafting`.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{player_of, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::commerce::{PrivateStore, StoreItem};
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self as sp, StoreLine};
use crate::world::World;

const STORE_TYPE_SELL: u8 = 1;
/// Java `PrivateStoreType.PACKAGE_SELL` — the whole list sells as one lot.
const STORE_TYPE_PACKAGE_SELL: u8 = 8;

/// Either kind of sell store (the buyer-facing paths accept both, like Java's
/// `RequestPrivateStoreBuy`).
fn is_sell_store(store_type: u8) -> bool {
    store_type == STORE_TYPE_SELL || store_type == STORE_TYPE_PACKAGE_SELL
}

fn instance(object_id: i32, item_id: i32, count: i64, enchant: i32) -> ItemInstance {
    ItemInstance::detached(object_id, item_id, count, enchant)
}

/// `RequestPrivateStoreManageSell` / the `PrivateStore` player action:
/// open the setup window — the owner's sellable inventory items plus any
/// already in the store (CT_0 `tryOpenPrivateSellStore(false)`; CT_0 never
/// opens it in package mode).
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
        // Java `TradeList.addItem` (behind `PrivateStoreManageListSell`)
        // refuses untradable items — bound items never reach the window.
        .filter(|(it, t)| {
            !t.is_quest_item
                && t.is_tradable()
                && crate::game_loop::items::augment_trade_allowed(world, it)
                && t.price > 0
        })
        .filter_map(|(it, t)| {
            // CT_0 `TradeList.adjustAvailableItem`: a stackable already in the
            // store is offered net of the stored amount (and dropped when
            // nothing is left).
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

/// `SetPrivateStoreListSell`: activate the store with the given
/// items+prices (validated against the owner's inventory). An empty list is a
/// no-op; a valid list sits the owner with a titled store visible to others.
/// `Player.getPrivateSellStoreLimit()` / `getPrivateBuyStoreLimit()` — the
/// dwarf/non-dwarf base finalized through `Stat::TradeSell`/`TradeBuy`
/// (Expand Trade), matching `ex_storage_max_count`'s reporting.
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
    // CT_0: an unreadable list (`_items == null`) answers INCORRECT_ITEM_COUNT
    // and drops the player out of the manage state.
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
    if !may_confirm_store(world, client_id, owner) {
        send_manage_sell_window(world, client_id, packaged);
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    // "Check maximum number of allowed slots for pvt shops" — the raw list
    // length against `getPrivateSellStoreLimit()`: CT_0 re-sends the manage
    // window and SM 1036.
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
    // Java `Item.addToTradeList`'s `(MAX_ADENA / count) < price` per-line
    // guard, then the running total seeded with the seller's held adena
    // (`totalCost = player.getAdena()` — Java counts the coins already in the
    // pocket toward the cap). CT_0 refuses either overflow with
    // `YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT`.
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
    // Java broadcasts `ExPrivateStoreSetWholeMsg` for a package store and
    // `PrivateStoreMsgSell` for a normal one — the two title packets the client
    // renders above the seller's head.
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

/// `RequestPrivateStoreBuy`: a customer buys items from `seller`'s store —
/// items move seller→buyer, adena buyer→seller. The store closes when emptied.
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
    // Java `RequestPrivateStoreBuy`: a cursed wielder can't buy from a store.
    if crate::game_loop::items::cursed_weapon::is_cursed(world, buyer) {
        return;
    }
    let seller = pkt.target_object_id;
    if seller == buyer
        || !world
            .objects
            .get_component::<crate::model::Player>(&seller)
            .is_some_and(|p| is_sell_store(p.store_type))
    {
        return;
    }
    // Java `isInsideRadius3D(storePlayer, INTERACTION_DISTANCE)`.
    if !crate::geo::distance::within_3d(
        world,
        buyer,
        seller,
        crate::game_loop::combat::target::INTERACTION_DISTANCE,
    ) {
        return;
    }
    // Java: a package store is all-or-nothing — asking for fewer lines than it
    // holds is treated as a bot signature and punished.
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
    // CT_0 counts every line on its own, so a line repeated in the packet was
    // priced twice; here repeats of one store line are merged first, then
    // capped to what the store offers and the seller still holds.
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
        let n = count.min(line.count).min(held);
        if n <= 0 {
            continue;
        }
        // `(MAX_ADENA / itemCount) < price` and the running total: Java locks
        // the store; refusing the purchase is enough here.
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
    // Move the items seller → buyer; the buyer pays for what actually moved.
    let mut paid: i64 = 0;
    for &(obj_id, _item_id, n, price) in &buys {
        if !inventory::transfer_item(world, seller, buyer, obj_id, n) {
            continue;
        }
        paid += price * n;
        if let Some(store) = world.objects.get_component_mut::<PrivateStore>(&seller) {
            if let Some(line) = store.items.iter_mut().find(|s| s.object_id == obj_id) {
                line.count -= n;
            }
            store.items.retain(|s| s.count > 0);
        }
    }
    // Adena buyer → seller.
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
    // Java `RequestPrivateStoreBuy`: `onTransaction(storePlayer, itemCount == 0,
    // false)` — an unattended shop's rows follow every sale.
    super::offline_trade::on_transaction(world, seller);
}

// --- helpers ---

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
    // CT_0 sends `PrivateStoreMsgSell` for a package store too (there is
    // no separate whole-store title packet in Interlude).
    let _ = packaged;
    let packet = sp::msg_sell(owner, title);
    broadcast::broadcast_including_self(world, owner, &packet);
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
}

/// Clear the store, drop the store byte, and re-broadcast.
/// `setPrivateStoreType(NONE)` from outside the store handlers — the seated
/// shopkeeper who just took a hit (Java `PlayerStatus.reduceHp`). Routes to
/// whichever store kind is actually open so the right close packet goes out.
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
    // Java `Player.setPrivateStoreType(NONE)` → `OFFLINE_DISCONNECT_FINISHED`:
    // an unattended shop that sold out leaves the world.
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

// ---------------------------------------------------------------------------
// Private BUY stores (`PrivateStoreType.BUY`)
// ---------------------------------------------------------------------------
//
// The mirror image of the sell store: the owner posts what they *want* and
// sits on the adena; a customer walks up and sells into it. The wanted lines
// are keyed by item id (the owner holds nothing yet), and the owner's adena is
// checked when the store opens and again per sale — Java re-checks because the
// owner can spend elsewhere while the store stands.

use crate::game_loop::space::position::region_cell_of;
use crate::model::components::commerce::{PrivateBuyStore, WantedItem};

const STORE_TYPE_BUY: u8 = 3;
const STORE_TYPE_BUY_MANAGE: u8 = 4;
/// CT_0 `Inventory.MAX_ADENA` (`MaxAdena` default 2 000 000 000 — Interlude
/// adena amounts are `int` on the wire).
const MAX_ADENA: i64 = 2_000_000_000;

/// `RequestPrivateStoreManageBuy` → `Player.tryOpenPrivateBuyStore`:
/// open the setup window (the owner's inventory as a price reference, plus
/// whatever is already on the wanted list) and flag them BUY_MANAGE.
pub(crate) fn open_manage_buy(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    if !can_open_private_store(world, client_id, owner) {
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    // Java: an already-open buy store is torn down first (`setPrivateStoreType
    // (NONE)`), so re-opening the manage window closes the live store.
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

/// Re-send `PrivateStoreManageListBuy` **without** touching the store type —
/// what Java does on every `SetPrivateStoreListBuy` refusal (the player is
/// already in BUY_MANAGE from opening the window).
fn send_manage_buy_window(world: &mut World, client_id: u32) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let packet = {
        let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
            return;
        };
        // CT_0 `getUniqueItems(false, true, true, false)`: one row per item id,
        // no adena, available (untradable/quest items left out) items only.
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

/// `SetPrivateStoreListBuy`: open the store for business. Java's gates,
/// in order — combat/duel, the store limit, per-line and total price overflow,
/// and "can you actually afford everything you just asked for".
pub(crate) fn handle_set_list_buy(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let Some(lines) = cp::commerce::PrivateStoreItemList::read_set_list_buy(body) else {
        // Java: a malformed list drops the store type back to NONE.
        close_buy_store(world, owner);
        return;
    };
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
        // `(MAX_ADENA / count) < price` — the per-line overflow guard; either
        // overflow punishes (Java `handleIllegalPlayerAction`).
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
    // Java `sitDown()` then broadcasts the type + the title.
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

/// `SetPrivateStoreMsgBuy` / `SetPrivateStoreMsgSell`: name the
/// store. The title is kept on the component and re-broadcast.
pub(crate) fn handle_set_msg(world: &mut World, client_id: u32, body: &[u8], buy: bool) {
    let Some(owner) = player_of(world, client_id) else {
        return;
    };
    let title = commons::network::PacketReader::new(body)
        .read_string()
        .unwrap_or_default();
    // Java `MAX_MSG_LENGTH = 29` — an over-long title punishes.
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

/// A customer clicked a buy-store owner: show them what is wanted. CT_0
/// (`TradeList.getAvailableItems(inventory)`) lists **every** wanted line,
/// each adjusted to the viewer's bag: the object id / enchant of their first
/// unequipped matching item and `count = min(held, wanted)`, or count 0 (and
/// object id 0) when they hold none.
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
                                && inv.paperdoll_slot_of(it.object_id).is_none()
                        })
                        .copied()
                });
            match held {
                Some(it) => {
                    line.item.object_id = it.object_id;
                    line.item.enchant_level = it.enchant_level;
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

/// `RequestPrivateStoreSell`: the customer hands items over and takes
/// the owner's adena. Items customer → owner, adena owner → customer; the
/// store closes once every line is filled.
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
    // Java `RequestPrivateStoreSell`: nor sell into a buy-store.
    if crate::game_loop::items::cursed_weapon::is_cursed(world, seller) {
        return;
    }
    let owner = pkt.store_player;
    if owner == seller
        || world
            .objects
            .get_component::<crate::model::Player>(&owner)
            .map(|p| p.store_type)
            != Some(STORE_TYPE_BUY)
    {
        return;
    }
    // Java `isInsideRadius3D(storePlayer, INTERACTION_DISTANCE)`.
    if !crate::game_loop::combat::target::can_interact(world, seller, owner) {
        return;
    }

    // CT_0 `TradeList.privateStoreSell`: each line is settled on its own
    // against the live wanted list, and the owner pays only for what moved.
    let mut paid: i64 = 0;
    for line in &pkt.items {
        let Some(wanted_count) = world
            .objects
            .get_component::<PrivateBuyStore>(&owner)
            .and_then(|store| {
                store
                    .items
                    .iter()
                    .find(|w| w.item_id == line.item_id && w.price == line.price)
            })
            .map(|w| w.count)
        else {
            continue;
        };
        let n = line.count.min(wanted_count);
        if n <= 0 {
            continue;
        }
        // Java `TradeList.privateStoreSell`: `if (!oldItem.isTradeable())
        // return null` — an untradable item can't be sold into a buy store
        // either, whatever the store advertises.
        if world
            .data
            .item_data
            .get(line.item_id)
            .is_some_and(|t| !t.is_tradable())
        {
            continue;
        }
        // The two overflow guards lock the store in Java; this sale stops.
        let paid_after = paid.saturating_add(n.saturating_mul(line.price));
        if MAX_ADENA / n < line.price || paid_after > MAX_ADENA {
            break;
        }
        if inventory::adena(world, owner) < paid_after {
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
        let Some(object_id) = sellable_instance(world, seller, line.object_id, line.item_id, n)
        else {
            continue;
        };
        // The owner receives the seller's own instance, enchant and all; the
        // enchant a client claims for a wanted line plays no part.
        if !inventory::transfer_item(world, seller, owner, object_id, n) {
            continue;
        }
        paid = paid_after;
        if let Some(store) = world.objects.get_component_mut::<PrivateBuyStore>(&owner) {
            // By price too, as above: a store may want one item at two prices.
            if let Some(w) = store
                .items
                .iter_mut()
                .find(|w| w.item_id == line.item_id && w.price == line.price)
            {
                w.count -= n;
            }
            store.items.retain(|w| w.count > 0);
        }
    }
    if paid == 0 {
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    // Adena owner → seller.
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
    // `RequestPrivateStoreSell`'s `onTransaction(storePlayer, …)`.
    super::offline_trade::on_transaction(world, owner);
}

/// The seller's instance a buy-store line takes `count` from: the one the
/// client named, or else (CT_0: "private store - buy use same objectId for
/// buying several non-stackable items") the first other instance of the item
/// that can cover it. Equipped items are never sold, nor an augmented one while
/// `AltAllowAugmentTrade` forbids it.
fn sellable_instance(
    world: &World,
    seller: i32,
    named_object_id: i32,
    item_id: i32,
    count: i64,
) -> Option<i32> {
    let inv = world.objects.get_component::<Inventory>(&seller)?;
    let can_sell = |it: &&ItemInstance| {
        it.item_id == item_id
            && it.count >= count
            && inv.paperdoll_slot_of(it.object_id).is_none()
            && crate::game_loop::items::augment_trade_allowed(world, it)
    };
    inv.by_object_id(named_object_id)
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

/// The wanted lines as packet rows. The item block wants an instance, so each
/// line is described by a synthetic one (object id 0 — nothing owns it yet).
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
                        item: instance(0, w.item_id, w.count, 0),
                        template: t,
                        price: w.price,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `Player.getPrivateBuyStoreLimit()` — 5 lines for a Dwarf, 4 for everyone
/// else on this dist.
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
    super::offline_trade::on_store_type_cleared(world, owner);
}

/// Java `Player.canOpenPrivateStore` — the shared gate on every
/// `tryOpenPrivateXStore`. Its first half is the `Custom/PrivateStoreRange.ini`
/// spacing rule: nothing within 1000 units may have a **minimum shop distance**
/// that the owner is standing inside. Java gets that number from
/// `getMinShopDistance()`, which is `ShopMinRangeFromNpc` for any NPC and
/// `ShopMinRangeFromPlayer` for a player **only while seated** — i.e. one who
/// already has a store up — so the rule spaces shops apart rather than blocking
/// on any passer-by.
///
/// The second half is the state check, `isInsideZone(NO_STORE)` included: 18
/// zones on this dist forbid a shop outright, and Java answers that leg with
/// its own message before the generic refusal.
pub(crate) fn can_open_private_store(world: &World, client_id: u32, owner: i32) -> bool {
    // Java `!_isSellingBuffs` — a buff shop and an ordinary store are mutually
    // exclusive, and both ride the same `PACKAGE_SELL` store type.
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
        // Java sweeps `getVisibleObjectsInRange(this, Creature.class, 1000)`;
        // the port's equivalent neighbourhood is the 3×3 region block, the same
        // sweep the NPC AI uses for its own range queries.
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
            // `Player.getMinShopDistance()` is non-zero only while seated.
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
    // `isInsideZone(ZoneId.NO_STORE)`. Java's callers re-test the zone after a
    // refusal purely to pick the message; testing it here and sending the
    // message on the spot is the same behaviour with one lookup.
    if in_no_store_zone(world, owner) {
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

/// Java `isInsideZone(ZoneId.NO_STORE)` for a player, by position.
pub(crate) fn in_no_store_zone(world: &World, owner: i32) -> bool {
    maybe_position(world, owner)
        .is_some_and(|pos| world.data.zone_data.in_no_store_zone(pos.x, pos.y, pos.z))
}

/// The checks CT_0 `SetPrivateStoreListSell` / `SetPrivateStoreListBuy` make
/// when the owner confirms the list. The setup window leaves the owner free to
/// walk, so passing them when it opened proves nothing: they may have entered
/// a no-store zone, a fight or an olympiad match since. Tells the owner why
/// when it refuses.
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
