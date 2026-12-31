//! Tests of quests 601 to 619.

use super::ct0_batch1b::has_timer;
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

/// Kill the live NPC `oid` (a quest-spawned boss) as the player, moved
/// next to the player first so party-range checks see them together.
fn kill_oid(world: &mut World, oid: i32, rolls: &[i32]) {
    use crate::model::components::space::Position;
    let at = *world.objects.get_component::<Position>(&PLAYER).unwrap();
    *world.objects.get_component_mut::<Position>(&oid).unwrap() = Position { x: at.x + 30, ..at };
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

#[test]
fn q00601_and_q00602_eye_of_argos() {
    const Q1: &str = "Q00601_WatchingEyes";
    const Q2: &str = "Q00602_ShadowOfLight";
    let (mut w, mut rx, n) = setup(71, &items([7188, 7189], &[6699, 6698]), &[31683]);
    talk_page!(w, rx, n[0], Q1, "31683-01.htm");
    event_page!(w, rx, n[0], Q1, "31683-03.htm", "31683-03.htm");
    talk_page!(w, rx, n[0], Q1, "31683-04.htm");
    give(&mut w, 7188, 98);
    kill_with(&mut w, 21306, &[1]);
    kill_with(&mut w, 21306, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q1), Some(1));
    kill_with(&mut w, 21306, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q1), Some(2), "100 proofs");
    talk_page!(w, rx, n[0], Q1, "31683-06.htm");
    let adena = adena_of(&w, PLAYER);
    // The adena-only reward (above 50 of 100): the others add exp, which
    // would recompute the test player's level from its empty exp bar.
    w.force_rolls([50]);
    event_page!(w, rx, n[0], Q1, "31683-07.htm", "31683-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 6699), adena_of(&w, PLAYER) - adena),
        (0, 230000)
    );
    assert!(done(&w, Q1));
    talk_page!(w, rx, n[0], Q2, "31683-01.htm");
    event_page!(w, rx, n[0], Q2, "31683-02.htm", "31683-02.htm");
    give(&mut w, 7189, 99);
    kill_with(&mut w, 21299, &[45]);
    kill_with(&mut w, 21299, &[44]);
    assert_eq!(quest_cond(&w, PLAYER, Q2), Some(2));
    w.force_rolls([39]);
    event_page!(w, rx, n[0], Q2, "31683-05.htm", "31683-05.htm");
    assert_eq!(item_count(&w, PLAYER, 6698), 3);
    assert!(done(&w, Q2));
}

#[test]
fn q00603_and_q00604_daimon_the_white_eyed() {
    const Q1: &str = "Q00603_DaimonTheWhiteEyedPart1";
    const Q2: &str = "Q00604_DaimonTheWhiteEyedPart2";
    let quest = [7190, 7191, 7192, 7193, 7194];
    let (mut w, mut rx, n) = setup(
        73,
        &items(quest, &[4595]),
        &[31683, 31548, 31549, 31550, 31551, 31552, 31541],
    );
    let (eye, altar) = (n[0], n[6]);
    talk_page!(w, rx, eye, Q1, "31683-01.htm");
    event_page!(w, rx, eye, Q1, "31683-03.htm", "31683-03.htm");
    for (i, &tablet) in n[1..=5].iter().enumerate() {
        let id = 31548 + i as i32;
        talk_page!(w, rx, tablet, Q1, &format!("{id}-01.htm"));
        event_page!(
            w,
            rx,
            tablet,
            Q1,
            &format!("{id}-02.htm"),
            &format!("{id}-02.htm")
        );
        assert_eq!(quest_cond(&w, PLAYER, Q1), Some(i as i32 + 2));
    }
    talk_page!(w, rx, n[1], Q1, "31548-03.htm");
    talk_page!(w, rx, eye, Q1, "31683-05.htm");
    event_page!(w, rx, eye, Q1, "31683-06.htm", "31683-06.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q1), item_count(&w, PLAYER, 7191)),
        (Some(7), 0)
    );
    give(&mut w, 7190, 199);
    kill_with(&mut w, 21304, &[672_999]);
    assert_eq!(quest_cond(&w, PLAYER, Q1), Some(8), "200 beads");
    talk_page!(w, rx, eye, Q1, "31683-09.htm");
    event_page!(w, rx, eye, Q1, "31683-10.htm", "31683-10.htm");
    assert_eq!(
        item_count(&w, PLAYER, 7192),
        1,
        "the unfinished summon crystal"
    );
    assert!(done(&w, Q1));

    // Part 2: the crystal calls Daimon at his altar.
    register_npc(&mut w, 25290, "RaidBoss", 75);
    talk_page!(w, rx, eye, Q2, "31683-03.htm");
    event_page!(w, rx, eye, Q2, "31683-04.htm", "31683-04.htm");
    assert_eq!(item_count(&w, PLAYER, 7193), 1);
    talk_page!(w, rx, altar, Q2, "31541-01.html");
    event_page!(w, rx, altar, Q2, "31541-02.html", "31541-02.html");
    let daimon = npcs_of(&mut w, 25290);
    assert_eq!(daimon.len(), 1, "Daimon is called");
    assert_eq!(quest_cond(&w, PLAYER, Q2), Some(2));
    let altar_time = "DAIMON_THE_WHITE_EYED_RESPAWN_TIME";
    assert!(
        npcs_of(&mut w, 31541).is_empty(),
        "the altar goes with the summon"
    );
    assert_eq!(hours_until_global_time(&w, altar_time), 36);
    advance_ticks(&mut w, 12_001);
    assert!(
        npcs_of(&mut w, 25290).is_empty(),
        "he leaves after 20 minutes"
    );

    w.global_vars.insert(altar_time.into(), "1".into());
    let new_altar = NPC_OID + 20;
    add_test_npc(&mut w, new_altar, 31541, "Folk", 70, 50, 0, 0);
    talk_page!(w, rx, new_altar, Q2, "31541-02.html");
    let daimon = npcs_of(&mut w, 25290);
    assert_eq!(daimon.len(), 1, "called again without a crystal");
    kill_oid(&mut w, daimon[0], &[0]);
    assert_eq!(
        (quest_cond(&w, PLAYER, Q2), item_count(&w, PLAYER, 7194)),
        (Some(3), 1),
        "his essence"
    );
    assert_eq!(hours_until_global_time(&w, altar_time), 36);
    talk_page!(w, rx, eye, Q2, "31683-06.html");
    w.force_rolls([166]);
    event_page!(w, rx, eye, Q2, "31683-07.html", "31683-07.html");
    assert_eq!(item_count(&w, PLAYER, 4595), 5);
    assert!(done(&w, Q2));
}

#[test]
fn q00605_alliance_with_ketra_orcs() {
    const Q: &str = "Q00605_AllianceWithKetraOrcs";
    let quest = [7216, 7217, 7218];
    let (mut w, mut rx, n) = setup(74, &items(quest, &[7211, 7212, 7221]), &[31371]);
    talk_page!(w, rx, n[0], Q, "31371-01.htm");
    event_page!(w, rx, n[0], Q, "31371-04.htm", "31371-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    // A soldier badge from a recruit; officers' badges wait for cond 2.
    kill_with(&mut w, 21350, &[499]);
    kill_with(&mut w, 21357, &[0]);
    assert_eq!(
        (item_count(&w, PLAYER, 7216), item_count(&w, PLAYER, 7217)),
        (1, 0)
    );
    talk_page!(w, rx, n[0], Q, "31371-10.html");
    give(&mut w, 7216, 99);
    kill_with(&mut w, 21350, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 7216),
        100,
        "no badge past the 100 asked"
    );
    talk_page!(w, rx, n[0], Q, "31371-11.html");
    event_page!(w, rx, n[0], Q, "31371-12.html", "31371-12.html");
    assert_eq!(
        (
            item_count(&w, PLAYER, 7211),
            item_count(&w, PLAYER, 7216),
            quest_cond(&w, PLAYER, Q)
        ),
        (1, 0, Some(2)),
        "the level 1 mark"
    );
    kill_with(&mut w, 21357, &[0]);
    assert_eq!(item_count(&w, PLAYER, 7217), 1, "officer badges at cond 2");
    event_page!(w, rx, n[0], Q, "31371-26.html", "31371-26.html");
    assert_eq!(item_count(&w, PLAYER, 7211), 0, "quitting takes the marks");
    assert!(done(&w, Q));
    // A Varka mark refuses the Ketra alliance.
    give(&mut w, 7221, 1);
    talk_page!(w, rx, n[0], Q, "31371-01.htm");
    event_page!(w, rx, n[0], Q, "31371-04.htm", "31371-03.htm");
}

#[test]
fn q00611_alliance_with_varka_silenos_resumes_at_its_mark() {
    const Q: &str = "Q00611_AllianceWithVarkaSilenos";
    let (mut w, mut rx, n) = setup(74, &items([7226, 7227, 7228], &[7222]), &[31378]);
    give(&mut w, 7222, 1);
    talk_page!(w, rx, n[0], Q, "31378-01.htm");
    event_page!(w, rx, n[0], Q, "31378-04.htm", "31378-06.htm");
    assert_eq!(
        quest_cond(&w, PLAYER, Q),
        Some(3),
        "a level 2 mark resumes at cond 3"
    );
    kill_with(&mut w, 21339, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 7228),
        1,
        "a captain badge from a Ketra general"
    );
}

#[test]
fn q00606_and_q00607_ketra_war_and_courage() {
    const Q6: &str = "Q00606_BattleAgainstVarkaSilenos";
    const Q7: &str = "Q00607_ProveYourCourageKetra";
    let (mut w, mut rx, n) = setup(75, &items([7233, 7235], &[7186, 7219, 7213]), &[31370]);
    talk_page!(w, rx, n[0], Q6, "31370-01.htm");
    event_page!(w, rx, n[0], Q6, "31370-03.htm", "31370-03.htm");
    talk_page!(w, rx, n[0], Q6, "31370-05.html");
    kill_with(&mut w, 21350, &[499]);
    assert_eq!(item_count(&w, PLAYER, 7233), 1);
    event_page!(w, rx, n[0], Q6, "31370-07.html", "31370-08.html");
    give(&mut w, 7233, 99);
    event_page!(w, rx, n[0], Q6, "31370-07.html", "31370-07.html");
    assert_eq!(
        (item_count(&w, PLAYER, 7186), item_count(&w, PLAYER, 7233)),
        (20, 0),
        "20 horns"
    );
    event_page!(w, rx, n[0], Q6, "31370-09.html", "31370-09.html");
    assert!(done(&w, Q6));
    talk_page!(w, rx, n[0], Q7, "31370-02.htm");
    give(&mut w, 7213, 1);
    talk_page!(w, rx, n[0], Q7, "31370-01.htm");
    event_page!(w, rx, n[0], Q7, "31370-04.htm", "31370-04.htm");
    kill_with(&mut w, 25309, &[]);
    assert_eq!(
        (item_count(&w, PLAYER, 7235), quest_cond(&w, PLAYER, Q7)),
        (1, Some(2)),
        "Shadith's head"
    );
    talk_page!(w, rx, n[0], Q7, "31370-05.html");
    event_page!(w, rx, n[0], Q7, "31370-07.html", "31370-07.html");
    assert_eq!(item_count(&w, PLAYER, 7219), 1, "the Valor Totem");
    assert!(done(&w, Q7));
}

#[test]
fn a_varka_pays_a_badge_or_a_mane_never_both() {
    const ALLIANCE: &str = "Q00605_AllianceWithKetraOrcs";
    const WAR: &str = "Q00606_BattleAgainstVarkaSilenos";
    const RECRUIT: i32 = 21350;
    let (mut w, _rx, _) = setup(74, &items([7216, 7233], &[]), &[]);
    seed_started(&mut w, PLAYER, ALLIANCE, 1);
    seed_started(&mut w, PLAYER, WAR, 1);
    let (heads, tails, success) = (0, 1, 0);
    let badges_and_manes = |w: &World| (item_count(w, PLAYER, 7216), item_count(w, PLAYER, 7233));
    kill_with(&mut w, RECRUIT, &[tails, success]);
    kill_with(&mut w, RECRUIT, &[heads, success]);
    assert_eq!(badges_and_manes(&w), (1, 1));
    // With all the badges he needs, there is nothing left to toss for.
    give(&mut w, 7216, 99);
    kill_with(&mut w, RECRUIT, &[success]);
    assert_eq!(badges_and_manes(&w), (100, 2));
}

#[test]
fn q00615_draws_asefas_eye_and_only_by_the_players_own_hit() {
    const Q: &str = "Q00615_MagicalPowerOfFirePart1";
    const ASEFAS_EYE: i32 = 31685;
    let (mut w, _rx, _) = setup(74, &items([7242], &[]), &[]);
    seed_started(&mut w, PLAYER, Q, 2);
    register_npc(&mut w, ASEFAS_EYE, "Folk", 70);
    register_npc(&mut w, 21324, "Monster", 70);
    add_test_npc(&mut w, NPC_OID + 50, 21324, "Monster", 70, 30, 0, 0);
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 50, 21324, None, true);
    assert!(
        npcs_of(&mut w, ASEFAS_EYE).is_empty(),
        "a summon's hit does not count"
    );
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 50, 21324, None, false);
    assert_eq!(npcs_of(&mut w, ASEFAS_EYE).len(), 1);
}

#[test]
fn q00609_stealing_the_green_totem() {
    const Q: &str = "Q00609_MagicalPowerOfWaterPart1";
    let (mut w, mut rx, n) = setup(
        74,
        &items([7237], &[1661, 7238, 7081, 7212]),
        &[31371, 31372, 31561],
    );
    let (wahkan, asefa, udans_box) = (n[0], n[1], n[2]);
    talk_page!(w, rx, wahkan, Q, "31371-00a.html");
    give(&mut w, 7212, 1);
    talk_page!(w, rx, wahkan, Q, "31371-01.htm");
    event_page!(w, rx, wahkan, Q, "31371-02.html", "31371-02.html");
    talk_page!(w, rx, asefa, Q, "31372-01.html");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, udans_box, Q, "31561-01.html");
    event_page!(w, rx, udans_box, Q, "open_box", "31561-02.html");
    // Attacking a Varka silenos calls Udan's eye.
    register_npc(&mut w, 31684, "Folk", 70);
    register_npc(&mut w, 21350, "Monster", 70);
    add_test_npc(&mut w, NPC_OID + 50, 21350, "Monster", 70, 30, 0, 0);
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 50, 21350, None, false);
    assert_eq!(npcs_of(&mut w, 31684).len(), 1, "the eye");
    give(&mut w, 1661, 2);
    talk_page!(w, rx, udans_box, Q, "31561-01.html");
    event_page!(w, rx, udans_box, Q, "open_box", "31561-04.html");
    assert_eq!(
        (item_count(&w, PLAYER, 1661), item_count(&w, PLAYER, 7237)),
        (1, 0),
        "seen: the key is lost"
    );
    talk_page!(w, rx, asefa, Q, "31372-03.html");
    talk_page!(w, rx, udans_box, Q, "31561-01.html");
    event_page!(w, rx, udans_box, Q, "open_box", "31561-03.html");
    assert_eq!(
        (item_count(&w, PLAYER, 7237), quest_cond(&w, PLAYER, Q)),
        (1, Some(3))
    );
    talk_page!(w, rx, asefa, Q, "31372-04.html");
    assert_eq!(
        (item_count(&w, PLAYER, 7238), item_count(&w, PLAYER, 7081)),
        (1, 1)
    );
    assert!(done(&w, Q));
}

#[test]
fn q00610_summoning_ashutar() {
    const Q: &str = "Q00610_MagicalPowerOfWaterPart2";
    let (mut w, mut rx, n) = setup(75, &items([7238, 7239], &[]), &[31372, 31560]);
    let (asefa, totem) = (n[0], n[1]);
    register_npc(&mut w, 25316, "RaidBoss", 75);
    talk_page!(w, rx, asefa, Q, "31372-00a.html");
    give(&mut w, 7238, 1);
    talk_page!(w, rx, asefa, Q, "31372-01.htm");
    event_page!(w, rx, asefa, Q, "31372-02.html", "31372-02.html");
    talk_page!(w, rx, totem, Q, "31560-01.html");
    event_page!(w, rx, totem, Q, "spawn_totem", "31560-02.html");
    let ashutar = npcs_of(&mut w, 25316);
    assert_eq!(ashutar.len(), 1, "Ashutar comes");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 7238)),
        (Some(2), 0)
    );
    kill_oid(&mut w, ashutar[0], &[0]);
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 7239)),
        (Some(3), 1),
        "his heart"
    );
    assert!(npcs_of(&mut w, 31560).is_empty());
    assert!(
        has_timer(&w, Q, "spawn_npc", 0, 0),
        "the totem is on its way back"
    );
    assert_eq!(
        hours_until_global_time(&w, "Q00610_respawn"),
        36,
        "counted from the summon"
    );
    talk_page!(w, rx, asefa, Q, "31372-04.html");
    event_page!(w, rx, asefa, Q, "give_heart", "31372-06.html");
    assert!(done(&w, Q));
}

/// Whole hours from now, rounded, until the time a global variable holds.
pub(super) fn hours_until_global_time(world: &World, name: &str) -> i64 {
    const HOUR_MS: i64 = 3_600_000;
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let time_ms: i64 = world.global_vars[name].parse().unwrap();
    (time_ms - now_ms + HOUR_MS / 2) / HOUR_MS
}

#[test]
fn q00610_a_failed_summon_does_not_bring_the_totem_back_early() {
    const Q: &str = "Q00610_MagicalPowerOfWaterPart2";
    const ASHUTAR: i32 = 25316;
    const TOTEM: i32 = 31560;
    let (mut w, mut rx, n) = setup(75, &items([7238, 7239], &[]), &[TOTEM]);
    register_npc(&mut w, ASHUTAR, "RaidBoss", 75);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 7238, 1);
    talk_page!(w, rx, n[0], Q, "31560-01.html");
    event_page!(w, rx, n[0], Q, "spawn_totem", "31560-02.html");
    advance_ticks(&mut w, 20 * 60 * 10 + 1);
    assert!(
        npcs_of(&mut w, ASHUTAR).is_empty(),
        "he leaves after 20 minutes"
    );
    assert!(npcs_of(&mut w, TOTEM).is_empty());
    assert!(has_timer(&w, Q, "spawn_npc", 0, 0));
    assert_eq!(
        quest_cond(&w, PLAYER, Q),
        Some(2),
        "he can be called again without a totem item"
    );
}

/// The saved time comes from the database at the start of the server.
#[test]
fn q00610_a_restart_does_not_bring_the_totem_back_early() {
    const TOTEM: i32 = 31560;
    let totems_after_restart = |hours_left: i64| {
        let (mut w, _rx, _) = setup(75, &[], &[]);
        register_npc(&mut w, TOTEM, "Folk", 75);
        let back_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
            + hours_left * 3_600_000;
        handle_db_event(
            &mut w,
            db::DbEvent::GlobalVariablesLoaded {
                entries: vec![("Q00610_respawn".into(), back_at.to_string())],
            },
        );
        npcs_of(&mut w, TOTEM).len()
    };
    assert_eq!(totems_after_restart(30), 0);
    assert_eq!(totems_after_restart(-1), 1);
}

#[test]
fn q00619_sepulcher_victims_and_statues_give_nothing() {
    const Q: &str = "Q00619_RelicsOfTheOldEmpire";
    let (mut w, _rx, _) = setup(74, &items([7254], &[7075]), &[]);
    seed_started(&mut w, PLAYER, Q, 1);
    for npc_id in [18150, 18196, 18231, 18256] {
        kill_with(&mut w, npc_id, &[0, 0]);
    }
    assert_eq!(
        (item_count(&w, PLAYER, 7254), item_count(&w, PLAYER, 7075)),
        (0, 0)
    );
}

#[test]
fn q00617_gather_the_flames() {
    const Q: &str = "Q00617_GatherTheFlames";
    let (mut w, mut rx, n) = setup(74, &items([7264], &[6881, 7580]), &[31539, 31271, 32049]);
    let (vulcan, hilda, rooney) = (n[0], n[1], n[2]);
    talk_page!(w, rx, hilda, Q, "31271-01.htm");
    event_page!(w, rx, hilda, Q, "31271-03.htm", "31271-03.htm");
    kill_with(&mut w, 21381, &[509_999]);
    kill_with(&mut w, 21381, &[510_000]);
    assert_eq!(item_count(&w, PLAYER, 7264), 1);
    give(&mut w, 7264, 1199);
    talk_page!(w, rx, rooney, Q, "32049-01.htm");
    event_page!(w, rx, rooney, Q, "7580", "32049-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 7580), item_count(&w, PLAYER, 7264)),
        (1, 0),
        "a chosen recipe"
    );
    give(&mut w, 7264, 1000);
    talk_page!(w, rx, vulcan, Q, "31539-04.htm");
    w.force_rolls([0]);
    event_page!(w, rx, vulcan, Q, "31539-05.htm", "31539-07.htm");
    assert_eq!(item_count(&w, PLAYER, 6881), 1, "a random recipe");
    event_page!(w, rx, vulcan, Q, "31539-08.htm", "31539-08.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00618_into_the_flame() {
    const Q: &str = "Q00618_IntoTheFlame";
    let (mut w, mut rx, n) = setup(60, &items([7265, 7266], &[7267]), &[31540, 31271]);
    let (klein, hilda) = (n[0], n[1]);
    talk_page!(w, rx, klein, Q, "31540-02.htm");
    event_page!(w, rx, klein, Q, "31540-03.htm", "31540-03.htm");
    talk_page!(w, rx, hilda, Q, "31271-01.htm");
    event_page!(w, rx, hilda, Q, "31271-02.htm", "31271-02.htm");
    give(&mut w, 7265, 49);
    kill_with(&mut w, 21274, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, hilda, Q, "31271-04.htm");
    event_page!(w, rx, hilda, Q, "31271-05.htm", "31271-05.htm");
    talk_page!(w, rx, klein, Q, "31540-04.htm");
    event_page!(w, rx, klein, Q, "31540-05.htm", "31540-05.htm");
    assert_eq!(item_count(&w, PLAYER, 7267), 1, "the floating stone");
    assert!(done(&w, Q));
}

#[test]
fn q00619_relics_of_the_old_empire() {
    const Q: &str = "Q00619_RelicsOfTheOldEmpire";
    let (mut w, mut rx, n) = setup(74, &items([7254], &[7075, 6881]), &[31538]);
    talk_page!(w, rx, n[0], Q, "31538-01.htm");
    event_page!(w, rx, n[0], Q, "31538-03.htm", "31538-03.htm");
    talk_page!(w, rx, n[0], Q, "31538-07.htm");
    // Chest 18120: below 38 of 100, two relics, else one.
    kill_with(&mut w, 18120, &[37]);
    kill_with(&mut w, 18120, &[38]);
    assert_eq!(item_count(&w, PLAYER, 7254), 3);
    // A tomb monster can also drop an entrance pass (1 in 30).
    kill_with(&mut w, 21396, &[0, 0]);
    assert_eq!(item_count(&w, PLAYER, 7075), 1);
    talk_page!(w, rx, n[0], Q, "31538-06.htm");
    let relics = item_count(&w, PLAYER, 7254);
    give(&mut w, 7254, 1000 - relics);
    talk_page!(w, rx, n[0], Q, "31538-04.htm");
    w.force_rolls([0]);
    event_page!(w, rx, n[0], Q, "31538-09.htm", "31538-09.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 6881), item_count(&w, PLAYER, 7254)),
        (1, 0)
    );
}
