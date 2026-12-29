//! The raid curse. It keeps characters of a high level from killing raid bosses for others.
//!
//! A player, pet or servitor that is more than 8 levels above a raid boss is cursed when it
//! attacks the boss, or when it casts a skill near a fighting one. As on the official C4
//! server, the attacker's own level counts, and a servitor is cursed instead of its owner.

use crate::game_loop::npc::lvl_of_npc;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::{abnormal, helpers, npc, servitor};
use crate::model::Player;
use crate::world::World;

/// Silence, for helping from a distance.
pub(crate) const RAID_CURSE: i32 = 4215;
/// Petrification, for attacking the boss.
pub(crate) const RAID_CURSE2: i32 = 4515;

/// The curse needs a difference of more than 8 levels, so it starts at 9.
const LEVEL_GAP: i32 = 8;

/// Whether this NPC curses attackers whose level is too high. Raid bosses and grand bosses
/// do, and so do the minions of a raid boss.
pub(crate) fn gives_raid_curse(world: &World, npc_oid: i32) -> bool {
    let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
    else {
        return false;
    };
    if is_raid_template(world, npc.npc_id) {
        return true;
    }
    if world
        .objects
        .has_component::<crate::game_loop::npc::minions::RaidMinion>(&npc_oid)
    {
        return true;
    }
    // The minions of a raid boss curse too.
    world
        .objects
        .get_component::<crate::game_loop::npc::minions::MinionOf>(&npc_oid)
        .and_then(|m| world.objects.get_component::<crate::model::npc::Npc>(&m.0))
        .is_some_and(|master| is_raid_template(world, master.npc_id))
}

fn is_raid_template(world: &World, npc_id: i32) -> bool {
    world
        .data
        .npc_data
        .get(npc_id)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"))
}

/// Whether this raid monster curses the creature instead of fighting it.
pub(crate) fn should_curse(world: &World, npc_oid: i32, attacker_oid: i32) -> bool {
    gives_raid_curse(world, npc_oid) && is_too_strong_for(world, npc_oid, attacker_oid)
}

/// More than 8 levels above the NPC, while raids curse such creatures.
pub(crate) fn is_too_strong_for(world: &World, npc_oid: i32, attacker_oid: i32) -> bool {
    if world.cfg.npc.disable_raid_curse || !is_playable(world, attacker_oid) {
        return false;
    }
    let boss_level = lvl_of_npc(world, npc_oid).unwrap_or(0);
    helpers::level_of(world, attacker_oid).is_some_and(|level| level > boss_level + LEVEL_GAP)
}

fn is_playable(world: &World, oid: i32) -> bool {
    world.objects.has_component::<Player>(&oid) || servitor::owner_of(world, oid).is_some()
}

/// Petrifies an attacker of a much higher level, and the boss forgets it, as in
/// the C4 script `raid_boss_standard`. This is called after the damage, because
/// the hit that brings the curse still counts there.
pub(crate) fn on_raid_attacked(world: &mut World, npc_oid: i32, attacker_oid: i32) {
    if !should_curse(world, npc_oid, attacker_oid) {
        return;
    }
    npc::ai::stop_hating(world, npc_oid, attacker_oid);
    if !abnormal::has_buff(world, attacker_oid, RAID_CURSE2) {
        apply_curse(world, npc_oid, attacker_oid, RAID_CURSE2);
    }
}

/// A character of too high a level who casts near a fighting raid boss is silenced, even
/// without touching the boss. This also catches helpers outside of the fight.
pub(crate) fn on_skill_cast_near_raid(world: &mut World, caster_oid: i32) {
    if world.cfg.npc.disable_raid_curse || !is_playable(world, caster_oid) {
        return;
    }
    let nearby = crate::game_loop::space::visibility::visible_creatures(world, caster_oid);
    for npc_oid in nearby {
        if !crate::geo::distance::within_2d(world, caster_oid, npc_oid, PARTY_RANGE) {
            continue;
        }
        if !in_combat(world, npc_oid) || !should_curse(world, npc_oid, caster_oid) {
            continue;
        }
        apply_curse(world, npc_oid, caster_oid, RAID_CURSE);
        return; // one curse is enough
    }
}

/// How near a caster must be to the boss.
const PARTY_RANGE: f64 = 1500.0;

/// Only a boss that is fighting curses.
fn in_combat(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::npc::AggroList>(&npc_oid)
        .is_some_and(|a| !a.0.is_empty())
}

/// The boss itself is the caster, so its level decides whether the debuff succeeds.
pub(crate) fn apply_curse(world: &mut World, npc_oid: i32, victim_oid: i32, skill_id: i32) {
    let Some(skill) = skill_by_id(world, skill_id, 1) else {
        return;
    };
    crate::game_loop::skills::effects::apply_continuous_effects(
        world, npc_oid, victim_oid, &skill, None,
    );
}
