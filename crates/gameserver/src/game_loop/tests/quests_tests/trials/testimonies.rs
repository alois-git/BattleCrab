//! Q00217-Q00221 — the second class testimonies: Trust, Life, Fate, Glory
//! and Prosperity.

use super::*;

const HUMAN: i32 = 0;
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;

#[test]
fn quest_q00220_testimony_of_glory() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = (3204..=3237).map(|id| (id, "Q220", true)).collect();
    items.push((3203, "Mark of Glory", false));
    add_quest_items(&mut world, &items);
    for id in [
        20563, 20192, 20550, 20583, 20601, 20778, 27080, 27081, 27082, 27083, 27086,
    ] {
        register_npc_hp(&mut world, id, "Monster", 40, 100_000.0);
    }
    let vokian = NPC_OID;
    let chianta = NPC_OID + 1;
    let kasman = NPC_OID + 2;
    let manakia = NPC_OID + 3;
    let driko = NPC_OID + 4;
    let burai = NPC_OID + 5;
    let harak = NPC_OID + 6;
    let voltar = NPC_OID + 7;
    let kepra = NPC_OID + 8;
    let tanapi = NPC_OID + 9;
    let kakai = NPC_OID + 10;
    for (oid, npc) in [
        (vokian, 30514),
        (chianta, 30642),
        (kasman, 30501),
        (manakia, 30515),
        (driko, 30619),
        (burai, 30617),
        (harak, 30618),
        (voltar, 30615),
        (kepra, 30616),
        (tanapi, 30571),
        (kakai, 30565),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 45; // Orc Raider
        p.race = 3; // Orc
    }
    world
        .data
        .categories
        .insert_for_test("ORC_2ND_GROUP", &[45]);
    let q = "Q00220_TestimonyOfGlory";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 40, 40, 3001, 30, 0);
    talk(&mut world, vokian);
    ev(&mut world, vokian, "ACCEPT");
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    // Vokian's three subjugation reagents → cond 2.
    inject(&mut world, 3001, 0x0220_0000, 3205, 9);
    kill(&mut world, 20563); // Manashen shard → 10
    inject(&mut world, 3001, 0x0220_0001, 3206, 9);
    kill(&mut world, 20192); // Tyrant talon → 10
    inject(&mut world, 3001, 0x0220_0002, 3207, 9);
    kill(&mut world, 20550); // Basilisk fang → 10, cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    talk(&mut world, vokian); // → Order2 + Necklace of Authority, cond 3
    assert_eq!(item_count(&world, 3001, 3209), 1, "Necklace of Authority");
    assert_eq!(quest_cond(&world, 3001, q), Some(3));
    talk(&mut world, chianta);
    ev(&mut world, chianta, "30642-03.html"); // → Chianta's 1st Order, cond 4
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    // --- Five scepter legs ---
    // Vuku (Driko): letter → contract → 30 husks
    ev(&mut world, kasman, "30501-02.html"); // Kasman's 1st Letter
    ev(&mut world, driko, "30619-03.html"); // → Driko's Contract
    inject(&mut world, 3001, 0x0220_0003, 3234, 30); // 30 stakato drone husks
    talk(&mut world, driko); // → Scepter of Vuku
    assert_eq!(item_count(&world, 3001, 3213), 1, "Scepter of Vuku");
    // Turek (Burai): letter → glove → 2 makum heads
    ev(&mut world, kasman, "30501-05.html"); // Kasman's 2nd Letter
    ev(&mut world, burai, "30617-03.html"); // → Glove of Burai
    kill(&mut world, 27083); // Makum head 1
    kill(&mut world, 27083); // Makum head 2
    talk(&mut world, burai); // → Scepter of Turek
    assert_eq!(item_count(&world, 3001, 3214), 1, "Scepter of Turek");
    // Tunath (Harak): letter → scepter directly
    ev(&mut world, kasman, "30501-08.html"); // Kasman's 3rd Letter
    ev(&mut world, harak, "30618-03.html"); // → Scepter of Tunath
    assert_eq!(item_count(&world, 3001, 3215), 1, "Scepter of Tunath");
    // Breka (Voltar): letter → glove → Pashika + Vultus heads
    ev(&mut world, manakia, "30515-04.html"); // Manakia's 1st Letter
    ev(&mut world, voltar, "30615-04.html"); // → Glove of Voltar
    kill(&mut world, 27080); // Pashika's Head
    kill(&mut world, 27081); // Vultus's Head
    talk(&mut world, voltar); // → Scepter of Breka
    assert_eq!(item_count(&world, 3001, 3211), 1, "Scepter of Breka");
    // Enku (Kepra): letter → glove → 4 Enku heads (fifth scepter → cond 5)
    ev(&mut world, manakia, "30515-05.html"); // Manakia's 2nd Letter
    ev(&mut world, kepra, "30616-04.html"); // → Glove of Kepra
    for _ in 0..4 {
        kill(&mut world, 27082); // Enku overlord heads
    }
    talk(&mut world, kepra); // → Scepter of Enku, cond 5
    assert_eq!(item_count(&world, 3001, 3212), 1, "Scepter of Enku");
    assert_eq!(quest_cond(&world, 3001, q), Some(5));
    // Chianta assembles the scepters → 3rd Order.
    talk(&mut world, chianta);
    ev(&mut world, chianta, "30642-07.html"); // scepters → Chianta's 3rd Order, cond 6
    assert_eq!(item_count(&world, 3001, 3217), 1, "Chianta's 3rd Order");
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    // Timak heads + Tamlin skulls → cond 7 (via Tamlin, per the faithful bug).
    inject(&mut world, 3001, 0x0220_0004, 3219, 19); // timak heads
    kill(&mut world, 20583); // → 20
    inject(&mut world, 3001, 0x0220_0005, 3218, 19); // tamlin skulls
    kill(&mut world, 20601); // → 20, cond 7
    assert_eq!(quest_cond(&world, 3001, q), Some(7));
    talk(&mut world, chianta); // → Scepter Box, cond 8
    assert_eq!(item_count(&world, 3001, 3220), 1, "Scepter Box");
    assert_eq!(quest_cond(&world, 3001, q), Some(8));
    talk(&mut world, tanapi);
    ev(&mut world, tanapi, "30571-03.html"); // → Tanapi's Order, cond 9
    assert_eq!(quest_cond(&world, 3001, q), Some(9));
    // Ragna summons the Revenant; slay it for the Scepter of Tantos.
    kill(&mut world, 20778); // Ragna → spawns Revenant
    assert!(
        !npcs_of(&mut world, 27086).is_empty(),
        "Revenant of Tantos conjured"
    );
    kill(&mut world, 27086); // Revenant → Scepter of Tantos, cond 10
    assert_eq!(item_count(&world, 3001, 3236), 1, "Scepter of Tantos");
    assert_eq!(quest_cond(&world, 3001, q), Some(10));
    talk(&mut world, tanapi); // → Ritual Box, cond 11
    assert_eq!(item_count(&world, 3001, 3237), 1, "Ritual Box");
    assert_eq!(quest_cond(&world, 3001, q), Some(11));
    // --- Completion at Kakai ---
    let a = item_count(&world, 3001, 57);
    talk(&mut world, kakai);
    assert_eq!(item_count(&world, 3001, 3203), 1, "Mark of Glory awarded");
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 262720,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(11),
        "one-time quest finished"
    );
}

#[test]
fn quest_q00221_testimony_of_prosperity() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = (3239..=3275).map(|id| (id, "Q221", true)).collect();
    items.push((3023, "Recipe Titan Key", true));
    items.push((3030, "Key of Titan", true));
    items.push((3428, "Crystal Brooch", true));
    items.push((3238, "Mark of Prosperity", false));
    items.push((1867, "Animal Skin", false));
    add_quest_items(&mut world, &items);
    for id in [20154, 20228, 20157, 20231, 20233] {
        register_npc(&mut world, id, "Monster", 40);
    }
    let n = |i| NPC_OID + i;
    let (parman, wilford, lilith, bright, lockirin, shari, mion, toma) =
        (n(0), n(1), n(2), n(3), n(4), n(5), n(6), n(7));
    let (spiron, balanki, keef, filaur, arin, maryse, bolter, torocco) =
        (n(8), n(9), n(10), n(11), n(12), n(13), n(14), n(15));
    let (piotur, emily, nikola, boxt) = (n(16), n(17), n(18), n(19));
    for (oid, npc) in [
        (parman, 30104),
        (wilford, 30005),
        (lilith, 30368),
        (bright, 30466),
        (lockirin, 30531),
        (shari, 30517),
        (mion, 30519),
        (toma, 30556),
        (spiron, 30532),
        (balanki, 30533),
        (keef, 30534),
        (filaur, 30535),
        (arin, 30536),
        (maryse, 30553),
        (bolter, 30554),
        (torocco, 30555),
        (piotur, 30597),
        (emily, 30620),
        (nikola, 30621),
        (boxt, 30622),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 54; // Scavenger
        p.race = 4; // Dwarf
    }
    world
        .data
        .categories
        .insert_for_test("DWARF_2ND_GROUP", &[54]);
    let q = "Q00221_TestimonyOfProsperity";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 40, 40, 3001, 30, 0);
    talk(&mut world, parman);
    ev(&mut world, parman, "ACCEPT");
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    // --- Proof 1: Blessed Seed ---
    ev(&mut world, piotur, "30597-02.html");
    assert_eq!(item_count(&world, 3001, 3242), 1, "Blessed Seed");
    // --- Proof 2: Lilith's Elven Wafer ---
    ev(&mut world, wilford, "30005-04.html"); // Crystal Brooch
    ev(&mut world, lilith, "30368-03.html"); // → Lilith's Elven Wafer
    assert_eq!(item_count(&world, 3001, 3244), 1, "Lilith's Elven Wafer");
    // --- Proof 3: Emily's Recipe ---
    ev(&mut world, bright, "30466-03.html"); // Bright's List
    inject(&mut world, 3001, 0x0221_0000, 3265, 19);
    kill(&mut world, 20154); // Mandragora petal → 20
    inject(&mut world, 3001, 0x0221_0001, 3266, 9);
    kill(&mut world, 20228); // Crimson moss → 10
    talk(&mut world, bright); // → Mandragora Bouquet
    assert_eq!(item_count(&world, 3001, 3267), 1, "Mandragora Bouquet");
    ev(&mut world, emily, "30620-03.html"); // → Emily's Recipe
    assert_eq!(item_count(&world, 3001, 3243), 1, "Emily's Recipe");
    // --- Proof 4: Old Account Book (five guild contributions) ---
    ev(&mut world, lockirin, "30531-03.html"); // license + 5 notices
    // Receipt 1 (Spiron/Shari)
    talk(&mut world, spiron); // takes 1st notice
    talk(&mut world, shari); // Contribution of Shari
    talk(&mut world, spiron); // → Receipt 1st
    assert_eq!(item_count(&world, 3001, 3258), 1, "Receipt 1st");
    // Receipt 2 (Balanki/Mion+Maryse)
    talk(&mut world, balanki); // takes 2nd notice
    talk(&mut world, mion); // Contribution of Mion
    talk(&mut world, maryse); // Maryse's Request
    inject(&mut world, 3001, 0x0221_0002, 1867, 10); // 10 animal skin
    talk(&mut world, maryse); // → Contribution of Maryse
    talk(&mut world, balanki); // → Receipt 2nd
    assert_eq!(item_count(&world, 3001, 3259), 1, "Receipt 2nd");
    // Receipt 3 (Keef/Torocco, 5000 adena)
    talk(&mut world, keef); // takes 3rd notice
    ev(&mut world, torocco, "30555-02.html"); // Procuration of Torocco
    inject(&mut world, 3001, 0x0221_0003, 57, 5000);
    ev(&mut world, keef, "30534-03a.html"); // 5000 adena → Receipt 3rd
    assert_eq!(item_count(&world, 3001, 3260), 1, "Receipt 3rd");
    // Receipt 4 (Filaur/Bolter)
    talk(&mut world, filaur); // takes 4th notice
    talk(&mut world, bolter); // Receipt of Bolter
    talk(&mut world, filaur); // → Receipt 4th
    assert_eq!(item_count(&world, 3001, 3261), 1, "Receipt 4th");
    // Receipt 5 (Arin/Toma)
    talk(&mut world, arin); // takes 5th notice
    talk(&mut world, toma); // Contribution of Toma
    talk(&mut world, arin); // → Receipt 5th
    assert_eq!(item_count(&world, 3001, 3262), 1, "Receipt 5th");
    talk(&mut world, lockirin); // 5 receipts → Old Account Book, cond 2
    assert_eq!(item_count(&world, 3001, 3241), 1, "Old Account Book");
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    // --- Parman: First Ring → Second Ring ---
    talk(&mut world, parman);
    ev(&mut world, parman, "30104-08.html"); // → Ring 2nd + Parman's Letter, cond 4
    assert_eq!(
        item_count(&world, 3001, 3240),
        1,
        "Second Ring of Testimony"
    );
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    // --- Phase 2: Key of Titan ---
    talk(&mut world, nikola);
    ev(&mut world, nikola, "30621-04.html"); // → Clay Dough, cond 5
    assert_eq!(quest_cond(&world, 3001, q), Some(5));
    talk(&mut world, boxt);
    ev(&mut world, boxt, "30622-02.html"); // → Pattern of Keyhole, cond 6
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    talk(&mut world, nikola); // → Recipe + Nikola's List, cond 7
    assert_eq!(item_count(&world, 3001, 3272), 1, "Nikola's List");
    assert_eq!(quest_cond(&world, 3001, q), Some(7));
    inject(&mut world, 3001, 0x0221_0004, 3273, 19);
    kill(&mut world, 20157); // Stakato shell → 20
    inject(&mut world, 3001, 0x0221_0005, 3274, 9);
    kill(&mut world, 20231); // Toad lord sac → 10
    inject(&mut world, 3001, 0x0221_0006, 3275, 9);
    kill(&mut world, 20233); // Marsh spider thorn → 10, cond 8
    assert_eq!(quest_cond(&world, 3001, q), Some(8));
    inject(&mut world, 3001, 0x0221_0007, 3030, 1); // crafted Key of Titan
    talk(&mut world, boxt);
    ev(&mut world, boxt, "30622-04.html"); // key → Maphr's Tablet Fragment, cond 9
    assert_eq!(item_count(&world, 3001, 3245), 1, "Maphr's Tablet Fragment");
    assert_eq!(quest_cond(&world, 3001, q), Some(9));
    // --- Completion at Parman ---
    let a = item_count(&world, 3001, 57);
    talk(&mut world, parman);
    assert_eq!(
        item_count(&world, 3001, 3238),
        1,
        "Mark of Prosperity awarded"
    );
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 217682,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(9),
        "one-time quest finished"
    );
}

#[test]
fn q00217_testimony_of_trust() {
    const Q: &str = "Q00217_TestimonyOfTrust";
    let mut items = quest_rows(&(2735..=2761).collect::<Vec<_>>());
    items.extend([(2734, "Mark of Trust", false), (7562, "Dimensional Diamond", false)]);
    let (mut w, mut rx, n) = setup(
        36,
        &items,
        &[30191, 30154, 30358, 30464, 30657, 30565, 30515, 30531, 30621, 30031],
    );
    let [hollint, asterios, thifiell, clayton, seresin, kakai, manakia, lockirin, nikola, biotin] = n[..] else {
        unreachable!()
    };
    talk_page!(w, rx, hollint, Q, "30191-01a.htm");
    set_first_occupation(&mut w, 4); // KNIGHT
    set_race(&mut w, ELF);
    talk_page!(w, rx, hollint, Q, "30191-02.htm");
    set_race(&mut w, HUMAN);
    talk_page!(w, rx, hollint, Q, "30191-01.htm");
    set_level(&mut w, 37);
    talk_page!(w, rx, hollint, Q, "30191-03.htm");
    event_page!(w, rx, hollint, Q, "30191-04.htm", "30191-04.htm");
    assert_eq!((item_count(&w, PLAYER, 2735), item_count(&w, PLAYER, 2736)), (1, 1));
    talk_page!(w, rx, asterios, Q, "30154-01.htm");
    event_page!(w, rx, asterios, Q, "30154-03.htm", "30154-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // A Dryad calls Actea 33 % of the time (spawned with a random offset).
    register_npc(&mut w, 27121, "Monster", 40);
    kill_with(&mut w, 20013, &[33]);
    assert!(npcs_of(&mut w, 27121).is_empty());
    drain(&mut rx);
    kill_with(&mut w, 20013, &[32, 0, 0, 0, 0]);
    assert_eq!(npcs_of(&mut w, 27121).len(), 1);
    assert!(sound_names(&drain(&mut rx)).iter().any(|s| s == "ItemSound.quest_before_battle"));
    kill_with(&mut w, 27121, &[]);
    assert_eq!(item_count(&w, PLAYER, 2747), 1, "seed of verdure");
    kill_with(&mut w, 27120, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, asterios, Q, "30154-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2741), 1, "scroll of elf trust");
    talk_page!(w, rx, thifiell, Q, "30358-01.htm");
    event_page!(w, rx, thifiell, Q, "30358-02.htm", "30358-02.htm");
    talk_page!(w, rx, clayton, Q, "30464-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    // Ten of each part turn into the product; the third product → cond 7.
    for (part, mob, product) in [(2751, 20157, 2754), (2750, 20082, 2753), (2749, 20550, 2752)] {
        give(&mut w, part, 9);
        kill_with(&mut w, mob, &[]);
        assert_eq!((item_count(&w, PLAYER, part), item_count(&w, PLAYER, product)), (0, 1));
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, clayton, Q, "30464-03.htm");
    talk_page!(w, rx, thifiell, Q, "30358-03.htm");
    talk_page!(w, rx, hollint, Q, "30191-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    // Seresin wants level 38.
    talk_page!(w, rx, seresin, Q, "30657-01.htm");
    event_page!(w, rx, seresin, Q, "30657-03.htm", "30657-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    set_level(&mut w, 38);
    event_page!(w, rx, seresin, Q, "30657-03.htm", "30657-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, kakai, Q, "30565-01.htm");
    event_page!(w, rx, kakai, Q, "30565-02.htm", "30565-02.htm");
    talk_page!(w, rx, manakia, Q, "30515-01.htm");
    event_page!(w, rx, manakia, Q, "30515-02.htm", "30515-02.htm");
    give(&mut w, 2756, 9);
    kill_with(&mut w, 20553, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    kill_with(&mut w, 20553, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, manakia, Q, "30515-04.htm");
    talk_page!(w, rx, kakai, Q, "30565-04.htm");
    talk_page!(w, rx, lockirin, Q, "30531-01.htm");
    event_page!(w, rx, lockirin, Q, "30531-02.htm", "30531-02.htm");
    talk_page!(w, rx, nikola, Q, "30621-01.htm");
    event_page!(w, rx, nikola, Q, "30621-02.htm", "30621-02.htm");
    give(&mut w, 2761, 9);
    kill_with(&mut w, 20213, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(20));
    talk_page!(w, rx, nikola, Q, "30621-04.htm");
    talk_page!(w, rx, lockirin, Q, "30531-04.htm");
    talk_page!(w, rx, hollint, Q, "30191-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(23));
    talk_page!(w, rx, biotin, Q, "30031-01.htm");
    assert_eq!(item_count(&w, PLAYER, 2734), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 16);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00218_testimony_of_life() {
    const Q: &str = "Q00218_TestimonyOfLife";
    let mut items = quest_rows(&(3141..=3171).chain([3026]).collect::<Vec<_>>());
    items.extend([(3140, "Mark of Life", false), (7562, "Dimensional Diamond", false)]);
    let (mut w, mut rx, n) = setup(36, &items, &[30460, 30154, 30371, 30300, 30419, 30375, 30655]);
    let [cardien, asterios, thalia, pushkin, arkenia, adonius, isael] = n[..] else { unreachable!() };
    talk_page!(w, rx, cardien, Q, "30460-01.htm");
    set_race(&mut w, ELF);
    talk_page!(w, rx, cardien, Q, "30460-02.htm");
    set_level(&mut w, 37);
    set_class(&mut w, 18); // ELVEN_FIGHTER: no occupation yet
    talk_page!(w, rx, cardien, Q, "30460-02.htm");
    event(&mut w, &mut rx, Q, "30460-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_first_occupation(&mut w, 19); // ELVEN_KNIGHT
    talk_page!(w, rx, cardien, Q, "30460-03.htm");
    event_page!(w, rx, cardien, Q, "30460-04.htm", "30460-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, asterios, Q, "30154-01.htm");
    event_page!(w, rx, asterios, Q, "30154-07.htm", "30154-07.htm");
    talk_page!(w, rx, thalia, Q, "30371-01.htm");
    event_page!(w, rx, thalia, Q, "30371-03.htm", "30371-03.htm");
    talk_page!(w, rx, pushkin, Q, "30300-01.htm");
    event_page!(w, rx, pushkin, Q, "30300-06.htm", "30300-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    give(&mut w, 3161, 9);
    give(&mut w, 3163, 20);
    give(&mut w, 3162, 20);
    kill_with(&mut w, 20550, &[1]);
    assert_eq!(item_count(&w, PLAYER, 3161), 9, "getRandomBoolean missed");
    kill_with(&mut w, 20550, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, pushkin, Q, "30300-08.htm");
    event_page!(w, rx, pushkin, Q, "30300-10.htm", "30300-10.htm");
    talk_page!(w, rx, thalia, Q, "30371-06.htm");
    talk_page!(w, rx, arkenia, Q, "30419-01.htm");
    event_page!(w, rx, arkenia, Q, "30419-04.htm", "30419-04.htm");
    talk_page!(w, rx, adonius, Q, "30375-01.htm");
    event_page!(w, rx, adonius, Q, "30375-02.htm", "30375-02.htm");
    give(&mut w, 3164, 20);
    give(&mut w, 3165, 19);
    kill_with(&mut w, 20145, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, adonius, Q, "30375-04.htm");
    talk_page!(w, rx, arkenia, Q, "30419-06.htm");
    talk_page!(w, rx, thalia, Q, "30371-09.htm");
    // Below 38, Thalia keeps the player waiting with her instructions.
    event_page!(w, rx, thalia, Q, "30371-11.htm", "30371-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(13));
    talk_page!(w, rx, thalia, Q, "30371-12.htm");
    set_level(&mut w, 38);
    talk_page!(w, rx, thalia, Q, "30371-13.htm");
    talk_page!(w, rx, isael, Q, "30655-01.htm");
    event_page!(w, rx, isael, Q, "30655-02.htm", "30655-02.htm");
    // Leto warriors hand out Talin's pieces in order; with all six → cond 16.
    for id in 3166..=3170 {
        give(&mut w, id, 1);
    }
    kill_with(&mut w, 20581, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3171), 1);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    kill_with(&mut w, 20582, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16));
    talk_page!(w, rx, isael, Q, "30655-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3026), 1, "Talin's spear");
    talk_page!(w, rx, thalia, Q, "30371-16.htm");
    // The unicorn only yields its tears to Talin's spear.
    kill_with(&mut w, 27077, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    equip_weapon_row(&mut w, PLAYER, 3026);
    kill_with(&mut w, 27077, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
    assert_eq!(item_count(&w, PLAYER, 3159), 1);
    talk_page!(w, rx, thalia, Q, "30371-18.htm");
    talk_page!(w, rx, asterios, Q, "30154-09.htm");
    talk_page!(w, rx, cardien, Q, "30460-07.htm");
    assert_eq!(item_count(&w, PLAYER, 3140), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 16);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00219_testimony_of_fate() {
    const Q: &str = "Q00219_TestimonyOfFate";
    let mut items = quest_rows(&(3173..=3202).collect::<Vec<_>>());
    items.extend([(3172, "Mark of Fate", false), (7562, "Dimensional Diamond", false)]);
    let (mut w, mut rx, n) = setup(
        37,
        &items,
        &[30476, 30614, 30463, 30114, 30210, 30358, 30419, 31845, 31850],
    );
    let [kaira, metheus, ixia, roa, norman, thifiell, arkenia, pixy, treant] = n[..] else { unreachable!() };
    talk_page!(w, rx, kaira, Q, "30476-02.htm");
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, kaira, Q, "30476-01.htm");
    set_first_occupation(&mut w, 32); // PALUS_KNIGHT
    talk_page!(w, rx, kaira, Q, "30476-03.htm");
    event_page!(w, rx, kaira, Q, "30476-05.htm", "30476-05.htm");
    talk_page!(w, rx, metheus, Q, "30614-01.htm");
    kill_with(&mut w, 20144, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, metheus, Q, "30614-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, ixia, Q, "30463-01.htm");
    // Ixia's ingredients: getRandom(1000000) < CHANCES (Tyrant Kingpin 60 %).
    for id in [3180, 3178, 3182, 3179] {
        give(&mut w, id, 10);
    }
    give(&mut w, 3181, 9);
    kill_with(&mut w, 20193, &[600_000]);
    assert_eq!(item_count(&w, PLAYER, 3181), 9);
    kill_with(&mut w, 20193, &[599_999]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, ixia, Q, "30463-03.htm");
    talk_page!(w, rx, metheus, Q, "30614-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    // Kaira raises Alder's spirit where the player stands (off the origin).
    register_npc(&mut w, 30613, "Folk", 40);
    crate::game_loop::space::position::set_position(&mut w, PLAYER, (1, 0, 0));
    talk_page!(w, rx, kaira, Q, "30476-09.htm");
    let spirit = *npcs_of(&mut w, 30613).first().expect("Alder's spirit");
    talk_page!(w, rx, spirit, Q, "30613-01.htm");
    assert!(npcs_of(&mut w, 30613).is_empty());
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    talk_page!(w, rx, roa, Q, "30114-01.htm");
    event_page!(w, rx, roa, Q, "30114-04.htm", "30114-04.htm");
    talk_page!(w, rx, norman, Q, "30210-01.htm");
    talk_page!(w, rx, kaira, Q, "30476-11.htm");
    // Level 37: Kaira's instructions first.
    event_page!(w, rx, kaira, Q, "30476-12.htm", "30476-13.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    talk_page!(w, rx, kaira, Q, "30476-14.htm");
    set_level(&mut w, 38);
    talk_page!(w, rx, kaira, Q, "30476-12.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, thifiell, Q, "30358-01.htm");
    talk_page!(w, rx, arkenia, Q, "30419-01.htm");
    event_page!(w, rx, arkenia, Q, "30419-02.htm", "30419-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    // The pixy's garnet and skulls → red fairy dust.
    talk_page!(w, rx, pixy, Q, "31845-01.htm");
    event_page!(w, rx, pixy, Q, "31845-02.htm", "31845-02.htm");
    talk_page!(w, rx, pixy, Q, "31845-03.htm");
    for (skull, mob) in [(3194, 20554), (3195, 20600), (3196, 20270), (3197, 20582)] {
        give(&mut w, skull, 9);
        kill_with(&mut w, mob, &[]);
        assert_eq!(item_count(&w, PLAYER, skull), 10);
    }
    talk_page!(w, rx, pixy, Q, "31845-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3198), 1);
    // The treant's seed and a black willow leaf → sap.
    talk_page!(w, rx, treant, Q, "31850-01.htm");
    event_page!(w, rx, treant, Q, "31850-02.htm", "31850-02.htm");
    talk_page!(w, rx, treant, Q, "31850-03.htm");
    kill_with(&mut w, 27079, &[]);
    talk_page!(w, rx, treant, Q, "31850-04.htm");
    talk_page!(w, rx, arkenia, Q, "30419-04.htm");
    event_page!(w, rx, arkenia, Q, "30419-05.htm", "30419-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    talk_page!(w, rx, thifiell, Q, "30358-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3172), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 16);
    assert!(quest_completed(&w, PLAYER, Q));
}
