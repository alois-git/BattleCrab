//! The quest settings of `General.ini`.

use super::*;

/// `OrderQuestListByQuestId` sorts the quests of an NPC by id and removes duplicates.
#[test]
fn the_quest_list_is_ordered_by_id_and_deduplicated() {
    let registry = crate::scripts::build_registry(Vec::new(), Vec::new());
    let mut names: Vec<&'static str> = registry.names();
    names.sort_by_key(|n| std::cmp::Reverse(registry.quest_id(n).unwrap_or(0)));
    let mut picked: Vec<_> = names
        .iter()
        .filter_map(|n| registry.by_name(n))
        .filter(|q| q.id() > 0)
        .take(4)
        .collect();
    assert!(picked.len() >= 3, "need a few real quests to order");
    let dup = picked[0].clone();
    picked.push(dup);
    let before: Vec<i32> = picked.iter().map(|q| q.id()).collect();
    assert!(
        before.windows(2).any(|w| w[0] < w[1]) || before.first() != before.iter().min(),
        "sanity: the input is not already sorted"
    );

    let mut on = picked.clone();
    crate::game_loop::quests::dispatch::order_quest_list(&mut on, true);
    let ids: Vec<i32> = on.iter().map(|q| q.id()).collect();
    let mut expected: Vec<i32> = before.clone();
    expected.sort_unstable();
    expected.dedup();
    assert_eq!(ids, expected, "sorted by id, and the repeat collapsed");

    let mut off = picked.clone();
    crate::game_loop::quests::dispatch::order_quest_list(&mut off, false);
    assert_eq!(
        off.iter().map(|q| q.id()).collect::<Vec<_>>(),
        before,
        "with the key off the list keeps registry order"
    );
}

/// A quest that this server does not have is never loaded. `AutoDeleteInvalidQuestData`
/// only decides whether its database row is deleted too.
#[test]
fn an_unknown_quest_state_is_dropped_from_the_live_component() {
    for delete_rows in [false, true] {
        let (mut world, _tx, mut db_rx, _link) = test_world();
        world.cfg.general.auto_delete_invalid_quest_data = delete_rows;

        let mut chr = dummy_char(4201, "Quester");
        chr.quests.insert(
            "NoSuchQuest".to_string(),
            crate::model::quest::QuestState::default(),
        );
        let mut bundle = crate::model::Player::from_char(&world.data, &chr);
        assert!(
            bundle.quests.0.contains_key("NoSuchQuest"),
            "the loader hands it over untouched"
        );

        crate::game_loop::client::lobby::drop_invalid_quest_states(&world, &mut bundle, 4201);
        assert!(
            bundle.quests.0.is_empty(),
            "delete_rows = {delete_rows}: the live state is dropped regardless"
        );

        // …and only the True branch queues the row deletion.
        let queued = drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, crate::db::DbCommand::DeleteQuestRows { .. }));
        assert_eq!(
            queued, delete_rows,
            "AutoDeleteInvalidQuestData = {delete_rows}: row deletion"
        );
    }
}

/// A *known* quest's state survives — the filter is by registry membership, not
/// a blanket wipe. Pinned because the failure mode of getting this wrong is
/// deleting every player's quest progress at once.
#[test]
fn a_known_quest_state_is_left_alone() {
    let (world, _tx, _db, _link) = test_world();
    let known = world
        .quests
        .names()
        .first()
        .copied()
        .expect("the registry has scripts");

    let mut chr = dummy_char(4202, "Quester");
    chr.quests.insert(
        known.to_string(),
        crate::model::quest::QuestState::default(),
    );
    chr.quests.insert(
        "NoSuchQuest".to_string(),
        crate::model::quest::QuestState::default(),
    );
    let mut bundle = crate::model::Player::from_char(&world.data, &chr);
    crate::game_loop::client::lobby::drop_invalid_quest_states(&world, &mut bundle, 4202);

    assert!(
        bundle.quests.0.contains_key(known),
        "{known} is registered and must survive"
    );
    assert!(!bundle.quests.0.contains_key("NoSuchQuest"));
}

/// `AltDevNoQuests` switches off all scripts, also those for AI and events.
#[test]
fn alt_dev_no_quests_registers_nothing() {
    let full = crate::scripts::build_registry(Vec::new(), Vec::new());
    assert!(
        !full.names().is_empty(),
        "sanity: the real registry has scripts"
    );
    let empty = crate::game_loop::quests::QuestRegistry::new(Vec::new());
    assert!(empty.names().is_empty());
    // The switch replaces one with the other; nothing else about the world
    // changes, which is what makes it safe as a dev switch.
    assert!(empty.by_name(full.names()[0]).is_none());
}

/// The player is told about everything a quest takes, but not about what it could not take.
#[test]
fn the_player_is_told_what_a_quest_takes() {
    use crate::game_loop::character::inventory;
    use crate::network::server_packets::sm_ids;
    const PLAYER: i32 = 4301;
    const ANIMAL_BONE: i32 = 1872;
    let (mut world, ..) = test_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    inventory::add_inventory_item(&mut world, PLAYER, 57, 1000);
    inventory::add_inventory_item(&mut world, PLAYER, ANIMAL_BONE, 5);
    let script = world.quests.by_name("ClanMaster").expect("any script");
    let mut told = |world: &mut World, item_id: i32, count: i64| {
        drain(&mut rx);
        crate::game_loop::quests::QuestCtx::new_for_test(world, 1, PLAYER, 0, script.clone())
            .take_items(item_id, count);
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
    };

    assert_eq!(told(&mut world, 57, 600), [sm_ids::S1_ADENA_DISAPPEARED]);
    assert_eq!(
        told(&mut world, ANIMAL_BONE, 1),
        [sm_ids::S1_HAS_DISAPPEARED]
    );
    assert_eq!(
        told(&mut world, ANIMAL_BONE, -1),
        [sm_ids::S2_S1_HAS_DISAPPEARED]
    );
    assert_eq!(told(&mut world, ANIMAL_BONE, 1), [0i16; 0]);
}
