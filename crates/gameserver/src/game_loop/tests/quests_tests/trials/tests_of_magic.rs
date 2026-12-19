//! Q00226-Q00229 — the third class tests for the mystic classes: Healer,
//! Reformer, Magus and Witchcraft.

use super::super::*;

#[test]
fn quest_q00228_test_of_magus() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = (2841..=2863).map(|id| (id, "Q228", true)).collect();
    items.push((2840, "Mark of Magus", false));
    add_quest_items(&mut world, &items);
    for id in [
        27095, 27096, 27097, 20564, 20565, 20566, 27098, 20145, 20176, 20553, 20157,
    ] {
        register_npc(&mut world, id, "Monster", 40);
    }
    let rukal = NPC_OID;
    let parina = NPC_OID + 1;
    let casian = NPC_OID + 2;
    let earth = NPC_OID + 3;
    let flame = NPC_OID + 4;
    let sylph = NPC_OID + 5;
    let undine = NPC_OID + 6;
    for (oid, npc) in [
        (rukal, 30629),
        (parina, 30391),
        (casian, 30612),
        (earth, 30409),
        (flame, 30411),
        (sylph, 30412),
        (undine, 30413),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 11; // Wizard
    }
    let q = "Q00228_TestOfMagus";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 30, 40, 3001, 30, 0);
    talk(&mut world, rukal);
    ev(&mut world, rukal, "ACCEPT");
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    talk(&mut world, parina);
    ev(&mut world, parina, "30391-02.html"); // → Parina's Letter, cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    talk(&mut world, casian);
    ev(&mut world, casian, "30612-02.html"); // → Lilac Charm, cond 3
    assert_eq!(item_count(&world, 3001, 2843), 1, "Lilac Charm");
    assert_eq!(quest_cond(&world, 3001, q), Some(3));
    kill(&mut world, 27095); // Phantasm → Golden Seed 1
    kill(&mut world, 27096); // Nightmare → Golden Seed 2
    kill(&mut world, 27097); // Darkling → Golden Seed 3, cond 4
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    talk(&mut world, rukal);
    ev(&mut world, rukal, "30629-10.html"); // seeds → Score of Elements, cond 5
    assert_eq!(item_count(&world, 3001, 2847), 1, "Score of Elements");
    assert_eq!(quest_cond(&world, 3001, q), Some(5));
    // --- Earth (Serpent) ---
    talk(&mut world, earth);
    ev(&mut world, earth, "30409-03.html"); // Serpent Charm
    inject(&mut world, 3001, 0x0228_0000, 2853, 9);
    kill(&mut world, 20564); // Monstereye → 10 shells
    inject(&mut world, 3001, 0x0228_0001, 2854, 9);
    kill(&mut world, 20565); // Stolen Golem → 10 powder
    inject(&mut world, 3001, 0x0228_0002, 2855, 9);
    kill(&mut world, 20566); // Iron Golem → 10 scrap
    talk(&mut world, earth); // → Tone of Earth
    assert_eq!(item_count(&world, 3001, 2859), 1, "Tone of Earth");
    // --- Fire (Salamander) ---
    talk(&mut world, flame); // gives Salamander Charm
    inject(&mut world, 3001, 0x0228_0003, 2849, 4);
    world.force_roll(0);
    kill(&mut world, 27098); // Ghost Fire → 5 crystals
    talk(&mut world, flame); // → Tone of Fire
    assert_eq!(item_count(&world, 3001, 2857), 1, "Tone of Fire");
    // --- Wind (Sylph) ---
    talk(&mut world, sylph);
    ev(&mut world, sylph, "30412-02.html"); // Sylph Charm
    inject(&mut world, 3001, 0x0228_0004, 2850, 19);
    kill(&mut world, 20145); // Harpy → 20 feathers
    inject(&mut world, 3001, 0x0228_0005, 2851, 9);
    world.force_roll(0);
    kill(&mut world, 20176); // Wyrm → 10 wingbone
    inject(&mut world, 3001, 0x0228_0006, 2852, 9);
    world.force_roll(0);
    kill(&mut world, 20553); // Windsus → 10 mane
    talk(&mut world, sylph); // → Tone of Wind
    assert_eq!(item_count(&world, 3001, 2858), 1, "Tone of Wind");
    // --- Water (Undine): the fourth tone → cond 6 ---
    talk(&mut world, undine); // gives Undine Charm
    inject(&mut world, 3001, 0x0228_0007, 2848, 19);
    kill(&mut world, 20157); // Marsh Stakato → 20 drops
    talk(&mut world, undine); // → Tone of Water, cond 6
    assert_eq!(item_count(&world, 3001, 2856), 1, "Tone of Water");
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    // --- Completion ---
    let a = item_count(&world, 3001, 57);
    talk(&mut world, rukal);
    assert_eq!(item_count(&world, 3001, 2840), 1, "Mark of Magus awarded");
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 372154,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(6),
        "one-time quest finished"
    );
}

#[test]
fn quest_q00229_test_of_witchcraft() {
    let (mut world, _db, _l) = quest_test_world();
    let mut items: Vec<(i32, &str, bool)> = (3308..=3335).map(|id| (id, "Q229", true)).collect();
    items.push((3029, "Sword of Binding", true));
    items.push((3307, "Mark of Witchcraft", false));
    add_quest_items(&mut world, &items);
    for id in [20557, 20565, 20577, 20601, 27099, 27100, 27101] {
        register_npc_hp(&mut world, id, "Monster", 40, 100_000.0);
    }
    let orim = NPC_OID;
    let alexandria = NPC_OID + 1;
    let iker = NPC_OID + 2;
    let kaira = NPC_OID + 3;
    let lara = NPC_OID + 4;
    let nestle = NPC_OID + 5;
    let leopold = NPC_OID + 6;
    let vasper = NPC_OID + 7;
    let vadin = NPC_OID + 8;
    let evert = NPC_OID + 9;
    for (oid, npc) in [
        (orim, 30630),
        (alexandria, 30098),
        (iker, 30110),
        (kaira, 30476),
        (lara, 30063),
        (nestle, 30314),
        (leopold, 30435),
        (vasper, 30417),
        (vadin, 30188),
        (evert, 30633),
    ] {
        add_test_npc(&mut world, oid, npc, "Folk", 40, 100, 0, 0);
    }
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.level = 40;
        p.class_id = 11; // Wizard
    }
    let q = "Q00229_TestOfWitchcraft";
    let ev = |w: &mut World, npc: i32, e: &str| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q} {e}")));
    };
    let talk = |w: &mut World, npc: i32| {
        handle_request_bypass_to_server(w, 1, &bypass_body(&format!("npc_{npc}_Quest {q}")));
    };
    let mut kill = mob_killer(NPC_OID + 40, 40, 3001, 30, 0);
    talk(&mut world, orim);
    ev(&mut world, orim, "ACCEPT");
    assert_eq!(quest_cond(&world, 3001, q), Some(1));
    talk(&mut world, alexandria);
    ev(&mut world, alexandria, "30098-03.htm"); // Diagram → Alexandria's Book, cond 2
    assert_eq!(quest_cond(&world, 3001, q), Some(2));
    // Gem 1 (Iker): 20 each of three reagents.
    ev(&mut world, iker, "30110-03.htm"); // Iker's List
    inject(&mut world, 3001, 0x0229_0000, 3311, 19); // dire wyrm fang
    kill(&mut world, 20557); // +1 → 20
    inject(&mut world, 3001, 0x0229_0001, 3313, 20); // golem heartstone
    inject(&mut world, 3001, 0x0229_0002, 3312, 20); // leto charm
    talk(&mut world, iker); // → Aklantoth 1st Gem
    assert_eq!(item_count(&world, 3001, 3317), 1, "Aklantoth 1st Gem");
    // Gem 2 (Kaira)
    ev(&mut world, kaira, "30476-02.htm");
    assert_eq!(item_count(&world, 3001, 3318), 1, "Aklantoth 2nd Gem");
    // Gem 3 (Lara → Nameless Revenant)
    ev(&mut world, lara, "30063-02.htm"); // Lara's Memo
    kill(&mut world, 27099); // Nameless Revenant → 3rd Gem
    assert_eq!(item_count(&world, 3001, 3319), 1, "Aklantoth 3rd Gem");
    // Gems 4-6 (Nestle/Leopold → Skeletal Mercenary)
    ev(&mut world, nestle, "30314-02.htm"); // Nestle's Memo
    ev(&mut world, leopold, "30435-02.htm"); // Leopold's Journal
    kill(&mut world, 27100); // 4th Gem
    kill(&mut world, 27100); // 5th Gem
    kill(&mut world, 27100); // 6th Gem → cond 3
    assert_eq!(item_count(&world, 3001, 3322), 1, "Aklantoth 6th Gem");
    assert_eq!(quest_cond(&world, 3001, q), Some(3));
    // Orim forges the First Brimstone and summons Zeruel.
    talk(&mut world, orim);
    ev(&mut world, orim, "30630-14.htm"); // gems → First Brimstone, cond 4
    assert_eq!(item_count(&world, 3001, 3323), 1, "First Brimstone");
    assert_eq!(quest_cond(&world, 3001, q), Some(4));
    // Driving Zeruel off (attack while holding the brimstone) → cond 5.
    add_test_npc(&mut world, NPC_OID + 20, 27101, "Monster", 40, 40, 0, 0);
    combat::npc_receive_damage(&mut world, NPC_OID + 20, 3001, 10.0, false);
    assert_eq!(
        quest_cond(&world, 3001, q),
        Some(5),
        "Zeruel driven off → cond 5"
    );
    talk(&mut world, orim);
    ev(&mut world, orim, "30630-16.htm"); // → Orim's Instructions + two letters, cond 6
    assert_eq!(quest_cond(&world, 3001, q), Some(6));
    // Sword of Binding path.
    ev(&mut world, vasper, "30417-03.htm"); // 1st Letter → Sir Vasper's Letter
    talk(&mut world, vadin); // Vasper's Letter → Vadin's Crucifix
    assert_eq!(item_count(&world, 3001, 3328), 1, "Vadin's Crucifix");
    inject(&mut world, 3001, 0x0229_0003, 3329, 19); // 19 Tamlin amulets
    world.force_roll(0); // roll(100)=0 < 50 → drop
    kill(&mut world, 20601); // +1 → 20
    talk(&mut world, vadin); // amulets → Vadin's Sanctions
    assert_eq!(item_count(&world, 3001, 3330), 1, "Vadin's Sanctions");
    talk(&mut world, vasper); // Sanctions → Sword of Binding
    assert_eq!(item_count(&world, 3001, 3029), 1, "Sword of Binding");
    // Soultrap Crystal path → cond 7.
    ev(&mut world, iker, "30110-08.htm"); // 2nd Letter → Soultrap Crystal, cond 7
    assert_eq!(item_count(&world, 3001, 3332), 1, "Soultrap Crystal");
    assert_eq!(quest_cond(&world, 3001, q), Some(7));
    talk(&mut world, orim); // cond 8
    assert_eq!(quest_cond(&world, 3001, q), Some(8));
    // Evert summons Zeruel for the binding.
    ev(&mut world, evert, "30633-02.htm"); // → Second Brimstone, cond 9
    assert_eq!(item_count(&world, 3001, 3335), 1, "Second Brimstone");
    assert_eq!(quest_cond(&world, 3001, q), Some(9));
    // Bind Zeruel with a killing blow from the Sword of Binding.
    equip_weapon_row(&mut world, 3001, 3029);
    for (obj, item) in [
        (0x0229_0004, 3324),
        (0x0229_0005, 3335),
        (0x0229_0006, 3029),
        (0x0229_0007, 3332),
    ] {
        inject(&mut world, 3001, obj, item, 1); // instructions, brimstone2, sword, soultrap
    }
    kill(&mut world, 27101); // Zeruel (sword-struck) → Zeruel Bind Crystal, cond 10
    assert_eq!(item_count(&world, 3001, 3334), 1, "Zeruel Bind Crystal");
    assert_eq!(quest_cond(&world, 3001, q), Some(10));
    // --- Completion at Orim ---
    let a = item_count(&world, 3001, 57);
    talk(&mut world, orim);
    ev(&mut world, orim, "30630-22.htm");
    assert_eq!(
        item_count(&world, 3001, 3307),
        1,
        "Mark of Witchcraft awarded"
    );
    assert_eq!(
        item_count(&world, 3001, 57),
        a + 372154,
        "final adena reward"
    );
    assert_ne!(
        quest_cond(&world, 3001, q),
        Some(10),
        "one-time quest finished"
    );
}
