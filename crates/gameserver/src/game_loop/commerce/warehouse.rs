//! Warehouse windows (`PrivateWarehouse`/`ClanWarehouse` bypass +
//! `SendWareHouse*List`): open the deposit/withdraw windows and move items
//! between the player's [`Inventory`] and the active [`Warehouse`].
//!
//! Two warehouses share this code, distinguished by the player's
//! [`ActiveWarehouse`] (set by the bypass, since the client packets carry no
//! type): the personal warehouse is a `Warehouse` component on the player; the
//! clan warehouse lives on [`Clan`](crate::model::clan::Clan) in `world.clans`
//! and is shared by every online member. Both persist — the personal one via
//! `net::build_save_data`, the clan one via [`persist_clan_warehouse`] on every
//! change.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{player_of, send_sm_bare_to_client};
use crate::model::Player;
use crate::model::components::commerce::ActiveWarehouse;
use crate::model::inventory::{Freight, Inventory, ItemInstance, Warehouse};
use crate::network::client_packets as cp;
use crate::network::server_packets as sp;
use crate::session::ClientSession;
use crate::world::World;

/// The container the player's [`ActiveWarehouse`] currently points at — the
/// personal warehouse (a player component), the shared clan warehouse (in
/// `world.clans`), or the freight (another player component).
#[derive(Clone, Copy, PartialEq, Eq)]
enum WhTarget {
    Private,
    Clan(i32),
    Freight,
}

/// Resolve the active-warehouse target. A `Clan` selection with no (valid) clan
/// falls back to the personal warehouse.
fn target(world: &World, player_oid: i32) -> WhTarget {
    match world
        .objects
        .get_component::<ActiveWarehouse>(&player_oid)
        .copied()
        .unwrap_or_default()
    {
        ActiveWarehouse::Private => WhTarget::Private,
        ActiveWarehouse::Freight => WhTarget::Freight,
        ActiveWarehouse::Clan => world
            .objects
            .get_component::<Player>(&player_oid)
            .map(|p| p.clan_id)
            .filter(|&c| c != 0 && world.clans.contains_key(&c))
            .map(WhTarget::Clan)
            .unwrap_or(WhTarget::Private),
    }
}

/// Read-only view of the target container's inner item list.
fn container_ref(world: &World, player_oid: i32, target: WhTarget) -> Option<&Inventory> {
    match target {
        WhTarget::Private => world
            .objects
            .get_component::<Warehouse>(&player_oid)
            .map(|w| &w.0),
        WhTarget::Clan(clan_id) => world.clans.get(&clan_id).map(|c| &c.warehouse.0),
        WhTarget::Freight => world
            .objects
            .get_component::<Freight>(&player_oid)
            .map(|f| &f.0),
    }
}

/// `whType` in the list packets (CT_0: `PRIVATE=1`, `CLAN=2`, `FREIGHT=4`).
fn wh_type(target: WhTarget) -> i16 {
    match target {
        WhTarget::Clan(_) => sp::WH_TYPE_CLAN,
        WhTarget::Private => sp::WH_TYPE_PRIVATE,
        WhTarget::Freight => sp::WH_TYPE_FREIGHT,
    }
}

/// Mark the player's active warehouse (the bypass sets this before opening a
/// window; the deposit/withdraw handlers read it).
pub(crate) fn set_active(world: &mut World, player_oid: i32, active: ActiveWarehouse) {
    world.objects.add_components(&player_oid, active);
}

/// `ClanWarehouse` bypass (`depositc`/`withdrawc`): gate on clan membership,
/// clan level ≥ 1, and — for withdraw — on
/// `AltMembersCanWithdrawFromClanWH`, then set the active warehouse to the
/// clan one and open the window. `player_oid` doubles as the char id
/// (persistent object ids).
///
/// The withdraw gate is **not** "privilege, or nothing". Java's two branches
/// are: with the key **on**, the `CL_VIEW_WAREHOUSE` privilege; with it
/// **off** — which is what this dist ships — only the **clan leader** may
/// withdraw at all, privilege or not. The port used to implement the *on*
/// branch unconditionally, so any member holding the privilege could empty the
/// clan warehouse on a server configured to forbid exactly that.
pub(crate) fn open_clan(world: &mut World, client_id: u32, player_oid: i32, withdraw: bool) {
    let Some(player) = world.objects.get_component::<Player>(&player_oid) else {
        return;
    };
    let clan_id = player.clan_id;
    let privs = player.clan_privs;
    if clan_id == 0 {
        return; // not in a clan
    }
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if clan.level == 0 {
        return; // "only clans of level 1+ can use a clan warehouse"
    }
    if withdraw && !may_withdraw_from_clan(world, clan, player_oid, privs) {
        return;
    }
    set_active(world, player_oid, ActiveWarehouse::Clan);
    if withdraw {
        open_withdraw_window(world, client_id);
    } else {
        open_deposit_window(world, client_id);
    }
}

/// The clan-warehouse withdraw right: with `AltMembersCanWithdrawFromClanWH`
/// on, the `CL_VIEW_WAREHOUSE` privilege; off (this dist), the leader only.
fn may_withdraw_from_clan(
    world: &World,
    clan: &crate::model::clan::Clan,
    player_oid: i32,
    privs: i32,
) -> bool {
    if world.cfg.character.alt_members_can_withdraw_from_clan_wh {
        clan.has_privilege(player_oid, privs, crate::model::clan::CL_VIEW_WAREHOUSE)
    } else {
        clan.leader_id == player_oid
    }
}

/// CT_0 `SendWareHouseDepositList` / `SendWareHouseWithDrawList`: the player's
/// last folk NPC must be a warehouse keeper (`Npc.isWarehouse`: the
/// `Warehouse` and `ClanHallManager` types) they can still talk to, so a
/// window opened once cannot be used from afar. A GM is exempt.
fn keeper_in_reach(world: &World, player_oid: i32) -> bool {
    if world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.is_gm(&world.data))
    {
        return true;
    }
    let Some(npc_oid) = world
        .objects
        .get_component::<crate::model::components::player::LastFolkNpc>(&player_oid)
        .map(|npc| npc.0)
    else {
        return false;
    };
    let is_keeper = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .is_some_and(|t| matches!(t.type_name.as_str(), "Warehouse" | "ClanHallManager"));
    is_keeper && crate::game_loop::combat::target::can_interact(world, player_oid, npc_oid)
}

/// Refuse a deposit or withdrawal made away from the keeper, telling the
/// player why. Returns whether the keeper is in reach.
fn require_keeper(world: &mut World, client_id: u32, player_oid: i32) -> bool {
    if keeper_in_reach(world, player_oid) {
        return true;
    }
    send_sm_bare_to_client(
        world,
        client_id,
        sp::sm_ids::YOU_FAILED_AT_SENDING_THE_PACKAGE_BECAUSE_YOU_ARE_TOO_FAR_FROM_THE_WAREHOUSE,
    );
    false
}

/// CT_0 `SendWareHouseDepositList`'s fee: 30 adena per item deposited.
const DEPOSIT_FEE_PER_ITEM: i64 = 30;

/// `DepositP`/`DepositC` — show the deposit window (the inventory items that
/// can go in).
pub(crate) fn open_deposit_window(world: &mut World, client_id: u32) {
    // Java's warehouse bypass handlers call `setInventoryBlockingStatus(true)`
    // before showing the window, same reason as the merchant list.
    if let Some(oid) = world.player_oid(client_id) {
        inventory::block_inventory(world, oid);
    }
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    let tgt = target(world, player_oid);
    let Some(inv) = world.objects.get_component::<Inventory>(&player_oid) else {
        return;
    };
    // Depositable = not equipped (Java `getAvailableItems`).
    let items: Vec<(
        &ItemInstance,
        &crate::data::item_data::template::ItemTemplate,
    )> = inv
        .unequipped_with_templates(&world.data.item_data)
        .collect();
    let packet =
        sp::warehouse_deposit_list(wh_type(tgt), inventory::adena(world, player_oid), &items);
    send_to_client(world, client_id, packet);
}

/// CT_0 `PlayerFreight.getFreightLocation(npc)`: packages are collected at
/// the warehouse they were sent from, identified by the keeper's town, or by
/// the keeper's NPC id outside towns; 0 when there is no keeper.
fn freight_location_of(world: &World, npc_oid: i32) -> i32 {
    let Some(npc_id) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .map(|n| n.npc_id)
    else {
        return 0;
    };
    crate::game_loop::space::position::maybe_position(world, npc_oid)
        .and_then(|p| world.data.zone_data.town_at(p.x, p.y, p.z))
        .map_or(npc_id, |town| town.town_id)
}

/// The freight location of the player's last warehouse keeper
/// (`getLastFolkNPC()`).
fn player_freight_location(world: &World, player_oid: i32) -> i32 {
    world
        .objects
        .get_component::<crate::model::components::player::LastFolkNpc>(&player_oid)
        .map_or(0, |&crate::model::components::player::LastFolkNpc(npc)| freight_location_of(world, npc))
}

/// `WithdrawP`/`WithdrawC`/`package_withdraw` — show the withdraw window (the
/// active container's contents; for the freight, only the packages waiting at
/// this warehouse).
pub(crate) fn open_withdraw_window(world: &mut World, client_id: u32) {
    // Java's warehouse bypass handlers call `setInventoryBlockingStatus(true)`
    // before showing the window, same reason as the merchant list.
    if let Some(oid) = world.player_oid(client_id) {
        inventory::block_inventory(world, oid);
    }
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    let tgt = target(world, player_oid);
    let Some(container) = container_ref(world, player_oid, tgt) else {
        return;
    };
    let location = player_freight_location(world, player_oid);
    let freight = world.objects.get_component::<Freight>(&player_oid);
    let items: Vec<(
        &ItemInstance,
        &crate::data::item_data::template::ItemTemplate,
    )> = container
        .items()
        .iter()
        .filter(|it| {
            !matches!(tgt, WhTarget::Freight)
                || freight.is_none_or(|f| f.is_collectable_at(it.object_id, location))
        })
        .filter_map(|it| world.data.item_data.get(it.item_id).map(|t| (it, t)))
        .collect();
    let packet =
        sp::warehouse_withdrawal_list(wh_type(tgt), inventory::adena(world, player_oid), &items);
    send_to_client(world, client_id, packet);
}

/// `Freight` bypass (`package_withdraw`): set the active warehouse to the
/// player's freight and open the withdraw window (Java `Freight.useBypass`,
/// the withdraw half). The send half — `package_deposit` → `PackageToList` →
/// `RequestPackageSend`, which needs the account's character list and writes to
/// a possibly-offline recipient's freight — is not yet wired.
pub(crate) fn open_freight_withdraw(world: &mut World, client_id: u32) {
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    // CT_0 `Freight`: an empty freight answers `NO_PACKAGES_HAVE_ARRIVED`.
    if world
        .objects
        .get_component::<Freight>(&player_oid)
        .is_none_or(|f| f.0.items().is_empty())
    {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::NO_PACKAGES_HAVE_ARRIVED);
        return;
    }
    let location = player_freight_location(world, player_oid);
    if world
        .objects
        .get_component::<Freight>(&player_oid)
        .is_some_and(|f| !f.has_packages_at(location))
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE,
        );
        return;
    }
    set_active(world, player_oid, ActiveWarehouse::Freight);
    open_withdraw_window(world, client_id);
}

/// `SendWareHouseDepositList`: move the named items inventory → warehouse.
pub(crate) fn handle_deposit(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::WarehouseItemList::read(body) else {
        return;
    };
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    if !require_keeper(world, client_id, player_oid) {
        return;
    }
    if crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, player_oid) {
        return;
    }
    // Java's "Item Max Limit Check": count the slots this deposit needs — one
    // per unit for a non-stackable, one for a stackable the warehouse doesn't
    // hold yet — against the active container's cap, refusing the whole list
    // with SM 1036. A line naming an item the player doesn't hold (or not that
    // many) drops the whole list; one that may not be deposited takes no slot
    // and no fee, and is skipped by the transfer as well.
    let tgt = target(world, player_oid);
    let mut fee: i64 = 0;
    let mut adena_left = inventory::adena(world, player_oid);
    {
        let limit = warehouse_limit(world, player_oid, tgt);
        let mut slots: i64 = 0;
        for &(obj_id, count) in &pkt.items {
            let Some(item) = world
                .objects
                .get_component::<Inventory>(&player_oid)
                .and_then(|inv| inv.by_object_id(obj_id))
                .copied()
                .filter(|it| count >= 0 && it.count >= count)
            else {
                return;
            };
            if !depositable(world, player_oid, &item, tgt) {
                continue;
            }
            fee += DEPOSIT_FEE_PER_ITEM;
            if item.item_id == ADENA_ID {
                adena_left -= count;
            }
            let item_id = item.item_id;
            let stackable = world
                .data
                .item_data
                .get(item_id)
                .is_some_and(|t| t.is_stackable);
            if !stackable {
                slots += count.max(1);
            } else if container_ref(world, player_oid, tgt)
                .is_none_or(|c| !c.items().iter().any(|i| i.item_id == item_id))
            {
                slots += 1;
            }
        }
        let used = container_ref(world, player_oid, tgt).map_or(0, |c| c.items().len()) as i64;
        if used + slots > i64::from(limit) {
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
    }
    if adena_left < fee {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        return;
    }
    if fee > 0
        && let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid)
    {
        inv.remove_item(ADENA_ID, fee);
    }
    let mut moved = false;
    for (obj_id, count) in pkt.items {
        moved |= transfer(world, player_oid, obj_id, count, true);
    }
    if moved {
        persist_target(world, player_oid);
    }
    inventory::send_inventory_item_list(world, player_oid);
    open_deposit_window(world, client_id);
}

/// The active container's slot cap: the private warehouse finalizes the
/// dwarf/non-dwarf base through `Stat::StoragePrivate` (Expand Warehouse);
/// clan warehouse and freight carry their config/Java constants (matching
/// `ex_storage_max_count`'s reporting).
fn warehouse_limit(world: &World, player_oid: i32, tgt: WhTarget) -> i32 {
    match tgt {
        WhTarget::Clan(_) => world.cfg.character.warehouse_slots_clan,
        WhTarget::Freight => 200,
        WhTarget::Private => {
            let (race, mods) = (
                world
                    .objects
                    .get_component::<Player>(&player_oid)
                    .map_or(0, |p| p.race),
                world
                    .objects
                    .get_component::<crate::model::components::stats::StatModifiers>(&player_oid),
            );
            let base = if race == crate::enums::Race::Dwarf as i32 {
                world.cfg.character.warehouse_slots_dwarf
            } else {
                world.cfg.character.warehouse_slots_no_dwarf
            };
            mods.map_or(base, |m| {
                crate::model::stat_finalize::finalize(
                    m,
                    crate::model::stats::Stat::StoragePrivate,
                    f64::from(base),
                ) as i32
            })
        }
    }
}

/// `SendWareHouseWithDrawList`: move the named items warehouse → inventory.
pub(crate) fn handle_withdraw(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::WarehouseItemList::read(body) else {
        return;
    };
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    if !require_keeper(world, client_id, player_oid) {
        return;
    }
    if crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, player_oid) {
        return;
    }
    let tgt = target(world, player_oid);
    // The withdraw right is checked again here, not only when the window
    // opens: a member can still hold a window opened before losing it.
    if let WhTarget::Clan(clan_id) = tgt {
        let privs = world
            .objects
            .get_component::<Player>(&player_oid)
            .map_or(0, |p| p.clan_privs);
        let allowed = world
            .clans
            .get(&clan_id)
            .is_some_and(|clan| may_withdraw_from_clan(world, clan, player_oid, privs));
        if !allowed {
            if !world.cfg.character.alt_members_can_withdraw_from_clan_wh {
                send_sm_bare_to_client(
                    world,
                    client_id,
                    sp::sm_ids::ITEMS_LEFT_AT_THE_CLAN_HALL_WAREHOUSE_CAN_ONLY_BE_RETRIEVED_BY_THE_CLAN_LEADER_DO_YOU_WANT_TO_CONTINUE,
                );
            }
            return;
        }
    }
    // CT_0: freight packages are collected at the warehouse they were sent
    // from.
    if matches!(tgt, WhTarget::Freight) {
        let location = player_freight_location(world, player_oid);
        let elsewhere = world.objects.get_component::<Freight>(&player_oid).is_some_and(|f| {
            pkt.items.iter().any(|&(obj_id, _)| {
                f.0.by_object_id(obj_id).is_some() && !f.is_collectable_at(obj_id, location)
            })
        });
        if elsewhere {
            send_sm_bare_to_client(
                world,
                client_id,
                sp::sm_ids::THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE,
            );
            return;
        }
    }
    // Java's first pass: every requested line must exist in the warehouse with
    // enough count — a miss punishes and drops the whole batch.
    let all_present = pkt.items.iter().all(|&(obj_id, count)| {
        container_ref(world, player_oid, tgt).is_some_and(|c| {
            c.items()
                .iter()
                .any(|it| it.object_id == obj_id && it.count >= count)
        })
    });
    if !all_present {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            player_oid,
            &format!("Player {player_oid} tried to withdraw non-existent item from warehouse."),
        );
        return;
    }
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for &(obj_id, count) in &pkt.items {
        let Some(item_id) = container_ref(world, player_oid, tgt)
            .and_then(|c| c.by_object_id(obj_id))
            .map(|it| it.item_id)
        else {
            continue;
        };
        if let Some(t) = world.data.item_data.get(item_id) {
            weight = weight.saturating_add(count.saturating_mul(i64::from(t.weight)));
        }
        slots += crate::game_loop::stats::weight::slots_needed(world, player_oid, item_id, count);
    }
    if !crate::game_loop::stats::weight::validate_capacity(world, player_oid, slots) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::YOUR_INVENTORY_IS_FULL);
        return;
    }
    if !crate::game_loop::stats::weight::validate_weight(world, player_oid, weight) {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT,
        );
        return;
    }
    let mut moved = false;
    for (obj_id, count) in pkt.items {
        moved |= transfer(world, player_oid, obj_id, count, false);
    }
    if moved {
        persist_target(world, player_oid);
    }
    inventory::send_inventory_item_list(world, player_oid);
    open_withdraw_window(world, client_id);
}

/// `Item.isDepositable(isPrivateWareHouse)` for an inventory item: never
/// equipped, never a quest item, and `is_depositable="false"` items are refused
/// outright. A **private** warehouse is the one place a bound (untradable)
/// item may be stored. The clan warehouse and freight also refuse untradable,
/// augmented (unless `AltAllowAugmentTrade`) and shadow items.
fn depositable(world: &World, player_oid: i32, item: &ItemInstance, tgt: WhTarget) -> bool {
    let equipped = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .is_some_and(|inv| inv.paperdoll_slot_of(item.object_id).is_some());
    let is_private = tgt == WhTarget::Private;
    let is_shadow_item = item.mana_left >= 0;
    !equipped
        && (is_private
            || (!is_shadow_item && crate::game_loop::items::augment_trade_allowed(world, item)))
        && world
            .data
            .item_data
            .get(item.item_id)
            .is_none_or(|t| !t.is_quest_item && t.is_depositable(is_private))
}

/// Move `count` of the instance `obj_id` between the inventory and the active
/// warehouse (CT_0 `transferItem`, which moves the item object itself, so the
/// enchant, augmentation and mana go with it). `deposit` = inventory →
/// warehouse, else warehouse → inventory. Refuses a count the source doesn't
/// hold, like CT_0's `checkItemManipulation`, so a line repeated in one packet
/// moves only once. Returns whether anything moved.
fn transfer(world: &mut World, player_oid: i32, obj_id: i32, count: i64, deposit: bool) -> bool {
    if count <= 0 {
        return false;
    }
    let tgt = target(world, player_oid);
    if deposit {
        let Some(item) = world
            .objects
            .get_component::<Inventory>(&player_oid)
            .and_then(|inv| inv.by_object_id(obj_id))
            .copied()
        else {
            return false;
        };
        if !depositable(world, player_oid, &item, tgt) {
            return false;
        }
        // CT_0 `ItemContainer.transferItem`: a deposited augmented item's bonus
        // comes off the player (a no-op unless it was on).
        if item.augmentation_id != 0 {
            crate::game_loop::stats::options::remove_item_options(world, player_oid, obj_id);
        }
    }
    let Some(new_object_id) = world.alloc_object_id() else {
        return false;
    };

    // The clan warehouse lives in `world.clans` (a different field from
    // `world.objects`), so its borrow splits cleanly from the inventory's; the
    // personal warehouse and freight are components on the same object,
    // needing `get_many_mut`.
    match tgt {
        WhTarget::Clan(clan_id) => {
            let World {
                objects,
                clans,
                data,
                ..
            } = world;
            let (Some(inv), Some(clan)) = (
                objects.get_component_mut::<Inventory>(&player_oid),
                clans.get_mut(&clan_id),
            ) else {
                return false;
            };
            let catalog = &data.item_data;
            move_between(
                inv,
                &mut clan.warehouse.0,
                catalog,
                obj_id,
                count,
                new_object_id,
                deposit,
            )
        }
        WhTarget::Private => {
            let catalog = &world.data.item_data;
            let Some((mut inv, mut wh)) = world
                .objects
                .get_many_mut::<(&mut Inventory, &mut Warehouse)>(&player_oid)
            else {
                return false;
            };
            move_between(
                &mut inv,
                &mut wh.0,
                catalog,
                obj_id,
                count,
                new_object_id,
                deposit,
            )
        }
        WhTarget::Freight => {
            let catalog = &world.data.item_data;
            let Some((mut inv, mut fr)) = world
                .objects
                .get_many_mut::<(&mut Inventory, &mut Freight)>(&player_oid)
            else {
                return false;
            };
            move_between(
                &mut inv,
                &mut fr.0,
                catalog,
                obj_id,
                count,
                new_object_id,
                deposit,
            )
        }
    }
}

/// Move `count` of `obj_id` between the inventory and a warehouse-side
/// container, in the direction `deposit` names. Returns whether it moved.
fn move_between(
    inv: &mut Inventory,
    container: &mut Inventory,
    catalog: &crate::data::item_data::ItemData,
    obj_id: i32,
    count: i64,
    new_object_id: i32,
    deposit: bool,
) -> bool {
    let (source, destination) = if deposit {
        (inv, container)
    } else {
        (container, inv)
    };
    let Some((_, moved)) = source.split_off(obj_id, count, new_object_id) else {
        return false;
    };
    destination.receive(catalog, moved);
    true
}

/// Flush the active container after a change. The clan warehouse persists on
/// its own DB path (a shared, possibly-offline owner); the personal warehouse
/// and freight ride the player's memory-first autosave, so they need no
/// immediate flush here.
fn persist_target(world: &World, player_oid: i32) {
    if let WhTarget::Clan(clan_id) = target(world, player_oid) {
        persist_clan_warehouse(world, clan_id);
    }
}

/// Emit a `StoreClanWarehouse` DB command for `clan_id`'s current contents
/// (fire-and-forget delete-then-reinsert, mirroring the player item save).
pub(crate) fn persist_clan_warehouse(world: &World, clan_id: i32) {
    if let Some(clan) = world.clans.get(&clan_id) {
        let items = clan.warehouse.to_rows_clan();
        let _ = world
            .db
            .send(crate::db::DbCommand::StoreClanWarehouse { clan_id, items });
    }
}

// ---------------------------------------------------------------------------
// Freight send — `package_deposit` → `PackageToList` → `RequestPackageSendable
// ItemList` → `RequestPackageSend` (Java `bypasshandlers/Freight` + the two
// `RequestPackage*` packets).
// ---------------------------------------------------------------------------

/// `bypasshandlers/Freight`'s `package_deposit`: offer the account's other
/// characters as freight recipients. Java refuses when the account has none.
pub(crate) fn open_freight_send(world: &mut World, client_id: u32) {
    let chars = account_chars(world, client_id);
    let packet = if chars.is_empty() {
        sp::system_message_with(sp::sm_ids::THAT_CHARACTER_DOES_NOT_EXIST, &[])
    } else {
        sp::package_to_list(&chars)
    };
    send_to_client(world, client_id, packet);
}

/// What may ride the freight. CT_0 Interlude gates on the item being
/// tradeable and not a quest item (`RequestPackageSend.java`: `!isTradeable()
/// || isQuestItem()` refuses a line; the window is
/// `getAvailableItems(true, false, false)`, which is the same tradeable /
/// non-quest filter) — not on Classic's `is_freightable`, which no CT_0 item
/// declares.
fn freight_cargo(
    world: &World,
    item: &ItemInstance,
    t: &crate::data::item_data::template::ItemTemplate,
) -> bool {
    t.is_tradable() && !t.is_quest_item && crate::game_loop::items::augment_trade_allowed(world, item)
}

/// `RequestPackageSendableItemList`: the sender's freightable items, for
/// the recipient they picked. Java sends the window for any object id; the
/// recipient is validated when the send actually arrives.
pub(crate) fn handle_package_sendable_list(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(recipient) = commons::network::PacketReader::new(body).read_i32() else {
        return;
    };
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    let Some(inv) = world.objects.get_component::<Inventory>(&player_oid) else {
        return;
    };
    let items: Vec<(
        &ItemInstance,
        &crate::data::item_data::template::ItemTemplate,
    )> = inv
        .unequipped_with_templates(&world.data.item_data)
        .filter(|(it, t)| freight_cargo(world, it, t))
        .collect();
    let packet = sp::package_sendable_list(recipient, inv.adena(), &items);
    send_to_client(world, client_id, packet);
}

/// `RequestPackageSend`: freight the listed items to another character
/// on the account. Java's gate ladder, in order — the recipient must be one of
/// the account's characters, the freight NPC must be in range, a negative
/// karma is refused (`AltKarmaPlayerCanUseWarehouse`), the destination
/// freight must have room, and the `FreightPrice`-per-slot fee must be paid
/// *before* anything moves.
///
/// The recipient is usually **offline**, so the items are written straight to
/// their `items` rows (`loc = FREIGHT`) through the DB thread. When they happen
/// to be online, their live `Freight` component is updated instead — writing
/// both would double the delivery, since a component flushes on its own.
pub(crate) fn handle_package_send(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((recipient, lines)) = read_package_send(body) else {
        return;
    };
    let Some(player_oid) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    if crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, player_oid) {
        return;
    }
    if !account_chars(world, client_id)
        .iter()
        .any(|(id, _)| *id == recipient)
    {
        return;
    }
    // Java: the freight manager must be the last folk NPC and in talk range.
    let manager_in_range = world
        .objects
        .get_component::<crate::model::components::player::LastFolkNpc>(&player_oid)
        .is_some_and(|&crate::model::components::player::LastFolkNpc(npc)| {
            crate::game_loop::combat::target::can_interact(world, player_oid, npc)
        });
    if !manager_in_range {
        return;
    }
    if !world.cfg.character.alt_karma_player_can_use_warehouse
        && world
            .objects
            .get_component::<Player>(&player_oid)
            .is_some_and(|p| p.karma > 0)
    {
        return;
    }

    // Resolve each line against the inventory: freightable, not equipped, held.
    // Java aborts the whole send on an invalid line. A line repeated in the
    // packet is checked against what the earlier ones already claimed, so the
    // lines together can never send more than the stack holds; a count of 0
    // sends nothing and is refused too.
    let mut moving: Vec<(i32, i32, i64, i32)> = Vec::new(); // (obj, item, count, enchant)
    {
        let Some(inv) = world.objects.get_component::<Inventory>(&player_oid) else {
            return;
        };
        for &(object_id, count) in &lines {
            let Some(item) = inv.by_object_id(object_id) else {
                return;
            };
            let freightable = world
                .data
                .item_data
                .get(item.item_id)
                .is_some_and(|t| freight_cargo(world, item, t));
            let already_claimed: i64 = moving
                .iter()
                .filter(|(o, _, _, _)| *o == object_id)
                .map(|(_, _, c, _)| *c)
                .sum();
            if !freightable
                || inv.paperdoll_slot_of(object_id).is_some()
                || count <= 0
                || already_claimed + count > item.count
            {
                return;
            }
            moving.push((object_id, item.item_id, count, item.enchant_level));
        }
    }
    if moving.is_empty() {
        return;
    }

    // Slot check against the destination freight, then the fee.
    let slots = destination_slots(world, recipient, &moving);
    if slots > world.cfg.character.freight_slots {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
        );
        return;
    }
    let fee = i64::from(world.cfg.character.freight_price) * moving.len() as i64;
    let adena_after_send: i64 = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map_or(0, |inv| inv.adena())
        - moving
            .iter()
            .filter(|(_, item_id, _, _)| *item_id == ADENA_ID)
            .map(|(_, _, count, _)| *count)
            .sum::<i64>();
    if adena_after_send < fee {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        return;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.remove_item(ADENA_ID, fee);
    }

    // Move the items out of the sender…
    let mut rows = Vec::new();
    for &(object_id, item_id, count, enchant) in &moving {
        if inventory::remove_inventory_item_change(world, player_oid, object_id, count).is_none() {
            continue;
        }
        rows.push((item_id, count, enchant));
    }
    // …and into the recipient's freight, live if they're online, else on disk,
    // each package waiting at this warehouse.
    let location = player_freight_location(world, player_oid);
    let online = crate::game_loop::helpers::client_for_player(world, recipient).is_some();
    if online {
        for &(item_id, count, enchant) in &rows {
            let Some(new_oid) = world.alloc_object_id() else {
                break;
            };
            let World { objects, data, .. } = world;
            if let Some(freight) = objects.get_component_mut::<Freight>(&recipient) {
                // `mana` -1: shadow items are not tradeable, so none rides the
                // freight.
                freight.insert_at(&data.item_data, new_oid, item_id, count, enchant, -1, location);
            }
        }
    } else {
        let mut items = Vec::new();
        for &(item_id, count, enchant) in &rows {
            let Some(object_id) = world.alloc_object_id() else {
                break;
            };
            items.push(crate::db::FreightItemRow {
                object_id,
                item_id,
                count,
                enchant_level: enchant,
                location,
            });
        }
        let _ = world.db.send(crate::db::DbCommand::AddFreightItems {
            owner_id: recipient,
            items,
        });
    }
    inventory::send_inventory_item_list(world, player_oid);
}

/// CT_0 `RequestPackageSend`'s body: the recipient's object id, then
/// `(objectId, count)` int pairs (`count * 8` must equal the rest).
fn read_package_send(body: &[u8]) -> Option<(i32, Vec<(i32, i64)>)> {
    let mut r = commons::network::PacketReader::new(body);
    let recipient = r.read_i32()?;
    let count = r.read_i32()?;
    if !(1..=500).contains(&count) || r.remaining() != count as usize * 8 {
        return None;
    }
    let lines = crate::network::client_packets::items::read_item_lines(&mut r, count)?;
    Some((recipient, lines))
}

/// The account's other characters (Java `Player.getAccountChars()`), snapshotted
/// on the session at character select.
fn account_chars(world: &World, client_id: u32) -> Vec<(i32, String)> {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => s.account_chars().to_vec(),
        _ => Vec::new(),
    }
}

/// Java's slot math against the destination container: a non-stackable line
/// costs one slot per unit, a stackable one costs a slot only when the freight
/// doesn't already hold that item, and adena costs none.
fn destination_slots(world: &World, recipient: i32, moving: &[(i32, i32, i64, i32)]) -> i32 {
    let existing = world.objects.get_component::<Freight>(&recipient);
    let mut slots = 0;
    for &(_, item_id, count, _) in moving {
        if item_id == ADENA_ID {
            continue;
        }
        let stackable = world
            .data
            .item_data
            .get(item_id)
            .is_some_and(|t| t.is_stackable);
        if !stackable {
            slots += count as i32;
        } else if existing.is_none_or(|f| f.0.count_of(item_id) == 0) {
            slots += 1;
        }
    }
    slots
}
