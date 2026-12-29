//! The traps of a castle: zones that slow down or hurt the attackers. The lord
//! buys them from the chamberlain. A flame tower keeps them working, so they
//! stop when it falls.

use super::{announce, registered_online_members};
use crate::data::siege_data::FlameTower;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::space::zones::revalidate_zone;
use crate::model::siege::{SiegeSide, SiegeSpawn};
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// Turns on what the lord bought, at every flame tower that still stands.
pub(super) fn turn_on_traps(world: &mut World, castle_id: i32) {
    let standing_towers: Vec<SiegeSpawn> = world
        .sieges
        .get(&castle_id)
        .into_iter()
        .flat_map(|siege| &siege.battlefield_npcs)
        .filter(|npc| npc.npc_oid.is_some())
        .map(|npc| npc.spawn)
        .collect();
    let bought_zone_ids: Vec<i32> = flame_towers(world, castle_id)
        .iter()
        .enumerate()
        .filter(|(_, tower)| standing_towers.iter().any(|s| *s == tower.spawn))
        .flat_map(|(index, tower)| {
            let level = super::treasury::trap_upgrade_level(world, castle_id, index as i32);
            tower.trap_zones_at_level(level)
        })
        .copied()
        .collect();
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.active_trap_zone_ids = bought_zone_ids.clone();
    }
    after_switch(
        world,
        castle_id,
        &bought_zone_ids,
        sm_ids::A_TRAP_DEVICE_HAS_BEEN_TRIPPED,
    );
}

pub(super) fn turn_off_all_traps(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return;
    };
    let zone_ids = siege.active_trap_zone_ids.clone();
    turn_off(world, castle_id, &zone_ids);
}

pub(super) fn turn_off_traps_of_tower(world: &mut World, castle_id: i32, fallen: &SiegeSpawn) {
    let zone_ids = flame_towers(world, castle_id)
        .iter()
        .find(|tower| tower.spawn == *fallen)
        .map(|tower| tower.trap_zone_ids.clone())
        .unwrap_or_default();
    turn_off(world, castle_id, &zone_ids);
}

pub(crate) fn is_trap_on(world: &World, castle_id: i32, zone_id: i32) -> bool {
    world
        .sieges
        .get(&castle_id)
        .is_some_and(|s| s.in_progress && s.active_trap_zone_ids.contains(&zone_id))
}

fn flame_towers(world: &World, castle_id: i32) -> &[FlameTower] {
    world
        .data
        .flame_towers
        .get(&castle_id)
        .map_or(&[], Vec::as_slice)
}

fn turn_off(world: &mut World, castle_id: i32, zone_ids: &[i32]) {
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    let (stopped, still_on) = siege
        .active_trap_zone_ids
        .iter()
        .partition(|id| zone_ids.contains(id));
    siege.active_trap_zone_ids = still_on;
    let stopped: Vec<i32> = stopped;
    after_switch(
        world,
        castle_id,
        &stopped,
        sm_ids::THE_TRAP_DEVICE_HAS_BEEN_STOPPED,
    );
}

/// Tells the defenders, once per damaging trap, and gives the people standing in
/// a slowing trap their new speed.
fn after_switch(world: &mut World, castle_id: i32, zone_ids: &[i32], message_id: i16) {
    if zone_ids.is_empty() {
        return;
    }
    let damaging_traps = world
        .data
        .zone_data
        .zones
        .iter()
        .filter(|zone| zone.kind == ZoneKind::Damage && zone_ids.contains(&zone.id))
        .count();
    for _ in 0..damaging_traps {
        announce(world, castle_id, SiegeSide::Defenders, message_id, &[]);
    }
    for player_oid in registered_online_members(world, castle_id) {
        revalidate_zone(world, player_oid, true);
    }
}
