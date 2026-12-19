//! Tests of the CT_0 quest re-port Q222–Q263 (inventory batch 1 after the
//! re-split), and of its `QuestCtx` helpers (`game_loop/quests/ctx_q222.rs`).
//! Same patterns as `ct0_reference.rs`: real bypasses, pages compared with
//! the shipped files.

use super::*;

/// A quest world at `level` with `items` registered and `npcs` placed in a
/// row next to the player (object ids `NPC_OID`, `NPC_OID + 1`, …).
fn setup(level: i32, items: &[(i32, &str, bool)], npcs: &[i32]) -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(level);
    add_quest_items(&mut world, items);
    let oids = npcs
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let oid = NPC_OID + i as i32;
            add_test_npc(&mut world, oid, id, "Folk", 70, 50 + 10 * i as i32, 0, 0);
            oid
        })
        .collect();
    (world, rx, oids)
}

/// `(id, "Item", true)` rows for quest items `ids`.
fn quest_rows(ids: impl IntoIterator<Item = i32>) -> Vec<(i32, &'static str, bool)> {
    ids.into_iter().map(|id| (id, "Item", true)).collect()
}

fn give(world: &mut World, item: i32, count: i64) {
    inventory::add_inventory_item(world, PLAYER, item, count).unwrap();
}

fn set_level(world: &mut World, level: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
}

fn set_race(world: &mut World, race: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().race = race;
}

/// Kill a fresh `npc_id` for the player with the forced `rolls`. The mob
/// takes the next free NPC object id, so it never lands on an NPC a quest
/// spawned.
fn kill_with(world: &mut World, npc_id: i32, rolls: &[i32]) {
    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    add_test_npc(world, oid, npc_id, "Monster", 40, 30, 0, 0);
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

/// Whether any drained packet carries `text` (UTF-16LE, as NpcSay writes it).
#[allow(dead_code)]
fn said(pkts: &[Vec<u8>], text: &str) -> bool {
    let needle: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    pkts.iter().any(|p| p.windows(needle.len()).any(|w| w == needle.as_slice()))
}

/// `talk` must serve `file` of quest `q`.
macro_rules! talk_page {
    ($w:expr, $rx:expr, $oid:expr, $q:expr, $file:expr) => {
        assert_eq!(
            talk(&mut $w, &mut $rx, $oid, $q),
            Some(page($q, $file, $oid)),
            "talk → {}",
            $file
        )
    };
}

/// The button `ev` must serve `file` of quest `q` (NPC `oid` last talked).
macro_rules! event_page {
    ($w:expr, $rx:expr, $oid:expr, $q:expr, $ev:expr, $file:expr) => {
        assert_eq!(
            event(&mut $w, &mut $rx, $q, $ev),
            Some(page($q, $file, $oid)),
            "event {} → {}",
            $ev,
            $file
        )
    };
}

const HUMAN: i32 = 0;
const ORC: i32 = 3;

// ---------------------------------------------------------------------------
// Q222 Test of the Duelist
// ---------------------------------------------------------------------------

#[test]
fn q00222_test_of_the_duelist() {
    const Q: &str = "Q00222_TestOfTheDuelist";
    let mut items = quest_rows(2763..=2783);
    items.push((2762, "Mark of Duelist", false));
    let (mut w, mut rx, n) = setup(39, &items, &[30623]);
    set_class(&mut w, 0x01); // Warrior
    talk_page!(w, rx, n[0], Q, "30623-03.htm");
    event_page!(w, rx, n[0], Q, "30623-04.htm", "30623-04.htm");
    event_page!(w, rx, n[0], Q, "30623-07.htm", "30623-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    for id in 2763..=2767 {
        assert_eq!(item_count(&w, PLAYER, id), 1);
    }
    talk_page!(w, rx, n[0], Q, "30623-07a.htm");
    let first = [20085, 20090, 20234, 20202, 20270, 20552, 20582, 20564, 20601, 20602];
    for (i, &mob) in first.iter().enumerate() {
        for _ in 0..10 {
            kill_with(&mut w, mob, &[]);
        }
        // An 11th kill drops nothing more.
        kill_with(&mut w, mob, &[]);
        assert_eq!(item_count(&w, PLAYER, 2768 + i as i32), 10);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[0], Q, "30623-13.htm");
    event_page!(w, rx, n[0], Q, "30623-16.htm", "30623-16.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    assert_eq!(item_count(&w, PLAYER, 2768), 0);
    assert_eq!(item_count(&w, PLAYER, 2763), 0);
    assert_eq!(item_count(&w, PLAYER, 2778), 1);
    talk_page!(w, rx, n[0], Q, "30623-17.htm");
    // Cond-2 mobs no longer drop.
    kill_with(&mut w, 20085, &[]);
    assert_eq!(item_count(&w, PLAYER, 2768), 0);
    for mob in [20214, 20217, 20554, 20588, 20604] {
        for _ in 0..3 {
            kill_with(&mut w, mob, &[]);
        }
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[0], Q, "30623-18.htm");
    assert_eq!(item_count(&w, PLAYER, 2762), 1);
    assert_eq!(item_count(&w, PLAYER, 2778), 0);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00222_gates() {
    const Q: &str = "Q00222_TestOfTheDuelist";
    let (mut w, mut rx, n) = setup(39, &quest_rows(2763..=2767), &[30623]);
    set_class(&mut w, 0x0a); // Mage
    talk_page!(w, rx, n[0], Q, "30623-02.htm");
    set_class(&mut w, 0x2f); // Orc Monk
    set_level(&mut w, 38);
    talk_page!(w, rx, n[0], Q, "30623-01.htm");
    event(&mut w, &mut rx, Q, "30623-07.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_race(&mut w, ORC);
    event_page!(w, rx, n[0], Q, "30623-04.htm", "30623-05.htm");
    set_race(&mut w, HUMAN);
    event_page!(w, rx, n[0], Q, "30623-04.htm", "30623-04.htm");
}

// ---------------------------------------------------------------------------
// Q223 Test of the Champion
// ---------------------------------------------------------------------------

#[test]
fn q00223_test_of_the_champion_to_the_leto_dead_end() {
    const Q: &str = "Q00223_TestOfTheChampion";
    let mut items = quest_rows(3277..=3292);
    items.push((3276, "Mark of Champion", false));
    // Ascalon, Mason, Groot, Mouen.
    let (mut w, mut rx, n) = setup(39, &items, &[30624, 30625, 30093, 30196]);
    set_class(&mut w, 1); // Warrior
    talk_page!(w, rx, n[0], Q, "30624-03.htm");
    event_page!(w, rx, n[0], Q, "30624-06.htm", "30624-06.htm");
    assert_eq!(item_count(&w, PLAYER, 3277), 1);
    talk_page!(w, rx, n[0], Q, "30624-07.htm");
    talk_page!(w, rx, n[1], Q, "30625-01.htm");
    event_page!(w, rx, n[1], Q, "30625-03.htm", "30625-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // 100 Bloody Axe heads → cond 3.
    give(&mut w, 3290, 99);
    kill_with(&mut w, 20780, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30625-05.htm");
    assert_eq!((item_count(&w, PLAYER, 3290), item_count(&w, PLAYER, 3278)), (0, 1));
    talk_page!(w, rx, n[0], Q, "30624-09.htm");
    event_page!(w, rx, n[0], Q, "30624-10.htm", "30624-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[2], Q, "30093-01.htm");
    event_page!(w, rx, n[2], Q, "30093-02.htm", "30093-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    // getRandomBoolean: 0 → true, 1 → false.
    kill_with(&mut w, 20158, &[1]);
    assert_eq!(item_count(&w, PLAYER, 3288), 0);
    give(&mut w, 3287, 30);
    give(&mut w, 3289, 30);
    give(&mut w, 3288, 29);
    kill_with(&mut w, 20158, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, n[2], Q, "30093-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3282), 1);
    talk_page!(w, rx, n[0], Q, "30624-13.htm");
    event_page!(w, rx, n[0], Q, "30624-14.htm", "30624-14.htm");
    talk_page!(w, rx, n[3], Q, "30196-01.htm");
    event_page!(w, rx, n[3], Q, "30196-03.htm", "30196-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    give(&mut w, 3291, 99);
    kill_with(&mut w, 27089, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    talk_page!(w, rx, n[3], Q, "30196-05.htm");
    event_page!(w, rx, n[3], Q, "30196-06.htm", "30196-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    // CT_0 takes a single ratman head.
    assert_eq!(item_count(&w, PLAYER, 3291), 99);
    // Leto Lizardman: 50 % (roll < 500000); the CT_0 bug hands a ratman head,
    // never a fang, so cond 13 is out of reach.
    kill_with(&mut w, 20577, &[500_000]);
    assert_eq!(item_count(&w, PLAYER, 3291), 99);
    kill_with(&mut w, 20577, &[499_999]);
    assert_eq!(item_count(&w, PLAYER, 3291), 100);
    assert_eq!(item_count(&w, PLAYER, 3292), 0);
    // Overlord: 50 % + 5 × 10 % = always.
    kill_with(&mut w, 20582, &[999_999]);
    assert_eq!(item_count(&w, PLAYER, 3291), 101);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
}

#[test]
fn q00223_finish_from_cond_13() {
    const Q: &str = "Q00223_TestOfTheChampion";
    let mut items = quest_rows(3277..=3292);
    items.push((3276, "Mark of Champion", false));
    let (mut w, mut rx, n) = setup(39, &items, &[30624, 30196]);
    talk(&mut w, &mut rx, n[0], Q);
    seed_started(&mut w, PLAYER, Q, 13);
    give(&mut w, 3292, 100);
    give(&mut w, 3285, 1);
    talk_page!(w, rx, n[1], Q, "30196-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    assert_eq!(item_count(&w, PLAYER, 3292), 0);
    talk_page!(w, rx, n[0], Q, "30624-17.htm");
    assert_eq!(item_count(&w, PLAYER, 3276), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00223_gates_and_reinforcements() {
    const Q: &str = "Q00223_TestOfTheChampion";
    let (mut w, mut rx, n) = setup(38, &quest_rows(3277..=3292), &[30624]);
    talk_page!(w, rx, n[0], Q, "30624-01.htm");
    set_class(&mut w, 45); // Orc Raider
    talk_page!(w, rx, n[0], Q, "30624-02.htm");
    set_level(&mut w, 39);
    talk_page!(w, rx, n[0], Q, "30624-04.htm");
    // A Harpy hit at cond 6: getRandomBoolean true (0), then the loop bound
    // rolls 0 (→ 2: spawn), the spawn rolls its offset, 0 again (→ 2: stop):
    // one matriarch.
    seed_started(&mut w, PLAYER, Q, 6);
    let harpy = NPC_OID + 50;
    add_test_npc(&mut w, harpy, 20145, "Monster", 40, 200, 200, 0);
    add_test_npc(&mut w, NPC_OID + 51, 27088, "Monster", 40, 9000, 9000, 0);
    let before = npcs_of(&mut w, 27088).len();
    w.force_rolls([0; 20]);
    quests::notify_attack(&mut w, PLAYER, harpy, 20145, None, false);
    w.clear_forced_rolls();
    assert_eq!(npcs_of(&mut w, 27088).len(), before + 1);
    // Script value 1: the second hit calls nobody.
    w.force_rolls([0, 9, 9, 9]);
    quests::notify_attack(&mut w, PLAYER, harpy, 20145, None, false);
    w.clear_forced_rolls();
    assert_eq!(npcs_of(&mut w, 27088).len(), before + 1);
}

// ---------------------------------------------------------------------------
// Q224 Test of Sagittarius
// ---------------------------------------------------------------------------

#[test]
fn q00224_test_of_sagittarius() {
    const Q: &str = "Q00224_TestOfSagittarius";
    let mut items = quest_rows(3294..=3306);
    items.extend([(3028, "Crescent Moon Bow", true), (17, "Wooden Arrow", false), (3293, "Mark of Sagittarius", false)]);
    // Bernard, Hamil, Sir Aron Tanford, Vokian, Gauen.
    let (mut w, mut rx, n) = setup(39, &items, &[30702, 30626, 30653, 30514, 30717]);
    set_class(&mut w, 22); // Elven Scout
    talk_page!(w, rx, n[0], Q, "30702-03.htm");
    event_page!(w, rx, n[0], Q, "30702-04.htm", "30702-04.htm");
    talk_page!(w, rx, n[0], Q, "30702-05.htm");
    talk_page!(w, rx, n[1], Q, "30626-01.htm");
    event_page!(w, rx, n[1], Q, "30626-03.htm", "30626-03.htm");
    talk_page!(w, rx, n[2], Q, "30653-01.htm");
    event_page!(w, rx, n[2], Q, "30653-02.htm", "30653-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    // Ants: getRandomBoolean (0 = true); the tenth rune → cond 4, silently.
    kill_with(&mut w, 20079, &[1]);
    assert_eq!(item_count(&w, PLAYER, 3298), 0);
    give(&mut w, 3298, 9);
    kill_with(&mut w, 20090, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[1], Q, "30626-05.htm");
    event_page!(w, rx, n[1], Q, "30626-07.htm", "30626-07.htm");
    assert_eq!(item_count(&w, PLAYER, 3298), 0);
    talk_page!(w, rx, n[3], Q, "30514-01.htm");
    event_page!(w, rx, n[3], Q, "30514-02.htm", "30514-02.htm");
    give(&mut w, 3299, 9);
    kill_with(&mut w, 20269, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    assert_eq!(item_count(&w, PLAYER, 3301), 1);
    talk_page!(w, rx, n[3], Q, "30514-04.htm");
    talk_page!(w, rx, n[1], Q, "30626-09.htm");
    assert_eq!((item_count(&w, PLAYER, 3299), item_count(&w, PLAYER, 3297)), (0, 1));
    talk_page!(w, rx, n[4], Q, "30717-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    // The four bow parts: getRandom(10) < 1.
    kill_with(&mut w, 20233, &[1]);
    assert_eq!(item_count(&w, PLAYER, 3304), 0);
    kill_with(&mut w, 20233, &[0]);
    kill_with(&mut w, 20551, &[0]);
    kill_with(&mut w, 20563, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    kill_with(&mut w, 20230, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    talk_page!(w, rx, n[4], Q, "30717-02.htm");
    assert_eq!((item_count(&w, PLAYER, 3028), item_count(&w, PLAYER, 17)), (1, 10));
    talk_page!(w, rx, n[1], Q, "30626-11.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(13));
    // Leto: (blood - 120) * 5 > getRandom(100) calls Kadesh, else a blood.
    crate::game_loop::space::position::set_position(&mut w, PLAYER, (100, 100, 0));
    register_npc(&mut w, 27090, "Monster", 40);
    kill_with(&mut w, 20577, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3306), 1);
    give(&mut w, 3306, 120);
    kill_with(&mut w, 20577, &[5]);
    assert_eq!(item_count(&w, PLAYER, 3306), 122);
    kill_with(&mut w, 20577, &[9]);
    assert_eq!(item_count(&w, PLAYER, 3306), 0);
    assert_eq!(npcs_of(&mut w, 27090).len(), 1);
    // Kadesh killed without the bow comes back; with it → cond 14.
    kill_with(&mut w, 27090, &[]);
    assert_eq!(npcs_of(&mut w, 27090).len(), 3);
    equip_weapon_row(&mut w, PLAYER, 3028);
    kill_with(&mut w, 27090, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    assert_eq!(item_count(&w, PLAYER, 3300), 1);
    talk_page!(w, rx, n[1], Q, "30626-13.htm");
    assert_eq!(item_count(&w, PLAYER, 3293), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00224_gates() {
    const Q: &str = "Q00224_TestOfSagittarius";
    let (mut w, mut rx, n) = setup(39, &quest_rows([3294]), &[30702]);
    set_class(&mut w, 1);
    talk_page!(w, rx, n[0], Q, "30702-02.htm");
    set_class(&mut w, 35); // Assassin
    set_level(&mut w, 38);
    talk_page!(w, rx, n[0], Q, "30702-01.htm");
    event(&mut w, &mut rx, Q, "30702-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q225 Test of the Searcher
// ---------------------------------------------------------------------------

#[test]
fn q00225_test_of_the_searcher() {
    const Q: &str = "Q00225_TestOfTheSearcher";
    let mut items = quest_rows(2784..=2808);
    items.push((2809, "Mark of Searcher", false));
    // Luther, Alex, Leirynn, Borys, Tyra, Jax, Tree.
    let (mut w, mut rx, n) =
        setup(39, &items, &[30690, 30291, 30728, 30729, 30420, 30730, 30627]);
    set_class(&mut w, 54); // Scavenger
    talk_page!(w, rx, n[0], Q, "30690-04.htm");
    event_page!(w, rx, n[0], Q, "30690-05.htm", "30690-05.htm");
    talk_page!(w, rx, n[0], Q, "30690-06.htm");
    talk_page!(w, rx, n[1], Q, "30291-01.htm");
    talk_page!(w, rx, n[2], Q, "30728-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    // A Delu shaman hit with Leirynn's first order calls one Neer bodyguard.
    let shaman = NPC_OID + 50;
    add_test_npc(&mut w, shaman, 20781, "Monster", 40, 300, 300, 0);
    add_test_npc(&mut w, NPC_OID + 51, 27092, "Monster", 40, 9000, 9000, 0);
    quests::notify_attack(&mut w, PLAYER, shaman, 20781, None, false);
    quests::notify_attack(&mut w, PLAYER, shaman, 20781, None, false);
    assert_eq!(npcs_of(&mut w, 27092).len(), 2);
    give(&mut w, 2787, 9);
    kill_with(&mut w, 20781, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[2], Q, "30728-03.htm");
    kill_with(&mut w, 27093, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_page!(w, rx, n[2], Q, "30728-05.htm");
    talk_page!(w, rx, n[1], Q, "30291-04.htm");
    event_page!(w, rx, n[1], Q, "30291-07.htm", "30291-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, n[3], Q, "30729-01.htm");
    talk_page!(w, rx, n[4], Q, "30420-01.htm");
    event_page!(w, rx, n[4], Q, "30420-01a.htm", "30420-01a.htm");
    give(&mut w, 2797, 9);
    kill_with(&mut w, 20555, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    talk_page!(w, rx, n[4], Q, "30420-03.htm");
    talk_page!(w, rx, n[3], Q, "30729-03.htm");
    talk_page!(w, rx, n[5], Q, "30730-01.htm");
    event_page!(w, rx, n[5], Q, "30730-01d.htm", "30730-01d.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    // Torn map pieces (getRandomBoolean, 0 = true): four make a map.
    kill_with(&mut w, 20551, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2801), 0);
    for _ in 0..4 {
        kill_with(&mut w, 20551, &[0]);
    }
    assert_eq!((item_count(&w, PLAYER, 2801), item_count(&w, PLAYER, 2803)), (0, 1));
    kill_with(&mut w, 20551, &[0]);
    assert_eq!(item_count(&w, PLAYER, 2801), 0);
    for _ in 0..4 {
        kill_with(&mut w, 20144, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, n[5], Q, "30730-03.htm");
    assert_eq!(item_count(&w, PLAYER, 2805), 1);
    // The tree spawns the chest once, with a five-minute despawn timer.
    register_npc(&mut w, 30628, "Folk", 40);
    talk_page!(w, rx, n[6], Q, "30627-01.htm");
    event_page!(w, rx, n[6], Q, "30627-01a.htm", "30627-01a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    let chests = npcs_of(&mut w, 30628);
    assert_eq!(chests.len(), 1);
    event(&mut w, &mut rx, Q, "30627-01a.htm");
    assert_eq!(npcs_of(&mut w, 30628).len(), 1);
    crate::game_loop::space::position::set_position(&mut w, chests[0], (110, 0, 0));
    talk_page!(w, rx, chests[0], Q, "30628-01.htm");
    event_page!(w, rx, chests[0], Q, "30628-01a.htm", "30628-01a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    assert_eq!(item_count(&w, PLAYER, 2807), 20);
    assert!(npcs_of(&mut w, 30628).is_empty());
    talk_page!(w, rx, n[1], Q, "30291-11.htm");
    talk_page!(w, rx, n[0], Q, "30690-08.htm");
    assert_eq!(item_count(&w, PLAYER, 2809), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00225_chest_despawns_after_five_minutes_and_gates() {
    const Q: &str = "Q00225_TestOfTheSearcher";
    let (mut w, mut rx, n) = setup(38, &quest_rows(2784..=2808), &[30690, 30627]);
    talk_page!(w, rx, n[0], Q, "30690-01.htm");
    set_class(&mut w, 7); // Rogue
    talk_page!(w, rx, n[0], Q, "30690-02.htm");
    set_level(&mut w, 39);
    talk_page!(w, rx, n[0], Q, "30690-03.htm");
    seed_started(&mut w, PLAYER, Q, 16);
    register_npc(&mut w, 30628, "Folk", 40);
    talk_page!(w, rx, n[1], Q, "30627-01.htm");
    event(&mut w, &mut rx, Q, "30627-01a.htm");
    assert_eq!(npcs_of(&mut w, 30628).len(), 1);
    advance_ticks(&mut w, 3001);
    assert!(npcs_of(&mut w, 30628).is_empty());
    // Free again: a new chest, no second key (cond is 17 now).
    event(&mut w, &mut rx, Q, "30627-01a.htm");
    assert_eq!(npcs_of(&mut w, 30628).len(), 1);
    assert_eq!(item_count(&w, PLAYER, 2806), 1);
}
