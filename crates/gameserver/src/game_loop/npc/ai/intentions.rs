//! Gives an NPC something to do and raises its hate, for scripts, quests and events.

use super::move_npc_to;
use crate::game_loop::combat::ATTACK_TIMEOUT_TICKS;
use crate::model::npc::AggroList;
use crate::model::npc::NpcAi;
use crate::model::npc::NpcIntention;
use crate::world::World;
pub(crate) fn max_hate(world: &World, victim_oid: i32) -> f64 {
    world
        .objects
        .get_component::<AggroList>(&victim_oid)
        .map(|a| a.0.values().map(|i| i.hate).fold(0.0_f64, f64::max))
        .unwrap_or(0.0)
}
/// The NPC starts to fight, and the time after which it gives up starts again. Its target
/// is whoever it hates most, so the caller must add the hate.
pub(crate) fn set_attack_intention(world: &mut World, npc_oid: i32) {
    let deadline = world.tick + ATTACK_TIMEOUT_TICKS;
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.intention = NpcIntention::Attack;
        ai.attack_timeout_tick = deadline;
    }
}

/// The NPC stops fighting and looks around again, but keeps running if it was.
/// [`set_active`] also makes it walk.
pub(crate) fn set_active_intention(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.intention = NpcIntention::Active;
    }
}

/// Makes an NPC walk to a point. While it walks it does not think about attacking, for
/// example during fear. This is true even if the walk cannot start.
///
/// For players there is [`crate::game_loop::space::position::intention_move_to`].
pub(crate) fn set_move_to_intention(world: &mut World, npc_oid: i32, x: i32, y: i32, z: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.intention = NpcIntention::MoveTo;
        ai.memory.is_retreating = false;
    }
    move_npc_to(world, npc_oid, x, y, z);
}

/// Makes the target the creature that the NPC hates most, by a single point, so that others
/// can win it back. [`minions::add_hate`] adds an amount instead.
///
/// Returns false if the NPC cannot hate at all.
pub(crate) fn set_top_hate(world: &mut World, npc_oid: i32, target_oid: i32) -> bool {
    let top = max_hate(world, npc_oid);
    let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) else {
        return false;
    };
    aggro.0.entry(target_oid).or_default().hate = top + 1.0;
    true
}

/// Makes the NPC attack the target now, for example after a taunt or as an order to a
/// servitor.
pub(crate) fn force_attack_target(world: &mut World, npc_oid: i32, target_oid: i32) {
    if set_top_hate(world, npc_oid, target_oid) {
        set_attack_intention(world, npc_oid);
    }
}
