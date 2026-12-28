//! Raid bosses and their minions leave no safe spots, as in the C4 scripts
//! `raid_boss_standard`, `raid_boss_party` and `raid_private_standard`.
//!
//! A monster looks for a way to its target about once a second. When more than
//! ten searches in a row have failed, the next hit brings it right next to a
//! player it cannot reach. Ordinary monsters have a simpler rule, from the C4
//! script `warrior`: [`leave_no_safe_spot`].

use crate::data::npc_data::NpcTemplate;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::{self, death};
use crate::game_loop::helpers::{instance_of, is_dead, is_playable};
use crate::game_loop::npc::minions::{self, MinionOf, Minions};
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::npc::{self, ai, bosses::raid_curse, walkers::WalkState};
use crate::game_loop::servitor;
use crate::game_loop::skills;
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
/// The only boss that has minions but does not answer for a hit on them.
const IXION: i32 = 29040;
/// `BOSS Heal` to `BOSS Reflect Damage`: exactly the minions with the C4 script
/// `raid_healer` know one of these.
const MINION_HEALER_SKILL_IDS: std::ops::RangeInclusive<i32> = 4209..=4214;

const MAX_FAILED_PATH_SEARCHES: u32 = 10;
const MIN_FAILED_PATH_SEARCHES_FOR_ANOTHER_VICTIM: u32 = 8;
/// A monster on the C4 server looks for a way at every step of this length.
const C4_CHASE_STEP_MS: u32 = 800;
const AI_PERIOD_MS: u32 = 1000;
const JUMP_TO_TOP_TARGET_RANGE: f64 = 1000.0;
const MASTER_PULL_DISTANCE: f64 = 1500.0;
/// The share of a servitor's hate that its master gets too.
const MASTER_HATE_SHARE: f64 = 0.1;
const MAX_DISTANCE_FROM_LEADER: f64 = 500.0;
const HOME_CHECK_PERIOD_TICKS: u64 = 60 * TICKS_PER_SECOND;

fn leaves_no_safe_spots(world: &World, npc_oid: i32) -> bool {
    npc::npc_template(world, npc_oid).is_some_and(|template| {
        template.type_name == "RaidBoss" && !matches!(template.id, BENOM | MASTER_ANAYS)
    })
}

fn leader_of_raid_minion(world: &World, npc_oid: i32) -> Option<i32> {
    let &MinionOf(leader) = world.objects.get_component::<MinionOf>(&npc_oid)?;
    leaves_no_safe_spots(world, leader).then_some(leader)
}

/// C4 calls such a boss `raid_boss_party`.
fn answers_for_its_minions(world: &World, boss: i32) -> bool {
    world.objects.has_component::<Minions>(&boss) && npc::npc_id_of(world, boss) != Some(IXION)
}

fn is_minion_healer(world: &World, minion: i32) -> bool {
    npc::npc_template(world, minion).is_some_and(is_healer)
}

pub(crate) fn is_healer(minion: &NpcTemplate) -> bool {
    minion
        .skill_list
        .iter()
        .any(|(skill_id, _)| MINION_HEALER_SKILL_IDS.contains(skill_id))
}

/// Counts a search that found no way to the target. Only a fight counts.
pub(crate) fn note_failed_path_search(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid)
        && ai.intention == NpcIntention::Attack
    {
        ai.failed_path_searches += 1;
    }
}

/// The target is in reach, or the monster cannot walk at the moment.
pub(crate) fn reset_failed_path_searches(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.failed_path_searches = 0;
    }
}

/// How many searches the C4 server would have made in the time of ours.
fn failed_path_searches(world: &World, npc_oid: i32) -> u32 {
    let failed_ai_turns = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .map_or(0, |ai| ai.failed_path_searches);
    match failed_ai_turns {
        0 => 0,
        turns => 1 + (turns - 1) * AI_PERIOD_MS / C4_CHASE_STEP_MS,
    }
}

/// A hit on a raid boss, or on one of its minions.
pub(crate) fn on_hit(world: &mut World, victim: i32, attacker: i32, hate: f64) {
    let leader = if leaves_no_safe_spots(world, victim) {
        on_boss_hit(world, victim, attacker, hate);
        victim
    } else if let Some(leader) = leader_of_raid_minion(world, victim) {
        if !is_dead(world, leader) && answers_for_its_minions(world, leader) {
            on_boss_minion_hit(world, leader, attacker, hate);
        }
        leader
    } else {
        return;
    };
    for minion in minions::live_pack(world, leader) {
        on_pack_member_hit(world, minion, victim, attacker, hate);
    }
}

/// The boss always ends up with the attacker. C4 first teleports it onto its
/// top target and then at once onto the attacker.
fn on_boss_hit(world: &mut World, boss: i32, attacker: i32, hate: f64) {
    if !raid_curse::should_curse(world, boss, attacker) {
        involve_master_of_servitor(world, boss, attacker, hate);
    }
    if in_zone(world, boss, ZoneKind::Peace) {
        if answers_for_its_minions(world, boss) {
            go_home_and_forget_the_fight(world, boss);
        } else {
            teleport_home(world, boss);
        }
        return;
    }
    if failed_path_searches(world, boss) <= MAX_FAILED_PATH_SEARCHES {
        return;
    }
    let is_top_target_far = top_target(world, boss)
        .is_some_and(|top| !within_2d(world, boss, top, JUMP_TO_TOP_TARGET_RANGE));
    if is_top_target_far && is_playable(world, attacker) {
        minions::add_hate(world, boss, attacker, hate);
    }
    jump_onto(world, boss, attacker);
}

fn on_boss_minion_hit(world: &mut World, boss: i32, attacker: i32, hate: f64) {
    if in_zone(world, boss, ZoneKind::Peace) {
        go_home_and_forget_the_fight(world, boss);
        return;
    }
    let max_failed_searches = max_failed_searches_for_another_victim(world, boss);
    chase_out_of_safe_spot(world, boss, attacker, hate, max_failed_searches);
}

fn on_pack_member_hit(world: &mut World, minion: i32, victim: i32, attacker: i32, hate: f64) {
    if in_zone(world, minion, ZoneKind::Peace) {
        go_home_and_forget_the_fight(world, minion);
        return;
    }
    if is_minion_healer(world, minion) {
        return;
    }
    let max_failed_searches = if minion == victim {
        MAX_FAILED_PATH_SEARCHES
    } else {
        max_failed_searches_for_another_victim(world, minion)
    };
    chase_out_of_safe_spot(world, minion, attacker, hate, max_failed_searches);
}

fn max_failed_searches_for_another_victim(world: &mut World, npc_oid: i32) -> u32 {
    let min = MIN_FAILED_PATH_SEARCHES_FOR_ANOTHER_VICTIM;
    if failed_path_searches(world, npc_oid) <= min {
        return min;
    }
    min + world.roll(13) as u32
}

fn chase_out_of_safe_spot(
    world: &mut World,
    npc_oid: i32,
    attacker: i32,
    hate: f64,
    max_failed_searches: u32,
) {
    if failed_path_searches(world, npc_oid) <= max_failed_searches {
        return;
    }
    let Some(top) = top_target(world, npc_oid) else {
        return;
    };
    if within_2d(world, npc_oid, top, JUMP_TO_TOP_TARGET_RANGE) {
        jump_onto(world, npc_oid, top);
    } else if jump_onto(world, npc_oid, attacker) {
        ai::forget_hate_of_everyone(world, npc_oid);
        if is_playable(world, attacker) {
            minions::add_hate(world, npc_oid, attacker, hate.max(1.0));
        }
    }
}

fn top_target(world: &World, npc_oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(AggroList::most_hated)
}

fn go_home_and_forget_the_fight(world: &mut World, npc_oid: i32) {
    ai::clear_aggro(world, npc_oid);
    ai::set_active(world, npc_oid);
    teleport_home(world, npc_oid);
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

/// An ordinary monster that is wounded and cannot reach its target jumps onto
/// it when the target hits it or one of its clan mates. Wizards do not.
pub(crate) fn leave_no_safe_spot(world: &mut World, npc_oid: i32, attacker: i32) {
    if failed_path_searches(world, npc_oid) > MAX_FAILED_PATH_SEARCHES
        && is_wounded(world, npc_oid)
        && top_target(world, npc_oid) == Some(attacker)
        && is_ordinary_monster(world, npc_oid)
        && !ai::spells::is_wizard(world, npc_oid)
    {
        jump_onto(world, npc_oid, attacker);
    }
}

fn is_wounded(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .is_some_and(|v| !v.dead && v.cur_hp < f64::from(v.max_hp))
}

/// A wounded monster jumps onto the player it hates most when it sees them cast
/// a spell from a place it cannot reach. Among the raid monsters only one with a
/// leader does, among the ordinary ones only one without a living leader.
pub(crate) fn on_spell_seen(world: &mut World, npc_oid: i32, caster: i32) {
    let leader = world
        .objects
        .get_component::<MinionOf>(&npc_oid)
        .map(|m| m.0);
    if leader.is_none_or(|leader| is_dead(world, leader)) {
        leave_no_safe_spot(world, npc_oid, caster);
    }
    if !world.objects.has_component::<MinionOf>(&npc_oid)
        || failed_path_searches(world, npc_oid) <= MAX_FAILED_PATH_SEARCHES
    {
        return;
    }
    let is_covered = leaves_no_safe_spots(world, npc_oid)
        || (leader_of_raid_minion(world, npc_oid).is_some() && !is_minion_healer(world, npc_oid));
    if is_covered
        && is_wounded(world, npc_oid)
        && top_target(world, npc_oid) == Some(caster)
        && !raid_curse::should_curse(world, npc_oid, caster)
    {
        jump_onto(world, npc_oid, caster);
    }
}

/// Lands on the ground at the target's place.
fn jump_onto(world: &mut World, npc_oid: i32, target: i32) -> bool {
    if is_dead(world, target) || instance_of(world, npc_oid) != instance_of(world, target) {
        return false;
    }
    let Some((x, y, z)) = pos_of(world, target) else {
        return false;
    };
    let ground_z = world.geo.get_height(x, y, z);
    teleport(world, npc_oid, (x, y, ground_z));
    true
}

/// The failed searches still count afterwards, until the AI finds its target in
/// reach.
fn teleport(world: &mut World, npc_oid: i32, place: (i32, i32, i32)) {
    // The answer to an older path search must not move the monster away again.
    world.objects.remove_component::<PathWait>(&npc_oid);
    combat::abort_attack(world, npc_oid);
    skills::cast::abort_all_skill_casters(world, npc_oid);
    ai::stop_npc(world, npc_oid);
    npc::teleport_in_view(world, npc_oid, place);
}

fn teleport_home(world: &mut World, npc_oid: i32) {
    let home = world
        .objects
        .get_component::<Npc>(&npc_oid)
        .map(|npc| npc.spawn_loc);
    if let Some(home) = home {
        teleport(world, npc_oid, home);
    }
}

pub(crate) fn schedule_home_check(world: &mut World) {
    world.scheduler.schedule(
        world.tick + HOME_CHECK_PERIOD_TICKS,
        ScheduledTask::RaidBossHomeCheck,
    );
}

/// Every minute, a boss that strayed from its home and is not fighting has 1
/// chance in 2 to be teleported back, and the minions that are away from their
/// boss and not fighting are teleported to it.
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
        if leaves_no_safe_spots(world, boss) && !is_dead(world, boss) {
            call_back_lost_minions(world, boss);
        }
    }
}

fn call_back_lost_minions(world: &mut World, boss: i32) {
    for minion in minions::live_pack(world, boss) {
        if !is_fighting(world, minion) && !within_2d(world, minion, boss, MAX_DISTANCE_FROM_LEADER)
        {
            jump_onto(world, minion, boss);
        }
    }
}

fn is_fighting(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_none_or(|ai| ai.intention == NpcIntention::Attack)
}

fn has_strayed(world: &World, boss: i32) -> bool {
    let is_on_a_route = world.objects.has_component::<WalkState>(&boss);
    if is_fighting(world, boss)
        || is_on_a_route
        || is_dead(world, boss)
        || !leaves_no_safe_spots(world, boss)
    {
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
