//! The Dimensional Diamonds of Q00211-Q00233: once for each of the three level
//! groups, at the first quest the character accepts.

use super::super::ct0_q222_q263::talk_and_click;
use super::*;
use crate::model::components::player::PlayerVariables;

const DIAMOND: i32 = 7562;
const KNIGHT: i32 = 4;

const TRIAL_OF_DUTY: &str = "Q00212_TrialOfDuty";
const HANNAVALT: i32 = 30109;
const TESTIMONY_OF_TRUST: &str = "Q00217_TestimonyOfTrust";
const HOLLINT: i32 = 30191;
const TEST_OF_THE_CHAMPION: &str = "Q00223_TestOfTheChampion";
const TEST_OF_THE_DUELIST: &str = "Q00222_TestOfTheDuelist";

/// A Knight in front of Hannavalt and Hollint.
fn knight(level: i32) -> (World, Rx, i32, i32) {
    let (mut w, rx, n) = setup(
        level,
        &[(DIAMOND, "Dimensional Diamond", false)],
        &[HANNAVALT, HOLLINT],
    );
    set_first_occupation(&mut w, KNIGHT);
    (w, rx, n[0], n[1])
}

fn accept_trial_of_duty(w: &mut World, rx: &mut Rx, hannavalt: i32) -> Option<String> {
    talk(w, rx, hannavalt, TRIAL_OF_DUTY);
    event(w, rx, TRIAL_OF_DUTY, "30109-04.htm")
}

#[test]
fn each_level_group_gives_its_own_diamonds() {
    let (mut w, mut rx, hannavalt, hollint) = knight(37);
    let accepted = accept_trial_of_duty(&mut w, &mut rx, hannavalt);
    assert_eq!(
        accepted,
        Some(page(TRIAL_OF_DUTY, "30109-04a.htm", hannavalt))
    );
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 45);
    talk_and_click(
        &mut w,
        &mut rx,
        hollint,
        TESTIMONY_OF_TRUST,
        &["30191-04.htm"],
    );
    assert!(quest_started(&w, PLAYER, TESTIMONY_OF_TRUST));
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 45 + 96);
}

#[test]
fn an_abandoned_quest_gives_no_second_diamonds() {
    let (mut w, mut rx, hannavalt, _) = knight(35);
    accept_trial_of_duty(&mut w, &mut rx, hannavalt);
    quests::abandon_quest(&mut w, PLAYER, TRIAL_OF_DUTY);
    assert!(!quest_started(&w, PLAYER, TRIAL_OF_DUTY));
    let accepted = accept_trial_of_duty(&mut w, &mut rx, hannavalt);
    assert_eq!(
        accepted,
        Some(page(TRIAL_OF_DUTY, "30109-04.htm", hannavalt))
    );
    assert!(quest_started(&w, PLAYER, TRIAL_OF_DUTY));
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 45);
}

#[test]
fn a_restart_gives_no_second_diamonds() {
    let (mut w, mut rx, hannavalt, _) = knight(35);
    accept_trial_of_duty(&mut w, &mut rx, hannavalt);
    let saved = crate::game_loop::net::build_save_data(&w, PLAYER)
        .expect("save data")
        .variables;

    let (mut w, mut rx, hannavalt, _) = knight(35);
    w.objects
        .add_components(&PLAYER, PlayerVariables(saved.into_iter().collect()));
    accept_trial_of_duty(&mut w, &mut rx, hannavalt);
    assert!(quest_started(&w, PLAYER, TRIAL_OF_DUTY));
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 0);
}

/// Kash's and Kaien's quests are both of level 39 for a Warrior.
#[test]
fn the_second_quest_of_a_level_group_gives_none() {
    const WARRIOR: i32 = 1;
    let (mut w, mut rx, n) = setup(
        39,
        &[(DIAMOND, "Dimensional Diamond", false)],
        &[30623, 30624],
    );
    set_first_occupation(&mut w, WARRIOR);
    talk(&mut w, &mut rx, n[0], TEST_OF_THE_DUELIST);
    event(&mut w, &mut rx, TEST_OF_THE_DUELIST, "30623-07.htm");
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 72);
    talk(&mut w, &mut rx, n[1], TEST_OF_THE_CHAMPION);
    let accepted = event(&mut w, &mut rx, TEST_OF_THE_CHAMPION, "30624-06.htm");
    assert_eq!(
        accepted,
        Some(page(TEST_OF_THE_CHAMPION, "30624-06.htm", n[1]))
    );
    assert_eq!(item_count(&w, PLAYER, DIAMOND), 72);
}

/// The servitor kills a monster far away from its owner.
#[test]
fn a_kill_far_from_the_player_does_not_count() {
    const TRIAL_OF_THE_GUILDSMAN: &str = "Q00216_TrialOfTheGuildsman";
    const MANDRAGORA_SPROUT: i32 = 20154;
    let (mut w, _rx, _) = setup(35, &quest_rows(&(3120..=3139).collect::<Vec<_>>()), &[]);
    seed_started(&mut w, PLAYER, TRIAL_OF_THE_GUILDSMAN, 3);
    let mut kill_at = |x: i32| {
        let sprout = w.next_npc_object_id;
        w.next_npc_object_id += 1;
        add_test_npc(&mut w, sprout, MANDRAGORA_SPROUT, "Monster", 40, x, 0, 0);
        npc::npc_do_die(&mut w, sprout, PLAYER);
        quest_cond(&w, PLAYER, TRIAL_OF_THE_GUILDSMAN)
    };
    assert_eq!(kill_at(1700), Some(3));
    assert_eq!(kill_at(1400), Some(4));
}
