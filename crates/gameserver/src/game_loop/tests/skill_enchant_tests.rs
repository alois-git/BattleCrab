//! Enchanting skills at a trainer: the window, the costs in SP and experience, the Secret
//! Book of Giants for the first step, the chance, and the reset after a failure.

use super::*;

use crate::data::enchant_skill_tree_data::EnchantSkillLearn;
use crate::model::components::player::LastFolkNpc;
use crate::model::components::skills::SkillEnchants;
use crate::model::skill::Skill;
use crate::model::skill::target::{OperateType, TargetType};

const CASTER: i32 = 2001;
const CID: u32 = 1;
const SKILL: i32 = 9500;
/// The skill's top (and base) level — the level every enchant step hangs off.
const BASE_LEVEL: i32 = 2;
const SP_BOOK: i32 = 6622;
/// Duelist — a 3rd-occupation class — and the class it advanced from.
const THIRD_CLASS: i32 = 88;
const PARENT_CLASS: i32 = 2;
/// A trainer id with no `-noteach` page on disk.
const TRAINER_NPC_ID: i32 = 99_001;
/// The level-76 band of `combat_test_world`'s exp table: 6.9M..7.0M.
const LEVEL_76_EXP: i64 = 6_900_000;
const START_EXP: i64 = 6_990_000;
const START_SP: i64 = 1_000_000;

fn step(level: i32, min_skill_level: i32, sp: i32, exp: i32) -> EnchantSkillLearn {
    EnchantSkillLearn {
        id: SKILL,
        level,
        name: "Test Nuke".into(),
        base_level: BASE_LEVEL,
        min_skill_level,
        sp,
        exp,
        // rate76 .. rate80: the level-76 column is the one these tests roll on.
        rate: [60, 70, 80, 90, 95],
    }
}

/// The test skill at levels 1–2, enchanted variants +1..+3 on route 1 and +1
/// on route 2, and the matching `EnchantSkillTreeData` rows.
fn install_enchant_data(world: &mut World) {
    let base = Skill {
        id: SKILL,
        level: BASE_LEVEL,
        name: "Test Nuke".into(),
        operate_type: OperateType::Active,
        target_type: TargetType::Enemy,
        reuse_delay: 10_000,
        ..Default::default()
    };
    world.data.skill_data.insert_for_test(Skill {
        level: 1,
        ..base.clone()
    });
    world.data.skill_data.insert_for_test(base.clone());
    for sub in [101, 102, 103, 141] {
        world.data.skill_data.insert_enchanted_for_test(Skill {
            sub_level: sub,
            ..base.clone()
        });
    }
    world.data.enchant_skill_tree.tree = vec![
        step(101, BASE_LEVEL, 1_000, 10_000),
        step(102, 101, 2_000, 20_000),
        step(103, 102, 3_000, 30_000),
        step(141, BASE_LEVEL, 1_500, 15_000),
    ];
}

/// A level-76 Duelist who knows the skill at its base level, holds one Secret
/// Book of Giants, and stands next to a trainer of their parent class.
fn enchanter(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let mut out = ingame_caster(world, CID, CASTER, 0, 0);
    install_enchant_data(world);
    world
        .data
        .categories
        .insert_for_test("FOURTH_CLASS_GROUP", &[THIRD_CLASS]);
    world
        .data
        .skill_trees
        .set_parent_for_test(THIRD_CLASS, PARENT_CLASS);
    world
        .data
        .skill_learn
        .insert_for_test(TRAINER_NPC_ID, &[PARENT_CLASS]);
    {
        let p = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
        p.class_id = THIRD_CLASS;
        p.level = 76;
        p.exp = START_EXP;
        p.sp = START_SP;
    }
    world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap()
        .0
        .insert(SKILL, BASE_LEVEL);
    give_item(world, CASTER, 990_101, SP_BOOK, 1);
    add_test_npc(world, NPC_OID, TRAINER_NPC_ID, "Trainer", 70, 50, 0, 0);
    world.objects.add_components(&CASTER, LastFolkNpc(NPC_OID));
    drain(&mut out);
    out
}

fn request_body(skill_id: i32, level: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(skill_id);
    w.write_i32(level);
    w.into_bytes()
}

/// Sends the real packet, so the flood protector counts too, with the success roll forced.
/// The tick moves on first, so that the protector lets every attempt through.
fn enchant(world: &mut World, level: i32, roll: i32) {
    world.tick += 10;
    world.clear_forced_rolls();
    world.force_roll(roll);
    let mut packet = PacketWriter::new();
    packet.write_i16(crate::network::client_packets::ex_opcodes::REQUEST_EX_ENCHANT_SKILL as i16);
    packet.write_bytes(&request_body(SKILL, level));
    crate::game_loop::client::dispatch::on_ex_packet(world, CID, &packet.into_bytes());
    world.clear_forced_rolls();
}

fn sub_of(world: &World) -> i32 {
    world
        .objects
        .get_component::<SkillEnchants>(&CASTER)
        .and_then(|e| e.0.get(&SKILL).copied())
        .unwrap_or(0)
}

fn book_level_of(world: &World) -> Option<i32> {
    world
        .objects
        .get_component::<SkillBook>(&CASTER)
        .and_then(|b| b.0.get(&SKILL).copied())
}

fn exp_sp(world: &World) -> (i64, i64) {
    let p = world.objects.get_component::<Player>(&CASTER).unwrap();
    (p.exp, p.sp)
}

fn books(world: &World) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&CASTER)
        .unwrap()
        .count_of(SP_BOOK)
}

/// `ExEnchantSkillList` rows: (id, next level, sp, exp).
fn enchant_list_rows(pkt: &[u8]) -> Vec<(i32, i32, i32, i64)> {
    let mut r = commons::network::PacketReader::new(&pkt[3..]);
    let count = r.read_i32().unwrap();
    (0..count)
        .map(|_| {
            (
                r.read_i32().unwrap(),
                r.read_i32().unwrap(),
                r.read_i32().unwrap(),
                r.read_i64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_enchant_window_lists_the_first_step_of_both_routes() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);

    enchant::show_enchant_skill_list_bypass(&mut world, CID, CASTER, NPC_OID);

    let pkts = drain(&mut out);
    let list = pkts
        .iter()
        .find(|p| is_ex(p, server_packets::opcodes::EX_ENCHANT_SKILL_LIST))
        .expect("ExEnchantSkillList sent");
    let mut rows = enchant_list_rows(list);
    rows.sort();
    assert_eq!(
        rows,
        vec![(SKILL, 101, 1_000, 10_000), (SKILL, 141, 1_500, 15_000)]
    );
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::ACTION_FAIL)
    );
}

#[test]
fn the_enchant_window_needs_the_third_class_transfer() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    world
        .data
        .skill_learn
        .insert_for_test(TRAINER_NPC_ID, &[PARENT_CLASS]);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .class_id = PARENT_CLASS;

    enchant::show_enchant_skill_list_bypass(&mut world, CID, CASTER, NPC_OID);

    let html: Vec<String> = drain(&mut out)
        .iter()
        .filter_map(|p| decode_any_html(p))
        .collect();
    assert_eq!(
        html,
        vec!["<html><body>You must have 3rd class change quest completed.</body></html>"]
    );
}

#[test]
fn a_trainer_who_does_not_teach_the_class_shows_the_no_teach_page() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    world
        .data
        .skill_learn
        .insert_for_test(TRAINER_NPC_ID, &[10]);

    enchant::show_enchant_skill_list_bypass(&mut world, CID, CASTER, NPC_OID);

    let pkts = drain(&mut out);
    let html: Vec<String> = pkts.iter().filter_map(|p| decode_any_html(p)).collect();
    assert_eq!(html.len(), 1);
    assert!(html[0].contains("I cannot teach you any skills."));
    assert!(
        !pkts
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::EX_ENCHANT_SKILL_LIST))
    );
}

#[test]
fn the_enchant_window_with_nothing_to_enchant_says_so() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap()
        .0
        .remove(&SKILL);

    enchant::show_enchant_skill_list_bypass(&mut world, CID, CASTER, NPC_OID);

    let pkts = drain(&mut out);
    assert!(has_sm(
        &pkts,
        server_packets::sm_ids::THERE_IS_NO_SKILL_THAT_ENABLES_ENCHANT
    ));
    assert!(has_sm(
        &pkts,
        server_packets::sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN
    ));
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_DONE)
    );
}

#[test]
fn enchant_skill_info_carries_the_costs_the_level_rate_and_the_first_step_book() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .level = 77;

    enchant::handle_request_enchant_skill_info(&mut world, CID, &request_body(SKILL, 101));

    let pkt = find_ex_opcode(&mut out, server_packets::opcodes::EX_ENCHANT_SKILL_INFO)
        .expect("ExEnchantSkillInfo sent");
    let mut r = commons::network::PacketReader::new(&pkt[3..]);
    assert_eq!(r.read_i32(), Some(SKILL));
    assert_eq!(r.read_i32(), Some(101));
    assert_eq!(r.read_i32(), Some(1_000), "sp");
    assert_eq!(r.read_i64(), Some(10_000), "exp");
    assert_eq!(r.read_i32(), Some(70), "rate77 for a level-77 character");
    assert_eq!(r.read_i32(), Some(1), "one requirement");
    assert_eq!(
        (r.read_i32(), r.read_i32(), r.read_i32(), r.read_i32()),
        (Some(4), Some(SP_BOOK), Some(1), Some(0))
    );
}

#[test]
fn enchant_skill_info_ignores_a_step_the_character_cannot_take() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);

    enchant::handle_request_enchant_skill_info(&mut world, CID, &request_body(SKILL, 102));

    assert!(find_ex_opcode(&mut out, server_packets::opcodes::EX_ENCHANT_SKILL_INFO).is_none());
}

#[test]
fn a_successful_enchant_takes_sp_xp_and_the_book_and_sets_the_sub_level() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);

    enchant(&mut world, 101, 59); // rate76 = 60: roll 59 succeeds

    assert_eq!(sub_of(&world), 101);
    assert_eq!(book_level_of(&world), Some(BASE_LEVEL));
    assert_eq!(exp_sp(&world), (START_EXP - 10_000, START_SP - 1_000));
    assert_eq!(books(&world), 0, "the first step consumes the book");
    let pkts = drain(&mut out);
    for id in [
        server_packets::sm_ids::S1_HAS_DISAPPEARED,
        server_packets::sm_ids::YOUR_EXPERIENCE_HAS_DECREASED_BY_S1,
        server_packets::sm_ids::YOUR_SP_HAS_DECREASED_BY_S1,
        server_packets::sm_ids::SKILL_ENCHANT_WAS_SUCCESSFUL_S1_HAS_BEEN_ENCHANTED,
    ] {
        assert!(has_sm(&pkts, id), "system message {id}");
    }
    // The window is refreshed with the next step of route 1 (route 2 is gone:
    // its first step needs the skill at its base level).
    let list = pkts
        .iter()
        .find(|p| is_ex(p, server_packets::opcodes::EX_ENCHANT_SKILL_LIST))
        .expect("the enchant window is refreshed");
    assert_eq!(enchant_list_rows(list), vec![(SKILL, 102, 2_000, 20_000)]);
}

#[test]
fn a_later_step_needs_no_book() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    enchant(&mut world, 101, 0);
    assert_eq!(books(&world), 0);

    enchant(&mut world, 102, 0);

    assert_eq!(sub_of(&world), 102);
    assert_eq!(
        exp_sp(&world),
        (START_EXP - 30_000, START_SP - 3_000),
        "both steps paid"
    );
}

#[test]
fn a_failed_enchant_resets_the_skill_to_its_base_level_and_takes_no_sp_or_xp() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    enchant(&mut world, 101, 0);
    enchant(&mut world, 102, 0);
    assert_eq!(sub_of(&world), 102);
    let paid = exp_sp(&world);
    drain(&mut out);

    enchant(&mut world, 103, 60); // rate76 = 60: roll 60 fails

    assert_eq!(sub_of(&world), 0, "the enchant is gone");
    assert_eq!(book_level_of(&world), Some(BASE_LEVEL));
    assert_eq!(exp_sp(&world), paid, "a failure costs no SP or XP");
    assert!(has_sm(
        &drain(&mut out),
        server_packets::sm_ids::SKILL_ENCHANT_FAILED_THE_SKILL_WILL_BE_INITIALIZED
    ));
}

#[test]
fn a_failed_first_step_still_consumes_the_book() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);

    enchant(&mut world, 101, 99);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(books(&world), 0);
    assert_eq!(exp_sp(&world), (START_EXP, START_SP));
}

#[test]
fn the_success_rate_follows_the_character_level() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    // Level 80 reads rate80 (95); keep the exp inside level 80's band.
    {
        let p = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
        p.level = 80;
        p.exp = 7_350_000;
    }

    enchant(&mut world, 101, 94);

    assert_eq!(sub_of(&world), 101, "94 < rate80");
}

#[test]
fn enchant_without_enough_sp_is_refused_before_anything_is_taken() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .sp = 999;

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(books(&world), 1);
    assert!(has_sm(
        &drain(&mut out),
        server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_ENCHANT_THAT_SKILL
    ));
}

#[test]
fn enchant_may_not_take_the_character_below_its_level() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    // 5 000 XP into level 76; the step costs 10 000.
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .exp = LEVEL_76_EXP + 5_000;

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(books(&world), 1);
    assert!(has_sm(
        &drain(&mut out),
        server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_EXPERIENCE_EXP_TO_ENCHANT_THAT_SKILL
    ));
}

#[test]
fn the_first_step_needs_the_secret_book_of_giants() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    {
        let World { objects, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&CASTER)
            .unwrap()
            .remove_item(SP_BOOK, 1);
    }

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(exp_sp(&world), (START_EXP, START_SP));
    assert!(has_sm(
        &drain(&mut out),
        server_packets::sm_ids::YOU_DO_NOT_HAVE_ALL_OF_THE_ITEMS_NEEDED_TO_ENCHANT_THAT_SKILL
    ));
}

#[test]
fn the_book_is_not_needed_when_the_config_waives_it() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    world.cfg.character.enchant_skill_sp_book_needed = false;

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 101);
    assert_eq!(books(&world), 1);
}

#[test]
fn skipping_a_step_is_refused_as_a_forged_request() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    enchant(&mut world, 101, 0);
    let paid = exp_sp(&world);
    drain(&mut out);

    enchant(&mut world, 103, 0); // +1 → +3

    assert_eq!(sub_of(&world), 101, "still +1");
    assert_eq!(exp_sp(&world), paid, "nothing was charged");
    assert!(
        drain(&mut out)
            .iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t == "You are trying to learn skill that you can't...")
    );
}

#[test]
fn a_class_below_the_third_is_refused() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .class_id = PARENT_CLASS;

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(books(&world), 1);
}

#[test]
fn a_trainer_out_of_reach_refuses_the_enchant() {
    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    add_test_npc(
        &mut world,
        NPC_OID + 1,
        TRAINER_NPC_ID,
        "Trainer",
        70,
        5_000,
        0,
        0,
    );
    world
        .objects
        .add_components(&CASTER, LastFolkNpc(NPC_OID + 1));

    enchant(&mut world, 101, 0);

    assert_eq!(sub_of(&world), 0);
    assert_eq!(books(&world), 1);
}

#[test]
fn only_a_folk_npc_can_be_the_trainer() {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = enchanter(&mut world);
    add_test_npc(&mut world, NPC_OID + 1, 99_002, "Monster", 70, 50, 0, 0);
    world
        .objects
        .add_components(&CASTER, LastFolkNpc(NPC_OID + 1));

    enchant(&mut world, 101, 0);
    enchant::show_enchant_skill_list_bypass(&mut world, CID, CASTER, NPC_OID + 1);

    assert_eq!(sub_of(&world), 0);
    assert!(drain(&mut out).is_empty());
}

/// The load path: a `character_skills` row with a sub-level rebuilds both the
/// book and the enchant map, and `SkillList` shows the enchant level.
#[test]
fn enchants_survive_the_load_path() {
    let (world, _db, _l) = cast_test_world();
    let mut chr = dummy_char(CASTER, "Enchanted");
    chr.skills = vec![(SKILL, BASE_LEVEL, 102), (1177, 1, 0)];
    let player = Player::from_char(&world.data, &chr);
    assert_eq!(player.skills.0.get(&SKILL), Some(&BASE_LEVEL));
    assert_eq!(player.skill_enchants.0.get(&SKILL), Some(&102));

    let pkt = crate::network::enter_world::skill_list(
        &player.skills,
        &player.skill_enchants,
        &model::components::skills::ClanSkills::default(),
        &model::components::skills::OptionSkills::default(),
        &world.data,
    );
    // `SkillList`: the count, then for each skill the ints passive, level and id and the
    // byte disabled.
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let count = r.read_i32().unwrap();
    let levels: std::collections::HashMap<i32, i32> = (0..count)
        .map(|_| {
            let _passive = r.read_i32().unwrap();
            let level = r.read_i32().unwrap();
            let id = r.read_i32().unwrap();
            let _disabled = r.read_u8().unwrap();
            (id, level)
        })
        .collect();
    assert_eq!(
        levels.get(&SKILL),
        Some(&102),
        "listed at the enchant level"
    );
    assert_eq!(levels.get(&1177), Some(&1));
}

/// The enchant level is part of the key of a reuse time, so the running time must move to
/// the new key. A failure that does not change the skill keeps it.
#[test]
fn enchant_rekeys_the_running_cooldown() {
    use crate::model::components::skills::Reuses;

    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    let arm_reuse = |world: &mut World| {
        let until = world.tick + 1_000;
        let mut map = std::collections::HashMap::new();
        map.insert(
            SKILL,
            model::SkillReuse {
                skill_level: BASE_LEVEL,
                until_tick: until,
                total_ms: 60_000,
            },
        );
        world.objects.add_components(&CASTER, Reuses(map));
    };
    let has_reuse = |world: &World| {
        world
            .objects
            .get_component::<Reuses>(&CASTER)
            .is_some_and(|r| r.0.contains_key(&SKILL))
    };
    world.cfg.character.enchant_skill_sp_book_needed = false;

    arm_reuse(&mut world);
    enchant(&mut world, 101, 99); // fails at +0: the skill does not move
    assert!(has_reuse(&world), "nothing moved, the cooldown stays");

    enchant(&mut world, 101, 0); // success: +0 → +1
    assert_eq!(sub_of(&world), 101);
    assert!(!has_reuse(&world), "the sub-level moved");

    arm_reuse(&mut world);
    enchant(&mut world, 102, 99); // failure: +1 → base
    assert_eq!(sub_of(&world), 0);
    assert!(!has_reuse(&world), "the reset moved the sub-level too");
}

/// With `AltGameSkillLearn`, a step that the character cannot take costs 10 million SP and
/// 100,000 experience and always fails.
#[test]
fn alt_skill_learn_lets_an_unavailable_step_through_and_it_always_fails() {
    let (mut world, _db, _l) = combat_test_world();
    world.cfg.character.alt_game_skill_learn = true;
    let mut out = enchanter(&mut world);

    enchant(&mut world, 102, 0); // +0 → +2: no such step yet
    let pkts = drain(&mut out);
    assert!(
        !pkts
            .iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t == "You are trying to learn skill that you can't..."),
        "not treated as a forged request"
    );
    assert!(has_sm(
        &pkts,
        server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_ENCHANT_THAT_SKILL
    ));

    {
        let p = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
        p.sp = 20_000_000;
        p.exp = 8_000_000;
    }
    enchant(&mut world, 102, 0);
    assert_eq!(sub_of(&world), 0);
    // The skill falls back to level 1 here, not to its level before the enchants.
    assert_eq!(book_level_of(&world), Some(1));
    assert_eq!(
        exp_sp(&world),
        (8_000_000, 20_000_000),
        "a failure costs nothing"
    );
    assert!(has_sm(
        &drain(&mut out),
        server_packets::sm_ids::SKILL_ENCHANT_FAILED_THE_SKILL_WILL_BE_INITIALIZED
    ));
}

/// `addSkill(skill, true)` swaps a passive's effects for the enchanted
/// instance's, and a failure swaps them back.
#[test]
fn enchanting_a_passive_changes_its_stats() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
    use crate::model::stats::Stat;

    let (mut world, _db, _l) = combat_test_world();
    let _out = enchanter(&mut world);
    let passive = |sub_level: i32, amount: f64| Skill {
        id: SKILL,
        level: BASE_LEVEL,
        sub_level,
        name: "Test Mastery".into(),
        operate_type: OperateType::Passive,
        effects: vec![SkillEffect::StatModifier(StatModifierEffect {
            stat: Stat::PhysicalDefence,
            amount,
            ..Default::default()
        })],
        ..Default::default()
    };
    world.data.skill_data.insert_for_test(passive(0, 10.0));
    world
        .data
        .skill_data
        .insert_enchanted_for_test(passive(101, 25.0));
    world
        .data
        .skill_data
        .insert_enchanted_for_test(passive(102, 40.0));
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(&mut world, CASTER);
    let p_def_bonus = |world: &World| {
        world
            .objects
            .get_component::<StatModifiers>(&CASTER)
            .and_then(|m| m.add.get(&Stat::PhysicalDefence).copied())
    };
    assert_eq!(p_def_bonus(&world), Some(10.0));

    enchant(&mut world, 101, 0);
    assert_eq!(p_def_bonus(&world), Some(25.0), "the +1 instance's effects");

    enchant(&mut world, 102, 99);
    assert_eq!(p_def_bonus(&world), Some(10.0), "back to the base level's");
}
