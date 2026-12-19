//! Quest-window (`QuestLink`) tests, driven through Q00404 Path to a Human
//! Wizard at Parina.

use super::*;

const Q404: &str = "Q00404_PathOfTheHumanWizard";

/// A mage at Parina with Q00404 accepted (cond 1).
fn q404_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = vec![(1292, "Bead of Season", false)];
    for id in 1280..=1291 {
        items.push((id, "Q404 item", true));
    }
    add_quest_items(&mut world, &items);
    for id in [20021, 20359, 27030] {
        register_npc(&mut world, id, "Monster", 20);
    }
    add_test_npc(&mut world, NPC_OID, 30391, "Folk", 5, 100, 0, 0); // Parina
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    set_level_class(&mut world, 3001, 19, 10); // Mage
    drain_db(&mut db_rx);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest {Q404}")),
    );
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest {Q404} 30391-08.htm")),
    );
    drain(&mut rx);
    (world, rx)
}

/// `QuestLink`'s simulated-`onTalk` filter: a finished Q404 must vanish from
/// Parina's quest window rather than be listed as a grey "(Done)" button.
///
/// Parina carries two talk quests (404 and 228, whose start NPC is Bard
/// Rukal), so the window took the chooser branch and rendered the completed
/// 404 as `<fstring>40403</fstring>` — a client string that does not exist
/// (`NpcStringId` ships 40401 and 40402 only), i.e. a blank button that
/// answered `noquest.htm` when clicked. Java probes `onTalk` first and drops
/// every quest with nothing to say here, leaving the plain no-quest html.
#[test]
fn quest_window_drops_a_finished_quest_with_nothing_to_say() {
    // Other quests may list Parina too: the assertion is about Q404 alone.
    let (mut world, mut rx) = q404_world();
    {
        let quests = world
            .objects
            .get_component_mut::<model::components::social::Quests>(&3001)
            .unwrap();
        quests.0.entry(Q404.to_string()).or_default().state = model::quest::state::COMPLETED;
    }
    drain(&mut rx);

    // The bare `Quest` bypass — the "Quest" link on Parina's chat window.
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("npc_{NPC_OID}_Quest")));

    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default();
    assert!(
        !html.contains("Q00404") && !html.contains("40404"),
        "the finished Q404 contributes no button and no chooser row, got: {html}"
    );
}

/// The same probe must not *cost* the player anything. If the filter's
/// `onTalk` probe took the four trinkets and handed out the Bead, the real
/// `onTalk` that follows would find them gone. The simulated context is
/// inert, so clicking Parina's `Quest` link at cond 13 with the four trinkets
/// in hand ends the quest exactly as talking to her directly does.
#[test]
fn quest_window_probe_does_not_consume_the_turn_in_items() {
    let (mut world, mut rx) = q404_world();
    set_quest_cond(&mut world, 3001, Q404, 13);
    for id in TRINKETS_Q404 {
        inventory::add_inventory_item(&mut world, 3001, id, 1);
    }
    drain(&mut rx);

    // The bare `Quest` bypass probes every quest at Parina, then talks.
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("npc_{NPC_OID}_Quest")));

    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default();
    assert!(
        html.contains("bead of four seasons"),
        "the real talk still found the trinkets, got: {html}"
    );
    assert_eq!(item_count(&world, 3001, 1292), 1, "Bead of Season awarded");
    for id in TRINKETS_Q404 {
        assert_eq!(item_count(&world, 3001, id), 0, "trinket {id} handed in");
    }
    assert!(
        quest_of(&world, 3001, Q404).is_none(),
        "CT_0 ends 404 with a repeatable exit"
    );
}

/// Flame Earring, Wind Bangle, Water Necklace, Earth Ring.
const TRINKETS_Q404: [i32; 4] = [1282, 1285, 1288, 1291];

