//! Skills that ordinary monsters use in answer to hits, and the wizards that
//! cast without a pause: the C4 scripts `warrior_physicalspecial`,
//! `warrior_casting_*` and `wizard_ddmagic2`.

use super::target_choice::with_memory;
use super::{chase, stop_npc, tactics::movement_disabled};
use crate::data::npc_data::NpcTemplate;
use crate::game_loop::abnormal;
use crate::game_loop::helpers::{hp_fraction, is_dead};
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::npc::{cast, minions, npc_template};
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::sight::can_see;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::{distance_2d, distance_3d};
use crate::model::components::stats::Vitals;
use crate::model::npc::{NpcAi, QueuedSkill};
use crate::model::skill::Skill;
use crate::world::World;

/// The monsters from here on came after C4 or have C4 scripts of their own.
const FIRST_ID_WITH_OTHER_SKILL_SCRIPT: i32 = 22000;
const LAST_ID_WITH_OTHER_SKILL_SCRIPT: i32 = 22999;

const ANSWER_CHANCE: i32 = 33;
const TARGET_CHECK_CHANCE: i32 = 50;
const TARGET_CHECK_PERIOD_TICKS: u64 = 5 * TICKS_PER_SECOND;
const BOLT_MIN_DISTANCE: f64 = 100.0;
const NOVA_MAX_DISTANCE: f64 = 200.0;
const HEAL_BELOW_HP_FRACTION: f64 = 0.7;
const LAST_STAND_HP_FRACTION: f64 = 0.2;
const OUT_OF_MANA_HATE: f64 = 1000.0;

const LONG_RANGE_SPELL: &str = "W_LongRangeDDMagic";
const SHORT_RANGE_SPELL: &str = "W_ShortRangeDDMagic";
const SPECIAL_ATTACKS: [&str; 2] = ["PhysicalSpecial", "PhysicalSpecialRange"];
const BOLT: &str = "DDMagic";
const CURSE: &str = "DeBuff";
const HEAL: &str = "MagicHeal";
const NOVA: &str = "SelfRangeDDMagic";
pub(super) const LAST_CURSE: &str = "SetCurse";

fn has_shared_skill_script(template: &NpcTemplate) -> bool {
    !(FIRST_ID_WITH_OTHER_SKILL_SCRIPT..=LAST_ID_WITH_OTHER_SKILL_SCRIPT).contains(&template.id)
}

fn is_wizard_template(template: &NpcTemplate) -> bool {
    has_shared_skill_script(template)
        && template.ai_skill_params.contains_key(LONG_RANGE_SPELL)
        && template.ai_skill_params.contains_key(SHORT_RANGE_SPELL)
}

pub(crate) fn is_wizard(world: &World, npc_oid: i32) -> bool {
    npc_template(world, npc_oid).is_some_and(is_wizard_template)
}

/// The name of the bolt parameter. Some warriors have it under the name of the
/// wizards' long range spell.
fn bolt_name(template: &NpcTemplate) -> &'static str {
    if template.ai_skill_params.contains_key(BOLT) || is_wizard_template(template) {
        BOLT
    } else {
        LONG_RANGE_SPELL
    }
}

/// The skills that this module decides about. The random choice of the AI
/// leaves them alone.
pub(crate) fn scripted_skills(world: &World, npc_oid: i32) -> Vec<(i32, i32)> {
    if !is_ordinary_monster(world, npc_oid) {
        return Vec::new();
    }
    let Some(template) = npc_template(world, npc_oid).filter(|t| has_shared_skill_script(t)) else {
        return Vec::new();
    };
    SPECIAL_ATTACKS
        .iter()
        .chain([
            &LONG_RANGE_SPELL,
            &SHORT_RANGE_SPELL,
            &BOLT,
            &CURSE,
            &HEAL,
            &NOVA,
            &LAST_CURSE,
        ])
        .filter_map(|&name| template.ai_skill_params.get(name).copied())
        .collect()
}

/// A hit by `attacker`. `target` is whom the monster was fighting before it.
pub(super) fn answer_hit(world: &mut World, npc_oid: i32, attacker: i32, target: Option<i32>) {
    let is_hit_by_target = target == Some(attacker);
    if is_hit_by_target {
        with_memory(world, npc_oid, |memory| memory.was_hit_by_target = true);
    }
    heal_if_wounded(world, npc_oid, npc_oid);
    if is_hit_by_target {
        answer_with_attack_skill(world, npc_oid, attacker);
    }
}

/// A hit on a clan mate, seen by a monster that is not fighting yet.
pub(super) fn answer_hit_on_clan_mate(world: &mut World, npc_oid: i32, attacker: i32) {
    answer_with_attack_skill(world, npc_oid, attacker);
}

/// A 33 % chance to heal a member of the pack that has lost much HP.
pub(super) fn heal_if_wounded(world: &mut World, healer: i32, wounded: i32) {
    let is_wounded = hp_fraction(world, wounded).is_some_and(|hp| hp < HEAL_BELOW_HP_FRACTION);
    if is_wounded && has_skill(world, healer, HEAL) && world.roll(100) < ANSWER_CHANCE {
        queue_skill(world, healer, HEAL, wounded);
    }
}

fn answer_with_attack_skill(world: &mut World, npc_oid: i32, attacker: i32) {
    let Some(template) = npc_template(world, npc_oid) else {
        return;
    };
    let is_leader = !template.minions.is_empty();
    let bolt = bolt_name(template);
    let distance = distance_3d(world, npc_oid, attacker).unwrap_or(f64::MAX);
    if has_skill(world, npc_oid, NOVA)
        && distance < NOVA_MAX_DISTANCE
        && world.roll(100) < ANSWER_CHANCE
    {
        queue_skill(world, npc_oid, NOVA, npc_oid);
    }
    for special_attack in SPECIAL_ATTACKS {
        if has_skill(world, npc_oid, special_attack)
            && (!is_leader || is_ready_for_last_stand(world, npc_oid))
            && world.roll(100) < ANSWER_CHANCE
        {
            queue_skill(world, npc_oid, special_attack, attacker);
            with_memory(world, npc_oid, |memory| {
                memory.has_used_last_stand_skill = true
            });
        }
    }
    if has_skill(world, npc_oid, bolt)
        && distance > BOLT_MIN_DISTANCE
        && world.roll(100) < ANSWER_CHANCE
    {
        queue_skill(world, npc_oid, bolt, attacker);
    }
    if has_skill(world, npc_oid, CURSE)
        && !has_effect_of(world, npc_oid, CURSE, attacker)
        && world.roll(100) < ANSWER_CHANCE
    {
        queue_skill(world, npc_oid, CURSE, attacker);
    }
}

/// A leader keeps its special attack for the end, and uses it once.
fn is_ready_for_last_stand(world: &World, npc_oid: i32) -> bool {
    let has_used_it = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.memory.has_used_last_stand_skill);
    !has_used_it && hp_fraction(world, npc_oid).is_some_and(|hp| hp < LAST_STAND_HP_FRACTION)
}

/// Every five seconds a caster may attack a target that does not hit back.
fn cast_at_passive_target(world: &mut World, npc_oid: i32, target: i32) {
    let Some(template) = npc_template(world, npc_oid) else {
        return;
    };
    let bolt = bolt_name(template);
    let spell = if has_skill(world, npc_oid, bolt) {
        bolt
    } else if has_skill(world, npc_oid, CURSE) {
        CURSE
    } else {
        return;
    };
    if is_wizard(world, npc_oid) {
        return;
    }
    let now = world.tick;
    let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) else {
        return;
    };
    let next_check = *ai
        .memory
        .next_target_check_tick
        .get_or_insert(now + TARGET_CHECK_PERIOD_TICKS);
    if now < next_check {
        return;
    }
    let was_hit = std::mem::take(&mut ai.memory.was_hit_by_target);
    ai.memory.next_target_check_tick = Some(now + TARGET_CHECK_PERIOD_TICKS);
    if !was_hit
        && !has_effect_of(world, npc_oid, spell, target)
        && world.roll(100) < TARGET_CHECK_CHANCE
    {
        queue_skill(world, npc_oid, spell, target);
    }
}

fn has_skill(world: &World, npc_oid: i32, name: &str) -> bool {
    npc_template(world, npc_oid)
        .is_some_and(|t| has_shared_skill_script(t) && t.ai_skill_params.contains_key(name))
}

fn skill_named(world: &World, npc_oid: i32, name: &str) -> Option<Skill> {
    let &(skill_id, level) = npc_template(world, npc_oid)?.ai_skill_params.get(name)?;
    skill_by_id(world, skill_id, level)
}

fn has_effect_of(world: &World, npc_oid: i32, name: &str, target: i32) -> bool {
    skill_named(world, npc_oid, name)
        .is_some_and(|skill| cast::has_abnormal_at_least(world, target, &skill.abnormal_type, 1))
}

/// C4 wants more MP and HP than the skill costs, not just enough.
fn can_afford(world: &World, npc_oid: i32, skill: &Skill) -> bool {
    let mp_cost = f64::from(skill.mp_consume + skill.mp_initial_consume);
    world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .is_some_and(|v| v.cur_mp > mp_cost && v.cur_hp > f64::from(skill.hp_consume))
}

pub(super) fn queue_skill(world: &mut World, npc_oid: i32, name: &str, target: i32) {
    let Some(skill) = skill_named(world, npc_oid, name) else {
        return;
    };
    if !can_afford(world, npc_oid, &skill) || !cast::check_use_conditions(world, npc_oid, &skill) {
        return;
    }
    let queued = QueuedSkill {
        skill_id: skill.id,
        level: skill.level,
        target,
    };
    with_memory(world, npc_oid, |memory| {
        memory.queued_skill.get_or_insert(queued);
    });
}

/// Casts what the monster has decided on. Returns whether its turn is over.
pub(super) fn use_skill(world: &mut World, npc_oid: i32, target: i32) -> bool {
    cast_at_passive_target(world, npc_oid, target);
    let queued = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .and_then(|ai| ai.memory.queued_skill);
    if let Some(queued) = queued {
        if let Some(skill) = skill_by_id(world, queued.skill_id, queued.level)
            && cast::check_use_conditions(world, npc_oid, &skill)
            && let Some(progress) = approach_and_cast(world, npc_oid, queued.target, &skill)
        {
            if progress == Progress::Done {
                with_memory(world, npc_oid, |memory| memory.queued_skill = None);
            }
            return true;
        }
        with_memory(world, npc_oid, |memory| memory.queued_skill = None);
    }
    is_wizard(world, npc_oid) && cast_wizard_spell(world, npc_oid, target)
}

fn cast_wizard_spell(world: &mut World, npc_oid: i32, target: i32) -> bool {
    let has_run_out_of_mana = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.memory.has_run_out_of_mana);
    if has_run_out_of_mana || abnormal::is_muted(world, npc_oid) {
        return false;
    }
    let is_far = distance_3d(world, npc_oid, target).is_some_and(|d| d > BOLT_MIN_DISTANCE);
    let name = if is_far {
        LONG_RANGE_SPELL
    } else {
        SHORT_RANGE_SPELL
    };
    let Some(skill) = skill_named(world, npc_oid, name) else {
        return false;
    };
    if !can_afford(world, npc_oid, &skill) {
        with_memory(world, npc_oid, |memory| memory.has_run_out_of_mana = true);
        minions::add_hate(world, npc_oid, target, OUT_OF_MANA_HATE);
        return false;
    }
    // A wizard waits for the end of a reuse time instead of hitting.
    !cast::check_use_conditions(world, npc_oid, &skill)
        || approach_and_cast(world, npc_oid, target, &skill).is_some()
}

#[derive(PartialEq)]
enum Progress {
    Walking,
    Done,
}

/// `None` when the monster has no way to use the skill on the target.
fn approach_and_cast(
    world: &mut World,
    npc_oid: i32,
    target: i32,
    skill: &Skill,
) -> Option<Progress> {
    if target != npc_oid && (is_dead(world, target) || !can_see(world, npc_oid, target)) {
        return None;
    }
    let range = f64::from(skill.cast_range)
        + cast::collision_radius(world, npc_oid)
        + cast::collision_radius(world, target);
    let is_in_range = distance_2d(world, npc_oid, target).is_some_and(|d| d <= range);
    if skill.cast_range > 0 && !is_in_range {
        if movement_disabled(world, npc_oid) {
            return None;
        }
        chase(world, npc_oid, target, range);
        return Some(Progress::Walking);
    }
    stop_npc(world, npc_oid);
    cast::cast_at(world, npc_oid, target, skill).then_some(Progress::Done)
}
