//! Tests of quests 337 to 347.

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

fn set_class(world: &mut World, class_id: i32) {
    let p = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    p.class_id = class_id;
    p.base_class_id = class_id;
}

#[test]
fn q00337_audience_with_the_land_dragon() {
    const Q: &str = "Q00337_AudienceWithTheLandDragon";
    let quest = [
        3852, 3864, 3857, 3858, 3855, 3856, 3854, 3853, 3859, 3862, 3860, 3863, 3890, 3861,
    ];
    let npcs = [30753, 30857, 30498, 30754, 30755];
    let (mut w, mut rx, n) = setup(50, &items(quest, &[3865]), &npcs);
    let (gabrielle, orven, moke, gilmore, theodric) = (n[0], n[1], n[2], n[3], n[4]);
    talk_page!(w, rx, gabrielle, Q, "30753-01.htm");
    event_page!(w, rx, gabrielle, Q, "30753-05.htm", "30753-05.htm");
    assert_eq!(item_count(&w, PLAYER, 3852), 1, "Gabrielle's feather");
    talk_page!(w, rx, orven, Q, "30857-01.htm");
    kill_with(&mut w, 27171, &[]);
    assert_eq!(item_count(&w, PLAYER, 3857), 1);
    talk_page!(w, rx, orven, Q, "30857-02.htm");
    assert_eq!(item_count(&w, PLAYER, 3864), 1, "the first watchman's mark");
    talk_page!(w, rx, orven, Q, "30857-03.htm");
    kill_with(&mut w, 27171, &[]);
    assert_eq!(item_count(&w, PLAYER, 3857), 0, "Orven's request is done");
    give(&mut w, 3864, 3);
    talk_page!(w, rx, gabrielle, Q, "30753-08.htm");
    event_page!(w, rx, gabrielle, Q, "30753-09.htm", "30753-09.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3864)),
        (Some(2), 0)
    );
    kill_with(&mut w, 27168, &[]);
    assert_eq!(
        item_count(&w, PLAYER, 3862),
        0,
        "Moke's request not opened yet"
    );
    talk_page!(w, rx, moke, Q, "30498-01.htm");
    kill_with(&mut w, 27168, &[]);
    give(&mut w, 3859, 1);
    talk_page!(w, rx, moke, Q, "30498-03.htm");
    assert_eq!(item_count(&w, PLAYER, 3864), 1);
    give(&mut w, 3864, 1);
    talk_page!(w, rx, gabrielle, Q, "30753-11.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3890)),
        (Some(3), 1)
    );
    talk_page!(w, rx, theodric, Q, "30755-02.htm");
    talk_page!(w, rx, gilmore, Q, "30754-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    give(&mut w, 3861, 1);
    talk_page!(w, rx, theodric, Q, "30755-04.htm");
    event_page!(w, rx, theodric, Q, "30755-05.htm", "30755-05.htm");
    assert_eq!(item_count(&w, PLAYER, 3865), 1, "the portal stone");
    assert!(done(&w, Q));
}

#[test]
fn q00337_the_blood_queens_followers_leave_after_three_minutes() {
    const Q: &str = "Q00337_AudienceWithTheLandDragon";
    let (mut w, _rx, _) = setup(50, &items([3857], &[]), &[]);
    register_npc(&mut w, 27171, "Monster", 50);
    seed_started(&mut w, PLAYER, Q, 1);
    let quests = w
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    quests
        .0
        .get_mut(Q)
        .unwrap()
        .vars
        .insert("drop1".into(), "1".into());
    kill_with(&mut w, 18001, &[]);
    assert_eq!(npcs_of(&mut w, 27171).len(), 8);
    advance_ticks(&mut w, 1_790);
    assert_eq!(npcs_of(&mut w, 27171).len(), 8);
    advance_ticks(&mut w, 20);
    assert!(npcs_of(&mut w, 27171).is_empty());
}

/// A party member at the right step, whose killer has no quest, gets nothing.
#[test]
fn q00340_to_q00347_pay_the_killer_only() {
    for (quest, cond, monster, item, drop_roll) in [
        ("Q00340_SubjugationOfLizardmen", 1, 20008, 4255, 0),
        ("Q00341_HuntingForWildBeasts", 1, 20203, 4259, 0),
        ("Q00343_UnderTheShadowOfTheIvoryTower", 1, 20563, 4364, 1),
        ("Q00345_MethodToRaiseTheDead", 1, 20789, 4274, 0),
        ("Q00347_GoGetTheCalculator", 5, 20540, 4286, 0),
    ] {
        let (mut w, _rx, _) = setup(40, &items([item], &[]), &[]);
        set_class(&mut w, 11);
        let _member_rx = ingame_player(&mut w, 2, 3002, 0, 0, 0);
        w.objects
            .get_component_mut::<Player>(&3002)
            .unwrap()
            .class_id = 11;
        make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
        seed_started(&mut w, 3002, quest, cond);
        kill_with(&mut w, monster, &[drop_roll; 3]);
        w.clear_forced_rolls();
        assert_eq!(item_count(&w, 3002, item), 0, "{quest}");
        seed_started(&mut w, PLAYER, quest, cond);
        kill_with(&mut w, monster, &[drop_roll]);
        assert_eq!(
            (item_count(&w, PLAYER, item), item_count(&w, 3002, item)),
            (1, 0),
            "{quest}"
        );
    }
}

#[test]
fn q00338_alligator_hunter() {
    const Q: &str = "Q00338_AlligatorHunter";
    let (mut w, mut rx, n) = setup(40, &items([4337], &[]), &[30892]);
    talk_page!(w, rx, n[0], Q, "30892-01.htm");
    event_page!(w, rx, n[0], Q, "30892-02.htm", "30892-02.htm");
    talk_page!(w, rx, n[0], Q, "30892-04.htm");
    kill_with(&mut w, 20135, &[]);
    give(&mut w, 4337, 9);
    talk_page!(w, rx, n[0], Q, "30892-03.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, n[0], Q, "30892-05.htm", "30892-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 600 + 3430);
    event_page!(w, rx, n[0], Q, "30892-08.htm", "30892-08.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00340_subjugation_of_lizardmen() {
    const Q: &str = "Q00340_SubjugationOfLizardmen";
    let (mut w, mut rx, n) = setup(
        17,
        &items([4255, 4256, 4257, 4258], &[]),
        &[30385, 30375, 30037, 30989],
    );
    let (weisz, adonius, levian, chest) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, weisz, Q, "30385-02.htm");
    event_page!(w, rx, weisz, Q, "30385-03.htm", "30385-03.htm");
    kill_with(&mut w, 20008, &[49]);
    kill_with(&mut w, 20014, &[55]);
    assert_eq!(item_count(&w, PLAYER, 4255), 1);
    talk_page!(w, rx, weisz, Q, "30385-05.htm");
    give(&mut w, 4255, 29);
    talk_page!(w, rx, weisz, Q, "30385-06.htm");
    event_page!(w, rx, weisz, Q, "30385-07.htm", "30385-07.htm");
    talk_page!(w, rx, adonius, Q, "30375-01.htm");
    event_page!(w, rx, adonius, Q, "30375-02.htm", "30375-02.htm");
    kill_with(&mut w, 20024, &[9]);
    kill_with(&mut w, 20030, &[9]);
    assert_eq!(
        (item_count(&w, PLAYER, 4256), item_count(&w, PLAYER, 4257)),
        (1, 1),
        "holy water, then rosary"
    );
    talk_page!(w, rx, adonius, Q, "30375-04.htm");
    talk_page!(w, rx, levian, Q, "30037-01.htm");
    event_page!(w, rx, levian, Q, "30037-02.htm", "30037-02.htm");
    talk_page!(w, rx, chest, Q, "30989-01.htm");
    event_page!(w, rx, chest, Q, "30989-02.htm", "30989-02.htm");
    assert_eq!(item_count(&w, PLAYER, 4258), 1, "the totem");
    talk_page!(w, rx, levian, Q, "30037-04.htm");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, weisz, Q, "30385-13.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 14700);
    assert_eq!(
        quest_of(&w, PLAYER, Q).map(|q| q.state),
        Some(crate::model::quest::state::COMPLETED)
    );
}

#[test]
fn q00341_hunting_for_wild_beasts() {
    const Q: &str = "Q00341_HuntingForWildBeasts";
    let (mut w, mut rx, n) = setup(20, &items([4259], &[]), &[30078]);
    talk_page!(w, rx, n[0], Q, "30078-01.htm");
    event_page!(w, rx, n[0], Q, "30078-02.htm", "30078-02.htm");
    kill_with(&mut w, 20203, &[899_999]);
    kill_with(&mut w, 20021, &[500_000]);
    assert_eq!(item_count(&w, PLAYER, 4259), 1);
    give(&mut w, 4259, 19);
    kill_with(&mut w, 20203, &[]);
    assert_eq!(item_count(&w, PLAYER, 4259), 20, "no roll past 20");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, n[0], Q, "30078-04.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 3710);
}

#[test]
fn q00343_under_the_shadow_of_the_ivory_tower() {
    const Q: &str = "Q00343_UnderTheShadowOfTheIvoryTower";
    let (mut w, mut rx, n) = setup(
        40,
        &items([4364], &[4365, 736]),
        &[30834, 30835, 30934, 30935],
    );
    let (cema, icarus, marsha, trumpin) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, cema, Q, "30834-01.htm");
    set_class(&mut w, 11);
    talk_page!(w, rx, cema, Q, "30834-03.htm");
    event_page!(w, rx, cema, Q, "accept", "30834-05.htm");
    kill_with(&mut w, 20563, &[0]);
    kill_with(&mut w, 20563, &[1]);
    assert_eq!(item_count(&w, PLAYER, 4364), 1, "an orb on half the kills");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, cema, Q, "sell", "30834-08.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 120);
    // Icarus.
    talk_page!(w, rx, icarus, Q, "30835-01.htm");
    event_page!(w, rx, icarus, Q, "give", "30835-02.htm");
    give(&mut w, 4365, 1);
    w.force_rolls([999]);
    event_page!(w, rx, icarus, Q, "give", "30835-03.htm");
    assert_eq!(item_count(&w, PLAYER, 736), 1, "a scroll of escape");
    // Marsha's rock-paper-scissors: her hand is rock (1), paper wins.
    talk_page!(w, rx, marsha, Q, "30934-03.htm");
    event_page!(w, rx, marsha, Q, "play", "30934-06.htm");
    give(&mut w, 4364, 10);
    event_page!(w, rx, marsha, Q, "play", "30934-07.htm");
    w.force_rolls([60, 0, 1]);
    event_page!(w, rx, marsha, Q, "start", "30934-10.htm");
    event_page!(w, rx, marsha, Q, "paper", "30934-13b.htm");
    assert_eq!(item_count(&w, PLAYER, 4364), 20, "paper beats rock");
    assert_eq!(
        event(&mut w, &mut rx, Q, "rock"),
        None,
        "one throw per game"
    );
    // Trumpin's coin: two heads in a row, then collect.
    talk_page!(w, rx, trumpin, Q, "30935-01.htm");
    for (page, prize) in [("30935-05.htm", 20), ("30935-05a.htm", 20)] {
        w.force_rolls([0]);
        event_page!(w, rx, trumpin, Q, "flip", "30935-04.htm");
        event_page!(w, rx, trumpin, Q, "heads", page);
        assert_eq!(item_count(&w, PLAYER, 4364), prize);
    }
    event_page!(w, rx, trumpin, Q, "collect", "30935-09a.htm");
    assert_eq!(item_count(&w, PLAYER, 4364), 50);
    event_page!(w, rx, cema, Q, "quit", "30834-11.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00344_the_end_of_lamentation() {
    const Q: &str = "Q00344_1000YearsTheEndOfLamentation";
    let (mut w, mut rx, n) = setup(
        48,
        &items([4269, 4270, 4271, 4272, 4273], &[1879]),
        &[30754, 30756],
    );
    let (gilmore, rodemai) = (n[0], n[1]);
    talk_page!(w, rx, gilmore, Q, "30754-02.htm");
    event_page!(w, rx, gilmore, Q, "accept", "30754-03.htm");
    talk_page!(w, rx, gilmore, Q, "30754-04.htm");
    kill_with(&mut w, 20236, &[37]);
    kill_with(&mut w, 20236, &[38]);
    assert_eq!(item_count(&w, PLAYER, 4269), 1);
    talk_page!(w, rx, gilmore, Q, "30754-06.htm");
    let adena = adena_of(&w, PLAYER);
    w.force_rolls([1]);
    event_page!(w, rx, gilmore, Q, "exchange", "30754-07.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 60);
    give(&mut w, 4269, 1);
    w.force_rolls([0]);
    event_page!(w, rx, gilmore, Q, "exchange", "30754-08.htm");
    w.force_rolls([0]);
    event_page!(w, rx, gilmore, Q, "relic", "30754-09.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4270), quest_cond(&w, PLAYER, Q)),
        (1, Some(2)),
        "the old key"
    );
    talk_page!(w, rx, gilmore, Q, "30754-13.htm");
    w.force_rolls([39]);
    talk_page!(w, rx, rodemai, Q, "30756-01.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4270), item_count(&w, PLAYER, 1879)),
        (0, 55),
        "Cokes for the key"
    );
    talk_page!(w, rx, rodemai, Q, "30756-02.htm");
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, gilmore, Q, "30754-14.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 50 + 1500);
    event_page!(w, rx, gilmore, Q, "quit", "30754-16.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00345_method_to_raise_the_dead() {
    const Q: &str = "Q00345_MethodToRaiseTheDead";
    let bones = [4274, 4275, 4276, 4277, 4278];
    let mut quest = bones.to_vec();
    quest.extend([4280, 4281]);
    let (mut w, mut rx, n) = setup(
        35,
        &items(quest, &[4407, 3456]),
        &[30970, 30912, 30973, 30971],
    );
    let (dorothy, xenovia, jar, orpheus) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, dorothy, Q, "30970-01.htm");
    event_page!(w, rx, dorothy, Q, "30970-03.htm", "30970-03.htm");
    kill_with(&mut w, 20789, &[7]);
    assert_eq!(
        (item_count(&w, PLAYER, 4275), item_count(&w, PLAYER, 4280)),
        (1, 0),
        "a thigh bone"
    );
    kill_with(&mut w, 20789, &[7]);
    assert_eq!(
        (item_count(&w, PLAYER, 4275), item_count(&w, PLAYER, 4280)),
        (1, 1),
        "a useless piece the second time"
    );
    kill_with(&mut w, 20791, &[49]);
    kill_with(&mut w, 20791, &[50]);
    assert_eq!(item_count(&w, PLAYER, 4280), 2);
    talk_page!(w, rx, orpheus, Q, "30971-01.htm");
    event_page!(w, rx, orpheus, Q, "30971-02a.htm", "30971-02.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, orpheus, Q, "30971-03.htm", "30971-03.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 208);
    talk_page!(w, rx, dorothy, Q, "30970-04.htm");
    for bone in [4274, 4276, 4277, 4278] {
        give(&mut w, bone, 1);
    }
    talk_page!(w, rx, dorothy, Q, "30970-05.htm");
    event_page!(w, rx, dorothy, Q, "30970-06.htm", "30970-06.htm");
    talk_page!(w, rx, xenovia, Q, "30912-01.htm");
    event_page!(w, rx, xenovia, Q, "30912-04.htm", "30912-04.htm");
    give(&mut w, 57, 1000);
    event_page!(w, rx, xenovia, Q, "30912-04.htm", "30912-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4281), quest_cond(&w, PLAYER, Q)),
        (1, Some(3))
    );
    talk_page!(w, rx, jar, Q, "30973-01.htm");
    w.force_rolls([80]);
    event_page!(w, rx, jar, Q, "30973-04.htm", "30973-02c.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 4274)),
        (Some(7), 0)
    );
    let adena = adena_of(&w, PLAYER);
    w.force_rolls([7]);
    talk_page!(w, rx, dorothy, Q, "30970-10.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 4407)),
        (3040, 5)
    );
    assert!(done(&w, Q));
}

/// Silvera hands over the calculator at condition 6, so Brunon must pay at condition 6.
#[test]
fn q00347_go_get_the_calculator() {
    const Q: &str = "Q00347_GoGetTheCalculator";
    let (mut w, mut rx, n) = setup(
        11,
        &items([4286, 4285], &[4393]),
        &[30526, 30527, 30532, 30533],
    );
    let (brunon, silvera, spiron, balanki) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, brunon, Q, "30526-00.htm");
    set_level(&mut w, 12);
    talk_page!(w, rx, brunon, Q, "30526-01.htm");
    event_page!(w, rx, brunon, Q, "30526-05.htm", "30526-05.htm");
    talk_page!(w, rx, spiron, Q, "30532-01.htm");
    event_page!(w, rx, spiron, Q, "30532-02.htm", "30532-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, balanki, Q, "30533-01.htm");
    event_page!(w, rx, balanki, Q, "30533-03.htm", "30533-03.htm");
    give(&mut w, 57, 100);
    event_page!(w, rx, balanki, Q, "30533-03.htm", "30533-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, silvera, Q, "30527-01.htm");
    kill_with(&mut w, 20540, &[0]);
    kill_with(&mut w, 20540, &[1]);
    assert_eq!(item_count(&w, PLAYER, 4286), 1);
    talk_page!(w, rx, silvera, Q, "30527-02.htm");
    give(&mut w, 4286, 9);
    talk_page!(w, rx, silvera, Q, "30527-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4285), quest_cond(&w, PLAYER, Q)),
        (1, Some(6))
    );
    talk_page!(w, rx, brunon, Q, "30526-07.htm");
    event_page!(w, rx, brunon, Q, "30526-08.htm", "30526-08.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4393), item_count(&w, PLAYER, 4285)),
        (1, 0),
        "the real calculator"
    );
    assert!(done(&w, Q));
}
