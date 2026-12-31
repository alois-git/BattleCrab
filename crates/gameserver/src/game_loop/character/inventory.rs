//! Reads and changes what a player carries, and tells the client and the item log about it.
//! The container itself is [`crate::model::inventory`]. Equipping and using items is in
//! [`crate::game_loop::items`].

use crate::data::item_data::ADENA_ID;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::items;
use crate::model;
use crate::model::inventory::Inventory;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use tracing::warn;

pub(crate) fn send_inventory_item_list(world: &World, player: i32) {
    if let Some(inv) = world.objects.get_component::<Inventory>(&player) {
        send_to_player(
            world,
            player,
            crate::network::enter_world::item_list(inv, &world.data, false),
        );
    }
}

pub(crate) fn get_inventory_items_oids(world: &World, player_oid: i32) -> Vec<i32> {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map(|inv| inv.items().iter().map(|it| it.object_id).collect())
        .unwrap_or_default()
}

pub(crate) fn count_of(world: &World, player_oid: i32, item_id: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map_or(0, |inv| inv.count_of(item_id))
}
pub(crate) fn adena(world: &World, object_id: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&object_id)
        .map_or(0, |inv| inv.adena())
}

/// The object id of an item with this `item_id` that the player carries. A stack that was
/// just used up is still in the bag for a moment, so it is skipped.
pub(crate) fn carried_item(world: &World, player_oid: i32, item_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| {
            inv.items()
                .iter()
                .find(|i| i.item_id == item_id && i.count > 0)
                .map(|i| i.object_id)
        })
}

/// The item id that belongs to an object id, or `None` if the owner does not have this
/// item.
pub(crate) fn item_id_of(world: &World, owner_object_id: i32, item_object_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Inventory>(&owner_object_id)
        .and_then(|inv| inv.by_object_id(item_object_id).map(|it| it.item_id))
}

/// Sends the changes to the client, together with the new weight.
pub(crate) fn send_inventory_update(
    world: &World,
    player_id: i32,
    changes: Vec<model::inventory::ItemChange>,
) {
    let Some(client_id) = client_for_player(world, player_id) else {
        return;
    };
    let inventory = world.objects.get_component::<Inventory>(&player_id);
    let iu =
        crate::network::enter_world::inventory_update_changes(&world.data, inventory, &changes);
    let load = load_status_update(world, player_id);
    if let Some(cs) = world.clients.get(&client_id) {
        cs.send(iu);
        if let Some(load) = load {
            cs.send(load);
        }
    }
}

pub(crate) fn load_status_update(world: &World, player_id: i32) -> Option<Vec<u8>> {
    let inv = world.objects.get_component::<Inventory>(&player_id)?;
    let load = crate::game_loop::stats::weight::total_load(inv, &world.data) as i32;
    Some(crate::network::server_packets::status_update(
        player_id,
        &[(
            crate::network::server_packets::status_update_type::CUR_LOAD,
            load,
        )],
    ))
}

/// Describes items that are still in the bag as [`ItemChange::Modified`], for callers that
/// only know their object ids. Items that are gone are skipped.
pub(crate) fn modified_changes(
    world: &World,
    owner: i32,
    object_ids: &[i32],
) -> Vec<model::inventory::ItemChange> {
    let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
        return Vec::new();
    };
    object_ids
        .iter()
        .filter_map(|oid| inv.by_object_id(*oid))
        .map(|item| model::inventory::ItemChange::Modified(*item))
        .collect()
}

/// Describes the result of [`add_inventory_item_tracked`] as [`ItemChange`]s. A new item is
/// `Added`, a grown stack is `Modified`. Call it after the last change to the item, such as
/// its enchant level, because the packet shows the state of this moment.
pub(crate) fn added_changes(
    world: &World,
    owner: i32,
    added: &[(i32, bool)],
) -> Vec<model::inventory::ItemChange> {
    let Some(inv) = world.objects.get_component::<Inventory>(&owner) else {
        return Vec::new();
    };
    added
        .iter()
        .filter_map(|&(oid, is_new)| {
            inv.by_object_id(oid).map(|item| {
                if is_new {
                    model::inventory::ItemChange::Added(*item)
                } else {
                    model::inventory::ItemChange::Modified(*item)
                }
            })
        })
        .collect()
}

/// Adds an item and returns the changes for the client. `None` if there are no object ids
/// left.
pub(crate) fn add_inventory_item_changes(
    world: &mut World,
    owner: i32,
    item_id: i32,
    count: i64,
) -> Option<Vec<model::inventory::ItemChange>> {
    let added = add_inventory_item_tracked(world, owner, item_id, count)?;
    Some(added_changes(world, owner, &added))
}

/// Takes `count` from one item and returns the change for the client: `Removed` if nothing
/// is left, otherwise `Modified`. If the item does not have enough, nothing is taken and
/// the result is `None`.
pub(crate) fn remove_inventory_item_change(
    world: &mut World,
    owner: i32,
    item_object_id: i32,
    count: i64,
) -> Option<model::inventory::ItemChange> {
    world
        .objects
        .get_component_mut::<Inventory>(&owner)
        .and_then(|inv| inv.remove_by_object_id(item_object_id, count))
}

/// Moves `count` of an item from one player to another. The item keeps its enchant level,
/// augmentation and shadow mana, but gets a new object id (see [`Inventory::split_off`]).
///
/// Returns false if nothing moved, because the giver has too few or the receiver cannot
/// take it. The caller must send both item lists again.
pub(crate) fn transfer_item(
    world: &mut World,
    giver: i32,
    receiver: i32,
    object_id: i32,
    count: i64,
) -> bool {
    move_instance(world, giver, receiver, object_id, count).is_some()
}

fn move_instance(
    world: &mut World,
    giver: i32,
    receiver: i32,
    object_id: i32,
    count: i64,
) -> Option<()> {
    let giver_holds = world
        .objects
        .get_component::<Inventory>(&giver)
        .and_then(|inv| inv.by_object_id(object_id))
        .is_some_and(|it| count > 0 && it.count >= count);
    if !giver_holds || !world.objects.has_component::<Inventory>(&receiver) {
        return None;
    }
    let new_object_id = world.alloc_object_id()?;
    let (_, moved) = world
        .objects
        .get_component_mut::<Inventory>(&giver)?
        .split_off(object_id, count, new_object_id)?;
    let World { objects, data, .. } = world;
    objects
        .get_component_mut::<Inventory>(&receiver)?
        .receive(&data.item_data, moved);
    Some(())
}

/// Whether the receiver's stack would exceed its limit, so that the rest would be lost.
pub(crate) fn overflows_stack(world: &World, receiver: i32, item_id: i32, count: i64) -> bool {
    const MAX_ADENA: i64 = 2_000_000_000;
    let stackable = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_stackable);
    if !stackable {
        return false;
    }
    let cap = if item_id == ADENA_ID {
        MAX_ADENA
    } else {
        i64::from(i32::MAX)
    };
    let held = world
        .objects
        .get_component::<Inventory>(&receiver)
        .map_or(0, |inv| inv.count_of(item_id));
    count > cap - held
}

/// Adds an item to the bag. Stackable items join their stack. Of any other item, each piece
/// becomes an item of its own, because an equipment slot holds a single object.
///
/// If `MultipleItemDrop` is off, only one piece is created and the rest is lost.
///
/// Returns the object ids of all items created or changed, or `None` if there are no object
/// ids left. The caller tells the client.
pub(crate) fn add_inventory_item(
    world: &mut World,
    player_oid: i32,
    item_id: i32,
    count: i64,
) -> Option<Vec<i32>> {
    add_inventory_item_tracked(world, player_oid, item_id, count)
        .map(|added| added.into_iter().map(|(oid, _)| oid).collect())
}

/// Like [`add_inventory_item`], but also tells for each object id whether the item is new
/// or an existing stack that grew. The client needs to know: it creates a slot for a new
/// item, and only refreshes the slot of an existing one.
pub(crate) fn add_inventory_item_tracked(
    world: &mut World,
    player_oid: i32,
    item_id: i32,
    count: i64,
) -> Option<Vec<(i32, bool)>> {
    let added = add_inventory_item_inner(world, player_oid, item_id, count);
    // Every new item passes through here, so none can be missing in the item log.
    if added.is_some() {
        record_item_change(world, player_oid, item_id, count, "add");
    }
    added
}

/// The body of [`add_inventory_item_tracked`], split out so the audit record in
/// its wrapper covers every one of the three return paths below.
fn add_inventory_item_inner(
    world: &mut World,
    player_oid: i32,
    item_id: i32,
    count: i64,
) -> Option<Vec<(i32, bool)>> {
    let stackable = world
        .data
        .item_data
        .get(item_id)
        .map(|t| t.is_stackable)
        .unwrap_or(false);
    if stackable {
        let existing_stack = world
            .objects
            .get_component::<Inventory>(&player_oid)
            .and_then(|inv| inv.first_of_item(item_id).map(|i| i.object_id));

        if let Some(stack_oid) = existing_stack {
            // Memory-first: the stack grows in memory; the new count persists on
            // the next flush, not here.
            let inv = world
                .objects
                .get_component_mut::<Inventory>(&player_oid)
                .expect("checked");
            inv.add_item(&world.data.item_data, stack_oid, item_id, count);
            return Some(vec![(stack_oid, false)]);
        }
        let new_oid = world.alloc_object_id()?;
        let inv = world.objects.get_component_mut::<Inventory>(&player_oid)?;
        inv.add_item(&world.data.item_data, new_oid, item_id, count);
        return Some(vec![(new_oid, true)]);
    }

    let units = if world.cfg.general.multiple_item_drop {
        count.max(1)
    } else {
        1
    };
    let mut created = Vec::with_capacity(units as usize);
    for _ in 0..units {
        let new_oid = world.alloc_object_id()?;
        let inv = world.objects.get_component_mut::<Inventory>(&player_oid)?;
        inv.add_item(&world.data.item_data, new_oid, item_id, 1);
        created.push((new_oid, true));
    }
    Some(created)
}

/// Writes one line to the item log. A gain is positive, a loss negative. `LogItems` logs
/// everything, and other settings can admit single items when it is off (see
/// [`GeneralConfig::should_log_item`](crate::config::general::GeneralConfig::should_log_item)).
pub(crate) fn record_item_change(
    world: &World,
    player_oid: i32,
    item_id: i32,
    count: i64,
    process: &str,
) {
    let equipable = world
        .data
        .item_data
        .get(item_id)
        .map(|t| t.is_equipable())
        .unwrap_or(false);
    if !world.cfg.general.should_log_item(item_id, equipable) {
        return;
    }
    let (char_name, account) = match world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
    {
        Some(p) => (Some(p.name.clone()), None::<String>),
        None => (None, None),
    };
    commons::audit::record(
        commons::audit::Category::Item,
        serde_json::json!({
            "process": process,
            "char_name": char_name,
            "account": account,
            "oid": player_oid,
            "item_id": item_id,
            "item_name": world.data.item_data.get(item_id).map(|t| t.name.clone()),
            "count": count,
        }),
    );
}

/// Writes the items that players lost to the item log, once per tick. The code that removes
/// items only has the inventory at hand, so it notes the losses there and this collects
/// them.
pub(crate) fn drain_item_audit(world: &mut World) {
    // Cheap common case: nothing was removed this tick from anyone.
    let owners: Vec<i32> = world
        .clients
        .values()
        .filter_map(|cs| match cs {
            crate::session::ClientSession::InGame(s) => Some(s.player_object_id()),
            _ => None,
        })
        .filter(|oid| {
            world
                .objects
                .get_component::<Inventory>(oid)
                .is_some_and(|inv| inv.has_pending_audit())
        })
        .collect();

    for oid in owners {
        let Some(pending) = world
            .objects
            .get_component_mut::<Inventory>(&oid)
            .map(|inv| inv.take_pending_audit())
        else {
            continue;
        };
        for (item_id, count) in pending {
            // Negative by the convention `record_item_change` documents: one
            // query over the file reconstructs a balance.
            record_item_change(world, oid, item_id, -count, "consume");
        }
    }
}

// Give and take items with a "You have earned" message.

/// Gives an item with the message "You have earned ...".
///
/// Do not send `ExQuestItemList` here. The client adds that list to what it already shows,
/// so every quest item would appear twice until the next login.
pub(crate) fn give_item_with_earned_message(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_id: i32,
    count: i64,
) {
    give_item_with_earned_message_enchanted(world, client_id, player, item_id, count, 0);
}

/// Like [`give_item_with_earned_message`], but the new item has an enchant level. An
/// enchanted item that was dropped needs this when it is picked up, because the pickup
/// creates a new item.
pub(crate) fn give_item_with_earned_message_enchanted(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_id: i32,
    count: i64,
    enchant: i32,
) {
    let Some(added) = add_inventory_item_tracked(world, player, item_id, count) else {
        warn!("quest give_items: object-id pool exhausted, dropping {item_id}×{count}");
        return;
    };
    if enchant != 0
        && let Some(inv) = world.objects.get_component_mut::<Inventory>(&player)
    {
        // Enchantable items are never stackable, so this is exactly one
        // freshly-created instance.
        for &(oid, _) in &added {
            inv.set_enchant_level(oid, enchant);
        }
    }
    // This comes after the enchant level is set, so the client sees it.
    let changes = added_changes(world, player, &added);
    let sm = if item_id == ADENA_ID {
        server_packets::system_message_with(
            sm_ids::YOU_HAVE_EARNED_S1_ADENA,
            &[SmParam::Long(count)],
        )
    } else if count > 1 {
        server_packets::system_message_with(
            sm_ids::YOU_HAVE_EARNED_S2_S1_S,
            &[SmParam::ItemName(item_id), SmParam::Long(count)],
        )
    } else {
        server_packets::system_message_with(
            sm_ids::YOU_HAVE_EARNED_S1,
            &[SmParam::ItemName(item_id)],
        )
    };
    send_to_client(world, client_id, sm);
    send_inventory_update(world, player, changes);
}

/// The game-loop half of `takeItems`: `Inventory::remove_item` + DB deletes/
/// count updates + `InventoryUpdate` (with removed entries) + quest-tab
/// refresh.
pub(crate) fn take_items(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_id: i32,
    count: i64,
) -> bool {
    let (changes, unequipped) = {
        let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) else {
            return false;
        };
        // The removed item can be worn: some quest items are weapons. Remember what was
        // worn, so that it can be taken off properly.
        let equipped_before = inv.equipped_object_ids();
        let changes = inv.remove_item(item_id, count);
        let unequipped = items::unequipped_by_removal(&equipped_before, &changes);
        (changes, unequipped)
    };
    if changes.is_empty() {
        return false;
    }
    // Take the item off before the client learns that it is gone. Otherwise the client
    // keeps showing the weapon in the player's hand.
    items::finish_equipped_item_destroyed(world, client_id, player, &unequipped);
    send_inventory_update(world, player, changes);
    true
}

/// Takes exactly `count`, or nothing if the player has fewer. Use this for payments,
/// because [`take_items`] takes whatever is there and still returns true. A price of 0 or
/// less is always paid.
pub(crate) fn take_exactly(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_id: i32,
    count: i64,
) -> bool {
    if count <= 0 {
        return true;
    }
    count_of(world, player, item_id) >= count
        && take_items(world, client_id, player, item_id, count)
}

/// Takes the price like [`take_exactly`] and tells the player how much adena is gone.
pub(crate) fn pay_adena(world: &mut World, client_id: u32, player: i32, price: i64) -> bool {
    let is_paid = take_exactly(world, client_id, player, ADENA_ID, price);
    if is_paid {
        tell_items_are_gone(world, player, ADENA_ID, price);
    }
    is_paid
}

/// "S1 adena disappeared" or "S1 has disappeared". Does nothing if `count` is 0.
pub(crate) fn tell_items_are_gone(world: &World, player: i32, item_id: i32, count: i64) {
    let message = match (item_id, count) {
        (_, ..=0) => return,
        (ADENA_ID, _) => server_packets::system_message_with(
            sm_ids::S1_ADENA_DISAPPEARED,
            &[SmParam::Long(count)],
        ),
        (_, 1) => server_packets::system_message_with(
            sm_ids::S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id)],
        ),
        _ => server_packets::system_message_with(
            sm_ids::S2_S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id), SmParam::Long(count)],
        ),
    };
    send_to_player(world, player, message);
}

/// Stops inventory updates to the player for 1.5 seconds. This happens when a shop, a
/// warehouse or the try-on window opens.
pub(crate) fn block_inventory(world: &mut World, object_id: i32) {
    world.inventory_blocked.insert(object_id);
    world.scheduler.schedule(
        world.tick + crate::scheduler::ms_to_ticks(1500),
        crate::scheduler::ScheduledTask::InventoryEnable { object_id },
    );
}
