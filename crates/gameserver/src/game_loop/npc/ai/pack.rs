//! The escort of an ordinary leader keeps near it, as in the C4 script
//! `party_private`.

use super::target_choice::with_memory;
use super::{move_npc_to, set_running, set_walking};
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::ordinary::leader_of_ordinary_pack;
use crate::game_loop::npc::{cast, npc_template, teleport_in_view};
use crate::game_loop::space::position::pos_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_2d;
use crate::model::components::space::Movement;
use crate::model::components::stats::Speeds;
use crate::model::npc::NpcAi;
use crate::world::World;
use commons::util::rnd;

const FOLLOW_DISTANCE: i32 = 200;
const MIN_DISTANCE_FROM_LEADER: i32 = 30;
/// A minion this far away for two minutes is teleported to its leader.
const LOST_DISTANCE: f64 = 1000.0;
const LOST_TICKS: u64 = 120 * TICKS_PER_SECOND;

/// What an idle minion does while its leader lives. Returns false for any other
/// monster.
pub(super) fn stay_with_leader(world: &mut World, npc_oid: i32) -> bool {
    let Some(leader) =
        leader_of_ordinary_pack(world, npc_oid).filter(|&leader| !is_dead(world, leader))
    else {
        return false;
    };
    if !npc_template(world, npc_oid).is_some_and(|t| t.can_move) {
        return true;
    }
    if is_lost(world, npc_oid, leader) {
        if let Some(place) = pos_of(world, leader) {
            teleport_in_view(world, npc_oid, place);
        }
        return true;
    }
    if world.objects.has_component::<Movement>(&npc_oid) {
        return true;
    }
    if within_2d(world, npc_oid, leader, f64::from(FOLLOW_DISTANCE)) {
        if world.roll(super::RANDOM_WALK_RATE) == 0 {
            cast::renew_idle_buff(world, npc_oid);
        }
        return true;
    }
    let is_leader_running = world
        .objects
        .get_component::<Speeds>(&leader)
        .is_some_and(|speeds| speeds.running);
    if is_leader_running {
        set_running(world, npc_oid);
    } else {
        set_walking(world, npc_oid);
    }
    if let Some((x, y, z)) = pos_of(world, leader) {
        let (x, y) = (x + offset_from_leader(), y + offset_from_leader());
        move_npc_to(world, npc_oid, x, y, z);
    }
    true
}

/// Within the follow distance on both axes together.
fn offset_from_leader() -> i32 {
    let max_offset = FOLLOW_DISTANCE * 2 / 3;
    let distance = rnd::get_range(MIN_DISTANCE_FROM_LEADER, max_offset);
    if rnd::get(2) == 0 {
        distance
    } else {
        -distance
    }
}

fn is_lost(world: &mut World, npc_oid: i32, leader: i32) -> bool {
    if within_2d(world, npc_oid, leader, LOST_DISTANCE) {
        with_memory(world, npc_oid, |memory| memory.away_since_tick = None);
        return false;
    }
    let now = world.tick;
    let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) else {
        return false;
    };
    let away_since = *ai.memory.away_since_tick.get_or_insert(now);
    if now - away_since < LOST_TICKS {
        return false;
    }
    ai.memory.away_since_tick = None;
    true
}
