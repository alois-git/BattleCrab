//! The mana of shadow items. A shadow item is only borrowed: it loses one point of mana per
//! minute while it is worn, and at 0 it is destroyed. An item is a shadow item if its data
//! has a `duration`, which is its mana at the start.
//!
//! A point is taken in three cases: every minute while worn, when the player puts the item
//! on ([`on_item_equipped`]), and at login for each worn item ([`on_enter_world`]).
//!
//! `world.item_mana_consuming` holds the running timers with the tick when they are due. If
//! the item is not worn when its timer is due, it loses that point, but its entry stays and
//! no new timer starts. From then on it only loses mana when it is put on, until the next
//! login. [`on_player_leave_world`] deletes the entries, so that the timers start again
//! after a login.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_sm_to_client, send_to_client};
use crate::game_loop::{helpers, items};
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;
use tracing::warn;

/// `ItemManaTaskManager.MANA_CONSUMPTION_RATE` (60 000 ms), in 100 ms ticks.
pub const MANA_CONSUMPTION_TICKS: u64 = 600;

/// Whether this is a shadow item. All other items have a negative mana.
pub fn is_shadow_item(mana_left: i32) -> bool {
    mana_left >= 0
}

/// Starts the timer for the next point, unless it already runs.
pub(crate) fn schedule_consume_mana_task(world: &mut World, player_oid: i32, item_oid: i32) {
    if world.item_mana_consuming.contains_key(&item_oid) {
        return;
    }
    let due = world.tick + MANA_CONSUMPTION_TICKS;
    world.item_mana_consuming.insert(item_oid, due);
    world.scheduler.schedule(
        due,
        ScheduledTask::ItemManaTick {
            player_object_id: player_oid,
            item_object_id: item_oid,
        },
    );
}

/// Forgets the timers of all items of a player who leaves. A timer that is still running
/// then does nothing.
pub(crate) fn on_player_leave_world(world: &mut World, player_oid: i32) {
    let owned: Vec<i32> = inventory::get_inventory_items_oids(world, player_oid);
    for oid in owned {
        world.item_mana_consuming.remove(&oid);
    }
}

/// One minute is over for a shadow item.
pub(crate) fn on_mana_tick(world: &mut World, player_oid: i32, item_oid: i32) {
    // This timer is from before the last login.
    if world.item_mana_consuming.get(&item_oid) != Some(&world.tick) {
        return;
    }
    world.item_mana_consuming.remove(&item_oid);
    // The items of an offline shop do not lose mana.
    let offline = world.offline_traders.contains_key(&player_oid);
    if offline || helpers::client_for_player(world, player_oid).is_none() {
        return;
    }
    decrease_mana(world, player_oid, item_oid, 1);
}

fn is_equipped(world: &World, player_oid: i32, item_oid: i32) -> bool {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .is_some_and(|inv| inv.paperdoll_slot_of(item_oid).is_some())
}

/// Takes mana from a shadow item. The player is warned at 10, 5 and 1, and at 0 the item is
/// destroyed. Does nothing for other items.
pub(crate) fn decrease_mana(world: &mut World, player_oid: i32, item_oid: i32, count: i32) {
    let Some((item_id, mana)) = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| {
            inv.by_object_id(item_oid)
                .map(|it| (it.item_id, it.mana_left))
        })
    else {
        return;
    };
    if !is_shadow_item(mana) {
        return;
    }
    let left = (mana - count).max(0);
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.set_mana_left(item_oid, left);
    }
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return;
    };
    let warning = match left {
        10 => Some(sm_ids::S1_S_REMAINING_MANA_IS_NOW_10),
        5 => Some(sm_ids::S1_S_REMAINING_MANA_IS_NOW_5),
        1 => Some(sm_ids::S1_S_REMAINING_MANA_IS_NOW_1_IT_WILL_DISAPPEAR_SOON),
        _ => None,
    };
    if let Some(sm) = warning {
        send_sm_to_client(world, client_id, sm, &[SmParam::ItemName(item_id)]);
    }

    if left > 0 {
        if !world.item_mana_consuming.contains_key(&item_oid)
            && is_equipped(world, player_oid, item_oid)
        {
            schedule_consume_mana_task(world, player_oid, item_oid);
        }
        let changes = inventory::modified_changes(world, player_oid, &[item_oid]);
        inventory::send_inventory_update(world, player_oid, changes);
        return;
    }

    send_to_client(
        world,
        client_id,
        sp::system_message_with(
            sm_ids::S1_S_REMAINING_MANA_IS_NOW_0_AND_THE_ITEM_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id)],
        ),
    );
    world.item_mana_consuming.remove(&item_oid);
    items::unequip_if_worn(world, client_id, player_oid, item_oid);
    let Some(change) = inventory::remove_inventory_item_change(world, player_oid, item_oid, 1)
    else {
        warn!("item_mana: {item_oid} vanished before its mana-0 destroy.");
        return;
    };
    inventory::send_inventory_update(world, player_oid, vec![change]);
}

/// The player put the item on, which costs one point and starts the timer.
pub(crate) fn on_item_equipped(world: &mut World, player_oid: i32, item_oid: i32) {
    decrease_mana(world, player_oid, item_oid, 1);
}

/// At login every worn shadow item loses one point, and its timer starts.
pub(crate) fn on_enter_world(world: &mut World, player_oid: i32) {
    let worn: Vec<i32> = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map(|inv| {
            inv.items()
                .iter()
                .filter(|it| {
                    is_shadow_item(it.mana_left) && inv.paperdoll_slot_of(it.object_id).is_some()
                })
                .map(|it| it.object_id)
                .collect()
        })
        .unwrap_or_default();
    for item_oid in worn {
        decrease_mana(world, player_oid, item_oid, 1);
    }
}
