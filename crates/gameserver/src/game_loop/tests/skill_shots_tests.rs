//! Shots and skills: automatic soulshots reach physical skills, and one shot
//! boosts every target of a cast.

use super::*;
use crate::data::item_data::kinds::{CrystalType, ItemHandler};
use crate::game_loop::servitor::summon_servitor;
use crate::model::ShotType;
use crate::model::components::combat::ChargedShots;
use crate::model::skill::effects::SkillEffect;

const CASTER: i32 = 7201;
const WEAPON: i32 = 9500;
const SOULSHOT: i32 = 1463;
const SPIRITSHOT: i32 = 2510;
const STRIKE: i32 = 9210;
const NUKE: i32 = 9211;
const HARMLESS_BLOW: i32 = 9212;
const FIRST_MOB: i32 = NPC_OID + 50;
const SECOND_MOB: i32 = NPC_OID + 51;

fn area_attack(id: i32, magic_type: i32, effect: SkillEffect) -> Skill {
    Skill {
        id,
        level: 1,
        operate_type: OperateType::Active,
        target_type: TargetType::Enemy,
        magic_type,
        effect_point: -100,
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        activate_rate: -1,
        affect_scope: AffectScope::Range,
        affect_object: AffectObject::NotFriend,
        affect_range: 300,
        effects: vec![effect],
        ..Default::default()
    }
}

fn shot_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = combat_test_world();
    shot_weapon(&mut world, WEAPON, CrystalType::D, 2, 2);
    for (item_id, handler) in [
        (SOULSHOT, ItemHandler::SoulShots),
        (SPIRITSHOT, ItemHandler::SpiritShot),
    ] {
        let template = shot_template(item_id, CrystalType::D, handler, 2150);
        world.data.item_data.insert_for_test(template);
    }
    let strike = SkillEffect::PhysicalAttack {
        power: 100.0,
        p_atk_mod: 1.0,
        p_def_mod: 1.0,
        critical_chance: 0.0,
        ignore_shield_defence: false,
    };
    for skill in [
        area_attack(STRIKE, 0, strike),
        area_attack(NUKE, 1, SkillEffect::MagicalAttack { power: 100.0 }),
        area_attack(HARMLESS_BLOW, 0, SkillEffect::Root),
    ] {
        world.data.skill_data.insert_for_test(skill);
    }
    let caster_rx = ingame_caster(&mut world, 1, CASTER, 0, 0);
    for skill_id in [STRIKE, NUKE, HARMLESS_BLOW] {
        let book = world.objects.get_component_mut::<SkillBook>(&CASTER);
        book.unwrap().0.insert(skill_id, 1);
    }
    grant_and_equip(&mut world, CASTER, 1, WEAPON);
    zero_random_damage(&mut world, CASTER);
    register_npc_vitals(&mut world, 40777, "Monster", 5, 1_000_000.0, 50.0);
    for (mob, x) in [(FIRST_MOB, 40), (SECOND_MOB, 60)] {
        add_test_npc(&mut world, mob, 40777, "Monster", 5, x, 0, 0);
        let vitals = world.objects.get_component_mut::<Vitals>(&mob).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (1_000_000, 1_000_000.0);
    }
    world
        .objects
        .get_component_mut::<TargetRef>(&CASTER)
        .unwrap()
        .0 = Some(FIRST_MOB);
    (world, caster_rx)
}

fn use_shots_automatically(world: &mut World, item_id: i32) {
    inventory::add_inventory_item(world, CASTER, item_id, 20).unwrap();
    let player = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
    player.auto_shots.push(item_id);
}

fn is_charged(world: &World, shot: ShotType) -> bool {
    let player = world.objects.get_component::<Player>(&CASTER).unwrap();
    player.is_charged_shot(shot)
}

fn charge(world: &mut World, shot: ShotType) {
    let player = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
    player.charge_shot(shot);
}

/// Cast `skill_id` on the first mob and return the damage both mobs took.
/// The rolls are fixed for each target: no critical, no resist, no block.
fn cast_and_measure(world: &mut World, skill_id: i32) -> (f64, f64) {
    let hp = |world: &World| {
        (
            nvit(world, FIRST_MOB).cur_hp,
            nvit(world, SECOND_MOB).cur_hp,
        )
    };
    let before = hp(world);
    use_magic(world, 1, CASTER, skill_id, true, false);
    world.clear_forced_rolls();
    let per_target: &[i32] = if skill_id == NUKE {
        &[999_999, 9_999, 9_999]
    } else {
        &[999_999, 999_999, 999_999, 999_999]
    };
    world.force_rolls(per_target.iter().chain(per_target).copied());
    advance_ticks(world, 60);
    world.clear_forced_rolls();
    let after = hp(world);
    (before.0 - after.0, before.1 - after.1)
}

/// Automatic soulshots boost a physical skill, on the first cast and on the
/// next one. Each cast costs one charge, and one more waits for the next.
#[test]
fn auto_soulshots_boost_physical_skills() {
    let (mut world, _rx) = shot_world();
    let (plain, _) = cast_and_measure(&mut world, STRIKE);
    assert!(plain > 0.0);

    use_shots_automatically(&mut world, SOULSHOT);
    let (first_cast, _) = cast_and_measure(&mut world, STRIKE);
    assert!(first_cast > plain, "{first_cast} against {plain}");
    assert!(is_charged(&world, ShotType::Soulshots));
    assert_eq!(inv_count_of(&world, SOULSHOT), 16, "one spent, one ready");

    let (second_cast, _) = cast_and_measure(&mut world, STRIKE);
    assert_eq!(second_cast, first_cast);
    assert_eq!(inv_count_of(&world, SOULSHOT), 14);
}

fn inv_count_of(world: &World, item_id: i32) -> i64 {
    let inventory = world.objects.get_component::<Inventory>(&CASTER).unwrap();
    inventory.count_of(item_id)
}

/// The swing that spent the shot charges the next one when it ends.
#[test]
fn a_swing_that_hits_recharges_the_soulshot() {
    let (mut world, _rx) = shot_world();
    use_shots_automatically(&mut world, SOULSHOT);
    world.force_rolls([0, 0, 0, 99, 10]);
    combat::do_auto_attack(&mut world, CASTER, FIRST_MOB);
    world.clear_forced_rolls();
    advance_ticks(&mut world, 11);
    assert!(!is_charged(&world, ShotType::Soulshots), "the hit spent it");
    assert_eq!(inv_count_of(&world, SOULSHOT), 18);

    advance_ticks(&mut world, 40);
    assert!(is_charged(&world, ShotType::Soulshots));
    assert_eq!(inv_count_of(&world, SOULSHOT), 16);
}

/// Only a skill with a physical damage effect uses the soulshot.
#[test]
fn a_skill_without_damage_keeps_the_soulshot() {
    let (mut world, _rx) = shot_world();
    charge(&mut world, ShotType::Soulshots);
    use_magic(&mut world, 1, CASTER, HARMLESS_BLOW, true, false);
    advance_ticks(&mut world, 60);
    assert!(is_charged(&world, ShotType::Soulshots));
}

/// One charged shot of any kind boosts every target of an area skill, and is
/// then gone.
#[test]
fn one_shot_boosts_every_target_of_an_area_skill() {
    for (skill_id, shot) in [
        (STRIKE, ShotType::Soulshots),
        (NUKE, ShotType::Spiritshots),
        (NUKE, ShotType::BlessedSpiritshots),
    ] {
        let (mut world, _rx) = shot_world();
        let (plain, plain_second) = cast_and_measure(&mut world, skill_id);
        assert_eq!(plain, plain_second, "{shot:?}: same mob, same damage");
        charge(&mut world, shot);
        let (first, second) = cast_and_measure(&mut world, skill_id);
        assert!(first > plain, "{shot:?}");
        assert_eq!(second, first, "{shot:?}: the second target gets it too");
        assert!(!is_charged(&world, shot), "{shot:?}: spent once");
    }
}

/// A blessed spiritshot is spent before a normal one.
#[test]
fn a_cast_spends_only_the_blessed_spiritshot() {
    let (mut world, _rx) = shot_world();
    charge(&mut world, ShotType::Spiritshots);
    charge(&mut world, ShotType::BlessedSpiritshots);
    cast_and_measure(&mut world, NUKE);
    assert!(!is_charged(&world, ShotType::BlessedSpiritshots));
    assert!(is_charged(&world, ShotType::Spiritshots));
}

/// The same rules for a servitor's shots.
#[test]
fn a_servitors_shot_boosts_every_target() {
    const NO_SHOTS: ChargedShots = ChargedShots {
        soulshot: false,
        spiritshot: false,
        blessed_spiritshot: false,
    };
    const NORMAL_SHOTS: ChargedShots = ChargedShots {
        soulshot: true,
        spiritshot: true,
        blessed_spiritshot: false,
    };
    const ALL_SHOTS: ChargedShots = ChargedShots {
        blessed_spiritshot: true,
        ..NORMAL_SHOTS
    };
    for (skill_id, charged_shots, spent_shot) in [
        (STRIKE, NORMAL_SHOTS, ShotType::Soulshots),
        (NUKE, NORMAL_SHOTS, ShotType::Spiritshots),
        (NUKE, ALL_SHOTS, ShotType::BlessedSpiritshots),
    ] {
        let damage_with_shots = |charged_shots: ChargedShots| {
            let (mut world, _rx) = shot_world();
            register_npc_vitals(&mut world, 14799, "Servitor", 20, 400.0, 200.0);
            let servitor = summon_servitor(&mut world, CASTER, 14799, 1, 1200, 0, 0).unwrap();
            zero_random_damage(&mut world, servitor);
            world.objects.add_components(&servitor, charged_shots);
            let skill = world.data.skill_data.get(skill_id, 1).unwrap().clone();
            let before = (
                nvit(&world, FIRST_MOB).cur_hp,
                nvit(&world, SECOND_MOB).cur_hp,
            );
            crate::game_loop::npc::cast::start_cast(&mut world, servitor, FIRST_MOB, &skill);
            world.clear_forced_rolls();
            let per_target: &[i32] = if skill_id == NUKE {
                &[999_999, 9_999, 9_999]
            } else {
                &[999_999, 999_999, 999_999, 999_999]
            };
            world.force_rolls(per_target.iter().chain(per_target).copied());
            advance_ticks(&mut world, 60);
            let shots = *world
                .objects
                .get_component::<ChargedShots>(&servitor)
                .unwrap();
            (
                before.0 - nvit(&world, FIRST_MOB).cur_hp,
                before.1 - nvit(&world, SECOND_MOB).cur_hp,
                shots,
            )
        };
        let (plain, _, _) = damage_with_shots(NO_SHOTS);
        let (first, second, left) = damage_with_shots(charged_shots);
        assert!(
            plain > 0.0 && first > plain,
            "{spent_shot:?}: {first} / {plain}"
        );
        assert_eq!(
            second, first,
            "{spent_shot:?}: the second target gets it too"
        );
        let is_left = |was_charged: bool, shot: ShotType| was_charged && shot != spent_shot;
        assert_eq!(
            (left.soulshot, left.spiritshot, left.blessed_spiritshot),
            (
                is_left(charged_shots.soulshot, ShotType::Soulshots),
                is_left(charged_shots.spiritshot, ShotType::Spiritshots),
                is_left(
                    charged_shots.blessed_spiritshot,
                    ShotType::BlessedSpiritshots
                ),
            ),
            "{spent_shot:?}: only this one is spent"
        );
    }
}

/// When a target reflects a debuff, its own shot stays charged and the
/// caster's is spent.
#[test]
fn a_reflected_cast_spends_the_casters_shot() {
    let (mut world, _rx) = shot_world();
    let mirror = CASTER + 1;
    let _mirror_rx = ingame_caster(&mut world, 2, mirror, 40, 0);
    pvp_flag(&mut world, mirror);
    set_add_modifier(&mut world, mirror, Stat::ReflectSkillMagic, 100.0);
    let mut curse = area_attack(9213, 1, SkillEffect::Root);
    curse.affect_scope = AffectScope::Single;
    curse.is_debuff = true;
    curse.activate_rate = 100;
    learn_skill(&mut world, CASTER, &curse);
    world.data.skill_data.insert_for_test(curse);
    for player in [CASTER, mirror] {
        let player = world.objects.get_component_mut::<Player>(&player).unwrap();
        player.charge_shot(ShotType::Spiritshots);
    }
    world
        .objects
        .get_component_mut::<TargetRef>(&CASTER)
        .unwrap()
        .0 = Some(mirror);
    use_magic(&mut world, 1, CASTER, 9213, true, false);
    advance_ticks(&mut world, 60);

    assert!(!is_charged(&world, ShotType::Spiritshots), "the caster's");
    let mirror_player = world.objects.get_component::<Player>(&mirror).unwrap();
    assert!(mirror_player.is_charged_shot(ShotType::Spiritshots));
}
