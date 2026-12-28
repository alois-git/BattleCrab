//! Each NPC type opens its chat pages from its own folder of `data/html/`
//! (CT_0 `getHtmlPath`).

use super::*;

const PLAYER: i32 = 3001;

fn chat_page(npc_type: &str, npc_id: i32, page: i32) -> String {
    let (mut world, ..) = test_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    world.data.npc_data = dist::npcs_owned();
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    add_test_npc(&mut world, NPC_OID, npc_id, npc_type, 70, 10, 0, 0);
    drain(&mut rx);
    crate::game_loop::combat::target::show_chat_window(&mut world, 1, NPC_OID, page);
    drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("a chat window")
}

#[test]
fn a_trainer_shows_its_own_page_with_the_learn_skills_button() {
    assert!(chat_page("Trainer", 30846, 0).contains("SkillList"));
}

#[test]
fn an_adventurer_guildsman_shows_its_own_page() {
    assert!(chat_page("Adventurer", 31729, 0).contains("questlist"));
}
