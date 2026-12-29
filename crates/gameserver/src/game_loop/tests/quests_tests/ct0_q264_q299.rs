//! Tests of the village quests (264 to 299).

use super::ct0_q222_q263::{
    event_page, give, kill_with, quest_rows, set_level, set_race, setup, talk_page,
};
use super::*;

const ELF: i32 = 1;
const DARK_ELF: i32 = 2;
const ORC: i32 = 3;
const DWARF: i32 = 4;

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
fn q00264_keen_claws() {
    const Q: &str = "Q00264_KeenClaws";
    let (mut w, mut rx, n) = setup(
        2,
        &items([1367], &[4633, 5140, 735, 737, 734, 35]),
        &[30136],
    );
    talk_page!(w, rx, n[0], Q, "30136-01.htm");
    set_level(&mut w, 3);
    talk_page!(w, rx, n[0], Q, "30136-02.htm");
    event_page!(w, rx, n[0], Q, "30136-03.htm", "30136-03.htm");
    kill_with(&mut w, 20003, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 1367),
        0,
        "a goblin has claws half of the time"
    );
    kill_with(&mut w, 20003, &[1, 0]);
    assert_eq!(item_count(&w, PLAYER, 1367), 2, "2 or 4 from a goblin");
    kill_with(&mut w, 20456, &[4]);
    assert_eq!(item_count(&w, PLAYER, 1367), 4);
    talk_page!(w, rx, n[0], Q, "30136-04.htm");
    give(&mut w, 1367, 45);
    kill_with(&mut w, 20456, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    w.force_rolls([0]);
    talk_page!(w, rx, n[0], Q, "30136-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4633), item_count(&w, PLAYER, 1367)),
        (1, 0),
        "the red soul crystal"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00265_bonds_of_slavery() {
    const Q: &str = "Q00265_BondsOfSlavery";
    let (mut w, mut rx, n) = setup(5, &items([1368], &[5789, 5790]), &[30357]);
    talk_page!(w, rx, n[0], Q, "30357-00.htm");
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, n[0], Q, "30357-01.htm");
    set_level(&mut w, 6);
    talk_page!(w, rx, n[0], Q, "30357-02.htm");
    event_page!(w, rx, n[0], Q, "30357-03.htm", "30357-03.htm");
    talk_page!(w, rx, n[0], Q, "30357-04.htm");
    kill_with(&mut w, 20004, &[4]);
    kill_with(&mut w, 20004, &[5]);
    kill_with(&mut w, 20005, &[5]);
    assert_eq!(item_count(&w, PLAYER, 1368), 2, "imp 50%, elder 60%");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30357-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 24);
    event_page!(w, rx, n[0], Q, "30357-06.htm", "30357-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00266_pleas_of_pixies() {
    const Q: &str = "Q00266_PleasOfPixies";
    let (mut w, mut rx, n) = setup(
        3,
        &items([1334], &[1336, 1337, 1338, 1339, 3032, 2176, 1061, 1060]),
        &[31852],
    );
    talk_page!(w, rx, n[0], Q, "31852-00.htm");
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "31852-02.htm");
    event_page!(w, rx, n[0], Q, "31852-03.htm", "31852-03.htm");
    kill_with(&mut w, 20525, &[1]);
    assert_eq!(item_count(&w, PLAYER, 1334), 3, "2 to 3 fangs");
    kill_with(&mut w, 20534, &[5]);
    assert_eq!(item_count(&w, PLAYER, 1334), 4);
    kill_with(&mut w, 20530, &[8]);
    assert_eq!(item_count(&w, PLAYER, 1334), 4, "80% missed");
    give(&mut w, 1334, 94);
    kill_with(&mut w, 20537, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    w.force_rolls([1]);
    talk_page!(w, rx, n[0], Q, "31852-05.htm");
    assert_eq!(
        [1337, 3032].map(|item| item_count(&w, PLAYER, item)),
        [1, 1],
        "an emerald and a recipe"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00267_wrath_of_verdure() {
    const Q: &str = "Q00267_WrathOfVerdure";
    let (mut w, mut rx, n) = setup(4, &items([1335], &[1340]), &[31853]);
    set_race(&mut w, ELF);
    talk_page!(w, rx, n[0], Q, "31853-02.htm");
    event_page!(w, rx, n[0], Q, "31853-03.htm", "31853-03.htm");
    talk_page!(w, rx, n[0], Q, "31853-04.htm");
    kill_with(&mut w, 20325, &[0]);
    kill_with(&mut w, 20325, &[1]);
    talk_page!(w, rx, n[0], Q, "31853-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1340), item_count(&w, PLAYER, 1335)),
        (1, 0)
    );
    event_page!(w, rx, n[0], Q, "31853-06.htm", "31853-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00271_proof_of_valor() {
    const Q: &str = "Q00271_ProofOfValor";
    let (mut w, mut rx, n) = setup(4, &items([1473], &[1506, 1507]), &[30577]);
    talk_page!(w, rx, n[0], Q, "30577-00.htm");
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30577-02.htm");
    event_page!(w, rx, n[0], Q, "30577-03.htm", "30577-03.htm");
    kill_with(&mut w, 20475, &[0]);
    assert_eq!(item_count(&w, PLAYER, 1473), 2);
    give(&mut w, 1473, 47);
    kill_with(&mut w, 20475, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    w.force_rolls([9]);
    talk_page!(w, rx, n[0], Q, "30577-05.htm");
    assert_eq!(
        item_count(&w, PLAYER, 1507),
        1,
        "10%: the Necklace of Valor"
    );
    talk_page!(w, rx, n[0], Q, "30577-06.htm");
}

#[test]
fn q00272_wrath_of_ancestors() {
    const Q: &str = "Q00272_WrathOfAncestors";
    let (mut w, mut rx, n) = setup(5, &items([1474], &[]), &[30572]);
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30572-02.htm");
    event_page!(w, rx, n[0], Q, "30572-03.htm", "30572-03.htm");
    give(&mut w, 1474, 49);
    kill_with(&mut w, 20320, &[]);
    talk_page!(w, rx, n[0], Q, "30572-05.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00273_invaders_of_the_holy_land() {
    const Q: &str = "Q00273_InvadersOfTheHolyLand";
    let (mut w, mut rx, n) = setup(6, &items([1475, 1476], &[5789]), &[30566]);
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30566-02.htm");
    event_page!(w, rx, n[0], Q, "30566-03.htm", "30566-03.htm");
    kill_with(&mut w, 20311, &[90]);
    kill_with(&mut w, 20311, &[91]);
    assert_eq!(
        (item_count(&w, PLAYER, 1475), item_count(&w, PLAYER, 1476)),
        (1, 1)
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30566-06.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 13);
    event_page!(w, rx, n[0], Q, "30566-07.htm", "30566-07.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00274_skirmish_with_the_werewolves() {
    const Q: &str = "Q00274_SkirmishWithTheWerewolves";
    let (mut w, mut rx, n) = setup(9, &items([1477, 1501], &[1506]), &[30569]);
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30569-07.htm");
    give(&mut w, 1506, 1);
    talk_page!(w, rx, n[0], Q, "30569-02.htm");
    event_page!(w, rx, n[0], Q, "30569-03.htm", "30569-03.htm");
    kill_with(&mut w, 20363, &[5]);
    assert_eq!(
        (item_count(&w, PLAYER, 1477), item_count(&w, PLAYER, 1501)),
        (1, 1),
        "head and a 6% totem"
    );
    give(&mut w, 1477, 38);
    kill_with(&mut w, 20364, &[6]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30569-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 4100);
}

#[test]
fn q00275_dark_winged_spies() {
    const Q: &str = "Q00275_DarkWingedSpies";
    let (mut w, mut rx, n) = setup(11, &items([1478, 1479], &[]), &[30567]);
    register_npc(&mut w, 27043, "Monster", 11);
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30567-02.htm");
    event_page!(w, rx, n[0], Q, "30567-03.htm", "30567-03.htm");
    kill_with(&mut w, 20316, &[0]);
    assert!(
        npcs_of(&mut w, 27043).is_empty(),
        "no tracker under 11 fangs"
    );
    give(&mut w, 1478, 19);
    kill_with(&mut w, 20316, &[9]);
    assert_eq!(npcs_of(&mut w, 27043).len(), 1, "a Varangka Tracker");
    assert_eq!(item_count(&w, PLAYER, 1479), 1);
    kill_with(&mut w, 27043, &[]);
    assert_eq!(
        (item_count(&w, PLAYER, 1478), item_count(&w, PLAYER, 1479)),
        (26, 0)
    );
    give(&mut w, 1478, 43);
    kill_with(&mut w, 20316, &[50]);
    talk_page!(w, rx, n[0], Q, "30567-05.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00276_totem_of_the_hestui() {
    const Q: &str = "Q00276_TotemOfTheHestui";
    let (mut w, mut rx, n) = setup(15, &items([1480, 1481], &[1500, 29]), &[30571]);
    register_npc(&mut w, 27044, "Monster", 15);
    set_race(&mut w, ORC);
    talk_page!(w, rx, n[0], Q, "30571-02.htm");
    event_page!(w, rx, n[0], Q, "30571-03.htm", "30571-03.htm");
    kill_with(&mut w, 20479, &[1]);
    assert_eq!(item_count(&w, PLAYER, 1480), 1);
    give(&mut w, 1480, 38);
    kill_with(&mut w, 20479, &[1]);
    assert_eq!(
        npcs_of(&mut w, 27044).len(),
        1,
        "39 parasites and a 2% roll"
    );
    assert_eq!(item_count(&w, PLAYER, 1480), 0);
    kill_with(&mut w, 27044, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30571-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1500), item_count(&w, PLAYER, 29)),
        (1, 1)
    );
}

/// The two quests work the same way, but the starstone of quest 277 is not registered as a
/// quest item.
#[test]
fn q00277_and_q00297_gatekeepers() {
    for (q, npc, golem, stone, reward, page) in [
        (
            "Q00277_GatekeepersOffering",
            30576,
            20333,
            1572,
            1658,
            "30576",
        ),
        ("Q00297_GatekeepersFavor", 30540, 20521, 1573, 1659, "30540"),
    ] {
        let (mut w, mut rx, n) = setup(14, &items([stone], &[reward]), &[npc]);
        talk_page!(w, rx, n[0], q, &format!("{page}-01.htm"));
        set_level(&mut w, 15);
        talk_page!(w, rx, n[0], q, &format!("{page}-02.htm"));
        event_page!(
            w,
            rx,
            n[0],
            q,
            &format!("{page}-03.htm"),
            &format!("{page}-03.htm")
        );
        kill_with(&mut w, golem, &[1]);
        assert_eq!(item_count(&w, PLAYER, stone), 0);
        give(&mut w, stone, 19);
        kill_with(&mut w, golem, &[0]);
        assert_eq!(quest_cond(&w, PLAYER, q), Some(2));
        talk_page!(w, rx, n[0], q, &format!("{page}-05.htm"));
        assert_eq!(
            (
                item_count(&w, PLAYER, reward),
                item_count(&w, PLAYER, stone)
            ),
            (2, 0)
        );
    }
}

#[test]
fn q00291_revenge_of_the_redbonnet() {
    const Q: &str = "Q00291_RevengeOfTheRedbonnet";
    let (mut w, mut rx, n) = setup(4, &items([1482], &[736, 1502, 1503, 1504, 1505]), &[30553]);
    talk_page!(w, rx, n[0], Q, "30553-02.htm");
    event_page!(w, rx, n[0], Q, "30553-03.htm", "30553-03.htm");
    give(&mut w, 1482, 39);
    kill_with(&mut w, 20317, &[]);
    w.force_rolls([46]);
    talk_page!(w, rx, n[0], Q, "30553-05.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 736), item_count(&w, PLAYER, 1505)),
        (1, 1)
    );
}

#[test]
fn q00292_brigands_sweep() {
    const Q: &str = "Q00292_BrigandsSweep";
    let (mut w, mut rx, n) = setup(
        5,
        &items([1483, 1484, 1485, 1486, 1487], &[]),
        &[30532, 30533],
    );
    let (spiron, balanki) = (n[0], n[1]);
    set_race(&mut w, DWARF);
    talk_page!(w, rx, spiron, Q, "30532-02.htm");
    event_page!(w, rx, spiron, Q, "30532-03.htm", "30532-03.htm");
    kill_with(&mut w, 20322, &[6]);
    kill_with(&mut w, 20323, &[9]);
    assert_eq!(
        (item_count(&w, PLAYER, 1483), item_count(&w, PLAYER, 1484)),
        (1, 1)
    );
    give(&mut w, 1486, 2);
    kill_with(&mut w, 20322, &[5]);
    assert_eq!(
        (item_count(&w, PLAYER, 1486), item_count(&w, PLAYER, 1487)),
        (0, 1),
        "3 memos make the contract"
    );
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, spiron, Q, "30532-10.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 12 + 36 + 1120);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, balanki, Q, "30533-01.htm");
    give(&mut w, 1487, 1);
    talk_page!(w, rx, balanki, Q, "30533-02.htm");
    talk_page!(w, rx, spiron, Q, "30532-04.htm");
    give(&mut w, 1487, 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, spiron, Q, "30532-10.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        1120,
        "the contract alone is paid too"
    );
    event_page!(w, rx, spiron, Q, "30532-06.htm", "30532-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00293_the_hidden_veins() {
    const Q: &str = "Q00293_TheHiddenVeins";
    let (mut w, mut rx, n) = setup(6, &items([1488, 1489, 1490], &[5789]), &[30535, 30539]);
    let (filaur, chinchirin) = (n[0], n[1]);
    set_race(&mut w, DWARF);
    talk_page!(w, rx, filaur, Q, "30535-02.htm");
    event_page!(w, rx, filaur, Q, "30535-03.htm", "30535-03.htm");
    kill_with(&mut w, 20446, &[51]);
    kill_with(&mut w, 20446, &[4]);
    kill_with(&mut w, 20446, &[50]);
    assert_eq!(
        (item_count(&w, PLAYER, 1488), item_count(&w, PLAYER, 1489)),
        (1, 1)
    );
    talk_page!(w, rx, chinchirin, Q, "30539-01.htm");
    event_page!(w, rx, chinchirin, Q, "30539-02.htm", "30539-02.htm");
    give(&mut w, 1489, 3);
    event_page!(w, rx, chinchirin, Q, "30539-02.htm", "30539-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1490), 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, filaur, Q, "30535-09.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 505);
    for (ores, maps, page) in [
        (9, 1, "30535-09.htm"),
        (10, 10, "30535-09.htm"),
        (0, 10, "30535-08.htm"),
    ] {
        if ores > 0 {
            give(&mut w, 1488, ores);
        }
        give(&mut w, 1490, maps);
        let adena = adena_of(&w, PLAYER);
        talk_page!(w, rx, filaur, Q, page);
        assert_eq!(
            adena_of(&w, PLAYER) - adena,
            ores * 5 + maps * 500 + 2000,
            "one bonus from 10 items"
        );
    }
}

#[test]
fn q00294_covert_business() {
    const Q: &str = "Q00294_CovertBusiness";
    let (mut w, mut rx, n) = setup(10, &items([1491], &[1508]), &[30534]);
    set_race(&mut w, DWARF);
    talk_page!(w, rx, n[0], Q, "30534-02.htm");
    event_page!(w, rx, n[0], Q, "30534-03.htm", "30534-03.htm");
    kill_with(&mut w, 20370, &[6]);
    assert_eq!(item_count(&w, PLAYER, 1491), 4, "a barded bat's 6 is +3");
    kill_with(&mut w, 20480, &[6]);
    assert_eq!(item_count(&w, PLAYER, 1491), 5);
    give(&mut w, 1491, 94);
    kill_with(&mut w, 20480, &[9]);
    talk_page!(w, rx, n[0], Q, "30534-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1508), 1);
}

#[test]
fn q00295_dreaming_of_the_skies() {
    const Q: &str = "Q00295_DreamingOfTheSkies";
    let (mut w, mut rx, n) = setup(11, &items([1492], &[1509]), &[30536]);
    talk_page!(w, rx, n[0], Q, "30536-02.htm");
    event_page!(w, rx, n[0], Q, "30536-03.htm", "30536-03.htm");
    kill_with(&mut w, 20153, &[25]);
    kill_with(&mut w, 20153, &[26]);
    assert_eq!(item_count(&w, PLAYER, 1492), 3);
    give(&mut w, 1492, 46);
    kill_with(&mut w, 20153, &[26]);
    talk_page!(w, rx, n[0], Q, "30536-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1509), 1);
}

#[test]
fn q00296_tarantulas_spider_silk() {
    const Q: &str = "Q00296_TarantulasSpiderSilk";
    let (mut w, mut rx, n) = setup(15, &items([1493, 1494], &[1508]), &[30519, 30548]);
    let (mion, nathan) = (n[0], n[1]);
    talk_page!(w, rx, mion, Q, "30519-02.htm");
    event_page!(w, rx, mion, Q, "30519-03.htm", "30519-03a.htm");
    give(&mut w, 1508, 1);
    event_page!(w, rx, mion, Q, "30519-03.htm", "30519-03.htm");
    kill_with(&mut w, 20394, &[96]);
    kill_with(&mut w, 20394, &[46]);
    kill_with(&mut w, 20394, &[45]);
    assert_eq!(
        (item_count(&w, PLAYER, 1494), item_count(&w, PLAYER, 1493)),
        (1, 1)
    );
    talk_page!(w, rx, nathan, Q, "30548-01.htm");
    w.force_rolls([3]);
    event_page!(w, rx, nathan, Q, "30548-02.htm", "30548-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1493), 19);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, mion, Q, "30519-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 19 * 30 + 2000);
    event_page!(w, rx, mion, Q, "30519-06.htm", "30519-06.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00298_lizardmens_conspiracy() {
    const Q: &str = "Q00298_LizardmensConspiracy";
    let (mut w, mut rx, n) = setup(25, &items([7182, 7183, 7184], &[]), &[30333, 30344]);
    let (praga, rohmer) = (n[0], n[1]);
    talk_page!(w, rx, praga, Q, "30333-0a.htm");
    event_page!(w, rx, praga, Q, "30333-1.htm", "30333-1.htm");
    talk_page!(w, rx, rohmer, Q, "30344-0.htm");
    event_page!(w, rx, rohmer, Q, "30344-1.htm", "30344-1.htm");
    // Solo, picking the party member takes no roll.
    kill_with(&mut w, 20922, &[39]);
    kill_with(&mut w, 20922, &[40]);
    assert_eq!(item_count(&w, PLAYER, 7183), 1);
    give(&mut w, 7183, 48);
    give(&mut w, 7184, 50);
    kill_with(&mut w, 20924, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, rohmer, Q, "30344-2.htm");
    event_page!(w, rx, rohmer, Q, "30344-4.htm", "30344-3.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00298_the_member_with_the_quest_gets_the_gem() {
    const Q: &str = "Q00298_LizardmensConspiracy";
    let (mut w, _rx, _n) = setup(25, &items([7182, 7183, 7184], &[]), &[]);
    let _rx2 = ingame_player(&mut w, 2, 3002, 25, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut w, 3002, Q, 2);
    kill_with(&mut w, 20926, &[0]);
    assert_eq!(
        (item_count(&w, PLAYER, 7184), item_count(&w, 3002, 7184)),
        (0, 1)
    );
    // The killer counts once when both have the quest.
    seed_started(&mut w, PLAYER, Q, 2);
    kill_with(&mut w, 20926, &[1, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 7184), item_count(&w, 3002, 7184)),
        (0, 2)
    );
}

#[test]
fn q00299_gather_ingredients_for_pie() {
    const Q: &str = "Q00299_GatherIngredientsForPie";
    let (mut w, mut rx, n) = setup(
        34,
        &items([7136, 7137, 7138], &[1865]),
        &[30620, 30063, 30466],
    );
    let (emily, lara, bright) = (n[0], n[1], n[2]);
    talk_page!(w, rx, emily, Q, "30620-0.htm");
    event_page!(w, rx, emily, Q, "30620-1.htm", "30620-1.htm");
    kill_with(&mut w, 20934, &[570]);
    kill_with(&mut w, 20934, &[571]);
    assert_eq!(item_count(&w, PLAYER, 7138), 1);
    give(&mut w, 7138, 98);
    kill_with(&mut w, 20935, &[624]);
    assert_eq!(w.forced_rolls_front(), None);
    talk_page!(w, rx, emily, Q, "30620-2.htm");
    event_page!(w, rx, emily, Q, "30620-3.htm", "30620-3.htm");
    talk_page!(w, rx, lara, Q, "30063-0.htm");
    event_page!(w, rx, lara, Q, "30063-1.htm", "30063-1.htm");
    talk_page!(w, rx, emily, Q, "30620-4.htm");
    event_page!(w, rx, emily, Q, "30620-5.htm", "30620-5.htm");
    talk_page!(w, rx, bright, Q, "30466-0.htm");
    event_page!(w, rx, bright, Q, "30466-1.htm", "30466-1.htm");
    talk_page!(w, rx, emily, Q, "30620-6.htm");
    w.force_rolls([40]);
    event_page!(w, rx, emily, Q, "30620-7a.htm", "30620-7.htm");
    assert_eq!(
        item_count(&w, PLAYER, 1865),
        50,
        "40% adena, then 15% for each material"
    );
    assert!(done(&w, Q));
}
