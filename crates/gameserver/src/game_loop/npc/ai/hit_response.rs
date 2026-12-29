//! What a hit on an ordinary monster sets off in it, in its pack and in its
//! clan: `ATTACKED`, `PARTY_ATTACKED` and `CLAN_ATTACKED` of the C4 scripts
//! `warrior`, `party_leader` and `party_private`.

use super::hate::forget_hate_of_everyone;
use super::target_choice::most_hated;
use super::{archer, set_attack_intention, set_running, spells};
use crate::data::npc_data::NpcTemplate;
use crate::game_loop::combat::pvp::acting_player;
use crate::game_loop::helpers::{hp_fraction, instance_of, is_dead, is_playable};
use crate::game_loop::npc::minions::{self, MinionOf, Minions};
use crate::game_loop::npc::ordinary::{is_ordinary_monster, leader_of_ordinary_pack};
use crate::game_loop::npc::shots::load_shots_after_a_hit;
use crate::game_loop::npc::{npc_template, say};
use crate::game_loop::safe_spots;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_3d;
use crate::model::Player;
use crate::model::npc::{AggroList, NpcAi, NpcIntention};
use crate::model::player_class;
use crate::world::World;
use commons::util::rnd;

const MIN_AGE_TO_HELP_CLAN_TICKS: u64 = 7 * TICKS_PER_SECOND;
const LEADER_WEIGHT: f64 = 10.0;
const PRIVATE_WEIGHT: f64 = 1.0;
const GUARD_HATE_PER_HIT: f64 = 2000.0;

const CALL_RANGE: f64 = 300.0;
const LEADER_CALL_CHANCE: i32 = 50;
const LEADER_CALL_BELOW_HP_FRACTION: f64 = 0.4;
const LEADER_CALL_HATE: f64 = 1000.0;
const OBEYING_PRIVATE_HATE: f64 = 2000.0;
const NEIGHBOUR_CALL_CHANCE: i32 = 5;
const NEIGHBOUR_ANSWER_CHANCE: i32 = 50;
const NEIGHBOUR_HATE: f64 = 100.0;

const WEAK_ATTACKER_HP_FRACTION: f64 = 0.3;
const WEAK_ATTACKER_CHANCE_ON_HIT: i32 = 10;
const WEAK_ATTACKER_CHANCE_ON_CLAN_HIT: i32 = 3;
const WEAK_ATTACKER_HATE: f64 = 100.0;
const LAST_CURSE_HP_FRACTION: f64 = 0.2;
const LAST_CURSE_CHANCE: i32 = 3;

pub(crate) struct Hit {
    pub victim: i32,
    pub attacker: i32,
    pub damage: f64,
    /// Whom the victim was fighting before the hit.
    pub victims_target: Option<i32>,
    pub is_deadly: bool,
}

pub(crate) fn on_monster_hit(world: &mut World, hit: &Hit) {
    if !is_playable(world, hit.attacker) || !is_ordinary_monster(world, hit.victim) {
        return;
    }
    if !hit.is_deadly {
        load_shots_after_a_hit(world, hit.victim);
        answer_own_hit(world, hit);
    }
    anger_pack(world, hit);
    if !(hit.is_deadly && is_gm(world, hit.attacker)) {
        anger_clan(world, hit);
    }
}

fn is_gm(world: &World, attacker: i32) -> bool {
    let player = acting_player(world, attacker);
    world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|player| player.is_gm(&world.data))
}

/// The hate of a normal hit. A guard hates everybody who hits it the same.
pub(crate) fn hate_of_hit(world: &World, npc_oid: i32, attacker: i32, damage: f64) -> f64 {
    let Some(template) = npc_template(world, npc_oid) else {
        return 0.0;
    };
    if template.is_guard() {
        return GUARD_HATE_PER_HIT;
    }
    hate_unit(world, npc_oid, attacker, damage) * 100.0
}

/// C4 calls this number `f0`. Every kind of hate is a multiple of it.
fn hate_unit(world: &World, npc_oid: i32, attacker: i32, damage: f64) -> f64 {
    let Some(template) = npc_template(world, npc_oid) else {
        return 0.0;
    };
    damage / f64::from(template.level + 7) * hate_ratio(world, npc_oid, attacker)
}

/// Some monsters hate the players of a race, a class or a group of classes more.
pub(crate) fn hate_ratio(world: &World, npc_oid: i32, attacker: i32) -> f64 {
    let Some(template) = npc_template(world, npc_oid).filter(|t| !t.ai_params.is_empty()) else {
        return 1.0;
    };
    let Some(player) = world.objects.get_component::<Player>(&attacker) else {
        return 1.0;
    };
    let mut percent = 0;
    if let Some(group) = template.ai_params.get("SetHateGroup")
        && world.data.categories.contains(group, player.class_id)
    {
        percent += template.ai_param_i32("SetHateGroupRatio", 0);
    }
    if template.ai_param_i32("SetHateOccupation", -1) == player.class_id {
        percent += template.ai_param_i32("SetHateOccupationRatio", 0);
    }
    let hated_race = template
        .ai_params
        .get("SetHateRace")
        .and_then(|name| race_id(name));
    if hated_race.is_some() && hated_race == player_class::race(player.class_id) {
        percent += template.ai_param_i32("SetHateRaceRatio", 0);
    }
    1.0 + f64::from(percent) / 100.0
}

fn race_id(name: &str) -> Option<i32> {
    ["HUMAN", "ELF", "DARK_ELF", "ORC", "DWARF"]
        .iter()
        .position(|&race| race == name)
        .map(|index| index as i32)
}

fn answer_own_hit(world: &mut World, hit: &Hit) {
    let Hit {
        victim,
        attacker,
        damage,
        victims_target,
        ..
    } = *hit;
    if let Some(leader) = leader_of_ordinary_pack(world, victim) {
        let unit = hate_unit(world, victim, attacker, damage);
        let extra_hate = if is_dead(world, leader) {
            unit * 100.0
        } else {
            unit * damage * PRIVATE_WEIGHT * 10.0
        };
        anger(world, victim, attacker, extra_hate);
    }
    safe_spots::leave_no_safe_spot(world, victim, attacker);
    archer::plan_retreat(world, victim, attacker);
    spells::answer_hit(world, victim, attacker, victims_target);
    turn_to_weak_attacker(world, victim, attacker, WEAK_ATTACKER_CHANCE_ON_HIT, true);
    if victims_target == Some(attacker) {
        curse_in_despair(world, victim, attacker);
        call_for_attack(world, victim, attacker);
    }
}

fn anger_pack(world: &mut World, hit: &Hit) {
    let leader = match world.objects.get_component::<MinionOf>(&hit.victim) {
        Some(&MinionOf(leader)) => leader,
        None if world.objects.has_component::<Minions>(&hit.victim) => hit.victim,
        None => return,
    };
    let weight = if hit.victim == leader {
        LEADER_WEIGHT
    } else {
        PRIVATE_WEIGHT
    };
    let mut pack = minions::live_pack(world, leader);
    pack.push(leader);
    for member in pack {
        if member == hit.victim || is_dead(world, member) || !is_ordinary_monster(world, member) {
            continue;
        }
        let hate = hate_unit(world, member, hit.attacker, hit.damage) * hit.damage * weight * 10.0;
        anger(world, member, hit.attacker, hate);
        if !hit.is_deadly {
            spells::heal_if_wounded(world, member, hit.victim);
        }
    }
}

/// Every hit also angers the clan mates around, even those that already fight
/// somebody else.
fn anger_clan(world: &mut World, hit: &Hit) {
    for mate in clan_mates_in_range(world, hit.victim) {
        let has_living_leader = world
            .objects
            .get_component::<MinionOf>(&mate)
            .is_some_and(|&MinionOf(leader)| !is_dead(world, leader));
        if has_living_leader || !is_old_enough_to_help(world, mate) {
            continue;
        }
        if !is_attacking(world, mate) {
            spells::answer_hit_on_clan_mate(world, mate, hit.attacker);
        }
        let hate = hate_unit(world, mate, hit.attacker, hit.damage) * 30.0;
        anger(world, mate, hit.attacker, hate);
        turn_to_weak_attacker(
            world,
            mate,
            hit.attacker,
            WEAK_ATTACKER_CHANCE_ON_CLAN_HIT,
            false,
        );
        safe_spots::leave_no_safe_spot(world, mate, hit.attacker);
    }
}

fn clan_mates_in_range(world: &World, victim: i32) -> Vec<i32> {
    let (Some(template), Some(region)) =
        (npc_template(world, victim), region_cell_of(world, victim))
    else {
        return Vec::new();
    };
    if template.clans.is_empty() || template.clan_help_range <= 0 {
        return Vec::new();
    }
    let range = f64::from(template.clan_help_range);
    let is_mate = |mate: &NpcTemplate| {
        template.shares_clan_with(mate) && !mate.ignore_clan_npc_ids.contains(&template.id)
    };
    world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != victim && is_within_earshot(world, victim, other, range))
        .filter(|&other| npc_template(world, other).is_some_and(is_mate))
        .filter(|&other| !is_dead(world, other) && is_ordinary_monster(world, other))
        .collect()
}

fn is_within_earshot(world: &World, npc_oid: i32, other: i32, range: f64) -> bool {
    instance_of(world, npc_oid) == instance_of(world, other)
        && within_3d(world, npc_oid, other, range)
}

fn is_old_enough_to_help(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .and_then(|ai| ai.memory.spawned_at_tick)
        .is_none_or(|spawned_at| world.tick - spawned_at > MIN_AGE_TO_HELP_CLAN_TICKS)
}

fn is_attacking(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack)
}

/// More hate, and the monster turns to the fight unless it is backing off.
fn anger(world: &mut World, npc_oid: i32, attacker: i32, hate: f64) {
    let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) else {
        return;
    };
    aggro.0.entry(attacker).or_default().hate += hate;
    let is_busy = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack || ai.is_retreating());
    if !is_busy {
        set_running(world, npc_oid);
        set_attack_intention(world, npc_oid);
    }
}

/// `AttackLowHP`: the monster may leave its target for a weak attacker.
fn turn_to_weak_attacker(
    world: &mut World,
    npc_oid: i32,
    attacker: i32,
    chance_percent: i32,
    says_so: bool,
) {
    let has_the_habit =
        npc_template(world, npc_oid).is_some_and(|t| t.ai_param_i32("AttackLowHP", 0) == 1);
    if !has_the_habit
        || hp_fraction(world, attacker).is_none_or(|hp| hp >= WEAK_ATTACKER_HP_FRACTION)
        || most_hated(world, npc_oid).is_none_or(|target| target == attacker)
        || world.roll(100) >= chance_percent
    {
        return;
    }
    forget_hate_of_everyone(world, npc_oid);
    anger(world, npc_oid, attacker, WEAK_ATTACKER_HATE);
    if says_so {
        let lines = [
            "First kills weak one is in battlefield principle!",
            "Kill the weak is foremost in war!",
            "Weak fellow! You will die first!",
        ];
        say::npc_say_text(world, npc_oid, lines[rnd::get(lines.len() as i32) as usize]);
    }
}

/// `SetCurse`: a dying monster may curse its target.
fn curse_in_despair(world: &mut World, npc_oid: i32, attacker: i32) {
    let has_curse = npc_template(world, npc_oid)
        .is_some_and(|t| t.ai_skill_params.contains_key(spells::LAST_CURSE));
    if has_curse
        && hp_fraction(world, npc_oid).is_some_and(|hp| hp <= LAST_CURSE_HP_FRACTION)
        && world.roll(100) < LAST_CURSE_CHANCE
    {
        say::npc_say_text(
            world,
            npc_oid,
            "Final curse...! Moves towards the hell together!",
        );
        spells::queue_skill(world, npc_oid, spells::LAST_CURSE, attacker);
    }
}

/// `ShoutTarget`: the monster calls others against its target.
fn call_for_attack(world: &mut World, caller: i32, target: i32) {
    let Some(template) = npc_template(world, caller) else {
        return;
    };
    let is_leader = !template.minions.is_empty();
    let shout_target = template.ai_param_i32("ShoutTarget", 0);
    if shout_target == 0 {
        return;
    }
    if world.roll(100) < NEIGHBOUR_CALL_CHANCE {
        for neighbour in neighbours(world, caller) {
            if world.roll(100) < NEIGHBOUR_ANSWER_CHANCE {
                forget_hate_of_everyone(world, neighbour);
                anger(world, neighbour, target, NEIGHBOUR_HATE);
            }
        }
    }
    let is_target_weak =
        hp_fraction(world, target).is_some_and(|hp| hp < LEADER_CALL_BELOW_HP_FRACTION);
    let Some(target_name) = world
        .objects
        .get_component::<Player>(&target)
        .map(|player| player.name.clone())
    else {
        return;
    };
    if is_leader && shout_target == 1 && is_target_weak && world.roll(100) < LEADER_CALL_CHANCE {
        lead_attack(world, caller, target, &target_name);
    }
}

fn lead_attack(world: &mut World, leader: i32, target: i32, target_name: &str) {
    let line = match rnd::get(3) {
        0 => format!("The whole staff concentrates attacks {target_name}!"),
        1 => format!("First {target_name}! Is defeated!"),
        _ => format!("Converging attack! Goal {target_name}!"),
    };
    say::npc_say_text(world, leader, &line);
    forget_hate_of_everyone(world, leader);
    anger(world, leader, target, LEADER_CALL_HATE);
    for private in minions::live_pack(world, leader) {
        if !within_3d(world, leader, private, CALL_RANGE)
            || most_hated(world, private) == Some(target)
        {
            continue;
        }
        let answers = [
            "Obeys order",
            "Attack! Attack!",
            "Centralism attack starts!",
            "Receives! ! ! !",
        ];
        let answer = answers[rnd::get(answers.len() as i32) as usize];
        say::npc_say_text(world, private, answer);
        forget_hate_of_everyone(world, private);
        anger(world, private, target, OBEYING_PRIVATE_HATE);
    }
}

fn neighbours(world: &World, npc_oid: i32) -> Vec<i32> {
    let Some(region) = region_cell_of(world, npc_oid) else {
        return Vec::new();
    };
    world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != npc_oid && is_within_earshot(world, npc_oid, other, CALL_RANGE))
        .filter(|&other| !is_dead(world, other) && is_ordinary_monster(world, other))
        .collect()
}

/// A monster that has killed a summon turns on its master.
pub(crate) fn on_summon_killed(world: &mut World, summon: i32, killer: i32) {
    const HATE_FOR_MASTER: f64 = 500.0;
    if let Some(master) = crate::game_loop::servitor::owner_of(world, summon)
        && is_ordinary_monster(world, killer)
        && !is_dead(world, master)
    {
        anger(world, killer, master, HATE_FOR_MASTER);
    }
}
