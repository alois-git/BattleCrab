//! CT_0 `AutoSpawnHandler`: the `random_spawn` groups, loaded at boot and all
//! switched on, then switched on and off by the Seven Signs.

use crate::game_loop::{helpers, npc};
use crate::model::auto_spawn::AutoSpawnGroup;
use crate::model::components::space::Position;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;
use models::entity;

/// Java's check for another NPC on a random spawn point.
const OCCUPIED_RANGE: i32 = 5;
/// The spread of a group that spawns more than one NPC.
const MULTI_SPAWN_SPREAD: i32 = 50;
/// Java's despawn runs one second before the next spawn.
const DESPAWN_LEAD_MS: i64 = 1000;

/// `restoreSpawnData` and `registerSpawn`: every row is switched on as it
/// loads.
pub(crate) fn apply_loaded(
    world: &mut World,
    groups: Vec<entity::random_spawn::Model>,
    mut locations: Vec<entity::random_spawn_loc::Model>,
) {
    // MySQL returns a group's locations in primary-key order.
    locations.sort_by_key(|l| (l.group_id, l.x, l.y, l.z, l.heading));
    let mut rows = groups;
    rows.sort_by_key(|g| g.group_id);
    for row in rows {
        let mut group = AutoSpawnGroup::new(
            row.group_id,
            row.npc_id,
            row.initial_delay,
            row.respawn_delay,
            row.despawn_delay,
        );
        group.count = row.count;
        group.announce = row.broadcast_spawn == "true";
        group.random_location = row.random_spawn == "true";
        group.locations = locations
            .iter()
            .filter(|l| l.group_id == row.group_id)
            .map(|l| (l.x, l.y, l.z, l.heading))
            .collect();
        world.auto_spawns.groups.push(group);
    }
    world.auto_spawns.loaded = true;
    for index in 0..world.auto_spawns.groups.len() {
        set_active(world, index, true);
    }
    tracing::info!(
        "AutoSpawnHandler: Loaded {} handlers in total.",
        world.auto_spawns.groups.len()
    );
}

/// Java `setSpawnActive`. Switching on arms the first spawn after the initial
/// delay; switching off removes the group's NPCs at once.
pub(crate) fn set_active(world: &mut World, index: usize, active: bool) {
    let Some(group) = world.auto_spawns.groups.get_mut(index) else {
        return;
    };
    group.generation = group.generation.wrapping_add(1);
    group.active = active;
    if active {
        let task = ScheduledTask::AutoSpawn {
            group: index,
            generation: group.generation,
        };
        let delay_ms = group.initial_delay_ms;
        world
            .scheduler
            .schedule(world.tick + ms_to_ticks(delay_ms), task);
    } else {
        despawn(world, index);
    }
}

pub(crate) fn is_active(world: &World, index: usize) -> bool {
    world
        .auto_spawns
        .groups
        .get(index)
        .is_some_and(|g| g.active)
}

/// Java `AutoSpawner.run`. A group with a despawn delay repeats every
/// respawn delay (`scheduleAtFixedRate`); the others spawn once.
pub(crate) fn handle_spawn(world: &mut World, index: usize, generation: u32) {
    let Some(group) = world.auto_spawns.groups.get(index) else {
        return;
    };
    if group.generation != generation || !group.active {
        return;
    }
    if group.despawn_delay_ms > 0 {
        let next = ScheduledTask::AutoSpawn {
            group: index,
            generation,
        };
        let delay_ms = group.respawn_delay_ms;
        world
            .scheduler
            .schedule(world.tick + ms_to_ticks(delay_ms), next);
    }
    spawn(world, index);
}

fn spawn(world: &mut World, index: usize) {
    let group = &world.auto_spawns.groups[index];
    if group.locations.is_empty() {
        tracing::info!(
            "AutoSpawnHandler: No location co-ords specified for spawn group {}.",
            group.group_id
        );
        return;
    }
    let location_count = group.locations.len() as i32;
    let (npc_id, count, random_location, announce, despawn_delay_ms) = (
        group.npc_id,
        group.count,
        group.random_location,
        group.announce,
        group.despawn_delay_ms,
    );
    let mut location_index = world.roll(location_count);
    if !random_location {
        let group = &mut world.auto_spawns.groups[index];
        location_index = group.last_location_index + 1;
        if location_index == location_count {
            location_index = 0;
        }
        group.last_location_index = location_index;
    }
    let (x, y, z, heading) = world.auto_spawns.groups[index].locations[location_index as usize];
    let mut last_spawned = None;
    for _ in 0..count {
        let (dx, dy) = if count == 1 {
            (0, 0)
        } else {
            (
                world.roll(MULTI_SPAWN_SPREAD),
                world.roll(MULTI_SPAWN_SPREAD),
            )
        };
        let Some(oid) = npc::spawn_npc_at(world, npc_id, x + dx, y + dy, z, heading) else {
            continue;
        };
        world.auto_spawns.groups[index].npcs.push(oid);
        last_spawned = Some(oid);
    }
    let Some(oid) = last_spawned else {
        return;
    };
    if random_location {
        move_off_occupied_spot(world, index, oid);
    }
    if announce {
        announce_spawn(world, npc_id, oid);
    }
    if despawn_delay_ms > 0 {
        let at = world.tick + ms_to_ticks(despawn_delay_ms - DESPAWN_LEAD_MS);
        world
            .scheduler
            .schedule(at, ScheduledTask::AutoDespawn { group: index });
    }
}

/// Java teleports a random-spot NPC to another of the group's locations while
/// another NPC stands within 5 of it. Java loops until it finds a free spot;
/// this gives up after trying as many times as there are locations.
fn move_off_occupied_spot(world: &mut World, index: usize, oid: i32) {
    let tries = world.auto_spawns.groups[index].locations.len();
    for _ in 0..tries {
        if !another_npc_near(world, oid) {
            return;
        }
        let locations = &world.auto_spawns.groups[index].locations;
        let (x, y, z, _) = locations[world.roll(locations.len() as i32) as usize];
        let heading = world
            .objects
            .get_component::<Position>(&oid)
            .map_or(0, |p| p.heading);
        npc::relocate_npc(world, oid, x, y, z, heading);
    }
}

fn another_npc_near(world: &World, oid: i32) -> bool {
    let Some(pos) = world.objects.get_component::<Position>(&oid).copied() else {
        return false;
    };
    let cell = crate::world::region_of(pos.x, pos.y);
    world.npc_regions.get(&cell).is_some_and(|ids| {
        ids.iter().any(|&other| {
            other != oid
                && world
                    .objects
                    .get_component::<Position>(&other)
                    .is_some_and(|p| {
                        distance_squared(p, &pos) <= i64::from(OCCUPIED_RANGE * OCCUPIED_RANGE)
                    })
        })
    })
}

fn distance_squared(a: &Position, b: &Position) -> i64 {
    let (dx, dy, dz) = (
        i64::from(a.x - b.x),
        i64::from(a.y - b.y),
        i64::from(a.z - b.z),
    );
    dx * dx + dy * dy + dz * dz
}

/// "The Merchant of Mammon has spawned near Aden Castle Town!"
fn announce_spawn(world: &World, npc_id: i32, oid: i32) {
    let name = world
        .data
        .npc_data
        .get(npc_id)
        .map_or("", |t| t.name.as_str());
    let town = world
        .objects
        .get_component::<Position>(&oid)
        .map_or(crate::data::map_region::DEFAULT_TOWN_NAME, |p| {
            world.data.map_region.closest_town_name(p.x, p.y)
        });
    helpers::announce_to_all_online(world, &format!("The {name} has spawned near {town}!"));
}

/// Java `AutoDespawner.run`: remove every NPC the group placed.
pub(crate) fn despawn(world: &mut World, index: usize) {
    let Some(group) = world.auto_spawns.groups.get_mut(index) else {
        return;
    };
    let npc_id = group.npc_id;
    for oid in std::mem::take(&mut group.npcs) {
        // A dead NPC that already decayed may have handed its id on.
        if npc::npc_id_of(world, oid) == Some(npc_id) {
            npc::despawn_npc_by_oid(world, oid);
        }
    }
}
