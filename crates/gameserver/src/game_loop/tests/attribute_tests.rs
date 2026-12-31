//! Elements: the resistances and weaknesses in the data, and their effect on damage.

use super::*;

use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::{OperateType, TargetType};
use crate::model::stats::{Element, Stat};

const CASTER: i32 = 2001;
const CID: u32 = 1;
const MONSTER: i32 = NPC_OID;
const MONSTER_TEMPLATE: i32 = 91400;

const RESIST_FIRE: (i32, i32) = (4009, 3);
const FIRE_WEAK_POINT: (i32, i32) = (4279, 3);
const GREATEST_FIRE_WEAK_POINT: (i32, i32) = (4279, 5);
const HOLY_WEAK_POINT: (i32, i32) = (4275, 2);
const SURRENDER_TO_FIRE: (i32, i32) = (1083, 1);
const HOLY_WEAPON: (i32, i32) = (1043, 1);

/// A caster and a monster with these passive skills from the real data.
fn world_with_monster(passives: &[(i32, i32)]) -> World {
    let (mut world, ..) = cast_test_world();
    world.data.skill_data = dist::skills_owned();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut template = crate::data::npc_data::default_template(MONSTER_TEMPLATE);
    template.type_name = "Monster".into();
    template.level = 5;
    template.base_hp_max = 100_000.0;
    template.base_m_def = 300.0;
    template.base_p_def = 300.0;
    template.skill_list = passives.to_vec();
    world.data.npc_data.insert_for_test(template);
    add_test_npc(
        &mut world,
        MONSTER,
        MONSTER_TEMPLATE,
        "Monster",
        5,
        100,
        0,
        0,
    );
    let vitals = world.objects.get_component_mut::<Vitals>(&MONSTER).unwrap();
    vitals.max_hp = 1_000_000;
    vitals.cur_hp = 1_000_000.0;
    world
}

fn monster_hp(world: &World) -> f64 {
    let vitals = world.objects.get_component::<Vitals>(&MONSTER);
    vitals.unwrap().cur_hp
}

fn spell(element: Option<Element>) -> Skill {
    Skill {
        id: 9400,
        name: "Test Spell".into(),
        operate_type: OperateType::Active,
        target_type: TargetType::Enemy,
        effect_point: -100,
        magic_type: 1,
        attribute_type: element,
        effects: vec![SkillEffect::MagicalAttack { power: 500.0 }],
        ..Default::default()
    }
}

/// The rolls are fixed, so only the element changes the damage.
fn spell_damage(world: &mut World, element: Option<Element>) -> f64 {
    let before = monster_hp(world);
    world.force_rolls([0; 6]);
    effects::apply_skill_effects(world, CASTER, MONSTER, &spell(element));
    world.clear_forced_rolls();
    before - monster_hp(world)
}

#[track_caller]
fn assert_ratio(damage: f64, neutral: f64, expected: f64) {
    let ratio = damage / neutral;
    assert!((ratio - expected).abs() < 0.01, "{ratio} is not {expected}");
}

#[test]
fn a_spell_of_the_right_element_uses_the_weakness_of_the_monster() {
    let neutral = spell_damage(&mut world_with_monster(&[]), Some(Element::Fire));
    assert!(neutral > 100.0);
    let fire_damage = |passives: &[(i32, i32)]| {
        spell_damage(&mut world_with_monster(passives), Some(Element::Fire))
    };
    assert_ratio(fire_damage(&[FIRE_WEAK_POINT]), neutral, 1.43);
    assert_ratio(fire_damage(&[GREATEST_FIRE_WEAK_POINT]), neutral, 2.0);
    assert_ratio(fire_damage(&[RESIST_FIRE]), neutral, 0.7);
    assert_ratio(fire_damage(&[HOLY_WEAK_POINT]), neutral, 1.0);
    let without_element = spell_damage(&mut world_with_monster(&[FIRE_WEAK_POINT]), None);
    assert_ratio(without_element, neutral, 1.0);
}

#[test]
fn surrender_and_weak_point_multiply() {
    let mut world = world_with_monster(&[FIRE_WEAK_POINT]);
    let before = spell_damage(&mut world, Some(Element::Fire));
    let surrender = world
        .data
        .skill_data
        .get(SURRENDER_TO_FIRE.0, SURRENDER_TO_FIRE.1);
    let surrender = surrender.unwrap().clone();
    let weakness = surrender
        .stat_modifier_effects()
        .iter()
        .find(|modifier| modifier.stat == Stat::FireRes)
        .unwrap()
        .amount;
    world.force_rolls([0; 6]);
    effects::apply_skill_effects(&mut world, CASTER, MONSTER, &surrender);
    world.clear_forced_rolls();
    let after = spell_damage(&mut world, Some(Element::Fire));
    assert!(weakness < 0.0);
    assert_ratio(after, before, 1.0 - weakness / 100.0);
}

/// Holy Weapon makes the normal attacks holy. It adds no damage of its own.
#[test]
fn holy_weapon_hurts_only_those_who_are_weak_to_it() {
    let factor = |passives: &[(i32, i32)], is_blessed: bool| {
        let mut world = world_with_monster(passives);
        if is_blessed {
            let holy_weapon = world.data.skill_data.get(HOLY_WEAPON.0, HOLY_WEAPON.1);
            let holy_weapon = holy_weapon.unwrap().clone();
            effects::apply_skill_effects(&mut world, CASTER, CASTER, &holy_weapon);
        }
        effects::element_factor_of_hit(&world, CASTER, MONSTER)
    };
    assert_eq!(factor(&[HOLY_WEAK_POINT], true), 1.25);
    assert_eq!(factor(&[HOLY_WEAK_POINT], false), 1.0);
    assert_eq!(factor(&[], true), 1.0);
}
