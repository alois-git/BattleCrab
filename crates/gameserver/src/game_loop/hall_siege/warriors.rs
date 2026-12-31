//! How the warriors of a flag war fight, as in the aCis scripts `AgitWarrior`, `AgitWizard`,
//! `AgitWarriorFlee`, `AgitWizardFlee` and `AgitThief`.
//!
//! A warrior attacks every player and every warrior of another clan that it sees, first the
//! nearest one. The five warriors of a hall differ in the skill they use and in whether they
//! run away with little health.

use super::flag_war::{FlagWarHall, hall};
use crate::game_loop::npc::ai;
use crate::game_loop::skills::effects::control::run_from;
use crate::game_loop::space::position::pos_of;
use crate::model::components::space::{Movement, PathWait};
use crate::model::components::stats::Vitals;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const LOOK_AROUND_MS: i64 = 1000;
const SIGHT_RANGE: f64 = 1000.0;
const SKILL_CHANCE: i32 = 10;
const SKILL_LEVEL: i32 = 6;
const FLIGHT_DISTANCE: f64 = 500.0;
/// Between these two shares of its health a warrior runs away now and then, for a moment.
/// Below the lower one it runs away for good.
const FLIGHT_BELOW_HP: f64 = 0.5;
const FLIGHT_FOR_GOOD_BELOW_HP: f64 = 0.3;
const FLIGHT_CHANCE: i32 = 10;
const FLIGHT_TICKS: u64 = 5 * crate::game_loop::time::TICKS_PER_SECOND;

#[derive(Clone, Copy, PartialEq)]
enum SkillTarget {
    Attacker,
    Itself,
}

struct FightingStyle {
    skill_id: Option<i32>,
    skill_target: SkillTarget,
    runs_away: bool,
}

/// In the order of the hall's `allies`.
const STYLES: [FightingStyle; 5] = [
    // NPC Strike
    FightingStyle {
        skill_id: Some(4032),
        skill_target: SkillTarget::Attacker,
        runs_away: false,
    },
    FightingStyle {
        skill_id: None,
        skill_target: SkillTarget::Attacker,
        runs_away: true,
    },
    // NPC Aura Burn
    FightingStyle {
        skill_id: Some(4077),
        skill_target: SkillTarget::Attacker,
        runs_away: false,
    },
    // NPC Heal
    FightingStyle {
        skill_id: Some(4065),
        skill_target: SkillTarget::Itself,
        runs_away: true,
    },
    // Hold. In aCis the thief roots itself.
    FightingStyle {
        skill_id: Some(4047),
        skill_target: SkillTarget::Attacker,
        runs_away: true,
    },
];

fn style_of(hall: &FlagWarHall, npc_id: i32) -> Option<&'static FightingStyle> {
    let index = hall.allies.iter().position(|&ally| ally == npc_id)?;
    STYLES.get(index)
}

/// The hall and the clan that a warrior fights for.
fn side_of(world: &World, warrior: i32) -> Option<(i32, i32)> {
    world.hall_sieges.values().find_map(|siege| {
        siege
            .flag_war
            .clans
            .iter()
            .find(|(_, clan)| clan.warrior_oid == Some(warrior))
            .map(|(&clan_id, _)| (siege.hall_id, clan_id))
    })
}

/// Whether the two do not fight for the same clan. A player without a clan is an enemy of
/// every warrior, all other NPCs are none.
pub(crate) fn is_enemy(world: &World, warrior: i32, other: i32) -> bool {
    let Some((hall_id, clan_id)) = side_of(world, warrior) else {
        return false;
    };
    let player = crate::game_loop::combat::pvp::acting_player(world, other);
    if world.objects.has_component::<crate::model::Player>(&player) {
        return crate::game_loop::clans::clan_of_or_zero(world, player) != clan_id;
    }
    side_of(world, other)
        .is_some_and(|(other_hall, other_clan)| other_hall == hall_id && other_clan != clan_id)
}

pub(super) fn schedule_look_around(world: &mut World, hall_id: i32, warrior: i32) {
    crate::game_loop::time::schedule_in_ms(
        world,
        LOOK_AROUND_MS,
        ScheduledTask::FlagWarLookAround {
            hall_id,
            warrior_oid: warrior,
        },
    );
}

fn is_standing_warrior(world: &World, hall_id: i32, warrior: i32) -> bool {
    side_of(world, warrior).is_some_and(|(hall, _)| hall == hall_id)
        && !crate::game_loop::helpers::is_dead(world, warrior)
}

/// Every second a warrior without a fight attacks the nearest enemy in sight.
pub(crate) fn look_around(world: &mut World, hall_id: i32, warrior: i32) {
    if !is_standing_warrior(world, hall_id, warrior) {
        return;
    }
    schedule_look_around(world, hall_id, warrior);
    end_finished_walk(world, warrior);
    if is_fighting(world, warrior) || is_running_away(world, hall_id, warrior) {
        return;
    }
    if let Some(enemy) = nearest_enemy(world, warrior) {
        ai::force_attack_target(world, warrior, enemy);
    }
}

pub(super) fn is_busy(world: &World, hall_id: i32, warrior: i32) -> bool {
    is_fighting(world, warrior) || is_running_away(world, hall_id, warrior)
}

fn is_fighting(world: &World, warrior: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&warrior)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack)
}

/// Nobody reports the end of a walk, and until then the warrior would think of nothing else.
fn end_finished_walk(world: &mut World, warrior: i32) {
    let is_walking = world.objects.has_component::<Movement>(&warrior)
        || world.objects.has_component::<PathWait>(&warrior);
    let was_walking = world
        .objects
        .get_component::<NpcAi>(&warrior)
        .is_some_and(|ai| ai.intention == NpcIntention::MoveTo);
    if was_walking && !is_walking {
        ai::set_active_intention(world, warrior);
    }
}

fn nearest_enemy(world: &World, warrior: i32) -> Option<i32> {
    let region = crate::game_loop::space::position::region_cell_of(world, warrior)?;
    let mut in_view = world.npcs_visible_from(region);
    in_view.extend(world.players_visible_from(region));
    in_view
        .into_iter()
        .filter(|&other| {
            other != warrior
                && !crate::game_loop::helpers::is_dead(world, other)
                && is_enemy(world, warrior, other)
                && crate::game_loop::combat::target::is_auto_attackable(world, warrior, other)
        })
        .filter_map(|other| Some((other, distance(world, warrior, other)?)))
        .filter(|&(other, distance)| {
            distance <= SIGHT_RANGE
                && crate::game_loop::space::sight::can_see(world, warrior, other)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(other, _)| other)
}

fn distance(world: &World, from: i32, to: i32) -> Option<f64> {
    let (x, y, z) = pos_of(world, from)?;
    let (to_x, to_y, to_z) = pos_of(world, to)?;
    let flat = f64::from(to_x - x).hypot(f64::from(to_y - y));
    Some(flat.hypot(f64::from(to_z - z)))
}

fn is_running_away(world: &World, hall_id: i32, warrior: i32) -> bool {
    world.hall_sieges.get(&hall_id).is_some_and(|siege| {
        siege
            .flag_war
            .clans
            .values()
            .any(|c| c.warrior_oid == Some(warrior) && c.warrior_flees_until_tick > world.tick)
    })
}

pub(crate) fn on_killed(world: &mut World, npc_oid: i32) {
    if let Some((hall_id, _)) = side_of(world, npc_oid) {
        super::flag_war::on_warrior_killed(world, hall_id, npc_oid);
    }
}

/// Somebody has hit a warrior, and it is still alive.
pub(crate) fn on_hit(world: &mut World, warrior: i32, attacker: i32) {
    let Some((hall_id, clan_id)) = side_of(world, warrior) else {
        return;
    };
    if !is_enemy(world, warrior, attacker) {
        ai::stop_hating(world, warrior, attacker);
        return;
    }
    let npc_id = world
        .objects
        .get_component::<Npc>(&warrior)
        .map_or(0, |npc| npc.npc_id);
    let Some(style) = hall(hall_id).and_then(|h| style_of(h, npc_id)) else {
        return;
    };
    if style.runs_away && !is_running_away(world, hall_id, warrior) {
        let until_tick = end_of_new_flight(world, warrior);
        if let Some(clan) = world
            .hall_sieges
            .get_mut(&hall_id)
            .and_then(|siege| siege.flag_war.clans.get_mut(&clan_id))
        {
            clan.warrior_flees_until_tick = until_tick;
        }
    }
    let is_running = is_running_away(world, hall_id, warrior);
    // The warriors that run away use their skill only then.
    if style.runs_away == is_running && world.roll(100) < SKILL_CHANCE {
        cast(world, warrior, attacker, style);
    }
    if is_running {
        if let Some(hate) = world.objects.get_component_mut::<AggroList>(&warrior) {
            hate.0.clear();
        }
        ai::set_active_intention(world, warrior);
        let attacker_place = pos_of(world, attacker).map(|(x, y, _)| (x, y));
        run_from(world, attacker_place, warrior, FLIGHT_DISTANCE);
    }
}

/// The tick at which a flight that begins now is over, or 0 if the warrior stands its ground.
fn end_of_new_flight(world: &mut World, warrior: i32) -> u64 {
    let hp_share = world
        .objects
        .get_component::<Vitals>(&warrior)
        .map_or(1.0, |vitals| {
            vitals.cur_hp / f64::from(vitals.max_hp.max(1))
        });
    if hp_share <= FLIGHT_FOR_GOOD_BELOW_HP {
        u64::MAX
    } else if hp_share <= FLIGHT_BELOW_HP && world.roll(100) < FLIGHT_CHANCE {
        world.tick + FLIGHT_TICKS
    } else {
        0
    }
}

fn cast(world: &mut World, warrior: i32, attacker: i32, style: &FightingStyle) {
    let Some(skill_id) = style.skill_id else {
        return;
    };
    let target = match style.skill_target {
        SkillTarget::Attacker => attacker,
        SkillTarget::Itself => warrior,
    };
    crate::game_loop::npc::cast::stop_and_cast(world, warrior, target, skill_id, SKILL_LEVEL);
}
