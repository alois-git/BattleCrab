//! Calls for help within a clan of monsters, when a fight starts and when a member dies.

use super::set_running;
use crate::game_loop::combat::ATTACK_TIMEOUT_TICKS;
use crate::game_loop::combat::pvp;
use crate::game_loop::helpers::{is_dead, is_playable};
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::quests::notify_faction_call;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::model::npc::AggroList;
use crate::model::npc::NpcAi;
use crate::model::npc::NpcIntention;
use crate::world::World;
/// A fighting NPC calls the members of its faction for help.
///
/// It only calls if the target has hurt this NPC. Otherwise walking up to one monster would
/// pull the whole camp. A monster that dies before its first think calls in
/// [`faction_call_on_kill`] instead.
pub(super) fn faction_call(world: &mut World, npc_oid: i32, target_oid: i32) {
    let Some((npc_id, help_range, collision)) = npc_id_of(world, npc_oid).and_then(|id| {
        world
            .data
            .npc_data
            .get(id)
            .map(|t| (id, t.clan_help_range, t.collision_radius))
    }) else {
        return;
    };
    if help_range <= 0
        || world
            .data
            .npc_data
            .get(npc_id)
            .is_none_or(|t| t.clans.is_empty())
    {
        return;
    }

    // This NPC must have been attacked by the target.
    let was_attacked = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(|a| a.0.get(&target_oid))
        .is_some_and(|info| info.damage > 0.0);
    if !was_attacked {
        return;
    }

    let hate = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(|a| a.0.get(&target_oid))
        .map(|i| i.hate)
        .unwrap_or(1.0);
    let target_is_player = world
        .objects
        .has_component::<crate::model::Player>(&target_oid);
    let Some(target_pos) = maybe_position(world, target_oid) else {
        return;
    };

    // Here the caller's collision radius is added to the range, and some NPCs ignore
    // certain callers. [`faction_call_on_kill`] does neither.
    let recruits = faction_recruits(
        world,
        npc_oid,
        help_range as f64 + collision,
        target_pos.z,
        true,
    );

    let is_told_by_hits = tells_clan_by_hits(world, npc_oid, target_oid);
    for other in recruits {
        if is_told_by_hits && is_ordinary_monster(world, other) {
            continue;
        }
        // Against a player the helper gets only 1 hate, so that it can choose its own
        // target. Against anything else it takes over the hate of the caller.
        let added = if target_is_player { 1.0 } else { hate };
        recruit_to_attack(world, other, target_oid, added);
        let attacker = pvp::acting_player(world, target_oid);
        notify_faction_call(world, other, npc_oid, attacker, attacker != target_oid);
    }
}

/// When a monster dies, the members of its faction attack the killer.
///
/// [`faction_call`] only runs when the monster thinks, so this is what brings the pack when
/// a monster dies from the first hit. The killer must be a player or a summon and not a GM.
pub(crate) fn faction_call_on_kill(world: &mut World, npc_oid: i32, killer_oid: i32) {
    // Only a player or a summon, not another NPC.
    let killer_is_playable = world
        .objects
        .has_component::<crate::model::Player>(&killer_oid)
        || world
            .objects
            .has_component::<crate::model::components::summons::ServitorOf>(&killer_oid);
    if !killer_is_playable {
        return;
    }
    // Nobody helps against a GM.
    let actor = pvp::acting_player(world, killer_oid);
    if world
        .objects
        .get_component::<crate::model::Player>(&actor)
        .is_some_and(|p| p.is_gm(&world.data))
    {
        return;
    }

    let Some(help_range) = npc_id_of(world, npc_oid)
        .and_then(|id| world.data.npc_data.get(id))
        .filter(|t| !t.clans.is_empty())
        .map(|t| t.clan_help_range)
    else {
        return;
    };
    if help_range <= 0 {
        return;
    }

    let Some(killer_pos) = maybe_position(world, killer_oid) else {
        return;
    };

    // The hate goes to the killer itself, so a summon draws the pack to itself.
    let is_told_by_hits = tells_clan_by_hits(world, npc_oid, killer_oid);
    for other in faction_recruits(world, npc_oid, help_range as f64, killer_pos.z, false) {
        if is_told_by_hits && is_ordinary_monster(world, other) {
            continue;
        }
        recruit_to_attack(world, other, killer_oid, 1.0);
        let attacker = pvp::acting_player(world, killer_oid);
        notify_faction_call(world, other, npc_oid, attacker, attacker != killer_oid);
    }
}

/// An ordinary monster tells its ordinary clan mates about every hit, see
/// [`super::hit_response`]. The calls here are left for the others.
fn tells_clan_by_hits(world: &World, npc_oid: i32, target_oid: i32) -> bool {
    is_playable(world, target_oid) && is_ordinary_monster(world, npc_oid)
}

/// The members of the caller's faction that would answer a call. They must be alive, in
/// range and not already fighting, because otherwise the whole group would change its
/// target again and again.
///
/// With `honor_ignore_list` NPCs do not answer callers that their template tells them to
/// ignore.
fn faction_recruits(
    world: &World,
    caller_oid: i32,
    range: f64,
    target_z: i32,
    honor_ignore_list: bool,
) -> Vec<i32> {
    let (Some(caller_id), Some(pos), Some(region)) = (
        npc_id_of(world, caller_oid),
        maybe_position(world, caller_oid),
        region_cell_of(world, caller_oid),
    ) else {
        return Vec::new();
    };

    let nearby: Vec<i32> = world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != caller_oid)
        .collect();

    let mut recruits: Vec<i32> = Vec::new();
    for other in nearby {
        let Some(opos) = maybe_position(world, other) else {
            continue;
        };
        if is_dead(world, other) {
            continue;
        }
        // The range is measured around the caller. The target must also be within 600 units
        // of height, so that nobody comes from another floor of a tower.
        let dist_sq = ((opos.x - pos.x) as f64).powi(2)
            + ((opos.y - pos.y) as f64).powi(2)
            + ((opos.z - pos.z) as f64).powi(2);
        if dist_sq > range * range || (opos.z - target_z).abs() > 600 {
            continue;
        }
        if world
            .objects
            .get_component::<NpcAi>(&other)
            .is_none_or(|ai| ai.intention == NpcIntention::Attack)
        {
            continue;
        }
        let Some(other_id) = npc_id_of(world, other) else {
            continue;
        };
        let (Some(mine), Some(theirs)) = (
            world.data.npc_data.get(caller_id),
            world.data.npc_data.get(other_id),
        ) else {
            continue;
        };
        if !mine.shares_clan_with(theirs)
            || (honor_ignore_list && theirs.ignore_clan_npc_ids.contains(&caller_id))
        {
            continue;
        }
        recruits.push(other);
    }
    recruits
}

/// Makes a clan mate that answered the call hate the target and attack it.
fn recruit_to_attack(world: &mut World, recruit_oid: i32, target_oid: i32, hate: f64) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&recruit_oid) {
        let entry = aggro.0.entry(target_oid).or_default();
        entry.hate += hate;
    }
    set_running(world, recruit_oid);
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&recruit_oid) {
        ai.intention = NpcIntention::Attack;
        ai.attack_timeout_tick = world.tick + ATTACK_TIMEOUT_TICKS;
    }
}
