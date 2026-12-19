//! Quest-window (`QuestLink`) tests. They use the Q00404 fixture, so they stay
//! ignored until Q00404 is re-ported from CT_0.

use super::*;

const Q404: &str = "Q00404_PathOfTheHumanWizard";

/// A mage at Parina with Q00404 accepted.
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
        &bypass_body(&format!("npc_{NPC_OID}_Quest {Q404} ACCEPT")),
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
#[ignore = "pure-interlude: Classic Q00404 deleted; re-enable with the CT_0 re-port of Q00404"]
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

/// The same probe must not *cost* the player anything. Java leaves
/// `AbstractScript.takeItems`/`giveItems` unguarded under simulation, so the
/// filter's `onTalk` probe strips all four trinkets and hands out the Bead
/// while the swallowed `exitQuest` leaves the quest started — and the real
/// `onTalk` that follows then finds an empty inventory and answers "go
/// collect them" (30391-05). The simulated context here is inert, so
/// clicking Parina's `Quest` link with the four trinkets in hand completes
/// the quest exactly as talking to her directly does.
#[test]
#[ignore = "pure-interlude: Classic Q00404 deleted; re-enable with the CT_0 re-port of Q00404"]
fn quest_window_probe_does_not_consume_the_turn_in_items() {
    let (mut world, mut rx) = q404_world();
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
        !html.contains("30391-05"),
        "the probe did not eat the trinkets, got: {html}"
    );
    assert_eq!(item_count(&world, 3001, 1292), 1, "Bead of Season awarded");
    for id in TRINKETS_Q404 {
        assert_eq!(item_count(&world, 3001, id), 0, "trinket {id} handed in");
    }
    let state = world
        .objects
        .get_component::<model::components::social::Quests>(&3001)
        .and_then(|q| q.0.get(Q404).map(|qs| qs.state));
    assert_eq!(
        state,
        Some(model::quest::state::COMPLETED),
        "quest finished"
    );
}

/// Flame Earring, Wind Bangle, Water Necklace, Earth Ring.
const TRINKETS_Q404: [i32; 4] = [1282, 1285, 1288, 1291];

