//! Tests of quests 330 and 363 to 379.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, setup, talk_page};
use super::*;

fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn take(world: &mut World, item: i32) {
    let count = item_count(world, PLAYER, item);
    inventory::take_items(world, 1, PLAYER, item, count);
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

#[test]
fn q00330_adept_of_taste() {
    const Q: &str = "Q00330_AdeptOfTaste";
    let quest = (1420..=1451).collect::<Vec<_>>();
    let (mut w, mut rx, n) = setup(
        24,
        &items(quest, &[1455, 1456, 1457]),
        &[30469, 30062, 30073, 30078, 30067, 30069, 30461],
    );
    let (jonas, sonia, jacob, pano, glyvka, rollant, mirien) =
        (n[0], n[1], n[2], n[3], n[4], n[5], n[6]);
    talk_page!(w, rx, jonas, Q, "30469-02.htm");
    event_page!(w, rx, jonas, Q, "30469-03.htm", "30469-03.htm");
    talk_page!(w, rx, jonas, Q, "30469-04.htm");
    // Sonia: white roots make the special sap.
    talk_page!(w, rx, sonia, Q, "30062-01.htm");
    kill_with(&mut w, 20154, &[69]);
    kill_with(&mut w, 20154, &[70]);
    assert_eq!(
        (item_count(&w, PLAYER, 1422), item_count(&w, PLAYER, 1423)),
        (1, 1)
    );
    give(&mut w, 1423, 39);
    talk_page!(w, rx, sonia, Q, "30062-06.htm");
    assert_eq!(item_count(&w, PLAYER, 1425), 1, "white sap");
    talk_page!(w, rx, sonia, Q, "30062-07.htm");
    // Jacob: plain honey from the page.
    talk_page!(w, rx, jacob, Q, "30073-01.htm");
    kill_with(&mut w, 20204, &[79]);
    assert_eq!(item_count(&w, PLAYER, 1427), 1, "nectar");
    event_page!(w, rx, jacob, Q, "30073-05.htm", "30073-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1429), item_count(&w, PLAYER, 1426)),
        (1, 0),
        "honey"
    );
    // Pano and Rollant.
    talk_page!(w, rx, pano, Q, "30078-01.htm");
    kill_with(&mut w, 20147, &[]);
    give(&mut w, 1432, 29);
    talk_page!(w, rx, pano, Q, "30078-03.htm");
    talk_page!(w, rx, rollant, Q, "30069-01.htm");
    kill_with(&mut w, 20265, &[0, 76]);
    assert_eq!(item_count(&w, PLAYER, 1440), 2);
    give(&mut w, 1440, 28);
    talk_page!(w, rx, rollant, Q, "30069-03.htm");
    // Glyvka: plain moss.
    talk_page!(w, rx, glyvka, Q, "30067-01.htm");
    kill_with(&mut w, 20228, &[0]);
    assert_eq!(item_count(&w, PLAYER, 1435), 1, "green moss");
    event_page!(w, rx, glyvka, Q, "30067-05.htm", "30067-05.htm");
    // One special ingredient; the coin says the better dish.
    w.force_rolls([0]);
    talk_page!(w, rx, jonas, Q, "30469-05t3.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1444), item_count(&w, PLAYER, 1420)),
        (1, 0),
        "dish 3"
    );
    talk_page!(w, rx, jonas, Q, "30469-06.htm");
    talk_page!(w, rx, mirien, Q, "30461-02t3.htm");
    talk_page!(w, rx, mirien, Q, "30461-04.htm");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, jonas, Q, "30469-06t3.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 1455)),
        (6490, 1),
        "the salad recipe"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00363_sorrowful_sound_of_flute() {
    const Q: &str = "Q00363_SorrowfulSoundOfFlute";
    let (mut w, mut rx, n) = setup(
        15,
        &items([4318, 4319, 4320], &[4420]),
        &[30956, 30595, 30959],
    );
    let (nanarin, opix, barbado) = (n[0], n[1], n[2]);
    talk_page!(w, rx, nanarin, Q, "30956-01.htm");
    event_page!(w, rx, nanarin, Q, "30956-02.htm", "30956-02.htm");
    event_page!(w, rx, nanarin, Q, "30956-06.htm", "30956-06.htm");
    assert_eq!(item_count(&w, PLAYER, 4319), 0, "no flute at cond 1");
    talk_page!(w, rx, opix, Q, "30595-01.htm");
    talk_page!(w, rx, nanarin, Q, "30956-04.htm");
    event_page!(w, rx, nanarin, Q, "30956-06.htm", "30956-06.htm");
    assert_eq!(item_count(&w, PLAYER, 4319), 1, "the flute");
    talk_page!(w, rx, barbado, Q, "30959-02.htm");
    talk_page!(w, rx, barbado, Q, "30959-03.htm");
    talk_page!(w, rx, nanarin, Q, "30956-09.htm");
    assert_eq!(item_count(&w, PLAYER, 4420), 1, "Theme of Solitude");
    assert!(done(&w, Q));
}

#[test]
fn q00364_jovial_accordion() {
    const Q: &str = "Q00364_JovialAccordion";
    let (mut w, mut rx, n) = setup(
        15,
        &items([4321, 4322, 4323, 4324], &[4421]),
        &[30959, 30957, 30960, 30961, 30060, 30075],
    );
    let (barbado, swan, beer, cloth, sabrin, xaber) = (n[0], n[1], n[2], n[3], n[4], n[5]);
    talk_page!(w, rx, barbado, Q, "30959-01.htm");
    event_page!(w, rx, barbado, Q, "30959-02.htm", "30959-02.htm");
    talk_page!(w, rx, swan, Q, "30957-01.htm");
    event_page!(w, rx, swan, Q, "30957-02.htm", "30957-02.htm");
    talk_page!(w, rx, beer, Q, "30960-01.htm");
    w.force_rolls([0]);
    event_page!(w, rx, beer, Q, "30960-04.htm", "30960-02.htm");
    talk_page!(w, rx, cloth, Q, "30961-01.htm");
    w.force_rolls([1]);
    event_page!(w, rx, cloth, Q, "30961-04.htm", "30961-04.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4321), item_count(&w, PLAYER, 4322)),
        (1, 0),
        "beer found, clothes not"
    );
    talk_page!(w, rx, swan, Q, "30957-03.htm");
    talk_page!(w, rx, xaber, Q, "30075-02.htm");
    talk_page!(w, rx, sabrin, Q, "30060-01.htm");
    talk_page!(w, rx, swan, Q, "30957-05.htm");
    talk_page!(w, rx, barbado, Q, "30959-04.htm");
    assert_eq!(item_count(&w, PLAYER, 4421), 1, "Echo");
    assert!(done(&w, Q));
}

#[test]
fn q00365_devils_legacy() {
    const Q: &str = "Q00365_DevilsLegacy";
    let (mut w, mut rx, n) = setup(39, &items([5873], &[955, 1881]), &[30095, 30092]);
    let (randolf, collob) = (n[0], n[1]);
    talk_page!(w, rx, randolf, Q, "30095-01.htm");
    event_page!(w, rx, randolf, Q, "30095-02.htm", "30095-02.htm");
    kill_with(&mut w, 20836, &[359_999]);
    kill_with(&mut w, 20836, &[999_999]);
    assert_eq!(item_count(&w, PLAYER, 5873), 1);
    talk_page!(w, rx, collob, Q, "30092-01.htm");
    event_page!(w, rx, collob, Q, "30092-05.htm", "30092-03.htm");
    give(&mut w, 57, 600);
    w.force_rolls([0, 0]);
    event_page!(w, rx, collob, Q, "30092-05.htm", "30092-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 955), adena_of(&w, PLAYER)),
        (1, 0),
        "a scroll for 600 adena"
    );
    // A poisoned chest: Collob opens no more until the next one drops.
    give(&mut w, 57, 1200);
    give(&mut w, 5873, 1);
    w.force_rolls([99, 0]);
    event_page!(w, rx, collob, Q, "30092-05.htm", "30092-06.htm");
    give(&mut w, 5873, 1);
    talk_page!(w, rx, collob, Q, "30092-04.htm");
    event_page!(w, rx, collob, Q, "30092-05.htm", "30092-04.htm");
    kill_with(&mut w, 20836, &[0]);
    talk_page!(w, rx, collob, Q, "30092-01.htm");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, randolf, Q, "30095-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 2 * 400 + 4670);
    event_page!(w, rx, randolf, Q, "30095-06.htm", "30095-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00366_and_q00368_hunts() {
    let (mut w, mut rx, n) = setup(48, &items([5874, 5881], &[]), &[30111, 30926]);
    let (dieter, restina) = (n[0], n[1]);
    const Q366: &str = "Q00366_SilverHairedShaman";
    talk_page!(w, rx, dieter, Q366, "30111-1.htm");
    event_page!(w, rx, dieter, Q366, "30111-2.htm", "30111-2.htm");
    kill_with(&mut w, 20986, &[55, 0]);
    kill_with(&mut w, 20986, &[56]);
    assert_eq!(item_count(&w, PLAYER, 5874), 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, dieter, Q366, "30111-4.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 12570);
    const Q368: &str = "Q00368_TrespassingIntoTheHolyGround";
    talk_page!(w, rx, restina, Q368, "30926-01.htm");
    event_page!(w, rx, restina, Q368, "30926-02.htm", "30926-02.htm");
    kill_with(&mut w, 20795, &[769_999]);
    kill_with(&mut w, 20795, &[770_000]);
    give(&mut w, 5881, 9);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, restina, Q368, "30926-04.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 250 * 10 + 5730);
}

/// Every hit on Catherok may charge the lamp one step or break it.
#[test]
fn q00367_electrifying_recharge() {
    const Q: &str = "Q00367_ElectrifyingRecharge";
    let (mut w, mut rx, n) = setup(
        37,
        &items([5875, 5876, 5877, 5878, 5879, 5880], &[4445]),
        &[30673],
    );
    register_npc(&mut w, 21035, "Monster", 40);
    add_test_npc(&mut w, NPC_OID + 50, 21035, "Monster", 40, 30, 0, 0);
    let hit_catherok = |w: &mut World, roll: i32| {
        w.force_rolls([roll]);
        quests::notify_attack(w, PLAYER, NPC_OID + 50, 21035, None, false);
    };
    talk_page!(w, rx, n[0], Q, "30673-01.htm");
    event_page!(w, rx, n[0], Q, "30673-03.htm", "30673-03.htm");
    talk_page!(w, rx, n[0], Q, "30673-03.htm");
    hit_catherok(&mut w, 2);
    assert_eq!(item_count(&w, PLAYER, 5875), 1, "most hits do nothing");
    hit_catherok(&mut w, 0);
    assert_eq!(
        (item_count(&w, PLAYER, 5876), item_count(&w, PLAYER, 5875)),
        (1, 0)
    );
    talk_page!(w, rx, n[0], Q, "30673-04.htm");
    event_page!(w, rx, n[0], Q, "30673-09.htm", "30673-09.htm");
    assert_eq!(
        item_count(&w, PLAYER, 5876),
        1,
        "the player keeps the charge"
    );
    hit_catherok(&mut w, 1);
    assert_eq!(
        (item_count(&w, PLAYER, 5876), item_count(&w, PLAYER, 5880)),
        (0, 1),
        "a broken lamp"
    );
    talk_page!(w, rx, n[0], Q, "30673-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5880), item_count(&w, PLAYER, 5875)),
        (0, 1),
        "a new lamp"
    );
    for _ in 0..4 {
        hit_catherok(&mut w, 0);
    }
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 5879)),
        (Some(2), 1),
        "the full lamp"
    );
    w.force_rolls([13]);
    talk_page!(w, rx, n[0], Q, "30673-06.htm");
    assert_eq!(item_count(&w, PLAYER, 4445), 1, "a dye");
    event_page!(w, rx, n[0], Q, "30673-07.htm", "30673-07.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 5875)),
        (Some(1), 1),
        "another round"
    );
}

/// First 50 shards of each kind, then 200.
#[test]
fn q00369_collector_of_jewels() {
    const Q: &str = "Q00369_CollectorOfJewels";
    let (mut w, mut rx, n) = setup(25, &items([5882, 5883], &[]), &[30376]);
    talk_page!(w, rx, n[0], Q, "30376-02.htm");
    event_page!(w, rx, n[0], Q, "30376-03.htm", "30376-03.htm");
    give(&mut w, 5882, 50);
    give(&mut w, 5883, 49);
    kill_with(&mut w, 20616, &[600_001]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, n[0], Q, "30376-04.htm");
    kill_with(&mut w, 20616, &[600_000]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30376-05.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 5882)),
        (12500, 0)
    );
    event_page!(w, rx, n[0], Q, "30376-07.htm", "30376-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    give(&mut w, 5882, 200);
    give(&mut w, 5883, 199);
    kill_with(&mut w, 20747, &[850_000]);
    assert_eq!(
        (item_count(&w, PLAYER, 5883), quest_cond(&w, PLAYER, Q)),
        (200, Some(4))
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30376-10.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 63500);
    assert!(done(&w, Q));
}

#[test]
fn q00371_shrieks_of_ghosts() {
    const Q: &str = "Q00371_ShrieksOfGhosts";
    let (mut w, mut rx, n) = setup(59, &items([5903, 6002], &[6003, 6004]), &[30867, 30929]);
    let (reva, patrin) = (n[0], n[1]);
    talk_page!(w, rx, reva, Q, "30867-02.htm");
    event_page!(w, rx, reva, Q, "30867-03.htm", "30867-03.htm");
    talk_page!(w, rx, reva, Q, "30867-06.htm");
    kill_with(&mut w, 20818, &[379]);
    kill_with(&mut w, 20824, &[579]);
    kill_with(&mut w, 20820, &[560]);
    assert_eq!(
        (item_count(&w, PLAYER, 5903), item_count(&w, PLAYER, 6002)),
        (1, 1)
    );
    talk_page!(w, rx, reva, Q, "30867-05.htm");
    talk_page!(w, rx, patrin, Q, "30929-01.htm");
    w.force_rolls([31]);
    event_page!(w, rx, patrin, Q, "APPR", "30929-04.htm");
    assert_eq!(item_count(&w, PLAYER, 6004), 1);
    event_page!(w, rx, patrin, Q, "APPR", "30929-02.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, reva, Q, "30867-07.htm", "30867-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 8000);
    event_page!(w, rx, reva, Q, "30867-10.htm", "30867-10.htm");
    assert!(done(&w, Q));
}

/// The killer counts once, like every other member with the quest.
#[test]
fn q00371_every_party_member_has_the_same_chance() {
    const Q: &str = "Q00371_ShrieksOfGhosts";
    const MEMBER: i32 = 3002;
    const HALLATES_COMMANDER: i32 = 20824;
    let (mut w, _rx, _n) = setup(59, &items([5903, 6002], &[]), &[30867]);
    let _member_rx = ingame_player(&mut w, 2, MEMBER, 30, 0, 0);
    make_party(&mut w, &[PLAYER, MEMBER], LootRule::FindersKeepers);
    for player in [PLAYER, MEMBER] {
        seed_started(&mut w, player, Q, 1);
    }
    kill_with(&mut w, HALLATES_COMMANDER, &[1, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 5903), item_count(&w, MEMBER, 5903)),
        (0, 1)
    );
    kill_with(&mut w, HALLATES_COMMANDER, &[0, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 5903), item_count(&w, MEMBER, 5903)),
        (1, 1)
    );
}

#[test]
fn q00372_legacy_of_insolence() {
    const Q: &str = "Q00372_LegacyOfInsolence";
    let texts: Vec<i32> = (5966..=6001).collect();
    let (mut w, mut rx, n) = setup(
        59,
        &items(texts, &[5368, 5392, 5426, 5497, 5509, 5526]),
        &[30844, 30929],
    );
    let (walderal, patrin) = (n[0], n[1]);
    talk_page!(w, rx, walderal, Q, "30844-02.htm");
    event_page!(w, rx, walderal, Q, "30844-04.htm", "30844-04.htm");
    kill_with(&mut w, 20817, &[301_999]);
    kill_with(&mut w, 20817, &[302_000]);
    assert_eq!(item_count(&w, PLAYER, 5966), 1, "a red parchment");
    event_page!(w, rx, walderal, Q, "30844-07.htm", "30844-06.htm");
    event_page!(w, rx, walderal, Q, "0", "30844-07a.htm");
    for book in 5989..=6001 {
        give(&mut w, book, 1);
    }
    event_page!(w, rx, walderal, Q, "30844-07.htm", "30844-07.htm");
    w.force_rolls([79]);
    event_page!(w, rx, walderal, Q, "0", "30844-07-0.htm");
    assert_eq!(
        [5368, 5392, 5426, 5989].map(|i| item_count(&w, PLAYER, i)),
        [1, 1, 1, 0],
        "all three Dark Crystal recipes; the blueprints are gone"
    );
    talk_page!(w, rx, patrin, Q, "30929-01.htm");
    for epic in 5979..=5983 {
        give(&mut w, epic, 1);
    }
    w.force_rolls([85]);
    talk_page!(w, rx, patrin, Q, "30929-02.htm");
    assert_eq!(
        [5497, 5509, 5526, 5979].map(|i| item_count(&w, PLAYER, i)),
        [1, 1, 1, 0],
        "the Tallum parts"
    );
    event_page!(w, rx, walderal, Q, "30844-09.htm", "30844-09.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00373_supplier_of_reagents() {
    const Q: &str = "Q00373_SupplierOfReagents";
    let reagents: Vec<i32> = (6007..=6034).chain([5904, 6317, 6320]).collect();
    let (mut w, mut rx, n) = setup(57, &items(reagents, &[]), &[30166, 31149]);
    let (wesley, urn) = (n[0], n[1]);
    talk_page!(w, rx, wesley, Q, "30166-02.htm");
    event_page!(w, rx, wesley, Q, "30166-04.htm", "30166-04.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5904), item_count(&w, PLAYER, 6317)),
        (1, 1),
        "the mixing stone and manual"
    );
    // Lava wyrm: below 505 of 1000 a wyrm's blood, below 750 a lava stone.
    kill_with(&mut w, 21111, &[504]);
    kill_with(&mut w, 21111, &[749]);
    kill_with(&mut w, 21111, &[750]);
    assert_eq!(
        (item_count(&w, PLAYER, 6011), item_count(&w, PLAYER, 6012)),
        (1, 1)
    );
    talk_page!(w, rx, urn, Q, "31149-01.htm");
    event_page!(w, rx, urn, Q, "31149-02.htm", "31149-02.htm");
    event_page!(w, rx, urn, Q, "31149-03-6011.htm", "31149-04.htm");
    give(&mut w, 6011, 9);
    give(&mut w, 6017, 2);
    event_page!(w, rx, urn, Q, "31149-03-6011.htm", "31149-03-6011.htm");
    event_page!(w, rx, urn, Q, "31149-06-6017.htm", "31149-06-6017.htm");
    // The hottest mix fails from 20 of 100 and still uses the reagents.
    w.force_rolls([20]);
    event_page!(w, rx, urn, Q, "31149-12-3.htm", "31149-11.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 6011), item_count(&w, PLAYER, 6017)),
        (0, 1)
    );
    give(&mut w, 6011, 10);
    w.force_rolls([19]);
    event_page!(w, rx, urn, Q, "31149-12-3.htm", "31149-12-6021.htm");
    assert_eq!(item_count(&w, PLAYER, 6021), 5, "five dracoplasm");
    event_page!(w, rx, urn, Q, "31149-12-1.htm", "31149-13.htm");
    event_page!(w, rx, wesley, Q, "30166-09.htm", "30166-09.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00374_and_q00375_whisper_of_dreams() {
    const Q1: &str = "Q00374_WhisperOfDreamsPart1";
    const Q2: &str = "Q00375_WhisperOfDreamsPart2";
    let (mut w, mut rx, n) = setup(
        60,
        &items([5884, 5885, 5886, 5887, 5888, 5889], &[5486, 5348]),
        &[30515, 30557],
    );
    let (manakia, torai) = (n[0], n[1]);
    talk_page!(w, rx, manakia, Q1, "30515-02.htm");
    event_page!(w, rx, manakia, Q1, "30515-03.htm", "30515-03.htm");
    // A tooth on the coin, and the sealed stone at 0 of 100.
    kill_with(&mut w, 20620, &[0, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 5884), item_count(&w, PLAYER, 5886)),
        (1, 1)
    );
    kill_with(&mut w, 20620, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 5886),
        1,
        "the sealed stone comes once"
    );
    talk_page!(w, rx, manakia, Q1, "30515-09.htm");
    talk_page!(w, rx, torai, Q1, "30557-01.htm");
    event_page!(w, rx, torai, Q1, "30557-02.htm", "30557-02.htm");
    assert_eq!(item_count(&w, PLAYER, 5887), 1, "the mysterious stone");
    give(&mut w, 5884, 64);
    give(&mut w, 5885, 65);
    talk_page!(w, rx, manakia, Q1, "30515-05.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, manakia, Q1, "0", "30515-06.htm");
    assert_eq!(
        (
            item_count(&w, PLAYER, 5486),
            adena_of(&w, PLAYER) - adena,
            item_count(&w, PLAYER, 5884)
        ),
        (3, 2950, 0)
    );
    // Part 2 needs the mysterious stone.
    talk_page!(w, rx, manakia, Q2, "30515-02.htm");
    event_page!(w, rx, manakia, Q2, "30515-03.htm", "30515-03.htm");
    kill_with(&mut w, 20624, &[8]);
    kill_with(&mut w, 20624, &[9]);
    assert_eq!(item_count(&w, PLAYER, 5889), 1);
    give(&mut w, 5888, 100);
    give(&mut w, 5889, 99);
    w.force_rolls([0]);
    talk_page!(w, rx, manakia, Q2, "30515-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5348), item_count(&w, PLAYER, 5888)),
        (1, 0)
    );
}

#[test]
fn q00376_and_q00377_giants_cave() {
    const Q1: &str = "Q00376_ExplorationOfTheGiantsCavePart1";
    const Q2: &str = "Q00377_ExplorationOfTheGiantsCavePart2";
    let books: Vec<i32> = (5890..=5892).chain(5922..=5955).collect();
    let (mut w, mut rx, n) = setup(
        57,
        &items(books, &[5346, 5354, 5338, 5336]),
        &[31147, 30182],
    );
    let (sobling, cliff) = (n[0], n[1]);
    talk_page!(w, rx, sobling, Q1, "31147-02.htm");
    event_page!(w, rx, sobling, Q1, "31147-03.htm", "31147-03.htm");
    assert_eq!(item_count(&w, PLAYER, 5891), 1, "the basic dictionary");
    // The book below 2 of 1000, then the parchment roll.
    kill_with(&mut w, 20647, &[2, 26_000]);
    kill_with(&mut w, 20647, &[1, 26_001]);
    assert_eq!(
        (item_count(&w, PLAYER, 5890), item_count(&w, PLAYER, 5944)),
        (1, 1)
    );
    talk_page!(w, rx, sobling, Q1, "31147-07.htm");
    talk_page!(w, rx, cliff, Q1, "30182-01.htm");
    event_page!(w, rx, cliff, Q1, "30182-02.htm", "30182-02.htm");
    assert_eq!(
        item_count(&w, PLAYER, 5892),
        1,
        "the intermediate dictionary"
    );
    for book in 5937..=5941 {
        give(&mut w, book, 1);
    }
    // Talking already trades a full set, as the bypass does.
    w.force_rolls([1]);
    talk_page!(w, rx, sobling, Q1, "31147-04.htm");
    assert_eq!(item_count(&w, PLAYER, 5354), 1);
    event_page!(w, rx, sobling, Q1, "31147-04.htm", "31147-05.htm");
    // Part 2 needs the intermediate dictionary.
    talk_page!(w, rx, sobling, Q2, "31147-02.htm");
    event_page!(w, rx, sobling, Q2, "31147-03.htm", "31147-03.htm");
    kill_with(&mut w, 20658, &[15_000]);
    kill_with(&mut w, 20658, &[15_001]);
    assert_eq!(item_count(&w, PLAYER, 5955), 1);
    for book in 5945..=5949 {
        give(&mut w, book, 1);
    }
    w.force_rolls([0]);
    talk_page!(w, rx, sobling, Q2, "31147-04.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5338), item_count(&w, PLAYER, 5945)),
        (1, 0)
    );
}

#[test]
fn q00378_and_q00379_wine_and_feast() {
    const Q78: &str = "Q00378_GrandFeast";
    const Q79: &str = "Q00379_FantasyWine";
    let (mut w, mut rx, n) = setup(
        20,
        &items([5893, 5894, 5956, 5957, 5958, 5959, 4421, 1455], &[847]),
        &[30074, 30594],
    );
    let (harlan, ranspo) = (n[0], n[1]);
    talk_page!(w, rx, harlan, Q79, "30074-0.htm");
    event_page!(w, rx, harlan, Q79, "30074-3.htm", "30074-3.htm");
    kill_with(&mut w, 20291, &[]);
    give(&mut w, 5893, 79);
    talk_page!(w, rx, harlan, Q79, "30074-4a.htm");
    give(&mut w, 5894, 99);
    kill_with(&mut w, 20292, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q79), Some(2));
    talk_page!(w, rx, harlan, Q79, "30074-5.htm");
    w.force_rolls([2]);
    event_page!(w, rx, harlan, Q79, "30074-6.htm", "30074-6.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5956), item_count(&w, PLAYER, 5893)),
        (1, 0),
        "the 15-year wine"
    );
    assert!(done(&w, Q79));
    take(&mut w, 5956);
    // The feast: 15-year wine (1) and the salad (8) score 9.
    talk_page!(w, rx, ranspo, Q78, "30594-1.htm");
    event_page!(w, rx, ranspo, Q78, "30594-2.htm", "30594-2.htm");
    event_page!(w, rx, ranspo, Q78, "30594-4a.htm", "30594-4.htm");
    give(&mut w, 5956, 1);
    event_page!(w, rx, ranspo, Q78, "30594-4a.htm", "30594-4a.htm");
    give(&mut w, 4421, 1);
    talk_page!(w, rx, ranspo, Q78, "30594-5a.htm");
    event_page!(w, rx, ranspo, Q78, "30594-6.htm", "30594-6.htm");
    give(&mut w, 1455, 1);
    event_page!(w, rx, ranspo, Q78, "30594-8a.htm", "30594-8a.htm");
    talk_page!(w, rx, ranspo, Q78, "30594-9.htm");
    give(&mut w, 5959, 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, ranspo, Q78, "30594-10.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 847), adena_of(&w, PLAYER) - adena),
        (1, 5700)
    );
    assert!(done(&w, Q78));
}
