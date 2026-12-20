//! Tests of the long CT_0 quests Q333–Q336. Same patterns as
//! `ct0_q222_q263.rs`: real bypasses, pages compared with the shipped files.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, set_level, setup, talk_page};
use super::*;

/// Quest items `quest`, plus plain items `rewards`.
fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

#[test]
fn q00333_hunt_of_the_black_lion() {
    const Q: &str = "Q00333_HuntOfTheBlackLion";
    let quest = [3675, 3676, 3677, 3848, 3849, 3850, 3851, 3671, 3672, 3673, 3674];
    let (mut w, mut rx, n) =
        setup(25, &items(quest, &[1369, 3440, 3441, 3444, 1061, 1463, 2510, 735, 736]), &[30735, 30736, 30737]);
    let (sophya, redfoot, morgan) = (n[0], n[1], n[2]);
    talk_page!(w, rx, sophya, Q, "30735-02.htm");
    give(&mut w, 1369, 1);
    talk_page!(w, rx, sophya, Q, "30735-03.htm");
    event_page!(w, rx, sophya, Q, "30735-04.htm", "30735-04.htm");
    talk_page!(w, rx, sophya, Q, "30735-14.htm");
    event_page!(w, rx, sophya, Q, "30735-10.htm", "30735-10.htm");
    assert_eq!(item_count(&w, PLAYER, 3671), 1, "the Execution Ground letter");
    kill_with(&mut w, 20171, &[0, 59_999]);
    kill_with(&mut w, 20171, &[500_000, 60_000]);
    assert_eq!((item_count(&w, PLAYER, 3848), item_count(&w, PLAYER, 3440)), (1, 1), "an ash and a cargo box");
    kill_with(&mut w, 20207, &[]);
    assert_eq!(item_count(&w, PLAYER, 3849), 0, "no letter for the hideaway");
    give(&mut w, 3848, 19);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, sophya, Q, "30735-23.htm");
    assert_eq!((adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 3675)), (700, 1), "20 ashes, one claw");
    talk_page!(w, rx, redfoot, Q, "30736-02.htm");
    give(&mut w, 57, 1000);
    w.force_rolls([0, 0]);
    event_page!(w, rx, redfoot, Q, "30736-03.htm", "30736-04a.htm");
    assert_eq!((item_count(&w, PLAYER, 3444), item_count(&w, PLAYER, 3440)), (1, 0), "an apple out of the box");
    event_page!(w, rx, redfoot, Q, "30736-03.htm", "30736-05.htm");
    give(&mut w, 3441, 1);
    talk_page!(w, rx, morgan, Q, "30737-02.htm");
    event_page!(w, rx, morgan, Q, "30737-06.htm", "30737-03.htm");
    assert_eq!(item_count(&w, PLAYER, 3677), 1, "a guild coin");
    give(&mut w, 3675, 9);
    w.force_rolls([0]);
    event_page!(w, rx, sophya, Q, "30735-16.htm", "30735-17a.htm");
    assert_eq!((item_count(&w, PLAYER, 3676), item_count(&w, PLAYER, 1061)), (1, 20));
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, sophya, Q, "30735-26.htm", "30735-26.htm");
    assert_eq!((adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 1369)), (12400, 0));
    assert!(done(&w, Q));
}

#[test]
fn q00333_redfoot_sells_three_tips() {
    const Q: &str = "Q00333_HuntOfTheBlackLion";
    let (mut w, mut rx, n) = setup(25, &items([3671], &[1369]), &[30736]);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 57, 2000);
    talk_page!(w, rx, n[0], Q, "30736-01.htm");
    for (roll, page) in [(0, "30736-08a.htm"), (99, "30736-08t.htm"), (52, "30736-08k.htm")] {
        w.force_rolls([roll]);
        event_page!(w, rx, n[0], Q, "30736-07.htm", page);
    }
    assert_eq!(adena_of(&w, PLAYER), 2000 - 200 - 400 - 600);
    event_page!(w, rx, n[0], Q, "30736-07.htm", "30736-07.htm");
}

#[test]
fn q00334_the_wishing_potion() {
    const Q: &str = "Q00334_TheWishingPotion";
    let ingredients = [3684, 3685, 3686, 3687, 3688, 3689, 3690, 3691];
    let mut quest = vec![3678, 3679, 3680, 3681];
    quest.extend(ingredients);
    let (mut w, mut rx, n) = setup(29, &items(quest, &[3467, 3682, 3683]), &[30738, 30557]);
    let (matild, torai) = (n[0], n[1]);
    talk_page!(w, rx, matild, Q, "30738-21.htm");
    set_level(&mut w, 30);
    talk_page!(w, rx, matild, Q, "30738-01.htm");
    event_page!(w, rx, matild, Q, "30738-03.htm", "30738-03.htm");
    assert_eq!(item_count(&w, PLAYER, 3678), 1);
    talk_page!(w, rx, matild, Q, "30738-04.htm");
    kill_with(&mut w, 27139, &[0, 50]);
    assert_eq!((item_count(&w, PLAYER, 3679), quest_cond(&w, PLAYER, Q)), (1, Some(2)));
    talk_page!(w, rx, matild, Q, "30738-05.htm");
    event_page!(w, rx, matild, Q, "30738-06.htm", "30738-06.htm");
    assert_eq!((item_count(&w, PLAYER, 3680), quest_cond(&w, PLAYER, Q)), (1, Some(3)));
    for &item in &ingredients[..7] {
        give(&mut w, item, 1);
    }
    kill_with(&mut w, 20249, &[25, 99]);
    assert_eq!(item_count(&w, PLAYER, 3691), 0, "25% missed");
    kill_with(&mut w, 20249, &[24, 99]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4), "all eight ingredients");
    talk_page!(w, rx, matild, Q, "30738-08.htm");
    event_page!(w, rx, matild, Q, "30738-10.htm", "30738-10.htm");
    assert_eq!((item_count(&w, PLAYER, 3467), item_count(&w, PLAYER, 3682)), (1, 1), "a potion and the orb");
    assert_eq!((quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3691)), (Some(0), 0));
    talk_page!(w, rx, matild, Q, "30738-11.htm");
    event_page!(w, rx, matild, Q, "30738-14.htm", "30738-15.htm");
    let adena = adena_of(&w, PLAYER);
    w.force_rolls([33]);
    event_page!(w, rx, matild, Q, "30738-17.htm", "30738-17.htm");
    assert_eq!((adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 3467)), (10000, 0), "the wish of wealth");
    event_page!(w, rx, matild, Q, "30738-18.htm", "30738-14.htm");
    // Brewing again after the first potion.
    talk_page!(w, rx, matild, Q, "30738-12.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    give(&mut w, 3683, 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, torai, Q, "30557-01.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 500_000);
}

#[test]
fn q00334_wishes_summon_monsters() {
    const Q: &str = "Q00334_TheWishingPotion";
    let (mut w, mut rx, n) = setup(30, &items([], &[3467, 3470, 3682, 3683]), &[30738]);
    for id in [27135, 27136, 30742] {
        register_npc(&mut w, id, "Summoned", 30);
    }
    seed_started(&mut w, PLAYER, Q, 0);
    // `addSpawn` refuses (0, 0), where test players stand.
    w.objects.get_component_mut::<crate::model::components::space::Position>(&PLAYER).unwrap().x = 10;
    give(&mut w, 3467, 2);
    give(&mut w, 3682, 1);
    talk_page!(w, rx, n[0], Q, "30738-11.htm");
    w.force_rolls([32]);
    event_page!(w, rx, n[0], Q, "30738-17.htm", "30738-17.htm");
    assert_eq!(npcs_of(&mut w, 27135).len(), 3, "three Grimas");
    w.force_rolls([49]);
    event_page!(w, rx, n[0], Q, "30738-16.htm", "30738-16.htm");
    assert_eq!(npcs_of(&mut w, 27136).len(), 3, "three succubi");
    kill_with(&mut w, 27135, &[9, 4]);
    assert_eq!(item_count(&w, PLAYER, 3470), 5, "a Grima's gold bars");
    kill_with(&mut w, 27136, &[2]);
    assert_eq!(item_count(&w, PLAYER, 3683), 1, "a forbidden love scroll");
}

/// Kept CT_0 bug: nothing creates the quest state, so Grey never offers it.
#[test]
fn q00335_kept_bug_the_quest_cannot_be_started() {
    const Q: &str = "Q00335_TheSongOfTheHunter";
    let (mut w, mut rx, n) = setup(40, &items([3695], &[]), &[30744, 30745]);
    let html = talk(&mut w, &mut rx, n[0], Q).expect("a page");
    assert_ne!(html, page(Q, "30744_02.htm", n[0]), "no quest offer");
    event(&mut w, &mut rx, Q, "30744_03.htm");
    assert!(quest_of(&w, PLAYER, Q).is_none());
    assert_eq!(item_count(&w, PLAYER, 3695), 0);
    // Even a started state is useless: kills want STARTED and COMPLETED.
    seed_started(&mut w, PLAYER, Q, 1);
    talk_page!(w, rx, n[0], Q, "30744_02.htm");
    give(&mut w, 3695, 1);
    kill_with(&mut w, 20550, &[]);
}

#[test]
fn q00336_coins_of_magic() {
    const Q: &str = "Q00336_CoinsOfMagic";
    let coins: Vec<i32> = (3472..=3498).collect();
    let (mut w, mut rx, n) =
        setup(39, &items([3811, 3812, 3813, 3814, 3815], &coins), &[30232, 30702, 30183, 30078]);
    let (sorint, bernard, hagger, pano) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_01.htm");
    set_level(&mut w, 40);
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_02.htm");
    event_page!(w, rx, sorint, Q, "QUEST_ACCEPTED", "warehouse_keeper_sorint_q0336_05.htm");
    assert_eq!(item_count(&w, PLAYER, 3811), 1, "the coin diagram");
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_06.html");
    talk_page!(w, rx, bernard, Q, "union_president_bernard_q0336_01.html");
    event_page!(w, rx, bernard, Q, "2", "union_president_bernard_q0336_03.html");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // Kaldis's coin: the killer counts twice in the pick.
    kill_with(&mut w, 20644, &[1, 63]);
    assert_eq!(item_count(&w, PLAYER, 3812), 0);
    kill_with(&mut w, 20645, &[0, 62, 0]);
    assert_eq!((item_count(&w, PLAYER, 3812), quest_cond(&w, PLAYER, Q)), (1, Some(3)));
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_07.html");
    assert_eq!((item_count(&w, PLAYER, 3815), item_count(&w, PLAYER, 3811)), (1, 0), "rank 3 membership");
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_10.html");
    talk_page!(w, rx, pano, Q, "pano_q0336_54.html");
    // Coin drops at memo 3.
    kill_with(&mut w, 20674, &[0, 209, 0]);
    assert_eq!(item_count(&w, PLAYER, 3482), 1, "a gold wyvern from a doom knight");
    // Hagger trades 10 unicorns for a werewolf at choice 31.
    talk_page!(w, rx, hagger, Q, "hagger_q0336_01.html");
    event_page!(w, rx, hagger, Q, "3", "hagger_q0336_04.html");
    give(&mut w, 3472, 10);
    event_page!(w, rx, hagger, Q, "10", "hagger_q0336_07.html");
    assert_eq!((item_count(&w, PLAYER, 3472), item_count(&w, PLAYER, 3473)), (0, 1));
    event_page!(w, rx, hagger, Q, "10", "hagger_q0336_10.html");
    // Moving up to rank 2.
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_10.html");
    event_page!(w, rx, sorint, Q, "5", "warehouse_keeper_sorint_q0336_13.html");
    for coin in [3475, 3483, 3485, 3491, 3494] {
        give(&mut w, coin, 1);
    }
    event_page!(w, rx, sorint, Q, "5", "warehouse_keeper_sorint_q0336_16.html");
    assert_eq!((item_count(&w, PLAYER, 3814), quest_cond(&w, PLAYER, Q)), (1, Some(9)));
    // Equipment for coins.
    event_page!(w, rx, sorint, Q, "24", "warehouse_keeper_sorint_q0336_24.html");
    give(&mut w, 3488, 1);
    event_page!(w, rx, sorint, Q, "24", "warehouse_keeper_sorint_q0336_24e.html");
    assert_eq!(item_count(&w, PLAYER, 3488), 0);
    event_page!(w, rx, sorint, Q, "100", "warehouse_keeper_sorint_q0336_18a.html");
    assert!(done(&w, Q));
}

#[test]
fn q00336_the_guessing_game() {
    const Q: &str = "Q00336_CoinsOfMagic";
    let coins: Vec<i32> = (3472..=3498).collect();
    let (mut w, mut rx, n) = setup(40, &items([3813, 3814, 3815], &coins), &[30183]);
    seed_started(&mut w, PLAYER, Q, 4);
    give(&mut w, 3813, 1);
    let hagger = n[0];
    talk_page!(w, rx, hagger, Q, "hagger_q0336_01.html");
    event_page!(w, rx, hagger, Q, "2", "hagger_q0336_03.html");
    give(&mut w, 3490, 8);
    // Answer: first coin 1, second 2, third 3 → 1 + 2*4 + 3*16 = 57.
    w.force_rolls([0, 1, 2]);
    event_page!(w, rx, hagger, Q, "7", "hagger_q0336_11.html");
    assert_eq!(item_count(&w, PLAYER, 3490), 0, "8 unicorns staked");
    // A guess picks the high digit (13–15), the middle one (16–18), then
    // the low one (19–21). 1,2,1 gets two of 3,2,1 right.
    event_page!(w, rx, hagger, Q, "13", "hagger_q0336_14.html");
    event_page!(w, rx, hagger, Q, "17", "hagger_q0336_18.html");
    event_page!(w, rx, hagger, Q, "19", "hagger_q0336_51.html");
    event_page!(w, rx, hagger, Q, "15", "hagger_q0336_16.html");
    event_page!(w, rx, hagger, Q, "17", "hagger_q0336_18.html");
    event_page!(w, rx, hagger, Q, "19", "hagger_q0336_20.html");
    assert_eq!(item_count(&w, PLAYER, 3494), 1, "choice 21 wins a silver golem");
}
