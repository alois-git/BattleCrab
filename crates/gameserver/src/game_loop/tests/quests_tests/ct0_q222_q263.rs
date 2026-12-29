//! Tests of the CT_0 quest re-port Q222–Q263 (inventory batch 1 after the
//! re-split), and of its `QuestCtx` helpers (`game_loop/quests/ctx_q222.rs`).
//! Same patterns as `ct0_reference.rs`: real bypasses, pages compared with
//! the shipped files.

use super::*;

/// A quest world at `level` with `items` registered and `npcs` placed in a
/// row next to the player (object ids `NPC_OID`, `NPC_OID + 1`, …).
pub(super) fn setup(level: i32, items: &[(i32, &str, bool)], npcs: &[i32]) -> (World, Rx, Vec<i32>) {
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
pub(super) fn quest_rows(ids: impl IntoIterator<Item = i32>) -> Vec<(i32, &'static str, bool)> {
    ids.into_iter().map(|id| (id, "Item", true)).collect()
}

pub(super) fn give(world: &mut World, item: i32, count: i64) {
    inventory::add_inventory_item(world, PLAYER, item, count).unwrap();
}

pub(super) fn set_level(world: &mut World, level: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
}

pub(super) fn set_race(world: &mut World, race: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().race = race;
}

/// Kill a fresh `npc_id` for the player with the forced `rolls`. The mob
/// takes the next free NPC object id, so it never lands on an NPC a quest
/// spawned.
pub(super) fn kill_with(world: &mut World, npc_id: i32, rolls: &[i32]) {
    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    add_test_npc(world, oid, npc_id, "Monster", 40, 30, 0, 0);
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

/// Whether any drained packet carries `text` (UTF-16LE, as NpcSay writes it).
pub(super) fn said(pkts: &[Vec<u8>], text: &str) -> bool {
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
pub(super) use {event_page, talk_page};

/// Talks to `npc`, then clicks `links` one after the other. Each link must be on
/// the page that is open, because the server refuses any other. Returns the last
/// page.
pub(super) fn talk_and_click(w: &mut World, rx: &mut Rx, npc: i32, quest: &str, links: &[&str]) -> Option<String> {
    let mut open_page = talk(w, rx, npc, quest);
    for link in links {
        let html = open_page.unwrap_or_default();
        assert!(html.contains(&format!("{quest} {link}\"")), "no link {link} on this page: {html}");
        open_page = event(w, rx, quest, link);
    }
    open_page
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
    event_page!(w, rx, n[0], Q, "30623-07.htm", "30623-07a.htm");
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
fn q00223_test_of_the_champion() {
    const Q: &str = "Q00223_TestOfTheChampion";
    let mut items = quest_rows(3277..=3292);
    items.push((3276, "Mark of Champion", false));
    // Ascalon, Mason, Groot, Mouen.
    let (mut w, mut rx, n) = setup(39, &items, &[30624, 30625, 30093, 30196]);
    set_class(&mut w, 1); // Warrior
    talk_page!(w, rx, n[0], Q, "30624-03.htm");
    event_page!(w, rx, n[0], Q, "30624-06.htm", "30624-06a.htm");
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
    // Leto Lizardman: 50 % (roll < 500000).
    kill_with(&mut w, 20577, &[500_000]);
    assert_eq!(item_count(&w, PLAYER, 3292), 0);
    kill_with(&mut w, 20577, &[499_999]);
    assert_eq!(item_count(&w, PLAYER, 3292), 1);
    // Overlord: 50 % + 5 × 10 % = always.
    for _ in 0..99 {
        kill_with(&mut w, 20582, &[999_999]);
    }
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3292)), (Some(13), 100));
    talk_page!(w, rx, n[3], Q, "30196-08.htm");
    talk_page!(w, rx, n[0], Q, "30624-17.htm");
    assert_eq!(item_count(&w, PLAYER, 3276), 1);
    assert!(quest_completed(&w, PLAYER, Q));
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
    event_page!(w, rx, n[0], Q, "30702-04.htm", "30702-04a.htm");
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

#[test]
fn q00224_a_bow_part_drops_once() {
    const Q: &str = "Q00224_TestOfSagittarius";
    const ROAD_SCAVENGER: i32 = 20551;
    const MITHRIL_CLIP: i32 = 3302;
    let (mut w, _rx, _) = setup(39, &quest_rows(3294..=3306), &[]);
    seed_started(&mut w, PLAYER, Q, 10);
    for _ in 0..2 {
        kill_with(&mut w, ROAD_SCAVENGER, &[0]);
        w.clear_forced_rolls();
    }
    assert_eq!(item_count(&w, PLAYER, MITHRIL_CLIP), 1);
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
    event_page!(w, rx, n[0], Q, "30690-05.htm", "30690-05a.htm");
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
    register_npc(&mut w, 30628, "Folk", 40);
    talk_page!(w, rx, n[6], Q, "30627-01.htm");
    event_page!(w, rx, n[6], Q, "30627-01a.htm", "30627-01a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    let chests = npcs_of(&mut w, 30628);
    assert_eq!(chests.len(), 1);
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

#[test]
fn q00225_another_players_chest_does_not_keep_the_key_back() {
    const Q: &str = "Q00225_TestOfTheSearcher";
    let (mut w, mut rx, n) = setup(39, &quest_rows(2784..=2808), &[30627]);
    register_npc(&mut w, 30628, "Folk", 40);
    seed_started(&mut w, PLAYER, Q, 17);
    for _ in 0..6 {
        talk_and_click(&mut w, &mut rx, n[0], Q, &["30627-01a.htm"]);
    }
    assert_eq!(npcs_of(&mut w, 30628).len(), 5, "five chests at most");
    seed_started(&mut w, PLAYER, Q, 16);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30627-01a.htm"]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16), "all five chests are there");
    let chest = npcs_of(&mut w, 30628)[0];
    npc::npc_do_die(&mut w, chest, PLAYER);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30627-01a.htm"]);
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2806)), (Some(17), 1));
}

// ---------------------------------------------------------------------------
// Q226 Test of the Healer
// ---------------------------------------------------------------------------

#[test]
fn q00226_test_of_the_healer() {
    const Q: &str = "Q00226_TestOfTheHealer";
    let mut items = quest_rows(2810..=2819);
    items.extend([(2820, "Mark of Healer", false), (57, "Adena", false)]);
    // Bandellos, Perrin, Allana, Gupu, Windy, Sorius, Daurin, Darkelf, Piper, Kristina.
    let (mut w, mut rx, n) = setup(
        39,
        &items,
        &[30473, 30428, 30424, 30658, 30660, 30327, 30674, 30661, 30662, 30665],
    );
    for id in [27134, 27122, 27123, 27124, 27125, 27126, 27127] {
        register_npc(&mut w, id, "Monster", 40);
    }
    crate::game_loop::space::position::set_position(&mut w, PLAYER, (100, 100, 0));
    set_class(&mut w, 15); // Cleric
    talk_page!(w, rx, n[0], Q, "30473-03.htm");
    event_page!(w, rx, n[0], Q, "30473-04.htm", "30473-04a.htm");
    talk_page!(w, rx, n[0], Q, "30473-05.htm");
    talk_page!(w, rx, n[1], Q, "30428-01.htm");
    event_page!(w, rx, n[1], Q, "30428-02.htm", "30428-02.htm");
    let tatoma = npcs_of(&mut w, 27134);
    assert_eq!(tatoma.len(), 1);
    // Tatoma killed → cond 3; its despawn timer is cancelled.
    crate::game_loop::space::position::set_position(&mut w, tatoma[0], (130, 100, 0));
    npc::npc_do_die(&mut w, tatoma[0], PLAYER);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30428-03.htm");
    talk_page!(w, rx, n[2], Q, "30424-01.htm");
    talk_page!(w, rx, n[3], Q, "30658-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    event_page!(w, rx, n[3], Q, "30658-02.htm", "30658-05.htm");
    give(&mut w, 57, 100_000);
    event_page!(w, rx, n[3], Q, "30658-02.htm", "30658-02.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 57)), (Some(7), 0));
    talk_page!(w, rx, n[4], Q, "30660-01.htm");
    event_page!(w, rx, n[4], Q, "30660-03.htm", "30660-03.htm");
    talk_page!(w, rx, n[3], Q, "30658-06.htm");
    assert_eq!(item_count(&w, PLAYER, 2813), 1);
    event_page!(w, rx, n[3], Q, "30658-07.htm", "30658-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    talk_page!(w, rx, n[5], Q, "30327-01.htm");
    talk_page!(w, rx, n[6], Q, "30674-01.htm");
    event_page!(w, rx, n[6], Q, "30674-02.htm", "30674-02.htm");
    let ambush = |w: &mut World| (npcs_of(w, 27122).len(), npcs_of(w, 27123).len());
    assert_eq!(ambush(&mut w), (2, 1));
    // Daurin calls nobody while all three are there. When only two are left, he
    // calls an agent and a leader.
    talk_page!(w, rx, n[6], Q, "30674-02a.htm");
    assert_eq!(ambush(&mut w), (2, 1));
    let leader = npcs_of(&mut w, 27123)[0];
    npc::despawn_npc_by_oid(&mut w, leader);
    talk_page!(w, rx, n[6], Q, "30674-02a.htm");
    assert_eq!(ambush(&mut w), (3, 1));
    // Three agents, but no leader.
    let leader = npcs_of(&mut w, 27123)[0];
    npc::despawn_npc_by_oid(&mut w, leader);
    talk_page!(w, rx, n[6], Q, "30674-02a.htm");
    assert_eq!(ambush(&mut w), (3, 1));
    kill_with(&mut w, 27123, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, n[6], Q, "30674-03.htm");
    talk_page!(w, rx, n[8], Q, "30662-01.htm");
    // The dark elf calls three assassins; at cond 14 it tops them up.
    w.force_rolls([0; 12]);
    talk_page!(w, rx, n[7], Q, "30661-01.htm");
    w.clear_forced_rolls();
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    let assassins = npcs_of(&mut w, 27124);
    assert_eq!(assassins.len(), 3);
    npc::despawn_npc_by_oid(&mut w, assassins[0]);
    talk_page!(w, rx, n[7], Q, "30661-01.htm");
    assert_eq!(npcs_of(&mut w, 27124).len(), 3);
    kill_with(&mut w, 27124, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, n[7], Q, "30661-02.htm");
    kill_with(&mut w, 27125, &[]);
    talk_page!(w, rx, n[7], Q, "30661-03.htm");
    assert_eq!(npcs_of(&mut w, 27126).len(), 2);
    kill_with(&mut w, 27127, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
    talk_page!(w, rx, n[7], Q, "30661-04.htm");
    talk_page!(w, rx, n[8], Q, "30662-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(21));
    talk_page!(w, rx, n[9], Q, "30665-01.htm");
    event_page!(w, rx, n[9], Q, "30665-02.htm", "30665-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(22));
    talk_page!(w, rx, n[5], Q, "30327-03.htm");
    // Still holding Gupu's golden statue: Bandellos offers the bigger reward.
    talk_page!(w, rx, n[0], Q, "30473-07.htm");
    event_page!(w, rx, n[0], Q, "30473-09.htm", "30473-09.htm");
    assert_eq!((item_count(&w, PLAYER, 2820), item_count(&w, PLAYER, 2813)), (1, 0));
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00226_gates_orphan_and_tatoma_timeout() {
    const Q: &str = "Q00226_TestOfTheHealer";
    let (mut w, mut rx, n) = setup(38, &quest_rows(2810..=2819), &[30473, 30428, 30659, 30658]);
    register_npc(&mut w, 27134, "Monster", 40);
    talk_page!(w, rx, n[0], Q, "30473-01.htm");
    set_class(&mut w, 29); // Oracle
    talk_page!(w, rx, n[0], Q, "30473-02.htm");
    set_level(&mut w, 39);
    talk_page!(w, rx, n[0], Q, "30473-03.htm");
    event(&mut w, &mut rx, Q, "30473-04.htm");
    // getRandom(1, 5) = 1 + roll(5).
    w.force_roll(3);
    talk_page!(w, rx, n[2], Q, "30659-04.htm");
    talk(&mut w, &mut rx, n[1], Q);
    event(&mut w, &mut rx, Q, "30428-02.htm");
    assert_eq!(npcs_of(&mut w, 27134).len(), 1);
    advance_ticks(&mut w, 2001);
    assert!(npcs_of(&mut w, 27134).is_empty());
    // Perrin calls him again.
    talk_and_click(&mut w, &mut rx, n[1], Q, &["30428-02.htm"]);
    let tatoma = npcs_of(&mut w, 27134);
    assert_eq!(tatoma.len(), 1);
    kill_next_to_player(&mut w, tatoma[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    // A player who refused Gupu's errand skips it.
    seed_started(&mut w, PLAYER, Q, 5);
    talk(&mut w, &mut rx, n[3], Q);
    event(&mut w, &mut rx, Q, "30658-03.htm");
    talk_page!(w, rx, n[3], Q, "30658-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    // Later in the quest, talking to him again loses nothing.
    seed_started(&mut w, PLAYER, Q, 19);
    set_var(&mut w, Q, "gupu", "1");
    talk(&mut w, &mut rx, n[3], Q);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
}

// ---------------------------------------------------------------------------
// Q227 Test of the Reformer
// ---------------------------------------------------------------------------

/// Move a quest-spawned NPC next to the player so it can be talked to.
fn bring(w: &mut World, oid: i32) {
    crate::game_loop::space::position::set_position(w, oid, (80, 40, 0));
}

fn kill_next_to_player(w: &mut World, monster: i32) {
    bring(w, monster);
    npc::npc_do_die(w, monster, PLAYER);
}

fn most_hated(w: &World, monster: i32) -> Option<i32> {
    w.objects.get_component::<AggroList>(&monster).and_then(AggroList::most_hated)
}

#[test]
fn q00227_test_of_the_reformer() {
    const Q: &str = "Q00227_TestOfTheReformer";
    let mut items = quest_rows(2822..=2839);
    items.extend([(3037, "Kakan's Letter", true), (2821, "Mark of Reformer", false)]);
    // Pupina, Sla, Katari, Kakan, Nyakuri, Ramus.
    let (mut w, mut rx, n) = setup(39, &items, &[30118, 30666, 30668, 30669, 30670, 30667]);
    for (id, kind) in [(27128, "Monster"), (27129, "Monster"), (27130, "Monster"), (27131, "Monster"), (27132, "Monster"), (30732, "Folk")] {
        register_npc(&mut w, id, kind, 40);
    }
    set_class(&mut w, 42); // Shillien Oracle
    talk_page!(w, rx, n[0], Q, "30118-03.htm");
    event_page!(w, rx, n[0], Q, "30118-04.htm", "30118-04b.htm");
    talk_page!(w, rx, n[0], Q, "30118-04a.htm");
    // Nameless Revenant: only a kill after Disrupt Undead counts.
    let revenant = |w: &mut World, oid: i32, skill: Option<i32>| {
        add_test_npc(w, oid, 27099, "Monster", 40, 30, 0, 0);
        quests::notify_attack(w, PLAYER, oid, 27099, skill, false);
        npc::npc_do_die(w, oid, PLAYER);
    };
    revenant(&mut w, NPC_OID + 100, None);
    assert_eq!(item_count(&w, PLAYER, 2831), 0);
    revenant(&mut w, NPC_OID + 101, Some(1031));
    assert_eq!(item_count(&w, PLAYER, 2831), 1);
    give(&mut w, 2831, 5);
    revenant(&mut w, NPC_OID + 102, Some(1031));
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2831)), (Some(2), 0));
    let aruraune = npcs_of(&mut w, 27128);
    assert_eq!(aruraune.len(), 1);
    kill_next_to_player(&mut w, aruraune[0]);
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2832)), (Some(3), 1));
    talk_page!(w, rx, n[0], Q, "30118-05.htm");
    event_page!(w, rx, n[0], Q, "30118-06.htm", "30118-06.htm");
    talk_page!(w, rx, n[1], Q, "30666-01.htm");
    event_page!(w, rx, n[1], Q, "30666-04.htm", "30666-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    // Katari: the pilgrim and the inspector, once.
    talk_page!(w, rx, n[2], Q, "30668-01.htm");
    talk_page!(w, rx, n[2], Q, "30668-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    let (pilgrim, inspector) = (npcs_of(&mut w, 30732), npcs_of(&mut w, 27129));
    assert_eq!((pilgrim.len(), inspector.len()), (1, 1));
    kill_next_to_player(&mut w, inspector[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    bring(&mut w, pilgrim[0]);
    talk_page!(w, rx, pilgrim[0], Q, "30732-01.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2826)), (Some(8), 1));
    // At cond 8 the next 5 s tick clears the pair.
    advance_ticks(&mut w, 51);
    assert!(npcs_of(&mut w, 30732).is_empty());
    talk_page!(w, rx, n[2], Q, "30668-02.htm");
    let betrayer = npcs_of(&mut w, 27130);
    assert_eq!(betrayer.len(), 1);
    advance_ticks(&mut w, 590);
    assert_eq!(npcs_of(&mut w, 27130), betrayer, "he stays for a minute");
    kill_next_to_player(&mut w, betrayer[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    talk_page!(w, rx, n[2], Q, "30668-03.htm");
    talk_page!(w, rx, n[1], Q, "30666-06.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2825)), (Some(11), 3));
    // Kakan: the werewolf never resists magic, and flees from a melee hit.
    talk_page!(w, rx, n[3], Q, "30669-01.htm");
    event_page!(w, rx, n[3], Q, "30669-03.htm", "30669-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    let wolf = npcs_of(&mut w, 27131);
    assert_eq!(wolf.len(), 1);
    let pilgrim = npcs_of(&mut w, 30732);
    assert_eq!(pilgrim.len(), 1);
    assert_eq!(most_hated(&w, wolf[0]), Some(pilgrim[0]));
    assert_eq!(
        crate::game_loop::helpers::stat_value(&w, wolf[0], crate::model::stats::Stat::MagicSuccessRes, 1.0),
        0.0
    );
    quests::notify_attack(&mut w, PLAYER, wolf[0], 27131, Some(1177), false);
    advance_ticks(&mut w, 11);
    assert_eq!(npcs_of(&mut w, 27131).len(), 1);
    quests::notify_attack(&mut w, PLAYER, wolf[0], 27131, None, false);
    advance_ticks(&mut w, 11);
    assert!(npcs_of(&mut w, 27131).is_empty());
    event(&mut w, &mut rx, Q, "30669-03.htm");
    let wolf = npcs_of(&mut w, 27131);
    assert_eq!(wolf.len(), 1);
    kill_next_to_player(&mut w, wolf[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(13));
    talk_page!(w, rx, n[3], Q, "30669-04.htm");
    talk_page!(w, rx, n[4], Q, "30670-01.htm");
    event_page!(w, rx, n[4], Q, "30670-03.htm", "30670-03.htm");
    let krudel = npcs_of(&mut w, 27132);
    assert_eq!(krudel.len(), 1);
    let attacks_a_pilgrim = |w: &mut World| npcs_of(w, 30732).contains(&most_hated(w, krudel[0]).unwrap());
    assert!(attacks_a_pilgrim(&mut w));
    for _ in 0..2 {
        quests::notify_attack(&mut w, PLAYER, krudel[0], 27132, None, false);
    }
    assert_eq!(most_hated(&w, krudel[0]), Some(PLAYER));
    kill_next_to_player(&mut w, krudel[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16));
    talk_page!(w, rx, n[4], Q, "30670-04.htm");
    talk_page!(w, rx, n[5], Q, "30667-01.htm");
    assert_eq!(item_count(&w, PLAYER, 2825), 0);
    for mob in [20404, 20104, 20102, 20022] {
        kill_with(&mut w, mob, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    kill_with(&mut w, 20100, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
    talk_page!(w, rx, n[5], Q, "30667-03.htm");
    talk_page!(w, rx, n[1], Q, "30666-07.htm");
    assert_eq!(item_count(&w, PLAYER, 2821), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00227_nyakuri_calls_the_krudel_lizardman_again() {
    const Q: &str = "Q00227_TestOfTheReformer";
    let (mut w, mut rx, n) = setup(39, &quest_rows(2822..=2839), &[30670]);
    register_npc(&mut w, 27132, "Monster", 40);
    seed_started(&mut w, PLAYER, Q, 14);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30670-03.htm"]);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30670-03.htm"]);
    assert_eq!(npcs_of(&mut w, 27132).len(), 1);
    advance_ticks(&mut w, 2991);
    assert!(npcs_of(&mut w, 27132).is_empty());
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30670-03.htm"]);
    let krudel = npcs_of(&mut w, 27132);
    kill_next_to_player(&mut w, krudel[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16));
}

/// The one who hits the werewolf may not be on the quest.
#[test]
fn q00227_the_werewolf_flees_from_any_player() {
    let (mut w, _rx, _) = setup(39, &quest_rows(2822..=2839), &[30669]);
    let werewolf = NPC_OID + 50;
    add_test_npc(&mut w, werewolf, 27131, "Monster", 40, 300, 300, 0);
    quests::notify_attack(&mut w, PLAYER, werewolf, 27131, None, false);
    advance_ticks(&mut w, 11);
    assert!(npcs_of(&mut w, 27131).is_empty());
}

#[test]
fn q00227_gates() {
    const Q: &str = "Q00227_TestOfTheReformer";
    let (mut w, mut rx, n) = setup(38, &quest_rows([2822]), &[30118]);
    talk_page!(w, rx, n[0], Q, "30118-02.htm");
    set_class(&mut w, 15); // Cleric
    talk_page!(w, rx, n[0], Q, "30118-01.htm");
    event(&mut w, &mut rx, Q, "30118-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q228 Test of Magus
// ---------------------------------------------------------------------------

#[test]
fn q00228_test_of_magus() {
    const Q: &str = "Q00228_TestOfMagus";
    let mut items = quest_rows(2841..=2863);
    items.push((2840, "Mark of Magus", false));
    // Rukal, Parina, Casian, Undine, Salamander, Sylph, Snake.
    let (mut w, mut rx, n) = setup(39, &items, &[30629, 30391, 30612, 30413, 30411, 30412, 30409]);
    set_class(&mut w, 39); // Dark Wizard
    talk_page!(w, rx, n[0], Q, "30629-03.htm");
    event_page!(w, rx, n[0], Q, "30629-04.htm", "30629-04a.htm");
    talk_page!(w, rx, n[1], Q, "30391-01.htm");
    event_page!(w, rx, n[1], Q, "30391-02.htm", "30391-02.htm");
    talk_page!(w, rx, n[2], Q, "30612-01.htm");
    event_page!(w, rx, n[2], Q, "30612-02.htm", "30612-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    drain(&mut rx);
    kill_with(&mut w, 27095, &[]);
    assert!(said(&drain(&mut rx), "I am a tree of nothing... a tree... that knows where to return..."));
    kill_with(&mut w, 27095, &[]);
    assert_eq!(item_count(&w, PLAYER, 2844), 1);
    kill_with(&mut w, 27096, &[]);
    kill_with(&mut w, 27097, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30629-08.htm");
    event_page!(w, rx, n[0], Q, "30629-10.htm", "30629-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    // Water: Undine charm, drops at getRandom(10) < 3 (Toad Lord).
    talk_page!(w, rx, n[3], Q, "30413-01.htm");
    kill_with(&mut w, 20231, &[3]);
    assert_eq!(item_count(&w, PLAYER, 2848), 0);
    kill_with(&mut w, 20231, &[2]);
    assert_eq!(item_count(&w, PLAYER, 2848), 1);
    talk_page!(w, rx, n[3], Q, "30413-02.htm");
    give(&mut w, 2848, 19);
    talk_page!(w, rx, n[3], Q, "30413-03.htm");
    assert_eq!(item_count(&w, PLAYER, 2856), 1);
    talk_page!(w, rx, n[3], Q, "30413-04.htm");
    // Fire: getRandom(10) < 5.
    talk_page!(w, rx, n[4], Q, "30411-01.htm");
    kill_with(&mut w, 27098, &[4]);
    give(&mut w, 2849, 4);
    talk_page!(w, rx, n[4], Q, "30411-03.htm");
    // Wind: the button gives the charm; harpies always drop.
    talk_page!(w, rx, n[5], Q, "30412-01.htm");
    event_page!(w, rx, n[5], Q, "30412-02.htm", "30412-02.htm");
    kill_with(&mut w, 20145, &[]);
    assert_eq!(item_count(&w, PLAYER, 2850), 1);
    talk_page!(w, rx, n[5], Q, "30412-03.htm");
    give(&mut w, 2850, 19);
    give(&mut w, 2851, 10);
    give(&mut w, 2852, 10);
    talk_page!(w, rx, n[5], Q, "30412-04.htm");
    // Earth: the last tone → cond 6.
    talk_page!(w, rx, n[6], Q, "30409-01.htm");
    event_page!(w, rx, n[6], Q, "30409-03.htm", "30409-03.htm");
    for mob in [20564, 20565, 20566] {
        kill_with(&mut w, mob, &[]);
    }
    give(&mut w, 2853, 9);
    give(&mut w, 2854, 9);
    give(&mut w, 2855, 9);
    talk_page!(w, rx, n[6], Q, "30409-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_page!(w, rx, n[0], Q, "30629-12.htm");
    assert_eq!(item_count(&w, PLAYER, 2840), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00228_gates() {
    const Q: &str = "Q00228_TestOfMagus";
    let (mut w, mut rx, n) = setup(38, &quest_rows([2841]), &[30629]);
    talk_page!(w, rx, n[0], Q, "30629-01.htm");
    set_class(&mut w, 26); // Elven Wizard
    talk_page!(w, rx, n[0], Q, "30629-02.htm");
    event(&mut w, &mut rx, Q, "30629-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q229 Test of Witchcraft
// ---------------------------------------------------------------------------

#[test]
fn q00229_test_of_witchcraft() {
    const Q: &str = "Q00229_TestOfWitchcraft";
    let mut items = quest_rows(3308..=3335);
    items.extend([(3029, "Sword of Binding", true), (3307, "Mark of Witchcraft", false)]);
    // Orim, Alexandria, Iker, Kaira, Lara, Nestle, Leopold, Vasper, Vadin, Evert.
    let (mut w, mut rx, n) = setup(
        39,
        &items,
        &[30630, 30098, 30110, 30476, 30063, 30314, 30435, 30417, 30188, 30633],
    );
    register_npc(&mut w, 27101, "Monster", 40);
    set_class(&mut w, 11); // Wizard
    talk_page!(w, rx, n[0], Q, "30630-03.htm");
    event_page!(w, rx, n[0], Q, "30630-08.htm", "30630-08a.htm");
    talk_page!(w, rx, n[1], Q, "30098-01.htm");
    event_page!(w, rx, n[1], Q, "30098-03.htm", "30098-03.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), quest_var_int(&w, PLAYER, Q, "gem456")), (Some(2), 1));
    // Gem 1: Iker's list.
    talk_page!(w, rx, n[2], Q, "30110-01.htm");
    event_page!(w, rx, n[2], Q, "30110-03.htm", "30110-03.htm");
    kill_with(&mut w, 20557, &[]);
    kill_with(&mut w, 20577, &[5]);
    assert_eq!(item_count(&w, PLAYER, 3312), 0);
    kill_with(&mut w, 20581, &[6]);
    assert_eq!(item_count(&w, PLAYER, 3312), 1);
    talk_page!(w, rx, n[2], Q, "30110-04.htm");
    give(&mut w, 3311, 19);
    give(&mut w, 3312, 19);
    give(&mut w, 3313, 20);
    talk_page!(w, rx, n[2], Q, "30110-05.htm");
    assert_eq!(item_count(&w, PLAYER, 3317), 1);
    // Gem 2: Kaira.
    talk_page!(w, rx, n[3], Q, "30476-01.htm");
    event_page!(w, rx, n[3], Q, "30476-02.htm", "30476-02.htm");
    // Gem 3: Lara's memo and the revenant.
    talk_page!(w, rx, n[4], Q, "30063-01.htm");
    event_page!(w, rx, n[4], Q, "30063-02.htm", "30063-02.htm");
    let revenant = NPC_OID + 100;
    add_test_npc(&mut w, revenant, 27099, "Monster", 40, 30, 0, 0);
    drain(&mut rx);
    quests::notify_attack(&mut w, PLAYER, revenant, 27099, None, false);
    assert!(said(&drain(&mut rx), "I absolutely cannot give it to you! It is my precious jewel!"));
    npc::npc_do_die(&mut w, revenant, PLAYER);
    assert_eq!((item_count(&w, PLAYER, 3314), item_count(&w, PLAYER, 3319)), (0, 1));
    // Gems 4-6: Nestle, Leopold, three mercenaries.
    talk_page!(w, rx, n[5], Q, "30314-01.htm");
    event_page!(w, rx, n[5], Q, "30314-02.htm", "30314-02.htm");
    talk_page!(w, rx, n[6], Q, "30435-01.htm");
    event_page!(w, rx, n[6], Q, "30435-02.htm", "30435-02.htm");
    for _ in 0..3 {
        kill_with(&mut w, 27100, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[6], Q, "30435-04.htm");
    talk_page!(w, rx, n[0], Q, "30630-11.htm");
    event_page!(w, rx, n[0], Q, "30630-14.htm", "30630-14.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    // Zeruel taunts once and vanishes a second later.
    let zeruel = npcs_of(&mut w, 27101);
    assert_eq!(zeruel.len(), 1);
    quests::notify_attack(&mut w, PLAYER, zeruel[0], 27101, None, false);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    advance_ticks(&mut w, 11);
    assert!(npcs_of(&mut w, 27101).is_empty());
    talk_page!(w, rx, n[0], Q, "30630-15.htm");
    event_page!(w, rx, n[0], Q, "30630-16.htm", "30630-16.htm");
    talk_page!(w, rx, n[2], Q, "30110-07.htm");
    event_page!(w, rx, n[2], Q, "30110-08.htm", "30110-08.htm");
    // The Sword of Binding: Vasper → Vadin → 20 Tamlin amulets → Vasper.
    talk_page!(w, rx, n[7], Q, "30417-01.htm");
    event_page!(w, rx, n[7], Q, "30417-03.htm", "30417-03.htm");
    talk_page!(w, rx, n[8], Q, "30188-01.htm");
    kill_with(&mut w, 20601, &[4]);
    give(&mut w, 3329, 19);
    talk_page!(w, rx, n[8], Q, "30188-03.htm");
    talk_page!(w, rx, n[7], Q, "30417-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, n[0], Q, "30630-18.htm");
    talk_page!(w, rx, n[9], Q, "30633-01.htm");
    event_page!(w, rx, n[9], Q, "30633-02.htm", "30633-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    let zeruel = npcs_of(&mut w, 27101);
    assert_eq!(zeruel.len(), 1);
    // Hit with the sword in hand, then killed → cond 10. (Equipping resets
    // the test bag: put back what Orim wants.)
    equip_weapon_row(&mut w, PLAYER, 3029);
    give(&mut w, 3331, 1);
    give(&mut w, 3324, 1);
    quests::notify_attack(&mut w, PLAYER, zeruel[0], 27101, None, false);
    kill_next_to_player(&mut w, zeruel[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, n[9], Q, "30633-03.htm");
    talk_page!(w, rx, n[0], Q, "30630-19.htm");
    event_page!(w, rx, n[0], Q, "30630-22.htm", "30630-22.htm");
    assert_eq!(item_count(&w, PLAYER, 3307), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

/// The player goes to Evert without talking to Orim first.
#[test]
fn q00229_evert_calls_zeruel_at_cond_7() {
    const Q: &str = "Q00229_TestOfWitchcraft";
    let (mut w, mut rx, n) = setup(39, &quest_rows(3308..=3335), &[30633]);
    register_npc(&mut w, 27101, "Monster", 40);
    seed_started(&mut w, PLAYER, Q, 7);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30633-02.htm"]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    assert_eq!(npcs_of(&mut w, 27101).len(), 1);
}

/// Orim's Zeruel stays two minutes only. Orim goes on without a hit on him.
#[test]
fn q00229_orim_goes_on_when_his_zeruel_is_gone() {
    const Q: &str = "Q00229_TestOfWitchcraft";
    let (mut w, mut rx, n) = setup(39, &quest_rows(3308..=3335), &[30630]);
    seed_started(&mut w, PLAYER, Q, 4);
    give(&mut w, 3323, 1);
    talk_and_click(&mut w, &mut rx, n[0], Q, &["30630-16.htm"]);
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3323)), (Some(6), 0));
}

#[test]
fn q00229_zeruel_without_the_sword_gives_nothing() {
    const Q: &str = "Q00229_TestOfWitchcraft";
    let (mut w, mut rx, n) = setup(38, &quest_rows(3308..=3335), &[30630, 30633]);
    register_npc(&mut w, 27101, "Monster", 40);
    talk_page!(w, rx, n[0], Q, "30630-01.htm");
    set_class(&mut w, 32); // Palus Knight
    talk_page!(w, rx, n[0], Q, "30630-02.htm");
    set_level(&mut w, 39);
    talk_page!(w, rx, n[0], Q, "30630-05.htm");
    seed_started(&mut w, PLAYER, Q, 9);
    talk_page!(w, rx, n[1], Q, "30633-02.htm");
    let zeruel = npcs_of(&mut w, 27101);
    assert_eq!(zeruel.len(), 1);
    // Talking again does not spawn a second one.
    talk_page!(w, rx, n[1], Q, "30633-02.htm");
    assert_eq!(npcs_of(&mut w, 27101).len(), 1);
    quests::notify_attack(&mut w, PLAYER, zeruel[0], 27101, None, false);
    kill_next_to_player(&mut w, zeruel[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    assert_eq!(item_count(&w, PLAYER, 3333), 0);
    // The flag is cleared: Evert calls a new one.
    talk_page!(w, rx, n[1], Q, "30633-02.htm");
    assert_eq!(npcs_of(&mut w, 27101).len(), 2);
}

// ---------------------------------------------------------------------------
// Q230 Test of the Summoner
// ---------------------------------------------------------------------------

fn set_var(world: &mut World, quest: &str, var: &str, value: &str) {
    let q = world.objects.get_component_mut::<model::components::social::Quests>(&PLAYER).unwrap();
    q.0.entry(quest.to_string()).or_default().vars.insert(var.into(), value.into());
}

/// A Servitor template and a summoned servitor for the player.
fn summon(w: &mut World) -> i32 {
    summon_npc(w, 14100)
}

fn summon_npc(w: &mut World, npc_id: i32) -> i32 {
    let mut sv = crate::data::npc_data::default_template(npc_id);
    sv.type_name = "Servitor".into();
    sv.base_hp_max = 400.0;
    sv.collision_radius = 10.0;
    w.data.npc_data.insert_for_test(sv);
    crate::game_loop::servitor::summon_servitor(w, PLAYER, npc_id, 283, 1200, 0, 0).expect("servitor summoned")
}

#[test]
fn q00230_test_of_the_summoner() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    let mut items = quest_rows(3337..=3389);
    items.push((3336, "Mark of Summoner", false));
    // Galatea, Lara, Almors, Camoniell, Belthus, Basilla, Celestiel, Brynthea.
    let (mut w, mut rx, n) = setup(39, &items, &[30634, 30063, 30635, 30636, 30637, 30638, 30639, 30640]);
    set_class(&mut w, 11); // Wizard
    talk_page!(w, rx, n[0], Q, "30634-03.htm");
    event_page!(w, rx, n[0], Q, "30634-08.htm", "30634-08a.htm");
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 1);
    talk_page!(w, rx, n[0], Q, "30634-09.htm");
    talk_page!(w, rx, n[1], Q, "30063-01.htm");
    w.force_roll(0);
    event_page!(w, rx, n[1], Q, "30063-02.htm", "30063-02.htm");
    assert_eq!((item_count(&w, PLAYER, 3347), quest_var_int(&w, PLAYER, Q, "Lara")), (1, 1));
    // List 1: the fungus at 80%, the archer lizardman at 25%.
    kill_with(&mut w, 20555, &[80]);
    kill_with(&mut w, 20555, &[79]);
    kill_with(&mut w, 20578, &[24]);
    assert_eq!((item_count(&w, PLAYER, 3338), item_count(&w, PLAYER, 3337)), (1, 1));
    // Another list's monster drops nothing.
    kill_with(&mut w, 20600, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3339), 0);
    talk_page!(w, rx, n[1], Q, "30063-05.htm");
    give(&mut w, 3338, 29);
    give(&mut w, 3337, 29);
    talk_page!(w, rx, n[1], Q, "30063-06.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3353)), (Some(3), 2));
    talk_page!(w, rx, n[1], Q, "30063-03.htm");
    talk_page!(w, rx, n[0], Q, "30634-11.htm");

    // Almors' duel: Pako, fought by the servitor and won.
    talk_page!(w, rx, n[2], Q, "30635-01.htm");
    event_page!(w, rx, n[2], Q, "30635-02.htm", "30635-03.htm");
    event_page!(w, rx, n[2], Q, "30635-04.htm", "30635-04.htm");
    assert_eq!((item_count(&w, PLAYER, 3360), item_count(&w, PLAYER, 3353)), (1, 1));
    talk_page!(w, rx, n[2], Q, "30635-08.htm");
    let servitor = summon(&mut w);
    register_npc_hp(&mut w, 27102, "Monster", 40, 100_000.0);
    let pako = NPC_OID + 60;
    add_test_npc(&mut w, pako, 27102, "Monster", 40, 120, 0, 0);
    drain(&mut rx);
    combat::npc_receive_damage(&mut w, pako, servitor, 10.0, false);
    assert!(said(&drain(&mut rx), "Whhiisshh!"));
    assert_eq!((item_count(&w, PLAYER, 3360), item_count(&w, PLAYER, 3361)), (0, 1));
    talk_page!(w, rx, n[2], Q, "30635-09.htm");
    // Later blows by the same servitor are fair.
    combat::npc_receive_damage(&mut w, pako, servitor, 10.0, false);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 3);
    npc::npc_do_die(&mut w, pako, servitor);
    assert_eq!((item_count(&w, PLAYER, 3361), item_count(&w, PLAYER, 3364)), (0, 1));
    talk_page!(w, rx, n[2], Q, "30635-07.htm");
    assert_eq!((item_count(&w, PLAYER, 3364), item_count(&w, PLAYER, 3354)), (0, 1));
    talk_page!(w, rx, n[2], Q, "30635-10.htm");

    // Camoniell's duel: the player strikes the Unicorn Racer, a foul.
    event_page!(w, rx, n[3], Q, "30636-04.htm", "30636-04.htm");
    register_npc_hp(&mut w, 27103, "Monster", 40, 100_000.0);
    let racer = NPC_OID + 61;
    add_test_npc(&mut w, racer, 27103, "Monster", 40, 120, 0, 0);
    combat::npc_receive_damage(&mut w, racer, servitor, 10.0, false);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Camoniell"), 3);
    drain(&mut rx);
    combat::npc_receive_damage(&mut w, racer, PLAYER, 10.0, false);
    assert!(said(&drain(&mut rx), "RULE VIOLATION"));
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Camoniell"), 5);
    assert_eq!((item_count(&w, PLAYER, 3366), item_count(&w, PLAYER, 3367)), (0, 1));
    assert!(npcs_of(&mut w, 27103).is_empty(), "the racer leaves");
    talk_page!(w, rx, n[3], Q, "30636-06.htm");
    // Restarting drops the foul crystal (no arcana left: give one back).
    give(&mut w, 3353, 1);
    event_page!(w, rx, n[3], Q, "30636-04.htm", "30636-04.htm");
    assert_eq!((item_count(&w, PLAYER, 3367), item_count(&w, PLAYER, 3365)), (0, 1));

    // The last arcana: four in hand, Brynthea's victory turned in → cond 4.
    for arcana in [3355, 3356, 3357, 3358] {
        give(&mut w, arcana, 1);
    }
    set_var(&mut w, Q, "Brynthea", "6");
    give(&mut w, 3389, 1);
    talk_page!(w, rx, n[7], Q, "30640-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30634-12.htm");
    assert_eq!(item_count(&w, PLAYER, 3336), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00230_gates() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    let (mut w, mut rx, n) = setup(38, &quest_rows(3337..=3389), &[30634, 30063, 30635]);
    talk_page!(w, rx, n[0], Q, "30634-01.htm");
    set_class(&mut w, 26); // Elven Wizard
    talk_page!(w, rx, n[0], Q, "30634-02.htm");
    event_page!(w, rx, n[0], Q, "30634-08.htm", "30634-08.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 39);
    talk_page!(w, rx, n[0], Q, "30634-03.htm");
    event_page!(w, rx, n[0], Q, "30634-08.htm", "30634-08a.htm");
    // No arcana: Almors' offer stays on -02 and the duel cannot start.
    event_page!(w, rx, n[2], Q, "30635-02.htm", "30635-02.htm");
    event_page!(w, rx, n[2], Q, "30635-04.htm", "30635-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3360), 0);
    // getRandom(5) = 4 → Lara's fifth list, and no other one before it is done.
    w.force_roll(4);
    event_page!(w, rx, n[1], Q, "30063-02.htm", "30063-02.htm");
    event_page!(w, rx, n[1], Q, "30063-04.htm", "30063-04.htm");
    assert_eq!((item_count(&w, PLAYER, 3351), quest_var_int(&w, PLAYER, Q, "Lara")), (1, 5));
    kill_with(&mut w, 20176, &[49]);
    assert_eq!(item_count(&w, PLAYER, 3346), 1);
    // A servitor's first blow on a hurt opponent does not open the duel.
    give(&mut w, 3353, 1);
    event_page!(w, rx, n[2], Q, "30635-04.htm", "30635-04.htm");
    let servitor = summon(&mut w);
    register_npc_hp(&mut w, 27102, "Monster", 40, 100_000.0);
    let pako = NPC_OID + 60;
    add_test_npc(&mut w, pako, 27102, "Monster", 40, 120, 0, 0);
    combat::npc_receive_damage(&mut w, pako, PLAYER, 10.0, false);
    combat::npc_receive_damage(&mut w, pako, servitor, 10.0, false);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 2);
}

const PAKO: i32 = 27102;
const PAKO_IN_PROGRESS: i32 = 3361;
const PAKO_FOUL: i32 = 3362;
const PAKO_DEFEAT: i32 = 3363;
const PAKO_VICTORY: i32 = 3364;

/// Almors (the returned NPC) has accepted the duel. The player's servitor has
/// just given Pako the first hit. Returns the servitor and Pako too.
fn start_almors_duel() -> (World, Rx, i32, i32, i32) {
    const Q: &str = "Q00230_TestOfTheSummoner";
    let (mut w, rx, n) = setup(39, &quest_rows(3337..=3389), &[30635]);
    register_npc_hp(&mut w, PAKO, "Monster", 40, 100_000.0);
    seed_started(&mut w, PLAYER, Q, 3);
    set_var(&mut w, Q, "Almors", "2");
    give(&mut w, 3360, 1);
    let servitor = summon(&mut w);
    let pako = NPC_OID + 60;
    add_test_npc(&mut w, pako, PAKO, "Monster", 40, 120, 0, 0);
    combat::npc_receive_damage(&mut w, pako, servitor, 10.0, false);
    assert_eq!(item_count(&w, PLAYER, PAKO_IN_PROGRESS), 1);
    (w, rx, n[0], servitor, pako)
}

/// A friend who is not on the quest wears Pako down for the duelist.
#[test]
fn q00230_help_from_a_friend_is_a_foul_for_the_duelist() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    const FRIEND: i32 = 3002;
    let (mut w, mut rx, almors, _, pako) = start_almors_duel();
    let _friend_rx = ingame_player(&mut w, 2, FRIEND, 100, 0, 0);
    combat::npc_receive_damage(&mut w, pako, FRIEND, 10.0, false);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 5);
    assert_eq!([PAKO_IN_PROGRESS, PAKO_FOUL].map(|id| item_count(&w, PLAYER, id)), [0, 1]);
    assert_eq!(item_count(&w, FRIEND, PAKO_FOUL), 0);
    assert!(npcs_of(&mut w, PAKO).is_empty(), "Pako leaves");
    talk_page!(w, rx, almors, Q, "30635-06.htm");
}

/// Two duelists at the same time, each with their own Pako.
#[test]
fn q00230_two_duels_with_the_same_kind_of_opponent() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    let (mut w, _rx, _, servitor, pako) = start_almors_duel();
    let other_pako = NPC_OID + 61;
    add_test_npc(&mut w, other_pako, PAKO, "Monster", 40, 130, 0, 0);
    // A hit on the other Pako neither starts a second duel nor spoils the first.
    combat::npc_receive_damage(&mut w, other_pako, PLAYER, 10.0, false);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 3);
    npc::npc_do_die(&mut w, other_pako, servitor);
    assert_eq!(item_count(&w, PLAYER, PAKO_VICTORY), 0, "not the opponent of the duel");
    npc::npc_do_die(&mut w, pako, servitor);
    assert_eq!(item_count(&w, PLAYER, PAKO_VICTORY), 1);
}

#[test]
fn q00230_a_duel_lasts_two_minutes_and_can_be_fought_again() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    let (mut w, mut rx, almors, servitor, pako) = start_almors_duel();
    advance_ticks(&mut w, 1190);
    assert_eq!(npcs_of(&mut w, PAKO), [pako]);
    advance_ticks(&mut w, 11);
    assert!(npcs_of(&mut w, PAKO).is_empty(), "Pako leaves");
    // The duel is lost. Almors offers a new one for another card.
    give(&mut w, 3353, 1);
    talk_page!(w, rx, almors, Q, "30635-05.htm");
    assert_eq!([PAKO_IN_PROGRESS, PAKO_DEFEAT].map(|id| item_count(&w, PLAYER, id)), [0, 1]);
    talk_and_click(&mut w, &mut rx, almors, Q, &["30635-02.htm", "30635-04.htm"]);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Almors"), 2);
    let next_pako = NPC_OID + 61;
    add_test_npc(&mut w, next_pako, PAKO, "Monster", 40, 120, 0, 0);
    combat::npc_receive_damage(&mut w, next_pako, servitor, 10.0, false);
    npc::npc_do_die(&mut w, next_pako, servitor);
    talk_page!(w, rx, almors, Q, "30635-07.htm");
}

#[test]
fn q00230_the_opponent_leaves_when_the_servitor_is_gone() {
    let (mut w, _rx, _, servitor, pako) = start_almors_duel();
    advance_ticks(&mut w, 60);
    assert_eq!(npcs_of(&mut w, PAKO), [pako]);
    npc::despawn_npc_by_oid(&mut w, servitor);
    advance_ticks(&mut w, 51);
    assert!(npcs_of(&mut w, PAKO).is_empty());
}

/// Shadow Turen kills the servitor of a player who fights the third duel.
#[test]
fn a_servitor_killed_in_the_duel_costs_the_crystals() {
    const SHADOW_TUREN: i32 = 27104;
    let (mut w, _rx, _) = setup(39, &quest_rows(3337..=3389), &[30634]);
    let lose_duel = |w: &mut World| {
        let kat = summon_npc(w, 14111);
        register_npc_hp(w, SHADOW_TUREN, "Monster", 40, 100_000.0);
        add_test_npc(w, NPC_OID + 60, SHADOW_TUREN, "Monster", 40, 120, 0, 0);
        npc::npc_do_die(w, kat, NPC_OID + 60);
    };
    give(&mut w, 3371, 1);
    lose_duel(&mut w);
    assert_eq!(item_count(&w, PLAYER, 3373), 0, "not on the quest");

    const Q: &str = "Q00230_TestOfTheSummoner";
    seed_started(&mut w, PLAYER, Q, 3);
    set_var(&mut w, Q, "Belthus", "3");
    lose_duel(&mut w);
    assert_eq!([3371, 3373].map(|id| item_count(&w, PLAYER, id)), [0, 1]);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "Belthus"), 4);
}

/// The whole test, with every list from Lara and one lost duel. A win takes one
/// card and Lara makes two for a list, so seven duels need four lists.
#[test]
fn q00230_from_start_to_finish_with_a_rematch() {
    const Q: &str = "Q00230_TestOfTheSummoner";
    const BEGINNER_ARCANA: i32 = 3353;
    let mut items = quest_rows(3337..=3389);
    items.push((3336, "Mark of Summoner", false));
    let (mut w, mut rx, n) = setup(39, &items, &[30634, 30063, 30635, 30636, 30637, 30638, 30639, 30640]);
    let (galatea, lara) = (n[0], n[1]);
    set_class(&mut w, 11); // Wizard
    let to_the_start = ["30634-04.htm", "30634-05.htm", "30634-06.htm", "30634-07.htm", "30634-08.htm"];
    talk_and_click(&mut w, &mut rx, galatea, Q, &to_the_start);
    for list in 0..4 {
        w.force_roll(0);
        talk_and_click(&mut w, &mut rx, lara, Q, if list == 0 { &["30063-02.htm"] } else { &["30063-04.htm"] });
        assert_eq!(item_count(&w, PLAYER, 3347), 1, "Lara's list {list}");
        give(&mut w, 3337, 30);
        give(&mut w, 3338, 30);
        talk_page!(w, rx, lara, Q, "30063-06.htm");
        assert_eq!(item_count(&w, PLAYER, BEGINNER_ARCANA), 2 * (list + 1));
    }

    let start_duel = |w: &mut World, rx: &mut Rx, summoner: i32, npc_id: i32, opponent: i32, servitor: i32| {
        let (rules, accept) = (format!("{npc_id}-02.htm"), format!("{npc_id}-04.htm"));
        talk_and_click(w, rx, summoner, Q, &[&rules, &accept]);
        let opponent_npc_id = 27102 + npc_id - 30635;
        register_npc_hp(w, opponent_npc_id, "Monster", 40, 100_000.0);
        add_test_npc(w, opponent, opponent_npc_id, "Monster", 40, 120, 0, 0);
        combat::npc_receive_damage(w, opponent, servitor, 10.0, false);
    };
    // The servitor is sent away in the first duel, which is therefore lost.
    let servitor = summon(&mut w);
    start_duel(&mut w, &mut rx, n[2], 30635, NPC_OID + 60, servitor);
    talk_page!(w, rx, n[2], Q, "30635-09.htm");
    crate::game_loop::servitor::unsummon_summon(&mut w, PLAYER, servitor);
    talk_page!(w, rx, n[2], Q, "30635-05.htm");
    assert_eq!([3361, 3363].map(|id| item_count(&w, PLAYER, id)), [0, 1]);

    let servitor = summon(&mut w);
    for (i, npc_id) in (30635..=30640).enumerate() {
        let opponent = NPC_OID + 70 + i as i32;
        start_duel(&mut w, &mut rx, n[2 + i], npc_id, opponent, servitor);
        npc::npc_do_die(&mut w, opponent, servitor);
        talk_page!(w, rx, n[2 + i], Q, &format!("{npc_id}-07.htm"));
    }
    assert_eq!(item_count(&w, PLAYER, BEGINNER_ARCANA), 1);
    talk_page!(w, rx, galatea, Q, "30634-12.htm");
    assert_eq!(item_count(&w, PLAYER, 3336), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q231 Test of the Maestro
// ---------------------------------------------------------------------------

#[test]
fn q00231_test_of_the_maestro() {
    const Q: &str = "Q00231_TestOfTheMaestro";
    let mut items = quest_rows([2864, 2865, 2866, 2916]);
    items.extend(quest_rows(2868..=2878));
    items.push((2867, "Mark of Maestro", false));
    // Lockirin, Balanki, Croto, Arin, Toma, Filaur, Lorain.
    let (mut w, mut rx, n) = setup(39, &items, &[30531, 30533, 30671, 30536, 30556, 30535, 30673]);
    register_npc(&mut w, 20150, "Monster", 40);
    set_class(&mut w, 56); // Artisan
    talk_page!(w, rx, n[0], Q, "30531-03.htm");
    event_page!(w, rx, n[0], Q, "30531-04.htm", "30531-04a.htm");
    talk_page!(w, rx, n[0], Q, "30531-05.htm");
    // Balanki: Croto's paint, the Evil Eye Lord's necklace, the letter.
    talk_page!(w, rx, n[1], Q, "30533-01.htm");
    event_page!(w, rx, n[1], Q, "30533-02.htm", "30533-02.htm");
    talk_page!(w, rx, n[2], Q, "30671-01.htm");
    event_page!(w, rx, n[2], Q, "30671-02.htm", "30671-02.htm");
    talk_page!(w, rx, n[2], Q, "30671-03.htm");
    kill_with(&mut w, 27133, &[]);
    talk_page!(w, rx, n[2], Q, "30671-04.htm");
    talk_page!(w, rx, n[2], Q, "30671-05.htm");
    talk_page!(w, rx, n[1], Q, "30533-04.htm");
    talk_page!(w, rx, n[1], Q, "30533-05.htm");
    // Arin: the teleport device, three King Bugbears five seconds later.
    talk_page!(w, rx, n[3], Q, "30536-01.htm");
    talk_page!(w, rx, n[4], Q, "30556-01.htm");
    assert!(event(&mut w, &mut rx, Q, "30556-05.htm").is_some(), "Press the button");
    let (x, y, _) = crate::game_loop::space::position::pos_of(&w, PLAYER).unwrap();
    assert_eq!((x, y), (140352, -194133));
    assert_eq!(item_count(&w, PLAYER, 2916), 1);
    advance_ticks(&mut w, 49);
    assert!(npcs_of(&mut w, 20150).is_empty());
    advance_ticks(&mut w, 2);
    assert_eq!(npcs_of(&mut w, 20150).len(), 3);
    crate::game_loop::space::position::set_position(&mut w, PLAYER, (100, 100, 0));
    talk_page!(w, rx, n[4], Q, "30556-06.htm");
    assert_eq!(item_count(&w, PLAYER, 2872), 5);
    talk_page!(w, rx, n[4], Q, "30556-07.htm");
    talk_page!(w, rx, n[3], Q, "30536-03.htm");
    talk_page!(w, rx, n[3], Q, "30536-04.htm");
    // Filaur: Lorain's antidote, ten of each ingredient.
    talk_page!(w, rx, n[5], Q, "30535-01.htm");
    talk_page!(w, rx, n[6], Q, "30673-01.htm");
    for mob in [20225, 20229, 20233] {
        kill_with(&mut w, mob, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 2878), 1);
    talk_page!(w, rx, n[6], Q, "30673-02.htm");
    for item in [2876, 2877, 2878] {
        give(&mut w, item, 9);
    }
    kill_with(&mut w, 20225, &[]);
    assert_eq!(item_count(&w, PLAYER, 2878), 10);
    talk_page!(w, rx, n[6], Q, "30673-03.htm");
    event_page!(w, rx, n[6], Q, "30673-04.htm", "30673-04.htm");
    talk_page!(w, rx, n[6], Q, "30673-05.htm");
    talk_page!(w, rx, n[5], Q, "30535-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30531-06.htm");
    assert_eq!(item_count(&w, PLAYER, 2867), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

/// Toma has two pages with a "Press the button" link.
#[test]
fn q00231_both_buttons_teleport() {
    const Q: &str = "Q00231_TestOfTheMaestro";
    let to_the_button: [&[&str]; 2] = [&["30556-02.htm", "30556-05.htm"], &["30556-02.htm", "30556-04.htm", "TELEPORT"]];
    for links in to_the_button {
        let (mut w, mut rx, n) = setup(39, &quest_rows(2864..=2916), &[30556]);
        seed_started(&mut w, PLAYER, Q, 1);
        set_var(&mut w, Q, "aCond", "1");
        give(&mut w, 2871, 1);
        talk_and_click(&mut w, &mut rx, n[0], Q, links);
        assert_eq!(item_count(&w, PLAYER, 2916), 1, "broken teleport device {links:?}");
    }
}

#[test]
fn q00231_gates() {
    const Q: &str = "Q00231_TestOfTheMaestro";
    let (mut w, mut rx, n) = setup(38, &quest_rows(2864..=2916), &[30531, 30532, 30534, 30672]);
    talk_page!(w, rx, n[0], Q, "30531-01.htm");
    set_class(&mut w, 56);
    talk_page!(w, rx, n[0], Q, "30531-02.htm");
    event_page!(w, rx, n[0], Q, "30531-04.htm", "30531-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 39);
    event_page!(w, rx, n[0], Q, "30531-04.htm", "30531-04a.htm");
    talk_page!(w, rx, n[1], Q, "30532-01.htm");
    talk_page!(w, rx, n[2], Q, "30534-01.htm");
    talk_page!(w, rx, n[3], Q, "30672-01.htm");
    // No paint, no teleport; no ingredient list, no drops.
    event(&mut w, &mut rx, Q, "TELEPORT");
    assert_ne!(crate::game_loop::space::position::pos_of(&w, PLAYER).unwrap().0, 140352);
    kill_with(&mut w, 20225, &[]);
    kill_with(&mut w, 27133, &[]);
    assert_eq!((item_count(&w, PLAYER, 2878), item_count(&w, PLAYER, 2870)), (0, 0));
}

// ---------------------------------------------------------------------------
// Q232 Test of the Lord
// ---------------------------------------------------------------------------

#[test]
fn q00232_test_of_the_lord() {
    const Q: &str = "Q00232_TestOfTheLord";
    let mut items = quest_rows(3391..=3416);
    items.extend([(3390, "Mark of Lord", false), (1341, "Bone Arrow", false), (57, "Adena", false)]);
    // Kakai, Varkees, Manakia, Tantus, Jakal, Hatos, Sumari, Somak, Takuna,
    // Chianta, Martankus, First Orc.
    let npcs = [30565, 30566, 30515, 30567, 30558, 30568, 30564, 30510, 30641, 30642, 30649];
    let (mut w, mut rx, n) = setup(39, &items, &npcs);
    register_npc(&mut w, 30643, "Folk", 40);
    set_race(&mut w, ORC);
    set_class(&mut w, 50); // Orc Shaman
    talk_page!(w, rx, n[0], Q, "30565-04.htm");
    event_page!(w, rx, n[0], Q, "30565-05.htm", "30565-05b.htm");
    assert_eq!(item_count(&w, PLAYER, 3391), 1);
    talk_page!(w, rx, n[0], Q, "30565-06.htm");
    // Varkees: Manakia's amulet for twenty Breka fangs.
    talk_page!(w, rx, n[1], Q, "30566-01.htm");
    event_page!(w, rx, n[1], Q, "30566-02.htm", "30566-02.htm");
    talk_page!(w, rx, n[1], Q, "30566-03.htm");
    talk_page!(w, rx, n[2], Q, "30515-01.htm");
    kill_with(&mut w, 20269, &[41]);
    kill_with(&mut w, 20270, &[50]);
    assert_eq!(item_count(&w, PLAYER, 3398), 1);
    talk_page!(w, rx, n[2], Q, "30515-02.htm");
    give(&mut w, 3398, 19);
    talk_page!(w, rx, n[2], Q, "30515-03.htm");
    talk_page!(w, rx, n[2], Q, "30515-04.htm");
    talk_page!(w, rx, n[1], Q, "30566-04.htm");
    talk_page!(w, rx, n[1], Q, "30566-05.htm");
    // Tantus: Jakal's axe blade for 1000 adena, 1000 bone arrows.
    event_page!(w, rx, n[3], Q, "30567-02.htm", "30567-02.htm");
    talk_page!(w, rx, n[4], Q, "30558-03.htm");
    give(&mut w, 57, 1000);
    talk_page!(w, rx, n[4], Q, "30558-01.htm");
    event_page!(w, rx, n[4], Q, "30558-02.htm", "30558-02.htm");
    assert_eq!((item_count(&w, PLAYER, 57), item_count(&w, PLAYER, 3405)), (0, 1));
    talk_page!(w, rx, n[4], Q, "30558-04.htm");
    talk_page!(w, rx, n[3], Q, "30567-03.htm");
    give(&mut w, 1341, 1000);
    // The arrows alone are not enough. Jakal sells his blade again.
    inventory::take_items(&mut w, 1, PLAYER, 3405, 1);
    talk_page!(w, rx, n[3], Q, "30567-03.htm");
    give(&mut w, 57, 1000);
    talk_and_click(&mut w, &mut rx, n[4], Q, &["30558-02.htm"]);
    talk_page!(w, rx, n[3], Q, "30567-04.htm");
    talk_page!(w, rx, n[4], Q, "30558-05.htm");
    // Hatos: Sumari's letter, Somak's blade, ten Timak skulls.
    event_page!(w, rx, n[5], Q, "30568-02.htm", "30568-02.htm");
    talk_page!(w, rx, n[6], Q, "30564-01.htm");
    talk_page!(w, rx, n[6], Q, "30564-02.htm");
    talk_page!(w, rx, n[7], Q, "30510-01.htm");
    talk_page!(w, rx, n[7], Q, "30510-02.htm");
    talk_page!(w, rx, n[6], Q, "30564-03.htm");
    kill_with(&mut w, 20583, &[71]);
    kill_with(&mut w, 20586, &[80]);
    kill_with(&mut w, 20588, &[]);
    assert_eq!(item_count(&w, PLAYER, 3403), 2);
    talk_page!(w, rx, n[5], Q, "30568-03.htm");
    give(&mut w, 3403, 8);
    talk_page!(w, rx, n[5], Q, "30568-04.htm");
    talk_page!(w, rx, n[7], Q, "30510-03.htm");
    // Takuna: feelers first, then feet.
    event_page!(w, rx, n[8], Q, "30641-02.htm", "30641-02.htm");
    give(&mut w, 3407, 9);
    kill_with(&mut w, 20233, &[]);
    kill_with(&mut w, 20233, &[]);
    assert_eq!((item_count(&w, PLAYER, 3407), item_count(&w, PLAYER, 3408)), (10, 1));
    talk_page!(w, rx, n[8], Q, "30641-03.htm");
    give(&mut w, 3408, 9);
    kill_with(&mut w, 20233, &[]);
    assert_eq!(item_count(&w, PLAYER, 3408), 10, "ten feet are enough");
    talk_page!(w, rx, n[8], Q, "30641-04.htm");
    // Chianta: twenty corneas → cond 2.
    event_page!(w, rx, n[9], Q, "30642-02.htm", "30642-02.htm");
    give(&mut w, 3410, 19);
    kill_with(&mut w, 20564, &[]);
    talk_page!(w, rx, n[9], Q, "30642-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30565-07.htm");
    event_page!(w, rx, n[0], Q, "30565-08.htm", "30565-08.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3412)), (Some(3), 1));
    // Martankus: the Ragna chief's notice, then a head.
    talk_page!(w, rx, n[10], Q, "30649-01.htm");
    event_page!(w, rx, n[10], Q, "30649-04.htm", "30649-04.htm");
    kill_with(&mut w, 20778, &[]);
    assert_eq!(item_count(&w, PLAYER, 3415), 1);
    kill_with(&mut w, 20779, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[10], Q, "30649-06.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3416)), (Some(6), 1));
    talk_page!(w, rx, n[10], Q, "30649-07.htm");
    // The First Orc: spawned once, gone ten seconds after he is heard.
    event_page!(w, rx, n[10], Q, "30649-07.htm", "30649-07.htm");
    event_page!(w, rx, n[10], Q, "30649-07.htm", "30649-07.htm");
    let orc = npcs_of(&mut w, 30643);
    assert_eq!(orc.len(), 1);
    bring(&mut w, orc[0]);
    talk_page!(w, rx, orc[0], Q, "30643-01.htm");
    event_page!(w, rx, orc[0], Q, "30643-02.htm", "30643-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, orc[0], Q, "30643-03.htm");
    advance_ticks(&mut w, 101);
    assert!(npcs_of(&mut w, 30643).is_empty());
    talk_page!(w, rx, n[10], Q, "30649-08.htm");
    talk_page!(w, rx, n[0], Q, "30565-11.htm");
    assert_eq!(item_count(&w, PLAYER, 3390), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

/// The First Orc despawns after 200 seconds. Martankus calls him again, and
/// Kakai takes the Immortal Flame even from a player who never met the orc.
#[test]
fn q00232_missing_the_first_orc_blocks_nobody() {
    const Q: &str = "Q00232_TestOfTheLord";
    let mut items = quest_rows(3391..=3416);
    items.push((3390, "Mark of Lord", false));
    let (mut w, mut rx, n) = setup(39, &items, &[30565, 30649]);
    register_npc(&mut w, 30643, "Folk", 40);
    seed_started(&mut w, PLAYER, Q, 6);
    give(&mut w, 3416, 1);
    talk_page!(w, rx, n[1], Q, "30649-07.htm");
    assert_eq!(npcs_of(&mut w, 30643).len(), 1);
    advance_ticks(&mut w, 2001);
    assert!(npcs_of(&mut w, 30643).is_empty());
    talk_page!(w, rx, n[1], Q, "30649-07.htm");
    assert_eq!(npcs_of(&mut w, 30643).len(), 1);
    talk_page!(w, rx, n[0], Q, "30565-11.htm");
    assert_eq!(item_count(&w, PLAYER, 3390), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00232_abandoning_takes_every_quest_item() {
    const Q: &str = "Q00232_TestOfTheLord";
    let (mut w, _rx, _) = setup(39, &quest_rows(3391..=3416), &[]);
    seed_started(&mut w, PLAYER, Q, 4);
    for item in 3391..=3416 {
        give(&mut w, item, 1);
    }
    quests::abandon_quest(&mut w, PLAYER, Q);
    let left: Vec<i32> = (3391..=3416).filter(|&item| item_count(&w, PLAYER, item) > 0).collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn q00232_gates() {
    const Q: &str = "Q00232_TestOfTheLord";
    let (mut w, mut rx, n) = setup(38, &quest_rows(3391..=3416), &[30565, 30566]);
    talk_page!(w, rx, n[0], Q, "30565-01.htm");
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30565-02.htm");
    set_class(&mut w, 50);
    talk_page!(w, rx, n[0], Q, "30565-03.htm");
    event_page!(w, rx, n[0], Q, "30565-05.htm", "30565-05.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 39);
    event_page!(w, rx, n[0], Q, "30565-05.htm", "30565-05b.htm");
    // Charms are handed out once; nothing drops without one.
    event_page!(w, rx, n[1], Q, "30566-02.htm", "30566-02.htm");
    event_page!(w, rx, n[1], Q, "30566-02.htm", "30566-02.htm");
    assert_eq!(item_count(&w, PLAYER, 3392), 1);
    kill_with(&mut w, 20588, &[]);
    kill_with(&mut w, 20233, &[]);
    kill_with(&mut w, 20778, &[]);
    assert_eq!(item_count(&w, PLAYER, 3403) + item_count(&w, PLAYER, 3407) + item_count(&w, PLAYER, 3415), 0);
    // Kakai wants all six tokens.
    seed_started(&mut w, PLAYER, Q, 2);
    event_page!(w, rx, n[0], Q, "30565-08.htm", "30565-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
}

// ---------------------------------------------------------------------------
// Q233 Test of the War Spirit
// ---------------------------------------------------------------------------

#[test]
fn q00233_test_of_the_war_spirit() {
    const Q: &str = "Q00233_TestOfTheWarSpirit";
    let mut items = quest_rows(2880..=2914);
    items.push((2879, "Mark of War Spirit", false));
    // Somak, Orim, Racoy, Vivyan, Sarien, Pekiron, Manakia, Martankus.
    let npcs = [30510, 30630, 30507, 30030, 30436, 30682, 30515, 30649];
    let (mut w, mut rx, n) = setup(39, &items, &npcs);
    set_race(&mut w, ORC);
    set_class(&mut w, 50);
    talk_page!(w, rx, n[0], Q, "30510-04.htm");
    event_page!(w, rx, n[0], Q, "30510-05.htm", "30510-05e.htm");
    talk_page!(w, rx, n[0], Q, "30510-06.htm");
    // Orim: thirty trophies in all, ten of each taken.
    talk_page!(w, rx, n[1], Q, "30630-01.htm");
    event_page!(w, rx, n[1], Q, "30630-04.htm", "30630-04.htm");
    for mob in [20213, 20214, 20215] {
        kill_with(&mut w, mob, &[]);
    }
    talk_page!(w, rx, n[1], Q, "30630-05.htm");
    for item in [2884, 2885, 2886] {
        give(&mut w, item, 9);
    }
    talk_page!(w, rx, n[1], Q, "30630-06.htm");
    talk_page!(w, rx, n[1], Q, "30630-07.htm");
    // Racoy: Vivyan's letter, Sarien's book, five Kiruna bones from ants.
    talk_page!(w, rx, n[2], Q, "30507-01.htm");
    event_page!(w, rx, n[2], Q, "30507-02.htm", "30507-02.htm");
    talk_page!(w, rx, n[2], Q, "30507-03.htm");
    talk_page!(w, rx, n[3], Q, "30030-01.htm");
    event_page!(w, rx, n[3], Q, "30030-04.htm", "30030-04.htm");
    talk_page!(w, rx, n[3], Q, "30030-05.htm");
    talk_page!(w, rx, n[2], Q, "30507-04.htm");
    talk_page!(w, rx, n[4], Q, "30436-01.htm");
    talk_page!(w, rx, n[4], Q, "30436-02.htm");
    talk_page!(w, rx, n[3], Q, "30030-06.htm");
    for roll in [71, 71, 41, 41, 11, 10] {
        kill_with(&mut w, 20089, &[roll]);
    }
    for bone in 2905..=2909 {
        assert_eq!(item_count(&w, PLAYER, bone), 1, "Kiruna bone {bone}");
    }
    talk_page!(w, rx, n[2], Q, "30507-06.htm");
    // Pekiron: Tonar bones from lizardmen, in order.
    event_page!(w, rx, n[5], Q, "30682-02.htm", "30682-02.htm");
    kill_with(&mut w, 20581, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2889), 0);
    for _ in 0..4 {
        kill_with(&mut w, 20582, &[0]);
    }
    talk_page!(w, rx, n[5], Q, "30682-03.htm");
    kill_with(&mut w, 20582, &[0]);
    talk_page!(w, rx, n[5], Q, "30682-04.htm");
    // Manakia: the Gorgon Queen's skull, four Medusa bones → cond 2.
    event_page!(w, rx, n[6], Q, "30515-02.htm", "30515-02.htm");
    kill_with(&mut w, 27108, &[]);
    for _ in 0..4 {
        kill_with(&mut w, 20158, &[0]);
    }
    talk_page!(w, rx, n[6], Q, "30515-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30510-07.htm");
    talk_page!(w, rx, n[0], Q, "30510-08.htm");
    // Thirteen Tamlin heads → cond 4.
    give(&mut w, 2881, 12);
    kill_with(&mut w, 20601, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2881), 12);
    kill_with(&mut w, 20602, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30510-09.htm");
    talk_page!(w, rx, n[0], Q, "30510-10.htm");
    talk_page!(w, rx, n[7], Q, "30649-01.htm");
    event_page!(w, rx, n[7], Q, "30649-03.htm", "30649-03.htm");
    assert_eq!(item_count(&w, PLAYER, 2879), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00233_gates() {
    const Q: &str = "Q00233_TestOfTheWarSpirit";
    let (mut w, mut rx, n) = setup(38, &quest_rows(2880..=2914), &[30510, 30630, 30649]);
    talk_page!(w, rx, n[0], Q, "30510-01.htm");
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30510-02.htm");
    set_class(&mut w, 50);
    talk_page!(w, rx, n[0], Q, "30510-03.htm");
    event_page!(w, rx, n[0], Q, "30510-05.htm", "30510-05.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 39);
    event_page!(w, rx, n[0], Q, "30510-05.htm", "30510-05e.htm");
    // No contract, no trophies; no warspirit totem, no mark.
    kill_with(&mut w, 20213, &[]);
    assert_eq!(item_count(&w, PLAYER, 2884), 0);
    event_page!(w, rx, n[2], Q, "30649-03.htm", "30649-03.htm");
    assert!(quest_started(&w, PLAYER, Q));
    // Ten of one trophy is not ten of each: Orim still counts the sum.
    event_page!(w, rx, n[1], Q, "30630-04.htm", "30630-04.htm");
    give(&mut w, 2884, 30);
    talk_page!(w, rx, n[1], Q, "30630-06.htm");
    assert_eq!(item_count(&w, PLAYER, 2884), 20);
}

// ---------------------------------------------------------------------------
// Q234 Fate's Whisper
// ---------------------------------------------------------------------------

fn q234_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(4665..=4673);
    items.extend([
        (5011, "Star of Destiny", false),
        (1460, "Crystal: B-Grade", false),
        (79, "Sword of Damascus", false),
        (80, "Tallum Blade", false),
    ]);
    items
}

/// The chest a boss leaves, talked to where it stands.
fn chest_of(w: &mut World, boss: i32, chest: i32) -> i32 {
    kill_with(w, boss, &[]);
    let chests = npcs_of(w, chest);
    assert_eq!(chests.len(), 1, "chest {chest}");
    bring(w, chests[0]);
    chests[0]
}

#[test]
fn q00234_fates_whisper() {
    const Q: &str = "Q00234_FatesWhisper";
    // Reorin, Cliff, Ferris, Zenkin, Kaspar.
    let (mut w, mut rx, n) = setup(75, &q234_items(), &[31002, 30182, 30847, 30178, 30833]);
    for chest in 31027..=31030 {
        register_npc(&mut w, chest, "Folk", 40);
    }
    talk_page!(w, rx, n[0], Q, "31002-02.htm");
    event_page!(w, rx, n[0], Q, "31002-03.htm", "31002-03.htm");
    talk_page!(w, rx, n[0], Q, "31002-04b.htm");
    // Reiria's soul orb, from Kernon's chest.
    let chest = chest_of(&mut w, 25035, 31027);
    talk_page!(w, rx, chest, Q, "31027-01.htm");
    talk_page!(w, rx, chest, Q, "31027-02.htm");
    talk_page!(w, rx, n[0], Q, "31002-05.htm");
    talk_page!(w, rx, n[0], Q, "31002-05c.htm");
    // The three scepters, from the other chests.
    for (boss, chest, scepter) in [(25054, 31028, 4667), (25126, 31029, 4668), (25220, 31030, 4669)] {
        let oid = chest_of(&mut w, boss, chest);
        talk_page!(w, rx, oid, Q, &format!("{chest}-01.htm"));
        assert_eq!(item_count(&w, PLAYER, scepter), 1);
        talk_page!(w, rx, oid, Q, &format!("{chest}-02.htm"));
    }
    talk_page!(w, rx, n[0], Q, "31002-06.htm");
    talk_page!(w, rx, n[0], Q, "31002-06b.htm");
    talk_page!(w, rx, n[1], Q, "30182-01.htm");
    event_page!(w, rx, n[1], Q, "30182-01c.htm", "30182-01c.htm");
    talk_page!(w, rx, n[1], Q, "30182-02.htm");
    talk_page!(w, rx, n[0], Q, "31002-07.htm");
    talk_page!(w, rx, n[0], Q, "31002-07b.htm");
    talk_page!(w, rx, n[2], Q, "30847-01.htm");
    talk_page!(w, rx, n[2], Q, "30847-02.htm");
    talk_page!(w, rx, n[0], Q, "31002-08.htm");
    talk_page!(w, rx, n[0], Q, "31002-08b.htm");
    talk_page!(w, rx, n[3], Q, "30178-01.htm");
    event_page!(w, rx, n[3], Q, "30178-01a.htm", "30178-01a.htm");
    talk_page!(w, rx, n[3], Q, "30178-02.htm");
    talk_page!(w, rx, n[4], Q, "30833-01.htm");
    event_page!(w, rx, n[4], Q, "30833-01b.htm", "30833-01b.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 4665)), (Some(7), 1));
    talk_page!(w, rx, n[4], Q, "30833-02.htm");
    // Baium's blood, with the pipette knife in hand.
    let baium = NPC_OID + 50;
    add_test_npc(&mut w, baium, 29020, "Monster", 80, 120, 0, 0);
    quests::notify_attack(&mut w, PLAYER, baium, 29020, None, false);
    assert_eq!(item_count(&w, PLAYER, 4673), 0);
    equip_weapon_row(&mut w, PLAYER, 4665);
    drain(&mut rx);
    quests::notify_attack(&mut w, PLAYER, baium, 29020, None, false);
    assert_eq!((item_count(&w, PLAYER, 4665), item_count(&w, PLAYER, 4673)), (0, 1));
    assert!(said(&drain(&mut rx), "Who dares to try and steal my noble blood?"));
    talk_page!(w, rx, n[4], Q, "30833-03.htm");
    talk_page!(w, rx, n[4], Q, "30833-04.htm");
    talk_page!(w, rx, n[0], Q, "31002-09.htm");
    talk_page!(w, rx, n[0], Q, "31002-09b.htm");
    give(&mut w, 1460, 984);
    talk_page!(w, rx, n[0], Q, "31002-BGradeList.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 1460)), (Some(10), 0));
    talk_page!(w, rx, n[0], Q, "31002-BGradeList.htm");
    // The B-grade weapon: an unknown id gets no page.
    assert_eq!(event(&mut w, &mut rx, Q, "selectBGrade_80"), None);
    let html = event(&mut w, &mut rx, Q, "selectBGrade_79").unwrap();
    assert!(html.contains("Sword of Damascus"));
    let html = event(&mut w, &mut rx, Q, "confirmWeapon").unwrap();
    assert!(html.contains("Sword of Damascus"));
    assert_eq!(event(&mut w, &mut rx, Q, "selectBGrade_97"), None);
    // Not in the bag yet: Reorin asks for it.
    let html = talk(&mut w, &mut rx, n[0], Q).unwrap();
    assert_eq!(html, page(Q, "31002-15.htm", n[0]).replace("%weaponname%", "Sword of Damascus"));
    give(&mut w, 79, 1);
    let html = talk(&mut w, &mut rx, n[0], Q).unwrap();
    assert_eq!(html, page(Q, "31002-AGradeList.htm", n[0]).replace("%weaponname%", "Sword of Damascus"));
    assert_eq!(event(&mut w, &mut rx, Q, "selectAGrade_79"), None);
    let html = event(&mut w, &mut rx, Q, "selectAGrade_80").unwrap();
    assert!(html.contains("Tallum Blade"));
    assert_eq!((item_count(&w, PLAYER, 79), item_count(&w, PLAYER, 80), item_count(&w, PLAYER, 5011)), (0, 1, 1));
    assert!(quest_completed(&w, PLAYER, Q));
}

/// CT_0's weapon bypasses check no cond; the port needs cond 10, so nothing
/// is traded at cond 1.
#[test]
fn q00234_gates_and_the_weapon_bypass_needs_cond_10() {
    const Q: &str = "Q00234_FatesWhisper";
    let (mut w, mut rx, n) = setup(74, &q234_items(), &[31002]);
    register_npc(&mut w, 31027, "Folk", 40);
    talk_page!(w, rx, n[0], Q, "31002-01.htm");
    event_page!(w, rx, n[0], Q, "31002-03.htm", "31002-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    // A chest falls whether or not anyone has the quest.
    kill_with(&mut w, 25035, &[]);
    assert_eq!(npcs_of(&mut w, 31027).len(), 1);
    set_level(&mut w, 75);
    event_page!(w, rx, n[0], Q, "31002-03.htm", "31002-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    give(&mut w, 79, 1);
    for link in ["selectAGrade_80", "selectBGrade_79", "confirmWeapon", "selectAGrade_80"] {
        assert_eq!(event(&mut w, &mut rx, Q, link), None, "{link}");
    }
    assert_eq!((item_count(&w, PLAYER, 79), item_count(&w, PLAYER, 80), item_count(&w, PLAYER, 5011)), (1, 0, 0));
    assert!(!quest_completed(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q235 Mimir's Elixir
// ---------------------------------------------------------------------------

#[test]
fn q00235_mimirs_elixir() {
    const Q: &str = "Q00235_MimirsElixir";
    let mut items = quest_rows([6318, 6319, 6320, 6321, 6322, 5905]);
    items.extend([(5011, "Star of Destiny", false), (729, "Scroll: Enchant Weapon (A)", false)]);
    // Ladd, Joan, the Mixing Urn.
    let (mut w, mut rx, n) = setup(75, &items, &[30721, 30718, 31149]);
    talk_page!(w, rx, n[0], Q, "30721-01a.htm");
    give(&mut w, 5011, 1);
    talk_page!(w, rx, n[0], Q, "30721-01.htm");
    event_page!(w, rx, n[0], Q, "30721-06.htm", "30721-06.htm");
    talk_page!(w, rx, n[0], Q, "30721-07.htm");
    give(&mut w, 6320, 1);
    talk_page!(w, rx, n[0], Q, "30721-08.htm");
    talk_page!(w, rx, n[0], Q, "30721-10.htm");
    talk_page!(w, rx, n[1], Q, "30718-01.htm");
    event_page!(w, rx, n[1], Q, "30718-03.htm", "30718-03.htm");
    talk_page!(w, rx, n[1], Q, "30718-04.htm");
    kill_with(&mut w, 20965, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    kill_with(&mut w, 20965, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[1], Q, "30718-05.htm");
    talk_page!(w, rx, n[1], Q, "30718-06.htm");
    talk_page!(w, rx, n[0], Q, "30721-11.htm");
    event_page!(w, rx, n[0], Q, "30721-12.htm", "30721-12.htm");
    talk_page!(w, rx, n[0], Q, "30721-13.htm");
    kill_with(&mut w, 21090, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, n[2], Q, "31149-01.htm");
    for step in ["31149-02.htm", "31149-03.htm", "31149-05.htm", "31149-07.htm", "31149-success.htm"] {
        event_page!(w, rx, n[2], Q, step, step);
    }
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 6319)), (Some(8), 1));
    talk_page!(w, rx, n[0], Q, "30721-14.htm");
    event_page!(w, rx, n[0], Q, "30721-16.htm", "30721-16.htm");
    assert_eq!((item_count(&w, PLAYER, 729), item_count(&w, PLAYER, 5011)), (1, 0));
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00235_gates() {
    const Q: &str = "Q00235_MimirsElixir";
    let (mut w, mut rx, n) = setup(74, &quest_rows([6318, 6319, 6320, 6321, 6322, 5905]), &[30721, 30718, 31149]);
    talk_page!(w, rx, n[0], Q, "30721-01b.htm");
    event_page!(w, rx, n[0], Q, "30721-06.htm", "30721-06.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 75);
    event_page!(w, rx, n[0], Q, "30721-06.htm", "30721-06.htm");
    // The urn wants its ingredients; Joan's sage stone waits for cond 3.
    event_page!(w, rx, n[2], Q, "31149-02.htm", "31149-havent.htm");
    event_page!(w, rx, n[2], Q, "31149-success.htm", "31149-havent.htm");
    kill_with(&mut w, 20965, &[0]);
    assert_eq!(item_count(&w, PLAYER, 6322), 0);
    event_page!(w, rx, n[1], Q, "30718-03.htm", "30718-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
}

// ---------------------------------------------------------------------------
// Q241–Q247 Possessor of a Precious Soul 1–4
// ---------------------------------------------------------------------------

/// `getNoQuestMsg(player)` as served.
pub(super) fn no_quest(world: &World) -> String {
    crate::data::htm_cache::read_htm_for(world, PLAYER, format!("{}data/html/noquest.htm", world.data.root)).unwrap()
}

fn set_subclass(world: &mut World, on: bool) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().class_index = i32::from(on);
}

/// Talien, Gabrielle, Gilmore, Kantabilon, Stedmiel, Virgil, Ogmar,
/// Rahorakti, Kassandra, Caradine, Noel.
const Q241_NPCS: [i32; 11] = [31739, 30753, 30754, 31042, 30692, 31742, 31744, 31336, 31743, 31740, 31272];

fn q241_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(7587..=7599);
    items.extend([(6029, "Lunargent", false), (6033, "Hellfire Oil", false), (7677, "Virgil's Letter", false)]);
    items
}

/// Q241 up to cond 19, Caradine sending the player to Noel.
fn q241_to_cond_19(w: &mut World, rx: &mut Rx, n: &[i32]) {
    const Q: &str = "Q00241_PossessorOfAPreciousSoul1";
    talk_page!(*w, *rx, n[0], Q, "31739-01.htm");
    event_page!(*w, *rx, n[0], Q, "31739-03.htm", "31739-03.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-04.htm");
    talk_page!(*w, *rx, n[1], Q, "30753-01.htm");
    event_page!(*w, *rx, n[1], Q, "30753-02.htm", "30753-02.htm");
    talk_page!(*w, *rx, n[1], Q, "30753-03.htm");
    talk_page!(*w, *rx, n[2], Q, "30754-01.htm");
    event_page!(*w, *rx, n[2], Q, "30754-02.htm", "30754-02.htm");
    talk_page!(*w, *rx, n[2], Q, "30754-03.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-05.htm");
    kill_with(w, 27113, &[]);
    assert_eq!(quest_cond(w, PLAYER, Q), Some(4));
    talk_page!(*w, *rx, n[0], Q, "31739-06.htm");
    event_page!(*w, *rx, n[0], Q, "31739-07.htm", "31739-07.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-08.htm");
    talk_page!(*w, *rx, n[3], Q, "31042-01.htm");
    event_page!(*w, *rx, n[3], Q, "31042-02.htm", "31042-02.htm");
    talk_page!(*w, *rx, n[3], Q, "31042-03.htm");
    // Succubus claws: 10 %.
    kill_with(w, 20244, &[10]);
    kill_with(w, 20245, &[9]);
    assert_eq!(item_count(w, PLAYER, 7597), 1);
    give(w, 7597, 8);
    kill_with(w, 20283, &[0]);
    assert_eq!(quest_cond(w, PLAYER, Q), Some(7));
    talk_page!(*w, *rx, n[3], Q, "31042-04.htm");
    event_page!(*w, *rx, n[3], Q, "31042-05.htm", "31042-05.htm");
    talk_page!(*w, *rx, n[3], Q, "31042-06.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-09.htm");
    event_page!(*w, *rx, n[0], Q, "31739-10.htm", "31739-10.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-11.htm");
    talk_page!(*w, *rx, n[4], Q, "30692-01.htm");
    event_page!(*w, *rx, n[4], Q, "30692-02.htm", "30692-02.htm");
    talk_page!(*w, *rx, n[4], Q, "30692-03.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-12.htm");
    event_page!(*w, *rx, n[0], Q, "31739-13.htm", "31739-13.htm");
    talk_page!(*w, *rx, n[0], Q, "31739-14.htm");
    talk_page!(*w, *rx, n[5], Q, "31742-01.htm");
    event_page!(*w, *rx, n[5], Q, "31742-02.htm", "31742-02.htm");
    talk_page!(*w, *rx, n[5], Q, "31742-03.htm");
    talk_page!(*w, *rx, n[6], Q, "31744-01.htm");
    event_page!(*w, *rx, n[6], Q, "31744-02.htm", "31744-02.htm");
    talk_page!(*w, *rx, n[6], Q, "31744-03.htm");
    talk_page!(*w, *rx, n[7], Q, "31336-01.htm");
    event_page!(*w, *rx, n[7], Q, "31336-02.htm", "31336-02.htm");
    talk_page!(*w, *rx, n[7], Q, "31336-03.htm");
    // Crimson moss: 10 %.
    give(w, 7598, 4);
    kill_with(w, 21512, &[10]);
    kill_with(w, 21508, &[9]);
    assert_eq!(quest_cond(w, PLAYER, Q), Some(15));
    talk_page!(*w, *rx, n[7], Q, "31336-04.htm");
    event_page!(*w, *rx, n[7], Q, "31336-05.htm", "31336-05.htm");
    talk_page!(*w, *rx, n[7], Q, "31336-06.htm");
    talk_page!(*w, *rx, n[8], Q, "31743-01.htm");
    event_page!(*w, *rx, n[8], Q, "31743-02.htm", "31743-02.htm");
    talk_page!(*w, *rx, n[8], Q, "31743-03.htm");
    talk_page!(*w, *rx, n[5], Q, "31742-04.htm");
    event_page!(*w, *rx, n[5], Q, "31742-05.htm", "31742-05.htm");
    talk_page!(*w, *rx, n[5], Q, "31742-06.htm");
    talk_page!(*w, *rx, n[9], Q, "31740-01.htm");
    event_page!(*w, *rx, n[9], Q, "31740-02.htm", "31740-02.htm");
    talk_page!(*w, *rx, n[9], Q, "31740-03.htm");
    assert_eq!(quest_cond(w, PLAYER, Q), Some(19));
}

/// Q241 from Noel's errand to the letter.
fn q241_from_cond_19(w: &mut World, rx: &mut Rx, n: &[i32]) {
    const Q: &str = "Q00241_PossessorOfAPreciousSoul1";
    talk_page!(*w, *rx, n[10], Q, "31272-01.htm");
    event_page!(*w, *rx, n[10], Q, "31272-02.htm", "31272-02.htm");
    talk_page!(*w, *rx, n[10], Q, "31272-03.htm");
    event_page!(*w, *rx, n[10], Q, "31272-05.htm", "31272-07.htm");
    give(w, 6033, 1);
    give(w, 6029, 5);
    talk_page!(*w, *rx, n[10], Q, "31272-04.htm");
    event_page!(*w, *rx, n[10], Q, "31272-05.htm", "31272-05.htm");
    assert_eq!((quest_cond(w, PLAYER, Q), item_count(w, PLAYER, 6029)), (Some(21), 0));
    talk_page!(*w, *rx, n[10], Q, "31272-06.htm");
    talk_page!(*w, *rx, n[9], Q, "31740-04.htm");
    event_page!(*w, *rx, n[9], Q, "31740-05.htm", "31740-05.htm");
    assert_eq!(item_count(w, PLAYER, 7677), 1);
    assert!(quest_completed(w, PLAYER, Q));
}

/// CT_0 gives the letter only at cond 19, before Noel's errand, so its players
/// can never finish the quest.
#[test]
fn q00241_caradine_gives_the_letter_after_noels_errand() {
    const Q: &str = "Q00241_PossessorOfAPreciousSoul1";
    let (mut w, mut rx, n) = setup(50, &q241_items(), &Q241_NPCS);
    set_subclass(&mut w, true);
    q241_to_cond_19(&mut w, &mut rx, &n);
    event_page!(w, rx, n[9], Q, "31740-05.htm", "31740-05.htm");
    assert_eq!(item_count(&w, PLAYER, 7677), 0);
    q241_from_cond_19(&mut w, &mut rx, &n);
}

#[test]
fn q00241_gates() {
    const Q: &str = "Q00241_PossessorOfAPreciousSoul1";
    let (mut w, mut rx, n) = setup(49, &q241_items(), &Q241_NPCS);
    set_subclass(&mut w, true);
    talk_page!(w, rx, n[0], Q, "31739-02.htm");
    set_level(&mut w, 50);
    set_subclass(&mut w, false);
    talk_page!(w, rx, n[0], Q, "31739-02.htm");
    event_page!(w, rx, n[0], Q, "31739-03.htm", "31739-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_subclass(&mut w, true);
    q241_to_cond_19(&mut w, &mut rx, &n);
    // Back on the main class, nobody talks about the quest.
    set_subclass(&mut w, false);
    assert_eq!(talk(&mut w, &mut rx, n[9], Q), Some(no_quest(&w)));
}

/// A hand-made message to Noel cannot skip the quest to its last steps.
#[test]
fn q00241_noels_links_need_his_step() {
    const Q: &str = "Q00241_PossessorOfAPreciousSoul1";
    let (mut w, mut rx, n) = setup(50, &q241_items(), &Q241_NPCS);
    set_subclass(&mut w, true);
    give(&mut w, 6033, 1);
    give(&mut w, 6029, 5);
    seed_started(&mut w, PLAYER, Q, 1);
    talk(&mut w, &mut rx, n[10], Q);
    event(&mut w, &mut rx, Q, "31272-02.htm");
    event(&mut w, &mut rx, Q, "31272-05.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 6029)), (Some(1), 5));
}

const PARTY_MEMBER: i32 = 3002;

/// The player and a party member, both at `cond` of `quest`. Only the party
/// member plays a subclass.
fn party_with_member_on_subclass(quest: &str, cond: i32) -> World {
    let (mut w, _rx, _) = setup(75, &quest_rows(7587..=7599), &[]);
    ingame_player(&mut w, 2, PARTY_MEMBER, 10, 0, 0);
    make_party(&mut w, &[PLAYER, PARTY_MEMBER], LootRule::FindersKeepers);
    for player in [PLAYER, PARTY_MEMBER] {
        seed_started(&mut w, player, quest, cond);
    }
    w.objects.get_component_mut::<Player>(&PARTY_MEMBER).unwrap().class_index = 1;
    w
}

/// The player makes every kill, on the main class.
#[test]
fn precious_soul_drops_go_to_the_party_member_on_a_subclass() {
    let part_1 = "Q00241_PossessorOfAPreciousSoul1";
    let part_2 = "Q00242_PossessorOfAPreciousSoul2";
    let part_3 = "Q00246_PossessorOfAPreciousSoul3";
    for (quest, cond, monster, rolls, item) in [
        (part_1, 3, 27113, &[][..], 7587),
        (part_1, 6, 20244, &[9], 7597),
        (part_1, 14, 21510, &[9], 7598),
        (part_2, 9, 27317, &[], 7595),
        (part_3, 2, 21541, &[1], 7591),
        (part_3, 2, 21544, &[1], 7592),
        (part_3, 4, 25325, &[], 7593),
    ] {
        let mut w = party_with_member_on_subclass(quest, cond);
        kill_with(&mut w, monster, rolls);
        let received = (item_count(&w, PLAYER, item), item_count(&w, PARTY_MEMBER, item));
        assert_eq!(received, (0, 1), "monster {monster}");
    }
}

#[test]
fn precious_soul_drops_are_lost_when_the_picked_member_is_far_away() {
    let mut w = party_with_member_on_subclass("Q00241_PossessorOfAPreciousSoul1", 6);
    crate::game_loop::space::position::set_position(&mut w, PARTY_MEMBER, (5000, 0, 0));
    kill_with(&mut w, 20244, &[0]);
    assert_eq!(item_count(&w, PARTY_MEMBER, 7597), 0);
}

/// The pick does not look at who still needs the item.
#[test]
fn q00246_drop_is_lost_on_a_member_who_has_the_item() {
    let mut w = party_with_member_on_subclass("Q00246_PossessorOfAPreciousSoul3", 2);
    set_subclass(&mut w, true);
    give(&mut w, 7591, 1);
    let pick_and_drop_rolls = [0, 0];
    kill_with(&mut w, 21541, &pick_and_drop_rolls);
    assert_eq!((item_count(&w, PLAYER, 7591), item_count(&w, PARTY_MEMBER, 7591)), (1, 0));
    kill_with(&mut w, 21541, &[1, 0]);
    assert_eq!(item_count(&w, PARTY_MEMBER, 7591), 1);
}

/// Virgil, Kassandra, Ogmar, Mysterious Knight, Kalis, Matild, Fallen Unicorn,
/// four Angel Corpses, four Cornerstones.
const Q242_NPCS: [i32; 15] = [
    31742, 31743, 31744, 31751, 30759, 30738, 31746, 31752, 31752, 31752, 31752, 31748, 31748, 31748, 31748,
];

#[test]
fn q00242_possessor_of_a_precious_soul_2() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let mut items = quest_rows([7590, 7595, 7596]);
    items.extend([(7677, "Virgil's Letter", false), (7678, "Caradine's Letter", false)]);
    let (mut w, mut rx, n) = setup(60, &items, &Q242_NPCS);
    assert_eq!(talk(&mut w, &mut rx, n[0], Q), Some(no_quest(&w)));
    give(&mut w, 7677, 1);
    talk_page!(w, rx, n[0], Q, "31742-02.htm");
    set_subclass(&mut w, true);
    q242_with_letter(&mut w, &mut rx, &n);
}

/// Q242 from Virgil taking his letter to the end.
fn q242_with_letter(w: &mut World, rx: &mut Rx, n: &[i32]) {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    register_npc(w, 31746, "Folk", 40);
    register_npc(w, 31747, "Folk", 40);
    talk_page!(*w, *rx, n[0], Q, "31742-03.htm");
    assert_eq!((quest_cond(w, PLAYER, Q), item_count(w, PLAYER, 7677)), (Some(1), 0));
    talk_page!(*w, *rx, n[0], Q, "31742-04.htm");
    talk_page!(*w, *rx, n[1], Q, "31743-01.htm");
    event_page!(*w, *rx, n[1], Q, "31743-05.htm", "31743-05.htm");
    talk_page!(*w, *rx, n[1], Q, "31743-06.htm");
    talk_page!(*w, *rx, n[0], Q, "31742-05.htm");
    talk_page!(*w, *rx, n[2], Q, "31744-01.htm");
    event_page!(*w, *rx, n[2], Q, "31744-02.htm", "31744-02.htm");
    talk_page!(*w, *rx, n[2], Q, "31744-03.htm");
    talk_page!(*w, *rx, n[3], Q, "31751-01.htm");
    event_page!(*w, *rx, n[3], Q, "31751-02.htm", "31751-02.htm");
    talk_page!(*w, *rx, n[3], Q, "31751-03.htm");
    // Four angel corpses, each gone once searched.
    for (i, &corpse) in n[7..11].iter().enumerate() {
        let file = if i == 3 { "31752-02.htm" } else { "31752-01.htm" };
        talk_page!(*w, *rx, corpse, Q, file);
        assert!(w.objects.get_component::<crate::model::components::stats::Vitals>(&corpse).is_some_and(|v| v.dead));
    }
    assert_eq!((quest_cond(w, PLAYER, Q), item_count(w, PLAYER, 7590)), (Some(5), 1));
    talk_page!(*w, *rx, n[3], Q, "31751-04.htm");
    talk_page!(*w, *rx, n[3], Q, "31751-05.htm");
    talk_page!(*w, *rx, n[4], Q, "30759-01.htm");
    event_page!(*w, *rx, n[4], Q, "30759-02.htm", "30759-02.htm");
    talk_page!(*w, *rx, n[4], Q, "30759-03.htm");
    event_page!(*w, *rx, n[4], Q, "30759-05.htm", "30759-02.htm");
    talk_page!(*w, *rx, n[5], Q, "30738-01.htm");
    event_page!(*w, *rx, n[5], Q, "30738-02.htm", "30738-02.htm");
    talk_page!(*w, *rx, n[5], Q, "30738-03.htm");
    talk_page!(*w, *rx, n[4], Q, "30759-04.htm");
    event_page!(*w, *rx, n[4], Q, "30759-05.htm", "30759-05.htm");
    talk_page!(*w, *rx, n[4], Q, "30759-06.htm");
    assert_eq!(quest_cond(w, PLAYER, Q), Some(9));
    talk_page!(*w, *rx, n[6], Q, "31746-01.htm");
    // Orbs of binding: one a Restrainer, no limit.
    talk_page!(*w, *rx, n[11], Q, "31748-01.htm");
    for _ in 0..5 {
        kill_with(w, 27317, &[]);
    }
    assert_eq!(item_count(w, PLAYER, 7595), 5);
    for (i, &stone) in n[11..15].iter().enumerate() {
        talk_page!(*w, *rx, stone, Q, "31748-02.htm");
        event_page!(*w, *rx, stone, Q, "31748-03.htm", "31748-03.htm");
        assert_eq!(item_count(w, PLAYER, 7595), if i == 3 { 0 } else { 4 - i as i64 });
    }
    assert_eq!(quest_cond(w, PLAYER, Q), Some(10));
    // The unicorns trade places.
    talk_page!(*w, *rx, n[6], Q, "31746-02.htm");
    advance_ticks(w, 31);
    assert!(npcs_of(w, 31746).is_empty());
    let pure = npcs_of(w, 31747);
    assert_eq!(pure.len(), 1);
    bring(w, pure[0]);
    talk_page!(*w, *rx, pure[0], Q, "31747-01.htm");
    assert_eq!(quest_cond(w, PLAYER, Q), Some(11));
    talk_page!(*w, *rx, pure[0], Q, "31747-02.htm");
    advance_ticks(w, 31);
    assert!(npcs_of(w, 31747).is_empty());
    talk_page!(*w, *rx, n[1], Q, "31743-07.htm");
    assert_eq!(item_count(w, PLAYER, 7678), 1);
    assert!(quest_completed(w, PLAYER, Q));
}

/// The player at step 10 with the Fallen Unicorn of the spawn files next to him.
fn q242_at_the_fallen_unicorn() -> (World, Rx) {
    use crate::data::spawn_data::{FixedLoc, NpcSpawnDef, SpawnGroup, SpawnTemplate};
    let (mut w, rx, _) = setup(60, &quest_rows([7590, 7595, 7596]), &[]);
    register_npc(&mut w, 31746, "Folk", 40);
    register_npc(&mut w, 31747, "Folk", 40);
    w.data.spawn_data.spawns = vec![SpawnTemplate {
        banned_territories: Vec::new(),
        file: "Test.xml".into(),
        name: None,
        ai: None,
        parameters: Default::default(),
        territories: Vec::new(),
        groups: vec![SpawnGroup {
            picks_one_line: false,
            name: None,
            spawn_by_default: true,
            territories: Vec::new(),
            npcs: vec![NpcSpawnDef {
                npc_id: 31746,
                count: 1,
                loc: Some(FixedLoc { x: 80, y: 40, z: 0, heading: 0 }),
                respawn_secs: 60,
                respawn_random_secs: 0,
                chase_range: 0,
                db_save: false,
            }],
        }],
    }];
    npc::spawn_one(&mut w, 0, 0, 0).unwrap();
    set_subclass(&mut w, true);
    seed_started(&mut w, PLAYER, "Q00242_PossessorOfAPreciousSoul2", 10);
    (w, rx)
}

const ONE_MINUTE_IN_TICKS: u64 = 600;

#[test]
fn q00242_the_unicorns_change_places_when_the_player_logs_out() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let (mut w, mut rx) = q242_at_the_fallen_unicorn();
    let fallen = npcs_of(&mut w, 31746)[0];
    talk_page!(w, rx, fallen, Q, "31746-02.htm");
    on_disconnect(&mut w, 1);
    assert!(!w.objects.has_component::<Player>(&PLAYER));
    advance_ticks(&mut w, 31);
    assert_eq!((npcs_of(&mut w, 31746).len(), npcs_of(&mut w, 31747).len()), (0, 1));
    advance_ticks(&mut w, ONE_MINUTE_IN_TICKS);
    assert_eq!((npcs_of(&mut w, 31746).len(), npcs_of(&mut w, 31747).len()), (1, 1));
}

#[test]
fn q00242_the_pure_unicorn_leaves_when_the_player_logs_out() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let (mut w, mut rx) = q242_at_the_fallen_unicorn();
    let fallen = npcs_of(&mut w, 31746)[0];
    talk_page!(w, rx, fallen, Q, "31746-02.htm");
    advance_ticks(&mut w, 31);
    let pure = npcs_of(&mut w, 31747)[0];
    talk_page!(w, rx, pure, Q, "31747-01.htm");
    on_disconnect(&mut w, 1);
    advance_ticks(&mut w, ONE_MINUTE_IN_TICKS);
    assert_eq!((npcs_of(&mut w, 31746).len(), npcs_of(&mut w, 31747).len()), (1, 0));
}

/// While a Pure Unicorn waits, the Fallen Unicorn does not call a second one.
#[test]
fn q00242_there_is_only_one_pure_unicorn() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let (mut w, mut rx) = q242_at_the_fallen_unicorn();
    for _ in 0..2 {
        let fallen = npcs_of(&mut w, 31746)[0];
        talk_page!(w, rx, fallen, Q, "31746-02.htm");
        advance_ticks(&mut w, 31 + ONE_MINUTE_IN_TICKS);
        assert_eq!((npcs_of(&mut w, 31746).len(), npcs_of(&mut w, 31747).len()), (1, 1));
    }
}

/// Hand-made messages: Kalis's last link before her step, and the link of a
/// Cornerstone sent to the Fallen Unicorn.
#[test]
fn q00242_links_need_their_step_and_npc() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let (mut w, mut rx, n) = setup(60, &quest_rows([7590, 7595, 7596]), &[30759, 31746]);
    set_subclass(&mut w, true);
    seed_started(&mut w, PLAYER, Q, 1);
    talk(&mut w, &mut rx, n[0], Q);
    assert_eq!(event(&mut w, &mut rx, Q, "30759-05.htm"), None);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    seed_started(&mut w, PLAYER, Q, 9);
    give(&mut w, 7595, 1);
    talk_page!(w, rx, n[1], Q, "31746-01.htm");
    assert_eq!(event(&mut w, &mut rx, Q, "31748-03.htm"), None);
    assert_eq!(item_count(&w, PLAYER, 7595), 1);
}

#[test]
fn q00242_spawns_follow_acis() {
    let data = dist::game_data_owned();
    let lines = |npc_id: i32| {
        data.spawn_data
            .spawns
            .iter()
            .flat_map(|spawn| &spawn.groups)
            .flat_map(|group| &group.npcs)
            .filter(move |line| line.npc_id == npc_id)
    };
    assert_eq!(lines(27317).map(|line| line.count).sum::<i32>(), 8, "Restrainers of Glory");
    let knight = lines(31751).next().unwrap().loc.unwrap();
    assert_eq!((knight.x, knight.y), (94912, -60800));
    assert_eq!(lines(31752).count(), 4);
    assert!(lines(31746).all(|unicorn| unicorn.respawn_secs > 0));
}

#[test]
fn q00242_gates() {
    const Q: &str = "Q00242_PossessorOfAPreciousSoul2";
    let (mut w, mut rx, n) = setup(59, &quest_rows([7590, 7595, 7596, 7677]), &[31742, 31748]);
    set_subclass(&mut w, true);
    give(&mut w, 7677, 1);
    talk_page!(w, rx, n[0], Q, "31742-02.htm");
    // No orb, no cornerstone page; no cond 9, no orb.
    seed_started(&mut w, PLAYER, Q, 9);
    talk_page!(w, rx, n[1], Q, "31748-01.htm");
    assert_eq!(event(&mut w, &mut rx, Q, "31748-03.htm"), None);
    seed_started(&mut w, PLAYER, Q, 8);
    kill_with(&mut w, 27317, &[]);
    assert_eq!(item_count(&w, PLAYER, 7595), 0);
    // An orb at cond 9 needs the subclass too.
    seed_started(&mut w, PLAYER, Q, 9);
    set_subclass(&mut w, false);
    kill_with(&mut w, 27317, &[]);
    assert_eq!(item_count(&w, PLAYER, 7595), 0);
}

#[test]
fn q00246_possessor_of_a_precious_soul_3() {
    let mut items = quest_rows(7591..=7594);
    items.extend([(7678, "Caradine's Letter", false), (7679, "Caradine's Letter", false)]);
    // Caradine, Ossian, Ladd.
    let (mut w, mut rx, n) = setup(65, &items, &[31740, 31741, 30721]);
    set_subclass(&mut w, true);
    give(&mut w, 7678, 1);
    q246_with_letter(&mut w, &mut rx, &n);
}

/// Q246 from Caradine asking about her letter to the end.
fn q246_with_letter(w: &mut World, rx: &mut Rx, n: &[i32]) {
    const Q: &str = "Q00246_PossessorOfAPreciousSoul3";
    talk_page!(*w, *rx, n[0], Q, "31740-01.htm");
    event_page!(*w, *rx, n[0], Q, "31740-04.htm", "31740-04.htm");
    assert_eq!((quest_cond(w, PLAYER, Q), item_count(w, PLAYER, 7678)), (Some(1), 0));
    talk_page!(*w, *rx, n[0], Q, "31740-05.htm");
    talk_page!(*w, *rx, n[1], Q, "31741-01.htm");
    event_page!(*w, *rx, n[1], Q, "31741-02.htm", "31741-02.htm");
    talk_page!(*w, *rx, n[1], Q, "31741-03.htm");
    kill_with(w, 21541, &[2]);
    kill_with(w, 21541, &[1]);
    assert_eq!(item_count(w, PLAYER, 7591), 1);
    kill_with(w, 21544, &[0]);
    assert_eq!(quest_cond(w, PLAYER, Q), Some(3));
    talk_page!(*w, *rx, n[1], Q, "31741-04.htm");
    event_page!(*w, *rx, n[1], Q, "31741-05.htm", "31741-05.htm");
    talk_page!(*w, *rx, n[1], Q, "31741-06.htm");
    kill_with(w, 25325, &[]);
    assert_eq!(quest_cond(w, PLAYER, Q), Some(5));
    talk_page!(*w, *rx, n[1], Q, "31741-07.htm");
    event_page!(*w, *rx, n[1], Q, "31741-08.htm", "31741-08.htm");
    talk_page!(*w, *rx, n[1], Q, "31741-09.htm");
    talk_page!(*w, *rx, n[2], Q, "30721-01.htm");
    event_page!(*w, *rx, n[2], Q, "30721-02.htm", "30721-02.htm");
    assert_eq!(item_count(w, PLAYER, 7679), 1);
    assert!(quest_completed(w, PLAYER, Q));
}

#[test]
fn q00246_gates() {
    const Q: &str = "Q00246_PossessorOfAPreciousSoul3";
    let (mut w, mut rx, n) = setup(64, &quest_rows([7591, 7592, 7593, 7594, 7678]), &[31740, 31741]);
    assert_eq!(talk(&mut w, &mut rx, n[0], Q), Some(no_quest(&w)));
    give(&mut w, 7678, 1);
    set_subclass(&mut w, true);
    talk_page!(w, rx, n[0], Q, "31740-02.htm");
    set_level(&mut w, 65);
    event_page!(w, rx, n[0], Q, "31740-04.htm", "31740-04.htm");
    // Ossian's pages need the items they ask for.
    assert_eq!(event(&mut w, &mut rx, Q, "31741-05.htm"), None);
    assert_eq!(event(&mut w, &mut rx, Q, "31741-08.htm"), None);
    // Pilgrims drop only at cond 2; Barakiel only at cond 4.
    kill_with(&mut w, 21541, &[0]);
    kill_with(&mut w, 25325, &[]);
    assert_eq!(item_count(&w, PLAYER, 7591) + item_count(&w, PLAYER, 7593), 0);
}

#[test]
fn q00247_possessor_of_a_precious_soul_4() {
    let items = [(7679, "Caradine's Letter", false), (7694, "Noblesse Tiara", false)];
    // Caradine, the Lady of the Lake.
    let (mut w, mut rx, n) = setup(75, &items, &[31740, 31745]);
    set_subclass(&mut w, true);
    give(&mut w, 7679, 1);
    q247_with_letter(&mut w, &mut rx, &n);
}

/// Q247 from Caradine asking about her letter to noble status.
fn q247_with_letter(w: &mut World, rx: &mut Rx, n: &[i32]) {
    const Q: &str = "Q00247_PossessorOfAPreciousSoul4";
    talk_page!(*w, *rx, n[0], Q, "31740-01.htm");
    event_page!(*w, *rx, n[0], Q, "31740-03.htm", "31740-03.htm");
    talk_page!(*w, *rx, n[0], Q, "31740-04.htm");
    event(w, rx, Q, "TELEPORT");
    let (x, y, _) = crate::game_loop::space::position::pos_of(w, PLAYER).unwrap();
    assert_eq!((x, y, quest_cond(w, PLAYER, Q)), (143209, 43968, Some(2)));
    crate::game_loop::space::position::set_position(w, PLAYER, (100, 100, 0));
    talk_page!(*w, *rx, n[0], Q, "31740-06.htm");
    set_level(w, 74);
    talk_page!(*w, *rx, n[1], Q, "31745-06.htm");
    event_page!(*w, *rx, n[1], Q, "31745-05.htm", "31745-05.htm");
    assert!(!w.objects.get_component::<Player>(&PLAYER).unwrap().is_noble);
    set_level(w, 75);
    talk_page!(*w, *rx, n[1], Q, "31745-01.htm");
    event_page!(*w, *rx, n[1], Q, "31745-05.htm", "31745-05.htm");
    assert!(w.objects.get_component::<Player>(&PLAYER).unwrap().is_noble);
    assert_eq!(item_count(w, PLAYER, 7694), 1);
    assert!(quest_completed(w, PLAYER, Q));
}

/// Each part starts with the letter that the part before it gave.
#[test]
fn the_four_precious_soul_quests_lead_to_noble_status() {
    let mut items = q241_items();
    items.extend([(7678, "Caradine's Letter", false), (7679, "Caradine's Letter", false), (7694, "Noblesse Tiara", false)]);
    let (mut w, mut rx, part_1_npcs) = setup(50, &items, &Q241_NPCS);
    let [caradine, virgil, kassandra, ogmar] = [9, 5, 8, 6].map(|i: usize| part_1_npcs[i]);
    let add_npc = |w: &mut World, id: i32| {
        let oid = w.next_npc_object_id;
        w.next_npc_object_id += 1;
        add_test_npc(w, oid, id, "Folk", 70, 80, 40, 0);
        oid
    };
    set_subclass(&mut w, true);

    q241_to_cond_19(&mut w, &mut rx, &part_1_npcs);
    q241_from_cond_19(&mut w, &mut rx, &part_1_npcs);

    set_level(&mut w, 60);
    let mut part_2_npcs = vec![virgil, kassandra, ogmar];
    part_2_npcs.extend(Q242_NPCS[3..].iter().map(|&id| add_npc(&mut w, id)));
    q242_with_letter(&mut w, &mut rx, &part_2_npcs);

    set_level(&mut w, 65);
    let part_3_npcs = [caradine, add_npc(&mut w, 31741), add_npc(&mut w, 30721)];
    q246_with_letter(&mut w, &mut rx, &part_3_npcs);

    set_level(&mut w, 75);
    let part_4_npcs = [caradine, add_npc(&mut w, 31745)];
    q247_with_letter(&mut w, &mut rx, &part_4_npcs);

    assert!(w.objects.get_component::<Player>(&PLAYER).unwrap().is_noble);
}

#[test]
fn q00247_gates() {
    const Q: &str = "Q00247_PossessorOfAPreciousSoul4";
    let (mut w, mut rx, n) = setup(75, &[(7679, "Caradine's Letter", false)], &[31740]);
    assert_eq!(talk(&mut w, &mut rx, n[0], Q), Some(no_quest(&w)));
    give(&mut w, 7679, 1);
    talk_page!(w, rx, n[0], Q, "31740-02.htm");
    event_page!(w, rx, n[0], Q, "31740-03.htm", "31740-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q255 Tutorial
// ---------------------------------------------------------------------------

const TUTORIAL: &str = "Q00255_Tutorial";

/// `isMageClass()` reads CategoryData's MAGE_GROUP: load the real one.
fn load_categories(world: &mut World) {
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
}

/// The state character creation gives (`<state>` STARTED, no vars).
fn seed_tutorial(world: &mut World) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(TUTORIAL.to_string()).or_default().state = model::quest::state::STARTED;
}

fn tutorial_var(world: &World, var: &str) -> i32 {
    quest_var_int(world, PLAYER, TUTORIAL, var)
}

/// A tutorial client packet (`opcode` + `body`), then what it sent back.
fn tutorial_packet(world: &mut World, rx: &mut Rx, opcode: u8, body: PacketWriter) -> Vec<Vec<u8>> {
    drain(rx);
    on_packet(world, 1, [vec![opcode], body.into_bytes()].concat());
    drain(rx)
}

/// A tutorial-window `link`.
fn tutorial_link(world: &mut World, rx: &mut Rx, bypass: &str) -> Vec<Vec<u8>> {
    let mut body = PacketWriter::new();
    body.write_string(bypass);
    tutorial_packet(world, rx, cp::opcodes::REQUEST_TUTORIAL_LINK_HTML, body)
}

/// `RequestTutorialClientEvent`.
fn tutorial_client_event(world: &mut World, rx: &mut Rx, event_id: i32) -> Vec<Vec<u8>> {
    let mut body = PacketWriter::new();
    body.write_i32(event_id);
    tutorial_packet(world, rx, cp::opcodes::REQUEST_TUTORIAL_CLIENT_EVENT, body)
}

/// `RequestTutorialQuestionMark`.
fn tutorial_mark_click(world: &mut World, rx: &mut Rx, mark: i32) -> Vec<Vec<u8>> {
    let mut body = PacketWriter::new();
    body.write_i32(mark);
    tutorial_packet(world, rx, cp::opcodes::REQUEST_TUTORIAL_QUESTION_MARK, body)
}

/// The tutorial window's html, as the shipped file.
fn tutorial_html(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter()
        .find(|p| p[0] == server_packets::opcodes::TUTORIAL_SHOW_HTML)
        .and_then(|p| commons::network::PacketReader::new(&p[1..]).read_string())
}

fn tutorial_page(file: &str) -> Option<String> {
    Some(page(TUTORIAL, file, 0))
}

/// The ints of every packet with `opcode` (question marks, client events).
fn int_args(pkts: &[Vec<u8>], opcode: u8) -> Vec<i32> {
    pkts.iter()
        .filter(|p| p[0] == opcode)
        .map(|p| i32::from_le_bytes(p[1..5].try_into().unwrap()))
        .collect()
}

fn marks(pkts: &[Vec<u8>]) -> Vec<i32> {
    int_args(pkts, server_packets::opcodes::TUTORIAL_SHOW_QUESTION_MARK)
}

fn client_events(pkts: &[Vec<u8>]) -> Vec<i32> {
    int_args(pkts, server_packets::opcodes::TUTORIAL_ENABLE_CLIENT_EVENT)
}

fn has_opcode(pkts: &[Vec<u8>], opcode: u8) -> bool {
    pkts.iter().any(|p| p[0] == opcode)
}

/// Login → `UC` → the intro timers; then the window links (`TEn`), the
/// client events they enable (`CEn`) and the question marks (`QMn`).
#[test]
fn q00255_tutorial_intro_links_and_client_events() {
    let (mut w, mut rx) = world_with_player(1);
    seed_tutorial(&mut w);

    // `UC`, ucMemo 0: the 10 s timer, Ex -2. Nothing is sent yet.
    quests::notify_login(&mut w, 1, PLAYER);
    assert!(drain(&mut rx).is_empty());
    assert_eq!(tutorial_var(&w, "Ex"), -2);
    advance_ticks(&mut w, 100);
    let pkts = drain(&mut rx);
    assert!(said(&pkts, "tutorial_voice_001a"));
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_human_fighter001.htm"));
    assert_eq!(tutorial_var(&w, "Ex"), -3);
    // 30 s later: voice 002, Ex 0.
    advance_ticks(&mut w, 300);
    assert!(said(&drain(&mut rx), "tutorial_voice_002"));
    assert_eq!(tutorial_var(&w, "Ex"), 0);

    // The pages' `link TE02` → tutorial_02, client event 1 enabled.
    let pkts = tutorial_link(&mut w, &mut rx, "TE02");
    assert!(said(&pkts, "tutorial_voice_003"));
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_02.htm"));
    assert_eq!(client_events(&pkts), [1]);
    assert_eq!(tutorial_var(&w, "Ex"), -5);
    // The client reports event 1 → tutorial_03, then 2 → tutorial_05.
    let pkts = tutorial_client_event(&mut w, &mut rx, 1);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_03.htm"));
    assert_eq!(client_events(&pkts), [2]);
    let pkts = tutorial_client_event(&mut w, &mut rx, 2);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_05.htm"));
    assert_eq!(client_events(&pkts), [8]);
    // Event 8: the class page, the radar to the Newbie Helper, ucMemo 1.
    let pkts = tutorial_client_event(&mut w, &mut rx, 8);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_human_fighter007.htm"));
    assert!(has_opcode(&pkts, server_packets::opcodes::RADAR_CONTROL));
    assert!(said(&pkts, "tutorial_voice_007"));
    assert_eq!(tutorial_var(&w, "ucMemo"), 1);

    // The next login shows question mark 1; clicking it is the same page.
    drain(&mut rx);
    quests::notify_login(&mut w, 1, PLAYER);
    let pkts = drain(&mut rx);
    assert_eq!(marks(&pkts), [1]);
    assert!(said(&pkts, "tutorial_voice_006"));
    let pkts = tutorial_mark_click(&mut w, &mut rx, 1);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_human_fighter007.htm"));
    assert!(has_opcode(&pkts, server_packets::opcodes::RADAR_CONTROL));

    // TE00 closes; TE01 closes, shows mark 1, and voice 008 comes 30 s later.
    let pkts = tutorial_link(&mut w, &mut rx, "TE00");
    assert!(has_opcode(&pkts, server_packets::opcodes::TUTORIAL_CLOSE_HTML));
    let pkts = tutorial_link(&mut w, &mut rx, "TE01");
    assert!(has_opcode(&pkts, server_packets::opcodes::TUTORIAL_CLOSE_HTML));
    assert_eq!(marks(&pkts), [1]);
    assert_eq!(tutorial_var(&w, "Ex"), -4);
    advance_ticks(&mut w, 300);
    assert!(said(&drain(&mut rx), "tutorial_voice_008"));
    assert_eq!(tutorial_var(&w, "Ex"), -5);

    // Fixed pages, and a malformed number is ignored.
    for (link, file) in [("TE025", "tutorial_22cc.htm"), ("TE027", "tutorial_29.htm"), ("TE028", "tutorial_28.htm")] {
        assert_eq!(tutorial_html(&tutorial_link(&mut w, &mut rx, link)), tutorial_page(file));
    }
    assert!(tutorial_link(&mut w, &mut rx, "TEx").is_empty());
    assert!(tutorial_link(&mut w, &mut rx, "TE").is_empty());
    // At level 6 the newbie client events stop.
    set_level(&mut w, 6);
    assert!(tutorial_client_event(&mut w, &mut rx, 1).is_empty());
}

/// The core's events: level-up `CE40`, HP under 30 % `CE45`, death `CE30`,
/// picking up adena or a Blue Gemstone; and the class-keyed pages.
#[test]
fn q00255_tutorial_core_events_and_class_pages() {
    let (mut w, mut rx) = world_with_player(4);
    load_categories(&mut w);
    seed_tutorial(&mut w);

    // Level 5, a fighter: mark 9 once.
    drain(&mut rx);
    crate::game_loop::death::set_level(&mut w, PLAYER, 5);
    assert_eq!(marks(&drain(&mut rx)), [9]);
    assert_eq!(tutorial_var(&w, "lvl"), 5);
    let pkts = tutorial_mark_click(&mut w, &mut rx, 9);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_fighter017.htm"));
    assert!(has_opcode(&pkts, server_packets::opcodes::RADAR_CONTROL));
    crate::game_loop::death::set_level(&mut w, PLAYER, 6);
    assert_eq!(marks(&drain(&mut rx)), [24]);
    assert_eq!(tutorial_html(&tutorial_mark_click(&mut w, &mut rx, 24)), tutorial_page("tutorial_human009.htm"));
    // Level 7 speaks only to mages.
    crate::game_loop::death::set_level(&mut w, PLAYER, 7);
    assert!(marks(&drain(&mut rx)).is_empty());

    // Adena and the Blue Gemstone, picked up under level 6, once each.
    set_level(&mut w, 5);
    drain(&mut rx);
    quests::notify_item_pickup(&mut w, 1, PLAYER, 57);
    assert_eq!(marks(&drain(&mut rx)), [23]);
    quests::notify_item_pickup(&mut w, 1, PLAYER, 57);
    assert!(drain(&mut rx).is_empty());
    quests::notify_item_pickup(&mut w, 1, PLAYER, 6353);
    assert_eq!(marks(&drain(&mut rx)), [5]);
    let pkts = tutorial_mark_click(&mut w, &mut rx, 5);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_11.htm"));
    // Other items say nothing.
    quests::notify_item_pickup(&mut w, 1, PLAYER, 1);
    assert!(drain(&mut rx).is_empty());

    // HP under 30 %: mark 10 and client event 800000 (sitting), once.
    let max_hp = w.objects.get_component::<Vitals>(&PLAYER).unwrap().max_hp;
    let attacker = NPC_OID;
    add_test_npc(&mut w, attacker, 20001, "Monster", 5, 30, 0, 0);
    drain(&mut rx);
    combat::player_receive_damage(&mut w, PLAYER, attacker, f64::from(max_hp) * 0.75);
    let pkts = drain(&mut rx);
    assert_eq!(marks(&pkts), [10]);
    assert_eq!(client_events(&pkts), [800000]);
    combat::player_receive_damage(&mut w, PLAYER, attacker, 1.0);
    assert!(marks(&drain(&mut rx)).is_empty());
    let pkts = tutorial_client_event(&mut w, &mut rx, 800000);
    assert_eq!(tutorial_html(&pkts), tutorial_page("tutorial_21z.htm"));
    // Death: mark 8.
    combat::player_receive_damage(&mut w, PLAYER, attacker, f64::from(max_hp));
    assert_eq!(marks(&drain(&mut rx)), [8]);
    assert_eq!(tutorial_var(&w, "Die"), 1);

    // Class tables: a Knight (4) gets the 2nd-transfer pages; 26 picks the
    // fighter or mystic newbie page (CT_0's two pages have their shots
    // swapped: the fighter's names spiritshots).
    set_class(&mut w, 4);
    for (link, file) in [("TE023", "tutorial_22aa.htm"), ("TE024", "tutorial_22ab.htm"), ("TE026", "tutorial_22.htm")] {
        assert_eq!(tutorial_html(&tutorial_link(&mut w, &mut rx, link)), tutorial_page(file));
    }
    assert_eq!(tutorial_html(&tutorial_mark_click(&mut w, &mut rx, 26)), tutorial_page("tutorial_newbie004a.htm"));
    set_class(&mut w, 10);
    assert_eq!(tutorial_html(&tutorial_mark_click(&mut w, &mut rx, 26)), tutorial_page("tutorial_newbie004b.htm"));
    assert_eq!(tutorial_html(&tutorial_mark_click(&mut w, &mut rx, 35)), tutorial_page("tutorial_21a.htm"));
    // No row for the class: nothing.
    set_class(&mut w, 1);
    assert!(tutorial_html(&tutorial_link(&mut w, &mut rx, "TE023")).is_none());
}

/// Without a state, or with `DisableTutorial`, nothing happens.
#[test]
fn q00255_tutorial_needs_its_state_and_the_config() {
    let (mut w, mut rx) = world_with_player(1);
    quests::notify_login(&mut w, 1, PLAYER);
    assert!(tutorial_link(&mut w, &mut rx, "TE02").is_empty());
    assert!(tutorial_client_event(&mut w, &mut rx, 1).is_empty());
    assert!(tutorial_mark_click(&mut w, &mut rx, 1).is_empty());
    seed_tutorial(&mut w);
    w.cfg.character.disable_tutorial = true;
    quests::notify_login(&mut w, 1, PLAYER);
    assert!(tutorial_link(&mut w, &mut rx, "TE02").is_empty());
    assert!(tutorial_client_event(&mut w, &mut rx, 1).is_empty());
    assert_eq!(tutorial_var(&w, "Ex"), 0);
}

// ---------------------------------------------------------------------------
// Q257–Q263 starter village quests
// ---------------------------------------------------------------------------

/// The full Q258 loop through the engine: talk, accept (accept sound,
/// QuestList), pelts on kills (earned SM, `InventoryUpdate` add then modify,
/// itemget), the 40th pelt's cond 2 (`ExShowQuestMark`, middle sound), and
/// the turn-in (reward roll, pelts removed, repeatable exit).
#[test]
fn q00258_bring_wolf_pelts_engine_loop() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    add_quest_items(&mut world, &[(390, "Cotton Shirt", false)]);
    add_test_npc(&mut world, NPC_OID, 30001, "Folk", 5, 100, 0, 0);
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 3;
    drain_db(&mut db_rx);

    // Talk (CT_0 `ScriptLink`: Lector starts several quests, so the bare
    // link is a chooser; talk to the quest by name): CREATED at level 3 →
    // 30001-02.htm → `NpcHtmlMessage`.
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest Q00258_BringWolfPelts"));
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE),
        "quest window html"
    );

    // Accept.
    bypass_from_open_page(&mut world, 1, &format!( "npc_{NPC_OID}_Quest Q00258_BringWolfPelts 30001-03.htm" ));
    let pkts = drain(&mut rx);
    {
        let quests = world
            .objects
            .get_component::<model::components::social::Quests>(&3001)
            .unwrap();
        let qs = &quests.0["Q00258_BringWolfPelts"];
        assert_eq!(qs.state, model::quest::state::STARTED);
        assert_eq!(qs.cond(), 1);
    }
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::QUEST_LIST),
        "QuestList after accept"
    );
    assert!(
        sound_names(&pkts).contains(&"ItemSound.quest_accept".to_string()),
        "accept sound"
    );
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE),
        "the accept page"
    );
    // Memory-first: cond + state land in the Quests component (they persist on
    // the next flush, not per set).
    {
        let quests = world
            .objects
            .get_component::<model::components::social::Quests>(&3001)
            .unwrap();
        let qs = &quests.0["Q00258_BringWolfPelts"];
        assert_eq!(qs.cond(), 1, "cond set in memory");
        assert_eq!(
            qs.state,
            model::quest::state::STARTED,
            "state Started in memory"
        );
    }

    // First wolf kill: one pelt, earned-SM, `InventoryUpdate`, itemget sound.
    let wolf = NPC_OID + 1;
    add_test_npc(&mut world, wolf, 20120, "Monster", 5, 30, 0, 0);
    npc::npc_do_die(&mut world, wolf, 3001);
    let pkts = drain(&mut rx);
    let inv_count = |world: &World| {
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(702)
    };
    assert_eq!(inv_count(&world), 1);
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_HAVE_EARNED_S1),
        "earned SM"
    );
    // Java refreshes the client purely through `InventoryUpdate`, and a
    // first-time item is change type 1 (add) — `PlayerInventory.addItem`'s
    // `addNewItem` arm. A brand-new stack announced as 2 (modify) names an
    // object id the client has no slot for.
    let iu = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::INVENTORY_UPDATE)
        .expect("InventoryUpdate for the first pelt");
    assert_eq!(
        i16::from_le_bytes(iu[1..3].try_into().unwrap()),
        1,
        "one entry"
    );
    assert_eq!(
        i16::from_le_bytes(iu[3..5].try_into().unwrap()),
        1,
        "change type 1 (add) for a newly created stack"
    );
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_itemget".to_string()));

    // 38 more pelts, then the 40th kill flips cond 2 (+ mark + middle).
    inventory::add_inventory_item(&mut world, 3001, 702, 38).unwrap();
    let wolf2 = NPC_OID + 2;
    add_test_npc(&mut world, wolf2, 20442, "Monster", 5, 30, 0, 0);
    npc::npc_do_die(&mut world, wolf2, 3001);
    let pkts = drain(&mut rx);
    assert_eq!(inv_count(&world), 40);
    {
        let quests = world
            .objects
            .get_component::<model::components::social::Quests>(&3001)
            .unwrap();
        assert_eq!(quests.0["Q00258_BringWolfPelts"].cond(), 2);
    }
    let mark = pkts
        .iter()
        .find(|p| is_ex(p, server_packets::opcodes::EX_SHOW_QUEST_MARK))
        .expect("quest mark");
    // CT_0 `ExShowQuestMark` carries only the quest id.
    assert_eq!(i32::from_le_bytes(mark[3..7].try_into().unwrap()), 258);
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_middle".to_string()));
    // The mirror of the first kill: this pelt merged into a stack the client
    // already has, so change type 2 (modify) — Java's `addModifiedItem` arm.
    let iu = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::INVENTORY_UPDATE)
        .expect("InventoryUpdate for the 40th pelt");
    assert_eq!(
        i16::from_le_bytes(iu[3..5].try_into().unwrap()),
        2,
        "change type 2 (modify) when the stack already existed"
    );

    // Turn-in: roll 0 → Cotton Shirt + jackpot; pelts destroyed; repeatable exit.
    drain_db(&mut db_rx);
    world.force_roll(0);
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest Q00258_BringWolfPelts"));
    let pkts = drain(&mut rx);
    assert_eq!(inv_count(&world), 0, "pelts destroyed on exit");
    // `takeItems` retires the row with a change-type-3 `InventoryUpdate` entry.
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(390),
        1,
        "Cotton Shirt rewarded on roll 0"
    );
    assert!(
        !world
            .objects
            .get_component::<model::components::social::Quests>(&3001)
            .unwrap()
            .0
            .contains_key("Q00258_BringWolfPelts"),
        "repeatable exit forgets the quest"
    );
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_jackpot".to_string()));
    // The removal reaches the client as a removed-type InventoryUpdate.
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::INVENTORY_UPDATE
                && i16::from_le_bytes([p[3], p[4]]) == 3),
        "InventoryUpdate with change type 3 (removed)"
    );
    // Memory-first: the pelts are gone from the Inventory component and the
    // quest from the Quests component (both asserted above); the flush reconcile
    // deletes their rows — no per-action DB write.

    // Re-talk: the quest is takeable again (CREATED intro window).
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Quest"));
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE),
        "repeatable re-offer"
    );
}

/// Q00261 Collector's Dream: accept → kill spiders for 8 legs → 700 adena,
/// repeatable. The max-level gate (21) refuses an over-levelled starter.

#[test]
fn q00258_rewards_and_gates() {
    const Q: &str = "Q00258_BringWolfPelts";
    let mut items = quest_rows([702]);
    items.extend([29, 22, 1119, 426].map(|id| (id, "Reward", false)));
    let (mut w, mut rx, n) = setup(2, &items, &[30001]);
    talk_page!(w, rx, n[0], Q, "30001-01.htm");
    event_page!(w, rx, n[0], Q, "30001-03.htm", "30001-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_level(&mut w, 3);
    event_page!(w, rx, n[0], Q, "30001-03.htm", "30001-03.htm");
    talk_page!(w, rx, n[0], Q, "30001-05.htm");
    // 1D16: 1–5 pants, 6–8 shirt, 9–12 gloves, 13–15 tunic.
    for (roll, reward) in [(5, 29), (6, 22), (12, 1119), (13, 426)] {
        seed_started(&mut w, PLAYER, Q, 2);
        give(&mut w, 702, 40);
        w.force_roll(roll);
        talk_page!(w, rx, n[0], Q, "30001-06.htm");
        assert_eq!(item_count(&w, PLAYER, reward), 1, "roll {roll}");
        assert!(!quest_started(&w, PLAYER, Q));
    }
}

#[test]
fn q00257_the_guard_is_busy() {
    const Q: &str = "Q00257_TheGuardIsBusy";
    let mut items = quest_rows([1084, 752, 1085, 1086]);
    items.extend([(5789, "Soulshot", false), (5790, "Spiritshot", false)]);
    let (mut w, mut rx, n) = setup(5, &items, &[30039]);
    talk_page!(w, rx, n[0], Q, "30039-01.htm");
    set_level(&mut w, 6);
    talk_page!(w, rx, n[0], Q, "30039-02.htm");
    event_page!(w, rx, n[0], Q, "30039-03.htm", "30039-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1084), 1);
    talk_page!(w, rx, n[0], Q, "30039-04.htm");
    // Amulets and necklaces at 5/10, fangs at 2, 4 or 5/10 by werewolf.
    for (mob, hit, miss) in [(20006, 4, 5), (20093, 4, 5), (20342, 1, 2), (20343, 3, 4), (20132, 4, 5)] {
        kill_with(&mut w, mob, &[hit]);
        kill_with(&mut w, mob, &[miss]);
    }
    assert_eq!([752, 1085, 1086].map(|i| item_count(&w, PLAYER, i)), [1, 1, 3]);
    // 10 + 20 + 3 × 20 adena; a newbie fighter's first turn-in adds 6000 shots.
    let adena = adena_of(&w, PLAYER);
    drain(&mut rx);
    talk_page!(w, rx, n[0], Q, "30039-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 90);
    assert_eq!(item_count(&w, PLAYER, 5789), 6000);
    // Ten items or more: +1000; the shots came once.
    give(&mut w, 752, 10);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30039-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 1100);
    assert_eq!(item_count(&w, PLAYER, 5789), 6000);
    // Quitting takes the mark; a new run gives no shots again
    // (`NEWBIE_SHOTS_RECEIVED` is a player variable).
    event_page!(w, rx, n[0], Q, "30039-05.htm", "30039-05.htm");
    assert_eq!((item_count(&w, PLAYER, 1084), quest_started(&w, PLAYER, Q)), (0, false));
    talk_page!(w, rx, n[0], Q, "30039-02.htm");
    event_page!(w, rx, n[0], Q, "30039-03.htm", "30039-03.htm");
    give(&mut w, 752, 1);
    talk_page!(w, rx, n[0], Q, "30039-07.htm");
    assert_eq!(item_count(&w, PLAYER, 5789), 6000);
}

/// The newbie shots by class: a human mystic gets spiritshots, an orc
/// mystic soulshots.
#[test]
fn q00257_newbie_shots_by_class() {
    const Q: &str = "Q00257_TheGuardIsBusy";
    for (race, class, item, count) in [(HUMAN, 10, 5790, 3000), (ORC, 49, 5789, 6000)] {
        let mut items = quest_rows([1084, 752, 1085, 1086]);
        items.extend([(5789, "Soulshot", false), (5790, "Spiritshot", false)]);
        let (mut w, mut rx, n) = setup(6, &items, &[30039]);
        load_categories(&mut w);
        set_race(&mut w, race);
        set_class(&mut w, class);
        seed_started(&mut w, PLAYER, Q, 1);
        give(&mut w, 752, 1);
        drain(&mut rx);
        talk_page!(w, rx, n[0], Q, "30039-07.htm");
        assert_eq!(item_count(&w, PLAYER, item), count, "class {class}");
    }
}

#[test]
fn q00259_request_from_the_farm_owner() {
    const Q: &str = "Q00259_RequestFromTheFarmOwner";
    const INCORRECT: &str = "<html><body>Incorrect item count</body></html>";
    let mut items = quest_rows([1495]);
    items.extend([(1061, "Healing Potion", false), (17, "Wooden Arrow", false)]);
    // Edmond, Marius.
    let (mut w, mut rx, n) = setup(14, &items, &[30497, 30405]);
    talk_page!(w, rx, n[0], Q, "30497-01.htm");
    set_level(&mut w, 15);
    talk_page!(w, rx, n[0], Q, "30497-02.htm");
    event_page!(w, rx, n[0], Q, "30497-03.htm", "30497-03.htm");
    talk_page!(w, rx, n[0], Q, "30497-04.htm");
    for mob in [20103, 20106, 20108] {
        kill_with(&mut w, mob, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 1495), 3);
    talk_page!(w, rx, n[1], Q, "30405-01.htm");
    give(&mut w, 1495, 7);
    talk_page!(w, rx, n[1], Q, "30405-02.htm");
    event_page!(w, rx, n[1], Q, "30405-07.htm", "30405-06.htm");
    event_page!(w, rx, n[1], Q, "30405-04.htm", "30405-04.htm");
    assert_eq!((item_count(&w, PLAYER, 1495), item_count(&w, PLAYER, 1061)), (0, 1));
    assert_eq!(event(&mut w, &mut rx, Q, "30405-05.htm"), Some(INCORRECT.to_string()));
    event_page!(w, rx, n[1], Q, "30405-07.htm", "30405-07.htm");
    give(&mut w, 1495, 10);
    event_page!(w, rx, n[1], Q, "30405-05.htm", "30405-05.htm");
    assert_eq!(item_count(&w, PLAYER, 17), 50);
    // Edmond pays 25 a skin, +250 for ten or more.
    give(&mut w, 1495, 12);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30497-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 12 * 25 + 250);
    give(&mut w, 1495, 9);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30497-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 9 * 25);
    event_page!(w, rx, n[0], Q, "30497-06.htm", "30497-06.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

#[test]
fn q00260_orc_hunting() {
    const Q: &str = "Q00260_OrcHunting";
    let mut items = quest_rows([1114, 1115]);
    items.extend([(5789, "Soulshot", false), (5790, "Spiritshot", false)]);
    let (mut w, mut rx, n) = setup(6, &items, &[30221]);
    load_categories(&mut w);
    talk_page!(w, rx, n[0], Q, "30221-00.htm");
    event_page!(w, rx, n[0], Q, "30221-03.htm", "30221-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_race(&mut w, 1);
    set_level(&mut w, 5);
    talk_page!(w, rx, n[0], Q, "30221-01.htm");
    set_level(&mut w, 6);
    talk_page!(w, rx, n[0], Q, "30221-02.htm");
    event_page!(w, rx, n[0], Q, "30221-03.htm", "30221-03.htm");
    talk_page!(w, rx, n[0], Q, "30221-04.htm");
    kill_with(&mut w, 20468, &[4]);
    kill_with(&mut w, 20469, &[5]);
    kill_with(&mut w, 20473, &[4]);
    assert_eq!([1114, 1115].map(|i| item_count(&w, PLAYER, i)), [1, 1]);
    // An elven mystic's first turn-in: 12 + 30 adena and 3000 spiritshots.
    set_class(&mut w, 25);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30221-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 42);
    assert_eq!(item_count(&w, PLAYER, 5790), 3000);
    give(&mut w, 1115, 10);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30221-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 300 + 1000);
    event_page!(w, rx, n[0], Q, "30221-06.htm", "30221-06.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

#[test]
fn q00261_collectors_dream() {
    const Q: &str = "Q00261_CollectorsDream";
    let (mut w, mut rx, n) = setup(14, &quest_rows([1087]), &[30222]);
    talk_page!(w, rx, n[0], Q, "30222-01.htm");
    set_level(&mut w, 15);
    talk_page!(w, rx, n[0], Q, "30222-02.htm");
    event_page!(w, rx, n[0], Q, "30222-03.htm", "30222-03.htm");
    give(&mut w, 1087, 6);
    kill_with(&mut w, 20308, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, n[0], Q, "30222-04.htm");
    kill_with(&mut w, 20460, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let (adena, exp) = (adena_of(&w, PLAYER), w.objects.get_component::<Player>(&PLAYER).unwrap().exp);
    talk_page!(w, rx, n[0], Q, "30222-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 1000);
    assert_eq!(w.objects.get_component::<Player>(&PLAYER).unwrap().exp - exp, 2000);
    assert_eq!(item_count(&w, PLAYER, 1087), 0);
    assert!(!quest_started(&w, PLAYER, Q));
}

#[test]
fn q00262_trade_with_the_ivory_tower() {
    const Q: &str = "Q00262_TradeWithTheIvoryTower";
    let (mut w, mut rx, n) = setup(7, &quest_rows([707]), &[30137]);
    talk_page!(w, rx, n[0], Q, "30137-01.htm");
    set_level(&mut w, 8);
    talk_page!(w, rx, n[0], Q, "30137-02.htm");
    event_page!(w, rx, n[0], Q, "30137-03.htm", "30137-03.htm");
    // 4/10 from 20400, 3/10 from 20007.
    kill_with(&mut w, 20400, &[3]);
    kill_with(&mut w, 20400, &[4]);
    kill_with(&mut w, 20007, &[3]);
    kill_with(&mut w, 20007, &[2]);
    assert_eq!(item_count(&w, PLAYER, 707), 2);
    talk_page!(w, rx, n[0], Q, "30137-04.htm");
    give(&mut w, 707, 7);
    kill_with(&mut w, 20007, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30137-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 3000);
    assert!(!quest_started(&w, PLAYER, Q));
}

/// Also `AltVillagesRepQuestReward`: with it on, no +1000 for ten items.
#[test]
fn q00263_orc_subjugation() {
    const Q: &str = "Q00263_OrcSubjugation";
    let (mut w, mut rx, n) = setup(8, &quest_rows([1116, 1117]), &[30346]);
    talk_page!(w, rx, n[0], Q, "30346-00.htm");
    set_race(&mut w, 2);
    set_level(&mut w, 7);
    talk_page!(w, rx, n[0], Q, "30346-01.htm");
    set_level(&mut w, 8);
    talk_page!(w, rx, n[0], Q, "30346-02.htm");
    event_page!(w, rx, n[0], Q, "30346-03.htm", "30346-03.htm");
    talk_page!(w, rx, n[0], Q, "30346-04.htm");
    // Half the kills drop: an amulet from 20385, a necklace from the rest.
    kill_with(&mut w, 20385, &[0]);
    kill_with(&mut w, 20386, &[0]);
    kill_with(&mut w, 20387, &[1]);
    assert_eq!([1116, 1117].map(|i| item_count(&w, PLAYER, i)), [1, 1]);
    give(&mut w, 1116, 8);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30346-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 9 * 20 + 30 + 1000);
    w.cfg.general.alt_villages_rep_quest_reward = true;
    give(&mut w, 1116, 10);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30346-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 200);
    event_page!(w, rx, n[0], Q, "30346-06.htm", "30346-06.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}
