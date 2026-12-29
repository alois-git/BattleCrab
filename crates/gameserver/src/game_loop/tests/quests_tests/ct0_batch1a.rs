//! Tests of quests 2 to 20.

use super::*;

const HUMAN: i32 = 0;
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;
const ORC: i32 = 3;
const DWARF: i32 = 4;

fn player_exp(world: &World) -> i64 {
    world.objects.get_component::<Player>(&PLAYER).unwrap().exp
}

/// Place `ids` as Folk NPCs `NPC_OID`, `NPC_OID + 1`, … in talk range; their oids.
fn folks(world: &mut World, ids: &[i32]) -> Vec<i32> {
    ids.iter()
        .enumerate()
        .map(|(i, &id)| {
            let oid = NPC_OID + i as i32;
            add_test_npc(world, oid, id, "Folk", 50, 40 + 10 * i as i32, 0, 0);
            oid
        })
        .collect()
}

/// Talk to `npc` and, on the served page, click `ev`; the page of the click.
fn talk_then(world: &mut World, rx: &mut Rx, npc: i32, q: &str, ev: &str) -> Option<String> {
    talk(world, rx, npc, q);
    event(world, rx, q, ev)
}

// Q00002 What Women Want

const Q2: &str = "Q00002_WhatWomenWant";

fn q2_world(level: i32, race: i32) -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(level);
    set_level_race(&mut world, PLAYER, level, race);
    add_quest_items(
        &mut world,
        &[
            (1092, "Arujien's Letter", true),
            (1093, "Arujien's Letter", true),
            (1094, "Arujien's Letter", true),
            (689, "Poetry Book", true),
            (693, "Greenis's Letter", true),
            (113, "Mystic's Earring", false),
        ],
    );
    // Arujien, Mirabel, Herbiel, Greenis
    let npcs = folks(&mut world, &[30223, 30146, 30150, 30157]);
    (world, rx, npcs)
}

#[test]
fn q00002_full_chain_to_the_earring() {
    let (mut world, mut rx, n) = q2_world(2, ELF);
    let (arujien, mirabel, herbiel, greenis) = (n[0], n[1], n[2], n[3]);
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-02.htm", arujien))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q2, "30223-04.htm"),
        Some(page(Q2, "30223-04.htm", arujien))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q2), Some(1));
    assert_eq!(item_count(&world, PLAYER, 1092), 1);
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-05.htm", arujien))
    );
    assert_eq!(
        talk(&mut world, &mut rx, greenis, Q2),
        Some(page(Q2, "30157-01.htm", greenis))
    );

    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q2),
        Some(page(Q2, "30146-01.htm", mirabel))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q2), Some(2));
    assert_eq!(
        (
            item_count(&world, PLAYER, 1092),
            item_count(&world, PLAYER, 1093)
        ),
        (0, 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-06.htm", arujien))
    );

    assert_eq!(
        talk(&mut world, &mut rx, herbiel, Q2),
        Some(page(Q2, "30150-01.htm", herbiel))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q2), Some(3));
    assert_eq!(item_count(&world, PLAYER, 1094), 1);
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-07.htm", arujien))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q2, "30223-08.htm"),
        Some(page(Q2, "30223-08.htm", arujien))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q2), Some(4));
    assert_eq!(
        (
            item_count(&world, PLAYER, 1094),
            item_count(&world, PLAYER, 689)
        ),
        (0, 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-11.htm", arujien))
    );

    assert_eq!(
        talk(&mut world, &mut rx, greenis, Q2),
        Some(page(Q2, "30157-02.htm", greenis))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q2), Some(5));
    assert_eq!(
        talk(&mut world, &mut rx, greenis, Q2),
        Some(page(Q2, "30157-03.htm", greenis))
    );
    assert_eq!(
        talk(&mut world, &mut rx, arujien, Q2),
        Some(page(Q2, "30223-10.htm", arujien))
    );
    assert_eq!(item_count(&world, PLAYER, 113), 1, "mystic's earring");
    assert_eq!(item_count(&world, PLAYER, 693), 0);
    assert!(quest_completed(&world, PLAYER, Q2));
}

#[test]
fn q00002_adena_ending_and_the_race_gate() {
    let (mut world, mut rx, n) = q2_world(2, HUMAN);
    seed_started(&mut world, PLAYER, Q2, 3);
    inventory::add_inventory_item(&mut world, PLAYER, 1094, 1).unwrap();
    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(
        talk_then(&mut world, &mut rx, n[0], Q2, "30223-09.htm"),
        Some(page(Q2, "30223-09.htm", n[0]))
    );
    assert_eq!(item_count(&world, PLAYER, 57), adena + 450);
    assert_eq!(item_count(&world, PLAYER, 1094), 0);
    assert!(quest_completed(&world, PLAYER, Q2));

    let (mut world, mut rx, n) = q2_world(10, DARK_ELF);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q2),
        Some(page(Q2, "30223-00.htm", n[0]))
    );
    event(&mut world, &mut rx, Q2, "30223-04.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q2),
        Some(model::quest::state::CREATED)
    );
    assert_eq!(item_count(&world, PLAYER, 1092), 0);

    let (mut world, mut rx, n) = q2_world(1, ELF);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q2),
        Some(page(Q2, "30223-01.htm", n[0]))
    );
}

// Q00003 Will the Seal be Broken?

const Q3: &str = "Q00003_WillTheSealBeBroken";

#[test]
fn q00003_three_trophies_then_the_scroll() {
    let (mut world, mut rx) = world_with_player(16);
    set_level_race(&mut world, PLAYER, 16, DARK_ELF);
    add_quest_items(
        &mut world,
        &[
            (1081, "Omen Beast's Eye", true),
            (1082, "Taint Stone", true),
            (1083, "Succubus Blood", true),
            (956, "Scroll: Enchant Armor (D)", false),
        ],
    );
    let talloth = folks(&mut world, &[30141])[0];
    assert_eq!(
        talk(&mut world, &mut rx, talloth, Q3),
        Some(page(Q3, "30141-02.htm", talloth))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q3, "30141-03.htm"),
        Some(page(Q3, "30141-03.htm", talloth))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q3), Some(1));
    // Any other event than the two pages shows nothing.
    assert_eq!(event(&mut world, &mut rx, Q3, "30141-06.html"), None);
    assert_eq!(
        talk(&mut world, &mut rx, talloth, Q3),
        Some(page(Q3, "30141-04.html", talloth))
    );

    drain(&mut rx);
    kill_mob(&mut world, NPC_OID + 10, 20031, 10, 0); // Omen Beast
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_itemget".to_string()));
    assert_eq!(item_count(&world, PLAYER, 1081), 1);
    // A second eye is not given.
    kill_mob(&mut world, NPC_OID + 11, 20031, 10, 0);
    assert_eq!(item_count(&world, PLAYER, 1081), 1);
    kill_mob(&mut world, NPC_OID + 12, 20046, 10, 0); // Stink Zombie
    assert_eq!(item_count(&world, PLAYER, 1082), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q3), Some(1));
    kill_mob(&mut world, NPC_OID + 13, 20057, 10, 0); // Lesser Succubus Tilfo
    assert_eq!(item_count(&world, PLAYER, 1083), 1);
    assert_eq!(
        quest_cond(&world, PLAYER, Q3),
        Some(2),
        "all three → cond 2"
    );

    assert_eq!(
        talk(&mut world, &mut rx, talloth, Q3),
        Some(page(Q3, "30141-06.html", talloth))
    );
    assert_eq!(item_count(&world, PLAYER, 956), 1);
    assert_eq!(
        item_count(&world, PLAYER, 1081),
        0,
        "quest items taken on exit"
    );
    assert!(quest_completed(&world, PLAYER, Q3));
}

#[test]
fn q00003_race_and_level_gates() {
    let (mut world, mut rx) = world_with_player(20);
    let talloth = folks(&mut world, &[30141])[0];
    assert_eq!(
        talk(&mut world, &mut rx, talloth, Q3),
        Some(page(Q3, "30141-00.htm", talloth))
    );
    event(&mut world, &mut rx, Q3, "30141-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q3),
        Some(model::quest::state::CREATED)
    );

    set_level_race(&mut world, PLAYER, 15, DARK_ELF);
    assert_eq!(
        talk(&mut world, &mut rx, talloth, Q3),
        Some(page(Q3, "30141-01.html", talloth))
    );
    // No kill credit before the quest is started.
    kill_mob(&mut world, NPC_OID + 10, 20031, 10, 0);
    assert_eq!(item_count(&world, PLAYER, 1081), 0);
}

// Q00004 Long live the Pa'agrio Lord!

const Q4: &str = "Q00004_LongLiveThePaagrioLord";

#[test]
fn q00004_six_gifts_then_the_club() {
    let (mut world, mut rx) = world_with_player(2);
    set_level_race(&mut world, PLAYER, 2, ORC);
    let mut items: Vec<(i32, &str, bool)> = (1541..=1546).map(|i| (i, "Gift", true)).collect();
    items.push((4, "Club", false));
    add_quest_items(&mut world, &items);
    let n = folks(
        &mut world,
        &[30578, 30585, 30566, 30562, 30560, 30559, 30587],
    );
    let nakusin = n[0];
    assert_eq!(
        talk(&mut world, &mut rx, nakusin, Q4),
        Some(page(Q4, "30578-02.htm", nakusin))
    );
    event(&mut world, &mut rx, Q4, "30578-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q4), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, nakusin, Q4),
        Some(page(Q4, "30578-04.htm", nakusin))
    );

    for (k, &giver) in n[1..].iter().enumerate() {
        drain(&mut rx);
        bypass_from_open_page(&mut world, 1, &format!("npc_{giver}_Script {Q4}"));
        let pkts = drain(&mut rx);
        // Every giver serves the same 30585-01 page.
        assert_eq!(last_html(&pkts), Some(page(Q4, "30585-01.htm", giver)));
        let sounds = sound_names(&pkts);
        if k < 5 {
            assert!(
                sounds.contains(&"ItemSound.quest_itemget".to_string()),
                "{k}"
            );
            assert_eq!(quest_cond(&world, PLAYER, Q4), Some(1));
        } else {
            assert!(sounds.contains(&"ItemSound.quest_middle".to_string()));
            assert_eq!(
                quest_cond(&world, PLAYER, Q4),
                Some(2),
                "sixth gift → cond 2"
            );
        }
    }
    // A giver already visited.
    assert_eq!(
        talk(&mut world, &mut rx, n[3], Q4),
        Some(page(Q4, "30585-02.htm", n[3]))
    );
    assert_eq!(item_count(&world, PLAYER, 1543), 1);

    assert_eq!(
        talk(&mut world, &mut rx, nakusin, Q4),
        Some(page(Q4, "30578-06.htm", nakusin))
    );
    assert_eq!(item_count(&world, PLAYER, 4), 1, "club");
    assert!((1541..=1546).all(|i| item_count(&world, PLAYER, i) == 0));
    assert!(quest_completed(&world, PLAYER, Q4));
}

#[test]
fn q00004_non_orc_and_level_gates() {
    let (mut world, mut rx) = world_with_player(10);
    let nakusin = folks(&mut world, &[30578])[0];
    assert_eq!(
        talk(&mut world, &mut rx, nakusin, Q4),
        Some(page(Q4, "30578-00.htm", nakusin))
    );
    event(&mut world, &mut rx, Q4, "30578-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q4),
        Some(model::quest::state::CREATED)
    );
    set_level_race(&mut world, PLAYER, 1, ORC);
    assert_eq!(
        talk(&mut world, &mut rx, nakusin, Q4),
        Some(page(Q4, "30578-01.htm", nakusin))
    );
}

// Q00005 Miner's Favor

const Q5: &str = "Q00005_MinersFavor";

#[test]
fn q00005_four_errands_then_the_necklace() {
    let (mut world, mut rx) = world_with_player(2);
    add_quest_items(
        &mut world,
        &[
            (1547, "Bolter's List", true),
            (1548, "Mining Boots", true),
            (1549, "Miner's Pick", true),
            (1550, "Boomboom Powder", true),
            (1551, "Redstone Beer", true),
            (1552, "Bolter's Smelly Socks", true),
            (906, "Necklace of Knowledge", false),
        ],
    );
    // Bolter, Shari, Garita, Reed, Brunon
    let n = folks(&mut world, &[30554, 30517, 30518, 30520, 30526]);
    let (bolter, shari, garita, reed, brunon) = (n[0], n[1], n[2], n[3], n[4]);
    assert_eq!(
        talk(&mut world, &mut rx, bolter, Q5),
        Some(page(Q5, "30554-02.htm", bolter))
    );
    event(&mut world, &mut rx, Q5, "30554-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q5), Some(1));
    assert_eq!(
        (
            item_count(&world, PLAYER, 1547),
            item_count(&world, PLAYER, 1552)
        ),
        (1, 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, bolter, Q5),
        Some(page(Q5, "30554-04.htm", bolter))
    );

    assert_eq!(
        talk(&mut world, &mut rx, shari, Q5),
        Some(page(Q5, "30517-01.htm", shari))
    );
    assert_eq!(
        talk(&mut world, &mut rx, shari, Q5),
        Some(page(Q5, "30517-02.htm", shari))
    );
    assert_eq!(
        talk(&mut world, &mut rx, garita, Q5),
        Some(page(Q5, "30518-01.htm", garita))
    );
    assert_eq!(
        talk(&mut world, &mut rx, reed, Q5),
        Some(page(Q5, "30520-01.htm", reed))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q5), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, brunon, Q5),
        Some(page(Q5, "30526-01.htm", brunon))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q5, "30526-02.htm"),
        Some(page(Q5, "30526-02.htm", brunon))
    );
    assert_eq!(
        (
            item_count(&world, PLAYER, 1552),
            item_count(&world, PLAYER, 1549)
        ),
        (0, 1)
    );
    assert_eq!(
        quest_cond(&world, PLAYER, Q5),
        Some(2),
        "pick was the last errand"
    );
    assert_eq!(
        talk(&mut world, &mut rx, brunon, Q5),
        Some(page(Q5, "30526-03.htm", brunon))
    );

    assert_eq!(
        talk(&mut world, &mut rx, bolter, Q5),
        Some(page(Q5, "30554-06.htm", bolter))
    );
    assert_eq!(item_count(&world, PLAYER, 906), 1);
    assert!((1547..=1551).all(|i| item_count(&world, PLAYER, i) == 0));
    assert!(quest_completed(&world, PLAYER, Q5));
}

#[test]
fn q00005_level_gate_and_a_late_errand_completes() {
    let (mut world, mut rx) = world_with_player(1);
    add_quest_items(&mut world, &[(1550, "Boomboom Powder", true)]);
    let n = folks(&mut world, &[30554, 30517]);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q5),
        Some(page(Q5, "30554-01.htm", n[0]))
    );
    event(&mut world, &mut rx, Q5, "30554-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q5),
        Some(model::quest::state::CREATED)
    );

    // The three other items held: Shari's powder sets cond 2.
    seed_started(&mut world, PLAYER, Q5, 1);
    for i in [1548, 1549, 1551] {
        inventory::add_inventory_item(&mut world, PLAYER, i, 1).unwrap();
    }
    assert_eq!(
        talk(&mut world, &mut rx, n[1], Q5),
        Some(page(Q5, "30517-01.htm", n[1]))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q5), Some(2));
}

// The travel quests of the races: 6, 7, 8 and 10

const Q6: &str = "Q00006_StepIntoTheFuture";

/// The quest's own item, plus the travel rewards.
fn travel_items(world: &mut World, (item, name): (i32, &str)) {
    add_quest_items(
        world,
        &[
            (item, name, true),
            (7570, "Mark of Traveler", false),
            (7559, "Scroll of Escape: Giran", false),
            (7559, "Scroll of Escape: Giran Castle Town", false),
        ],
    );
}

#[test]
fn q00006_human_travels_to_giran() {
    let (mut world, mut rx) = world_with_player(3);
    travel_items(&mut world, (7571, "Baulro's Letter"));
    let n = folks(&mut world, &[30006, 30033, 30311]);
    let (roxxy, baulro, collin) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, roxxy, Q6),
        Some(page(Q6, "30006-02.htm", roxxy))
    );
    event(&mut world, &mut rx, Q6, "30006-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q6), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, roxxy, Q6),
        Some(page(Q6, "30006-04.htm", roxxy))
    );

    assert_eq!(
        talk(&mut world, &mut rx, baulro, Q6),
        Some(page(Q6, "30033-01.htm", baulro))
    );
    event(&mut world, &mut rx, Q6, "30033-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q6), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7571), 1);
    assert_eq!(
        talk(&mut world, &mut rx, baulro, Q6),
        Some(page(Q6, "30033-03.htm", baulro))
    );

    assert_eq!(
        talk(&mut world, &mut rx, collin, Q6),
        Some(page(Q6, "30311-01.htm", collin))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q6, "30311-02.htm"),
        Some(page(Q6, "30311-02.htm", collin))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q6), Some(3));
    // The letter is gone: pressing again shows 30311-03.
    assert_eq!(
        event(&mut world, &mut rx, Q6, "30311-02.htm"),
        Some(page(Q6, "30311-03.htm", collin))
    );
    assert_eq!(
        talk(&mut world, &mut rx, collin, Q6),
        Some(page(Q6, "30311-03a.htm", collin))
    );
    assert_eq!(
        talk(&mut world, &mut rx, baulro, Q6),
        Some(page(Q6, "30033-04.htm", baulro))
    );

    assert_eq!(
        talk_then(&mut world, &mut rx, roxxy, Q6, "30006-06.htm"),
        Some(page(Q6, "30006-06.htm", roxxy))
    );
    assert_eq!(item_count(&world, PLAYER, 7570), 1);
    assert_eq!(item_count(&world, PLAYER, 7559), 1);
    assert!(quest_completed(&world, PLAYER, Q6));
}

#[test]
fn q00006_elf_and_low_level_are_refused() {
    let (mut world, mut rx) = world_with_player(3);
    set_level_race(&mut world, PLAYER, 3, ELF);
    let roxxy = folks(&mut world, &[30006])[0];
    assert_eq!(
        talk(&mut world, &mut rx, roxxy, Q6),
        Some(page(Q6, "30006-01.htm", roxxy))
    );
    event(&mut world, &mut rx, Q6, "30006-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q6),
        Some(model::quest::state::CREATED)
    );
    set_level_race(&mut world, PLAYER, 2, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, roxxy, Q6),
        Some(page(Q6, "30006-01.htm", roxxy))
    );
}

const Q7: &str = "Q00007_ATripBegins";

#[test]
fn q00007_elf_trip() {
    let (mut world, mut rx) = world_with_player(3);
    set_level_race(&mut world, PLAYER, 3, ELF);
    travel_items(&mut world, (7572, "Recommendation of Ariel"));
    let n = folks(&mut world, &[30146, 30148, 30154]);
    let (mirabel, ariel, asterios) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q7),
        Some(page(Q7, "30146-02.htm", mirabel))
    );
    event(&mut world, &mut rx, Q7, "30146-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q7), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, ariel, Q7),
        Some(page(Q7, "30148-01.htm", ariel))
    );
    event(&mut world, &mut rx, Q7, "30148-02.htm");
    assert_eq!(item_count(&world, PLAYER, 7572), 1);
    assert_eq!(
        talk(&mut world, &mut rx, ariel, Q7),
        Some(page(Q7, "30148-03.htm", ariel))
    );
    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q7),
        Some(page(Q7, "30146-04.htm", mirabel))
    );
    assert_eq!(
        talk(&mut world, &mut rx, asterios, Q7),
        Some(page(Q7, "30154-01.htm", asterios))
    );
    event(&mut world, &mut rx, Q7, "30154-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q7), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7572), 0);
    assert_eq!(
        talk(&mut world, &mut rx, asterios, Q7),
        Some(page(Q7, "30154-03.htm", asterios))
    );
    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q7),
        Some(page(Q7, "30146-05.htm", mirabel))
    );
    event(&mut world, &mut rx, Q7, "30146-06.htm");
    assert_eq!(
        (
            item_count(&world, PLAYER, 7570),
            item_count(&world, PLAYER, 7559)
        ),
        (1, 1)
    );
    assert!(quest_completed(&world, PLAYER, Q7));
}

#[test]
fn q00007_race_and_level_pages() {
    let (mut world, mut rx) = world_with_player(3);
    let mirabel = folks(&mut world, &[30146])[0];
    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q7),
        Some(page(Q7, "30146-01.htm", mirabel))
    );
    event(&mut world, &mut rx, Q7, "30146-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q7),
        Some(model::quest::state::CREATED)
    );
    set_level_race(&mut world, PLAYER, 2, ELF);
    assert_eq!(
        talk(&mut world, &mut rx, mirabel, Q7),
        Some(page(Q7, "30146-01a.htm", mirabel))
    );
}

const Q8: &str = "Q00008_AnAdventureBegins";

#[test]
fn q00008_dark_elf_adventure() {
    let (mut world, mut rx) = world_with_player(3);
    set_level_race(&mut world, PLAYER, 3, DARK_ELF);
    travel_items(&mut world, (7573, "Roselyn's Note"));
    let n = folks(&mut world, &[30134, 30355, 30144]);
    let (jasmine, roselyn, harne) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, jasmine, Q8),
        Some(page(Q8, "30134-02.htm", jasmine))
    );
    event(&mut world, &mut rx, Q8, "30134-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q8), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, roselyn, Q8),
        Some(page(Q8, "30355-01.htm", roselyn))
    );
    event(&mut world, &mut rx, Q8, "30355-02.htm");
    assert_eq!(item_count(&world, PLAYER, 7573), 1);
    assert_eq!(
        talk(&mut world, &mut rx, roselyn, Q8),
        Some(page(Q8, "30355-03.htm", roselyn))
    );
    assert_eq!(
        talk(&mut world, &mut rx, harne, Q8),
        Some(page(Q8, "30144-01.htm", harne))
    );
    event(&mut world, &mut rx, Q8, "30144-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q8), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, harne, Q8),
        Some(page(Q8, "30144-03.htm", harne))
    );
    assert_eq!(
        talk(&mut world, &mut rx, jasmine, Q8),
        Some(page(Q8, "30134-05.htm", jasmine))
    );
    event(&mut world, &mut rx, Q8, "30134-06.htm");
    assert_eq!(
        (
            item_count(&world, PLAYER, 7570),
            item_count(&world, PLAYER, 7559)
        ),
        (1, 1)
    );
    assert!(quest_completed(&world, PLAYER, Q8));
}

#[test]
fn q00008_other_races_are_refused() {
    let (mut world, mut rx) = world_with_player(10);
    let jasmine = folks(&mut world, &[30134])[0];
    assert_eq!(
        talk(&mut world, &mut rx, jasmine, Q8),
        Some(page(Q8, "30134-01.htm", jasmine))
    );
    event(&mut world, &mut rx, Q8, "30134-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q8),
        Some(model::quest::state::CREATED)
    );
}

// Q00009 Into the City of Humans

const Q9: &str = "Q00009_IntoTheCityOfHumans";

#[test]
fn q00009_orc_visits_the_city() {
    let (mut world, mut rx) = world_with_player(3);
    set_level_race(&mut world, PLAYER, 3, ORC);
    travel_items(&mut world, (7570, "Mark of Traveler"));
    let n = folks(&mut world, &[30583, 30571, 30576]);
    let (petukai, tanapi, tamil) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, petukai, Q9),
        Some(page(Q9, "30583-00.htm", petukai))
    );
    event(&mut world, &mut rx, Q9, "30583-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q9), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, petukai, Q9),
        Some(page(Q9, "30583-01a.htm", petukai))
    );
    // Tamil before Tanapi: nothing to say.
    assert_eq!(
        talk(&mut world, &mut rx, tamil, Q9).map(|h| h.contains("30576")),
        Some(false)
    );
    assert_eq!(
        talk(&mut world, &mut rx, tanapi, Q9),
        Some(page(Q9, "30571-00.htm", tanapi))
    );
    event(&mut world, &mut rx, Q9, "30571-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q9), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, tanapi, Q9),
        Some(page(Q9, "30571-01a.htm", tanapi))
    );
    assert_eq!(
        talk(&mut world, &mut rx, tamil, Q9),
        Some(page(Q9, "30576-00.htm", tamil))
    );
    event(&mut world, &mut rx, Q9, "30576-01.htm");
    assert_eq!(
        (
            item_count(&world, PLAYER, 7570),
            item_count(&world, PLAYER, 7559)
        ),
        (1, 1)
    );
    assert!(quest_completed(&world, PLAYER, Q9));
}

#[test]
fn q00009_non_orc_is_refused() {
    let (mut world, mut rx) = world_with_player(10);
    let petukai = folks(&mut world, &[30583])[0];
    assert_eq!(
        talk(&mut world, &mut rx, petukai, Q9),
        Some(page(Q9, "30583-00a.htm", petukai))
    );
    event(&mut world, &mut rx, Q9, "30583-01.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q9),
        Some(model::quest::state::CREATED)
    );
}

// Q00010 Into the World

const Q10: &str = "Q00010_IntoTheWorld";

#[test]
fn q00010_dwarf_into_the_world() {
    let (mut world, mut rx) = world_with_player(3);
    set_level_race(&mut world, PLAYER, 3, DWARF);
    travel_items(&mut world, (7574, "Very Expensive Necklace"));
    let n = folks(&mut world, &[30533, 30520, 30650]);
    let (balanki, reed, gerald) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, balanki, Q10),
        Some(page(Q10, "30533-01.htm", balanki))
    );
    event(&mut world, &mut rx, Q10, "30533-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q10), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, reed, Q10),
        Some(page(Q10, "30520-01.htm", reed))
    );
    event(&mut world, &mut rx, Q10, "30520-02.htm");
    assert_eq!(item_count(&world, PLAYER, 7574), 1);
    assert_eq!(
        talk(&mut world, &mut rx, reed, Q10),
        Some(page(Q10, "30520-02a.htm", reed))
    );
    assert_eq!(
        talk(&mut world, &mut rx, gerald, Q10),
        Some(page(Q10, "30650-01.htm", gerald))
    );
    event(&mut world, &mut rx, Q10, "30650-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q10), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7574), 0);
    assert_eq!(
        talk(&mut world, &mut rx, gerald, Q10),
        Some(page(Q10, "30650-04.htm", gerald))
    );
    assert_eq!(
        talk(&mut world, &mut rx, reed, Q10),
        Some(page(Q10, "30520-03.htm", reed))
    );
    event(&mut world, &mut rx, Q10, "30520-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q10), Some(4));
    assert_eq!(
        talk(&mut world, &mut rx, reed, Q10),
        Some(page(Q10, "30520-04a.htm", reed))
    );
    assert_eq!(
        talk(&mut world, &mut rx, balanki, Q10),
        Some(page(Q10, "30533-04.htm", balanki))
    );
    event(&mut world, &mut rx, Q10, "30533-05.htm");
    assert_eq!(
        (
            item_count(&world, PLAYER, 7570),
            item_count(&world, PLAYER, 7559)
        ),
        (1, 1)
    );
    assert!(quest_completed(&world, PLAYER, Q10));
}

#[test]
fn q00010_non_dwarf_is_refused() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, ORC);
    let balanki = folks(&mut world, &[30533])[0];
    assert_eq!(
        talk(&mut world, &mut rx, balanki, Q10),
        Some(page(Q10, "30533-01a.htm", balanki))
    );
    event(&mut world, &mut rx, Q10, "30533-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q10),
        Some(model::quest::state::CREATED)
    );
}

// Q00011 / Q00012 Secret Meetings

fn secret_meeting(q: &'static str, box_id: i32, contact: i32, receiver: i32, exp_reward: i64) {
    let (mut world, mut rx) = world_with_player(74);
    add_quest_items(&mut world, &[(box_id, "Munitions Box", true)]);
    let n = folks(&mut world, &[31296, contact, receiver]);
    let (cadmon, c, r) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, cadmon, q),
        Some(page(q, "31296-01.htm", cadmon))
    );
    event(&mut world, &mut rx, q, "31296-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, cadmon, q),
        Some(page(q, "31296-04.htm", cadmon))
    );
    // The receiver can't be skipped to.
    event(&mut world, &mut rx, q, &format!("{receiver}-02.htm"));
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));

    assert_eq!(
        talk(&mut world, &mut rx, c, q),
        Some(page(q, &format!("{contact}-01.htm"), c))
    );
    event(&mut world, &mut rx, q, &format!("{contact}-02.htm"));
    assert_eq!(quest_cond(&world, PLAYER, q), Some(2));
    assert_eq!(item_count(&world, PLAYER, box_id), 1);
    assert_eq!(
        talk(&mut world, &mut rx, c, q),
        Some(page(q, &format!("{contact}-03.htm"), c))
    );

    let exp = player_exp(&world);
    assert_eq!(
        talk(&mut world, &mut rx, r, q),
        Some(page(q, &format!("{receiver}-01.htm"), r))
    );
    event(&mut world, &mut rx, q, &format!("{receiver}-02.htm"));
    assert_eq!(item_count(&world, PLAYER, box_id), 0);
    assert_eq!(player_exp(&world), exp + exp_reward);
    assert!(quest_completed(&world, PLAYER, q));

    let (mut world, mut rx) = world_with_player(73);
    let cadmon = folks(&mut world, &[31296])[0];
    assert_eq!(
        talk(&mut world, &mut rx, cadmon, q),
        Some(page(q, "31296-02.htm", cadmon))
    );
    event(&mut world, &mut rx, q, "31296-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, q),
        Some(model::quest::state::CREATED)
    );
}

#[test]
fn q00011_secret_meeting_with_ketra_orcs() {
    secret_meeting(
        "Q00011_SecretMeetingWithKetraOrcs",
        7231,
        31256,
        31371,
        79787,
    );
}

#[test]
fn q00012_secret_meeting_with_varka_silenos() {
    secret_meeting(
        "Q00012_SecretMeetingWithVarkaSilenos",
        7232,
        31258,
        31378,
        79761,
    );
}

// Q00013 Parcel Delivery / Q00014 Whereabouts of the Archaeologist

fn delivery(q: &'static str, giver: i32, receiver: i32, item: i32, adena: i64) {
    let (mut world, mut rx) = world_with_player(74);
    add_quest_items(&mut world, &[(item, "Parcel", true)]);
    let n = folks(&mut world, &[giver, receiver]);
    let (g, r) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        Some(page(q, &format!("{giver}-0.htm"), g))
    );
    event(&mut world, &mut rx, q, &format!("{giver}-2.htm"));
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));
    assert_eq!(item_count(&world, PLAYER, item), 1);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        Some(page(q, &format!("{giver}-2.htm"), g))
    );
    assert_eq!(
        talk(&mut world, &mut rx, r, q),
        Some(page(q, &format!("{receiver}-0.htm"), r))
    );
    let before = item_count(&world, PLAYER, 57);
    event(&mut world, &mut rx, q, &format!("{receiver}-1.htm"));
    assert_eq!(item_count(&world, PLAYER, 57), before + adena);
    assert_eq!(item_count(&world, PLAYER, item), 0);
    assert!(quest_completed(&world, PLAYER, q));

    let (mut world, mut rx) = world_with_player(73);
    let g = folks(&mut world, &[giver])[0];
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        Some(page(q, &format!("{giver}-1.htm"), g))
    );
    event(&mut world, &mut rx, q, &format!("{giver}-2.htm"));
    assert_eq!(
        quest_state(&world, PLAYER, q),
        Some(model::quest::state::CREATED)
    );
}

#[test]
fn q00013_parcel_delivery() {
    delivery("Q00013_ParcelDelivery", 31274, 31539, 7263, 82656);
}

#[test]
fn q00014_whereabouts_of_the_archaeologist() {
    delivery(
        "Q00014_WhereaboutsOfTheArchaeologist",
        31263,
        31538,
        7253,
        113228,
    );
}

#[test]
fn q00013_package_lost_blocks_the_turn_in() {
    const Q: &str = "Q00013_ParcelDelivery";
    let (mut world, mut rx) = world_with_player(74);
    let vulcan = folks(&mut world, &[31539])[0];
    seed_started(&mut world, PLAYER, Q, 1);
    talk(&mut world, &mut rx, vulcan, Q);
    event(&mut world, &mut rx, Q, "31539-1.htm");
    assert!(quest_started(&world, PLAYER, Q));
}

// Q00015 Sweet Whispers

const Q15: &str = "Q00015_SweetWhispers";

#[test]
fn q00015_sweet_whispers_chain() {
    let (mut world, mut rx) = world_with_player(60);
    let n = folks(&mut world, &[31302, 31518, 31517]);
    let (vladimir, necro, hierarch) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q15),
        Some(page(Q15, "31302-00.htm", vladimir))
    );
    event(&mut world, &mut rx, Q15, "31302-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q15), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q15),
        Some(page(Q15, "31302-01a.htm", vladimir))
    );
    // The Hierarch before the necromancer: the hierarch's own page isn't served.
    event(&mut world, &mut rx, Q15, "31517-01.htm");
    assert!(quest_started(&world, PLAYER, Q15));
    assert_eq!(
        talk(&mut world, &mut rx, necro, Q15),
        Some(page(Q15, "31518-00.htm", necro))
    );
    event(&mut world, &mut rx, Q15, "31518-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q15), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, necro, Q15),
        Some(page(Q15, "31518-01a.htm", necro))
    );
    let exp = player_exp(&world);
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q15),
        Some(page(Q15, "31517-00.htm", hierarch))
    );
    event(&mut world, &mut rx, Q15, "31517-01.htm");
    assert_eq!(player_exp(&world), exp + 60217);
    assert!(quest_completed(&world, PLAYER, Q15));

    let (mut world, mut rx) = world_with_player(59);
    let vladimir = folks(&mut world, &[31302])[0];
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q15),
        Some(page(Q15, "31302-00a.htm", vladimir))
    );
}

// Q00016 The Coming Darkness

const Q16: &str = "Q00016_TheComingDarkness";

#[test]
fn q00016_five_altars_sealed() {
    let (mut world, mut rx) = world_with_player(62);
    add_quest_items(&mut world, &[(7167, "Crystal of Seal", true)]);
    let n = folks(&mut world, &[31517, 31512, 31513, 31514, 31515, 31516]);
    let hierarch = n[0];
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q16),
        Some(page(Q16, "31517-0.htm", hierarch))
    );
    event(&mut world, &mut rx, Q16, "31517-2.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q16), Some(1));
    assert_eq!(item_count(&world, PLAYER, 7167), 5);
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q16),
        Some(page(Q16, "31517-3.htm", hierarch))
    );

    // The second altar before the first: nothing (no page, no cond).
    assert_eq!(
        talk(&mut world, &mut rx, n[2], Q16).map(|h| h.contains("31513")),
        Some(false)
    );
    for (k, &altar) in n[1..].iter().enumerate() {
        let id = 31512 + k as i32;
        assert_eq!(
            talk(&mut world, &mut rx, altar, Q16),
            Some(page(Q16, &format!("{id}-0.htm"), altar))
        );
        event(&mut world, &mut rx, Q16, &format!("{id}-1.htm"));
        assert_eq!(quest_cond(&world, PLAYER, Q16), Some(k as i32 + 2));
        assert_eq!(item_count(&world, PLAYER, 7167), 4 - k as i64);
        assert_eq!(
            talk(&mut world, &mut rx, altar, Q16),
            Some(page(Q16, &format!("{id}-2.htm"), altar))
        );
    }
    let exp = player_exp(&world);
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q16),
        Some(page(Q16, "31517-4.htm", hierarch))
    );
    assert_eq!(player_exp(&world), exp + 221958);
    assert!(quest_completed(&world, PLAYER, Q16));
}

#[test]
fn q00016_out_of_crystals_resets_the_quest() {
    let (mut world, mut rx) = world_with_player(62);
    let n = folks(&mut world, &[31517, 31512]);
    seed_started(&mut world, PLAYER, Q16, 1);
    assert_eq!(
        talk(&mut world, &mut rx, n[1], Q16),
        Some(page(Q16, "altar_nocrystal.htm", n[1]))
    );
    event(&mut world, &mut rx, Q16, "31512-1.htm");
    assert_eq!(
        quest_cond(&world, PLAYER, Q16),
        Some(1),
        "no crystal → no seal"
    );
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q16),
        Some(page(Q16, "31517-3a.htm", n[0]))
    );
    assert!(
        quest_of(&world, PLAYER, Q16).is_none(),
        "exitQuest(true): repeatable"
    );

    let (mut world, mut rx) = world_with_player(61);
    let hierarch = folks(&mut world, &[31517])[0];
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q16),
        Some(page(Q16, "31517-0a.htm", hierarch))
    );
}

// Q00017 Light and Darkness

const Q17: &str = "Q00017_LightAndDarkness";

#[test]
fn q00017_four_saint_altars() {
    let (mut world, mut rx) = world_with_player(61);
    add_quest_items(&mut world, &[(7168, "Blood of Saint", true)]);
    let n = folks(&mut world, &[31517, 31508, 31509, 31510, 31511]);
    let hierarch = n[0];
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q17),
        Some(page(Q17, "31517-01.htm", hierarch))
    );
    event(&mut world, &mut rx, Q17, "31517-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q17), Some(1));
    assert_eq!(item_count(&world, PLAYER, 7168), 4);
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q17),
        Some(page(Q17, "31517-05.htm", hierarch))
    );

    for (k, &altar) in n[1..].iter().enumerate() {
        let id = 31508 + k as i32;
        assert_eq!(
            talk(&mut world, &mut rx, altar, Q17),
            Some(page(Q17, &format!("{id}-01.htm"), altar))
        );
        assert_eq!(
            event(&mut world, &mut rx, Q17, &format!("{id}-02.htm")),
            Some(page(Q17, &format!("{id}-02.htm"), altar))
        );
        assert_eq!(quest_cond(&world, PLAYER, Q17), Some(k as i32 + 2));
        assert_eq!(
            talk(&mut world, &mut rx, altar, Q17),
            Some(page(Q17, &format!("{id}-04.htm"), altar))
        );
    }
    assert_eq!(item_count(&world, PLAYER, 7168), 0);
    let exp = player_exp(&world);
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q17),
        Some(page(Q17, "31517-07.htm", hierarch))
    );
    assert_eq!(player_exp(&world), exp + 105527);
    assert!(quest_completed(&world, PLAYER, Q17));
}

#[test]
fn q00017_no_blood_left() {
    let (mut world, mut rx) = world_with_player(61);
    let n = folks(&mut world, &[31517, 31509]);
    seed_started(&mut world, PLAYER, Q17, 2);
    talk(&mut world, &mut rx, n[1], Q17);
    assert_eq!(
        event(&mut world, &mut rx, Q17, "31509-02.htm"),
        Some(page(Q17, "31509-03.htm", n[1]))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q17), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q17),
        Some(page(Q17, "31517-06.htm", n[0]))
    );
    assert!(
        quest_of(&world, PLAYER, Q17).is_none(),
        "exitQuest(true): repeatable"
    );

    let (mut world, mut rx) = world_with_player(60);
    let hierarch = folks(&mut world, &[31517])[0];
    assert_eq!(
        talk(&mut world, &mut rx, hierarch, Q17),
        Some(page(Q17, "31517-03.htm", hierarch))
    );
}

// Q00018 Meeting with the Golden Ram

const Q18: &str = "Q00018_MeetingWithTheGoldenRam";

#[test]
fn q00018_supply_box_delivered() {
    let (mut world, mut rx) = world_with_player(66);
    add_quest_items(&mut world, &[(7245, "Supply Box", true)]);
    let n = folks(&mut world, &[31314, 31315, 31555]);
    let (donal, daisy, abercrombie) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, donal, Q18),
        Some(page(Q18, "31314-01.htm", donal))
    );
    event(&mut world, &mut rx, Q18, "31314-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q18), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, donal, Q18),
        Some(page(Q18, "31314-04.htm", donal))
    );
    assert_eq!(
        talk(&mut world, &mut rx, daisy, Q18),
        Some(page(Q18, "31315-01.htm", daisy))
    );
    event(&mut world, &mut rx, Q18, "31315-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q18), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7245), 1);
    assert_eq!(
        talk(&mut world, &mut rx, daisy, Q18),
        Some(page(Q18, "31315-03.htm", daisy))
    );
    let (exp, adena) = (player_exp(&world), item_count(&world, PLAYER, 57));
    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q18),
        Some(page(Q18, "31555-01.htm", abercrombie))
    );
    event(&mut world, &mut rx, Q18, "31555-02.htm");
    assert_eq!(item_count(&world, PLAYER, 57), adena + 15000);
    assert_eq!(player_exp(&world), exp + 50000);
    assert_eq!(item_count(&world, PLAYER, 7245), 0);
    assert!(quest_completed(&world, PLAYER, Q18));

    let (mut world, mut rx) = world_with_player(65);
    let donal = folks(&mut world, &[31314])[0];
    assert_eq!(
        talk(&mut world, &mut rx, donal, Q18),
        Some(page(Q18, "31314-02.htm", donal))
    );
}

// Q00019 Go to the Pastureland! / Q00020 Bring Up With Love (Tunatun)

const Q19: &str = "Q00019_GoToThePastureland";

#[test]
fn q00019_meat_for_tunatun() {
    let (mut world, mut rx) = world_with_player(63);
    add_quest_items(&mut world, &[(7547, "Young Wild Beast Meat", true)]);
    let n = folks(&mut world, &[31302, 31537]);
    let (vladimir, tunatun) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q19),
        Some(page(Q19, "31302-00.htm", vladimir))
    );
    event(&mut world, &mut rx, Q19, "31302-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q19), Some(1));
    assert_eq!(item_count(&world, PLAYER, 7547), 1);
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q19),
        Some(page(Q19, "31302-02.htm", vladimir))
    );
    assert_eq!(
        talk(&mut world, &mut rx, tunatun, Q19),
        Some(page(Q19, "31537-00.htm", tunatun))
    );
    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(
        event(&mut world, &mut rx, Q19, "019_finish"),
        Some(page(Q19, "31537-01.htm", tunatun))
    );
    assert_eq!(item_count(&world, PLAYER, 57), adena + 30000);
    assert_eq!(item_count(&world, PLAYER, 7547), 0);
    assert!(quest_completed(&world, PLAYER, Q19));
}

#[test]
fn q00019_no_meat_and_level_gate() {
    let (mut world, mut rx) = world_with_player(63);
    let n = folks(&mut world, &[31302, 31537]);
    seed_started(&mut world, PLAYER, Q19, 1);
    talk(&mut world, &mut rx, n[1], Q19);
    assert_eq!(
        event(&mut world, &mut rx, Q19, "019_finish"),
        Some(page(Q19, "31537-02.htm", n[1]))
    );
    assert!(quest_started(&world, PLAYER, Q19));

    let (mut world, mut rx) = world_with_player(62);
    let vladimir = folks(&mut world, &[31302])[0];
    assert_eq!(
        talk(&mut world, &mut rx, vladimir, Q19),
        Some(page(Q19, "31302-03.htm", vladimir))
    );
    event(&mut world, &mut rx, Q19, "31302-01.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q19),
        Some(model::quest::state::CREATED)
    );
}

const Q20: &str = "Q00020_BringUpWithLove";

#[test]
fn q00020_jewel_of_innocence_turned_in() {
    let (mut world, mut rx) = world_with_player(65);
    add_quest_items(&mut world, &[(7185, "Jewel of Innocence", true)]);
    let tunatun = folks(&mut world, &[31537])[0];
    assert_eq!(
        talk(&mut world, &mut rx, tunatun, Q20),
        Some(page(Q20, "31537-01.htm", tunatun))
    );
    event(&mut world, &mut rx, Q20, "31537-09.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q20), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, tunatun, Q20),
        Some(page(Q20, "31537-10.htm", tunatun))
    );
    // The finish button does nothing before the jewel (cond 2).
    event(&mut world, &mut rx, Q20, "31537-12.htm");
    assert!(quest_started(&world, PLAYER, Q20));

    // The beast farm hands the jewel and cond 2 (FeedableBeasts).
    set_quest_cond(&mut world, PLAYER, Q20, 2);
    inventory::add_inventory_item(&mut world, PLAYER, 7185, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, tunatun, Q20),
        Some(page(Q20, "31537-11.htm", tunatun))
    );
    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(
        event(&mut world, &mut rx, Q20, "31537-12.htm"),
        Some(page(Q20, "31537-12.htm", tunatun))
    );
    assert_eq!(item_count(&world, PLAYER, 57), adena + 68500);
    assert_eq!(item_count(&world, PLAYER, 7185), 0);
    assert!(quest_completed(&world, PLAYER, Q20));

    let (mut world, mut rx) = world_with_player(64);
    let tunatun = folks(&mut world, &[31537])[0];
    assert_eq!(
        talk(&mut world, &mut rx, tunatun, Q20),
        Some(page(Q20, "31537-02.htm", tunatun))
    );
    event(&mut world, &mut rx, Q20, "31537-09.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q20),
        Some(model::quest::state::CREATED)
    );
}
