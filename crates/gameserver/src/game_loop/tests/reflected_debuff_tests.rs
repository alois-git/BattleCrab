//! A reflected debuff sends back its lasting effects only. The damage still
//! hits the target.

use super::*;
use crate::model::skill::effects::SkillEffect;

const CASTER: i32 = 7601;
const MIRROR: i32 = 7602;
const CURSE: i32 = 9240;

/// Hp lost by the caster and by the target, and who carries the curse.
struct CurseResult {
    caster_hp_lost: f64,
    mirror_hp_lost: f64,
    is_caster_cursed: bool,
    is_mirror_cursed: bool,
}

fn cast_curse(reflect_chance: f64, pvp_effects: Vec<SkillEffect>) -> CurseResult {
    cast_curse_at_level(5, reflect_chance, pvp_effects)
}

fn cast_curse_at_level(
    mirror_level: i32,
    reflect_chance: f64,
    pvp_effects: Vec<SkillEffect>,
) -> CurseResult {
    let (mut world, ..) = cast_test_world();
    let _caster_rx = ingame_caster(&mut world, 1, CASTER, 0, 0);
    let _mirror_rx = ingame_caster(&mut world, 2, MIRROR, 40, 0);
    pvp_flag(&mut world, MIRROR);
    set_level(&mut world, MIRROR, mirror_level);
    set_add_modifier(&mut world, MIRROR, Stat::ReflectSkillMagic, reflect_chance);
    let curse = Skill {
        id: CURSE,
        level: 1,
        operate_type: OperateType::Active,
        target_type: TargetType::Enemy,
        magic_type: 1,
        effect_point: -100,
        is_debuff: true,
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        abnormal_time: 60,
        abnormal_level: 1,
        abnormal_type: "TEST_CURSE".into(),
        activate_rate: 100,
        magic_level: 5,
        lvl_bonus_rate: 5,
        basic_property: model::skill::BasicProperty::Men,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        effects: vec![SkillEffect::MagicalAttack { power: 1.0 }, SkillEffect::Root],
        pvp_effects,
        ..Default::default()
    };
    learn_skill(&mut world, CASTER, &curse);
    for player in [CASTER, MIRROR] {
        let vitals = world.objects.get_component_mut::<Vitals>(&player).unwrap();
        // The landing of a buff works out the max HP again.
        vitals.cur_hp = f64::from(vitals.max_hp);
        let vitals = world
            .objects
            .get_component_mut::<model::components::stats::PlayerVitals>(&player)
            .unwrap();
        (vitals.max_cp, vitals.cur_cp) = (0, 0.0);
    }
    let target = world.objects.get_component_mut::<TargetRef>(&CASTER);
    target.unwrap().0 = Some(MIRROR);
    use_magic(&mut world, 1, CASTER, CURSE, true, false);
    world.clear_forced_rolls();
    world.force_rolls([0; 30]);
    for _ in 0..60 {
        advance_ticks(&mut world, 1);
        if !all_buff_ids(&world, CASTER).is_empty() || !all_buff_ids(&world, MIRROR).is_empty() {
            break;
        }
    }
    let hp_lost = |oid: i32| {
        let vitals = world.objects.get_component::<Vitals>(&oid).unwrap();
        f64::from(vitals.max_hp) - vitals.cur_hp
    };
    CurseResult {
        caster_hp_lost: hp_lost(CASTER),
        mirror_hp_lost: hp_lost(MIRROR),
        is_caster_cursed: all_buff_ids(&world, CASTER).contains(&CURSE),
        is_mirror_cursed: all_buff_ids(&world, MIRROR).contains(&CURSE),
    }
}

#[test]
fn a_reflected_debuff_keeps_its_damage_on_the_target() {
    let plain = cast_curse(0.0, Vec::new());
    assert!(plain.mirror_hp_lost > 0.0 && plain.is_mirror_cursed);
    assert!(plain.caster_hp_lost <= 0.0 && !plain.is_caster_cursed);

    let reflected = cast_curse(100.0, Vec::new());
    assert!(reflected.mirror_hp_lost > 0.0, "the damage hits the target");
    assert_eq!(reflected.caster_hp_lost, 0.0, "and not the caster");
    assert!(reflected.is_caster_cursed, "the curse comes back");
    assert!(!reflected.is_mirror_cursed);
}

/// The extra PvP effects are split in the same way.
#[test]
fn a_reflected_debuff_keeps_its_extra_pvp_damage_on_the_target() {
    let extra_damage = || vec![SkillEffect::MagicalAttack { power: 2.0 }];
    let reflected = cast_curse(100.0, extra_damage());
    let without_extra = cast_curse(100.0, Vec::new());
    assert!(reflected.mirror_hp_lost > without_extra.mirror_hp_lost);
    assert!(reflected.caster_hp_lost <= 0.0);
}

/// The debuff is rolled against the creature it was cast at (C4), so one that
/// is too strong for the curse sends nothing back.
#[test]
fn a_reflected_debuff_is_rolled_against_the_target() {
    let reflected = cast_curse_at_level(80, 100.0, Vec::new());
    assert!(!reflected.is_caster_cursed && !reflected.is_mirror_cursed);
}
