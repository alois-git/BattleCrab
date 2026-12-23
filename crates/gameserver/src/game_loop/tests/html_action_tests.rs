//! The server accepts a bypass or link only from a page it sent (CT_0
//! `validateHtmlAction`), and only while the object that showed the page is
//! within interaction range.

use super::*;
use crate::game_loop::helpers::send_npc_html;

const PLAYER: i32 = 3001;
const NPC: i32 = 9001;
const SUPPORT_MAGIC_PAGE: &str = "default/SupportMagic.htm";
const BLESSING_PAGE: &str = "default/BlessingOfProtection.htm";

fn world_with_npc() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC, 30001, "Folk", 70, 50, 0, 0);
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    drain(&mut rx);
    (world, rx)
}

fn page_with(action: &str) -> String {
    format!("<html><body><a action=\"{action}\">go</a></body></html>")
}

fn bypass(world: &mut World, command: &str) {
    handle_request_bypass_to_server(world, 1, &bypass_body(command));
}

fn served_page(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Option<String> {
    drain(rx).iter().rev().find_map(|p| decode_npc_html(p))
}

#[test]
fn only_a_bypass_on_the_open_page_is_accepted() {
    let (mut world, mut rx) = world_with_npc();
    send_npc_html(
        &world,
        1,
        NPC,
        &page_with(&format!("bypass -h npc_{NPC}_Link {SUPPORT_MAGIC_PAGE}")),
    );
    drain(&mut rx);

    bypass(&mut world, &format!("npc_{NPC}_Link {BLESSING_PAGE}"));
    assert_eq!(served_page(&mut rx), None, "a link the page does not carry");

    bypass(&mut world, &format!("npc_{NPC}_Link {SUPPORT_MAGIC_PAGE}"));
    assert!(served_page(&mut rx).is_some(), "the link on the page");

    send_npc_html(
        &world,
        1,
        NPC,
        &page_with(&format!("bypass -h npc_{NPC}_Chat 1")),
    );
    drain(&mut rx);
    bypass(&mut world, &format!("npc_{NPC}_Link {SUPPORT_MAGIC_PAGE}"));
    assert_eq!(
        served_page(&mut rx),
        None,
        "a link of the page the new one replaced"
    );
}

#[test]
fn a_bypass_with_a_typed_value_matches_by_its_prefix() {
    let (mut world, mut rx) = world_with_npc();
    send_npc_html(
        &world,
        1,
        NPC,
        &page_with(&format!("bypass -h npc_{NPC}_Link $page")),
    );
    drain(&mut rx);

    bypass(&mut world, &format!("npc_{NPC}_Link {SUPPORT_MAGIC_PAGE}"));
    assert!(served_page(&mut rx).is_some());
    bypass(&mut world, &format!("npc_{NPC}_Chat 1"));
    assert_eq!(
        served_page(&mut rx),
        None,
        "another command is not covered by the prefix"
    );
}

/// The bare `Link` route checks no range itself; the page's origin does.
#[test]
fn a_bypass_is_refused_once_the_page_origin_is_out_of_range() {
    let (mut world, mut rx) = world_with_npc();
    send_npc_html(
        &world,
        1,
        NPC,
        &page_with(&format!("bypass -h Link {SUPPORT_MAGIC_PAGE}")),
    );
    drain(&mut rx);

    crate::game_loop::space::position::set_position(&mut world, PLAYER, (2000, 0, 0));
    bypass(&mut world, &format!("Link {SUPPORT_MAGIC_PAGE}"));
    assert_eq!(served_page(&mut rx), None, "the NPC is out of range");

    crate::game_loop::space::position::set_position(&mut world, PLAYER, (0, 0, 0));
    bypass(&mut world, &format!("Link {SUPPORT_MAGIC_PAGE}"));
    assert!(served_page(&mut rx).is_some(), "back in range");
}

#[test]
fn a_bypass_the_client_sends_without_a_page_skips_validation() {
    let (mut world, mut rx) = world_with_npc();
    bypass(&mut world, "_bbshome");
    assert!(
        !drain(&mut rx).is_empty(),
        "the community board answers without a page offering it"
    );
}

#[test]
fn only_an_html_link_on_the_open_page_is_served() {
    let (mut world, mut rx) = world_with_npc();
    send_npc_html(
        &world,
        1,
        NPC,
        &page_with(&format!("link {SUPPORT_MAGIC_PAGE}")),
    );
    drain(&mut rx);

    crate::game_loop::client::bypass::handle_request_link_html(
        &mut world,
        1,
        &bypass_body(BLESSING_PAGE),
    );
    assert_eq!(served_page(&mut rx), None, "a link the page does not carry");

    crate::game_loop::client::bypass::handle_request_link_html(
        &mut world,
        1,
        &bypass_body(SUPPORT_MAGIC_PAGE),
    );
    assert!(served_page(&mut rx).is_some(), "the link on the page");
}

/// The tutorial window used to run `Quest <Name> <event>` for any quest, with
/// no NPC and from anywhere: Q362's reward could be collected remotely.
#[test]
fn a_tutorial_quest_command_runs_nothing() {
    const Q: &str = "Q00362_BardsMandolin";
    let (mut world, mut rx) = world_with_npc();
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    let state = quests.0.entry(Q.to_string()).or_default();
    state.state = model::quest::state::STARTED;
    state
        .vars
        .insert(model::quest::COND_VAR.to_string(), "5".to_string());
    let adena_before = inv_count(&world, crate::data::item_data::ADENA_ID);

    crate::game_loop::quests::handle_tutorial_bypass(
        &mut world,
        1,
        &format!("Quest {Q} 30957-7.htm"),
    );

    assert_eq!(
        quest_cond(&world, PLAYER, Q),
        Some(5),
        "the quest is not finished"
    );
    assert_eq!(
        inv_count(&world, crate::data::item_data::ADENA_ID),
        adena_before,
        "no reward"
    );
    assert_eq!(served_page(&mut rx), None);
}
