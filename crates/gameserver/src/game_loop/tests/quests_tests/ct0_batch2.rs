//! Tests of quests 115 to 227 and of the helpers in `game_loop/quests/ctx_batch2.rs`.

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

fn set_race(world: &mut World, race: i32) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .race = race;
}

fn give(world: &mut World, item: i32, count: i64) {
    inventory::add_inventory_item(world, PLAYER, item, count).unwrap();
}

/// Whether any drained packet carries `text` (UTF-16LE, as NpcSay writes it).
fn said(pkts: &[Vec<u8>], text: &str) -> bool {
    let needle: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    pkts.iter()
        .any(|p| p.windows(needle.len()).any(|w| w == needle.as_slice()))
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
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;
const DWARF: i32 = 4;

// Q151 to Q171: deliveries and hunts of the villages

#[test]
fn q00151_cure_for_fever() {
    const Q: &str = "Q00151_CureForFever";
    let (mut w, mut rx, n) = setup(
        15,
        &[
            (703, "Poison Sac", true),
            (704, "Fever Medicine", true),
            (102, "Round Shield", false),
        ],
        &[30050, 30032],
    );
    talk_page!(w, rx, n[0], Q, "30050-02.htm");
    event_page!(w, rx, n[0], Q, "30050-03.htm", "30050-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    // getRandom(10) < 2: 2 misses, 1 hits.
    kill_mob(&mut w, NPC_OID + 100, 20103, 15, 2);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    kill_mob(&mut w, NPC_OID + 101, 20103, 15, 1);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    assert_eq!(item_count(&w, PLAYER, 703), 1);
    talk_page!(w, rx, n[0], Q, "30050-05.htm");
    talk_page!(w, rx, n[1], Q, "30032-01.htm");
    assert_eq!(item_count(&w, PLAYER, 704), 1);
    talk_page!(w, rx, n[0], Q, "30050-06.htm");
    assert_eq!(item_count(&w, PLAYER, 102), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00151_level_gate() {
    const Q: &str = "Q00151_CureForFever";
    let (mut w, mut rx, n) = setup(14, &[], &[30050]);
    talk_page!(w, rx, n[0], Q, "30050-01.htm");
    event(&mut w, &mut rx, Q, "30050-03.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

#[test]
fn q00152_shards_of_golem() {
    const Q: &str = "Q00152_ShardsOfGolem";
    let (mut w, mut rx, n) = setup(
        10,
        &[
            (1008, "Harris's Receipt", true),
            (1009, "Harris's Receipt", true),
            (1010, "Golem Shard", true),
            (1011, "Tool Box", true),
            (23, "Wooden Breastplate", false),
        ],
        &[30035, 30283],
    );
    talk_page!(w, rx, n[0], Q, "30035-01.htm");
    event_page!(w, rx, n[0], Q, "30035-02.htm", "30035-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1008), 1);
    talk_page!(w, rx, n[1], Q, "30283-01.htm");
    event_page!(w, rx, n[1], Q, "30283-02.htm", "30283-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // 30 % per kill, cond 3 at the fifth shard.
    kill_mob(&mut w, NPC_OID + 100, 20016, 10, 30);
    assert_eq!(item_count(&w, PLAYER, 1010), 0);
    for i in 0..5 {
        kill_mob(&mut w, NPC_OID + 101 + i, 20016, 10, 29);
    }
    assert_eq!(item_count(&w, PLAYER, 1010), 5);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30283-04.htm");
    assert_eq!(item_count(&w, PLAYER, 1011), 1);
    talk_page!(w, rx, n[0], Q, "30035-04.htm");
    assert_eq!(item_count(&w, PLAYER, 23), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00153_deliver_goods() {
    const Q: &str = "Q00153_DeliverGoods";
    let items: Vec<(i32, &str, bool)> = (1012..=1018)
        .map(|id| (id, "Delivery", true))
        .chain([(1835, "Soulshot", false), (875, "Ring of Knowledge", false)])
        .collect();
    let (mut w, mut rx, n) = setup(2, &items, &[30041, 30002, 30003, 30054]);
    talk_page!(w, rx, n[0], Q, "30041-01.htm");
    event_page!(w, rx, n[0], Q, "30041-02.htm", "30041-02.htm");
    talk_page!(w, rx, n[1], Q, "30002-01.htm");
    talk_page!(w, rx, n[1], Q, "30002-02.htm");
    talk_page!(w, rx, n[2], Q, "30003-01.htm");
    assert_eq!(item_count(&w, PLAYER, 1835), 3);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, n[3], Q, "30054-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2), "third receipt");
    talk_page!(w, rx, n[0], Q, "30041-04.htm");
    assert_eq!(item_count(&w, PLAYER, 875), 2, "two rings");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00154_sacrifice_to_the_sea() {
    const Q: &str = "Q00154_SacrificeToTheSea";
    let (mut w, mut rx, n) = setup(
        2,
        &[
            (1032, "Fox Fur", true),
            (1033, "Fox Fur Yarn", true),
            (1034, "Maiden Doll", true),
            (113, "Earring", false),
        ],
        &[30312, 30051, 30055],
    );
    talk_page!(w, rx, n[0], Q, "30312-03.htm");
    event_page!(w, rx, n[0], Q, "30312-04.htm", "30312-04.htm");
    talk_page!(w, rx, n[1], Q, "30051-01a.htm");
    // 40 % per kill: 400,001 misses and 400,000 hits. The 10th leads to condition 2.
    kill_mob(&mut w, NPC_OID + 100, 20481, 5, 400_001);
    assert_eq!(item_count(&w, PLAYER, 1032), 0);
    give(&mut w, 1032, 9);
    kill_mob(&mut w, NPC_OID + 101, 20481, 5, 400_000);
    assert_eq!(item_count(&w, PLAYER, 1032), 10);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30312-08.htm");
    talk_page!(w, rx, n[1], Q, "30051-02.htm");
    talk_page!(w, rx, n[2], Q, "30055-01.htm");
    talk_page!(w, rx, n[0], Q, "30312-07.htm");
    assert_eq!(item_count(&w, PLAYER, 113), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00154_the_fur_goes_to_the_killer_only() {
    const Q: &str = "Q00154_SacrificeToTheSea";
    let (mut w, _rx, _) = setup(2, &[(1032, "Fox Fur", true)], &[]);
    let _member_rx = ingame_player(&mut w, 2, 3002, 0, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut w, 3002, Q, 1);
    kill_mob(&mut w, NPC_OID + 100, 20481, 5, 0);
    assert_eq!(item_count(&w, 3002, 1032), 0);
}

#[test]
fn q00155_find_sir_windawood() {
    const Q: &str = "Q00155_FindSirWindawood";
    let (mut w, mut rx, n) = setup(
        3,
        &[
            (1019, "Official Letter", true),
            (734, "Haste Potion", false),
        ],
        &[30042, 30311],
    );
    talk_page!(w, rx, n[0], Q, "30042-01.htm");
    event_page!(w, rx, n[0], Q, "30042-02.htm", "30042-02.htm");
    talk_page!(w, rx, n[0], Q, "30042-03.htm");
    talk_page!(w, rx, n[1], Q, "30311-01.htm");
    assert_eq!(item_count(&w, PLAYER, 734), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00156_millennium_love_both_endings() {
    const Q: &str = "Q00156_MillenniumLove";
    let items = [
        (1022, "Lilith's Letter", true),
        (1023, "Theon's Diary", true),
        (5250, "Greater Soulshot", false),
    ];
    // Diary ending.
    let (mut w, mut rx, n) = setup(15, &items, &[30368, 30369]);
    talk_page!(w, rx, n[0], Q, "30368-01.htm");
    event_page!(w, rx, n[0], Q, "30368-04.htm", "30368-04.htm");
    talk_page!(w, rx, n[1], Q, "30369-01.htm");
    event_page!(w, rx, n[1], Q, "30369-02.htm", "30369-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1023), 1);
    talk_page!(w, rx, n[0], Q, "30368-06.htm");
    assert_eq!(item_count(&w, PLAYER, 5250), 1);
    assert!(quest_completed(&w, PLAYER, Q));
    // Direct ending at Baenedes.
    let (mut w, mut rx, n) = setup(15, &items, &[30368, 30369]);
    talk(&mut w, &mut rx, n[0], Q);
    event(&mut w, &mut rx, Q, "30368-04.htm");
    talk(&mut w, &mut rx, n[1], Q);
    event_page!(w, rx, n[1], Q, "30369-03.htm", "30369-03.htm");
    assert_eq!(item_count(&w, PLAYER, 5250), 0);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00157_recover_smuggled_goods() {
    const Q: &str = "Q00157_RecoverSmuggledGoods";
    let (mut w, mut rx, n) = setup(
        5,
        &[(1024, "Adamantite Ore", true), (20, "Buckler", false)],
        &[30005],
    );
    talk_page!(w, rx, n[0], Q, "30005-03.htm");
    event_page!(w, rx, n[0], Q, "30005-05.htm", "30005-05.htm");
    give(&mut w, 1024, 19);
    kill_mob(&mut w, NPC_OID + 100, 20121, 5, 4);
    assert_eq!(item_count(&w, PLAYER, 1024), 19, "roll 4 of 10 misses");
    kill_mob(&mut w, NPC_OID + 101, 20121, 5, 3);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30005-07.htm");
    assert_eq!(item_count(&w, PLAYER, 20), 1);
}

#[test]
fn q00158_seed_of_evil_and_nerkas_last_words() {
    const Q: &str = "Q00158_SeedOfEvil";
    let (mut w, mut rx, n) = setup(
        21,
        &[(1025, "Clay Tablet", true), (956, "Enchant Armor D", false)],
        &[30031],
    );
    talk_page!(w, rx, n[0], Q, "30031-03.htm");
    event_page!(w, rx, n[0], Q, "30031-04.htm", "30031-04.htm");
    talk_page!(w, rx, n[0], Q, "30031-05.htm");
    drain(&mut rx);
    kill_mob(&mut w, NPC_OID + 100, 27016, 21, 0);
    assert!(said(
        &drain(&mut rx),
        "The power of Lord Beleth rules the whole world...!"
    ));
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30031-06.htm");
    assert_eq!(item_count(&w, PLAYER, 956), 1);
    assert!(quest_completed(&w, PLAYER, Q));
    kill_mob(&mut w, NPC_OID + 101, 27016, 21, 0);
    assert_eq!(item_count(&w, PLAYER, 1025), 0, "no tablet after the quest");
}

#[test]
fn q00159_protect_the_water_source() {
    const Q: &str = "Q00159_ProtectTheWaterSource";
    let (mut w, mut rx, n) = setup(
        12,
        &[
            (1035, "Plague Dust", true),
            (1071, "Hyacinth Charm", true),
            (1072, "Hyacinth Charm", true),
        ],
        &[30154],
    );
    talk_page!(w, rx, n[0], Q, "30154-00.htm");
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "30154-03.htm");
    event_page!(w, rx, n[0], Q, "30154-04.htm", "30154-04.htm");
    kill_mob(&mut w, NPC_OID + 100, 27017, 12, 39);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30154-06.htm");
    assert_eq!(item_count(&w, PLAYER, 1072), 1);
    for i in 0..5 {
        kill_mob(&mut w, NPC_OID + 101 + i, 27017, 12, 0);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    let adena = item_count(&w, PLAYER, 57);
    talk_page!(w, rx, n[0], Q, "30154-08.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 18250);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00160_nerupas_request() {
    const Q: &str = "Q00160_NerupasRequest";
    let items: Vec<(i32, &str, bool)> = (1026..=1029)
        .map(|id| (id, "Item", true))
        .chain([(1060, "Lesser Healing Potion", false)])
        .collect();
    let (mut w, mut rx, n) = setup(3, &items, &[30370, 30147, 30149, 30152]);
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "30370-03.htm");
    event_page!(w, rx, n[0], Q, "30370-04.htm", "30370-04.htm");
    talk_page!(w, rx, n[1], Q, "30147-01.htm");
    talk_page!(w, rx, n[2], Q, "30149-01.htm");
    talk_page!(w, rx, n[3], Q, "30152-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30370-06.htm");
    assert_eq!(item_count(&w, PLAYER, 1060), 5);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00161_fruit_of_the_mother_tree() {
    const Q: &str = "Q00161_FruitOfTheMotherTree";
    let (mut w, mut rx, n) = setup(
        3,
        &[(1036, "Letter", true), (1037, "Fruit", true)],
        &[30362, 30371],
    );
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "30362-03.htm");
    event_page!(w, rx, n[0], Q, "30362-04.htm", "30362-04.htm");
    talk_page!(w, rx, n[1], Q, "30371-01.htm");
    talk_page!(w, rx, n[0], Q, "30362-06.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00162_curse_of_the_underground_fortress() {
    const Q: &str = "Q00162_CurseOfTheUndergroundFortress";
    let (mut w, mut rx, n) = setup(
        12,
        &[
            (1158, "Bone Fragment", true),
            (1159, "Elf Skull", true),
            (625, "Bone Shield", false),
        ],
        &[30147],
    );
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30147-00.htm");
    set_race(&mut w, HUMAN);
    talk_page!(w, rx, n[0], Q, "30147-02.htm");
    event_page!(w, rx, n[0], Q, "30147-04.htm", "30147-04.htm");
    give(&mut w, 1158, 10);
    give(&mut w, 1159, 2);
    // Shade Horror: 25 %.
    kill_mob(&mut w, NPC_OID + 100, 20033, 12, 25);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    kill_mob(&mut w, NPC_OID + 101, 20033, 12, 24);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30147-06.htm");
    assert_eq!(item_count(&w, PLAYER, 625), 1);
}

#[test]
fn q00163_legacy_of_the_poet() {
    const Q: &str = "Q00163_LegacyOfThePoet";
    let items: Vec<(i32, &str, bool)> = (1038..=1041).map(|id| (id, "Poem", true)).collect();
    let (mut w, mut rx, n) = setup(11, &items, &[30220]);
    talk_page!(w, rx, n[0], Q, "30220-02.htm");
    event_page!(w, rx, n[0], Q, "30220-03.html", "30220-03.html");
    event_page!(w, rx, n[0], Q, "30220-05.htm", "30220-05.htm");
    // Four rolls per kill: ==0, >7, >7, >5.
    add_test_npc(&mut w, NPC_OID + 100, 20372, "Monster", 11, 30, 0, 0);
    w.force_rolls([0, 8, 9, 6]);
    npc::npc_do_die(&mut w, NPC_OID + 100, PLAYER);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30220-07.html");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00164_blood_fiend() {
    const Q: &str = "Q00164_BloodFiend";
    let (mut w, mut rx, n) = setup(21, &[(1044, "Kirunak Skull", true)], &[30149]);
    talk_page!(w, rx, n[0], Q, "30149-03.htm");
    event_page!(w, rx, n[0], Q, "30149-04.htm", "30149-04.htm");
    drain(&mut rx);
    kill_mob(&mut w, NPC_OID + 100, 27021, 21, 0);
    assert!(said(
        &drain(&mut rx),
        "I have fulfilled my contract with Trader Creamees."
    ));
    talk_page!(w, rx, n[0], Q, "30149-06.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00165_shilens_hunt() {
    const Q: &str = "Q00165_ShilensHunt";
    let (mut w, mut rx, n) = setup(
        3,
        &[
            (1160, "Dark Bezoar", true),
            (1060, "Lesser Healing Potion", false),
        ],
        &[30348],
    );
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30348-02.htm");
    event_page!(w, rx, n[0], Q, "30348-03.htm", "30348-03.htm");
    give(&mut w, 1160, 12);
    // Young Brown Keltir: getRandom(3) < 1.
    kill_mob(&mut w, NPC_OID + 100, 20529, 3, 1);
    assert_eq!(item_count(&w, PLAYER, 1160), 12);
    kill_mob(&mut w, NPC_OID + 101, 20529, 3, 0);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30348-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1060), 5);
}

#[test]
fn q00166_mass_of_darkness() {
    const Q: &str = "Q00166_MassOfDarkness";
    let items: Vec<(i32, &str, bool)> = (1088..=1091).map(|id| (id, "Item", true)).collect();
    let (mut w, mut rx, n) = setup(2, &items, &[30130, 30135, 30139, 30143]);
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30130-03.htm");
    event_page!(w, rx, n[0], Q, "30130-04.htm", "30130-04.htm");
    talk_page!(w, rx, n[1], Q, "30135-01.htm");
    talk_page!(w, rx, n[2], Q, "30139-01.htm");
    talk_page!(w, rx, n[3], Q, "30143-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[1], Q, "30135-02.htm");
    talk_page!(w, rx, n[0], Q, "30130-06.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00167_dwarven_kinship_norman_ending() {
    const Q: &str = "Q00167_DwarvenKinship";
    let (mut w, mut rx, n) = setup(
        15,
        &[
            (1076, "Carlon's Letter", true),
            (1106, "Norman's Letter", true),
        ],
        &[30350, 30255, 30210],
    );
    talk_page!(w, rx, n[0], Q, "30350-03.htm");
    event_page!(w, rx, n[0], Q, "30350-04.htm", "30350-04.htm");
    talk_page!(w, rx, n[1], Q, "30255-01.htm");
    let adena = item_count(&w, PLAYER, 57);
    event_page!(w, rx, n[1], Q, "30255-03.htm", "30255-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[2], Q, "30210-01.htm");
    event_page!(w, rx, n[2], Q, "30210-02.htm", "30210-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 22000);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00167_refusing_the_second_letter_pays_15000() {
    const Q: &str = "Q00167_DwarvenKinship";
    let (mut w, mut rx, n) = setup(15, &[(1076, "Carlon's Letter", true)], &[30255]);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 1076, 1);
    talk_page!(w, rx, n[0], Q, "30255-01.htm");
    event_page!(w, rx, n[0], Q, "30255-04.htm", "30255-04.htm");
    assert_eq!(item_count(&w, PLAYER, 57), 15_000);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00168_deliver_supplies() {
    const Q: &str = "Q00168_DeliverSupplies";
    let items: Vec<(i32, &str, bool)> = (1153..=1157).map(|id| (id, "Item", true)).collect();
    let (mut w, mut rx, n) = setup(3, &items, &[30349, 30360, 30355, 30357]);
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30349-02.htm");
    event_page!(w, rx, n[0], Q, "30349-03.htm", "30349-03.htm");
    talk_page!(w, rx, n[1], Q, "30360-01.htm");
    talk_page!(w, rx, n[0], Q, "30349-05.htm");
    talk_page!(w, rx, n[2], Q, "30355-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[3], Q, "30357-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30349-06.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00169_offspring_of_nightmares() {
    const Q: &str = "Q00169_OffspringOfNightmares";
    let (mut w, mut rx, n) = setup(
        15,
        &[
            (1030, "Cracked Skull", true),
            (1031, "Perfect Skull", true),
            (31, "Bone Gaiters", false),
        ],
        &[30145],
    );
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30145-03.htm");
    event_page!(w, rx, n[0], Q, "30145-04.htm", "30145-04.htm");
    // The first roll must be above 7, so 7 misses. The second must be above 4, so 5 gives a
    // cracked skull.
    add_test_npc(&mut w, NPC_OID + 100, 20105, "Monster", 15, 30, 0, 0);
    w.force_rolls([7, 5]);
    npc::npc_do_die(&mut w, NPC_OID + 100, PLAYER);
    assert_eq!(item_count(&w, PLAYER, 1030), 1);
    talk_page!(w, rx, n[0], Q, "30145-06.htm");
    kill_mob(&mut w, NPC_OID + 101, 20105, 15, 8);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30145-07.htm");
    let adena = item_count(&w, PLAYER, 57);
    event_page!(w, rx, n[0], Q, "30145-08.htm", "30145-08.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 17020);
    assert_eq!(item_count(&w, PLAYER, 31), 1);
}

#[test]
fn q00170_dangerous_seduction() {
    const Q: &str = "Q00170_DangerousSeduction";
    let (mut w, mut rx, n) = setup(21, &[(1046, "Nightmare Crystal", true)], &[30305]);
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30305-03.htm");
    event_page!(w, rx, n[0], Q, "30305-04.htm", "30305-04.htm");
    drain(&mut rx);
    kill_mob(&mut w, NPC_OID + 100, 27022, 21, 0);
    assert!(said(&drain(&mut rx), "Send my soul to Lich King Icarus..."));
    talk_page!(w, rx, n[0], Q, "30305-06.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00171_acts_of_evil() {
    const Q: &str = "Q00171_ActsOfEvil";
    let items: Vec<(i32, &str, bool)> = (4239..=4249).map(|id| (id, "Item", true)).collect();
    let (mut w, mut rx, n) = setup(27, &items, &[30381, 30207, 30420, 30437, 30425, 30617]);
    talk_page!(w, rx, n[0], Q, "30381-01.htm");
    event_page!(w, rx, n[0], Q, "30381-02.htm", "30381-02.htm");
    talk_page!(w, rx, n[1], Q, "30207-01.htm");
    event_page!(w, rx, n[1], Q, "30207-02.htm", "30207-02.htm");
    // Turek Orc 20496: 530000 / 1e6; the fifth mold brings a support troop.
    register_npc_vitals(&mut w, 27190, "Monster", 27, 100.0, 50.0);
    // Nothing can spawn at (0, 0), where the player stands.
    crate::game_loop::space::position::set_position(&mut w, PLAYER, (1, 0, 0));
    give(&mut w, 4239, 4);
    kill_mob(&mut w, NPC_OID + 100, 20496, 27, 530_000);
    assert_eq!(item_count(&w, PLAYER, 4239), 4);
    kill_mob(&mut w, NPC_OID + 101, 20496, 27, 529_999);
    assert_eq!(item_count(&w, PLAYER, 4239), 5);
    let troop = npcs_of(&mut w, 27190)[0];
    let hated = w.objects.get_component::<AggroList>(&troop).unwrap();
    assert!(hated.0.contains_key(&PLAYER), "the support troop attacks");
    advance_ticks(&mut w, 2_010);
    assert!(npcs_of(&mut w, 27190).is_empty(), "it leaves after 200 s");
    assert!(pvit(&w, PLAYER).dead, "the troop killed the player");
    bring_back_to_life(&mut w, PLAYER);
    give(&mut w, 4239, 15);
    talk_page!(w, rx, n[2], Q, "30420-01.htm");
    talk_page!(w, rx, n[1], Q, "30207-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "30381-03.htm");
    event(&mut w, &mut rx, Q, "30381-04.htm");
    // Ranger reports: the first is certain, the rest at 20 %.
    add_test_npc(&mut w, NPC_OID + 110, 20062, "Monster", 27, 30, 0, 0);
    npc::npc_do_die(&mut w, NPC_OID + 110, PLAYER);
    assert_eq!(
        item_count(&w, PLAYER, 4241),
        1,
        "no roll for the first report"
    );
    for i in 0..3 {
        kill_mob(&mut w, NPC_OID + 111 + i, 20062, 27, 19);
    }
    talk_page!(w, rx, n[0], Q, "30381-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    kill_mob(&mut w, NPC_OID + 120, 20438, 27, 9);
    talk_page!(w, rx, n[0], Q, "30381-06.htm");
    event(&mut w, &mut rx, Q, "30381-07.htm");
    talk_page!(w, rx, n[4], Q, "30425-01.htm");
    talk_page!(w, rx, n[3], Q, "30437-01.htm");
    event(&mut w, &mut rx, Q, "30437-03.htm");
    talk_page!(w, rx, n[5], Q, "30617-01.htm");
    event(&mut w, &mut rx, Q, "30617-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    give(&mut w, 4249, 29);
    kill_mob(&mut w, NPC_OID + 130, 20066, 27, 0);
    assert_eq!(item_count(&w, PLAYER, 4249), 30);
    talk_page!(w, rx, n[5], Q, "30617-05.htm");
    talk_page!(w, rx, n[0], Q, "30381-08.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

// Q115 to Q127: story quests

/// Talk + button, then the page (both bypasses), for `npc_oid`.
fn talk_then(w: &mut World, rx: &mut Rx, npc_oid: i32, q: &str, ev: &str) -> Option<String> {
    talk(w, rx, npc_oid, q);
    event(w, rx, q, ev)
}

/// Marks a quest as completed that another one needs.
fn seed_completed(world: &mut World, quest: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(quest.to_string()).or_default().state = model::quest::state::COMPLETED;
}

/// A bypass from another client; the html it got back.
fn bypass_as(world: &mut World, client: u32, rx: &mut Rx, body: &str) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, client, body);
    last_html(&drain(rx))
}

#[test]
fn q00115_the_other_side_of_truth() {
    const Q: &str = "Q00115_TheOtherSideOfTruth";
    let items: Vec<(i32, &str, bool)> = (8079..=8082).map(|id| (id, "Item", true)).collect();
    // Rafforty, Misa, Sculpture 1, Kierre.
    let (mut w, mut rx, n) = setup(53, &items, &[32020, 32018, 32021, 32022]);
    talk_page!(w, rx, n[0], Q, "32020-01.htm");
    event_page!(w, rx, n[0], Q, "32020-02.htm", "32020-02.htm");
    talk_page!(w, rx, n[1], Q, "32018-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    assert_eq!(
        talk_then(&mut w, &mut rx, n[0], Q, "32020-05.htm"),
        Some(page(Q, "32020-05.htm", n[0]))
    );
    event(&mut w, &mut rx, Q, "32020-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[0], Q, "32020-11.htm");
    event(&mut w, &mut rx, Q, "32020-12.htm");
    talk_page!(w, rx, n[0], Q, "32020-13.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_then(&mut w, &mut rx, n[1], Q, "32018-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    let quests = w
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    for other_sculpture in ["32077", "32078", "32079"] {
        quests
            .0
            .get_mut(Q)
            .unwrap()
            .vars
            .insert(other_sculpture.into(), "1".into());
    }
    give(&mut w, 8081, 1);
    talk_page!(w, rx, n[2], Q, "Sculpture-06.htm");
    // The sculpture spawns the suspicious man (at a fixed spot, out of the
    // player's sight here) for 4 s.
    register_npc_vitals(&mut w, 32019, "Folk", 70, 100.0, 50.0);
    event_page!(w, rx, n[2], Q, "Sculpture-04a.htm", "Sculpture-04.htm");
    assert_eq!(npcs_of(&mut w, 32019).len(), 1);
    advance_ticks(&mut w, 45);
    assert!(npcs_of(&mut w, 32019).is_empty(), "despawned after 4 s");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, n[3], Q, "32022-01.htm");
    event(&mut w, &mut rx, Q, "32022-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    talk_page!(w, rx, n[0], Q, "32020-15.htm");
    event(&mut w, &mut rx, Q, "32020-16.htm");
    let adena = item_count(&w, PLAYER, 57);
    event_page!(w, rx, n[0], Q, "32020-18.htm", "32020-18.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 115673);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00115_low_level_is_turned_away() {
    const Q: &str = "Q00115_TheOtherSideOfTruth";
    let (mut w, mut rx, n) = setup(52, &[], &[32020]);
    talk_page!(w, rx, n[0], Q, "32020-00.htm");
    event(&mut w, &mut rx, Q, "32020-02.htm");
    assert!(!quest_started(&w, PLAYER, Q));
}

#[test]
fn q00116_beyond_the_hills_of_winter() {
    const Q: &str = "Q00116_BeyondTheHillsOfWinter";
    let (mut w, mut rx, n) = setup(
        30,
        &[
            (1833, "Bandage", false),
            (5589, "Energy Stone", false),
            (1661, "Thief Key", false),
            (8098, "Goods", true),
        ],
        &[30535, 32052],
    );
    talk_page!(w, rx, n[0], Q, "30535-00.htm");
    set_race(&mut w, DWARF);
    talk_page!(w, rx, n[0], Q, "30535-01.htm");
    event_page!(w, rx, n[0], Q, "30535-02.htm", "30535-02.htm");
    talk_page!(w, rx, n[0], Q, "30535-04.htm");
    give(&mut w, 1833, 20);
    give(&mut w, 5589, 5);
    give(&mut w, 1661, 10);
    talk_page!(w, rx, n[0], Q, "30535-03.htm");
    // Closing this window costs nothing.
    talk_page!(w, rx, n[0], Q, "30535-03.htm");
    event_page!(w, rx, n[0], Q, "30535-05.htm", "30535-05.htm");
    assert_eq!(
        [1833, 5589, 1661].map(|item| item_count(&w, PLAYER, item)),
        [0; 3]
    );
    assert_eq!(item_count(&w, PLAYER, 8098), 1);
    talk_page!(w, rx, n[1], Q, "32052-00.htm");
    let adena = item_count(&w, PLAYER, 57);
    event_page!(w, rx, n[1], Q, "adena", "32052-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 16500);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00117_the_ocean_of_distant_stars() {
    const Q: &str = "Q00117_TheOceanOfDistantStars";
    let (mut w, mut rx, n) = setup(
        39,
        &[(8495, "Grey Star", true), (8488, "Engraved Hammer", true)],
        &[32053, 32055, 32052, 32076, 32054],
    );
    talk_page!(w, rx, n[0], Q, "32053-01.htm");
    event(&mut w, &mut rx, Q, "32053-02.htm");
    talk_then(&mut w, &mut rx, n[1], Q, "32055-02.htm");
    talk_then(&mut w, &mut rx, n[2], Q, "32052-02.htm");
    talk_then(&mut w, &mut rx, n[0], Q, "32053-04.htm");
    talk_then(&mut w, &mut rx, n[3], Q, "32076-02.htm");
    assert_eq!(item_count(&w, PLAYER, 8488), 1);
    talk_then(&mut w, &mut rx, n[0], Q, "32053-06.htm");
    talk_then(&mut w, &mut rx, n[2], Q, "32052-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    // 20 % (`chance >= random`): 200_001 misses, 200_000 hits (and is the limit of 1).
    kill_mob(&mut w, NPC_OID + 100, 22023, 40, 200_001);
    assert_eq!(item_count(&w, PLAYER, 8495), 0);
    kill_mob(&mut w, NPC_OID + 101, 22023, 40, 200_000);
    assert_eq!(item_count(&w, PLAYER, 8495), 1);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_then(&mut w, &mut rx, n[2], Q, "32052-06.htm");
    talk_then(&mut w, &mut rx, n[1], Q, "32055-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, n[4], Q, "32054-01.htm");
    event(&mut w, &mut rx, Q, "32054-03.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

/// The academy pair: an apprentice (the test player) and its online sponsor
/// (3002, client 2) both at Pinter / Newyear.
fn academy(level: i32, items: &[(i32, &str, bool)], npc: i32) -> (World, Rx, Rx, i32) {
    let (mut w, rx, n) = setup(level, items, &[npc]);
    let rx2 = ingame_player(&mut w, 2, 3002, 40, 0, 0);
    {
        let p = w.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        p.pledge_type = -1;
        p.sponsor = 3002;
    }
    w.objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .apprentice = PLAYER;
    (w, rx, rx2, n[0])
}

#[test]
fn q00118_to_lead_and_be_led_sponsor_pays_and_the_heavy_set_is_given() {
    const Q: &str = "Q00118_ToLeadAndBeLed";
    let mut items: Vec<(i32, &str, bool)> = vec![
        (8062, "Blood", true),
        (8063, "Leg", true),
        (1458, "Crystal D", false),
    ];
    items.extend((7850..=7859).map(|id| (id, "Clan Oath", false)));
    let (mut w, mut rx, mut rx2, pinter) = academy(19, &items, 30298);
    talk_page!(w, rx, pinter, Q, "30298-01.htm");
    event_page!(w, rx, pinter, Q, "30298-03.htm", "30298-03.htm");
    talk_page!(w, rx, pinter, Q, "30298-04.html");
    give(&mut w, 8062, 9);
    kill_mob(&mut w, NPC_OID + 100, 20919, 20, 0);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, pinter, Q, "30298-05.html");
    event_page!(w, rx, pinter, Q, "30298-05d.html", "30298-05d.html");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    // The sponsor is near: the apprentice is told to wait for them.
    talk_page!(w, rx, pinter, Q, "30298-07.html");

    // The sponsor's side: talk (sets the NPC), then the chooser's sponsor link.
    bypass_as(&mut w, 2, &mut rx2, &format!("npc_{pinter}_Script {Q}"));
    assert_eq!(
        bypass_as(&mut w, 2, &mut rx2, &format!("Script {Q} sponsor")),
        Some(page(Q, "30298-08.html", pinter))
    );
    assert_eq!(
        bypass_as(&mut w, 2, &mut rx2, &format!("Script {Q} 30298-10.html")),
        Some(page(Q, "30298-11.html", pinter)),
        "no crystals"
    );
    inventory::add_inventory_item(&mut w, 3002, 1458, 922).unwrap();
    assert_eq!(
        bypass_as(&mut w, 2, &mut rx2, &format!("Script {Q} 30298-10.html")),
        Some(page(Q, "30298-10.html", pinter))
    );
    assert_eq!(item_count(&w, 3002, 1458), 0);
    assert_eq!(
        quest_cond(&w, PLAYER, Q),
        Some(6),
        "the apprentice advances"
    );

    talk_page!(w, rx, pinter, Q, "30298-15.html");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    give(&mut w, 8063, 7);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    kill_mob(&mut w, NPC_OID + 101, 20927, 20, 0);
    assert_eq!(
        quest_cond(&w, PLAYER, Q),
        Some(8),
        "a party does not stop the drop"
    );
    talk_page!(w, rx, pinter, Q, "30298-17.html");
    for id in [7850, 7851, 7852, 7853] {
        assert_eq!(item_count(&w, PLAYER, id), 1, "heavy set {id}");
    }
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00118_needs_an_academy_member_with_a_sponsor() {
    const Q: &str = "Q00118_ToLeadAndBeLed";
    let (mut w, mut rx, n) = setup(19, &[], &[30298]);
    talk_page!(w, rx, n[0], Q, "30298-02.htm");
}

#[test]
fn ctx_batch2_reads_sponsor_apprentice_pledge_type_and_quest_state() {
    let (mut w, _rx, _rx2, _) = academy(19, &[], 30298);
    seed_completed(&mut w, "Q00123_TheLeaderAndTheFollower");
    let script = w.quests.clone().by_name("Q00118_ToLeadAndBeLed").unwrap();
    let ctx = quests::QuestCtx::new_for_test(&mut w, 1, PLAYER, 0, script);
    assert_eq!(ctx.sponsor(), 3002);
    assert_eq!(ctx.apprentice(), 0);
    assert_eq!(ctx.pledge_type(), -1);
    assert_eq!(ctx.online_player(3002), Some(3002));
    assert_eq!(ctx.online_player(4242), None);
    assert!(!ctx.is_in_party());
    assert_eq!(
        ctx.other_quest_state("Q00123_TheLeaderAndTheFollower"),
        Some(model::quest::state::COMPLETED)
    );
    assert_eq!(ctx.other_quest_state("Q00118_ToLeadAndBeLed"), None);
}

#[test]
fn q00123_the_leader_and_the_follower_robe_set() {
    const Q: &str = "Q00123_TheLeaderAndTheFollower";
    let mut items: Vec<(i32, &str, bool)> = vec![
        (8549, "Blood", true),
        (8550, "Leg", true),
        (1458, "Crystal D", false),
    ];
    items.extend((7850..=7859).map(|id| (id, "Clan Oath", false)));
    let (mut w, mut rx, mut rx2, newyear) = academy(19, &items, 31961);
    seed_completed(&mut w, "Q00118_ToLeadAndBeLed");
    talk_page!(w, rx, newyear, Q, "31961-02a.html");
    let q = w
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.remove("Q00118_ToLeadAndBeLed");
    talk_page!(w, rx, newyear, Q, "31961-01.htm");
    event(&mut w, &mut rx, Q, "31961-03.htm");
    give(&mut w, 8549, 9);
    // 70 % (`chance >= random`): 700_001 misses, 700_000 hits.
    kill_mob(&mut w, NPC_OID + 100, 27321, 20, 700_001);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    kill_mob(&mut w, NPC_OID + 101, 27321, 20, 700_000);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk(&mut w, &mut rx, newyear, Q);
    event_page!(w, rx, newyear, Q, "31961-05f.html", "31961-05f.html");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    bypass_as(&mut w, 2, &mut rx2, &format!("npc_{newyear}_Script {Q}"));
    inventory::add_inventory_item(&mut w, 3002, 1458, 771).unwrap();
    assert_eq!(
        bypass_as(&mut w, 2, &mut rx2, &format!("Script {Q} 31961-10.html")),
        Some(page(Q, "31961-10.html", newyear))
    );
    talk_page!(w, rx, newyear, Q, "31961-15.html");
    give(&mut w, 8550, 7);
    kill_mob(&mut w, NPC_OID + 102, 27322, 20, 0);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, newyear, Q, "31961-17.html");
    for id in [7850, 7857, 7858, 7859] {
        assert_eq!(item_count(&w, PLAYER, id), 1, "robe set {id}");
    }
}

#[test]
fn q00119_last_imperial_prince() {
    const Q: &str = "Q00119_LastImperialPrince";
    let (mut w, mut rx, n) = setup(74, &[(7262, "Antique Brooch", true)], &[31453, 32009]);
    talk_page!(w, rx, n[0], Q, "31453-00a.htm");
    event_page!(w, rx, n[0], Q, "31453-04.htm", "31453-04b.htm");
    give(&mut w, 7262, 1);
    talk_page!(w, rx, n[0], Q, "31453-01.htm");
    event_page!(w, rx, n[0], Q, "31453-04.htm", "31453-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, n[1], Q, "32009-01.htm");
    event_page!(w, rx, n[1], Q, "32009-02.htm", "32009-02.htm");
    event(&mut w, &mut rx, Q, "32009-03.htm");
    talk_page!(w, rx, n[0], Q, "31453-05.htm");
    event(&mut w, &mut rx, Q, "31453-07.htm");
    assert!(quest_completed(&w, PLAYER, Q));
    talk_page!(w, rx, n[0], Q, "31453-00b.htm");
}

#[test]
fn q00120_pavels_last_research() {
    const Q: &str = "Q00120_PavelsLastResearch";
    let mut items: Vec<(i32, &str, bool)> = (8058..=8060)
        .chain(8290..=8292)
        .map(|id| (id, "Item", true))
        .collect();
    items.push((854, "Earring of Binding", false));
    // Stones, Yumi, Wendy, Weather 1.
    let (mut w, mut rx, n) = setup(50, &items, &[32046, 32041, 32047, 32042]);
    talk_page!(w, rx, n[0], Q, "32046-00.htm");
    seed_completed(&mut w, "Q00114_ResurrectionOfAnOldManager");
    talk_page!(w, rx, n[0], Q, "32046-01.htm");
    event_page!(w, rx, n[0], Q, "32046-06.htm", "32046-06.htm");
    event(&mut w, &mut rx, Q, "32046-08.htm");
    talk_page!(w, rx, n[1], Q, "32041-01.htm");
    event(&mut w, &mut rx, Q, "32041-04.htm");
    talk_then(&mut w, &mut rx, n[2], Q, "32047-06.htm");
    talk_then(&mut w, &mut rx, n[0], Q, "32046-12.htm");
    assert_eq!(item_count(&w, PLAYER, 8290), 1, "flower");
    talk_then(&mut w, &mut rx, n[2], Q, "32047-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    // The north weather device: both switches, then the check.
    set_quest_cond(&mut w, PLAYER, Q, 10);
    talk_page!(w, rx, n[3], Q, "32042-01.htm");
    event_page!(w, rx, n[3], Q, "32042-06.htm", "32042-03.htm");
    event_page!(w, rx, n[3], Q, "w1_1", "32042-04.htm");
    event_page!(w, rx, n[3], Q, "w1_2", "32042-05.htm");
    event_page!(w, rx, n[3], Q, "32042-06.htm", "32042-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    assert_eq!(quest_var_int(&w, PLAYER, Q, "talk"), 0);
    // The end: the necklace for the Earring of Binding.
    set_quest_cond(&mut w, PLAYER, Q, 25);
    give(&mut w, 8292, 1);
    talk_page!(w, rx, n[1], Q, "32041-26.htm");
    event(&mut w, &mut rx, Q, "32041-32.htm");
    assert_eq!(item_count(&w, PLAYER, 854), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00121_pavel_the_giant_and_q00122_ominous_news() {
    const Q121: &str = "Q00121_PavelTheGiant";
    let (mut w, mut rx, n) = setup(46, &[], &[31961, 32041]);
    talk_page!(w, rx, n[0], Q121, "31961-1.htm");
    event(&mut w, &mut rx, Q121, "31961-2.htm");
    talk_page!(w, rx, n[0], Q121, "31961-2a.htm");
    talk_page!(w, rx, n[1], Q121, "32041-1.htm");
    let exp = w.objects.get_component::<Player>(&PLAYER).unwrap().exp;
    event(&mut w, &mut rx, Q121, "32041-2.htm");
    assert_eq!(
        w.objects.get_component::<Player>(&PLAYER).unwrap().exp - exp,
        10_000
    );
    assert!(quest_completed(&w, PLAYER, Q121));

    const Q122: &str = "Q00122_OminousNews";
    let (mut w, mut rx, n) = setup(20, &[], &[31979, 32017]);
    talk_page!(w, rx, n[0], Q122, "31979-02.htm");
    event(&mut w, &mut rx, Q122, "31979-03.htm");
    talk_page!(w, rx, n[1], Q122, "32017-01.htm");
    let adena = item_count(&w, PLAYER, 57);
    event(&mut w, &mut rx, Q122, "32017-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 1695);
    assert!(quest_completed(&w, PLAYER, Q122));
}

#[test]
fn q00124_meeting_the_elroki() {
    const Q: &str = "Q00124_MeetingTheElroki";
    let (mut w, mut rx, n) = setup(
        75,
        &[(8778, "Egg", true)],
        &[32113, 32114, 32115, 32117, 32118],
    );
    talk_page!(w, rx, n[0], Q, "32113-01.htm");
    event(&mut w, &mut rx, Q, "32113-03.htm");
    event(&mut w, &mut rx, Q, "32113-04.htm");
    talk_then(&mut w, &mut rx, n[1], Q, "32114-02.htm");
    talk_then(&mut w, &mut rx, n[2], Q, "32115-04.htm");
    talk_page!(w, rx, n[3], Q, "32117-01.htm");
    event(&mut w, &mut rx, Q, "32117-02.htm");
    talk_page!(w, rx, n[3], Q, "32117-02.htm");
    event(&mut w, &mut rx, Q, "32117-03.htm");
    talk_then(&mut w, &mut rx, n[4], Q, "32118-02.htm");
    assert_eq!(item_count(&w, PLAYER, 8778), 1);
    talk_page!(w, rx, n[2], Q, "32115-05.htm");
    assert!(quest_completed(&w, PLAYER, Q));
    talk_page!(w, rx, n[2], Q, "32115-06.htm");
}

#[test]
fn q00125_the_name_of_evil_1() {
    const Q: &str = "Q00125_TheNameOfEvil1";
    let items: Vec<(i32, &str, bool)> = (8779..=8782).map(|id| (id, "Item", true)).collect();
    let (mut w, mut rx, n) = setup(76, &items, &[32114, 32117, 32119, 32120, 32121]);
    talk_page!(w, rx, n[0], Q, "32114-00.htm");
    seed_completed(&mut w, "Q00124_MeetingTheElroki");
    talk_page!(w, rx, n[0], Q, "32114-01.htm");
    event(&mut w, &mut rx, Q, "32114-05.htm");
    event(&mut w, &mut rx, Q, "32114-09.htm");
    assert_eq!(item_count(&w, PLAYER, 8782), 1, "gazkh fragment");
    talk_then(&mut w, &mut rx, n[1], Q, "32117-08.htm");
    give(&mut w, 8779, 1);
    give(&mut w, 8780, 2);
    // Ornithomimus: getRandom(1000) < 50.
    kill_mob(&mut w, NPC_OID + 100, 22200, 76, 50);
    assert_eq!(item_count(&w, PLAYER, 8779), 1);
    kill_mob(&mut w, NPC_OID + 101, 22200, 76, 49);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, n[1], Q, "32117-10.htm");
    // Closing this window costs nothing.
    talk_page!(w, rx, n[1], Q, "32117-10.htm");
    event(&mut w, &mut rx, Q, "32117-14.htm");
    assert_eq!(
        [8779, 8780].map(|item| item_count(&w, PLAYER, item)),
        [0, 0]
    );
    talk_page!(w, rx, n[2], Q, "32119-01.htm");
    event(&mut w, &mut rx, Q, "32119-14.htm");
    talk_then(&mut w, &mut rx, n[3], Q, "32120-15.htm");
    talk_then(&mut w, &mut rx, n[4], Q, "32121-16.htm");
    assert_eq!(item_count(&w, PLAYER, 8781), 1, "epitaph");
    talk_page!(w, rx, n[0], Q, "32114-12.htm");
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00126_the_name_of_evil_2_songs() {
    const Q: &str = "Q00126_TheNameOfEvil2";
    let (mut w, mut rx, n) = setup(
        77,
        &[(8783, "Bone Powder", true), (729, "EWA", false)],
        &[32115, 32122, 32114],
    );
    talk_page!(w, rx, n[0], Q, "32115-04.htm");
    seed_completed(&mut w, "Q00125_TheNameOfEvil1");
    talk_page!(w, rx, n[0], Q, "32115-01.htm");
    event(&mut w, &mut rx, Q, "32115-05.htm");
    talk_page!(w, rx, n[0], Q, "32115-11.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // Song one at the warrior's grave.
    set_quest_cond(&mut w, PLAYER, Q, 14);
    talk_page!(w, rx, n[1], Q, "32122-24.htm");
    for (ev, p) in [
        ("DOOne", "32122-26.htm"),
        ("MIOne", "32122-30.htm"),
        ("FAOne", "32122-34.htm"),
        ("SOLOne", "32122-38.htm"),
    ] {
        event_page!(w, rx, n[1], Q, ev, p);
    }
    event_page!(w, rx, n[1], Q, "FA_2One", "32122-42.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    for ev in ["FATwo", "SOLTwo", "TITwo", "SOL_2Two"] {
        event(&mut w, &mut rx, Q, ev);
    }
    event_page!(w, rx, n[1], Q, "FA_2Two", "32122-63.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16));
    assert_eq!(quest_var_int(&w, PLAYER, Q, "FA_2"), 0);
    // The end.
    set_quest_cond(&mut w, PLAYER, Q, 23);
    talk_page!(w, rx, n[2], Q, "32114-04.htm");
    event(&mut w, &mut rx, Q, "32114-09.htm");
    assert_eq!(item_count(&w, PLAYER, 729), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00127_kamael_a_window_to_the_future() {
    const Q: &str = "Q00127_KamaelAWindowToTheFuture";
    let items: Vec<(i32, &str, bool)> = (8939..=8944).map(|id| (id, "Mark", true)).collect();
    let (mut w, mut rx, n) = setup(
        1,
        &items,
        &[31350, 30187, 32092, 31288, 30862, 30113, 30756],
    );
    talk_page!(w, rx, n[0], Q, "31350-01.htm");
    event(&mut w, &mut rx, Q, "31350-04.htm");
    assert_eq!(item_count(&w, PLAYER, 8939), 1);
    talk_page!(w, rx, n[1], Q, "30187-01.htm");
    event(&mut w, &mut rx, Q, "30187-06.htm");
    event(&mut w, &mut rx, Q, "30187-08.htm");
    talk_then(&mut w, &mut rx, n[2], Q, "32092-05.htm");
    talk_then(&mut w, &mut rx, n[3], Q, "31288-04.htm");
    talk_then(&mut w, &mut rx, n[4], Q, "30862-04.htm");
    talk_then(&mut w, &mut rx, n[5], Q, "30113-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, n[6], Q, "30756-01.htm");
    // The slideshow: no page, the ExShowSlideshowKamael packet.
    drain(&mut rx);
    bypass_from_open_page(&mut w, 1, &format!("Script {Q} kamaelstory"));
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| is_ex(p, server_packets::opcodes::EX_SHOW_SLIDESHOW_KAMAEL))
    );
    assert_eq!(last_html(&pkts), None);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    event(&mut w, &mut rx, Q, "30756-05.htm");
    talk_page!(w, rx, n[0], Q, "31350-05.htm");
    let adena = item_count(&w, PLAYER, 57);
    event(&mut w, &mut rx, Q, "31350-06.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 0);
    for id in 8939..=8944 {
        assert_eq!(item_count(&w, PLAYER, id), 0);
    }
    assert!(quest_completed(&w, PLAYER, Q));
}
