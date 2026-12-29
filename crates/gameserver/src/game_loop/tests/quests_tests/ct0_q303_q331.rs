//! Tests of the hunting quests (303 to 331).

use super::ct0_q222_q263::{
    event_page, give, kill_with, quest_rows, set_level, set_race, setup, talk_page,
};
use super::*;

const ELF: i32 = 1;
const DARK_ELF: i32 = 2;

/// Quest items `quest`, plus plain reward items `rewards`.
fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

#[test]
fn q00303_collect_arrowheads() {
    const Q: &str = "Q00303_CollectArrowheads";
    let (mut w, mut rx, n) = setup(9, &items([963], &[]), &[30029]);
    talk_page!(w, rx, n[0], Q, "30029-01.htm");
    set_level(&mut w, 10);
    talk_page!(w, rx, n[0], Q, "30029-02.htm");
    event_page!(w, rx, n[0], Q, "30029-03.htm", "30029-03.htm");
    kill_with(&mut w, 20361, &[4]);
    kill_with(&mut w, 20361, &[3]);
    assert_eq!(item_count(&w, PLAYER, 963), 1, "40%");
    talk_page!(w, rx, n[0], Q, "30029-04.htm");
    give(&mut w, 963, 8);
    kill_with(&mut w, 20361, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30029-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 1000);
    assert!(done(&w, Q));
}

#[test]
fn q00306_crystal_of_fire_and_ice() {
    const Q: &str = "Q00306_CrystalOfFireAndIce";
    let (mut w, mut rx, n) = setup(17, &items([1020, 1021], &[]), &[30004]);
    talk_page!(w, rx, n[0], Q, "30004-02.htm");
    event_page!(w, rx, n[0], Q, "30004-03.htm", "30004-03.htm");
    talk_page!(w, rx, n[0], Q, "30004-04.htm");
    kill_with(&mut w, 20109, &[299_999]);
    kill_with(&mut w, 20110, &[300_000]);
    kill_with(&mut w, 20115, &[499_999]);
    assert_eq!(
        (item_count(&w, PLAYER, 1020), item_count(&w, PLAYER, 1021)),
        (1, 1)
    );
    give(&mut w, 1020, 8);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30004-05.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        300 + 5000,
        "10 shards and the bonus"
    );
    event_page!(w, rx, n[0], Q, "30004-06.htm", "30004-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00313_collect_spores() {
    const Q: &str = "Q00313_CollectSpores";
    let (mut w, mut rx, n) = setup(8, &items([1118], &[]), &[30150]);
    talk_page!(w, rx, n[0], Q, "30150-03.htm");
    event_page!(w, rx, n[0], Q, "30150-05.htm", "30150-05.htm");
    give(&mut w, 1118, 9);
    kill_with(&mut w, 20509, &[3]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30150-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 3500);
}

#[test]
fn q00316_destroy_plague_carriers() {
    const Q: &str = "Q00316_DestroyPlagueCarriers";
    let (mut w, mut rx, n) = setup(18, &items([1042, 1043], &[]), &[30155]);
    talk_page!(w, rx, n[0], Q, "30155-00.htm");
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "30155-03.htm");
    event_page!(w, rx, n[0], Q, "30155-04.htm", "30155-04.htm");
    talk_page!(w, rx, n[0], Q, "30155-05.htm");
    kill_with(&mut w, 20040, &[3]);
    kill_with(&mut w, 27020, &[1]);
    kill_with(&mut w, 27020, &[0]);
    assert_eq!(
        (item_count(&w, PLAYER, 1042), item_count(&w, PLAYER, 1043)),
        (1, 1),
        "only one Varool fang"
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30155-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 30 + 10000);
}

#[test]
fn q00317_catch_the_wind() {
    const Q: &str = "Q00317_CatchTheWind";
    let (mut w, mut rx, n) = setup(18, &items([1078], &[]), &[30361]);
    talk_page!(w, rx, n[0], Q, "30361-03.htm");
    event_page!(w, rx, n[0], Q, "30361-04.htm", "30361-04.htm");
    kill_with(&mut w, 20036, &[0]);
    kill_with(&mut w, 20044, &[1]);
    assert_eq!(item_count(&w, PLAYER, 1078), 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30361-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 40);
    event_page!(w, rx, n[0], Q, "30361-08.htm", "30361-08.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00319_scent_of_death() {
    const Q: &str = "Q00319_ScentOfDeath";
    let (mut w, mut rx, n) = setup(11, &items([1045], &[1060]), &[30138]);
    talk_page!(w, rx, n[0], Q, "30138-03.htm");
    event_page!(w, rx, n[0], Q, "30138-04.htm", "30138-04.htm");
    give(&mut w, 1045, 4);
    kill_with(&mut w, 20015, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    kill_with(&mut w, 20020, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30138-06.htm");
    assert_eq!(item_count(&w, PLAYER, 1060), 1);
    assert!(done(&w, Q));
}

#[test]
fn q00320_bones_tell_the_future() {
    const Q: &str = "Q00320_BonesTellTheFuture";
    let (mut w, mut rx, n) = setup(10, &items([809], &[]), &[30359]);
    talk_page!(w, rx, n[0], Q, "30359-00.htm");
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30359-03.htm");
    event_page!(w, rx, n[0], Q, "30359-04.htm", "30359-04.htm");
    kill_with(&mut w, 20517, &[18]);
    kill_with(&mut w, 20518, &[19]);
    assert_eq!(item_count(&w, PLAYER, 809), 1, "18% and 20%");
    give(&mut w, 809, 8);
    kill_with(&mut w, 20517, &[0]);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30359-06.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 8470);
}

#[test]
fn q00324_sweetest_venom() {
    const Q: &str = "Q00324_SweetestVenom";
    let (mut w, mut rx, n) = setup(18, &items([1077], &[]), &[30351]);
    talk_page!(w, rx, n[0], Q, "30351-03.htm");
    event_page!(w, rx, n[0], Q, "30351-04.htm", "30351-04.htm");
    kill_with(&mut w, 20034, &[220_000]);
    kill_with(&mut w, 20043, &[249_999]);
    assert_eq!(item_count(&w, PLAYER, 1077), 1);
    give(&mut w, 1077, 8);
    kill_with(&mut w, 20038, &[0]);
    talk_page!(w, rx, n[0], Q, "30351-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00325_grim_collector() {
    const Q: &str = "Q00325_GrimCollector";
    let bones = [1349, 1350, 1351, 1352, 1353, 1354, 1355, 1356, 1357, 1358];
    let (mut w, mut rx, n) = setup(15, &items(bones, &[]), &[30336, 30342, 30434]);
    let (curtis, varsak, samed) = (n[0], n[1], n[2]);
    talk_page!(w, rx, curtis, Q, "30336-02.htm");
    event_page!(w, rx, curtis, Q, "30336-03.htm", "30336-03.htm");
    kill_with(&mut w, 20026, &[]);
    assert_eq!(
        item_count(&w, PLAYER, 1350),
        0,
        "no roll and no drop without the diagram"
    );
    talk_page!(w, rx, curtis, Q, "30336-04.htm");
    talk_page!(w, rx, samed, Q, "30434-01.htm");
    event_page!(w, rx, samed, Q, "30434-03.htm", "30434-03.htm");
    talk_page!(w, rx, samed, Q, "30434-04.htm");
    kill_with(&mut w, 20026, &[30]);
    assert_eq!(
        item_count(&w, PLAYER, 1351),
        1,
        "the first threshold the roll beats"
    );
    kill_with(&mut w, 20029, &[75]);
    assert_eq!(item_count(&w, PLAYER, 1352), 0);
    talk_page!(w, rx, varsak, Q, "30342-01.htm");
    event_page!(w, rx, varsak, Q, "30342-03.htm", "30342-02.htm");
    for bone in [1353, 1354, 1355, 1356, 1357] {
        give(&mut w, bone, 1);
    }
    w.force_rolls([8]);
    event_page!(w, rx, varsak, Q, "30342-03.htm", "30342-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1358), 1);
    talk_page!(w, rx, samed, Q, "30434-08.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, samed, Q, "30434-07.htm", "30434-07.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        20 + 341 + 543,
        "heart, skeleton, skeleton bonus"
    );
    event_page!(w, rx, samed, Q, "30434-06.htm", "30434-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00326_vanquish_remnants() {
    const Q: &str = "Q00326_VanquishRemnants";
    let (mut w, mut rx, n) = setup(21, &items([1359, 1360, 1361], &[1369]), &[30435]);
    talk_page!(w, rx, n[0], Q, "30435-02.htm");
    event_page!(w, rx, n[0], Q, "30435-03.htm", "30435-03.htm");
    talk_page!(w, rx, n[0], Q, "30435-04.htm");
    kill_with(&mut w, 20053, &[49]);
    kill_with(&mut w, 20436, &[43]);
    kill_with(&mut w, 20066, &[48]);
    assert_eq!(
        (
            item_count(&w, PLAYER, 1359),
            item_count(&w, PLAYER, 1360),
            item_count(&w, PLAYER, 1361)
        ),
        (1, 1, 0)
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30435-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 46 + 52);
    give(&mut w, 1361, 100);
    talk_page!(w, rx, n[0], Q, "30435-06.htm");
    assert_eq!(
        item_count(&w, PLAYER, 1369),
        1,
        "the Black Lion Mark at 100 badges"
    );
    give(&mut w, 1361, 100);
    talk_page!(w, rx, n[0], Q, "30435-09.htm");
}

#[test]
fn q00327_recover_the_farmland() {
    const Q: &str = "Q00327_RecoverTheFarmland";
    let relics = [
        5012, 1846, 1847, 1848, 1849, 1850, 1851, 1852, 1853, 1854, 1855,
    ];
    let (mut w, mut rx, n) = setup(
        25,
        &items(relics, &[1463, 2510, 1061, 734, 735, 736, 737]),
        &[30382, 30597, 30034, 30313, 30314],
    );
    let (leikan, piotur, iris, asha, nestle) = (n[0], n[1], n[2], n[3], n[4]);
    talk_page!(w, rx, leikan, Q, "30382-02.htm");
    event_page!(w, rx, leikan, Q, "30382-03.htm", "30382-03.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 5012)),
        (Some(2), 1)
    );
    talk_page!(w, rx, leikan, Q, "30382-04.htm");
    talk_page!(w, rx, piotur, Q, "30597-03a.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 5012)),
        (Some(3), 0)
    );
    talk_page!(w, rx, piotur, Q, "30597-04.htm");
    kill_with(&mut w, 20496, &[139_999, 2]);
    assert_eq!(
        (item_count(&w, PLAYER, 1846), item_count(&w, PLAYER, 1850)),
        (1, 1),
        "a tag and a mirror piece"
    );
    kill_with(&mut w, 20495, &[180_000]);
    assert_eq!(item_count(&w, PLAYER, 1847), 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, piotur, Q, "30597-05.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, quest_cond(&w, PLAYER, Q)),
        (90, Some(4))
    );
    talk_page!(w, rx, leikan, Q, "30382-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    // Asha, Iris and Nestle.
    talk_page!(w, rx, asha, Q, "30313-01.htm");
    give(&mut w, 1848, 5);
    w.force_rolls([4]);
    event_page!(w, rx, asha, Q, "30313-02.htm", "30313-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1852), 1);
    give(&mut w, 1851, 5);
    w.force_rolls([7]);
    event_page!(w, rx, asha, Q, "30313-08.htm", "30313-10.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1851), item_count(&w, PLAYER, 1855)),
        (0, 0),
        "broken"
    );
    event_page!(w, rx, iris, Q, "30034-03.htm", "30034-02.htm");
    event_page!(w, rx, iris, Q, "30034-05.htm", "30034-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1850), 0);
    w.force_rolls([40]);
    event_page!(w, rx, nestle, Q, "30314-03.htm", "30314-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1852), item_count(&w, PLAYER, 1463)),
        (0, 110)
    );
    event_page!(w, rx, nestle, Q, "30314-04.htm", "30314-07.htm");
    event_page!(w, rx, iris, Q, "30034-07.htm", "30034-02.htm");
    event_page!(w, rx, piotur, Q, "30597-06.htm", "30597-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00327_starts_at_piotur_too() {
    const Q: &str = "Q00327_RecoverTheFarmland";
    let (mut w, mut rx, n) = setup(24, &items([5012], &[]), &[30597]);
    talk_page!(w, rx, n[0], Q, "30597-01.htm");
    set_level(&mut w, 25);
    talk_page!(w, rx, n[0], Q, "30597-02.htm");
    event_page!(w, rx, n[0], Q, "30597-03.htm", "30597-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
}

#[test]
fn q00328_sense_for_business() {
    const Q: &str = "Q00328_SenseForBusiness";
    let (mut w, mut rx, n) = setup(21, &items([1366, 1347, 1348], &[]), &[30436]);
    talk_page!(w, rx, n[0], Q, "30436-02.htm");
    event_page!(w, rx, n[0], Q, "30436-03.htm", "30436-03.htm");
    kill_with(&mut w, 20055, &[47]);
    kill_with(&mut w, 20055, &[48]);
    kill_with(&mut w, 20055, &[49]);
    assert_eq!(
        (item_count(&w, PLAYER, 1347), item_count(&w, PLAYER, 1366)),
        (1, 1),
        "carcass, then lens on chance"
    );
    kill_with(&mut w, 20072, &[509_999]);
    assert_eq!(item_count(&w, PLAYER, 1348), 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30436-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 25 + 1000 + 60);
    event_page!(w, rx, n[0], Q, "30436-06.htm", "30436-06.htm");
}

#[test]
fn q00329_curiosity_of_a_dwarf() {
    const Q: &str = "Q00329_CuriosityOfADwarf";
    let (mut w, mut rx, n) = setup(33, &items([], &[1346, 1365]), &[30437]);
    talk_page!(w, rx, n[0], Q, "30437-02.htm");
    event_page!(w, rx, n[0], Q, "30437-03.htm", "30437-03.htm");
    talk_page!(w, rx, n[0], Q, "30437-04.htm");
    kill_with(&mut w, 20083, &[1]);
    kill_with(&mut w, 20083, &[43]);
    kill_with(&mut w, 20083, &[44]);
    kill_with(&mut w, 20085, &[49]);
    assert_eq!(
        (item_count(&w, PLAYER, 1346), item_count(&w, PLAYER, 1365)),
        (1, 2)
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30437-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 1100);
}

#[test]
fn q00331_arrow_of_vengeance() {
    const Q: &str = "Q00331_ArrowOfVengeance";
    let (mut w, mut rx, n) = setup(32, &items([1452, 1453, 1454], &[]), &[30125]);
    talk_page!(w, rx, n[0], Q, "30125-02.htm");
    event_page!(w, rx, n[0], Q, "30125-03.htm", "30125-03.htm");
    kill_with(&mut w, 20145, &[0]);
    kill_with(&mut w, 20158, &[1]);
    kill_with(&mut w, 20176, &[0]);
    assert_eq!(
        (
            item_count(&w, PLAYER, 1452),
            item_count(&w, PLAYER, 1453),
            item_count(&w, PLAYER, 1454)
        ),
        (1, 0, 1)
    );
    give(&mut w, 1453, 10);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30125-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 78 + 880 + 92 + 3100);
    talk_page!(w, rx, n[0], Q, "30125-04.htm");
}
