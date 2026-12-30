//! Opens and closes doors and tells the clients. Some doors do it by themselves on a timer,
//! others close again some time after they were opened.
//!
//! `world.geo.doors` knows which doors are open. Movement and sight use it.

use crate::data::door_data::DoorOpenMethod;
use crate::game_loop::net::broadcast;
use crate::model::components::space::RegionCell;
use crate::model::door::Door;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::session::ClientSession;
use crate::world::World;

use crate::scheduler::ms_to_ticks;

/// Shows one door to one player, with `DoorInfo` and `DoorStatusUpdate`.
pub(crate) fn send_door_info(world: &World, session: &ClientSession, door_oid: i32) {
    let Some(door) = world.objects.get_component::<Door>(&door_oid) else {
        return;
    };
    let Some(t) = world.data.door_data.get(door.door_id) else {
        return;
    };
    let open = door_open_state(world, door_oid, door.door_id);
    let enemy = door_is_enemy(world, door_oid, t);
    session.send(server_packets::door_info(door, open, enemy));
    session.send(server_packets::door_status_update(door, open, enemy));
}

/// Whether the player's client shows the door as an enemy with HP. That is so in a castle
/// during its siege.
pub(crate) fn door_is_enemy(
    world: &World,
    door_oid: i32,
    t: &crate::data::door_data::DoorTemplate,
) -> bool {
    if !t.show_hp {
        return false;
    }
    world
        .objects
        .get_component::<crate::model::components::space::Position>(&door_oid)
        .and_then(|p| crate::game_loop::siege::active_siege_field_at(world, p.x, p.y, p.z))
        .is_some()
}

/// Whether a door is open. A door in an instance has a state of its own.
pub(crate) fn door_open_state(world: &World, door_oid: i32, door_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::space::InstanceDoorOpen>(&door_oid)
        .map(|s| s.0)
        .unwrap_or_else(|| world.geo.doors.is_open(door_id))
}

/// Shows the new state of a door to everyone nearby.
pub(crate) fn broadcast_status(world: &World, door_oid: i32) {
    let Some(door) = world.objects.get_component::<Door>(&door_oid) else {
        return;
    };
    let Some(t) = world.data.door_data.get(door.door_id) else {
        return;
    };
    let Some(region) = world.objects.get_component::<RegionCell>(&door_oid) else {
        return;
    };
    let open = world.geo.doors.is_open(door.door_id);
    let enemy = door_is_enemy(world, door_oid, t);
    broadcast::broadcast_near_region(
        world,
        region.0,
        &server_packets::door_info(door, open, enemy),
    );
    broadcast::broadcast_near_region(
        world,
        region.0,
        &server_packets::door_status_update(door, open, enemy),
    );
}

/// The object id of the door with this id in the normal world. Copies in instances are left
/// out. They are opened with [`crate::game_loop::space::instances::open_close_door`].
pub(crate) fn find_shared_door(world: &World, door_id: i32) -> Option<i32> {
    world.door_regions.values().flatten().copied().find(|&oid| {
        world
            .objects
            .get_component::<crate::model::components::space::InstanceDoorOpen>(&oid)
            .is_none()
            && world
                .objects
                .get_component::<Door>(&oid)
                .is_some_and(|d| d.door_id == door_id)
    })
}

pub(crate) fn open_door_by_id(world: &mut World, door_id: i32) {
    if let Some(oid) = find_shared_door(world, door_id) {
        open_door(world, oid);
    }
}

/// Opens a door that closes again after `close_ticks`. If the door is opened or closed in
/// between, that close does nothing.
pub(crate) fn open_door_timed(world: &mut World, door_id: i32, close_ticks: u64) {
    let Some(oid) = find_shared_door(world, door_id) else {
        return;
    };
    open_door(world, oid);
    if let Some(seq) = world
        .objects
        .get_component::<Door>(&oid)
        .map(|d| d.auto_close_seq)
    {
        world.scheduler.schedule(
            world.tick + close_ticks,
            ScheduledTask::DoorAutoClose {
                door_object_id: oid,
                seq,
            },
        );
    }
}

pub(crate) fn set_door_by_id(world: &mut World, door_id: i32, open: bool) {
    if let Some(oid) = find_shared_door(world, door_id) {
        if open {
            open_door(world, oid);
        } else {
            close_door(world, oid);
        }
    }
}

fn linked_door(world: &World, door_id: i32) -> Option<i32> {
    world.data.door_data.get(door_id)?.linked_door_id
}

pub(crate) fn open_door(world: &mut World, door_oid: i32) {
    let Some((door_id, seq)) = world.objects.get_component_mut::<Door>(&door_oid).map(|d| {
        d.auto_close_seq += 1;
        (d.door_id, d.auto_close_seq)
    }) else {
        return;
    };
    if world.geo.doors.is_open(door_id) {
        return;
    }
    world.geo.doors.set_open(door_id, true);
    broadcast_status(world, door_oid);
    if let Some(linked_door_id) = linked_door(world, door_id) {
        set_door_by_id(world, linked_door_id, true);
    }

    let Some((close_time, method)) = world
        .data
        .door_data
        .get(door_id)
        .map(|t| (t.close_time, t.open_method))
    else {
        return;
    };
    if close_time >= 0 && method != DoorOpenMethod::ByTime {
        let delay = ms_to_ticks(close_time * 1000);
        world.scheduler.schedule(
            world.tick + delay,
            ScheduledTask::DoorAutoClose {
                door_object_id: door_oid,
                seq,
            },
        );
    }
}

/// Closes a door. A planned automatic close is cancelled.
pub(crate) fn close_door(world: &mut World, door_oid: i32) {
    let Some(door_id) = world.objects.get_component_mut::<Door>(&door_oid).map(|d| {
        d.auto_close_seq += 1;
        d.door_id
    }) else {
        return;
    };
    if !world.geo.doors.is_open(door_id) {
        return;
    }
    world.geo.doors.set_open(door_id, false);
    broadcast_status(world, door_oid);
    if let Some(linked_door_id) = linked_door(world, door_id) {
        set_door_by_id(world, linked_door_id, false);
    }
}

/// Closes the door, unless it was opened or closed again in the meantime.
pub(crate) fn handle_door_auto_close(world: &mut World, door_oid: i32, seq: u64) {
    if world
        .objects
        .get_component::<Door>(&door_oid)
        .is_none_or(|d| d.auto_close_seq != seq)
    {
        return;
    }
    close_door(world, door_oid);
}

/// Starts the timers of all doors that open and close by themselves. The first wait is
/// `openTime` for an open door and `closeTime` for a closed one, plus a random part.
/// Afterwards it is the other way round, see [`handle_door_timer_toggle`].
pub(crate) fn start_time_cycles(world: &mut World) {
    let mut doors: Vec<(i32, i32)> = Vec::new(); // (door_oid, door_id)
    world
        .objects
        .for_each_mut::<&Door>(|d| doors.push((d.object_id, d.door_id)));
    for (door_oid, door_id) in doors {
        let Some((method, open_time, close_time, random_time)) = world
            .data
            .door_data
            .get(door_id)
            .map(|t| (t.open_method, t.open_time, t.close_time, t.random_time))
        else {
            continue;
        };
        if method != DoorOpenMethod::ByTime {
            continue;
        }
        let open = world.geo.doors.is_open(door_id);
        let mut delay = if open { open_time } else { close_time };
        if random_time > 0 {
            delay += world.roll(random_time);
        }
        let ticks = ms_to_ticks(delay.max(0) * 1000);
        world.scheduler.schedule(
            world.tick + ticks,
            ScheduledTask::DoorTimerToggle {
                door_object_id: door_oid,
            },
        );
    }
}

/// Opens or closes a door on its timer and starts the next wait: `closeTime` while it is
/// open, `openTime` while it is closed.
pub(crate) fn handle_door_timer_toggle(world: &mut World, door_oid: i32) {
    let Some(door_id) = world
        .objects
        .get_component::<Door>(&door_oid)
        .map(|d| d.door_id)
    else {
        return;
    };
    let open = world.geo.doors.is_open(door_id);
    if open {
        close_door(world, door_oid);
    } else {
        open_door(world, door_oid);
    }
    let Some((random_time, close_time, open_time)) = world
        .data
        .door_data
        .get(door_id)
        .map(|t| (t.random_time, t.close_time, t.open_time))
    else {
        return;
    };
    let open_now = world.geo.doors.is_open(door_id);
    let mut delay = if open_now { close_time } else { open_time };
    if random_time > 0 {
        delay += world.roll(random_time);
    }
    let ticks = ms_to_ticks(delay.max(0) * 1000);
    world.scheduler.schedule(
        world.tick + ticks,
        ScheduledTask::DoorTimerToggle {
            door_object_id: door_oid,
        },
    );
}

#[allow(dead_code)]
pub(crate) fn open_close_by_door_id(world: &mut World, door_id: i32, open: bool) {
    let mut door_oid = None;
    world.objects.for_each_mut::<&Door>(|d| {
        if d.door_id == door_id {
            door_oid = Some(d.object_id);
        }
    });
    let Some(oid) = door_oid else { return };
    if open {
        open_door(world, oid);
    } else {
        close_door(world, oid);
    }
}
