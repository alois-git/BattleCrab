//! Effects on the hate of an NPC: adding, clearing and redirecting it.

use super::control::{confuse_chance_passes, random_bystander};
use crate::game_loop::helpers;
use crate::model::skill::Skill;
use crate::world::World;

/// Moves a monster's hate for the caster to a random creature nearby, so that it attacks
/// that one instead (Confusion 2, Switch 12).
pub(crate) fn randomize_hate(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
) {
    if target_oid == caster_oid || !crate::game_loop::combat::is_npc_oid(target_oid) {
        return;
    }
    if !confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    // Never the caster and never a monster of the same faction.
    let Some(victim) = random_bystander(world, target_oid, caster_oid) else {
        return;
    };
    if let Some(aggro) = world
        .objects
        .get_component_mut::<crate::model::npc::AggroList>(&target_oid)
    {
        // The hate is moved to the victim, not copied.
        let hate = aggro.0.get(&caster_oid).map(|i| i.hate).unwrap_or(0.0);
        aggro.0.remove(&caster_oid);
        aggro.0.entry(victim).or_default().hate += hate;
    }
}

/// Makes a player or a summon target the caster. It does nothing to monsters.
///
/// Without a `chance` it always works, and the victim cannot change the target until the
/// effect ends. With a `chance` it only changes the target once.
pub(crate) fn target_me(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: Option<i32>,
) {
    if !world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
    {
        return;
    }
    if let Some(chance) = chance
        && !confuse_chance_passes(world, caster_oid, target_oid, skill, chance)
    {
        return;
    }
    let caster_oid = super::credited_creature(world, caster_oid);
    // The player sees the new target selected.
    let already = crate::game_loop::combat::target::current(world, target_oid);
    if already != Some(caster_oid)
        && let Some(client_id) = helpers::client_for_player(world, target_oid)
    {
        crate::game_loop::combat::target::set_target(
            world,
            client_id,
            target_oid,
            Some(caster_oid),
        );
    }
    if chance.is_none() {
        world.objects.add_components(
            &target_oid,
            crate::model::components::combat::LockedTarget(caster_oid),
        );
    }
}

/// Changes a monster's hate for the caster without doing damage. A monster that gets more
/// hate attacks.
pub(crate) fn add_hate(world: &mut World, caster_oid: i32, target_oid: i32, power: f64) {
    let Some(aggro) = world
        .objects
        .get_component_mut::<crate::model::npc::AggroList>(&target_oid)
    else {
        return;
    };
    if power >= 0.0 {
        aggro.0.entry(caster_oid).or_default().hate += power;
    } else if let Some(entry) = aggro.0.get_mut(&caster_oid) {
        entry.hate = (entry.hate + power).max(0.0);
    }
    if power > 0.0
        && world
            .objects
            .get_component::<crate::model::npc::NpcAi>(&target_oid)
            .is_some_and(|ai| ai.intention != crate::model::npc::NpcIntention::Attack)
    {
        crate::game_loop::ai::set_attack_intention(world, target_oid);
    }
}

/// May make a monster forget everybody it hates and stop fighting. The chance depends on
/// the level difference and the target's resistances, so Repose (1034) or Peace (1075)
/// works less often on a boss.
pub(crate) fn delete_hate(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
) {
    if !confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    crate::game_loop::ai::clear_aggro(world, target_oid);
    crate::game_loop::ai::set_active(world, target_oid);
}

/// May make a monster forget its hate for the caster, for example with Bluff (358) or
/// Forget (1156). It stops fighting, and then turns on whoever it hates most of the others.
pub(crate) fn delete_hate_of_me(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
) {
    if !confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    if let Some(aggro) = world
        .objects
        .get_component_mut::<crate::model::npc::AggroList>(&target_oid)
        && let Some(entry) = aggro.0.get_mut(&caster_oid)
    {
        entry.hate = 0.0;
    }
    crate::game_loop::ai::set_active(world, target_oid);
}
