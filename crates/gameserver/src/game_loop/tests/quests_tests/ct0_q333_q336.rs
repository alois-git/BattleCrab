//! Tests of quests 333 to 336.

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
    let quest = [
        3675, 3676, 3677, 3848, 3849, 3850, 3851, 3671, 3672, 3673, 3674,
    ];
    let (mut w, mut rx, n) = setup(
        25,
        &items(quest, &[1369, 3440, 3441, 3444, 1061, 1463, 2510, 735, 736]),
        &[30735, 30736, 30737],
    );
    let (sophya, redfoot, morgan) = (n[0], n[1], n[2]);
    talk_page!(w, rx, sophya, Q, "30735-02.htm");
    give(&mut w, 1369, 1);
    talk_page!(w, rx, sophya, Q, "30735-03.htm");
    event_page!(w, rx, sophya, Q, "30735-04.htm", "30735-04.htm");
    talk_page!(w, rx, sophya, Q, "30735-14.htm");
    event_page!(w, rx, sophya, Q, "30735-10.htm", "30735-10.htm");
    assert_eq!(
        item_count(&w, PLAYER, 3671),
        1,
        "the Execution Ground letter"
    );
    kill_with(&mut w, 20171, &[0, 59_999]);
    kill_with(&mut w, 20171, &[500_000, 60_000]);
    assert_eq!(
        (item_count(&w, PLAYER, 3848), item_count(&w, PLAYER, 3440)),
        (1, 1),
        "an ash and a cargo box"
    );
    kill_with(&mut w, 20207, &[]);
    assert_eq!(
        item_count(&w, PLAYER, 3849),
        0,
        "no letter for the hideaway"
    );
    give(&mut w, 3848, 19);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, sophya, Q, "30735-23.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 3675)),
        (700, 1),
        "20 ashes, one claw"
    );
    talk_page!(w, rx, redfoot, Q, "30736-02.htm");
    give(&mut w, 57, 1000);
    w.force_rolls([0, 0]);
    event_page!(w, rx, redfoot, Q, "30736-03.htm", "30736-04a.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3444), item_count(&w, PLAYER, 3440)),
        (1, 0),
        "an apple out of the box"
    );
    event_page!(w, rx, redfoot, Q, "30736-03.htm", "30736-05.htm");
    give(&mut w, 3441, 1);
    talk_page!(w, rx, morgan, Q, "30737-02.htm");
    event_page!(w, rx, morgan, Q, "30737-06.htm", "30737-03.htm");
    assert_eq!(item_count(&w, PLAYER, 3677), 1, "a guild coin");
    give(&mut w, 3675, 9);
    w.force_rolls([0]);
    event_page!(w, rx, sophya, Q, "30735-16.htm", "30735-17a.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3676), item_count(&w, PLAYER, 1061)),
        (1, 20)
    );
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, sophya, Q, "30735-26.htm", "30735-26.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 1369)),
        (12400, 0)
    );
    assert!(done(&w, Q));
}

#[test]
fn q00333_redfoot_sells_three_tips() {
    const Q: &str = "Q00333_HuntOfTheBlackLion";
    let (mut w, mut rx, n) = setup(25, &items([3671], &[1369]), &[30736]);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 57, 2000);
    talk_page!(w, rx, n[0], Q, "30736-01.htm");
    for (roll, page) in [
        (0, "30736-08a.htm"),
        (99, "30736-08t.htm"),
        (52, "30736-08k.htm"),
    ] {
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
    kill_with(&mut w, 27139, &[0]);
    assert_eq!(
        (item_count(&w, PLAYER, 3679), quest_cond(&w, PLAYER, Q)),
        (1, Some(2))
    );
    talk_page!(w, rx, matild, Q, "30738-05.htm");
    event_page!(w, rx, matild, Q, "30738-06.htm", "30738-06.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3680), quest_cond(&w, PLAYER, Q)),
        (1, Some(3))
    );
    for &item in &ingredients[..7] {
        give(&mut w, item, 1);
    }
    kill_with(&mut w, 20249, &[10]);
    assert_eq!(item_count(&w, PLAYER, 3691), 0, "10% missed");
    kill_with(&mut w, 20249, &[9]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4), "all eight ingredients");
    talk_page!(w, rx, matild, Q, "30738-08.htm");
    event_page!(w, rx, matild, Q, "30738-10.htm", "30738-10.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3467), item_count(&w, PLAYER, 3682)),
        (1, 1),
        "a potion and the orb"
    );
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3691)),
        (Some(0), 0)
    );
    talk_page!(w, rx, matild, Q, "30738-11.htm");
    event_page!(w, rx, matild, Q, "30738-14.htm", "30738-15.htm");
    let adena = adena_of(&w, PLAYER);
    w.force_rolls([33]);
    event_page!(w, rx, matild, Q, "30738-17.htm", "30738-17.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 3467)),
        (10000, 0),
        "the wish of wealth"
    );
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
    let (mut w, mut rx, n) = setup(30, &items([], &[3467, 3682, 3683]), &[30738]);
    for id in [27135, 27136, 30742] {
        register_npc(&mut w, id, "Summoned", 30);
    }
    seed_started(&mut w, PLAYER, Q, 0);
    // Nothing can spawn at (0, 0), where test players stand.
    w.objects
        .get_component_mut::<crate::model::components::space::Position>(&PLAYER)
        .unwrap()
        .x = 10;
    give(&mut w, 3467, 2);
    give(&mut w, 3682, 1);
    talk_page!(w, rx, n[0], Q, "30738-11.htm");
    w.force_rolls([32]);
    event_page!(w, rx, n[0], Q, "30738-17.htm", "30738-17.htm");
    assert_eq!(npcs_of(&mut w, 27135).len(), 3, "three Grimas");
    w.force_rolls([49]);
    event_page!(w, rx, n[0], Q, "30738-16.htm", "30738-16.htm");
    assert_eq!(npcs_of(&mut w, 27136).len(), 3, "three succubi");
    kill_with(&mut w, 27135, &[0]);
    assert_eq!(
        adena_of(&w, PLAYER),
        0,
        "a Grima pays the wish of wealth only"
    );
    kill_with(&mut w, 27136, &[28]);
    kill_with(&mut w, 27136, &[27]);
    kill_with(&mut w, 27136, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 3683),
        1,
        "one forbidden love scroll for one wish"
    );
    w.clear_forced_rolls();
    give(&mut w, 3467, 1);
    talk_page!(w, rx, n[0], Q, "30738-11.htm");
    w.force_rolls([32]);
    event_page!(w, rx, n[0], Q, "30738-17.htm", "30738-17.htm");
    kill_with(&mut w, 27135, &[33]);
    kill_with(&mut w, 27135, &[32, 1]);
    assert_eq!(adena_of(&w, PLAYER), 900_000);
    kill_with(&mut w, 27135, &[]);
    assert_eq!(adena_of(&w, PLAYER), 900_000, "one reward for one wish");
    advance_ticks(&mut w, 2_010);
    assert!(
        npcs_of(&mut w, 27135).is_empty() && npcs_of(&mut w, 27136).is_empty(),
        "they leave after 200 s"
    );
}

#[test]
fn q00334_rupina_pays_only_the_one_who_wished() {
    const Q: &str = "Q00334_TheWishingPotion";
    let (mut w, mut rx, n) = setup(
        30,
        &items([], &[3467, 3682, 931, 1979, 1980, 2952, 2953]),
        &[30738, 30742],
    );
    seed_started(&mut w, PLAYER, Q, 0);
    let gifts = |w: &World| [931, 1979, 1980, 2952, 2953].map(|item| item_count(w, PLAYER, item));
    talk(&mut w, &mut rx, n[1], Q);
    assert_eq!(gifts(&w), [0; 5]);
    give(&mut w, 3467, 1);
    give(&mut w, 3682, 1);
    talk_page!(w, rx, n[0], Q, "30738-11.htm");
    w.force_rolls([50]);
    event_page!(w, rx, n[0], Q, "30738-16.htm", "30738-16.htm");
    w.force_rolls([4, 1]);
    talk_page!(w, rx, n[1], Q, "30742-02.htm");
    assert_eq!(gifts(&w), [0, 0, 1, 0, 0]);
}

#[test]
fn q00334_the_kings_pay_a_demon_part_or_call_the_next_one() {
    const Q: &str = "Q00334_TheWishingPotion";
    let kings = [27153, 27154, 27155, 27138];
    let (mut w, _rx, _) = setup(30, &items([], &[1979, 1980, 2952, 2953]), &[]);
    for king in kings {
        register_npc(&mut w, king, "King", 30);
    }
    w.objects
        .get_component_mut::<crate::model::components::space::Position>(&PLAYER)
        .unwrap()
        .x = 10;
    seed_started(&mut w, PLAYER, Q, 0);
    let make_wish = |w: &mut World| {
        let quests = w
            .objects
            .get_component_mut::<model::components::social::Quests>(&PLAYER)
            .unwrap();
        quests
            .0
            .get_mut(Q)
            .unwrap()
            .vars
            .insert("wish".into(), "3".into());
    };
    make_wish(&mut w);
    for pair in kings.windows(2) {
        kill_with(&mut w, pair[0], &[0]);
        assert_eq!(
            npcs_of(&mut w, pair[1]).len(),
            1,
            "{} follows {}",
            pair[1],
            pair[0]
        );
    }
    kill_with(&mut w, 27138, &[]);
    assert_eq!(adena_of(&w, PLAYER), 1_406_956);
    kill_with(&mut w, 27138, &[]);
    assert_eq!(adena_of(&w, PLAYER), 1_406_956, "one reward for one wish");
    make_wish(&mut w);
    kill_with(&mut w, 27153, &[1, 0]);
    assert_eq!(item_count(&w, PLAYER, 1979), 1, "a part of the Demon set");
}

#[test]
fn q00335_the_song_of_the_hunter() {
    const Q: &str = "Q00335_TheSongOfTheHunter";
    let goals = [
        3695, 3692, 3709, 3710, 3716, 3729, 3771, 3694, 3697, 3471, 3698,
    ];
    let (mut w, mut rx, n) = setup(35, &items(goals, &[]), &[30744, 30745, 30746]);
    let (grey, tor, cybellin) = (n[0], n[1], n[2]);
    talk_page!(w, rx, grey, Q, "30744_02.htm");
    event_page!(w, rx, grey, Q, "30744_03.htm", "30744_03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3695), quest_cond(&w, PLAYER, Q)),
        (1, Some(1))
    );
    talk_page!(w, rx, grey, Q, "30744_05.htm");
    kill_with(&mut w, 20550, &[74]);
    kill_with(&mut w, 20550, &[75]);
    assert_eq!(item_count(&w, PLAYER, 3709), 1, "a basilisk scale at 75%");
    // Three of the six goals pass the first circle.
    give(&mut w, 3709, 39);
    give(&mut w, 3710, 20);
    give(&mut w, 3716, 30);
    talk_page!(w, rx, grey, Q, "30744_06.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3692), quest_cond(&w, PLAYER, Q)),
        (1, Some(2))
    );
    assert_eq!(item_count(&w, PLAYER, 3709), 0);
    // Tor's requests.
    talk_page!(w, rx, tor, Q, "30745_01b.htm");
    w.force_rolls([4, 0, 2, 1, 3]);
    let list = event(&mut w, &mut rx, Q, "30745-list1").expect("Tor's list");
    assert!(
        list.contains("30745-request-3727") && list.contains("30745-request-3731"),
        "{list}"
    );
    event_page!(w, rx, tor, Q, "30745-request-3729", "30745-3729.htm");
    kill_with(&mut w, 20565, &[99]);
    assert_eq!(item_count(&w, PLAYER, 3771), 1, "golem shards at 100%");
    talk_page!(w, rx, tor, Q, "30745_05.htm");
    give(&mut w, 3771, 49);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, tor, Q, "30745_06a.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 3694)),
        (9480, 1),
        "paid and a laurel pin"
    );
    // Cybellin's blood crystals.
    talk_page!(w, rx, cybellin, Q, "30746_02.htm");
    event_page!(w, rx, cybellin, Q, "30746_03.htm", "30746_03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3471), item_count(&w, PLAYER, 3698)),
        (1, 1)
    );
    talk_page!(w, rx, cybellin, Q, "30746_04.htm");
}

#[test]
fn q00335_some_monsters_drop_several_items() {
    const Q: &str = "Q00335_TheSongOfTheHunter";
    let (mut w, _rx, _) = setup(45, &items([3692, 3732, 3735, 3774, 3777], &[]), &[]);
    seed_started(&mut w, PLAYER, Q, 2);
    give(&mut w, 3692, 1);
    give(&mut w, 3732, 1);
    kill_with(&mut w, 20550, &[49]);
    kill_with(&mut w, 20550, &[50]);
    assert_eq!(item_count(&w, PLAYER, 3774), 3, "1 or 2 basilisk claws");
    give(&mut w, 3774, 96);
    kill_with(&mut w, 20550, &[49]);
    assert_eq!(
        item_count(&w, PLAYER, 3774),
        100,
        "never more than asked for"
    );
    inventory::take_items(&mut w, 1, PLAYER, 3732, 1);
    give(&mut w, 3735, 1);
    kill_with(&mut w, 20554, &[99]);
    assert_eq!(item_count(&w, PLAYER, 3777), 2, "2 skulls from a Grandis");
}

#[test]
fn q00335_tor_never_offers_the_same_request_twice() {
    const Q: &str = "Q00335_TheSongOfTheHunter";
    let (mut w, mut rx, n) = setup(45, &items([3692], &[]), &[30745]);
    seed_started(&mut w, PLAYER, Q, 2);
    give(&mut w, 3692, 1);
    talk(&mut w, &mut rx, n[0], Q);
    w.force_rolls([4, 4, 2, 1, 3, 5, 6, 7, 8, 9]);
    let list = event(&mut w, &mut rx, Q, "30745-list1").expect("Tor's list");
    for index in 5..10 {
        assert!(
            list.contains(&format!("30745-request-{}", 3727 + index)),
            "{list}"
        );
    }
}

/// Tor hands out any request id, even one that is not on his list.
#[test]
fn q00335_kept_bug_any_request_is_handed_out() {
    const Q: &str = "Q00335_TheSongOfTheHunter";
    let (mut w, mut rx, n) = setup(45, &items([3692, 3747], &[]), &[30745]);
    seed_started(&mut w, PLAYER, Q, 2);
    give(&mut w, 3692, 1);
    talk(&mut w, &mut rx, n[0], Q);
    event_page!(w, rx, n[0], Q, "30745-request-3747", "30745-3747.htm");
    assert_eq!(
        item_count(&w, PLAYER, 3747),
        1,
        "an A-grade request without a list"
    );
}

#[test]
fn q00336_coins_of_magic() {
    const Q: &str = "Q00336_CoinsOfMagic";
    let coins: Vec<i32> = (3472..=3498).collect();
    let (mut w, mut rx, n) = setup(
        39,
        &items([3811, 3812, 3813, 3814, 3815], &coins),
        &[30232, 30702, 30183, 30078],
    );
    let (sorint, bernard, hagger, pano) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_01.htm");
    set_level(&mut w, 40);
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_02.htm");
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "QUEST_ACCEPTED",
        "warehouse_keeper_sorint_q0336_05.htm"
    );
    assert_eq!(item_count(&w, PLAYER, 3811), 1, "the coin diagram");
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_06.html");
    talk_page!(w, rx, bernard, Q, "union_president_bernard_q0336_01.html");
    event_page!(
        w,
        rx,
        bernard,
        Q,
        "2",
        "union_president_bernard_q0336_03.html"
    );
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // Kaldis's coin: the killer counts twice in the pick.
    kill_with(&mut w, 20644, &[1, 1]);
    assert_eq!(item_count(&w, PLAYER, 3812), 0);
    kill_with(&mut w, 20645, &[0, 0, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 3812), quest_cond(&w, PLAYER, Q)),
        (1, Some(3))
    );
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_07.html");
    assert_eq!(
        (item_count(&w, PLAYER, 3815), item_count(&w, PLAYER, 3811)),
        (1, 0),
        "rank 3 membership"
    );
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_10.html");
    talk_page!(w, rx, pano, Q, "pano_q0336_54.html");
    // Coin drops at memo 3.
    kill_with(&mut w, 20674, &[0, 0, 0]);
    assert_eq!(
        item_count(&w, PLAYER, 3482),
        1,
        "a gold wyvern from a doom knight"
    );
    // Hagger trades 10 unicorns for a werewolf at choice 31.
    talk_page!(w, rx, hagger, Q, "hagger_q0336_01.html");
    event_page!(w, rx, hagger, Q, "3", "hagger_q0336_04.html");
    give(&mut w, 3472, 10);
    event_page!(w, rx, hagger, Q, "10", "hagger_q0336_07.html");
    assert_eq!(
        (item_count(&w, PLAYER, 3472), item_count(&w, PLAYER, 3473)),
        (0, 1)
    );
    event_page!(w, rx, hagger, Q, "10", "hagger_q0336_10.html");
    // Moving up to rank 2.
    talk_page!(w, rx, sorint, Q, "warehouse_keeper_sorint_q0336_10.html");
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "5",
        "warehouse_keeper_sorint_q0336_13.html"
    );
    for coin in [3475, 3483, 3485, 3491, 3494] {
        give(&mut w, coin, 1);
    }
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "5",
        "warehouse_keeper_sorint_q0336_16.html"
    );
    assert_eq!(
        (item_count(&w, PLAYER, 3814), quest_cond(&w, PLAYER, Q)),
        (1, Some(9))
    );
    // Equipment for coins.
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "24",
        "warehouse_keeper_sorint_q0336_24.html"
    );
    give(&mut w, 3488, 1);
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "24",
        "warehouse_keeper_sorint_q0336_24e.html"
    );
    assert_eq!(item_count(&w, PLAYER, 3488), 0);
    event_page!(
        w,
        rx,
        sorint,
        Q,
        "100",
        "warehouse_keeper_sorint_q0336_18a.html"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00336_the_guessing_game() {
    const Q: &str = "Q00336_CoinsOfMagic";
    let coins: Vec<i32> = (3472..=3498).collect();
    let (mut w, mut rx, n) = setup(40, &items([3813, 3814, 3815], &coins), &[30183, 30078]);
    seed_started(&mut w, PLAYER, Q, 4);
    give(&mut w, 3813, 1);
    let hagger = n[0];
    talk_page!(w, rx, hagger, Q, "hagger_q0336_01.html");
    event_page!(w, rx, hagger, Q, "2", "hagger_q0336_03.html");
    give(&mut w, 3490, 8);
    // The answer is 57: coin 1, coin 2 and coin 3 give 1 + 2 * 4 + 3 * 16.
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
    assert_eq!(
        item_count(&w, PLAYER, 3494),
        1,
        "choice 21 wins a silver golem"
    );
    // Pano's third stake is won back as a Blood Dragon.
    talk_page!(w, rx, n[1], Q, "pano_q0336_01.html");
    event_page!(w, rx, n[1], Q, "1", "pano_q0336_02.html");
    give(&mut w, 3474, 100);
    w.force_rolls([0, 1, 2]);
    event_page!(w, rx, n[1], Q, "8", "pano_q0336_11.html");
    for guess in ["15", "17", "19"] {
        event(&mut w, &mut rx, Q, guess);
    }
    assert_eq!(
        (item_count(&w, PLAYER, 3477), item_count(&w, PLAYER, 3493)),
        (1, 0)
    );
}
