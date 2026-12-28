//! Archers of C4 (`warrior_use_bow`): they back off two seconds after each hit
//! from close by.

use super::target_choice::with_memory;
use super::{ai_type_of, movement_disabled, set_move_to_intention, set_running};
use crate::data::npc_data::AiType;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_3d;
use crate::model::components::combat::Casting;
use crate::model::components::space::{Movement, PathWait};
use crate::model::npc::{NpcAi, NpcIntention};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// `base_attack_range` of the bow monsters in C4.
pub(super) const BOW_RANGE: f64 = 1100.0;
const TOO_CLOSE: f64 = 100.0;
const RETREAT_DELAY_TICKS: u64 = 2 * TICKS_PER_SECOND;
/// `FLEE_STEP` of aCis. The scripts of C4 only say that the archer flees.
const RETREAT_STEP: f64 = 120.0;

pub(super) fn is_ordinary_archer(world: &World, npc_oid: i32) -> bool {
    ai_type_of(world, npc_oid) == AiType::Archer && is_ordinary_monster(world, npc_oid)
}

pub(super) fn plan_retreat(world: &mut World, npc_oid: i32, attacker: i32) {
    let is_planned = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_none_or(|ai| ai.memory.is_retreat_planned);
    if is_planned
        || ai_type_of(world, npc_oid) != AiType::Archer
        || !within_3d(world, npc_oid, attacker, TOO_CLOSE)
    {
        return;
    }
    with_memory(world, npc_oid, |memory| memory.is_retreat_planned = true);
    world.scheduler.schedule(
        world.tick + RETREAT_DELAY_TICKS,
        ScheduledTask::ArcherRetreat {
            npc_object_id: npc_oid,
            attacker_object_id: attacker,
        },
    );
}

pub(crate) fn handle_retreat(world: &mut World, npc_oid: i32, attacker: i32) {
    with_memory(world, npc_oid, |memory| memory.is_retreat_planned = false);
    let is_held = is_dead(world, npc_oid)
        || movement_disabled(world, npc_oid)
        || crate::game_loop::abnormal::is_blocked_from_actions(world, npc_oid)
        || crate::game_loop::abnormal::is_control_blocked(world, npc_oid)
        || world.objects.has_component::<Casting>(&npc_oid);
    if is_held {
        return;
    }
    let (Some((x, y, z)), Some((attacker_x, attacker_y, _))) =
        (pos_of(world, npc_oid), pos_of(world, attacker))
    else {
        return;
    };
    let (away_x, away_y) = (f64::from(x - attacker_x), f64::from(y - attacker_y));
    let distance = away_x.hypot(away_y);
    let (direction_x, direction_y) = if distance > 0.0 {
        (away_x / distance, away_y / distance)
    } else {
        (1.0, 0.0)
    };
    let (to_x, to_y, to_z) = world.geo.get_valid_location(
        x,
        y,
        z,
        x + (direction_x * RETREAT_STEP) as i32,
        y + (direction_y * RETREAT_STEP) as i32,
        z,
    );
    if (to_x, to_y) == (x, y) {
        return;
    }
    set_running(world, npc_oid);
    set_move_to_intention(world, npc_oid, to_x, to_y, to_z);
    with_memory(world, npc_oid, |memory| memory.is_retreating = true);
}

/// A stun or a root can end the walk early, and then nobody reports an arrival.
pub(super) fn end_stopped_retreat(world: &mut World, npc_oid: i32) {
    let is_walking = world.objects.has_component::<Movement>(&npc_oid)
        || world.objects.has_component::<PathWait>(&npc_oid);
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid)
        && ai.is_retreating()
        && !is_walking
    {
        ai.intention = NpcIntention::Active;
    }
}
