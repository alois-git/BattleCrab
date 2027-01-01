//! Resistance to debuffs, blocked debuffs, and dispels with a chance.

use super::*;
use crate::game_loop::abnormal::has_buff;
use crate::game_loop::helpers::stat_mul;
use crate::game_loop::skills::effects::handle_buff_expire;
use crate::model::skill::Skill;
use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
use crate::model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};
use crate::model::stats::{Stat, StatModifierType};

/// An attacker without traits. These tests are about the defender.
const ATTACKER_NO_TRAITS: i32 = 2999;
const CASTER: i32 = 2001;
const VICTIM: i32 = 2002;
const CID: u32 = 1;
const VICTIM_CID: u32 = 2;

fn base_skill(id: i32, effects: Vec<SkillEffect>) -> Skill {
    Skill {
        without_action: false,
        trait_type: model::skill::traits::TraitType::None,
        item_consume_id: 0,
        item_consume_count: 0,
        id,
        level: 1,
        name: format!("T{id}"),
        operate_type: OperateType::Active,
        is_continuous: false,
        target_type: TargetType::Enemy,
        magic_type: 1,
        magic_level: 40,
        effect_point: -100,
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        hit_cancel_time: 0.0,
        cool_time: 0,
        reuse_delay: 0,
        reuse_delay_group: -1,
        mp_consume: 0,
        mp_initial_consume: 0,
        hp_consume: 0,
        abnormal_time: 20,
        abnormal_level: 1,
        abnormal_type: "NONE".into(),
        activate_rate: -1,
        lvl_bonus_rate: 0,
        over_hit: false,
        abnormal_visuals: Vec::new(),
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        affect_range: 0,
        affect_limit: (0, 0),
        can_be_dispelled: true,
        is_debuff: false,
        stay_after_death: false,
        effects,
        ..Default::default()
    }
}
// ---------------------------------------------------------------------------
// Debuff resistance
// ---------------------------------------------------------------------------

/// A negative amount makes debuffs less likely. −50 means half the chance, not 50
/// percentage points less.
#[test]
fn resist_buff_pumps_a_multiplier() {
    let (mut world, _db, _l) = cast_test_world();
    let resist = base_skill(
        9400,
        vec![SkillEffect::StatModifier(StatModifierEffect {
            stat: Stat::ResistAbnormalDebuff,
            mode: StatModifierType::Per,
            amount: -50.0,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        })],
    );
    world.data.skill_data.insert_for_test(resist);
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    land_skill_on_target(&mut world, 9400, CASTER);
    let mul = stat_mul(&world, CASTER, Stat::ResistAbnormalDebuff);
    assert!((mul - 0.5).abs() < 1e-9, "-50 PER → x0.5, got {mul}");
}

/// The limits for the chance are applied after the resistance.
#[test]
fn resist_multiplier_lowers_the_landing_rate() {
    use crate::model::formulas::land_rate::{EffectSuccess, LandRateBounds, calc_effect_land_rate};

    let bounds = LandRateBounds {
        min: 10.0,
        max: 90.0,
    };
    let rate = |activate_rate: i32, trait_mod: f64| {
        calc_effect_land_rate(&EffectSuccess {
            magic_level: 40,
            activate_rate,
            lvl_bonus_rate: 0,
            has_basic_property: true,
            target_level: 40,
            target_base_stat: 0,
            element_mod: 1.0,
            trait_mod,
            vuln: 0.0,
            m_atk_mod: 1.0,
            bounds,
        })
    };
    // activate_rate 50, lvl_bonus 0, target stat 0 → base_mod = 50 + 30 = 80.
    assert!((rate(50, 1.0) - 80.0).abs() < 1e-9);
    // A 0.5 trait: 80 · 0.5 = 40.
    assert!((rate(50, 0.5) - 40.0).abs() < 1e-9);
    // A vulnerability (1.3): 104, clamped down to the 90 ceiling.
    assert!((rate(50, 1.3) - 90.0).abs() < 1e-9);
    // The floor holds under a crushing resistance …
    assert!((rate(50, 0.01) - 10.0).abs() < 1e-9);
    // … but a full immunity (0) is 0, not the floor.
    assert_eq!(rate(50, 0.0), 0.0);
    // An always-lands debuff (`activate_rate == -1`) ignores resistance.
    assert_eq!(rate(-1, 0.01), 100.0);
}

// ---------------------------------------------------------------------------
// BlockAbnormalSlot
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// DispelBySlotProbability
// ---------------------------------------------------------------------------

fn seed_dispel_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    // The two buffs need different abnormal types, or the second would replace the first.
    for (id, abnormal) in [
        (9421, "SPEED_UP"),
        (9422, "IMPROVE_SPEED_AVOID_UP"),
        (9423, "UNRELATED"),
    ] {
        let mut s = base_skill(
            id,
            vec![SkillEffect::StatModifier(StatModifierEffect {
                stat: Stat::PhysicalAttack,
                mode: StatModifierType::Per,
                amount: 5.0,
                armor_condition: 0,
                weapon_condition: 0,
                qualifier: None,
                two_handed: false,
                hp_percent: 0,
            })],
        );
        s.abnormal_type = abnormal.into();
        world.data.skill_data.insert_for_test(s);
    }
    (world, db, l)
}

/// At `rate = 100` the Bane strips every matching buff and nothing else.
#[test]
fn certain_dispel_strips_every_matching_buff() {
    let (mut world, _db, _l) = seed_dispel_world();
    world.data.skill_data.insert_for_test(base_skill(
        9420,
        vec![SkillEffect::DispelBySlotProbability {
            dispel: vec!["SPEED_UP".into(), "IMPROVE_SPEED_AVOID_UP".into()],
            rate: 100,
        }],
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);

    for id in [9421, 9422, 9423] {
        land_skill_on_target(&mut world, id, VICTIM);
        assert!(has_buff(&world, VICTIM, id));
    }

    land_skill_on_target(&mut world, 9420, VICTIM);
    assert!(!has_buff(&world, VICTIM, 9421), "matching buff stripped");
    assert!(
        !has_buff(&world, VICTIM, 9422),
        "both matching buffs stripped"
    );
    assert!(
        has_buff(&world, VICTIM, 9423),
        "an unlisted abnormal type survives"
    );
}

/// Each buff has its own roll.
#[test]
fn a_dispel_by_type_rolls_for_each_buff() {
    let (mut world, _db, _l) = seed_dispel_world();
    world.data.skill_data.insert_for_test(base_skill(
        9420,
        vec![SkillEffect::DispelBySlotProbability {
            dispel: vec!["SPEED_UP".into(), "IMPROVE_SPEED_AVOID_UP".into()],
            rate: 40,
        }],
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);

    for id in [9421, 9422] {
        land_skill_on_target(&mut world, id, VICTIM);
    }
    world.force_rolls([999, 39, 40]); // no magic critical, then one roll per buff
    land_skill_on_target(&mut world, 9420, VICTIM);
    assert!(!has_buff(&world, VICTIM, 9421));
    assert!(has_buff(&world, VICTIM, 9422));
}

/// Stun Resistance (1259) gives 15, 20, 30 and 40 % at levels 1 to 4. The chance of the
/// debuff is multiplied by `max(1.0 − defence, 0.05)`.
#[test]
fn stun_resistance_lowers_a_shock_debuffs_land_rate() {
    use crate::game_loop::skills::effects::{
        calc_general_trait_bonus, merge_defence_traits, remove_defence_traits,
    };
    use crate::model::skill::traits::TraitType;

    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    // No buff → no resistance.
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Shock, false),
        1.0,
        "an unprotected target resists nothing"
    );

    // Stun Resistance level 3 = 30 %.
    let traits = [(TraitType::Shock, 0.30)];
    merge_defence_traits(&mut world, 3001, &traits);
    assert!(
        (calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Shock, false)
            - 0.70)
            .abs()
            < 1e-9,
        "a SHOCK debuff lands at 70% of its chance"
    );
    // …and only against that trait.
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Sleep, false),
        1.0,
        "resisting stuns does nothing against sleep"
    );

    // The resistance goes when the buff does.
    remove_defence_traits(&mut world, 3001, &traits);
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Shock, false),
        1.0
    );
}

/// Two resistances weaken each other instead of adding up. A value of 100 or more in the
/// data means full immunity, and the bonus is then 0.
#[test]
fn defence_traits_stack_and_100_means_invulnerable() {
    use crate::game_loop::skills::effects::{
        calc_general_trait_bonus, merge_defence_traits, remove_defence_traits,
    };
    use crate::model::skill::traits::TraitType;

    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    merge_defence_traits(&mut world, 3001, &[(TraitType::Shock, 0.30)]);
    merge_defence_traits(&mut world, 3001, &[(TraitType::Shock, 0.20)]);
    assert!(
        (calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Shock, false)
            - 0.56)
            .abs()
            < 1e-9,
        "0.7 * 0.8 = 0.56"
    );
    // Removing one leaves the other.
    remove_defence_traits(&mut world, 3001, &[(TraitType::Shock, 0.20)]);
    assert!(
        (calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Shock, false)
            - 0.70)
            .abs()
            < 1e-9
    );

    // Invulnerability is its own branch (`>= 1.0` → `mergeInvulnerableTrait`).
    merge_defence_traits(&mut world, 3001, &[(TraitType::Hold, 1.0)]);
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Hold, false),
        0.0,
        "invulnerable, not merely resistant"
    );
}

/// Only resistance traits (group 3) change the chance of a debuff. Weapon traits (group 1)
/// do not. Weakness traits (group 2) count only if the attacker has the matching trait.
#[test]
fn only_the_resistable_trait_group_is_scaled() {
    use crate::game_loop::skills::effects::{calc_general_trait_bonus, merge_defence_traits};
    use crate::model::skill::traits::{TraitType, WeaknessTrait};

    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    merge_defence_traits(
        &mut world,
        3001,
        &[
            (TraitType::Weakness(WeaknessTrait::Beast), 0.50),
            (TraitType::Other, 0.50),
        ],
    );
    assert_eq!(
        calc_general_trait_bonus(
            &world,
            ATTACKER_NO_TRAITS,
            3001,
            TraitType::Weakness(WeaknessTrait::Beast),
            false
        ),
        1.0,
        "group 2 needs the attacker's AttackTrait, which nothing here grants"
    );
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::Other, false),
        1.0,
        "group 1 (weapon types) is never resisted through this path"
    );
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, 3001, TraitType::None, false),
        1.0
    );

    // Full immunity is checked first, so it also works for a weakness trait.
    merge_defence_traits(
        &mut world,
        3001,
        &[(TraitType::Weakness(WeaknessTrait::Beast), 1.0)],
    );
    assert_eq!(
        calc_general_trait_bonus(
            &world,
            ATTACKER_NO_TRAITS,
            3001,
            TraitType::Weakness(WeaknessTrait::Beast),
            false
        ),
        0.0,
        "invulnerability is checked ahead of the group gate"
    );
}

#[test]
fn stun_resistance_parses_its_per_level_percentages() {
    use crate::model::skill::traits::TraitType;
    let sd = dist::skills();
    for (level, pct) in [(1, 0.15), (2, 0.20), (3, 0.30), (4, 0.40)] {
        let s = sd.get(1259, level).expect("Stun Resistance");
        let traits = defence_traits(s).expect("a DefenceTrait effect");
        assert_eq!(traits.len(), 1);
        assert_eq!(traits[0].0, TraitType::Shock);
        assert!(
            (traits[0].1 - pct).abs() < 1e-9,
            "level {level} is {pct}, got {}",
            traits[0].1
        );
    }
    // And a stun declares the matching trait, which is what pairs them.
    let stun = sd.get(100, 1).expect("Stun Attack");
    assert_eq!(stun.trait_type, TraitType::Shock);
}

/// The buff has no stat of its own, but it must not be dropped as an empty buff.
#[test]
fn a_defence_trait_buff_installs_and_removes_its_resistance() {
    use crate::game_loop::skills::effects::calc_general_trait_bonus;
    use crate::model::skill::traits::TraitType;

    let (mut world, _db, _l) = cast_test_world();
    let mut buff = base_skill(
        9410,
        vec![SkillEffect::DefenceTrait {
            traits: vec![(TraitType::Shock, 0.30), (TraitType::Sleep, 1.0)],
        }],
    );
    buff.name = "Stun Resistance".into();
    buff.target_type = TargetType::Self_;
    buff.effect_point = 100;
    buff.is_continuous = true;
    world.data.skill_data.insert_for_test(buff);
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    land_skill_on_target(&mut world, 9410, CASTER);
    assert!(
        has_buff(&world, CASTER, 9410),
        "an effect-less DefenceTrait buff still lands as a timed buff"
    );
    assert!(
        (calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, CASTER, TraitType::Shock, false)
            - 0.70)
            .abs()
            < 1e-9
    );
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, CASTER, TraitType::Sleep, false),
        0.0
    );

    handle_buff_expire(&mut world, CASTER, 9410);
    assert!(!has_buff(&world, CASTER, 9410));
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, CASTER, TraitType::Shock, false),
        1.0,
        "the resistance leaves with the buff"
    );
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER_NO_TRAITS, CASTER, TraitType::Sleep, false),
        1.0
    );
}
