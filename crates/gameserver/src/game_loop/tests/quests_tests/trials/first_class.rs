//! Q00211-Q00216 — the first class trials: Challenger, Duty, Seeker,
//! Scholar, Pilgrim and Guildsman.

use super::*;

#[test]
fn q00211_trial_of_the_challenger() {
    const Q: &str = "Q00211_TrialOfTheChallenger";
    let mut items = quest_rows(&[2628, 2629, 2630, 2631, 2632]);
    items.extend([(2627, "Mark of Challenger", false), (7562, "Dimensional Diamond", false), (1940, "Iron Boots Design", false)]);
    // Kash, Martien, Raldo, Filaur.
    let (mut w, mut rx, n) = setup(35, &items, &[30644, 30645, 30646, 30535]);
    talk_page!(w, rx, n[0], Q, "30644-02.htm");
    set_class(&mut w, 1); // WARRIOR
    set_level(&mut w, 34);
    talk_page!(w, rx, n[0], Q, "30644-01.htm");
    set_level(&mut w, 35);
    talk_page!(w, rx, n[0], Q, "30644-03.htm");
    event_page!(w, rx, n[0], Q, "30644-05.htm", "30644-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    // Shyslassys: scroll + broken key, and the chest appears where it fell.
    register_npc(&mut w, 30647, "Folk", 40);
    kill_with(&mut w, 27110, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    assert_eq!(item_count(&w, PLAYER, 2632), 1);
    let chest = *npcs_of(&mut w, 30647).first().expect("chest spawned");
    talk_page!(w, rx, n[0], Q, "30644-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    assert_eq!(item_count(&w, PLAYER, 2631), 0);
    talk_page!(w, rx, n[1], Q, "30645-01.htm");
    event_page!(w, rx, n[1], Q, "30645-02.htm", "30645-02.htm");
    assert_eq!(item_count(&w, PLAYER, 2628), 0, "letter handed over");
    kill_with(&mut w, 27112, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[1], Q, "30645-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    // Baraham: the second eye, and Raldo shows up.
    register_npc(&mut w, 30646, "Folk", 40);
    kill_with(&mut w, 27113, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    assert_eq!(npcs_of(&mut w, 30646).len(), 2, "Raldo spawned");
    talk_page!(w, rx, n[2], Q, "30646-01.htm");
    event_page!(w, rx, n[2], Q, "30646-04.htm", "30646-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, n[3], Q, "30535-03.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, n[3], Q, "30535-01.htm");
    talk_page!(w, rx, n[3], Q, "30535-02.htm");
    kill_with(&mut w, 27114, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    // The chest: getRandom(10) = 2 is no jackpot → 1 + getRandom(1000) adena.
    talk_page!(w, rx, chest, Q, "30647-01.htm");
    let adena = item_count(&w, PLAYER, 57);
    w.force_rolls([2, 499]);
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 500);
    assert_eq!(item_count(&w, PLAYER, 2632), 0);
    // Jackpot (1 < 2), getRandom(100) = 40 → the Iron Boots Design.
    give(&mut w, 2632, 1);
    w.force_rolls([1, 40]);
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1940), 1);
    // No key: the page as is, nothing changes.
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-04.htm");
    talk_page!(w, rx, n[2], Q, "30646-07.htm");
    assert_eq!(item_count(&w, PLAYER, 2627), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 8);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00212_trial_of_duty() {
    const Q: &str = "Q00212_TrialOfDuty";
    let mut items = quest_rows(&(2634..=2646).chain([3027]).collect::<Vec<_>>());
    items.extend([(2633, "Mark of Duty", false), (7562, "Dimensional Diamond", false)]);
    // Hannavalt, Aron, Kiel, Silvershadow, Dustin, Collin.
    let (mut w, mut rx, n) = setup(35, &items, &[30109, 30653, 30654, 30655, 30116, 30311]);
    talk_page!(w, rx, n[0], Q, "30109-02.htm");
    set_class(&mut w, 4); // KNIGHT
    talk_page!(w, rx, n[0], Q, "30109-03.htm");
    event_page!(w, rx, n[0], Q, "30109-04.htm", "30109-04.htm");
    talk_page!(w, rx, n[0], Q, "30109-04a.htm");
    talk_page!(w, rx, n[1], Q, "30653-01.htm");
    assert_eq!(item_count(&w, PLAYER, 3027), 1, "Old Knight's Sword");
    // A Skeleton calls Hatus' spirit 1 time in 10.
    register_npc(&mut w, 27119, "Monster", 40);
    kill_with(&mut w, 20190, &[1]);
    assert!(npcs_of(&mut w, 27119).is_empty());
    drain(&mut rx);
    kill_with(&mut w, 20190, &[0]);
    assert_eq!(npcs_of(&mut w, 27119).len(), 1);
    assert!(sound_names(&drain(&mut rx)).iter().any(|s| s == "ItemSound.quest_before_battle"));
    // The tear only falls to the Old Knight's Sword.
    kill_with(&mut w, 27119, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    equip_weapon_row(&mut w, PLAYER, 3027);
    kill_with(&mut w, 27119, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30653-03.htm");
    assert_eq!(item_count(&w, PLAYER, 2635), 0);
    talk_page!(w, rx, n[2], Q, "30654-01.htm");
    give(&mut w, 2638, 9);
    kill_with(&mut w, 20200, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    assert_eq!((item_count(&w, PLAYER, 2638), item_count(&w, PLAYER, 2639)), (0, 1));
    talk_page!(w, rx, n[2], Q, "30654-03.htm");
    // Talianus' spirit: 33 %.
    register_npc(&mut w, 30656, "Folk", 40);
    kill_with(&mut w, 20144, &[33]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    kill_with(&mut w, 20144, &[32]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    let spirit = *npcs_of(&mut w, 30656).first().expect("spirit spawned");
    talk_page!(w, rx, spirit, Q, "30656-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    assert!(npcs_of(&mut w, 30656).is_empty(), "the spirit leaves");
    talk_page!(w, rx, n[2], Q, "30654-05.htm");
    talk_page!(w, rx, n[3], Q, "30655-02.htm");
    give(&mut w, 2641, 19);
    kill_with(&mut w, 20580, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, n[3], Q, "30655-04.htm");
    talk_page!(w, rx, n[4], Q, "30116-01.htm");
    event_page!(w, rx, n[4], Q, "30116-05.htm", "30116-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    // Breka Orc Overlords: getRandomBoolean, skull → ribs → shin.
    kill_with(&mut w, 20270, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2643), 0);
    for i in 0..3 {
        kill_with(&mut w, 20270, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, n[4], Q, "30116-07.htm");
    talk_page!(w, rx, n[5], Q, "30311-01.htm");
    talk_page!(w, rx, n[4], Q, "30116-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    talk_page!(w, rx, n[0], Q, "30109-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2633), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 8);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00213_trial_of_the_seeker() {
    const Q: &str = "Q00213_TrialOfTheSeeker";
    let mut items = quest_rows(&(2647..=2672).collect::<Vec<_>>());
    items.extend([(2673, "Mark of Seeker", false), (7562, "Dimensional Diamond", false)]);
    // Dufner, Terry, Viktor, Marina, Brunon.
    let (mut w, mut rx, n) = setup(35, &items, &[30106, 30064, 30684, 30715, 30526]);
    talk_page!(w, rx, n[0], Q, "30106-00.htm");
    set_class(&mut w, 7); // ROGUE
    talk_page!(w, rx, n[0], Q, "30106-03.htm");
    event_page!(w, rx, n[0], Q, "30106-05.htm", "30106-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2647), 1);
    talk_page!(w, rx, n[1], Q, "30064-01.htm");
    event_page!(w, rx, n[1], Q, "30064-03.htm", "30064-03.htm");
    kill_with(&mut w, 20198, &[10]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    kill_with(&mut w, 20198, &[9]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30064-05.htm");
    event_page!(w, rx, n[1], Q, "30064-06.htm", "30064-06.htm");
    // The four runestones, 25 % each; the last one → cond 5.
    kill_with(&mut w, 20080, &[25]);
    assert_eq!(item_count(&w, PLAYER, 2656), 0);
    for (i, mob) in [20080, 20211, 20249].into_iter().enumerate() {
        kill_with(&mut w, mob, &[24]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    kill_with(&mut w, 20495, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[1], Q, "30064-09.htm");
    event_page!(w, rx, n[1], Q, "30064-10.htm", "30064-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_page!(w, rx, n[2], Q, "30684-01.htm");
    event_page!(w, rx, n[2], Q, "30684-05.htm", "30684-05.htm");
    talk_page!(w, rx, n[1], Q, "30064-12.htm");
    talk_page!(w, rx, n[2], Q, "30684-12.htm");
    event_page!(w, rx, n[2], Q, "30684-11.htm", "30684-11.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    for id in [2650, 2651, 2652, 2658] {
        assert_eq!(item_count(&w, PLAYER, id), 0, "{id} taken");
    }
    give(&mut w, 2660, 9);
    kill_with(&mut w, 20158, &[29]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, n[2], Q, "30684-14.htm");
    event_page!(w, rx, n[2], Q, "30684-15.htm", "30684-15.htm");
    assert_eq!(item_count(&w, PLAYER, 2660), 0);
    talk_page!(w, rx, n[3], Q, "30715-01.htm");
    event_page!(w, rx, n[3], Q, "30715-02.htm", "30715-02.htm");
    talk_page!(w, rx, n[4], Q, "30526-01.htm");
    talk_page!(w, rx, n[3], Q, "30715-04.htm");
    event_page!(w, rx, n[3], Q, "30715-05.htm", "30715-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    // Below 36 Terry keeps the result and hands out his third order.
    talk_page!(w, rx, n[1], Q, "30064-15.htm");
    event_page!(w, rx, n[1], Q, "30064-18.htm", "30064-17.htm");
    assert_eq!(item_count(&w, PLAYER, 2666), 1);
    talk_page!(w, rx, n[1], Q, "30064-20.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, n[1], Q, "30064-21.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    for (i, mob) in [20234, 20270, 20088, 20580].into_iter().enumerate() {
        kill_with(&mut w, mob, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    talk_page!(w, rx, n[1], Q, "30064-23.htm");
    talk_page!(w, rx, n[1], Q, "30064-24.htm");
    talk_page!(w, rx, n[0], Q, "30106-08.htm");
    assert_eq!(item_count(&w, PLAYER, 2673), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn quest_q00215_trial_of_the_pilgrim() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = (2722..=2733).map(|id| (id, "Q215", true)).collect();
    items.push((2721, "Mark of Pilgrim", false));
    add_quest_items(&mut world, &items);
    for id in [27116, 27117, 27118] {
        register_npc(&mut world, id, "Monster", 40);
    }
    let santiago = NPC_OID;
    let tanapi = NPC_OID + 1;
    let martankus = NPC_OID + 2;
    let gauri = NPC_OID + 3;
    let gerald = NPC_OID + 4;
    let dorf = NPC_OID + 5;
    let primos = NPC_OID + 6;
    let petron = NPC_OID + 7;
    let andellia = NPC_OID + 8;
    let uruha = NPC_OID + 9;
    let casian = NPC_OID + 10;
    for (oid, npc) in [
        (santiago, 30648),
        (tanapi, 30571),
        (martankus, 30649),
        (gauri, 30550),
        (gerald, 30650),
        (dorf, 30651),
        (primos, 30117),
        (petron, 30036),
        (andellia, 30362),
        (uruha, 30652),
        (casian, 30612),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 15; // Cleric (HEAL_GROUP)
    }
    world.data.categories.insert_for_test("HEAL_GROUP", &[15]);
    let q = "Q00215_TrialOfThePilgrim";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 30, 40, 3001, 30, 0);
    talk(&mut world, santiago);
    ev(&mut world, santiago, "ACCEPT");
    assert_eq!(quest_memo(&world, 3001, q), 1);
    talk(&mut world, tanapi); // voucher → memo 2, cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    talk(&mut world, martankus); // memo 3, cond 3
    assert_eq!(quest_cond(&world, 3001, q), Some(3));
    kill(&mut world, 27116); // Lava Salamander → Essence of Flame, memo 4, cond 4
    assert_eq!(item_count(&world, 3001, 2725), 1, "Essence of Flame");
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    ev(&mut world, martankus, "30649-04.html"); // → Spirit of Flame, memo 5, cond 5
    assert_eq!(item_count(&world, 3001, 2724), 1, "Spirit of Flame");
    assert_eq!(quest_cond(&world, 3001, q), Some(5));
    talk(&mut world, tanapi); // memo 5 + spirit → cond 6
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    talk(&mut world, gauri); // spirit → Tag of Rumor, memo 6, cond 7
    assert_eq!(item_count(&world, 3001, 2733), 1, "Tag of Rumor");
    assert_eq!(quest_cond(&world, 3001, q), Some(7));
    // Gerald sells the Book of Gerald for 5000 adena.
    inject(&mut world, 3001, 0x0215_0000, 57, 5000);
    talk(&mut world, gerald);
    ev(&mut world, gerald, "30650-02.html"); // 5000 adena → Book of Gerald, memo 7
    assert_eq!(item_count(&world, 3001, 2726), 1, "Book of Gerald");
    assert_eq!(item_count(&world, 3001, 57), 0, "5000 adena spent");
    talk(&mut world, dorf); // tag → Grey Badge, memo 8
    assert_eq!(item_count(&world, 3001, 2727), 1, "Grey Badge");
    // Gerald refunds the 5000 adena for the finished badge + book.
    talk(&mut world, gerald);
    assert_eq!(
        item_count(&world, 3001, 57),
        5000,
        "Gerald refunds 5000 adena"
    );
    assert_eq!(item_count(&world, 3001, 2726), 0, "Book of Gerald returned");
    talk(&mut world, dorf); // memo 8 → cond 8
    assert_eq!(quest_cond(&world, 3001, q), Some(8));
    talk(&mut world, primos); // memo 9, cond 9
    assert_eq!(quest_cond(&world, 3001, q), Some(9));
    talk(&mut world, petron); // Picture of Nahir, memo 10, cond 10
    assert_eq!(item_count(&world, 3001, 2728), 1, "Picture of Nahir");
    assert_eq!(quest_cond(&world, 3001, q), Some(10));
    kill(&mut world, 27117); // Nahir → Hair of Nahir, memo 11, cond 11
    assert_eq!(item_count(&world, 3001, 2729), 1, "Hair of Nahir");
    assert_eq!(quest_cond(&world, 3001, q), Some(11));
    talk(&mut world, petron); // picture + hair → Statue of Einhasad, memo 12, cond 12
    assert_eq!(item_count(&world, 3001, 2730), 1, "Statue of Einhasad");
    assert_eq!(quest_cond(&world, 3001, q), Some(12));
    talk(&mut world, andellia); // memo 13, cond 13
    assert_eq!(quest_cond(&world, 3001, q), Some(13));
    kill(&mut world, 27118); // Black Willow → Debris of Willow, memo 14, cond 14
    assert_eq!(item_count(&world, 3001, 2732), 1, "Debris of Willow");
    assert_eq!(quest_cond(&world, 3001, q), Some(14));
    talk(&mut world, uruha);
    ev(&mut world, uruha, "30652-02.html"); // debris → Book of Darkness, memo 15, cond 15
    assert_eq!(item_count(&world, 3001, 2731), 1, "Book of Darkness");
    assert_eq!(quest_cond(&world, 3001, q), Some(15));
    talk(&mut world, andellia);
    ev(&mut world, andellia, "30362-04.html"); // memo 16, cond 16 (keeps book)
    assert_eq!(quest_cond(&world, 3001, q), Some(16));
    talk(&mut world, casian); // memo 17: Book of Sage + consumes badge/spirit/statue/darkness
    assert_eq!(item_count(&world, 3001, 2722), 1, "Book of Sage");
    assert_eq!(
        item_count(&world, 3001, 2731),
        0,
        "Book of Darkness consumed for the bonus"
    );
    talk(&mut world, casian); // memo 17 → cond 17
    assert_eq!(quest_cond(&world, 3001, q), Some(17));
    // Completion at Santiago.
    talk(&mut world, santiago);
    assert_eq!(
        item_count(&world, 3001, 2721),
        1,
        "Mark of the Pilgrim awarded"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(17),
        "one-time quest finished"
    );
}

#[test]
fn quest_q00216_trial_of_the_guildsman() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = [
        3024, 3025, 3120, 3121, 3122, 3123, 3124, 3125, 3126, 3127, 3128, 3129, 3130, 3131, 3132,
        3133, 3134, 3135, 3136, 3137, 3138, 3139,
    ]
    .iter()
    .map(|&id| (id, "Q216", true))
    .collect();
    items.push((3119, "Mark of Guildsman", false));
    add_quest_items(&mut world, &items);
    for id in [20154, 20267, 20200, 20083, 20202, 20168, 20079] {
        register_npc(&mut world, id, "Monster", 40);
    }
    let valkon = NPC_OID;
    let norman = NPC_OID + 1;
    let altran = NPC_OID + 2;
    let pinter = NPC_OID + 3;
    let duning = NPC_OID + 4;
    for (oid, npc) in [
        (valkon, 30103),
        (norman, 30210),
        (altran, 30283),
        (pinter, 30298),
        (duning, 30688),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 56; // Artisan
    }
    let q = "Q00216_TrialOfTheGuildsman";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 30, 40, 3001, 30, 0);
    inject(&mut world, 3001, 0x0216_0000, 57, 2000); // entry fee
    talk(&mut world, valkon);
    ev(&mut world, valkon, "ACCEPT"); // 2000 adena → Valkon's Recommendation, cond 1
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    assert_eq!(item_count(&world, 3001, 3120), 1, "Valkon's Recommendation");
    assert_eq!(item_count(&world, 3001, 57), 0, "entry fee paid");
    talk(&mut world, altran); // cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    talk(&mut world, valkon); // cond 3
    assert_eq!(quest_cond(&world, 3001, q), Some(3));
    kill(&mut world, 20154); // Mandragora → Berry, cond 4
    assert_eq!(item_count(&world, 3001, 3121), 1, "Mandragora Berry");
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    ev(&mut world, altran, "30283-03.html"); // → Alltran's Instructions + recs, cond 5
    assert_eq!(item_count(&world, 3001, 3122), 1, "Alltran's Instructions");
    assert_eq!(quest_cond(&world, 3001, q), Some(5));
    // --- Track A: Norman/Duning → 7 Journeyman Gems. ---
    ev(&mut world, norman, "30210-04.html"); // → Norman's Instructions + Receipt
    assert_eq!(item_count(&world, 3001, 3125), 1, "Norman's Instructions");
    ev(&mut world, duning, "30688-02.html"); // Receipt → Duning's Instructions
    assert_eq!(item_count(&world, 3001, 3127), 1, "Duning's Instructions");
    inject(&mut world, 3001, 0x0216_0001, 3128, 29); // 29 Duning's Keys
    kill(&mut world, 20267); // Breka → 30th key, consumes Duning's Instructions
    assert_eq!(item_count(&world, 3001, 3128), 30, "30 Duning's Keys");
    assert_eq!(
        item_count(&world, 3001, 3127),
        0,
        "Duning's Instructions consumed at 30 keys"
    );
    ev(&mut world, norman, "30210-10.html"); // keys → Norman's List
    assert_eq!(item_count(&world, 3001, 3129), 1, "Norman's List");
    inject(&mut world, 3001, 0x0216_0002, 3130, 65); // Gray Bone Powder
    kill(&mut world, 20200); // Strain: +5 → 70
    inject(&mut world, 3001, 0x0216_0003, 3131, 63); // Granite Whetstone
    kill(&mut world, 20083); // Granite Golem: +7 → 70
    inject(&mut world, 3001, 0x0216_0004, 3132, 63); // Red Pigment
    kill(&mut world, 20202); // Dead Seeker: +7 → 70
    inject(&mut world, 3001, 0x0216_0005, 3133, 60); // Braided Yarn
    kill(&mut world, 20168); // Silenos: +10 → 70
    talk(&mut world, norman); // materials → 7 Journeyman Gems (deco absent, no cond 6 yet)
    assert_eq!(item_count(&world, 3001, 3134), 7, "7 Journeyman Gems");
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(6),
        "cond 6 needs deco beads too"
    );
    // --- Track B: Pinter → 7 Journeyman Deco Beads → cond 6. ---
    ev(&mut world, pinter, "30298-04.html"); // Artisan → Recipe + Pinter's Instructions
    assert_eq!(item_count(&world, 3001, 3135), 1, "Pinter's Instructions");
    inject(&mut world, 3001, 0x0216_0006, 3136, 65); // 65 Amber Beads
    world.force_roll(0); // roll(2)==0 → Amber Lump (Artisan)
    kill(&mut world, 20079); // Ant: +5 amber → 70
    assert!(item_count(&world, 3001, 3136) >= 70, "70 Amber Beads");
    assert_eq!(
        item_count(&world, 3001, 3137),
        1,
        "Amber Lump (Artisan bonus)"
    );
    talk(&mut world, pinter); // amber → 7 Deco Beads; gem >= 7 → cond 6
    assert_eq!(item_count(&world, 3001, 3138), 7, "7 Journeyman Deco Beads");
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    // --- Craft 7 Journeyman Rings (recipe system; supplied directly). ---
    inject(&mut world, 3001, 0x0216_0007, 3139, 7);
    let a = item_count(&world, 3001, 57);
    talk(&mut world, valkon);
    ev(&mut world, valkon, "30103-09a.html"); // rings → Mark of the Guildsman
    assert_eq!(
        item_count(&world, 3001, 3119),
        1,
        "Mark of the Guildsman awarded"
    );
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 187606,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(6),
        "one-time quest finished"
    );
}

#[test]
fn quest_q00214_trial_of_the_scholar() {
    let (mut world, _db, _l) = quest_test_world();
    let ids: Vec<i32> = (2674..=2720).filter(|&i| i != 2712).collect();
    let mut items: Vec<(i32, &str, bool)> = ids.iter().map(|&id| (id, "Q214", true)).collect();
    items.push((2674, "Mark of Scholar", false));
    add_quest_items(&mut world, &items);
    for id in [
        20580, 20068, 20269, 20235, 20554, 20158, 20201, 20552, 20567,
    ] {
        register_npc(&mut world, id, "Monster", 40);
    }
    let n = |i| NPC_OID + i;
    let (mirien, sylvain, maria, lucas, creta) = (n(0), n(1), n(2), n(3), n(4));
    let (jurek, cronos, dieter, edroc, raut) = (n(5), n(6), n(7), n(8), n(9));
    let (triff, valkon, poitan, casian) = (n(10), n(11), n(12), n(13));
    for (oid, npc) in [
        (mirien, 30461),
        (sylvain, 30070),
        (maria, 30608),
        (lucas, 30071),
        (creta, 30609),
        (jurek, 30115),
        (cronos, 30610),
        (dieter, 30111),
        (edroc, 30230),
        (raut, 30316),
        (triff, 30611),
        (valkon, 30103),
        (poitan, 30458),
        (casian, 30612),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 11; // Wizard
    }
    let q = "Q00214_TrialOfTheScholar";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 40, 40, 3001, 30, 0);
    talk(&mut world, mirien);
    ev(&mut world, mirien, "ACCEPT");
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    // --- Symbol of Sylvain ---
    ev(&mut world, sylvain, "30070-02.html"); // High Priest's Sigil + Sylvain's Letter, cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    ev(&mut world, maria, "30608-02.html"); // Maria's 1st Letter, cond 3
    talk(&mut world, lucas); // Lucas's Letter, cond 4
    talk(&mut world, maria); // Maria's 2nd Letter, cond 5
    ev(&mut world, creta, "30609-05.html"); // Creta's 1st Letter, cond 6
    ev(&mut world, maria, "30608-08.html"); // Lucilla's Handbag, cond 7
    ev(&mut world, creta, "30609-09.html"); // Crera's Painting1, cond 8
    talk(&mut world, maria); // Painting2, cond 9
    ev(&mut world, lucas, "30071-04.html"); // Painting3, cond 10
    assert_eq!(quest_cond(&world, 3001, q), Some(10));
    talk(&mut world, maria); // cond 11
    assert_eq!(quest_cond(&world, 3001, q), Some(11));
    inject(&mut world, 3001, 0x0214_0000, 2687, 4);
    kill(&mut world, 20580); // Leto → 5 brown scraps, cond 12
    assert_eq!(quest_cond(&world, 3001, q), Some(12));
    ev(&mut world, maria, "30608-14.html"); // Crystal of Purity 1, cond 13
    talk(&mut world, sylvain); // → Symbol of Sylvain, cond 14
    assert_eq!(item_count(&world, 3001, 2693), 1, "Symbol of Sylvain");
    talk(&mut world, mirien); // → Mirien's 2nd Sigil, cond 15
    assert_eq!(item_count(&world, 3001, 2676), 1, "Mirien's 2nd Sigil");
    assert_eq!(quest_cond(&world, 3001, q), Some(15));
    // --- Symbol of Jurek ---
    ev(&mut world, jurek, "30115-03.html"); // Jurek's List + Grand Magister Sigil, cond 16
    assert_eq!(quest_cond(&world, 3001, q), Some(16));
    inject(&mut world, 3001, 0x0214_0001, 2695, 4);
    kill(&mut world, 20068); // Monster Eye skin → 5
    inject(&mut world, 3001, 0x0214_0002, 2696, 4);
    kill(&mut world, 20269); // Shaman's necklace → 5
    inject(&mut world, 3001, 0x0214_0003, 2697, 1);
    kill(&mut world, 20235); // Shackle's scalp → 2, cond 17
    assert_eq!(quest_cond(&world, 3001, q), Some(17));
    talk(&mut world, jurek); // → Symbol of Jurek, cond 18
    assert_eq!(item_count(&world, 3001, 2698), 1, "Symbol of Jurek");
    talk(&mut world, mirien);
    ev(&mut world, mirien, "30461-10.html"); // → Mirien's 3rd Sigil, cond 19
    assert_eq!(item_count(&world, 3001, 2677), 1, "Mirien's 3rd Sigil");
    assert_eq!(quest_cond(&world, 3001, q), Some(19));
    // --- Symbol of Cronos ---
    ev(&mut world, cronos, "30610-10.html"); // Cronos Sigil + Letter, cond 20
    assert_eq!(quest_cond(&world, 3001, q), Some(20));
    ev(&mut world, dieter, "30111-05.html"); // Dieter's Key, cond 21
    ev(&mut world, creta, "30609-14.html"); // Creta's 2nd Letter, cond 22
    ev(&mut world, dieter, "30111-09.html"); // Dieter's Letter + Diary, cond 23
    ev(&mut world, edroc, "30230-02.html"); // Raut's Letter Envelope, cond 24
    ev(&mut world, raut, "30316-02.html"); // Scripture Chapter 1 + Strong Liquor, cond 25
    ev(&mut world, triff, "30611-04.html"); // Triff's Ring, cond 26
    assert_eq!(item_count(&world, 3001, 2705), 1, "Triff's Ring");
    assert_eq!(quest_cond(&world, 3001, q), Some(26));
    // Casian turns the player away while chapters 2 and 3 are missing, and that
    // refusal is itself the journal step: cond 27 is what names the places the
    // missing chapters come from (Valkon in Giran, Grandis in Death Pass).
    talk(&mut world, poitan); // Poitan's Notes
    assert_eq!(item_count(&world, 3001, 2711), 1, "Poitan's Notes");
    talk(&mut world, casian); // 30612-01 — only chapter 1 in hand
    assert_eq!(quest_cond(&world, 3001, q), Some(27));
    // Chapter 2 (Valkon/Maria) — the hand-over marks Maria on the radar, since
    // neither Valkon's page nor any journal step named her before. Every
    // RadarControl in the drained batch, as (showRadar, radarType) pairs.
    let radar = |pkts: &[Vec<u8>]| -> Vec<(i32, i32)> {
        radar_markers(pkts)
            .into_iter()
            .map(|(show, kind, ..)| (show, kind))
            .collect()
    };
    drain(&mut rx);
    ev(&mut world, valkon, "30103-04.html"); // Valkon's Request
    assert_eq!(
        radar(&drain(&mut rx)),
        vec![(0, 2)],
        "quest-type marker (not the red flag) on Maria with Valkon's Request"
    );
    talk(&mut world, maria); // → Crystal of Purity 2
    assert!(
        radar(&drain(&mut rx)).contains(&(2, 2)),
        "marker retired once the Crystal of Purity is in hand"
    );
    talk(&mut world, valkon); // → Scripture Chapter 2
    assert_eq!(item_count(&world, 3001, 2707), 1, "Scripture Chapter 2");
    // Chapter 3 (Grandis)
    kill(&mut world, 20554); // → Scripture Chapter 3
    assert_eq!(item_count(&world, 3001, 2708), 1, "Scripture Chapter 3");
    // Chapter 4 (Poitan/Casian + four reagents)
    talk(&mut world, poitan); // Poitan's Notes
    drain(&mut rx);
    ev(&mut world, casian, "30612-04.html"); // Casian's List, cond 28
    assert_eq!(quest_cond(&world, 3001, q), Some(28));
    // Casian's reagent list is CT_0's page as shipped
    // (`quests/Q00214_TrialOfTheScholar/30612-04.htm`). The Classic branch
    // reworded its gargoyle line to match the item name; the pure-interlude
    // branch ships CT_0's data unmodified (docs/CUSTOM_DIST_DEVIATIONS.md).
    let list_page = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("Casian's reagent list");
    assert!(
        list_page.contains("10 pieces of Ghoul's Skin, 12 bottles of Medusa's Blood, 5 bottles of Fettered Soul's Ichor, and 5 Enhanced Gargoyle Nails"),
        "CT_0's reagent list: {list_page}"
    );
    inject(&mut world, 3001, 0x0214_0004, 2717, 11);
    kill(&mut world, 20158); // Medusa's Blood → 12
    inject(&mut world, 3001, 0x0214_0005, 2716, 9);
    kill(&mut world, 20201); // Ghoul's Skin → 10 — but ichor and nails are still owed
    assert_eq!(
        quest_cond(&world, 3001, q),
        Some(28),
        "a single finished reagent must not send the player back to Casian"
    );
    inject(&mut world, 3001, 0x0214_0006, 2718, 4);
    kill(&mut world, 20552); // Fettered Soul's Ichor → 5
    assert_eq!(quest_cond(&world, 3001, q), Some(28));
    inject(&mut world, 3001, 0x0214_0007, 2719, 4);
    kill(&mut world, 20567); // Gargoyle's Nail → 5: the set completes (32), cond 29
    assert_eq!(quest_cond(&world, 3001, q), Some(29));
    ev(&mut world, casian, "30612-07.html"); // → Scripture Chapter 4, cond 30
    assert_eq!(item_count(&world, 3001, 2709), 1, "Scripture Chapter 4");
    assert_eq!(quest_cond(&world, 3001, q), Some(30));
    ev(&mut world, cronos, "30610-14.html"); // → Symbol of Cronos, cond 31
    assert_eq!(item_count(&world, 3001, 2720), 1, "Symbol of Cronos");
    assert_eq!(quest_cond(&world, 3001, q), Some(31));
    // --- Completion at Mirien ---
    let a = item_count(&world, 3001, 57);
    talk(&mut world, mirien);
    assert_eq!(
        item_count(&world, 3001, 2674),
        1,
        "Mark of the Scholar awarded"
    );
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 319628,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(31),
        "one-time quest finished"
    );
}
