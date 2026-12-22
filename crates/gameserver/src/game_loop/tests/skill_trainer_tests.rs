//! CT_0's class-skill trainer: the `SkillList` bypass (`Folk.showSkillList`),
//! the trainer gate of `RequestAcquireSkill(Info)`, and `AltGameSkillLearn`
//! (other classes' skills at a higher SP cost, the class picker).

use super::*;

use crate::game_loop::skills::handle_request_acquire_skill_info;
use crate::model::components::player::LastFolkNpc;
use crate::model::components::skills::LearningClass;

const PLAYER: i32 = 3001;
const CID: u32 = 1;
/// `dummy_char`'s class: FIGHTER, the human fighter root.
const FIGHTER: i32 = 0;
/// MAGE (a mystic root) and ELVEN_FIGHTER (another fighter root).
const MAGE: i32 = 10;
const ELVEN_FIGHTER: i32 = 18;
const FIGHTER_SKILL: i32 = 1001;
const MAGE_SKILL: i32 = 1002;
const ELF_SKILL: i32 = 1003;
const SKILL_SP: i64 = 100;

/// A level-1 FIGHTER with 1 000 SP beside a trainer of FIGHTER, MAGE and
/// ELVEN_FIGHTER, each tree holding one level-1 skill for 100 SP.
fn trainee(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let mut rx = ingame_player(world, CID, PLAYER, 0, 0, 0);
    trainer_beside(world, PLAYER);
    world
        .data
        .skill_learn
        .insert_for_test(99_002, &[FIGHTER, MAGE, ELVEN_FIGHTER]);
    for (class_id, skill_id) in [
        (FIGHTER, FIGHTER_SKILL),
        (MAGE, MAGE_SKILL),
        (ELVEN_FIGHTER, ELF_SKILL),
    ] {
        world
            .data
            .skill_trees
            .insert_for_test(class_id, skill_learn(skill_id, 1, "Test", 1, SKILL_SP));
        world.data.skill_data.insert_for_test(model::skill::Skill {
            id: skill_id,
            level: 1,
            ..Default::default()
        });
    }
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .sp = 1_000;
    drain(&mut rx);
    rx
}

fn skill_list_bypass(world: &mut World, command: &str) {
    handle_request_bypass_to_server(
        world,
        CID,
        &bypass_body(&format!("npc_{NPC_OID}_{command}")),
    );
}

/// `AcquireSkillList` rows: (id, next level, max level, sp).
fn acquire_list_rows(pkts: &[Vec<u8>]) -> Option<Vec<(i32, i32, i32, i32)>> {
    let pkt = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_LIST)?;
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let _skill_type = r.read_i32().unwrap();
    let count = r.read_i32().unwrap();
    Some(
        (0..count)
            .map(|_| {
                let row = (
                    r.read_i32().unwrap(),
                    r.read_i32().unwrap(),
                    r.read_i32().unwrap(),
                    r.read_i32().unwrap(),
                );
                let _requirements = r.read_i32().unwrap();
                row
            })
            .collect(),
    )
}

fn html_text(pkts: &[Vec<u8>]) -> Option<String> {
    let pkt = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE)?;
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let _object_id = r.read_i32().unwrap();
    r.read_string()
}

fn learn(world: &mut World, skill_id: i32) {
    handle_request_acquire_skill(
        world,
        CID,
        &acquire_skill_body(skill_id, 1, cp::combat::RequestAcquireSkill::CLASS),
    );
}

fn knows(world: &World, skill_id: i32) -> bool {
    world
        .objects
        .get_component::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .contains_key(&skill_id)
}

fn sp(world: &World) -> i64 {
    world.objects.get_component::<Player>(&PLAYER).unwrap().sp
}

#[test]
fn the_learn_skills_button_lists_the_own_class_skills() {
    let mut world = test_world().0;
    let mut rx = trainee(&mut world);
    skill_list_bypass(&mut world, "SkillList");
    assert_eq!(
        acquire_list_rows(&drain(&mut rx)),
        Some(vec![(FIGHTER_SKILL, 1, 1, SKILL_SP as i32)])
    );
    assert_eq!(
        world
            .objects
            .get_component::<LearningClass>(&PLAYER)
            .map(|c| c.0),
        Some(FIGHTER)
    );
}

#[test]
fn a_trainer_of_other_classes_shows_the_no_teach_page() {
    let mut world = test_world().0;
    let mut rx = trainee(&mut world);
    world.data.skill_learn.insert_for_test(99_002, &[MAGE]);
    skill_list_bypass(&mut world, "SkillList");
    let pkts = drain(&mut rx);
    assert_eq!(acquire_list_rows(&pkts), None);
    assert!(
        html_text(&pkts).is_some_and(|h| h.contains("I cannot teach you any skills.")),
        "the stock no-teach page"
    );
}

#[test]
fn nothing_left_to_learn_names_the_next_level() {
    let mut world = test_world().0;
    let mut rx = trainee(&mut world);
    world
        .data
        .skill_trees
        .insert_for_test(FIGHTER, skill_learn(FIGHTER_SKILL, 2, "Test", 20, SKILL_SP));
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(FIGHTER_SKILL, 1);
    skill_list_bypass(&mut world, "SkillList");
    let pkts = drain(&mut rx);
    assert_eq!(acquire_list_rows(&pkts), None);
    let sm = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE)
        .and_then(|p| decode_sm(p))
        .expect("a system message");
    assert_eq!(
        sm.0 as i16,
        server_packets::sm_ids::YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1
    );
}

#[test]
fn a_learn_needs_the_trainer_within_reach() {
    let mut world = test_world().0;
    let _rx = trainee(&mut world);
    world.objects.remove_component::<LastFolkNpc>(&PLAYER);
    learn(&mut world, FIGHTER_SKILL);
    assert!(!knows(&world, FIGHTER_SKILL));

    world.objects.add_components(&PLAYER, LastFolkNpc(NPC_OID));
    world
        .objects
        .get_component_mut::<Position>(&NPC_OID)
        .unwrap()
        .x = 5_000;
    learn(&mut world, FIGHTER_SKILL);
    assert!(!knows(&world, FIGHTER_SKILL), "trainer out of reach");
}

#[test]
fn a_learn_says_what_was_earned_and_refreshes_the_trainer_window() {
    let mut world = test_world().0;
    let mut rx = trainee(&mut world);
    learn(&mut world, FIGHTER_SKILL);
    assert!(knows(&world, FIGHTER_SKILL));
    assert_eq!(sp(&world), 900);
    let pkts = drain(&mut rx);
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_HAVE_EARNED_S1_2)
    );
    // Nothing left in the FIGHTER tree: Java's "no other skills" refresh.
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN)
    );
}

/// CT_0 has no previous-level check: a level of the tree whose `getLevel` the
/// player has reached is learned straight away.
#[test]
fn a_level_can_be_learned_without_the_one_before() {
    let mut world = test_world().0;
    let _rx = trainee(&mut world);
    world
        .data
        .skill_trees
        .insert_for_test(FIGHTER, skill_learn(FIGHTER_SKILL, 2, "Test", 1, SKILL_SP));
    world.data.skill_data.insert_for_test(model::skill::Skill {
        id: FIGHTER_SKILL,
        level: 2,
        ..Default::default()
    });
    handle_request_acquire_skill(
        &mut world,
        CID,
        &acquire_skill_body(FIGHTER_SKILL, 2, cp::combat::RequestAcquireSkill::CLASS),
    );
    assert_eq!(
        world
            .objects
            .get_component::<SkillBook>(&PLAYER)
            .unwrap()
            .0
            .get(&FIGHTER_SKILL),
        Some(&2)
    );
}

#[test]
fn without_alt_learning_another_class_list_is_the_own_class() {
    let mut world = test_world().0;
    let mut rx = trainee(&mut world);
    skill_list_bypass(&mut world, &format!("SkillList {MAGE}"));
    assert_eq!(
        acquire_list_rows(&drain(&mut rx)),
        Some(vec![(FIGHTER_SKILL, 1, 1, SKILL_SP as i32)])
    );
    learn(&mut world, MAGE_SKILL);
    assert!(!knows(&world, MAGE_SKILL));
}

#[test]
fn alt_learning_teaches_another_class_at_a_higher_sp_cost() {
    let mut world = test_world().0;
    world.cfg.character.alt_game_skill_learn = true;
    let mut rx = trainee(&mut world);

    // Fighter learning mystic skills: three times the SP.
    skill_list_bypass(&mut world, &format!("SkillList {MAGE}"));
    assert_eq!(
        acquire_list_rows(&drain(&mut rx)),
        Some(vec![(MAGE_SKILL, 1, 1, 300)])
    );
    handle_request_acquire_skill_info(
        &mut world,
        CID,
        &acquire_skill_body(MAGE_SKILL, 1, cp::combat::RequestAcquireSkill::CLASS),
    );
    let info = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_INFO)
        .expect("AcquireSkillInfo");
    assert_eq!(
        i32::from_le_bytes(info[9..13].try_into().unwrap()),
        300,
        "sp"
    );
    learn(&mut world, MAGE_SKILL);
    assert!(knows(&world, MAGE_SKILL));
    assert_eq!(sp(&world), 700);

    // Another fighter class: twice the SP.
    skill_list_bypass(&mut world, &format!("SkillList {ELVEN_FIGHTER}"));
    learn(&mut world, ELF_SKILL);
    assert!(knows(&world, ELF_SKILL));
    assert_eq!(sp(&world), 500);

    // The own class: the tree's cost.
    skill_list_bypass(&mut world, "SkillList 0");
    learn(&mut world, FIGHTER_SKILL);
    assert_eq!(sp(&world), 400);
}

#[test]
fn skill_info_needs_a_trainer_of_the_learning_class() {
    let mut world = test_world().0;
    world.cfg.character.alt_game_skill_learn = true;
    let mut rx = trainee(&mut world);
    skill_list_bypass(&mut world, &format!("SkillList {MAGE}"));
    world.data.skill_learn.insert_for_test(99_002, &[FIGHTER]);
    drain(&mut rx);
    handle_request_acquire_skill_info(
        &mut world,
        CID,
        &acquire_skill_body(MAGE_SKILL, 1, cp::combat::RequestAcquireSkill::CLASS),
    );
    assert!(
        !drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_INFO)
    );
}

#[test]
fn alt_learning_without_a_class_opens_the_class_picker() {
    let mut world = test_world().0;
    world.cfg.character.alt_game_skill_learn = true;
    let mut rx = trainee(&mut world);
    world.data.skill_learn.insert_for_test(99_002, &[MAGE]);
    skill_list_bypass(&mut world, "SkillList");
    let html = html_text(&drain(&mut rx)).expect("the picker");
    assert!(
        html.contains("But the hardest of all to learn are the  mageskills!"),
        "a trainer of none of the player's classes warns about the cost: {html}"
    );
    assert!(
        html.contains(&format!(
            "<a action=\"bypass -h npc_{NPC_OID}_SkillList {MAGE}\">Learn MAGE's class Skills</a>"
        )),
        "{html}"
    );
}
