//! The buffs of the Newbie Helpers (aCis `newbieBuffs.xml`).

use super::*;
use crate::game_loop::npc::support_magic::support_magic;

const PLAYER: i32 = 3001;
const NPC: i32 = 9001;
const HUMAN_FIGHTER: i32 = 0;
const GLADIATOR: i32 = 2;
const HUMAN_MYSTIC: i32 = 10;
const ORC_MYSTIC: i32 = 49;

const WIND_WALK: i32 = 4322;
const SHIELD: i32 = 4323;
const HASTE: i32 = 4327;
const EMPOWER: i32 = 4331;

/// The buffs and the page that a player gets from the Newbie Helper.
fn ask_for_support_magic(class_id: i32, level: i32) -> (Vec<i32>, Option<String>) {
    let (mut world, _db_rx, _link_rx) = quest_test_world();
    world.data.skill_data = dist::skills_owned();
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    add_test_npc(&mut world, NPC, 30598, "Folk", 70, 50, 0, 0);
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.class_id = class_id;
    player.level = level;
    drain(&mut rx);
    support_magic(&mut world, 1, PLAYER, NPC);
    let page = drain(&mut rx)
        .iter()
        .rev()
        .find_map(|packet| decode_npc_html(packet));
    (live_buffs(&world, PLAYER), page)
}

#[test]
fn each_buff_has_its_own_levels() {
    let buffs_at = |level| ask_for_support_magic(HUMAN_FIGHTER, level).0;
    assert_eq!(buffs_at(8), [WIND_WALK]);
    assert_eq!(buffs_at(11), [WIND_WALK, SHIELD]);
    assert!(buffs_at(15).contains(&HASTE));
    assert!(!buffs_at(20).contains(&HASTE));
    assert_eq!(buffs_at(24), [WIND_WALK]);
}

#[test]
fn orc_mystics_get_the_fighter_buffs() {
    let (human_buffs, _) = ask_for_support_magic(HUMAN_MYSTIC, 15);
    let (orc_buffs, _) = ask_for_support_magic(ORC_MYSTIC, 15);
    assert!(human_buffs.contains(&EMPOWER) && !human_buffs.contains(&HASTE));
    assert!(orc_buffs.contains(&HASTE) && !orc_buffs.contains(&EMPOWER));
}

#[test]
fn others_get_a_page_that_says_why_not() {
    for (class_id, level, reason) in [
        (HUMAN_FIGHTER, 7, "reach level 8"),
        (HUMAN_FIGHTER, 26, "level 25 or below"),
        (GLADIATOR, 20, "level 25 or below"),
    ] {
        let (buffs, page) = ask_for_support_magic(class_id, level);
        assert!(buffs.is_empty(), "class {class_id}, level {level}");
        assert!(page.expect("a page").contains(reason));
    }
}
