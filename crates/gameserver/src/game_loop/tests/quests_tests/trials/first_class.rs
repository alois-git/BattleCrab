//! Quests 211 to 216, the first class trials: Challenger, Duty, Seeker, Scholar, Pilgrim
//! and Guildsman.

use super::*;

#[test]
fn q00211_trial_of_the_challenger() {
    const Q: &str = "Q00211_TrialOfTheChallenger";
    let mut items = quest_rows(&[2628, 2629, 2630, 2631, 2632]);
    items.extend([
        (2627, "Mark of Challenger", false),
        (7562, "Dimensional Diamond", false),
        (1940, "Iron Boots Design", false),
    ]);
    // Kash, Martien, Raldo, Filaur.
    let (mut w, mut rx, n) = setup(35, &items, &[30644, 30645, 30646, 30535]);
    talk_page!(w, rx, n[0], Q, "30644-02.htm");
    set_class(&mut w, 1); // WARRIOR
    set_level(&mut w, 34);
    talk_page!(w, rx, n[0], Q, "30644-01.htm");
    set_level(&mut w, 35);
    talk_page!(w, rx, n[0], Q, "30644-03.htm");
    event_page!(w, rx, n[0], Q, "30644-05.htm", "30644-05a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    // Shyslassys: scroll + broken key, and the chest appears where it fell.
    register_npc(&mut w, 30647, "Folk", 40);
    kill_with(&mut w, 27110, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    assert_eq!(item_count(&w, PLAYER, 2632), 1);
    let chest = *npcs_of(&mut w, 30647).first().expect("chest spawned");
    talk_page!(w, rx, n[0], Q, "30644-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    assert_eq!(item_count(&w, PLAYER, 2631), 0);
    talk_page!(w, rx, n[1], Q, "30645-01.htm");
    event_page!(w, rx, n[1], Q, "30645-02.htm", "30645-02.htm");
    assert_eq!(item_count(&w, PLAYER, 2628), 0, "letter handed over");
    kill_with(&mut w, 27112, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[1], Q, "30645-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    // Baraham: the second eye, and Raldo shows up.
    register_npc(&mut w, 30646, "Folk", 40);
    kill_with(&mut w, 27113, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    assert_eq!(npcs_of(&mut w, 30646).len(), 2, "Raldo spawned");
    talk_page!(w, rx, n[2], Q, "30646-01.htm");
    event_page!(w, rx, n[2], Q, "30646-04.htm", "30646-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, n[3], Q, "30535-03.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, n[3], Q, "30535-01.htm");
    talk_page!(w, rx, n[3], Q, "30535-02.htm");
    kill_with(&mut w, 27114, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    // Roll 2 of 10 is no jackpot, so the chest gives 1 to 1000 adena.
    talk_page!(w, rx, chest, Q, "30647-01.htm");
    let adena = item_count(&w, PLAYER, 57);
    w.force_rolls([2, 499]);
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57) - adena, 500);
    assert_eq!(item_count(&w, PLAYER, 2632), 0);
    // A jackpot with roll 40 gives the Iron Boots Design.
    give(&mut w, 2632, 1);
    w.force_rolls([1, 40]);
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1940), 1);
    // No key: the page as is, nothing changes.
    event_page!(w, rx, chest, Q, "30647-04.htm", "30647-04.htm");
    talk_page!(w, rx, n[2], Q, "30646-07.htm");
    assert_eq!(item_count(&w, PLAYER, 2627), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 61);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00212_trial_of_duty() {
    const Q: &str = "Q00212_TrialOfDuty";
    let mut items = quest_rows(&(2634..=2646).chain([3027]).collect::<Vec<_>>());
    items.extend([
        (2633, "Mark of Duty", false),
        (7562, "Dimensional Diamond", false),
    ]);
    // Hannavalt, Aron, Kiel, Silvershadow, Dustin, Collin.
    let (mut w, mut rx, n) = setup(35, &items, &[30109, 30653, 30654, 30655, 30116, 30311]);
    talk_page!(w, rx, n[0], Q, "30109-02.htm");
    set_class(&mut w, 4); // KNIGHT
    talk_page!(w, rx, n[0], Q, "30109-03.htm");
    event_page!(w, rx, n[0], Q, "30109-04.htm", "30109-04a.htm");
    assert_eq!(item_count(&w, PLAYER, 7562), 45);
    talk_page!(w, rx, n[0], Q, "30109-04a.htm");
    talk_page!(w, rx, n[1], Q, "30653-01.htm");
    assert_eq!(item_count(&w, PLAYER, 3027), 1, "Old Knight's Sword");
    // The first 41 skeletons never call Herod's spirit. The next one calls it
    // with a chance of 10 %, and the one after with 20 %.
    register_npc(&mut w, 27119, "Monster", 40);
    for _ in 0..41 {
        kill_with(&mut w, 20190, &[]);
    }
    kill_with(&mut w, 20191, &[10]);
    assert!(npcs_of(&mut w, 27119).is_empty());
    drain(&mut rx);
    kill_with(&mut w, 20190, &[19]);
    assert_eq!(npcs_of(&mut w, 27119).len(), 1);
    assert!(
        sound_names(&drain(&mut rx))
            .iter()
            .any(|s| s == "ItemSound.quest_before_battle")
    );
    // The tear only falls to the Old Knight's Sword.
    kill_with(&mut w, 27119, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    equip_weapon_row(&mut w, PLAYER, 3027);
    kill_with(&mut w, 27119, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30653-03.htm");
    assert_eq!(item_count(&w, PLAYER, 2635), 0);
    talk_page!(w, rx, n[2], Q, "30654-01.htm");
    // Report pieces: half of the kills.
    give(&mut w, 2638, 9);
    kill_with(&mut w, 20200, &[1]);
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2638)),
        (Some(5), 9)
    );
    kill_with(&mut w, 20200, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    assert_eq!(
        (item_count(&w, PLAYER, 2638), item_count(&w, PLAYER, 2639)),
        (0, 1)
    );
    talk_page!(w, rx, n[2], Q, "30654-03.htm");
    // Talianus' spirit: never for 4 kills, then 33 % and 66 %.
    register_npc(&mut w, 30656, "Folk", 40);
    for _ in 0..4 {
        kill_with(&mut w, 20144, &[]);
    }
    kill_with(&mut w, 20144, &[33]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    kill_with(&mut w, 20144, &[65]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    let spirit = *npcs_of(&mut w, 30656).first().expect("spirit spawned");
    talk_page!(w, rx, spirit, Q, "30656-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    assert!(npcs_of(&mut w, 30656).is_empty(), "the spirit leaves");
    talk_page!(w, rx, n[2], Q, "30654-05.htm");
    talk_page!(w, rx, n[3], Q, "30655-01.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, n[3], Q, "30655-02.htm");
    give(&mut w, 2641, 19);
    kill_with(&mut w, 20580, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, n[3], Q, "30655-04.htm");
    talk_page!(w, rx, n[4], Q, "30116-01.htm");
    event_page!(w, rx, n[4], Q, "30116-05.htm", "30116-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    // Half of the overlords drop a part: first the skull, then the ribs, then the shin.
    kill_with(&mut w, 20270, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2643), 0);
    for _ in 0..3 {
        kill_with(&mut w, 20270, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, n[4], Q, "30116-07.htm");
    talk_page!(w, rx, n[5], Q, "30311-01.htm");
    talk_page!(w, rx, n[4], Q, "30116-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    talk_page!(w, rx, n[0], Q, "30109-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2633), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00213_trial_of_the_seeker() {
    const Q: &str = "Q00213_TrialOfTheSeeker";
    let mut items = quest_rows(&(2647..=2672).collect::<Vec<_>>());
    items.extend([
        (2673, "Mark of Seeker", false),
        (7562, "Dimensional Diamond", false),
    ]);
    // Dufner, Terry, Viktor, Marina, Brunon.
    let (mut w, mut rx, n) = setup(35, &items, &[30106, 30064, 30684, 30715, 30526]);
    talk_page!(w, rx, n[0], Q, "30106-00.htm");
    set_class(&mut w, 7); // ROGUE
    talk_page!(w, rx, n[0], Q, "30106-03.htm");
    event_page!(w, rx, n[0], Q, "30106-05.htm", "30106-05a.htm");
    assert_eq!(item_count(&w, PLAYER, 2647), 1);
    talk_page!(w, rx, n[1], Q, "30064-01.htm");
    event_page!(w, rx, n[1], Q, "30064-03.htm", "30064-03.htm");
    kill_with(&mut w, 20198, &[10]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    kill_with(&mut w, 20198, &[9]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[1], Q, "30064-05.htm");
    event_page!(w, rx, n[1], Q, "30064-06.htm", "30064-06.htm");
    // Each runestone drops with 25 %. The last of the four leads to condition 5.
    kill_with(&mut w, 20080, &[25]);
    assert_eq!(item_count(&w, PLAYER, 2656), 0);
    for mob in [20080, 20211, 20249] {
        kill_with(&mut w, mob, &[24]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    kill_with(&mut w, 20495, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, n[1], Q, "30064-09.htm");
    event_page!(w, rx, n[1], Q, "30064-10.htm", "30064-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_page!(w, rx, n[2], Q, "30684-01.htm");
    event_page!(w, rx, n[2], Q, "30684-05.htm", "30684-05.htm");
    talk_page!(w, rx, n[1], Q, "30064-12.htm");
    talk_page!(w, rx, n[2], Q, "30684-12.htm");
    event_page!(w, rx, n[2], Q, "30684-11.htm", "30684-11.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    for id in [2650, 2651, 2652, 2658] {
        assert_eq!(item_count(&w, PLAYER, id), 0, "{id} taken");
    }
    give(&mut w, 2660, 9);
    kill_with(&mut w, 20158, &[29]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, n[2], Q, "30684-14.htm");
    event_page!(w, rx, n[2], Q, "30684-15.htm", "30684-15.htm");
    assert_eq!(item_count(&w, PLAYER, 2660), 0);
    talk_page!(w, rx, n[3], Q, "30715-01.htm");
    event_page!(w, rx, n[3], Q, "30715-02.htm", "30715-02.htm");
    talk_page!(w, rx, n[4], Q, "30526-01.htm");
    talk_page!(w, rx, n[3], Q, "30715-04.htm");
    event_page!(w, rx, n[3], Q, "30715-05.htm", "30715-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    // Below 36 Terry keeps the result and hands out his third order.
    talk_page!(w, rx, n[1], Q, "30064-15.htm");
    event_page!(w, rx, n[1], Q, "30064-18.htm", "30064-17.htm");
    assert_eq!(item_count(&w, PLAYER, 2666), 1);
    talk_page!(w, rx, n[1], Q, "30064-20.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, n[1], Q, "30064-21.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    for mob in [20234, 20270, 20088, 20580] {
        kill_with(&mut w, mob, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    talk_page!(w, rx, n[1], Q, "30064-23.htm");
    talk_page!(w, rx, n[1], Q, "30064-24.htm");
    talk_page!(w, rx, n[0], Q, "30106-08.htm");
    assert_eq!(item_count(&w, PLAYER, 2673), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00214_trial_of_the_scholar() {
    const Q: &str = "Q00214_TrialOfTheScholar";
    let mut items = quest_rows(&(2675..=2720).collect::<Vec<_>>());
    items.extend([
        (2674, "Mark of Scholar", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        35,
        &items,
        &[
            30461, 30070, 30608, 30071, 30609, 30115, 30610, 30111, 30230, 30316, 30611, 30103,
            30458, 30612,
        ],
    );
    let [
        mirien,
        sylvain,
        maria,
        lucas,
        creta,
        jurek,
        cronos,
        dieter,
        edroc,
        raut,
        triff,
        valkon,
        poitan,
        casian,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, mirien, Q, "30461-01.htm");
    set_class(&mut w, 11); // WIZARD
    talk_page!(w, rx, mirien, Q, "30461-03.htm");
    event_page!(w, rx, mirien, Q, "30461-04.htm", "30461-04a.htm");
    assert_eq!(item_count(&w, PLAYER, 2675), 1);
    talk_page!(w, rx, sylvain, Q, "30070-01.htm");
    event_page!(w, rx, sylvain, Q, "30070-02.htm", "30070-02.htm");
    talk_page!(w, rx, maria, Q, "30608-01.htm");
    event_page!(w, rx, maria, Q, "30608-02.htm", "30608-02.htm");
    talk_page!(w, rx, lucas, Q, "30071-01.htm");
    talk_page!(w, rx, maria, Q, "30608-04.htm");
    talk_page!(w, rx, creta, Q, "30609-01.htm");
    event_page!(w, rx, creta, Q, "30609-05.htm", "30609-05.htm");
    talk_page!(w, rx, maria, Q, "30608-06.htm");
    event_page!(w, rx, maria, Q, "30608-08.htm", "30608-08.htm");
    talk_page!(w, rx, creta, Q, "30609-07.htm");
    event_page!(w, rx, creta, Q, "30609-09.htm", "30609-09.htm");
    talk_page!(w, rx, maria, Q, "30608-10.htm");
    talk_page!(w, rx, lucas, Q, "30071-03.htm");
    event_page!(w, rx, lucas, Q, "30071-04.htm", "30071-04.htm");
    talk_page!(w, rx, maria, Q, "30608-12.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    // Half of the warriors drop a scrap. The fifth leads to condition 12.
    kill_with(&mut w, 20580, &[1]);
    assert_eq!(item_count(&w, PLAYER, 2687), 0);
    give(&mut w, 2687, 4);
    kill_with(&mut w, 20580, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, maria, Q, "30608-13.htm");
    event_page!(w, rx, maria, Q, "30608-14.htm", "30608-14.htm");
    talk_page!(w, rx, sylvain, Q, "30070-04.htm");
    talk_page!(w, rx, mirien, Q, "30461-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, jurek, Q, "30115-01.htm");
    event_page!(w, rx, jurek, Q, "30115-03.htm", "30115-03.htm");
    give(&mut w, 2695, 5);
    give(&mut w, 2696, 5);
    give(&mut w, 2697, 1);
    kill_with(&mut w, 20235, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    talk_page!(w, rx, jurek, Q, "30115-05.htm");
    // Below 36, Mirien sends an instruction first.
    talk_page!(w, rx, mirien, Q, "30461-08.htm");
    event_page!(w, rx, mirien, Q, "30461-09.htm", "30461-09.htm");
    assert_eq!(item_count(&w, PLAYER, 2678), 1);
    talk_page!(w, rx, mirien, Q, "30461-11.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, mirien, Q, "30461-12.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
    talk_page!(w, rx, cronos, Q, "30610-01.htm");
    event_page!(w, rx, cronos, Q, "30610-10.htm", "30610-10.htm");
    talk_page!(w, rx, dieter, Q, "30111-01.htm");
    event_page!(w, rx, dieter, Q, "30111-05.htm", "30111-05.htm");
    talk_page!(w, rx, creta, Q, "30609-12.htm");
    event_page!(w, rx, creta, Q, "30609-14.htm", "30609-14.htm");
    talk_page!(w, rx, dieter, Q, "30111-07.htm");
    event_page!(w, rx, dieter, Q, "30111-09.htm", "30111-09.htm");
    talk_page!(w, rx, edroc, Q, "30230-01.htm");
    event_page!(w, rx, edroc, Q, "30230-02.htm", "30230-02.htm");
    talk_page!(w, rx, raut, Q, "30316-01.htm");
    event_page!(w, rx, raut, Q, "30316-02.htm", "30316-02.htm");
    talk_page!(w, rx, triff, Q, "30611-01.htm");
    event_page!(w, rx, triff, Q, "30611-04.htm", "30611-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(26));
    // Valkon's request goes through Maria's crystal.
    talk_page!(w, rx, valkon, Q, "30103-01.htm");
    event_page!(w, rx, valkon, Q, "30103-04.htm", "30103-04.htm");
    talk_page!(w, rx, valkon, Q, "30103-05.htm");
    talk_page!(w, rx, maria, Q, "30608-18.htm");
    talk_page!(w, rx, valkon, Q, "30103-06.htm");
    assert_eq!(item_count(&w, PLAYER, 2707), 1, "chapter 2");
    talk_page!(w, rx, poitan, Q, "30458-01.htm");
    talk_page!(w, rx, casian, Q, "30612-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(27));
    // Grandis: 30 %, chapter 3.
    kill_with(&mut w, 20554, &[30]);
    assert_eq!(item_count(&w, PLAYER, 2708), 0);
    kill_with(&mut w, 20554, &[29]);
    assert_eq!(item_count(&w, PLAYER, 2708), 1);
    talk_page!(w, rx, casian, Q, "30612-02.htm");
    event_page!(w, rx, casian, Q, "30612-04.htm", "30612-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(28));
    give(&mut w, 2716, 9);
    give(&mut w, 2717, 12);
    give(&mut w, 2718, 5);
    give(&mut w, 2719, 5);
    kill_with(&mut w, 20201, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(29));
    talk_page!(w, rx, casian, Q, "30612-06.htm");
    event_page!(w, rx, casian, Q, "30612-07.htm", "30612-07.htm");
    talk_page!(w, rx, cronos, Q, "30610-12.htm");
    event_page!(w, rx, cronos, Q, "30610-14.htm", "30610-14.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(31));
    talk_page!(w, rx, mirien, Q, "30461-14.htm");
    assert_eq!(item_count(&w, PLAYER, 2674), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 168);
    assert!(quest_completed(&w, PLAYER, Q));
}

/// `30461-09.htm` jumps from Mirien's second sigil to cond 19. At cond 1 no
/// page of hers offers it, so the bypass is refused before the script runs.
#[test]
fn q00214_mirien_step_skip_at_cond_1_is_refused() {
    const Q: &str = "Q00214_TrialOfTheScholar";
    let (mut w, mut rx, n) = setup(
        36,
        &quest_rows(&(2675..=2720).collect::<Vec<_>>()),
        &[30461],
    );
    seed_started(&mut w, PLAYER, Q, 1);
    let page = talk(&mut w, &mut rx, n[0], Q).expect("Mirien answers");
    assert!(!page.contains("30461-09.htm"));
    handle_request_bypass_to_server(&mut w, 1, &bypass_body(&format!("Script {Q} 30461-09.htm")));
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    assert_eq!(last_html(&drain(&mut rx)), None);
}

#[test]
fn q00214_casian_gives_his_list_on_the_first_visit() {
    const Q: &str = "Q00214_TrialOfTheScholar";
    let (mut w, mut rx, n) = setup(
        36,
        &quest_rows(&(2675..=2720).collect::<Vec<_>>()),
        &[30612],
    );
    seed_started(&mut w, PLAYER, Q, 26);
    for id in [2706, 2707, 2708, 2711] {
        give(&mut w, id, 1);
    }
    talk_page!(w, rx, n[0], Q, "30612-02.htm");
    event_page!(w, rx, n[0], Q, "30612-04.htm", "30612-04.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 2715)),
        (Some(28), 1)
    );
}

#[test]
fn q00215_trial_of_the_pilgrim() {
    const Q: &str = "Q00215_TrialOfThePilgrim";
    let mut items = quest_rows(&(2722..=2733).collect::<Vec<_>>());
    items.extend([
        (2721, "Mark of Pilgrim", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        35,
        &items,
        &[
            30648, 30571, 30649, 30550, 30651, 30650, 30117, 30036, 30362, 30652, 30612,
        ],
    );
    let [
        santiago,
        tanapi,
        martankus,
        gauri,
        dorf,
        gerald,
        primos,
        petron,
        andellia,
        uruha,
        casian,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, santiago, Q, "30648-02.htm");
    set_class(&mut w, 15); // CLERIC
    talk_page!(w, rx, santiago, Q, "30648-03.htm");
    event_page!(w, rx, santiago, Q, "30648-04.htm", "30648-04a.htm");
    assert_eq!(item_count(&w, PLAYER, 2723), 1);
    talk_page!(w, rx, tanapi, Q, "30571-01.htm");
    talk_page!(w, rx, martankus, Q, "30649-01.htm");
    kill_with(&mut w, 27116, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    kill_with(&mut w, 27116, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, martankus, Q, "30649-03.htm");
    event_page!(w, rx, martankus, Q, "30649-04.htm", "30649-04.htm");
    talk_page!(w, rx, tanapi, Q, "30571-03.htm");
    talk_page!(w, rx, gauri, Q, "30550-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    // Gerald's book costs 100000 adena, refunded once Dorf has seen it.
    talk_page!(w, rx, gerald, Q, "30650-01.htm");
    event_page!(w, rx, gerald, Q, "30650-02.htm", "30650-03.htm");
    give(&mut w, 57, 100000);
    let adena = item_count(&w, PLAYER, 57);
    event_page!(w, rx, gerald, Q, "30650-02.htm", "30650-02.htm");
    assert_eq!(item_count(&w, PLAYER, 57), adena - 100000);
    talk_page!(w, rx, dorf, Q, "30651-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, gerald, Q, "30650-04.htm");
    assert_eq!(item_count(&w, PLAYER, 57), adena);
    talk_page!(w, rx, primos, Q, "30117-01.htm");
    talk_page!(w, rx, petron, Q, "30036-01.htm");
    kill_with(&mut w, 27117, &[1]);
    talk_page!(w, rx, petron, Q, "30036-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, andellia, Q, "30362-01a.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, andellia, Q, "30362-01.htm");
    w.force_roll(1);
    talk_page!(w, rx, andellia, Q, "30362-02a.htm");
    kill_with(&mut w, 27118, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    talk_page!(w, rx, andellia, Q, "30362-07.htm");
    talk_page!(w, rx, uruha, Q, "30652-01.htm");
    event_page!(w, rx, uruha, Q, "30652-02.htm", "30652-02.htm");
    talk_page!(w, rx, andellia, Q, "30362-03.htm");
    event_page!(w, rx, andellia, Q, "30362-05.htm", "30362-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2731), 0, "book of darkness given up");
    talk_page!(w, rx, casian, Q, "30612-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    talk_page!(w, rx, santiago, Q, "30648-10.htm");
    assert_eq!(item_count(&w, PLAYER, 2721), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00216_trial_of_the_guildsman() {
    const Q: &str = "Q00216_TrialOfTheGuildsman";
    let mut items = quest_rows(
        &[3024, 3025]
            .into_iter()
            .chain(3120..=3139)
            .collect::<Vec<_>>(),
    );
    items.extend([
        (3119, "Mark of Guildsman", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(35, &items, &[30103, 30210, 30283, 30298, 30688]);
    let [valkon, norman, altran, pinter, duning] = n[..] else {
        unreachable!()
    };
    talk_page!(w, rx, valkon, Q, "30103-01.htm");
    set_class(&mut w, 56); // ARTISAN
    talk_page!(w, rx, valkon, Q, "30103-03.htm");
    // The 2000 adena fee.
    let fee = item_count(&w, PLAYER, 57);
    inventory::take_items(&mut w, 1, PLAYER, 57, fee);
    event_page!(w, rx, valkon, Q, "30103-06.htm", "30103-05a.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    give(&mut w, 57, 2000);
    event_page!(w, rx, valkon, Q, "30103-06.htm", "30103-06d.htm");
    assert_eq!(item_count(&w, PLAYER, 57), 0);
    talk_page!(w, rx, valkon, Q, "30103-06c.htm");
    event_page!(w, rx, valkon, Q, "30103-07c.htm", "30103-07c.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, altran, Q, "30283-01.htm");
    kill_with(&mut w, 20154, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    talk_page!(w, rx, altran, Q, "30283-02.htm");
    event_page!(w, rx, altran, Q, "30283-03.htm", "30283-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, norman, Q, "30210-01.htm");
    event_page!(w, rx, norman, Q, "30210-04.htm", "30210-04.htm");
    talk_page!(w, rx, norman, Q, "30210-05.htm");
    talk_page!(w, rx, duning, Q, "30688-01.htm");
    event_page!(w, rx, duning, Q, "30688-02.htm", "30688-02.htm");
    talk_page!(w, rx, duning, Q, "30688-03.htm");
    talk_page!(w, rx, norman, Q, "30210-06.htm");
    give(&mut w, 3128, 29);
    kill_with(&mut w, 20267, &[]);
    assert_eq!(item_count(&w, PLAYER, 3128), 30);
    talk_page!(w, rx, duning, Q, "30688-04.htm");
    // Closing Norman's page does not lose the list.
    talk_page!(w, rx, norman, Q, "30210-07.htm");
    talk_page!(w, rx, norman, Q, "30210-07.htm");
    event_page!(w, rx, norman, Q, "30210-10.htm", "30210-10.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3128), item_count(&w, PLAYER, 3129)),
        (0, 1)
    );
    talk_page!(w, rx, norman, Q, "30210-11.htm");
    for (id, mob) in [(3130, 20201), (3131, 20083), (3132, 20202), (3133, 20168)] {
        kill_with(&mut w, mob, &[]);
        assert_eq!(item_count(&w, PLAYER, id), 2, "{id}");
        give(&mut w, id, 67);
        kill_with(&mut w, mob, &[]);
        assert_eq!(item_count(&w, PLAYER, id), 70, "{id}");
    }
    talk_page!(w, rx, norman, Q, "30210-12.htm");
    assert_eq!(item_count(&w, PLAYER, 3134), 7, "journeyman gems");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    // Pinter: the Artisan gets the bead recipe; ants give beads (and lumps).
    talk_page!(w, rx, pinter, Q, "30298-01.htm");
    set_level(&mut w, 36);
    talk_page!(w, rx, pinter, Q, "30298-02.htm");
    event_page!(w, rx, pinter, Q, "30298-04.htm", "30298-05.htm");
    assert_eq!(item_count(&w, PLAYER, 3025), 1);
    talk_page!(w, rx, pinter, Q, "30298-06.htm");
    kill_with(&mut w, 20079, &[0, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 3136), item_count(&w, PLAYER, 3137)),
        (5, 1)
    );
    give(&mut w, 3136, 64);
    kill_with(&mut w, 20080, &[1, 0]);
    assert_eq!(
        (item_count(&w, PLAYER, 3136), item_count(&w, PLAYER, 3137)),
        (70, 1)
    );
    talk_page!(w, rx, pinter, Q, "30298-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    talk_page!(w, rx, valkon, Q, "30103-08.htm");
    give(&mut w, 3139, 7);
    talk_page!(w, rx, valkon, Q, "30103-09.htm");
    event_page!(w, rx, valkon, Q, "30103-09a.htm", "30103-09a.htm");
    assert_eq!(item_count(&w, PLAYER, 3119), 1);
    assert_eq!(item_count(&w, PLAYER, 3139), 0);
    assert!(quest_completed(&w, PLAYER, Q));
}

/// The Scavenger who spoiled the ant gets five more beads, also when nothing
/// was left to sweep. Another player's spoil brings nothing.
#[test]
fn q00216_scavenger_spoil_doubles_the_ant_beads() {
    const Q: &str = "Q00216_TrialOfTheGuildsman";
    const PINTER_INSTRUCTIONS: i32 = 3135;
    const ANT: i32 = 20079;
    let (mut w, _rx, _n) = setup(36, &quest_rows(&[PINTER_INSTRUCTIONS, 3136, 3137]), &[]);
    set_class(&mut w, 54); // SCAVENGER
    seed_started(&mut w, PLAYER, Q, 5);
    let kill_ant_spoiled_by = |w: &mut World, spoiler: i32| {
        let ant = w.next_npc_object_id;
        w.next_npc_object_id += 1;
        add_test_npc(w, ant, ANT, "Monster", 40, 30, 0, 0);
        w.objects
            .get_component_mut::<model::npc::Npc>(&ant)
            .unwrap()
            .spoiler_object_id = spoiler;
        npc::npc_do_die(w, ant, PLAYER);
        item_count(w, PLAYER, 3136)
    };
    assert_eq!(
        kill_ant_spoiled_by(&mut w, PLAYER),
        0,
        "Pinter has not asked for beads yet"
    );
    give(&mut w, PINTER_INSTRUCTIONS, 1);
    assert_eq!(kill_ant_spoiled_by(&mut w, PLAYER), 10);
    assert_eq!(kill_ant_spoiled_by(&mut w, PLAYER + 1), 15);
    kill_with(&mut w, 20081, &[]); // Ant Overseer
    assert_eq!(item_count(&w, PLAYER, 3136), 20);
    give(&mut w, 3136, 46);
    assert_eq!(kill_ant_spoiled_by(&mut w, PLAYER), 70);
    assert_eq!(item_count(&w, PLAYER, 3137), 0, "no lump for a Scavenger");
}

#[test]
fn q00216_the_berry_also_drops_from_the_second_mandragora_sprout() {
    const Q: &str = "Q00216_TrialOfTheGuildsman";
    let (mut w, _rx, _n) = setup(35, &quest_rows(&(3120..=3139).collect::<Vec<_>>()), &[]);
    seed_started(&mut w, PLAYER, Q, 3);
    kill_with(&mut w, 20223, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
}
