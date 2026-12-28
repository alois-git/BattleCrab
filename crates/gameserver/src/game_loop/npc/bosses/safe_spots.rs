//! Raid bosses leave no safe spots, as in the C4 scripts `raid_boss_standard` and
//! `raid_boss_party`.
//!
//! A boss looks for a way to its target about once a second. When more than ten
//! searches in a row have failed, the next hit brings the boss right next to the
//! player it cannot reach.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::death;
use crate::game_loop::helpers::{instance_of, is_dead};
use crate::game_loop::npc::minions::{self, MinionOf};
use crate::game_loop::npc::{self, ai, bosses::raid_curse, walkers::WalkState};
use crate::game_loop::servitor;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::space::zones::in_zone;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::{distance_2d, within_2d};
use crate::model::components::space::PathWait;
use crate::model::components::stats::Vitals;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// These two have the type of a raid boss, but not its C4 script.
const BENOM: i32 = 29054;
const MASTER_ANAYS: i32 = 25517;

const MAX_FAILED_PATH_SEARCHES: u32 = 10;
const JUMP_TO_TOP_TARGET_RANGE: f64 = 1000.0;
const MASTER_PULL_DISTANCE: f64 = 1500.0;
/// The share of a servitor's hate that its master gets too.
const MASTER_HATE_SHARE: f64 = 0.1;
/// Someone higher above the ground than this is flying or falling.
const MAX_HEIGHT_ABOVE_GROUND: i32 = 100;
const HOME_CHECK_PERIOD_TICKS: u64 = 60 * TICKS_PER_SECOND;

fn leaves_no_safe_spots(world: &World, npc_oid: i32) -> bool {
    npc::npc_template(world, npc_oid).is_some_and(|template| {
        template.type_name == "RaidBoss" && !matches!(template.id, BENOM | MASTER_ANAYS)
    })
}

/// Counts a search that found no way to the target. Only a fight counts.
pub(crate) fn note_failed_path_search(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid)
        && ai.intention == NpcIntention::Attack
    {
        ai.failed_path_searches += 1;
    }
}

pub(crate) fn note_target_reachable(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.failed_path_searches = 0;
    }
}

fn failed_path_searches(world: &World, npc_oid: i32) -> u32 {
    world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .map_or(0, |ai| ai.failed_path_searches)
}

/// A hit on a raid boss, or on one of its minions.
pub(crate) fn on_hit(world: &mut World, victim: i32, attacker: i32, hate: f64) {
    if leaves_no_safe_spots(world, victim) {
        if raid_curse::should_curse(world, victim, attacker) {
            return;
        }
        involve_master_of_servitor(world, victim, attacker, hate);
        chase_out_of_safe_spot(world, victim, attacker, MAX_FAILED_PATH_SEARCHES);
        return;
    }
    let Some(&MinionOf(boss)) = world.objects.get_component::<MinionOf>(&victim) else {
        return;
    };
    let is_out_of_reach = failed_path_searches(world, boss) > 8;
    if is_out_of_reach
        && leaves_no_safe_spots(world, boss)
        && !is_dead(world, boss)
        && !raid_curse::should_curse(world, boss, attacker)
    {
        let max_failed_searches = 8 + world.roll(13) as u32;
        chase_out_of_safe_spot(world, boss, attacker, max_failed_searches);
    }
}

fn chase_out_of_safe_spot(world: &mut World, boss: i32, attacker: i32, max_failed_searches: u32) {
    if in_zone(world, boss, ZoneKind::Peace) {
        ai::clear_aggro(world, boss);
        ai::set_active(world, boss);
        teleport_home(world, boss);
        return;
    }
    if failed_path_searches(world, boss) <= max_failed_searches {
        return;
    }
    let top_target = world
        .objects
        .get_component::<AggroList>(&boss)
        .and_then(AggroList::most_hated)
        .filter(|&target| within_2d(world, boss, target, JUMP_TO_TOP_TARGET_RANGE));
    if let Some(target) = top_target {
        jump_onto(world, boss, target);
    } else if jump_onto(world, boss, attacker) {
        let hate = hate_of(world, boss, attacker).max(1.0);
        forget_hate_of_everyone(world, boss);
        minions::add_hate(world, boss, attacker, hate);
    }
}

fn hate_of(world: &World, boss: i32, target: i32) -> f64 {
    world
        .objects
        .get_component::<AggroList>(&boss)
        .and_then(|aggro| aggro.0.get(&target))
        .map_or(0.0, |info| info.hate)
}

/// Keeps the damage that each attacker has done, which decides who gets the
/// loot.
fn forget_hate_of_everyone(world: &mut World, boss: i32) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&boss) {
        for info in aggro.0.values_mut() {
            info.hate = 0.0;
        }
    }
}

/// A servitor cannot fight the boss for a master who stays out of the fight.
fn involve_master_of_servitor(world: &mut World, boss: i32, servitor: i32, hate: f64) {
    let Some(master) = servitor::owner_of(world, servitor)
        .filter(|&master| servitor::servitor_of(world, master) == Some(servitor))
        .filter(|&master| !is_dead(world, master))
    else {
        return;
    };
    minions::add_hate(world, boss, master, hate * MASTER_HATE_SHARE);
    let is_far = distance_2d(world, boss, master).is_some_and(|d| d > MASTER_PULL_DISTANCE);
    if is_far && instance_of(world, boss) == instance_of(world, master) {
        death::teleport_to_object(world, master, boss);
    }
}

/// The boss jumps onto the player it hates most when it sees them cast a spell
/// from a place it cannot reach.
pub(crate) fn on_spell_seen(world: &mut World, boss: i32, caster: i32) {
    let is_wounded = world
        .objects
        .get_component::<Vitals>(&boss)
        .is_some_and(|v| !v.dead && v.cur_hp < f64::from(v.max_hp));
    let is_top_target = world
        .objects
        .get_component::<AggroList>(&boss)
        .and_then(AggroList::most_hated)
        == Some(caster);
    if is_wounded
        && is_top_target
        && failed_path_searches(world, boss) > MAX_FAILED_PATH_SEARCHES
        && leaves_no_safe_spots(world, boss)
        && !raid_curse::should_curse(world, boss, caster)
    {
        jump_onto(world, boss, caster);
    }
}

/// Teleports the boss onto the target, if it can stand there.
fn jump_onto(world: &mut World, boss: i32, target: i32) -> bool {
    let Some((x, y, z)) = place_to_stand_at(world, boss, target) else {
        return false;
    };
    teleport(world, boss, (x, y, z));
    true
}

fn place_to_stand_at(world: &World, boss: i32, target: i32) -> Option<(i32, i32, i32)> {
    let from = pos_of(world, boss)?;
    let (x, y, z) = pos_of(world, target)?;
    let ground_z = world.geo.get_height(x, y, z);
    let is_on_the_ground = (z - ground_z).abs() <= MAX_HEIGHT_ABOVE_GROUND;
    let is_behind_closed_door = world.geo.doors.is_walk_blocked(from, (x, y))
        || world.geo.doors.is_walk_blocked((x, y, ground_z), (from.0, from.1));
    // The lairs of the bosses are no-restart zones.
    let zones = &world.data.zone_data;
    let leaves_its_lair = zones
        .zones_at(from.0, from.1, from.2)
        .filter(|zone| zone.kind == ZoneKind::NoRestart)
        .any(|lair| !lair.contains(x, y, z));
    let is_allowed = is_on_the_ground
        && !is_behind_closed_door
        && !leaves_its_lair
        && !is_dead(world, target)
        && !in_zone(world, target, ZoneKind::Peace)
        && instance_of(world, boss) == instance_of(world, target);
    is_allowed.then_some((x, y, ground_z))
}

fn teleport(world: &mut World, boss: i32, (x, y, z): (i32, i32, i32)) {
    // The answer to an older path search must not move the boss away again.
    world.objects.remove_component::<PathWait>(&boss);
    note_target_reachable(world, boss);
    npc::relocate_npc(world, boss, x, y, z, 0);
}

fn teleport_home(world: &mut World, boss: i32) {
    let home = world
        .objects
        .get_component::<Npc>(&boss)
        .map(|npc| npc.spawn_loc);
    if let Some((x, y, z)) = home {
        teleport(world, boss, (x, y, z));
    }
}

pub(crate) fn schedule_home_check(world: &mut World) {
    world.scheduler.schedule(
        world.tick + HOME_CHECK_PERIOD_TICKS,
        ScheduledTask::RaidBossHomeCheck,
    );
}

/// Every minute, a boss that strayed from its home and is not fighting has 1
/// chance in 2 to be teleported back.
pub(crate) fn handle_home_check(world: &mut World) {
    schedule_home_check(world);
    let boss_ids: Vec<i32> = world.boss_spawn_refs.keys().copied().collect();
    let bosses: Vec<i32> = boss_ids
        .into_iter()
        .flat_map(|npc_id| world.npcs_with_id(npc_id).to_vec())
        .collect();
    for boss in bosses {
        if has_strayed(world, boss) && world.roll(2) == 0 {
            teleport_home(world, boss);
        }
    }
}

fn has_strayed(world: &World, boss: i32) -> bool {
    let is_fighting = world
        .objects
        .get_component::<NpcAi>(&boss)
        .is_none_or(|ai| ai.intention == NpcIntention::Attack);
    let is_on_a_route = world.objects.has_component::<WalkState>(&boss);
    if is_fighting || is_on_a_route || is_dead(world, boss) || !leaves_no_safe_spots(world, boss) {
        return false;
    }
    let (Some(npc), Some((x, y, _))) = (
        world.objects.get_component::<Npc>(&boss),
        pos_of(world, boss),
    ) else {
        return false;
    };
    let from_home = f64::from(x - npc.spawn_loc.0).hypot(f64::from(y - npc.spawn_loc.1));
    npc.can_return_to_spawn_point && from_home > f64::from(world.cfg.npc.max_drift_range)
}
