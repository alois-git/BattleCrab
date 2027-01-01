//! Q00217 to Q00221: the testimonies of the second class change (Trust, Life, Fate, Glory
//! and Prosperity).

use super::*;

const HUMAN: i32 = 0;
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;
const ORC: i32 = 3;
const DWARF: i32 = 4;

#[test]
fn q00217_testimony_of_trust() {
    const Q: &str = "Q00217_TestimonyOfTrust";
    let mut items = quest_rows(&(2735..=2761).collect::<Vec<_>>());
    items.extend([
        (2734, "Mark of Trust", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        36,
        &items,
        &[
            30191, 30154, 30358, 30464, 30657, 30565, 30515, 30531, 30621, 30031,
        ],
    );
    let [
        hollint,
        asterios,
        thifiell,
        clayton,
        seresin,
        kakai,
        manakia,
        lockirin,
        nikola,
        biotin,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, hollint, Q, "30191-01a.htm");
    set_first_occupation(&mut w, 4); // KNIGHT
    set_race(&mut w, ELF);
    talk_page!(w, rx, hollint, Q, "30191-02.htm");
    set_race(&mut w, HUMAN);
    talk_page!(w, rx, hollint, Q, "30191-01.htm");
    set_level(&mut w, 37);
    talk_page!(w, rx, hollint, Q, "30191-03.htm");
    event_page!(w, rx, hollint, Q, "30191-04.htm", "30191-04a.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 2735), item_count(&w, PLAYER, 2736)),
        (1, 1)
    );
    talk_page!(w, rx, asterios, Q, "30154-01.htm");
    event_page!(w, rx, asterios, Q, "30154-03.htm", "30154-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    // A Dryad calls Actea with a chance of 33 %, then 66 %.
    register_npc(&mut w, 27121, "Monster", 40);
    kill_with(&mut w, 20013, &[33]);
    assert!(npcs_of(&mut w, 27121).is_empty());
    drain(&mut rx);
    kill_with(&mut w, 20013, &[65, 0, 0, 0, 0]);
    assert_eq!(npcs_of(&mut w, 27121).len(), 1);
    assert!(
        sound_names(&drain(&mut rx))
            .iter()
            .any(|s| s == "ItemSound.quest_before_battle")
    );
    kill_with(&mut w, 27121, &[]);
    assert_eq!(item_count(&w, PLAYER, 2747), 1, "seed of verdure");
    kill_with(&mut w, 27120, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, asterios, Q, "30154-05.htm");
    assert_eq!(item_count(&w, PLAYER, 2741), 1, "scroll of elf trust");
    talk_page!(w, rx, thifiell, Q, "30358-01.htm");
    event_page!(w, rx, thifiell, Q, "30358-02.htm", "30358-02.htm");
    talk_page!(w, rx, clayton, Q, "30464-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    // Ten of a part become a product. The third product leads to condition 7.
    for (part, mob, product) in [
        (2751, 20157, 2754),
        (2750, 20082, 2753),
        (2749, 20550, 2752),
    ] {
        give(&mut w, part, 9);
        kill_with(&mut w, mob, &[]);
        assert_eq!(
            (
                item_count(&w, PLAYER, part),
                item_count(&w, PLAYER, product)
            ),
            (0, 1)
        );
    }
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, clayton, Q, "30464-03.htm");
    talk_page!(w, rx, thifiell, Q, "30358-03.htm");
    talk_page!(w, rx, hollint, Q, "30191-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    // Seresin wants level 38.
    talk_page!(w, rx, seresin, Q, "30657-01.htm");
    event_page!(w, rx, seresin, Q, "30657-03.htm", "30657-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    set_level(&mut w, 38);
    event_page!(w, rx, seresin, Q, "30657-03.htm", "30657-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(12));
    talk_page!(w, rx, kakai, Q, "30565-01.htm");
    event_page!(w, rx, kakai, Q, "30565-02.htm", "30565-02.htm");
    talk_page!(w, rx, manakia, Q, "30515-01.htm");
    event_page!(w, rx, manakia, Q, "30515-02.htm", "30515-02.htm");
    give(&mut w, 2756, 9);
    kill_with(&mut w, 20553, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    kill_with(&mut w, 20553, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, manakia, Q, "30515-04.htm");
    talk_page!(w, rx, kakai, Q, "30565-04.htm");
    talk_page!(w, rx, lockirin, Q, "30531-01.htm");
    event_page!(w, rx, lockirin, Q, "30531-02.htm", "30531-02.htm");
    talk_page!(w, rx, nikola, Q, "30621-01.htm");
    event_page!(w, rx, nikola, Q, "30621-02.htm", "30621-02.htm");
    give(&mut w, 2761, 9);
    kill_with(&mut w, 20213, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(20));
    talk_page!(w, rx, nikola, Q, "30621-04.htm");
    talk_page!(w, rx, lockirin, Q, "30531-04.htm");
    talk_page!(w, rx, hollint, Q, "30191-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(23));
    talk_page!(w, rx, biotin, Q, "30031-01.htm");
    assert_eq!(item_count(&w, PLAYER, 2734), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 96);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00218_testimony_of_life() {
    const Q: &str = "Q00218_TestimonyOfLife";
    let mut items = quest_rows(&(3141..=3171).chain([3026]).collect::<Vec<_>>());
    items.extend([
        (3140, "Mark of Life", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        36,
        &items,
        &[30460, 30154, 30371, 30300, 30419, 30375, 30655],
    );
    let [cardien, asterios, thalia, pushkin, arkenia, adonius, isael] = n[..] else {
        unreachable!()
    };
    talk_page!(w, rx, cardien, Q, "30460-01.htm");
    set_race(&mut w, ELF);
    talk_page!(w, rx, cardien, Q, "30460-02.htm");
    set_level(&mut w, 37);
    set_class(&mut w, 18); // ELVEN_FIGHTER: no occupation yet
    talk_page!(w, rx, cardien, Q, "30460-02.htm");
    event(&mut w, &mut rx, Q, "30460-04.htm");
    assert!(!quest_started(&w, PLAYER, Q));
    set_first_occupation(&mut w, 19); // ELVEN_KNIGHT
    talk_page!(w, rx, cardien, Q, "30460-03.htm");
    event_page!(w, rx, cardien, Q, "30460-04.htm", "30460-04a.htm");
    assert_eq!(item_count(&w, PLAYER, 7562), 102);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    talk_page!(w, rx, asterios, Q, "30154-01.htm");
    event_page!(w, rx, asterios, Q, "30154-07.htm", "30154-07.htm");
    talk_page!(w, rx, thalia, Q, "30371-01.htm");
    event_page!(w, rx, thalia, Q, "30371-03.htm", "30371-03.htm");
    talk_page!(w, rx, pushkin, Q, "30300-01.htm");
    event_page!(w, rx, pushkin, Q, "30300-06.htm", "30300-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    give(&mut w, 3161, 9);
    give(&mut w, 3163, 20);
    give(&mut w, 3162, 20);
    kill_with(&mut w, 20550, &[1]);
    assert_eq!(item_count(&w, PLAYER, 3161), 9, "getRandomBoolean missed");
    kill_with(&mut w, 20550, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, pushkin, Q, "30300-08.htm");
    event_page!(w, rx, pushkin, Q, "30300-10.htm", "30300-10.htm");
    talk_page!(w, rx, thalia, Q, "30371-06.htm");
    talk_page!(w, rx, arkenia, Q, "30419-01.htm");
    event_page!(w, rx, arkenia, Q, "30419-04.htm", "30419-04.htm");
    talk_page!(w, rx, adonius, Q, "30375-01.htm");
    event_page!(w, rx, adonius, Q, "30375-02.htm", "30375-02.htm");
    give(&mut w, 3164, 20);
    give(&mut w, 3165, 19);
    kill_with(&mut w, 20145, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, adonius, Q, "30375-04.htm");
    talk_page!(w, rx, arkenia, Q, "30419-06.htm");
    talk_page!(w, rx, thalia, Q, "30371-09.htm");
    // Below 38, Thalia keeps the player waiting with her instructions.
    event_page!(w, rx, thalia, Q, "30371-11.htm", "30371-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(13));
    talk_page!(w, rx, thalia, Q, "30371-12.htm");
    set_level(&mut w, 38);
    talk_page!(w, rx, thalia, Q, "30371-13.htm");
    talk_page!(w, rx, isael, Q, "30655-01.htm");
    event_page!(w, rx, isael, Q, "30655-02.htm", "30655-02.htm");
    // Leto warriors hand out Talin's pieces in order. The sixth one ends the hunt.
    for id in 3166..=3169 {
        give(&mut w, id, 1);
    }
    kill_with(&mut w, 20581, &[0]);
    assert_eq!(
        (item_count(&w, PLAYER, 3170), quest_cond(&w, PLAYER, Q)),
        (1, Some(15))
    );
    kill_with(&mut w, 20582, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3171), 1);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(16));
    talk_page!(w, rx, isael, Q, "30655-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3026), 1, "Talin's spear");
    talk_page!(w, rx, thalia, Q, "30371-16.htm");
    // The unicorn only yields its tears to Talin's spear.
    kill_with(&mut w, 27077, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    equip_weapon_row(&mut w, PLAYER, 3026);
    kill_with(&mut w, 27077, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(19));
    assert_eq!(item_count(&w, PLAYER, 3159), 1);
    talk_page!(w, rx, thalia, Q, "30371-18.htm");
    talk_page!(w, rx, asterios, Q, "30154-09.htm");
    talk_page!(w, rx, cardien, Q, "30460-07.htm");
    assert_eq!(item_count(&w, PLAYER, 3140), 1);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00219_testimony_of_fate() {
    const Q: &str = "Q00219_TestimonyOfFate";
    let mut items = quest_rows(&(3173..=3202).collect::<Vec<_>>());
    items.extend([
        (3172, "Mark of Fate", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        37,
        &items,
        &[
            30476, 30614, 30463, 30114, 30210, 30358, 30419, 31845, 31850,
        ],
    );
    let [
        kaira,
        metheus,
        ixia,
        roa,
        norman,
        thifiell,
        arkenia,
        pixy,
        treant,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, kaira, Q, "30476-02.htm");
    set_race(&mut w, DARK_ELF);
    talk_page!(w, rx, kaira, Q, "30476-01.htm");
    set_first_occupation(&mut w, 32); // PALUS_KNIGHT
    talk_page!(w, rx, kaira, Q, "30476-03.htm");
    event_page!(w, rx, kaira, Q, "30476-05.htm", "30476-05a.htm");
    talk_page!(w, rx, metheus, Q, "30614-01.htm");
    kill_with(&mut w, 20144, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, metheus, Q, "30614-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, ixia, Q, "30463-01.htm");
    // Ixia's ingredients: getRandom(1000000) < CHANCES (Tyrant Kingpin 60 %).
    for id in [3180, 3178, 3182, 3179] {
        give(&mut w, id, 10);
    }
    give(&mut w, 3181, 9);
    kill_with(&mut w, 20193, &[600_000]);
    assert_eq!(item_count(&w, PLAYER, 3181), 9);
    kill_with(&mut w, 20193, &[599_999]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, ixia, Q, "30463-03.htm");
    talk_page!(w, rx, metheus, Q, "30614-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    register_npc(&mut w, 30613, "Folk", 40);
    talk_page!(w, rx, kaira, Q, "30476-09.htm");
    assert_eq!(item_count(&w, PLAYER, 3185), 1, "Alder's skull");
    let spirit = *npcs_of(&mut w, 30613).first().expect("Alder's spirit");
    crate::game_loop::space::position::set_position(&mut w, spirit, (80, 40, 0));
    talk_page!(w, rx, spirit, Q, "30613-01.htm");
    assert!(npcs_of(&mut w, 30613).is_empty());
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(11));
    talk_page!(w, rx, roa, Q, "30114-01.htm");
    event_page!(w, rx, roa, Q, "30114-04.htm", "30114-04.htm");
    talk_page!(w, rx, norman, Q, "30210-01.htm");
    talk_page!(w, rx, kaira, Q, "30476-11.htm");
    // Level 37: Kaira's instructions first.
    event_page!(w, rx, kaira, Q, "30476-12.htm", "30476-13.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(14));
    talk_page!(w, rx, kaira, Q, "30476-14.htm");
    set_level(&mut w, 38);
    talk_page!(w, rx, kaira, Q, "30476-12.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(15));
    talk_page!(w, rx, thifiell, Q, "30358-01.htm");
    talk_page!(w, rx, arkenia, Q, "30419-01.htm");
    event_page!(w, rx, arkenia, Q, "30419-02.htm", "30419-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(17));
    talk_page!(w, rx, pixy, Q, "31845-01.htm");
    event_page!(w, rx, pixy, Q, "31845-02.htm", "31845-02.htm");
    talk_page!(w, rx, pixy, Q, "31845-03.htm");
    for (skull, mob) in [(3194, 20554), (3195, 20600), (3196, 20270), (3197, 20582)] {
        give(&mut w, skull, 9);
        kill_with(&mut w, mob, &[]);
        assert_eq!(item_count(&w, PLAYER, skull), 10);
    }
    talk_page!(w, rx, pixy, Q, "31845-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3198), 1);
    talk_page!(w, rx, treant, Q, "31850-01.htm");
    event_page!(w, rx, treant, Q, "31850-02.htm", "31850-02.htm");
    talk_page!(w, rx, treant, Q, "31850-03.htm");
    kill_with(&mut w, 27079, &[]);
    talk_page!(w, rx, treant, Q, "31850-04.htm");
    talk_page!(w, rx, arkenia, Q, "30419-04.htm");
    event_page!(w, rx, arkenia, Q, "30419-05.htm", "30419-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(18));
    talk_page!(w, rx, thifiell, Q, "30358-04.htm");
    assert_eq!(item_count(&w, PLAYER, 3172), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 98);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00219_kaira_sends_a_player_who_missed_the_spirit_to_roa() {
    const Q: &str = "Q00219_TestimonyOfFate";
    let (mut w, mut rx, n) = setup(
        37,
        &quest_rows(&(3173..=3202).collect::<Vec<_>>()),
        &[30476, 30114],
    );
    // Stuck before Kaira gave the skull herself.
    seed_started(&mut w, PLAYER, Q, 10);
    talk_page!(w, rx, n[0], Q, "30476-10.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 3185)),
        (Some(11), 1)
    );
    talk_page!(w, rx, n[1], Q, "30114-01.htm");
}

#[test]
fn q00220_voltar_takes_the_heads_of_a_player_with_a_second_glove() {
    const Q: &str = "Q00220_TestimonyOfGlory";
    let (mut w, mut rx, n) = setup(
        37,
        &quest_rows(&(3204..=3237).collect::<Vec<_>>()),
        &[30615],
    );
    seed_started(&mut w, PLAYER, Q, 4);
    for id in [3221, 3222, 3223] {
        give(&mut w, id, 1);
    }
    talk_page!(w, rx, n[0], Q, "30615-06.htm");
    let left = [3221, 3222, 3223, 3211].map(|id| item_count(&w, PLAYER, id));
    assert_eq!(
        left,
        [0, 0, 0, 1],
        "the scepter for both heads and the glove"
    );
}

#[test]
fn q00220_testimony_of_glory() {
    const Q: &str = "Q00220_TestimonyOfGlory";
    let mut items = quest_rows(&(3204..=3237).collect::<Vec<_>>());
    items.extend([
        (3203, "Mark of Glory", false),
        (7562, "Dimensional Diamond", false),
    ]);
    let (mut w, mut rx, n) = setup(
        36,
        &items,
        &[
            30514, 30642, 30501, 30515, 30615, 30616, 30617, 30618, 30619, 30571, 30565,
        ],
    );
    let [
        vokian,
        chianta,
        kasman,
        manakia,
        voltar,
        kepra,
        burai,
        harak,
        driko,
        tanapi,
        kakai,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, vokian, Q, "30514-01.htm");
    set_race(&mut w, ORC);
    talk_page!(w, rx, vokian, Q, "30514-02.htm");
    set_level(&mut w, 37);
    talk_page!(w, rx, vokian, Q, "30514-01a.htm");
    set_first_occupation(&mut w, 45); // ORC_RAIDER
    talk_page!(w, rx, vokian, Q, "30514-03.htm");
    event_page!(w, rx, vokian, Q, "30514-05.htm", "30514-05a.htm");
    // Vokian's trophies: a tyrant talon on getRandom(10) < 5.
    give(&mut w, 3206, 9);
    give(&mut w, 3207, 10);
    give(&mut w, 3205, 10);
    kill_with(&mut w, 20192, &[5]);
    assert_eq!(item_count(&w, PLAYER, 3206), 9);
    kill_with(&mut w, 20193, &[5]);
    assert_eq!(item_count(&w, PLAYER, 3206), 9);
    kill_with(&mut w, 20193, &[4]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, vokian, Q, "30514-08.htm");
    talk_page!(w, rx, chianta, Q, "30642-01.htm");
    event_page!(w, rx, chianta, Q, "30642-03.htm", "30642-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    // The letters from Kasman and Manakia.
    talk_page!(w, rx, kasman, Q, "30501-01.htm");
    event_page!(w, rx, kasman, Q, "30501-02.htm", "30501-03.htm");
    event_page!(w, rx, kasman, Q, "30501-02.htm", "30501-04.htm");
    event_page!(w, rx, kasman, Q, "30501-05.htm", "30501-06.htm");
    event_page!(w, rx, kasman, Q, "30501-08.htm", "30501-09.htm");
    talk_page!(w, rx, manakia, Q, "30515-01.htm");
    event_page!(w, rx, manakia, Q, "30515-02.htm", "30515-03.htm");
    event_page!(w, rx, manakia, Q, "30515-05.htm", "30515-06.htm");
    // Breka: Voltar calls his two sons.
    for id in [27080, 27081, 27082, 27083, 27086] {
        register_npc(&mut w, id, "Monster", 40);
    }
    talk_page!(w, rx, voltar, Q, "30615-02.htm");
    event_page!(w, rx, voltar, Q, "30615-04.htm", "30615-04.htm");
    assert_eq!(
        (npcs_of(&mut w, 27080).len(), npcs_of(&mut w, 27081).len()),
        (1, 1)
    );
    talk_page!(w, rx, voltar, Q, "30615-05.htm");
    assert_eq!(
        npcs_of(&mut w, 27080).len(),
        1,
        "no second group while the first lives"
    );
    kill_with(&mut w, 27080, &[]);
    kill_with(&mut w, 27081, &[]);
    assert_eq!(
        item_count(&w, PLAYER, 3223),
        0,
        "glove of Voltar handed back"
    );
    talk_page!(w, rx, voltar, Q, "30615-06.htm");
    // Enku: Kepra's four overlords.
    talk_page!(w, rx, kepra, Q, "30616-02.htm");
    event_page!(w, rx, kepra, Q, "30616-05.htm", "30616-05.htm");
    let overlords = npcs_of(&mut w, 27082);
    assert_eq!(overlords.len(), 4);
    for overlord in overlords {
        assert!(
            crate::geo::distance::within_2d(&w, overlord, kepra, 300.0),
            "the overlords stand beside Kepra"
        );
    }
    for _ in 0..4 {
        kill_with(&mut w, 27082, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 3225), 0);
    talk_page!(w, rx, kepra, Q, "30616-06.htm");
    // Turek: Burai's two thugs.
    talk_page!(w, rx, burai, Q, "30617-02.htm");
    event_page!(w, rx, burai, Q, "30617-04.htm", "30617-04.htm");
    assert_eq!(npcs_of(&mut w, 27083).len(), 2);
    kill_with(&mut w, 27083, &[]);
    kill_with(&mut w, 27083, &[]);
    talk_page!(w, rx, burai, Q, "30617-05.htm");
    // Tunath and Vuku.
    talk_page!(w, rx, harak, Q, "30618-02.htm");
    event_page!(w, rx, harak, Q, "30618-03.htm", "30618-03.htm");
    talk_page!(w, rx, driko, Q, "30619-02.htm");
    event_page!(w, rx, driko, Q, "30619-03.htm", "30619-03.htm");
    talk_page!(w, rx, driko, Q, "30619-04.htm");
    give(&mut w, 3234, 29);
    kill_with(&mut w, 20234, &[75]);
    assert_eq!(item_count(&w, PLAYER, 3234), 29);
    kill_with(&mut w, 20234, &[74]);
    talk_page!(w, rx, driko, Q, "30619-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    talk_page!(w, rx, chianta, Q, "30642-05.htm");
    event_page!(w, rx, chianta, Q, "30642-07.htm", "30642-06.htm");
    talk_page!(w, rx, chianta, Q, "30642-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(5));
    set_level(&mut w, 38);
    talk_page!(w, rx, chianta, Q, "30642-09.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(6));
    assert_eq!(item_count(&w, PLAYER, 3211), 0, "scepters handed in");
    // Timak heads: 500000 + (id - 20583) * 100000 per million.
    give(&mut w, 3218, 20);
    give(&mut w, 3219, 19);
    kill_with(&mut w, 20583, &[500_000]);
    assert_eq!(item_count(&w, PLAYER, 3219), 19);
    kill_with(&mut w, 20588, &[999_999]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    talk_page!(w, rx, chianta, Q, "30642-11.htm");
    talk_page!(w, rx, tanapi, Q, "30571-01.htm");
    event_page!(w, rx, tanapi, Q, "30571-03.htm", "30571-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    // A Ragna orc raises the Revenant of the Tantos chief.
    kill_with(&mut w, 20778, &[]);
    assert_eq!(npcs_of(&mut w, 27086).len(), 1);
    kill_with(&mut w, 27086, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(10));
    talk_page!(w, rx, tanapi, Q, "30571-05.htm");
    talk_page!(w, rx, kakai, Q, "30565-02.htm");
    assert_eq!(item_count(&w, PLAYER, 3203), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 109);
    assert!(quest_completed(&w, PLAYER, Q));
}

#[test]
fn q00220_revenant_complains_once_then_below_a_third() {
    const Q: &str = "Q00220_TestimonyOfGlory";
    let (mut w, _rx, _n) = setup(37, &[], &[]);
    seed_started(&mut w, PLAYER, Q, 9);
    let revenant = NPC_OID + 50;
    add_test_npc(&mut w, revenant, 27086, "Monster", 40, 30, 0, 0);
    let script = w.quests.clone().by_name(Q).unwrap();
    let script_value = |w: &World| {
        w.objects
            .get_component::<model::npc::Npc>(&revenant)
            .unwrap()
            .script_value
    };
    for _ in 0..2 {
        let mut ctx = quests::QuestCtx::new_for_test(&mut w, 1, PLAYER, revenant, script.clone());
        script.on_attack(&mut ctx);
    }
    assert_eq!(script_value(&w), 1, "full HP: only the first line");
    w.objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&revenant)
        .unwrap()
        .cur_hp = 1.0;
    let mut ctx = quests::QuestCtx::new_for_test(&mut w, 1, PLAYER, revenant, script.clone());
    script.on_attack(&mut ctx);
    assert_eq!(script_value(&w), 2);
}

#[test]
fn q00221_testimony_of_prosperity() {
    const Q: &str = "Q00221_TestimonyOfProsperity";
    let mut items = quest_rows(&(3239..=3275).chain([3428]).collect::<Vec<_>>());
    items.extend([
        (3238, "Mark of Prosperity", false),
        (7562, "Dimensional Diamond", false),
        (1867, "Animal Skin", false),
        (3023, "Recipe: Titan Key", false),
        (3030, "Key of Titan", false),
    ]);
    let (mut w, mut rx, n) = setup(
        36,
        &items,
        &[
            30104, 30531, 30532, 30517, 30533, 30519, 30553, 30534, 30555, 30535, 30554, 30536,
            30556, 30005, 30368, 30597, 30466, 30620, 30621, 30622,
        ],
    );
    let [
        parman,
        lockirin,
        spiron,
        shari,
        balanki,
        mion,
        maryse,
        keef,
        torocco,
        filaur,
        bolter,
        arin,
        toma,
        wilford,
        lilith,
        piotur,
        bright,
        emily,
        nikola,
        titan_box,
    ] = n[..]
    else {
        unreachable!()
    };
    talk_page!(w, rx, parman, Q, "30104-01.htm");
    set_race(&mut w, DWARF);
    talk_page!(w, rx, parman, Q, "30104-02.htm");
    set_level(&mut w, 37);
    talk_page!(w, rx, parman, Q, "30104-01a.htm");
    set_first_occupation(&mut w, 54); // SCAVENGER
    talk_page!(w, rx, parman, Q, "30104-03.htm");
    event_page!(w, rx, parman, Q, "30104-04.htm", "30104-04e.htm");
    // Lockirin's collection: five notices, five receipts.
    talk_page!(w, rx, lockirin, Q, "30531-01.htm");
    event_page!(w, rx, lockirin, Q, "30531-02.htm", "30531-02.htm");
    event_page!(w, rx, lockirin, Q, "30531-03.htm", "30531-03.htm");
    event_page!(w, rx, lockirin, Q, "30531-02.htm", "30531-04.htm");
    // Shari gives nothing while Spiron's notice is still unread.
    assert_ne!(
        talk(&mut w, &mut rx, shari, Q),
        Some(page(Q, "30517-01.htm", shari))
    );
    talk_page!(w, rx, spiron, Q, "30532-01.htm");
    talk_page!(w, rx, spiron, Q, "30532-02.htm");
    talk_page!(w, rx, shari, Q, "30517-01.htm");
    talk_page!(w, rx, shari, Q, "30517-02.htm");
    talk_page!(w, rx, spiron, Q, "30532-03.htm");
    talk_page!(w, rx, spiron, Q, "30532-04.htm");
    talk_page!(w, rx, balanki, Q, "30533-01.htm");
    talk_page!(w, rx, mion, Q, "30519-01.htm");
    talk_page!(w, rx, maryse, Q, "30553-01.htm");
    talk_page!(w, rx, maryse, Q, "30553-02.htm");
    give(&mut w, 1867, 100);
    talk_page!(w, rx, maryse, Q, "30553-03.htm");
    talk_page!(w, rx, balanki, Q, "30533-03.htm");
    talk_page!(w, rx, keef, Q, "30534-01.htm");
    talk_page!(w, rx, torocco, Q, "30555-01.htm");
    event_page!(w, rx, torocco, Q, "30555-02.htm", "30555-02.htm");
    talk_page!(w, rx, keef, Q, "30534-03.htm");
    let adena = item_count(&w, PLAYER, 57);
    inventory::take_items(&mut w, 1, PLAYER, 57, adena);
    event_page!(w, rx, keef, Q, "30534-03a.htm", "30534-03a.htm");
    give(&mut w, 57, 5000);
    event_page!(w, rx, keef, Q, "30534-03a.htm", "30534-03b.htm");
    assert_eq!(item_count(&w, PLAYER, 57), 0);
    talk_page!(w, rx, filaur, Q, "30535-01.htm");
    talk_page!(w, rx, bolter, Q, "30554-01.htm");
    talk_page!(w, rx, filaur, Q, "30535-03.htm");
    talk_page!(w, rx, arin, Q, "30536-01.htm");
    talk_page!(w, rx, toma, Q, "30556-01.htm");
    talk_page!(w, rx, arin, Q, "30536-03.htm");
    talk_page!(w, rx, lockirin, Q, "30531-05.htm");
    assert_eq!(item_count(&w, PLAYER, 3241), 1, "old account book");
    // Lilith's wafer for Wilford's brooch, Piotur's seed, Emily's recipe.
    talk_page!(w, rx, wilford, Q, "30005-01.htm");
    event_page!(w, rx, wilford, Q, "30005-04.htm", "30005-04.htm");
    talk_page!(w, rx, lilith, Q, "30368-01.htm");
    event_page!(w, rx, lilith, Q, "30368-03.htm", "30368-03.htm");
    talk_page!(w, rx, piotur, Q, "30597-01.htm");
    event_page!(w, rx, piotur, Q, "30597-02.htm", "30597-02.htm");
    talk_page!(w, rx, bright, Q, "30466-01.htm");
    event_page!(w, rx, bright, Q, "30466-03.htm", "30466-03.htm");
    give(&mut w, 3265, 19);
    give(&mut w, 3266, 10);
    talk_page!(w, rx, bright, Q, "30466-04.htm");
    kill_with(&mut w, 20223, &[3]);
    assert_eq!(item_count(&w, PLAYER, 3265), 19);
    kill_with(&mut w, 20223, &[2]);
    assert_eq!(item_count(&w, PLAYER, 3265), 20);
    talk_page!(w, rx, bright, Q, "30466-05.htm");
    talk_page!(w, rx, emily, Q, "30620-01.htm");
    event_page!(w, rx, emily, Q, "30620-03.htm", "30620-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, parman, Q, "30104-06.htm");
    // Below 38 Parman hands out instructions first.
    event_page!(w, rx, parman, Q, "30104-07.htm", "30104-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, parman, Q, "30104-09.htm");
    set_level(&mut w, 38);
    talk_page!(w, rx, parman, Q, "30104-10.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    // Nikola and the Box of Titan.
    talk_page!(w, rx, nikola, Q, "30621-01.htm");
    event_page!(w, rx, nikola, Q, "30621-04.htm", "30621-04.htm");
    talk_page!(w, rx, titan_box, Q, "30622-01.htm");
    event_page!(w, rx, titan_box, Q, "30622-02.htm", "30622-02.htm");
    talk_page!(w, rx, nikola, Q, "30621-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
    give(&mut w, 3273, 20);
    give(&mut w, 3274, 10);
    give(&mut w, 3275, 9);
    kill_with(&mut w, 20233, &[2]);
    assert_eq!(item_count(&w, PLAYER, 3275), 9);
    kill_with(&mut w, 20233, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(8));
    talk_page!(w, rx, nikola, Q, "30621-07.htm");
    // The key is crafted, so its recipe is in the recipe book.
    crate::game_loop::quests::QuestCtx::for_player(&mut w, PLAYER, Q)
        .unwrap()
        .take_items(3023, -1);
    give(&mut w, 3030, 1);
    talk_page!(w, rx, nikola, Q, "30621-08.htm");
    talk_page!(w, rx, titan_box, Q, "30622-03.htm");
    event_page!(w, rx, titan_box, Q, "30622-04.htm", "30622-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(9));
    assert_eq!(
        (item_count(&w, PLAYER, 3030), item_count(&w, PLAYER, 3023)),
        (0, 0)
    );
    talk_page!(w, rx, parman, Q, "30104-13.htm");
    assert_eq!(item_count(&w, PLAYER, 3238), 1);
    assert_eq!(item_count(&w, PLAYER, 7562), 50);
    assert!(quest_completed(&w, PLAYER, Q));
}
