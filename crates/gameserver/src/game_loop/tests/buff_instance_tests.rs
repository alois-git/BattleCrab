//! A periodic tick chain lives exactly as long as the buff instance that armed
//! it (CT_0 cancels the tick task with its `BuffInfo`), and NPC targets follow
//! the same abnormal-type stacking as players (`EffectList.addActive`).

use super::*;
use crate::game_loop::skills::effects::{
    calc_general_trait_bonus, dot_tick_damage, handle_buff_expire,
};
use crate::game_loop::skills::skill_by_id;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::{OperateType, TargetType};
use crate::model::skill::traits::TraitType;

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

// ---------------------------------------------------------------------------
// A displaced buff is removed in full (CT_0 `EffectList.addActive` → `remove`)
// ---------------------------------------------------------------------------

const SHOCK_GUARD: i32 = 9710;
const SLEEP_GUARD: i32 = 9711;
const SHOCK_RESIST: f64 = 0.30;

/// A buff whose only effect is a `DefenceTrait`: it lives outside the stat
/// maps, so only its `onExit` takes it off again.
fn trait_skill(id: i32, level: i32, abnormal_type: &str, trait_type: TraitType) -> Skill {
    Skill {
        id,
        level,
        name: format!("T{id}"),
        operate_type: OperateType::Active,
        target_type: TargetType::Target,
        magic_type: 1,
        abnormal_time: 600,
        abnormal_level: level,
        abnormal_type: abnormal_type.to_string(),
        activate_rate: -1,
        effects: vec![SkillEffect::DefenceTrait {
            traits: vec![(trait_type, SHOCK_RESIST)],
        }],
        ..Default::default()
    }
}

/// `1 - resistance`: 1.0 when the target has no resistance to `trait_type`.
fn trait_bonus(world: &World, target: i32, trait_type: TraitType) -> f64 {
    calc_general_trait_bonus(world, CASTER, target, trait_type, false)
}

fn register_guards(world: &mut World, shock_type: &str, sleep_type: &str) {
    world.data.skill_data.insert_for_test(trait_skill(
        SHOCK_GUARD,
        1,
        shock_type,
        TraitType::Shock,
    ));
    world.data.skill_data.insert_for_test(trait_skill(
        SLEEP_GUARD,
        2,
        sleep_type,
        TraitType::Sleep,
    ));
}

#[test]
fn a_buff_replaced_by_another_skill_of_its_type_takes_its_trait_with_it_on_a_player() {
    let (mut world, _db, _l) = cast_test_world();
    register_guards(&mut world, "GUARD_TEST", "GUARD_TEST");
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    cast(&mut world, CASTER, CASTER, SHOCK_GUARD, 1);
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Shock),
        1.0 - SHOCK_RESIST,
        "the shock resistance is up",
    );

    cast(&mut world, CASTER, CASTER, SLEEP_GUARD, 2);
    assert_eq!(buff_levels(&world, CASTER), vec![(SLEEP_GUARD, 2)]);
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Shock),
        1.0,
        "the replaced buff's resistance left with it",
    );
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Sleep),
        1.0 - SHOCK_RESIST,
        "the new buff's resistance is up",
    );
}

#[test]
fn a_buff_replaced_by_another_skill_of_its_type_takes_its_trait_with_it_on_a_mob() {
    let (mut world, _db, _l) = mob_world();
    register_guards(&mut world, "GUARD_TEST", "GUARD_TEST");

    cast(&mut world, CASTER, MOB, SHOCK_GUARD, 1);
    cast(&mut world, CASTER, MOB, SLEEP_GUARD, 2);
    assert_eq!(buff_levels(&world, MOB), vec![(SLEEP_GUARD, 2)]);
    assert_close(
        trait_bonus(&world, MOB, TraitType::Shock),
        1.0,
        "the replaced buff's resistance left with it",
    );
    assert_close(
        trait_bonus(&world, MOB, TraitType::Sleep),
        1.0 - SHOCK_RESIST,
        "the new buff's resistance is up",
    );
}

#[test]
fn recasting_the_same_trait_buff_leaves_one_resistance() {
    let (mut world, _db, _l) = cast_test_world();
    register_guards(&mut world, "GUARD_TEST", "OTHER_GUARD_TEST");
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    cast(&mut world, CASTER, CASTER, SHOCK_GUARD, 1);
    cast(&mut world, CASTER, CASTER, SHOCK_GUARD, 1);
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Shock),
        1.0 - SHOCK_RESIST,
        "one buff, one resistance",
    );

    handle_buff_expire(&mut world, CASTER, SHOCK_GUARD);
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Shock),
        1.0,
        "nothing is left once it expires",
    );
}

#[test]
fn a_buff_pushed_out_by_the_slot_cap_takes_its_trait_with_it() {
    let (mut world, _db, _l) = cast_test_world();
    world.data.combat_caps.max_buff_count = 1;
    register_guards(&mut world, "GUARD_TEST", "OTHER_GUARD_TEST");
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    cast(&mut world, CASTER, CASTER, SHOCK_GUARD, 1);
    cast(&mut world, CASTER, CASTER, SLEEP_GUARD, 2);
    assert_eq!(
        buff_levels(&world, CASTER),
        vec![(SLEEP_GUARD, 2)],
        "the cap of 1 pushed the oldest buff out"
    );
    assert_close(
        trait_bonus(&world, CASTER, TraitType::Shock),
        1.0,
        "the pushed-out buff's resistance left with it",
    );
}

// ---------------------------------------------------------------------------
// Herbs (`abnormalInstant`)
// ---------------------------------------------------------------------------

const HERB: i32 = 9720;
const WIND_WALK: i32 = 9721;
const HERB_LEVEL: i32 = 2;

/// The bearer holds Wind Walk of this abnormal level and then takes the herb,
/// which lasts a fifth of the time.
fn world_with_a_herb_on_wind_walk(wind_walk_level: i32) -> World {
    let (mut world, _db, _l) = cast_test_world();
    std::mem::forget(ingame_caster(&mut world, CID, CASTER, 0, 0));
    let mut herb = trait_skill(HERB, 1, "SPEED_UP", TraitType::Shock);
    herb.abnormal_level = HERB_LEVEL;
    herb.abnormal_instant = true;
    herb.abnormal_time = 20;
    world.data.skill_data.insert_for_test(herb);
    let mut wind_walk = trait_skill(WIND_WALK, wind_walk_level, "SPEED_UP", TraitType::Sleep);
    wind_walk.abnormal_time = 100;
    world.data.skill_data.insert_for_test(wind_walk);
    cast(&mut world, CASTER, CASTER, WIND_WALK, wind_walk_level);
    cast(&mut world, CASTER, CASTER, HERB, 1);
    world
}

/// A herb hides a buff that is not stronger. When it ends, the buff comes back
/// for the time it has left.
#[test]
fn a_herb_hides_a_buff_and_brings_it_back() {
    for (held_level, is_hidden) in [(1, true), (2, true), (3, false)] {
        let mut world = world_with_a_herb_on_wind_walk(held_level);
        let wind_walk = vec![(WIND_WALK, held_level)];
        if !is_hidden {
            assert_eq!(buff_levels(&world, CASTER), wind_walk);
            continue;
        }
        assert_eq!(buff_levels(&world, CASTER), vec![(HERB, 1)]);
        advance_ticks(&mut world, 100);
        cast(&mut world, CASTER, CASTER, HERB, 1);
        assert_eq!(buff_levels(&world, CASTER), vec![(HERB, 1)], "a second herb");
        advance_ticks(&mut world, 205);
        assert_eq!(buff_levels(&world, CASTER), wind_walk);
        let expires_at_tick =
            world.objects.get_component::<Buffs>(&CASTER).unwrap().0[0].expires_at_tick;
        let seconds_left = (expires_at_tick - world.tick) / 10;
        assert!((68..=71).contains(&seconds_left), "{seconds_left}");
        advance_ticks(&mut world, 720);
        assert!(buff_levels(&world, CASTER).is_empty());
    }
}

#[test]
fn a_hidden_buff_does_not_survive_a_stronger_one_or_a_full_dispel() {
    let mut world = world_with_a_herb_on_wind_walk(1);
    let mut stronger = trait_skill(9722, 1, "SPEED_UP", TraitType::Sleep);
    stronger.abnormal_level = 3;
    world.data.skill_data.insert_for_test(stronger);
    cast(&mut world, CASTER, CASTER, 9722, 1);
    assert_eq!(buff_levels(&world, CASTER), vec![(9722, 1)]);
    crate::game_loop::skills::effects::handle_buff_expire(&mut world, CASTER, 9722);
    assert!(buff_levels(&world, CASTER).is_empty());

    let mut world = world_with_a_herb_on_wind_walk(1);
    crate::game_loop::skills::effects::expire_active_buffs(&mut world, CASTER);
    assert!(buff_levels(&world, CASTER).is_empty());
}

/// `DebuffOverridesBuff`: a buff of the same type leaves an equal-level debuff
/// in place and replaces a weaker one; the debuff itself replaces the buff.
#[test]
fn a_buff_cannot_replace_an_equal_debuff() {
    const CURSE: i32 = 9730;
    const MIGHT: i32 = 9731;
    const CURSE_LEVEL: i32 = 3;
    for (enabled, might_level, curse_stays) in
        [(true, 3, true), (true, 4, false), (false, 3, false)]
    {
        let (mut world, _db, _l) = cast_test_world();
        world.cfg.character.debuff_overrides_buff = enabled;
        let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
        let mut curse = trait_skill(CURSE, CURSE_LEVEL, "PA_UP", TraitType::Shock);
        curse.is_debuff = true;
        world.data.skill_data.insert_for_test(curse);
        world.data.skill_data.insert_for_test(trait_skill(
            MIGHT,
            might_level,
            "PA_UP",
            TraitType::Sleep,
        ));

        cast(&mut world, CASTER, CASTER, CURSE, CURSE_LEVEL);
        cast(&mut world, CASTER, CASTER, MIGHT, might_level);
        let expected = if curse_stays {
            (CURSE, CURSE_LEVEL)
        } else {
            (MIGHT, might_level)
        };
        assert_eq!(buff_levels(&world, CASTER), vec![expected]);

        if enabled && !curse_stays {
            continue;
        }
        handle_buff_expire(&mut world, CASTER, CURSE);
        cast(&mut world, CASTER, CASTER, MIGHT, might_level);
        cast(&mut world, CASTER, CASTER, CURSE, CURSE_LEVEL);
        assert_eq!(
            buff_levels(&world, CASTER),
            vec![(CURSE, CURSE_LEVEL)],
            "an equal debuff still replaces the buff"
        );
    }
}
