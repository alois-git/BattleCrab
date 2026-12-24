//! A periodic tick chain lives exactly as long as the buff instance that armed
//! it (CT_0 cancels the tick task with its `BuffInfo`), and NPC targets follow
//! the same abnormal-type stacking as players (`EffectList.addActive`).

use super::*;
use crate::game_loop::skills::effects::{dot_tick_damage, handle_buff_expire};
use crate::game_loop::skills::skill_by_id;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::{OperateType, TargetType};

const CASTER: i32 = 2001;
const CID: u32 = 1;
const MOB: i32 = NPC_OID;
const MOB_HP: f64 = 1_000_000.0;
/// Periodic ticks are `TICKS * 666 ms` = 33 game ticks apart.
const TICKS: i32 = 5;
const GAME_TICKS_BETWEEN_PERIODIC_TICKS: u64 = 33;
/// Ends just after the third periodic tick and before the fourth.
const THREE_PERIODIC_TICKS: u64 = 3 * GAME_TICKS_BETWEEN_PERIODIC_TICKS + 1;

const POISON: i32 = 9700;
const OTHER_POISON: i32 = 9701;
const HOT: i32 = 9702;
const UPKEEP_TOGGLE: i32 = 9703;

fn periodic_skill(id: i32, level: i32, abnormal_type: &str, effect: SkillEffect) -> Skill {
    let toggle = matches!(effect, SkillEffect::ManaDamOverTime { .. });
    Skill {
        id,
        level,
        name: format!("P{id}"),
        operate_type: if toggle {
            OperateType::Toggle
        } else {
            OperateType::Active
        },
        target_type: if toggle {
            TargetType::None_
        } else {
            TargetType::Target
        },
        magic_type: 1,
        abnormal_time: 600,
        abnormal_level: level,
        abnormal_type: abnormal_type.to_string(),
        activate_rate: -1,
        is_debuff: matches!(effect, SkillEffect::DamOverTime { .. }),
        effects: vec![effect],
        ..Default::default()
    }
}

/// Poison power grows with the level, so a tick tells which level it ran at.
fn poison(id: i32, level: i32, abnormal_type: &str) -> Skill {
    periodic_skill(
        id,
        level,
        abnormal_type,
        SkillEffect::DamOverTime {
            power: poison_power(level),
            ticks: TICKS,
            can_kill: true,
        },
    )
}

fn poison_power(level: i32) -> f64 {
    10.0 * level as f64
}

fn poison_tick_damage(world: &World, level: i32) -> f64 {
    dot_tick_damage(
        poison_power(level),
        TICKS,
        world.cfg.character.effect_tick_ratio_ms,
    )
}

fn cast(world: &mut World, caster: i32, target: i32, skill_id: i32, level: i32) {
    let skill = skill_by_id(world, skill_id, level).expect("registered");
    effects::apply_skill_effects(world, caster, target, &skill);
}

fn mob_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    for level in [1, 10] {
        world
            .data
            .skill_data
            .insert_for_test(poison(POISON, level, "POISON_TEST"));
    }
    world
        .data
        .skill_data
        .insert_for_test(poison(OTHER_POISON, 5, "POISON_TEST"));
    let _ = ingame_caster(&mut world, CID, CASTER, 0, 0);
    register_npc_hp(&mut world, 90050, "Monster", 40, MOB_HP);
    add_test_npc(&mut world, MOB, 90050, "Monster", 40, 100, 0, 0);
    let vitals = world.objects.get_component_mut::<Vitals>(&MOB).unwrap();
    vitals.max_hp = MOB_HP as i32;
    vitals.cur_hp = MOB_HP;
    (world, db, l)
}

fn mob_damage_taken(world: &World) -> f64 {
    MOB_HP - nvit(world, MOB).cur_hp
}

fn buff_levels(world: &World, oid: i32) -> Vec<(i32, i32)> {
    world
        .objects
        .get_component::<Buffs>(&oid)
        .map(|b| {
            b.0.iter()
                .filter(|x| !x.passive)
                .map(|x| (x.skill_id, x.skill_level))
                .collect()
        })
        .unwrap_or_default()
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{what}: expected {expected}, got {actual}"
    );
}

#[test]
fn recasting_a_dot_keeps_a_single_tick_chain() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 1);
    advance_ticks(&mut world, 10);
    cast(&mut world, CASTER, MOB, POISON, 1);

    // The recast's own chain ticks at +33, +66, +99; the first cast's is gone.
    advance_ticks(&mut world, THREE_PERIODIC_TICKS);
    assert_close(
        mob_damage_taken(&world),
        3.0 * poison_tick_damage(&world, 1),
        "three ticks, not six",
    );
}

#[test]
fn a_refused_lower_level_recast_adds_no_ticks() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 10);
    cast(&mut world, CASTER, MOB, POISON, 1);
    assert_eq!(buff_levels(&world, MOB), vec![(POISON, 10)]);

    advance_ticks(&mut world, THREE_PERIODIC_TICKS);
    assert_close(
        mob_damage_taken(&world),
        3.0 * poison_tick_damage(&world, 10),
        "only the level-10 chain ticks",
    );
}

#[test]
fn a_dot_replaced_by_a_higher_level_ticks_only_at_the_new_level() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 1);
    cast(&mut world, CASTER, MOB, POISON, 10);
    assert_eq!(buff_levels(&world, MOB), vec![(POISON, 10)]);

    advance_ticks(&mut world, THREE_PERIODIC_TICKS);
    assert_close(
        mob_damage_taken(&world),
        3.0 * poison_tick_damage(&world, 10),
        "the level-1 chain died with its buff",
    );
}

#[test]
fn two_same_type_debuffs_on_a_mob_keep_only_the_higher_level() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 1);
    cast(&mut world, CASTER, MOB, OTHER_POISON, 5);
    assert_eq!(
        buff_levels(&world, MOB),
        vec![(OTHER_POISON, 5)],
        "level 5 replaces level 1"
    );

    cast(&mut world, CASTER, MOB, POISON, 1);
    assert_eq!(
        buff_levels(&world, MOB),
        vec![(OTHER_POISON, 5)],
        "level 1 is refused"
    );

    advance_ticks(&mut world, THREE_PERIODIC_TICKS);
    assert_close(
        mob_damage_taken(&world),
        3.0 * poison_tick_damage(&world, 5),
        "only the surviving poison ticks",
    );
}

#[test]
fn a_lower_level_recast_on_a_mob_does_not_overwrite_the_higher_one() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 10);
    let expiry_before = world.objects.get_component::<Buffs>(&MOB).unwrap().0[0].expires_at_tick;
    advance_ticks(&mut world, 5);
    cast(&mut world, CASTER, MOB, POISON, 1);

    let buffs = &world.objects.get_component::<Buffs>(&MOB).unwrap().0;
    assert_eq!(buffs.len(), 1);
    assert_eq!(buffs[0].skill_level, 10);
    assert_eq!(
        buffs[0].expires_at_tick, expiry_before,
        "the refused recast did not refresh it"
    );
}

#[test]
fn recasting_a_hot_on_a_player_heals_once_per_interval() {
    let (mut world, _db, _l) = cast_test_world();
    world.data.skill_data.insert_for_test(periodic_skill(
        HOT,
        1,
        "HOT_TEST",
        SkillEffect::HealOverTime {
            power: 1.0,
            ticks: TICKS,
        },
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_hp = 10.0;

    cast(&mut world, CASTER, CASTER, HOT, 1);
    advance_ticks(&mut world, 10);
    cast(&mut world, CASTER, CASTER, HOT, 1);
    advance_ticks(&mut world, THREE_PERIODIC_TICKS);

    let per_tick = dot_tick_damage(1.0, TICKS, world.cfg.character.effect_tick_ratio_ms);
    assert_close(
        pvit(&world, CASTER).cur_hp,
        10.0 + 3.0 * per_tick,
        "three heals, not six",
    );
}

#[test]
fn toggling_off_and_on_within_one_interval_pays_a_single_upkeep() {
    let (mut world, _db, _l) = cast_test_world();
    world.data.skill_data.insert_for_test(periodic_skill(
        UPKEEP_TOGGLE,
        1,
        "UPKEEP_TEST",
        SkillEffect::ManaDamOverTime {
            power: 3.0,
            ticks: TICKS,
        },
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    cast(&mut world, CASTER, CASTER, UPKEEP_TOGGLE, 1);
    advance_ticks(&mut world, 10);
    handle_buff_expire(&mut world, CASTER, UPKEEP_TOGGLE);
    cast(&mut world, CASTER, CASTER, UPKEEP_TOGGLE, 1);
    let mp_before = pvit(&world, CASTER).cur_mp;

    // The first toggle's chain would have fired at +23 from here.
    advance_ticks(&mut world, GAME_TICKS_BETWEEN_PERIODIC_TICKS + 1);
    let per_tick = dot_tick_damage(3.0, TICKS, world.cfg.character.effect_tick_ratio_ms);
    assert_close(
        mp_before - pvit(&world, CASTER).cur_mp,
        per_tick,
        "one upkeep drain",
    );
}
