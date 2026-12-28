//! The skills on weapons, armour and jewels, driven with the real items and
//! skills and through the real equip, enchant, save and login paths.

use super::*;

use crate::model::components::skills::Buffs;
use crate::model::components::stats::DefenceTraits;
use crate::model::inventory::PaperdollSlot;
use crate::model::skill::traits::TraitType;

const PLAYER: i32 = 8101;
const CID: u32 = 1;
const MOB: i32 = 0x5000_0001;

const EXPERTISE: i32 = 239;
const GRADE_C: i32 = 2;
const GRADE_S: i32 = 5;

/// Samurai Longsword - Focus, C grade.
const SWORD_WITH_FOCUS: i32 = 4708;
const FOCUS: i32 = 3010;
/// Crimson Sword*Elven Long Sword, C grade, Guidance at +4.
const DUALS_WITH_GUIDANCE_AT_4: i32 = 2554;
const GUIDANCE: i32 = 3046;
/// Raid Sword - Critical Drain, C grade.
const SWORD_WITH_CRITICAL_DRAIN: i32 = 4694;
/// Stormbringer - Critical Anger, C grade.
const SWORD_WITH_CRITICAL_ANGER: i32 = 4681;
/// Heavy Doom Hammer - Mental Shield, C grade, 50 % on a helpful spell.
const HAMMER_WITH_MENTAL_SHIELD: i32 = 4865;
const MENTAL_SHIELD: i32 = 1035;
const EARRING_OF_ANTHARAS: i32 = 6656;
const ANTHARAS_SKILL: i32 = 3558;
/// Shadow Item - Teddy Bear Hat - Resurrection, no grade.
const HAT_OF_RESURRECTION: i32 = 9177;
const BLESSED_RESURRECTION: i32 = 3263;

fn real_items_world() -> World {
    let (mut world, _db, _l) = combat_test_world();
    world.data.item_data = dist::items_owned();
    world.data.skill_data = dist::skills_owned();
    world
}

fn player_with_expertise(world: &mut World, grade: i32) -> UnboundedReceiver<bytes::Bytes> {
    let mut chr = dummy_char(PLAYER, "Bearer");
    chr.level = 5;
    chr.skills = vec![(EXPERTISE, grade, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    ingame_bundle(world, CID, vec![], bundle)
}

fn put_on_new(world: &mut World, item_id: i32) -> i32 {
    let oid = 9000 + item_id;
    {
        let World { objects, data, .. } = world;
        let inv = objects.get_component_mut::<Inventory>(&PLAYER).unwrap();
        inv.add_item(&data.item_data, oid, item_id, 1);
    }
    click_item(world, oid);
    oid
}

/// Puts a bag item on, or takes a worn one off.
fn click_item(world: &mut World, oid: i32) {
    items::handle_use_item(world, CID, &use_item_body(oid));
}

fn skill_level(world: &World, skill_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<SkillBook>(&PLAYER)
        .and_then(|b| b.0.get(&skill_id).copied())
}

fn has_buff(world: &World, oid: i32, skill_id: i32) -> bool {
    world
        .objects
        .get_component::<Buffs>(&oid)
        .is_some_and(|b| b.0.iter().any(|b| b.skill_id == skill_id))
}

#[test]
fn a_weapon_passive_comes_and_goes_with_the_weapon() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_S);

    let sword = put_on_new(&mut world, SWORD_WITH_FOCUS);
    let critical_with_focus = pcs(&world, PLAYER).crit_hit;
    assert_eq!(skill_level(&world, FOCUS), Some(4));
    assert!(has_buff(&world, PLAYER, FOCUS), "its bonus is in the stats");

    click_item(&mut world, sword);
    assert_eq!(skill_level(&world, FOCUS), None);
    assert!(
        !has_buff(&world, PLAYER, FOCUS),
        "and the bonus goes away with the sword"
    );
    assert!(pcs(&world, PLAYER).crit_hit < critical_with_focus);
}

#[test]
fn an_item_above_the_grade_gives_no_skill() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_C - 1);
    put_on_new(&mut world, SWORD_WITH_FOCUS);
    assert_eq!(skill_level(&world, FOCUS), None);

    // The class table teaches Expertise C on the way up.
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(EXPERTISE, GRADE_C);
    combat::death::set_level(&mut world, PLAYER, 40);
    assert_eq!(
        skill_level(&world, FOCUS),
        Some(4),
        "reaching the grade is enough, the sword need not be put on again"
    );
}

#[test]
fn the_plus_4_skill_needs_plus_4() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_S);
    let duals = put_on_new(&mut world, DUALS_WITH_GUIDANCE_AT_4);

    for (enchant, expected) in [(3, None), (4, Some(2)), (5, Some(2)), (0, None)] {
        world
            .objects
            .get_component_mut::<Inventory>(&PLAYER)
            .unwrap()
            .set_item_enchant(duals, enchant);
        items::finish_equip_change(&mut world, CID, PLAYER, &[duals]);
        assert_eq!(skill_level(&world, GUIDANCE), expected, "at +{enchant}");
    }
}

#[test]
fn a_worn_item_gives_its_skill_again_after_a_relog_and_is_never_saved() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_S);
    put_on_new(&mut world, SWORD_WITH_FOCUS);

    let saved = build_save_data(&world, PLAYER).expect("save data");
    assert!(!saved.skills.iter().any(|&(id, _, _)| id == FOCUS));

    let mut chr = dummy_char(PLAYER, "Bearer");
    chr.skills = vec![(EXPERTISE, GRADE_S, 0), (FOCUS, 4, 0)];
    chr.items = vec![item_row(1, SWORD_WITH_FOCUS, 1, PaperdollSlot::RHand)];
    let armed = Player::from_char(&world.data, &chr);
    assert_eq!(armed.skills.0.get(&FOCUS), Some(&4));
    assert!(armed.buffs.0.iter().any(|b| b.skill_id == FOCUS));

    chr.items.clear();
    let unarmed = Player::from_char(&world.data, &chr);
    assert_eq!(unarmed.skills.0.get(&FOCUS), None, "a stale row is dropped");
}

#[test]
fn a_boss_jewel_gives_its_resistances_while_worn() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_S);
    let bleed_resistance = |world: &World| {
        world
            .objects
            .get_component::<DefenceTraits>(&PLAYER)
            .and_then(|d| d.resist.get(&TraitType::Bleed).copied())
    };

    let earring = put_on_new(&mut world, EARRING_OF_ANTHARAS);
    assert_eq!(skill_level(&world, ANTHARAS_SKILL), Some(1));
    assert!(bleed_resistance(&world).is_some_and(|r| r > 0.0));

    click_item(&mut world, earring);
    assert_eq!(bleed_resistance(&world), None);
}

#[test]
fn an_active_item_skill_starts_on_reuse() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, 0);
    put_on_new(&mut world, HAT_OF_RESURRECTION);
    assert_eq!(skill_level(&world, BLESSED_RESURRECTION), Some(1));
    let reuses = world
        .objects
        .get_component::<crate::model::components::skills::Reuses>(&PLAYER)
        .unwrap();
    assert!(reuses.0.values().any(|r| r.total_ms == 30_000));
}

fn land_a_hit(world: &mut World, crit: bool) {
    combat::handle_attack_hit(world, PLAYER, MOB, 1, false, crit, 0);
}

fn strong_mob(world: &mut World, rx: &mut UnboundedReceiver<bytes::Bytes>) {
    spawn_targeted_monster(world, rx, MOB, 30);
}

#[test]
fn a_critical_hit_casts_the_weapon_skill() {
    let mut world = real_items_world();
    let mut rx = player_with_expertise(&mut world, GRADE_S);
    strong_mob(&mut world, &mut rx);
    put_on_new(&mut world, SWORD_WITH_CRITICAL_DRAIN);

    let before = nvit(&world, MOB).cur_hp;
    land_a_hit(&mut world, false);
    let after_normal_hit = nvit(&world, MOB).cur_hp;
    assert_eq!(before - after_normal_hit, 1.0);
    land_a_hit(&mut world, true);
    assert!(
        after_normal_hit - nvit(&world, MOB).cur_hp > 1.0,
        "the drain hurts on top of the hit"
    );
}

#[test]
fn a_weapon_above_the_grade_casts_nothing_on_a_critical_hit() {
    let mut world = real_items_world();
    let mut rx = player_with_expertise(&mut world, GRADE_C - 1);
    strong_mob(&mut world, &mut rx);
    put_on_new(&mut world, SWORD_WITH_CRITICAL_DRAIN);
    let before = nvit(&world, MOB).cur_hp;
    land_a_hit(&mut world, true);
    assert_eq!(before - nvit(&world, MOB).cur_hp, 1.0);
}

#[test]
fn critical_anger_costs_its_wielder_12_hp() {
    let mut world = real_items_world();
    let mut rx = player_with_expertise(&mut world, GRADE_S);
    strong_mob(&mut world, &mut rx);
    put_on_new(&mut world, SWORD_WITH_CRITICAL_ANGER);
    let before = hp_of(&world, PLAYER);
    land_a_hit(&mut world, true);
    assert_eq!(before - hp_of(&world, PLAYER), 12.0);
}

#[test]
fn a_helpful_spell_can_cast_the_helpful_weapon_skill() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, GRADE_S);
    put_on_new(&mut world, HAMMER_WITH_MENTAL_SHIELD);
    // Shield (1040) helps, Wind Strike (1177) harms.
    let shield = world.data.skill_data.get(1040, 1).unwrap().clone();
    let wind_strike = world.data.skill_data.get(1177, 1).unwrap().clone();

    let mut cast_with_roll = |spell: &Skill, roll: i32| {
        world.clear_forced_rolls();
        world.force_roll(roll);
        items::item_skills::cast_weapon_skill_on_magic(&mut world, PLAYER, PLAYER, spell);
        has_buff(&world, PLAYER, MENTAL_SHIELD)
    };
    assert!(!cast_with_roll(&wind_strike, 0), "never on a harmful spell");
    assert!(!cast_with_roll(&shield, 50), "the chance is 50 %");
    assert!(cast_with_roll(&shield, 49));
}

/// Every skill a weapon casts must exist, and be clearly helpful or harmful when
/// it goes with a spell, or it could never fire.
#[test]
fn every_weapon_proc_of_the_datapack_can_fire() {
    let items = dist::items();
    let skills = dist::skills();
    let (mut on_critical, mut on_magic, mut on_enchant) = (0, 0, 0);
    for item in items.all() {
        let Some(worn_skills) = items.worn_skills(item.item_id) else {
            continue;
        };
        if let Some((id, level)) = worn_skills.on_critical {
            on_critical += 1;
            assert!(skills.get(id, level).is_some(), "{}: {id}", item.name);
        }
        if let Some(proc) = worn_skills.on_magic {
            on_magic += 1;
            let skill = skills
                .get(proc.skill_id, proc.skill_level)
                .unwrap_or_else(|| panic!("{}", item.name));
            assert_ne!(skill.effect_point, 0, "{}: {}", item.name, skill.id);
            assert!(proc.chance_percent > 0.0 && proc.chance_percent <= 100.0);
        }
        if let Some((id, level)) = worn_skills.on_enchant_4 {
            on_enchant += 1;
            assert!(skills.get(id, level).is_some(), "{}: {id}", item.name);
        }
    }
    assert!(on_critical > 50 && on_magic > 50 && on_enchant > 70);
}

/// A passive that parses to nothing would look right in the skill list and do
/// nothing.
#[test]
fn every_passive_on_equipment_has_an_effect() {
    let items = dist::items();
    let skills = dist::skills();
    let learnable = dist::skill_trees().all_learnable_skill_ids();
    let mut without_effect = std::collections::BTreeSet::new();
    for item in items.all().filter(|i| i.is_equipable()) {
        let at_plus_4 = items
            .worn_skills(item.item_id)
            .and_then(|s| s.on_enchant_4.as_ref());
        for &(id, level) in item.item_skills.iter().chain(at_plus_4) {
            assert!(
                !learnable.contains(&id),
                "{id} can be learned, so saves must keep it"
            );
            let Some(skill) = skills.get(id, level) else {
                without_effect.insert((id, "missing"));
                continue;
            };
            if skill.operate_type == model::skill::target::OperateType::Passive
                && skill.effects.is_empty()
            {
                without_effect.insert((id, "no effect"));
            }
        }
    }
    assert!(without_effect.is_empty(), "{without_effect:?}");
}

const C_GRADE_BOOTS: i32 = 2437;
const D_GRADE_BOOTS: i32 = 1125;
const TUNIC_OF_MAGIC: i32 = 1102;

fn run_speed(world: &World) -> f64 {
    world
        .objects
        .get_component::<crate::model::components::stats::Speeds>(&PLAYER)
        .unwrap()
        .run_spd
}

/// Official C4: a weapon above the grade costs accuracy, nothing else.
#[test]
fn a_weapon_above_the_grade_costs_20_accuracy() {
    let mut accuracy_with_grade = Vec::new();
    for grade in [GRADE_C, 0] {
        let mut world = real_items_world();
        let _rx = player_with_expertise(&mut world, grade);
        let evasion_before = pcs(&world, PLAYER).evasion;
        put_on_new(&mut world, SWORD_WITH_CRITICAL_DRAIN);
        let stats = pcs(&world, PLAYER);
        assert_eq!(stats.evasion, evasion_before);
        accuracy_with_grade.push((stats.accuracy, stats.p_atk_spd));
    }
    let [
        (accuracy, attack_speed),
        (penalised_accuracy, penalised_attack_speed),
    ] = accuracy_with_grade[..]
    else {
        unreachable!()
    };
    assert_eq!(accuracy - penalised_accuracy, 20);
    assert_eq!(attack_speed, penalised_attack_speed);
}

/// Each piece of armour above the grade divides the speeds by 1.2 and costs 2
/// evasion, however many grades it is above.
#[test]
fn a_piece_of_armour_above_the_grade_slows_by_a_sixth() {
    for boots in [D_GRADE_BOOTS, C_GRADE_BOOTS] {
        let mut world = real_items_world();
        let _rx = player_with_expertise(&mut world, 0);
        let (stats_before, run_speed_before) = (pcs(&world, PLAYER), run_speed(&world));

        let worn = put_on_new(&mut world, boots);
        let stats = pcs(&world, PLAYER);
        assert!((run_speed(&world) - run_speed_before / 1.2).abs() < 0.01);
        let is_a_sixth_less =
            |now: i32, before: i32| (now - (f64::from(before) / 1.2) as i32).abs() <= 1;
        assert!(is_a_sixth_less(stats.p_atk_spd, stats_before.p_atk_spd));
        assert!(is_a_sixth_less(stats.m_atk_spd, stats_before.m_atk_spd));
        assert_eq!(stats.evasion, stats_before.evasion - 2);
        assert_eq!(stats.accuracy, stats_before.accuracy);

        click_item(&mut world, worn);
        assert_eq!(run_speed(&world), run_speed_before);
        assert_eq!(pcs(&world, PLAYER).evasion, stats_before.evasion);
    }
}

/// The speeds are divided by 2 at most and the evasion lost is 10 at most.
#[test]
fn the_penalty_for_armour_above_the_grade_has_a_limit() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, 0);
    let (evasion_before, run_speed_before) = (pcs(&world, PLAYER).evasion, run_speed(&world));
    let c_grade_armour: Vec<i32> = {
        use crate::data::item_data as slots;
        let wanted = [
            slots::SLOT_CHEST,
            slots::SLOT_LEGS,
            slots::SLOT_FEET,
            slots::SLOT_GLOVES,
            slots::SLOT_HEAD,
            slots::SLOT_NECK,
        ];
        wanted
            .iter()
            .map(|&slot| {
                dist::items()
                    .all()
                    .filter(|item| {
                        item.body_part == slot
                            && item.kind == crate::data::item_data::kinds::ItemKind::Armor
                            && item.crystal_type == crate::data::item_data::kinds::CrystalType::C
                            && item.pre_conditions.is_empty()
                    })
                    .map(|item| item.item_id)
                    .min()
                    .unwrap()
            })
            .collect()
    };
    for item_id in c_grade_armour {
        put_on_new(&mut world, item_id);
    }
    assert!((run_speed(&world) - run_speed_before / 2.0).abs() < 0.01);
    assert_eq!(evasion_before - pcs(&world, PLAYER).evasion, 10);
}

/// MEN and buffs do not raise the MP that an item gives.
#[test]
fn the_mp_of_an_item_is_added_as_it_is() {
    let mut world = real_items_world();
    let _rx = player_with_expertise(&mut world, 0);
    let item_mp = world
        .data
        .item_data
        .item_stats(TUNIC_OF_MAGIC)
        .unwrap()
        .bonuses
        .iter()
        .find(|(stat, _)| *stat == model::stats::Stat::MaxMp)
        .unwrap()
        .1;
    assert!(item_mp > 0.0);
    let max_mp = |world: &World| nvit(world, PLAYER).max_mp;
    let before = max_mp(&world);
    put_on_new(&mut world, TUNIC_OF_MAGIC);
    assert_eq!(f64::from(max_mp(&world) - before), item_mp);
}

/// C4: one target less than `ATTACK_COUNT_MAX`, which is 4 from the polearm
/// (3599) and 5 or 10 from Polearm Mastery.
#[test]
fn a_polearm_hits_3_targets_and_8_or_13_with_its_mastery() {
    const SHORT_SPEAR: i32 = 15;
    const POLEARM_MASTERY: i32 = 216;
    for (mastery_level, targets) in [(0, 3), (8, 8), (9, 13)] {
        let mut world = real_items_world();
        let mut chr = dummy_char(PLAYER, "Lancer");
        chr.level = 40;
        chr.skills = vec![(EXPERTISE, GRADE_C, 0)];
        if mastery_level > 0 {
            chr.skills.push((POLEARM_MASTERY, mastery_level, 0));
        }
        let bundle = Player::from_char(&world.data, &chr);
        let mut rx = ingame_bundle(&mut world, CID, vec![], bundle);
        put_on_new(&mut world, SHORT_SPEAR);
        for n in 0..15 {
            add_test_npc(&mut world, MOB + n, 20001, "Monster", 5, 30 + n, 0, 0);
        }
        drain(&mut rx);
        combat::do_auto_attack(&mut world, PLAYER, MOB);
        let packets = drain(&mut rx);
        let attack = packets
            .iter()
            .find(|p| p[0] == server_packets::opcodes::ATTACK)
            .expect("a swing");
        // The count of the other hits follows the main one and the position.
        let others = i16::from_le_bytes(attack[26..28].try_into().unwrap());
        assert_eq!(i32::from(others) + 1, targets, "mastery {mastery_level}");
    }
}
