//! CT_0 quest batch 1 tests (part c): Q032–Q036, Q038, Q039, Q042–Q053.

use super::*;

/// Give the test player `count` of `item_id`.
fn give(world: &mut World, item_id: i32, count: i64) {
    inventory::add_inventory_item(world, PLAYER, item_id, count).unwrap();
}

/// Kill one fresh `npc_id` for the test player without arming any roll.
fn kill_plain(world: &mut World, mob_oid: i32, npc_id: i32) {
    add_test_npc(world, mob_oid, npc_id, "Monster", 40, 30, 0, 0);
    npc::npc_do_die(world, mob_oid, PLAYER);
}

// ---------------------------------------------------------------------------
// Q00032 An Obvious Lie
// ---------------------------------------------------------------------------

#[test]
fn q00032_full_chain_to_the_rabbit_ears() {
    const Q: &str = "Q00032_AnObviousLie";
    let (mut world, mut rx) = world_with_player(45);
    add_quest_items(
        &mut world,
        &[
            (7165, "Map", true),
            (7166, "Medicinal Herb", true),
            (1866, "Suede", false),
            (1868, "Thread", false),
            (3031, "Spirit Ore", false),
            (6843, "Cat Ears", false),
            (7680, "Racoon Ears", false),
            (7683, "Rabbit Ears", false),
        ],
    );
    let (maximilian, gentler, miki) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, maximilian, 30120, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, gentler, 30094, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, miki, 31706, "Folk", 5, 70, 0, 0);

    assert_eq!(
        talk(&mut world, &mut rx, maximilian, Q),
        Some(page(Q, "30120-0.htm", maximilian))
    );
    event(&mut world, &mut rx, Q, "30120-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, maximilian, Q),
        Some(page(Q, "30120-2.htm", maximilian))
    );

    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-0.htm", gentler))
    );
    event(&mut world, &mut rx, Q, "30094-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7165), 1);

    assert_eq!(
        talk(&mut world, &mut rx, miki, Q),
        Some(page(Q, "31706-0.htm", miki))
    );
    event(&mut world, &mut rx, Q, "31706-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7165), 0);

    // Alligators: giveItemRandomly(…, 1, 20, 1, true) → the 20th herb → cond 4.
    give(&mut world, 7166, 18);
    kill_mob(&mut world, NPC_OID + 10, 20135, 40, 999_999);
    assert_eq!(item_count(&world, PLAYER, 7166), 19);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    kill_mob(&mut world, NPC_OID + 11, 20135, 40, 0);
    assert_eq!(item_count(&world, PLAYER, 7166), 20);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));

    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-3.htm", gentler))
    );
    event(&mut world, &mut rx, Q, "30094-4.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));
    assert_eq!(item_count(&world, PLAYER, 7166), 0);

    // Not enough spirit ore → 30094-5 and no progress.
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-5.htm", gentler))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30094-7.htm"),
        Some(page(Q, "30094-5.htm", gentler))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));
    give(&mut world, 3031, 500);
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-6.htm", gentler))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30094-7.htm"),
        Some(page(Q, "30094-7.htm", gentler))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    assert_eq!(item_count(&world, PLAYER, 3031), 0);

    assert_eq!(
        talk(&mut world, &mut rx, miki, Q),
        Some(page(Q, "31706-3.htm", miki))
    );
    event(&mut world, &mut rx, Q, "31706-4.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(7));
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-9.htm", gentler))
    );
    event(&mut world, &mut rx, Q, "30094-10.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(8));

    // The ears need 1000 thread + 500 suede.
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-11.htm", gentler))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "cat"),
        Some(page(Q, "30094-11.htm", gentler))
    );
    assert_eq!(item_count(&world, PLAYER, 6843), 0);
    give(&mut world, 1868, 1000);
    give(&mut world, 1866, 500);
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-12.htm", gentler))
    );
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q} rabbit"));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q, "30094-14.htm", gentler)));
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_finish".to_string()));
    assert_eq!(item_count(&world, PLAYER, 7683), 1, "rabbit ears");
    assert_eq!(item_count(&world, PLAYER, 1868), 0);
    assert_eq!(item_count(&world, PLAYER, 1866), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00032_level_gate_and_party_herb_credit() {
    const Q: &str = "Q00032_AnObviousLie";
    let (mut world, mut rx) = world_with_player(44);
    add_quest_items(&mut world, &[(7166, "Medicinal Herb", true)]);
    add_test_npc(&mut world, NPC_OID, 30120, "Folk", 5, 50, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30120-0a.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q, "30120-1.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );

    // getRandomPartyMemberState(killer, 3, 3, npc): the member at cond 3 is
    // the only candidate (one pick roll), then the herb (always).
    let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
    make_party(&mut world, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut world, 3002, Q, 3);
    add_test_npc(&mut world, NPC_OID + 10, 20135, "Monster", 40, 30, 0, 0);
    world.force_rolls([0, 500_000]);
    npc::npc_do_die(&mut world, NPC_OID + 10, PLAYER);
    assert_eq!(item_count(&world, 3002, 7166), 1, "member credited");
    assert_eq!(item_count(&world, PLAYER, 7166), 0);
}

// ---------------------------------------------------------------------------
// Q00033 Make a Pair of Dress Shoes
// ---------------------------------------------------------------------------

#[test]
fn q00033_gates_on_formal_wear_cond_7() {
    const Q: &str = "Q00033_MakeAPairOfDressShoes";
    let (mut world, mut rx) = world_with_player(59);
    add_test_npc(&mut world, NPC_OID, 30838, "Folk", 5, 50, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30838-0b.htm", NPC_OID))
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 60;
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30838-0a.htm", NPC_OID))
    );
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 6);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30838-0a.htm", NPC_OID))
    );
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 7);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30838-0.htm", NPC_OID))
    );
}

#[test]
fn q00033_full_chain_to_the_dress_shoes_box() {
    const Q: &str = "Q00033_MakeAPairOfDressShoes";
    let (mut world, mut rx) = world_with_player(60);
    add_quest_items(
        &mut world,
        &[
            (1882, "Leather", false),
            (1868, "Thread", false),
            (7113, "Dress Shoes Box", true),
        ],
    );
    let (woodley, ian, leikar) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, woodley, 30838, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, ian, 30164, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, leikar, 31520, "Folk", 5, 70, 0, 0);
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 7);

    talk(&mut world, &mut rx, woodley, Q);
    event(&mut world, &mut rx, Q, "30838-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, woodley, Q),
        Some(page(Q, "30838-1.htm", woodley))
    );

    assert_eq!(
        talk(&mut world, &mut rx, leikar, Q),
        Some(page(Q, "31520-0.htm", leikar))
    );
    event(&mut world, &mut rx, Q, "31520-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, leikar, Q),
        Some(page(Q, "31520-1a.htm", leikar))
    );

    assert_eq!(
        talk(&mut world, &mut rx, woodley, Q),
        Some(page(Q, "30838-2.htm", woodley))
    );
    event(&mut world, &mut rx, Q, "30838-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));

    // 200 leather, 600 thread, 200,000 adena.
    assert_eq!(
        talk(&mut world, &mut rx, woodley, Q),
        Some(page(Q, "30838-4a.htm", woodley))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30838-5.htm"),
        Some(page(Q, "30838-4a.htm", woodley))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    let adena = item_count(&world, PLAYER, 57);
    give(&mut world, 1882, 200);
    give(&mut world, 1868, 600);
    give(&mut world, 57, 200_000);
    assert_eq!(
        talk(&mut world, &mut rx, woodley, Q),
        Some(page(Q, "30838-4.htm", woodley))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30838-5.htm"),
        Some(page(Q, "30838-5.htm", woodley))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, 57), adena);
    assert_eq!(item_count(&world, PLAYER, 1882), 0);
    assert_eq!(item_count(&world, PLAYER, 1868), 0);

    // Ian wants 300,000 adena.
    assert_eq!(
        talk(&mut world, &mut rx, ian, Q),
        Some(page(Q, "30164-0.htm", ian))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30164-1.htm"),
        Some(page(Q, "30164-1a.htm", ian))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    give(&mut world, 57, 300_000);
    event(&mut world, &mut rx, Q, "30164-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));
    assert_eq!(item_count(&world, PLAYER, 57), adena);
    assert_eq!(
        talk(&mut world, &mut rx, ian, Q),
        Some(page(Q, "30164-2.htm", ian))
    );

    assert_eq!(
        talk(&mut world, &mut rx, woodley, Q),
        Some(page(Q, "30838-6.htm", woodley))
    );
    event(&mut world, &mut rx, Q, "30838-7.htm");
    assert_eq!(item_count(&world, PLAYER, 7113), 1, "dress shoes box");
    assert!(quest_completed(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00034 In Search of Cloth
// ---------------------------------------------------------------------------

#[test]
fn q00034_full_chain_to_the_mysterious_cloth() {
    const Q: &str = "Q00034_InSearchOfCloth";
    let (mut world, mut rx) = world_with_player(60);
    add_quest_items(
        &mut world,
        &[
            (7528, "Spinneret", true),
            (7161, "Spider Silk", true),
            (1866, "Suede", false),
            (1868, "Thread", false),
            (7076, "Mysterious Cloth", true),
        ],
    );
    let (radia, ralford, varan) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, radia, 30088, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, ralford, 30165, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, varan, 30294, "Folk", 5, 70, 0, 0);

    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-0a.htm", radia))
    );
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 6);
    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-0.htm", radia))
    );
    event(&mut world, &mut rx, Q, "30088-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-1a.htm", radia))
    );

    assert_eq!(
        talk(&mut world, &mut rx, varan, Q),
        Some(page(Q, "30294-0.htm", varan))
    );
    event(&mut world, &mut rx, Q, "30294-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-2.htm", radia))
    );
    event(&mut world, &mut rx, Q, "30088-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, ralford, Q),
        Some(page(Q, "30165-0.htm", ralford))
    );
    event(&mut world, &mut rx, Q, "30165-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(
        talk(&mut world, &mut rx, ralford, Q),
        Some(page(Q, "30165-1a.htm", ralford))
    );

    // Spiders: getRandomBoolean() (forced 0 = true, 1 = false); 10 → cond 5.
    give(&mut world, 7528, 9);
    kill_mob(&mut world, NPC_OID + 10, 20560, 40, 1);
    assert_eq!(item_count(&world, PLAYER, 7528), 9);
    kill_mob(&mut world, NPC_OID + 11, 20561, 40, 0);
    assert_eq!(item_count(&world, PLAYER, 7528), 10);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));

    assert_eq!(
        talk(&mut world, &mut rx, ralford, Q),
        Some(page(Q, "30165-2.htm", ralford))
    );
    event(&mut world, &mut rx, Q, "30165-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    assert_eq!(item_count(&world, PLAYER, 7528), 0);
    assert_eq!(item_count(&world, PLAYER, 7161), 1);

    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-4a.htm", radia))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30088-5.htm"),
        Some(page(Q, "30088-4a.htm", radia))
    );
    give(&mut world, 1866, 3000);
    give(&mut world, 1868, 5000);
    assert_eq!(
        talk(&mut world, &mut rx, radia, Q),
        Some(page(Q, "30088-4.htm", radia))
    );
    event(&mut world, &mut rx, Q, "30088-5.htm");
    assert_eq!(item_count(&world, PLAYER, 7076), 1, "mysterious cloth");
    assert_eq!(item_count(&world, PLAYER, 7161), 0);
    assert_eq!(item_count(&world, PLAYER, 1866), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00035 Find Glittering Jewelry
// ---------------------------------------------------------------------------

#[test]
fn q00035_full_chain_to_the_jewel_box() {
    const Q: &str = "Q00035_FindGlitteringJewelry";
    let (mut world, mut rx) = world_with_player(60);
    add_quest_items(
        &mut world,
        &[
            (7162, "Rough Jewel", true),
            (1893, "Oriharukon", false),
            (1873, "Silver Nugget", false),
            (4044, "Thons", false),
            (7077, "Jewel Box", true),
        ],
    );
    let (ellie, felton) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, ellie, 30091, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, felton, 30879, "Folk", 5, 60, 0, 0);

    assert_eq!(
        talk(&mut world, &mut rx, ellie, Q),
        Some(page(Q, "30091-0a.htm", ellie))
    );
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 6);
    assert_eq!(
        talk(&mut world, &mut rx, ellie, Q),
        Some(page(Q, "30091-0.htm", ellie))
    );
    event(&mut world, &mut rx, Q, "30091-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, felton, Q),
        Some(page(Q, "30879-0.htm", felton))
    );
    event(&mut world, &mut rx, Q, "30879-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, ellie, Q),
        Some(page(Q, "30091-1a.htm", ellie))
    );

    // Alligators: getRandomBoolean(); the 10th jewel → cond 3.
    give(&mut world, 7162, 9);
    kill_mob(&mut world, NPC_OID + 10, 20135, 40, 1);
    assert_eq!(item_count(&world, PLAYER, 7162), 9);
    kill_mob(&mut world, NPC_OID + 11, 20135, 40, 0);
    assert_eq!(item_count(&world, PLAYER, 7162), 10);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));

    assert_eq!(
        talk(&mut world, &mut rx, ellie, Q),
        Some(page(Q, "30091-2.htm", ellie))
    );
    event(&mut world, &mut rx, Q, "30091-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, 7162), 0);

    assert_eq!(
        event(&mut world, &mut rx, Q, "30091-5.htm"),
        Some(page(Q, "30091-4a.htm", ellie))
    );
    give(&mut world, 1893, 5);
    give(&mut world, 1873, 500);
    give(&mut world, 4044, 150);
    assert_eq!(
        talk(&mut world, &mut rx, ellie, Q),
        Some(page(Q, "30091-4.htm", ellie))
    );
    event(&mut world, &mut rx, Q, "30091-5.htm");
    assert_eq!(item_count(&world, PLAYER, 7077), 1, "jewel box");
    assert_eq!(item_count(&world, PLAYER, 4044), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00036 Make a Sewing Kit
// ---------------------------------------------------------------------------

#[test]
fn q00036_full_chain_to_the_sewing_kit() {
    const Q: &str = "Q00036_MakeASewingKit";
    let (mut world, mut rx) = world_with_player(59);
    add_quest_items(
        &mut world,
        &[
            (7163, "Reinforced Steel", true),
            (1891, "Artisan's Frame", false),
            (1893, "Oriharukon", false),
            (7078, "Sewing Kit", true),
        ],
    );
    add_test_npc(&mut world, NPC_OID, 30847, "Folk", 5, 50, 0, 0);
    seed_started(&mut world, PLAYER, "Q00037_MakeFormalWear", 6);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-0b.htm", NPC_OID))
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 60;
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-0.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q, "30847-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-1a.htm", NPC_OID))
    );

    // Iron golems: getRandomBoolean(); the 5th steel → cond 2.
    give(&mut world, 7163, 4);
    kill_mob(&mut world, NPC_OID + 10, 20566, 40, 1);
    assert_eq!(item_count(&world, PLAYER, 7163), 4);
    kill_mob(&mut world, NPC_OID + 11, 20566, 40, 0);
    assert_eq!(item_count(&world, PLAYER, 7163), 5);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));

    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-2.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q, "30847-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7163), 0);

    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-4a.htm", NPC_OID))
    );
    give(&mut world, 1891, 10);
    give(&mut world, 1893, 10);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30847-4.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q, "30847-5.htm");
    assert_eq!(item_count(&world, PLAYER, 7078), 1, "sewing kit");
    assert_eq!(item_count(&world, PLAYER, 1891), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00038 Dragon Fangs
// ---------------------------------------------------------------------------

#[test]
fn q00038_full_chain_drop_boundary_and_random_reward() {
    const Q: &str = "Q00038_DragonFangs";
    let (mut world, mut rx) = world_with_player(18);
    add_quest_items(
        &mut world,
        &[
            (7173, "Feather Ornament", true),
            (7174, "Tooth of Totem", true),
            (7175, "Tooth of Dragon", true),
            (7176, "Letter of Iris", true),
            (7177, "Letter of Rohmer", true),
            (1123, "Blue Buckskin Boots", false),
        ],
    );
    let (luis, iris, rohmer) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, luis, 30386, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, iris, 30034, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, rohmer, 30344, "Folk", 5, 70, 0, 0);

    assert_eq!(
        talk(&mut world, &mut rx, luis, Q),
        Some(page(Q, "30386-01a.htm", luis))
    );
    event(&mut world, &mut rx, Q, "30386-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 19;
    assert_eq!(
        talk(&mut world, &mut rx, luis, Q),
        Some(page(Q, "30386-01.htm", luis))
    );
    event(&mut world, &mut rx, Q, "30386-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, luis, Q),
        Some(page(Q, "30386-02a.htm", luis))
    );

    // Feathers drop at 1,000,000 / 1,000,000; the 100th → cond 2.
    give(&mut world, 7173, 99);
    kill_mob(&mut world, NPC_OID + 10, 21100, 30, 999_999);
    assert_eq!(item_count(&world, PLAYER, 7173), 100);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    // Teeth of dragon only drop at cond 6.
    kill_plain(&mut world, NPC_OID + 11, 21101);
    assert_eq!(item_count(&world, PLAYER, 7175), 0);

    assert_eq!(
        talk(&mut world, &mut rx, luis, Q),
        Some(page(Q, "30386-03.htm", luis))
    );
    event(&mut world, &mut rx, Q, "30386-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7174), 1);

    assert_eq!(
        talk(&mut world, &mut rx, iris, Q),
        Some(page(Q, "30034-01.htm", iris))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30034-02a.htm"),
        Some(page(Q, "30034-02.htm", iris))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, 7176), 1);

    assert_eq!(
        talk(&mut world, &mut rx, rohmer, Q),
        Some(page(Q, "30344-01.htm", rohmer))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30344-02a.htm"),
        Some(page(Q, "30344-02.htm", rohmer))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));

    assert_eq!(
        talk(&mut world, &mut rx, iris, Q),
        Some(page(Q, "30034-03.htm", iris))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30034-04a.htm"),
        Some(page(Q, "30034-04.htm", iris))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    // Without the letter the button shows its own "a" page.
    assert_eq!(
        event(&mut world, &mut rx, Q, "30034-04a.htm"),
        Some(page(Q, "30034-04a.htm", iris))
    );

    // Tooth of dragon: getRandom(1000000) < 500000.
    give(&mut world, 7175, 48);
    kill_mob(&mut world, NPC_OID + 12, 21101, 30, 500_000);
    assert_eq!(item_count(&world, PLAYER, 7175), 48);
    kill_mob(&mut world, NPC_OID + 13, 20356, 30, 499_999);
    assert_eq!(item_count(&world, PLAYER, 7175), 49);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    kill_mob(&mut world, NPC_OID + 14, 21101, 30, 0);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(7), "50th tooth");

    assert_eq!(
        talk(&mut world, &mut rx, iris, Q),
        Some(page(Q, "30034-05.htm", iris))
    );
    let adena = item_count(&world, PLAYER, 57);
    world.force_roll(2); // REWARD[2] = { 1123, 3200 }
    assert_eq!(
        event(&mut world, &mut rx, Q, "30034-06a.htm"),
        Some(page(Q, "30034-06.htm", iris))
    );
    assert_eq!(item_count(&world, PLAYER, 1123), 1);
    assert_eq!(item_count(&world, PLAYER, 57), adena + 3200);
    assert_eq!(item_count(&world, PLAYER, 7175), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00038_a_party_member_can_get_the_drop() {
    const Q: &str = "Q00038_DragonFangs";
    const FEATHER: i32 = 7173;
    let (mut world, _rx) = world_with_player(19);
    add_quest_items(&mut world, &[(FEATHER, "Feather Ornament", true)]);
    let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
    make_party(&mut world, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut world, 3002, Q, 1);
    kill_mob(&mut world, NPC_OID + 10, 21100, 30, 0);
    assert_eq!((item_count(&world, PLAYER, FEATHER), item_count(&world, 3002, FEATHER)), (0, 1));
}

// ---------------------------------------------------------------------------
// Q00039 Red-Eyed Invaders
// ---------------------------------------------------------------------------

#[test]
fn q00039_two_droplists_and_the_fishing_reward() {
    const Q: &str = "Q00039_RedEyedInvaders";
    let (mut world, mut rx) = world_with_player(20);
    add_quest_items(
        &mut world,
        &[
            (7178, "Black Bone Necklace", true),
            (7179, "Red Bone Necklace", true),
            (7180, "Incense Pouch", true),
            (7181, "Gem of Maille", true),
            (6521, "Green Colored Lure", false),
            (6529, "Baby Duck Rod", false),
            (6535, "Fishing Shot", false),
        ],
    );
    let (babenco, bathis) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, babenco, 30334, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, bathis, 30332, "Folk", 5, 60, 0, 0);

    assert_eq!(
        talk(&mut world, &mut rx, babenco, Q),
        Some(page(Q, "30334-0.htm", babenco))
    );
    event(&mut world, &mut rx, Q, "30334-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, babenco, Q),
        Some(page(Q, "30334-3.htm", babenco))
    );
    assert_eq!(
        talk(&mut world, &mut rx, bathis, Q),
        Some(page(Q, "30332-0.htm", bathis))
    );
    event(&mut world, &mut rx, Q, "30332-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));

    // First droplist (chance 0.5): Maille lizardman → black necklace; cond 3
    // once it reaches 100 while the red ones are at 100 too.
    give(&mut world, 7179, 100);
    give(&mut world, 7178, 98);
    kill_mob(&mut world, NPC_OID + 10, 20919, 50, 500_001);
    assert_eq!(item_count(&world, PLAYER, 7178), 98);
    kill_mob(&mut world, NPC_OID + 10, 20919, 50, 500_000);
    assert_eq!(item_count(&world, PLAYER, 7178), 99);
    // The Araneid is not on the first droplist (and the player is not at cond 4).
    kill_plain(&mut world, NPC_OID + 11, 20925);
    assert_eq!(item_count(&world, PLAYER, 7181), 0);
    kill_mob(&mut world, NPC_OID + 12, 20920, 50, 0);
    assert_eq!(item_count(&world, PLAYER, 7178), 100);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));

    assert_eq!(
        talk(&mut world, &mut rx, bathis, Q),
        Some(page(Q, "30332-2.htm", bathis))
    );
    event(&mut world, &mut rx, Q, "30332-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, 7178), 0);
    assert_eq!(item_count(&world, PLAYER, 7179), 0);

    // Second droplist: Araneid → gem at 0.5 (Rnd.nextDouble() ≤ chance).
    kill_mob(&mut world, NPC_OID + 13, 20925, 50, 500_001);
    assert_eq!(item_count(&world, PLAYER, 7181), 0);
    kill_mob(&mut world, NPC_OID + 14, 20925, 50, 500_000);
    assert_eq!(item_count(&world, PLAYER, 7181), 1);
    // The plain Maille lizardman is not on the second droplist.
    kill_plain(&mut world, NPC_OID + 15, 20919);
    assert_eq!(item_count(&world, PLAYER, 7180), 0);
    // Guard → incense pouch at 0.3.
    kill_mob(&mut world, NPC_OID + 16, 20921, 50, 300_000);
    assert_eq!(item_count(&world, PLAYER, 7180), 1);
    give(&mut world, 7180, 29);
    give(&mut world, 7181, 28);
    kill_mob(&mut world, NPC_OID + 17, 20925, 50, 0);
    assert_eq!(item_count(&world, PLAYER, 7181), 30);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));

    assert_eq!(
        talk(&mut world, &mut rx, bathis, Q),
        Some(page(Q, "30332-4.htm", bathis))
    );
    event(&mut world, &mut rx, Q, "30332-5.htm");
    assert_eq!(item_count(&world, PLAYER, 6521), 60);
    assert_eq!(item_count(&world, PLAYER, 6529), 1);
    assert_eq!(item_count(&world, PLAYER, 6535), 500);
    assert_eq!(item_count(&world, PLAYER, 7180), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00039_level_gate() {
    const Q: &str = "Q00039_RedEyedInvaders";
    let (mut world, mut rx) = world_with_player(19);
    add_test_npc(&mut world, NPC_OID, 30334, "Folk", 5, 50, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q),
        Some(page(Q, "30334-2.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q, "30334-1.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );
}

// ---------------------------------------------------------------------------
// Q00042–Q00044 Help the Uncle / Sister / Son (same shape)
// ---------------------------------------------------------------------------

struct PetTicketQuest {
    name: &'static str,
    giver: i32,
    other: i32,
    mobs: &'static [i32],
    tool: i32,
    piece: i32,
    whole: i32,
    ticket: i32,
    min_level: i32,
}

#[allow(non_snake_case)] // `Q`, as in the other quest tests
fn run_pet_ticket_quest(q: &PetTicketQuest) {
    let Q = q.name;
    let (g, o) = (q.giver, q.other);
    let (mut world, mut rx) = world_with_player(q.min_level - 1);
    add_quest_items(
        &mut world,
        &[
            (q.tool, "Tool", false),
            (q.piece, "Piece", true),
            (q.whole, "Whole", true),
            (q.ticket, "Pet Ticket", false),
        ],
    );
    let (giver, other) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, giver, g, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, other, o, "Folk", 5, 60, 0, 0);
    let p = |f: &str, oid| page(Q, &format!("{}-{f}", if oid == giver { g } else { o }), oid);

    // Level gate.
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("00a.htm", giver))
    );
    event(&mut world, &mut rx, Q, &format!("{g}-01.htm"));
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = q.min_level;
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("00.htm", giver))
    );
    event(&mut world, &mut rx, Q, &format!("{g}-01.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));

    // The tool: without it the hand-over does nothing.
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("01a.htm", giver))
    );
    event(&mut world, &mut rx, Q, &format!("{g}-03.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    give(&mut world, q.tool, 1);
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("02.htm", giver))
    );
    event(&mut world, &mut rx, Q, &format!("{g}-03.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, q.tool), 0);
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("03a.htm", giver))
    );

    // Every kill at cond 2 gives a piece; the 30th → cond 3.
    give(&mut world, q.piece, 28);
    kill_plain(&mut world, NPC_OID + 10, q.mobs[0]);
    assert_eq!(item_count(&world, PLAYER, q.piece), 29);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    let far_away = NPC_OID + 13;
    add_test_npc(&mut world, far_away, q.mobs[0], "Monster", 40, 5000, 0, 0);
    npc::npc_do_die(&mut world, far_away, PLAYER);
    assert_eq!(item_count(&world, PLAYER, q.piece), 29, "out of party range");
    kill_plain(&mut world, NPC_OID + 11, q.mobs[q.mobs.len() - 1]);
    assert_eq!(item_count(&world, PLAYER, q.piece), 30);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    kill_plain(&mut world, NPC_OID + 12, q.mobs[0]);
    assert_eq!(
        item_count(&world, PLAYER, q.piece),
        30,
        "no drop past cond 2"
    );

    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("04.htm", giver))
    );
    event(&mut world, &mut rx, Q, &format!("{g}-05.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, q.piece), 0);
    assert_eq!(item_count(&world, PLAYER, q.whole), 1);
    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("05a.htm", giver))
    );

    assert_eq!(
        talk(&mut world, &mut rx, other, Q),
        Some(p("05.htm", other))
    );
    event(&mut world, &mut rx, Q, &format!("{o}-06.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));
    assert_eq!(item_count(&world, PLAYER, q.whole), 0);
    assert_eq!(
        talk(&mut world, &mut rx, other, Q),
        Some(p("06a.htm", other))
    );

    assert_eq!(
        talk(&mut world, &mut rx, giver, Q),
        Some(p("06.htm", giver))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, &format!("{g}-07.htm")),
        Some(p("07.htm", giver))
    );
    assert_eq!(item_count(&world, PLAYER, q.ticket), 1, "pet ticket");
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00042_help_the_uncle_chain() {
    run_pet_ticket_quest(&PetTicketQuest {
        name: "Q00042_HelpTheUncle",
        giver: 30828,
        other: 30735,
        mobs: &[20068, 20266],
        tool: 291,
        piece: 7548,
        whole: 7549,
        ticket: 7583,
        min_level: 25,
    });
}

#[test]
fn q00043_help_the_sister_chain() {
    run_pet_ticket_quest(&PetTicketQuest {
        name: "Q00043_HelpTheSister",
        giver: 30829,
        other: 30097,
        mobs: &[20171, 20197],
        tool: 220,
        piece: 7550,
        whole: 7551,
        ticket: 7584,
        min_level: 26,
    });
}

#[test]
fn q00044_help_the_son_chain() {
    run_pet_ticket_quest(&PetTicketQuest {
        name: "Q00044_HelpTheSon",
        giver: 30827,
        other: 30505,
        mobs: &[20919, 20920, 20921],
        tool: 168,
        piece: 7552,
        whole: 7553,
        ticket: 7585,
        min_level: 24,
    });
}

// ---------------------------------------------------------------------------
// Q00045–Q00049 the racial "go home" errands (same shape)
// ---------------------------------------------------------------------------

#[allow(non_snake_case)] // `Q`, as in the other quest tests
fn run_travel_quest(name: &'static str, race: i32, scroll: i32) {
    let Q = name;
    let (mut world, mut rx) = world_with_player(3);
    add_quest_items(
        &mut world,
        &[
            (7563, "Order Document 1", true),
            (7564, "Order Document 2", true),
            (7565, "Order Document 3", true),
            (7566, "Purified Magic Necklace", true),
            (7567, "Gemstone Powder", true),
            (7568, "Magic Sword Hilt", true),
            (7570, "Mark of Traveler", true),
            (scroll, "Scroll of Escape Special", false),
        ],
    );
    let (galladucci, gentler, sandra, dustin) = (NPC_OID, NPC_OID + 1, NPC_OID + 2, NPC_OID + 3);
    add_test_npc(&mut world, galladucci, 30097, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, gentler, 30094, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, sandra, 30090, "Folk", 5, 70, 0, 0);
    add_test_npc(&mut world, dustin, 30116, "Folk", 5, 80, 0, 0);
    let set_race = |world: &mut World, r: i32| {
        world
            .objects
            .get_component_mut::<Player>(&PLAYER)
            .unwrap()
            .race = r;
    };

    // Race gate (another race; and level 2).
    set_race(&mut world, (race + 1) % 5);
    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-01a.htm", galladucci))
    );
    event(&mut world, &mut rx, Q, "30097-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );
    set_race(&mut world, race);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 2;
    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-01a.htm", galladucci))
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 3;
    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-01.htm", galladucci))
    );
    give(&mut world, 7570, 1);
    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-02.htm", galladucci))
    );

    event(&mut world, &mut rx, Q, "30097-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(item_count(&world, PLAYER, 7563), 1);
    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-04.htm", galladucci))
    );

    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-01.htm", gentler))
    );
    event(&mut world, &mut rx, Q, "30094-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7568), 1);
    assert_eq!(
        talk(&mut world, &mut rx, gentler, Q),
        Some(page(Q, "30094-03.htm", gentler))
    );

    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-05.htm", galladucci))
    );
    event(&mut world, &mut rx, Q, "30097-06.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7564), 1);

    assert_eq!(
        talk(&mut world, &mut rx, sandra, Q),
        Some(page(Q, "30090-01.htm", sandra))
    );
    event(&mut world, &mut rx, Q, "30090-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));
    assert_eq!(item_count(&world, PLAYER, 7567), 1);

    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-08.htm", galladucci))
    );
    event(&mut world, &mut rx, Q, "30097-09.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));
    assert_eq!(item_count(&world, PLAYER, 7565), 1);

    assert_eq!(
        talk(&mut world, &mut rx, dustin, Q),
        Some(page(Q, "30116-01.htm", dustin))
    );
    event(&mut world, &mut rx, Q, "30116-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    assert_eq!(item_count(&world, PLAYER, 7566), 1);
    assert_eq!(
        talk(&mut world, &mut rx, dustin, Q),
        Some(page(Q, "30116-03.htm", dustin))
    );

    assert_eq!(
        talk(&mut world, &mut rx, galladucci, Q),
        Some(page(Q, "30097-11.htm", galladucci))
    );
    event(&mut world, &mut rx, Q, "30097-12.htm");
    assert_eq!(item_count(&world, PLAYER, scroll), 1, "scroll of escape");
    assert_eq!(
        item_count(&world, PLAYER, 7570),
        0,
        "mark of traveler taken"
    );
    assert_eq!(item_count(&world, PLAYER, 7566), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00045_to_talking_island_chain() {
    run_travel_quest("Q00045_ToTalkingIsland", 0, 7554);
}

#[test]
fn q00046_once_more_in_the_arms_of_the_mother_tree_chain() {
    run_travel_quest("Q00046_OnceMoreInTheArmsOfTheMotherTree", 1, 7555);
}

#[test]
fn q00047_into_the_dark_elven_forest_chain() {
    run_travel_quest("Q00047_IntoTheDarkElvenForest", 2, 7556);
}

#[test]
fn q00048_to_the_immortal_plateau_chain() {
    run_travel_quest("Q00048_ToTheImmortalPlateau", 3, 7557);
}

#[test]
fn q00049_the_road_home_chain() {
    run_travel_quest("Q00049_TheRoadHome", 4, 7558);
}

// ---------------------------------------------------------------------------
// Q00050–Q00053 the fishermen's special baits (same shape)
// ---------------------------------------------------------------------------

#[allow(non_snake_case)] // `Q`, as in the other quest tests
fn run_bait_quest(name: &'static str, npc_id: i32, mob: i32, item: i32, lure: i32, min_level: i32, chance: i32) {
    let Q = name;
    let (mut world, mut rx) = world_with_player(min_level - 1);
    add_quest_items(
        &mut world,
        &[(item, "Bait Part", true), (lure, "Lure", false)],
    );
    add_test_npc(&mut world, NPC_OID, npc_id, "Folk", 5, 50, 0, 0);
    let p = |f: &str| page(Q, &format!("{npc_id}-{f}"), NPC_OID);

    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(p("02.htm")));
    event(&mut world, &mut rx, Q, &format!("{npc_id}-03.htm"));
    assert_eq!(
        quest_state(&world, PLAYER, Q),
        Some(model::quest::state::CREATED)
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = min_level;
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(p("01.htm")));
    event(&mut world, &mut rx, Q, &format!("{npc_id}-03.htm"));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(p("05.htm")));

    // The 100th → cond 2.
    give(&mut world, item, 98);
    if chance < 100 {
        kill_mob(&mut world, NPC_OID + 10, mob, 40, chance);
        assert_eq!(item_count(&world, PLAYER, item), 98);
    }
    kill_mob(&mut world, NPC_OID + 11, mob, 40, chance - 1);
    assert_eq!(item_count(&world, PLAYER, item), 99);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    kill_mob(&mut world, NPC_OID + 12, mob, 40, 0);
    assert_eq!(item_count(&world, PLAYER, item), 100);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));

    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(p("04.htm")));
    assert_eq!(
        event(&mut world, &mut rx, Q, &format!("{npc_id}-07.htm")),
        Some(p("06.htm"))
    );
    assert_eq!(item_count(&world, PLAYER, lure), 4);
    assert_eq!(item_count(&world, PLAYER, item), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

#[test]
fn q00050_lanoscos_special_bait_chain() {
    run_bait_quest("Q00050_LanoscosSpecialBait", 31570, 21026, 7621, 7610, 27, 50);
}

#[test]
fn q00051_o_fulles_special_bait_chain() {
    run_bait_quest("Q00051_OFullesSpecialBait", 31572, 20552, 7622, 7611, 36, 100);
}

#[test]
fn q00052_willies_special_bait_chain() {
    run_bait_quest("Q00052_WilliesSpecialBait", 31574, 20573, 7623, 7612, 48, 50);
}

#[test]
fn q00053_linnaeus_special_bait_chain() {
    run_bait_quest("Q00053_LinnaeusSpecialBait", 31577, 20670, 7624, 7613, 60, 50);
}

/// `getRandomPartyMember(player, 1)`: the killer has no quest, the party
/// member at cond 1 standing near the killer gets the essence.
#[test]
fn q00050_party_member_on_cond_1_is_credited() {
    const Q: &str = "Q00050_LanoscosSpecialBait";
    let (mut world, _rx) = world_with_player(27);
    add_quest_items(&mut world, &[(7621, "Essence of Wind", true)]);
    let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
    make_party(&mut world, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut world, 3002, Q, 1);
    add_test_npc(&mut world, NPC_OID + 10, 21026, "Monster", 40, 30, 0, 0);
    world.force_rolls([0, 0]);
    npc::npc_do_die(&mut world, NPC_OID + 10, PLAYER);
    assert_eq!(item_count(&world, 3002, 7621), 1);
    assert_eq!(item_count(&world, PLAYER, 7621), 0);
}
