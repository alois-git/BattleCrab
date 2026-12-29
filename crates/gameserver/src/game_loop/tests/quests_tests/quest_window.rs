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
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest {Q404}"));
    bypass_from_open_page(
        &mut world,
        1,
        &format!("npc_{NPC_OID}_Quest {Q404} 30391-08.htm"),
    );
    drain(&mut rx);
    (world, rx)
}

/// Parina belongs to quests 404 and 228. A finished quest 404 must not show up in her
/// window, because the client has no text for it and its button would lead nowhere.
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

    // The "Quest" link on Parina's chat window.
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest"));

    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default();
    assert!(
        !html.contains("Q00404") && !html.contains("40404"),
        "the finished Q404 contributes no button and no chooser row, got: {html}"
    );
}

/// Opening the quest window must not take the four items. The real talk that follows still
/// needs them.
#[test]
fn quest_window_probe_does_not_consume_the_turn_in_items() {
    let (mut world, mut rx) = q404_world();
    set_quest_cond(&mut world, 3001, Q404, 13);
    for id in TRINKETS_Q404 {
        inventory::add_inventory_item(&mut world, 3001, id, 1);
    }
    drain(&mut rx);

    // The bare `Quest` bypass probes every quest at Parina, then talks.
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest"));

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
        "ends 404 with a repeatable exit"
    );
}

/// Flame Earring, Wind Bangle, Water Necklace, Earth Ring.
const TRINKETS_Q404: [i32; 4] = [1282, 1285, 1288, 1291];
