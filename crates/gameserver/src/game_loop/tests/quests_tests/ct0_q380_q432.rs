//! Tests of quests 380 to 432.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, setup, talk_page};
use super::*;

fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

/// The rolls `quest_bingo::create_board` takes to leave the board in order
/// (1 to 9, row by row).
const BOARD_IN_ORDER: [i32; 8] = [8, 7, 6, 5, 4, 3, 2, 1];

#[test]
fn q00380_bring_out_the_flavor_of_ingredients() {
    const Q: &str = "Q00380_BringOutTheFlavorOfIngredients";
    let (mut w, mut rx, n) = setup(
        24,
        &items([5895, 5896, 5897, 1831, 5960, 5959], &[]),
        &[30069],
    );
    talk_page!(w, rx, n[0], Q, "30069-01.htm");
    event_page!(w, rx, n[0], Q, "30069-04.htm", "30069-04.htm");
    // Fixed exploit: the recipe link does nothing before cond 6.
    assert_eq!(event(&mut w, &mut rx, Q, "30069-12.htm"), None);
    assert_eq!(item_count(&w, PLAYER, 5959), 0);
    kill_with(&mut w, 20205, &[0]);
    kill_with(&mut w, 20205, &[1]);
    assert_eq!(item_count(&w, PLAYER, 5895), 1);
    give(&mut w, 5895, 3);
    give(&mut w, 5896, 20);
    give(&mut w, 5897, 9);
    kill_with(&mut w, 20225, &[4]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "30069-06.htm");
    give(&mut w, 1831, 2);
    talk_page!(w, rx, n[0], Q, "30069-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5895), item_count(&w, PLAYER, 1831)),
        (0, 0)
    );
    talk_page!(w, rx, n[0], Q, "30069-08.htm");
    talk_page!(w, rx, n[0], Q, "30069-09.htm");
    talk_page!(w, rx, n[0], Q, "30069-10.htm");
    w.force_rolls([55]);
    talk_page!(w, rx, n[0], Q, "30069-11.htm");
    assert_eq!(item_count(&w, PLAYER, 5960), 1, "the jelly");
    event_page!(w, rx, n[0], Q, "30069-12.htm", "30069-12.htm");
    assert_eq!(item_count(&w, PLAYER, 5959), 1, "the recipe");
    assert!(done(&w, Q));
    // The recipe is not lost with the page, and there is one jelly only.
    seed_started(&mut w, PLAYER, Q, 6);
    w.force_rolls([55]);
    talk_page!(w, rx, n[0], Q, "30069-11.htm");
    talk_page!(w, rx, n[0], Q, "30069-12.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5960), item_count(&w, PLAYER, 5959)),
        (2, 2)
    );
    assert!(done(&w, Q));
}

#[test]
fn q00381_and_q00382_royal_membership_and_kails_coin() {
    const Q81: &str = "Q00381_LetsBecomeARoyalMember";
    const Q82: &str = "Q00382_KailsMagicCoin";
    let (mut w, mut rx, n) = setup(
        55,
        &items([5899, 5900, 7569, 5961, 5962, 5963], &[3813, 5898]),
        &[30232, 30090, 30687],
    );
    let (sorint, sandra, vergara) = (n[0], n[1], n[2]);
    talk_page!(w, rx, sorint, Q81, "30232-02.htm");
    give(&mut w, 3813, 1);
    talk_page!(w, rx, sorint, Q81, "30232-01.htm");
    event_page!(w, rx, sorint, Q81, "30232-03.htm", "30232-03.htm");
    kill_with(&mut w, 21018, &[4]);
    assert_eq!(item_count(&w, PLAYER, 5899), 1, "Kail's coin");
    talk_page!(w, rx, sorint, Q81, "30232-05.htm");
    talk_page!(w, rx, sandra, Q81, "30090-01.htm");
    kill_with(&mut w, 27316, &[]);
    assert_eq!(
        item_count(&w, PLAYER, 7569),
        0,
        "no clover coin before Sandra asks"
    );
    event_page!(w, rx, sandra, Q81, "30090-02.htm", "30090-02.htm");
    kill_with(&mut w, 27316, &[]);
    talk_page!(w, rx, sandra, Q81, "30090-04.htm");
    assert_eq!(item_count(&w, PLAYER, 5900), 1, "the coin album");
    talk_page!(w, rx, sorint, Q81, "30232-06.htm");
    assert_eq!(item_count(&w, PLAYER, 5898), 1, "royal membership");
    assert!(done(&w, Q81));
    talk_page!(w, rx, vergara, Q82, "30687-02.htm");
    event_page!(w, rx, vergara, Q82, "30687-03.htm", "30687-03.htm");
    kill_with(&mut w, 21022, &[0, 2]);
    kill_with(&mut w, 21017, &[1]);
    assert_eq!(
        (item_count(&w, PLAYER, 5963), item_count(&w, PLAYER, 5961)),
        (1, 0)
    );
    talk_page!(w, rx, vergara, Q82, "30687-04.htm");
}

#[test]
fn q00383_treasure_hunt() {
    const Q: &str = "Q00383_TreasureHunt";
    let (mut w, mut rx, n) = setup(
        42,
        &items([5915, 1661], &[2450, 4481, 1337, 4408]),
        &[30890, 31148],
    );
    let (espen, chest) = (n[0], n[1]);
    give(&mut w, 5915, 2);
    give(&mut w, 1661, 1);
    talk_page!(w, rx, espen, Q, "30890-02.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, espen, Q, "30890-04.htm", "30890-04.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 5915)),
        (1000, 1),
        "a map sold"
    );
    event_page!(w, rx, espen, Q, "30890-07.htm", "30890-07.htm");
    // Fixed exploit: the chest does not open before the map is handed over.
    assert_eq!(event(&mut w, &mut rx, Q, "31148-02.htm"), None);
    assert_eq!(item_count(&w, PLAYER, 1661), 1);
    event_page!(w, rx, espen, Q, "30890-11.htm", "30890-11.htm");
    talk_page!(w, rx, chest, Q, "31148-01.htm");
    w.force_rolls([0, 300, 27, 0]);
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, chest, Q, "31148-02.htm", "31148-02.htm");
    assert_eq!(
        (
            [2450, 4481, 1337, 4408].map(|i| item_count(&w, PLAYER, i)),
            adena_of(&w, PLAYER) - adena
        ),
        ([1, 0, 0, 1], 800),
        "a table missed pays its adena"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00385_yoke_of_the_past() {
    const Q: &str = "Q00385_YokeOfThePast";
    let (mut w, mut rx, n) = setup(20, &items([5902], &[5965]), &[31095]);
    talk_page!(w, rx, n[0], Q, "01.htm");
    event_page!(w, rx, n[0], Q, "05.htm", "05.htm");
    talk_page!(w, rx, n[0], Q, "08.htm");
    kill_with(&mut w, 21230, &[909_999]);
    kill_with(&mut w, 21230, &[910_000]);
    assert_eq!(item_count(&w, PLAYER, 5902), 1);
    give(&mut w, 5902, 2);
    talk_page!(w, rx, n[0], Q, "09.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 5965), item_count(&w, PLAYER, 5902)),
        (3, 0)
    );
    event_page!(w, rx, n[0], Q, "10.htm", "10.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00384_warehouse_keepers_pastime_bingo() {
    const Q: &str = "Q00384_WarehouseKeepersPastime";
    let (mut w, mut rx, n) = setup(40, &items([5964], &[1888, 4041]), &[30182, 30685]);
    let (cliff, baxt) = (n[0], n[1]);
    talk_page!(w, rx, cliff, Q, "30182-01.htm");
    event_page!(w, rx, cliff, Q, "QUEST_ACCEPTED", "30182-05.htm");
    talk_page!(w, rx, cliff, Q, "30182-06.html");
    talk_page!(w, rx, baxt, Q, "30685-06.html");
    // Medals: 22 of 100 for a Hunter Gargoyle.
    kill_with(&mut w, 20241, &[21]);
    assert_eq!(item_count(&w, PLAYER, 5964), 1);
    give(&mut w, 5964, 9);
    talk_page!(w, rx, cliff, Q, "30182-07.html");
    event_page!(w, rx, cliff, Q, "8", "30182-11.html");
    w.force_rolls(BOARD_IN_ORDER);
    event_page!(w, rx, cliff, Q, "7", "30182-10.html");
    assert_eq!(
        item_count(&w, PLAYER, 5964),
        0,
        "10 medals for the small game"
    );
    // Picks 1, 2, 3, 5, 7 and 9 make the top row and both diagonals.
    let first = event(&mut w, &mut rx, Q, "10").expect("first pick");
    assert!(!first.contains("<?Cell"), "the board is filled in");
    for ask in ["20", "21", "23"] {
        assert!(event(&mut w, &mut rx, Q, ask).is_some(), "pick {ask}");
    }
    // A number already picked shows the "already chosen" page for the count.
    let again = event(&mut w, &mut rx, Q, "19").expect("repeat pick");
    let chosen = page("Q00384_WarehouseKeepersPastime", "30182-21.html", cliff);
    assert_eq!(
        again[..120],
        chosen[..120],
        "the 'already chosen' page for four picks"
    );
    assert!(event(&mut w, &mut rx, Q, "25").is_some(), "pick 7");
    w.force_rolls([0]);
    let last = event(&mut w, &mut rx, Q, "63").expect("sixth pick");
    assert!(last.contains("ff0000"), "the whole board, picks in red");
    assert_eq!(
        item_count(&w, PLAYER, 1888),
        1,
        "three lines in the small game: synthesis cokes"
    );
    // A seventh pick pays nothing.
    let _ = event(&mut w, &mut rx, Q, "60");
    assert_eq!(item_count(&w, PLAYER, 1888), 1);
    // A new small game with no line: picks 1, 2, 4, 6, 8 and 9.
    give(&mut w, 5964, 10);
    talk_page!(w, rx, baxt, Q, "30685-07.html");
    w.force_rolls(BOARD_IN_ORDER);
    event_page!(w, rx, baxt, Q, "7", "30685-10.html");
    let _ = event(&mut w, &mut rx, Q, "10");
    for ask in ["20", "22", "24", "26"] {
        assert!(event(&mut w, &mut rx, Q, ask).is_some(), "pick {ask}");
    }
    w.force_rolls([0]);
    assert!(event(&mut w, &mut rx, Q, "63").is_some());
    assert_eq!(
        item_count(&w, PLAYER, 4041),
        1,
        "no line in the small game: mold hardener"
    );
    talk_page!(w, rx, cliff, Q, "30182-06.html");
    event_page!(w, rx, cliff, Q, "6", "30182-08.html");
    assert!(done(&w, Q));
}

#[test]
fn q00386_stolen_dignity_bingo() {
    const Q: &str = "Q00386_StolenDignity";
    let (mut w, mut rx, n) = setup(58, &items([6363], &[5529]), &[30843]);
    talk_page!(w, rx, n[0], Q, "30843-01.htm");
    event_page!(w, rx, n[0], Q, "QUEST_ACCEPTED", "30843-05.htm");
    // Crimson Drake: below 202 of 1000.
    kill_with(&mut w, 20670, &[201]);
    kill_with(&mut w, 20670, &[202]);
    assert_eq!(item_count(&w, PLAYER, 6363), 1);
    event_page!(w, rx, n[0], Q, "3", "30843-09a.htm");
    event_page!(w, rx, n[0], Q, "9", "30843-09.html");
    give(&mut w, 6363, 99);
    talk_page!(w, rx, n[0], Q, "30843-07.html");
    w.force_rolls(BOARD_IN_ORDER);
    event_page!(w, rx, n[0], Q, "8", "30843-12.html");
    let _ = event(&mut w, &mut rx, Q, "10");
    for ask in ["20", "21", "23", "25"] {
        assert!(event(&mut w, &mut rx, Q, ask).is_some(), "pick {ask}");
    }
    w.force_rolls([0]);
    assert!(event(&mut w, &mut rx, Q, "63").is_some());
    assert_eq!(
        item_count(&w, PLAYER, 5529),
        4,
        "three lines: four Dragon Slayer edges"
    );
}

#[test]
fn q00426_quest_for_fishing_shot() {
    const Q: &str = "Q00426_QuestForFishingShot";
    let (mut w, mut rx, n) = setup(20, &items([7586], &[]), &[31562]);
    talk_page!(w, rx, n[0], Q, "01.htm");
    event_page!(w, rx, n[0], Q, "03.htm", "03.htm");
    talk_page!(w, rx, n[0], Q, "04.htm");
    // 20005: one more fluid below 45 of 1000.
    kill_with(&mut w, 20005, &[44]);
    kill_with(&mut w, 20005, &[45]);
    assert_eq!(item_count(&w, PLAYER, 7586), 1);
    // 21068 always gives 11, 12 below 565.
    kill_with(&mut w, 21068, &[999]);
    assert_eq!(item_count(&w, PLAYER, 7586), 12);
    // 21263 has no base fluid.
    kill_with(&mut w, 21263, &[649]);
    assert_eq!(item_count(&w, PLAYER, 7586), 13);
    // Added after aCis: one fluid, a second below 170.
    kill_with(&mut w, 21262, &[169]);
    assert_eq!(item_count(&w, PLAYER, 7586), 15);
    talk_page!(w, rx, n[0], Q, "05.htm");
}

#[test]
fn q00431_and_q00432_echo_crystals() {
    const Q31: &str = "Q00431_WeddingMarch";
    const Q32: &str = "Q00432_BirthdayPartySong";
    let (mut w, mut rx, n) = setup(38, &items([7540, 7541], &[7062, 7061]), &[31042, 31043]);
    let (kantabilon, octavia) = (n[0], n[1]);
    talk_page!(w, rx, kantabilon, Q31, "31042-01.htm");
    event_page!(w, rx, kantabilon, Q31, "31042-02.htm", "31042-02.htm");
    give(&mut w, 7540, 49);
    kill_with(&mut w, 20786, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q31), Some(2));
    talk_page!(w, rx, kantabilon, Q31, "31042-04.htm");
    event_page!(w, rx, kantabilon, Q31, "31042-05.htm", "31042-05.htm");
    assert_eq!(item_count(&w, PLAYER, 7062), 25);
    assert!(done(&w, Q31));
    talk_page!(w, rx, octavia, Q32, "31043-01.htm");
    event_page!(w, rx, octavia, Q32, "31043-02.htm", "31043-02.htm");
    give(&mut w, 7541, 49);
    kill_with(&mut w, 21103, &[1]);
    kill_with(&mut w, 21103, &[0]);
    talk_page!(w, rx, octavia, Q32, "31043-04.htm");
    event_page!(w, rx, octavia, Q32, "31043-06.htm", "31043-05.htm");
    assert_eq!(item_count(&w, PLAYER, 7061), 25);
    assert!(done(&w, Q32));
}

/// The page of the musician links to the crystals; the score is kept.
#[test]
fn echo_crystals_from_a_score() {
    const TRAVEL_SCORE: i32 = 4410;
    const TRAVEL_CRYSTAL: i32 = 4411;
    let (mut w, mut rx, n) = setup(20, &items([], &[TRAVEL_SCORE, TRAVEL_CRYSTAL]), &[31042]);
    let default_page =
        std::fs::read_to_string("../../dist/game/data/html/default/31042.htm").unwrap();
    assert!(
        default_page.contains("Script EchoCrystals 4410\">[Create an Echo Crystal - Travel Theme]")
    );
    assert!(
        talk(&mut w, &mut rx, n[0], "EchoCrystals")
            .unwrap()
            .contains("Echo Crystals")
    );
    let mut order = |w: &mut World| event(w, &mut rx, "EchoCrystals", "4410").unwrap();
    assert!(order(&mut w).contains("if you don't bring me a score"));
    give(&mut w, TRAVEL_SCORE, 1);
    assert!(order(&mut w).contains("it'll cost you 200 adena"));
    give(&mut w, 57, 250);
    assert!(order(&mut w).contains("Here is your crystal"));
    assert_eq!(
        [TRAVEL_CRYSTAL, TRAVEL_SCORE, 57].map(|item| item_count(&w, PLAYER, item)),
        [1, 1, 50]
    );
}
