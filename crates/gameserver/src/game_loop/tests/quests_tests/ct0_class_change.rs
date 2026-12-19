//! Tests of the CT_0 first class-change quests (Q402–Q418). Same patterns as
//! `ct0_q222_q263.rs`: real bypasses, pages compared with the shipped files.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, set_level, setup, talk_page};
use super::*;

/// The `PlayerClass` ordinals the gates check.
const FIGHTER: i32 = 0;
const KNIGHT: i32 = 4;
const MAGE: i32 = 10;

fn has_social_action(pkts: &[Vec<u8>]) -> bool {
    pkts.iter()
        .any(|p| p[0] == server_packets::opcodes::SOCIAL_ACTION)
}

// ---------------------------------------------------------------------------
// Q402 Path to a Human Knight
// ---------------------------------------------------------------------------

const Q402: &str = "Q00402_PathOfTheHumanKnight";
const SWORD_OF_RITUAL: i32 = 1161;
const COIN_OF_LORDS_1: i32 = 1162;
const MARK_OF_ESQUIRE: i32 = 1271;

fn q402_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1162..=1179);
    items.push((MARK_OF_ESQUIRE, "Mark of Esquire", true));
    items.push((SWORD_OF_RITUAL, "Sword of Ritual", false));
    items
}

#[test]
fn q00402_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q402_items(), &[30417]);
    for (class, level, expect) in [
        (KNIGHT, 19, "30417-02a.htm"),
        (MAGE, 19, "30417-03.htm"),
        (FIGHTER, 18, "30417-02.htm"),
        (FIGHTER, 19, "30417-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q402, "30417-01.htm");
        event_page!(w, rx, n[0], Q402, "30417-05.htm", expect);
    }
    // A Fighter who already holds the Sword of Ritual.
    give(&mut w, SWORD_OF_RITUAL, 1);
    event_page!(w, rx, n[0], Q402, "30417-05.htm", "30417-04.htm");
    // The start button does nothing for a Mage.
    set_class(&mut w, MAGE);
    event(&mut w, &mut rx, Q402, "30417-08.htm");
    assert!(!quest_started(&w, PLAYER, Q402));
}

/// Bathis's errand end to end, then three coins and the confirm button.
#[test]
fn q00402_bathis_errand_and_three_coins_confirm() {
    let (mut w, mut rx, n) = setup(19, &q402_items(), &[30417, 30332]);
    set_class(&mut w, FIGHTER);
    talk_page!(w, rx, n[0], Q402, "30417-01.htm");
    event_page!(w, rx, n[0], Q402, "30417-08.htm", "30417-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q402), Some(1));
    assert_eq!(item_count(&w, PLAYER, MARK_OF_ESQUIRE), 1);
    talk_page!(w, rx, n[0], Q402, "30417-09.htm");

    talk_page!(w, rx, n[1], Q402, "30332-01.htm");
    event_page!(w, rx, n[1], Q402, "30332-02.htm", "30332-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1168), 1, "Gludio Guard's 1st mark");
    // A second click does not hand out a second mark.
    event(&mut w, &mut rx, Q402, "30332-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1168), 1);
    // Bugbear Raiders drop a necklace on every kill, up to 10.
    for _ in 0..11 {
        kill_with(&mut w, 20775, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 1169), 10);
    talk_page!(w, rx, n[1], Q402, "30332-04.htm");
    assert_eq!(item_count(&w, PLAYER, COIN_OF_LORDS_1), 1);
    assert_eq!(item_count(&w, PLAYER, 1168), 0);
    assert_eq!(item_count(&w, PLAYER, 1169), 0);
    talk_page!(w, rx, n[1], Q402, "30332-05.htm");

    give(&mut w, 1163, 1);
    talk_page!(w, rx, n[0], Q402, "30417-09.htm");
    give(&mut w, 1164, 1);
    talk_page!(w, rx, n[0], Q402, "30417-10.htm");
    drain(&mut rx);
    event(&mut w, &mut rx, Q402, "30417-13.htm");
    assert_eq!(item_count(&w, PLAYER, SWORD_OF_RITUAL), 1);
    assert_eq!(item_count(&w, PLAYER, MARK_OF_ESQUIRE), 0);
    assert_eq!(item_count(&w, PLAYER, COIN_OF_LORDS_1), 0);
    assert!(quest_of(&w, PLAYER, Q402).is_none(), "repeatable exit");
}

/// With all six coins, talking to Sir Klaus ends the quest on the spot.
#[test]
fn q00402_six_coins_finish_on_talk() {
    let (mut w, mut rx, n) = setup(19, &q402_items(), &[30417]);
    set_class(&mut w, FIGHTER);
    talk(&mut w, &mut rx, n[0], Q402);
    event(&mut w, &mut rx, Q402, "30417-08.htm");
    for coin in 1162..=1166 {
        give(&mut w, coin, 1);
    }
    talk_page!(w, rx, n[0], Q402, "30417-11.htm");
    give(&mut w, 1167, 1);
    drain(&mut rx);
    handle_request_bypass_to_server(
        &mut w,
        1,
        &bypass_body(&format!("npc_{}_Script {Q402}", n[0])),
    );
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q402, "30417-12.htm", n[0])));
    assert!(has_social_action(&pkts));
    assert_eq!(item_count(&w, PLAYER, SWORD_OF_RITUAL), 1);
    assert!(quest_of(&w, PLAYER, Q402).is_none());
}

/// The Undead Priest drops a crucifix on `getRandom(10) < 5`, up to 12.
#[test]
fn q00402_undead_priest_drop_chance() {
    let (mut w, mut rx, n) = setup(19, &q402_items(), &[30417, 30289]);
    set_class(&mut w, FIGHTER);
    talk(&mut w, &mut rx, n[0], Q402);
    event(&mut w, &mut rx, Q402, "30417-08.htm");
    talk(&mut w, &mut rx, n[1], Q402);
    event(&mut w, &mut rx, Q402, "30289-03.htm");
    kill_with(&mut w, 27024, &[5]);
    assert_eq!(item_count(&w, PLAYER, 1171), 0, "roll 5 misses");
    kill_with(&mut w, 27024, &[4]);
    assert_eq!(item_count(&w, PLAYER, 1171), 1, "roll 4 hits");
    for _ in 0..12 {
        kill_with(&mut w, 27024, &[0]);
    }
    assert_eq!(item_count(&w, PLAYER, 1171), 12, "capped at 12");
    talk_page!(w, rx, n[1], Q402, "30289-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1163), 1, "2nd Coin of Lords");
}

// ---------------------------------------------------------------------------
// Q403 Path to a Rogue
// ---------------------------------------------------------------------------

const Q403: &str = "Q00403_PathOfTheRogue";
const ROGUE: i32 = 7;
const NETI_DAGGER: i32 = 1182;
const SPARTOI_BONES: i32 = 1183;
const BEZIQUE_RECOMMENDATION: i32 = 1190;

fn q403_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1180..=1189);
    items.push((BEZIQUE_RECOMMENDATION, "Bezique's Recommendation", false));
    items
}

#[test]
fn q00403_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q403_items(), &[30379]);
    for (class, level, expect) in [
        (ROGUE, 19, "30379-02a.htm"),
        (MAGE, 19, "30379-02.htm"),
        (FIGHTER, 18, "30379-02.htm"),
        (FIGHTER, 19, "30379-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q403, "30379-01.htm");
        event_page!(w, rx, n[0], Q403, "30379-05.htm", expect);
    }
    give(&mut w, BEZIQUE_RECOMMENDATION, 1);
    event_page!(w, rx, n[0], Q403, "30379-05.htm", "30379-04.htm");
}

#[test]
fn q00403_full_path() {
    let (mut w, mut rx, n) = setup(19, &q403_items(), &[30379, 30425]);
    set_class(&mut w, FIGHTER);
    talk(&mut w, &mut rx, n[0], Q403);
    event_page!(w, rx, n[0], Q403, "30379-06.htm", "30379-06.htm");
    talk_page!(w, rx, n[0], Q403, "30379-07.htm");
    talk_page!(w, rx, n[1], Q403, "30425-01.htm");
    event_page!(w, rx, n[1], Q403, "30425-05.htm", "30425-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q403), Some(2));

    // Bare-handed kills drop nothing and never reach the roll.
    kill_with(&mut w, 20054, &[0]);
    assert_eq!(item_count(&w, PLAYER, SPARTOI_BONES), 0);
    assert_eq!(w.forced_rolls_front(), Some(0), "the roll is left unused");
    w.clear_forced_rolls();
    equip_weapon_row(&mut w, PLAYER, NETI_DAGGER);
    // 20054 drops on getRandom(10) < 8.
    kill_with(&mut w, 20054, &[8]);
    assert_eq!(item_count(&w, PLAYER, SPARTOI_BONES), 0, "roll 8 misses");
    kill_with(&mut w, 20054, &[7]);
    assert_eq!(item_count(&w, PLAYER, SPARTOI_BONES), 1, "roll 7 hits");
    for _ in 0..9 {
        kill_with(&mut w, 20054, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q403), Some(3));
    talk_page!(w, rx, n[0], Q403, "30379-10.htm");
    talk_page!(w, rx, n[1], Q403, "30425-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q403), Some(4));
    assert_eq!(item_count(&w, PLAYER, SPARTOI_BONES), 0);
    talk_page!(w, rx, n[1], Q403, "30425-08.htm");
    talk_page!(w, rx, n[0], Q403, "30379-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q403), Some(5));
    talk_page!(w, rx, n[0], Q403, "30379-11.htm");

    // The Cat's Eye Bandit drops one random stolen item a kill; duplicates are lost.
    for roll in [0, 0, 1, 2, 3] {
        kill_with(&mut w, 27038, &[roll]);
    }
    for id in 1186..=1189 {
        assert_eq!(item_count(&w, PLAYER, id), 1);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q403), Some(6));
    drain(&mut rx);
    talk_page!(w, rx, n[0], Q403, "30379-09.htm");
    assert_eq!(item_count(&w, PLAYER, BEZIQUE_RECOMMENDATION), 1);
    assert_eq!(item_count(&w, PLAYER, 1186), 0);
    assert!(quest_of(&w, PLAYER, Q403).is_none());
}

// ---------------------------------------------------------------------------
// Q404 Path to a Human Wizard
// ---------------------------------------------------------------------------

const Q404: &str = "Q00404_PathOfTheHumanWizard";
const WIZARD: i32 = 11;
const BEAD_OF_SEASON: i32 = 1292;

fn q404_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1280..=1291);
    items.push((BEAD_OF_SEASON, "Bead of Season", false));
    items
}

#[test]
fn q00404_gates_on_first_talk() {
    let (mut w, mut rx, n) = setup(19, &q404_items(), &[30391]);
    for (class, level, expect) in [
        (WIZARD, 19, "30391-02a.htm"),
        (FIGHTER, 19, "30391-01.htm"),
        (MAGE, 18, "30391-02.htm"),
        (MAGE, 19, "30391-04.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q404, expect);
    }
    give(&mut w, BEAD_OF_SEASON, 1);
    talk_page!(w, rx, n[0], Q404, "30391-03.htm");
}

/// Parina → Salamander → Sylph → Lizardman → Undine → Snake → Parina.
#[test]
fn q00404_four_elements() {
    let (mut w, mut rx, n) =
        setup(19, &q404_items(), &[30391, 30411, 30412, 30410, 30413, 30409]);
    let (parina, salamander, sylph, lizardman, undine, snake) = (n[0], n[1], n[2], n[3], n[4], n[5]);
    set_class(&mut w, MAGE);
    talk(&mut w, &mut rx, parina, Q404);
    event_page!(w, rx, parina, Q404, "30391-08.htm", "30391-08.htm");
    talk_page!(w, rx, parina, Q404, "30391-05.htm");

    talk_page!(w, rx, salamander, Q404, "30411-01.htm");
    talk_page!(w, rx, salamander, Q404, "30411-02.htm");
    kill_with(&mut w, 20359, &[8]);
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(2), "roll 8 misses the key");
    kill_with(&mut w, 20359, &[7]);
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(3));
    talk_page!(w, rx, salamander, Q404, "30411-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1282), 1, "Flame Earring");

    talk_page!(w, rx, sylph, Q404, "30412-01.htm");
    talk_page!(w, rx, lizardman, Q404, "30410-01.htm");
    event_page!(w, rx, lizardman, Q404, "30410-03.htm", "30410-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(6));
    talk_page!(w, rx, lizardman, Q404, "30410-04.htm");
    talk_page!(w, rx, sylph, Q404, "30412-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1285), 1, "Wind Bangle");

    talk_page!(w, rx, undine, Q404, "30413-01.htm");
    kill_with(&mut w, 27030, &[0]);
    assert_eq!(item_count(&w, PLAYER, 1287), 1);
    kill_with(&mut w, 27030, &[0]);
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(9));
    talk_page!(w, rx, undine, Q404, "30413-03.htm");
    assert_eq!(item_count(&w, PLAYER, 1288), 1, "Water Necklace");

    talk_page!(w, rx, snake, Q404, "30409-01.htm");
    kill_with(&mut w, 20021, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(11), "roll 2 misses the soil");
    kill_with(&mut w, 20021, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q404), Some(12));
    talk_page!(w, rx, snake, Q404, "30409-03.htm");
    talk_page!(w, rx, snake, Q404, "30409-04.htm");

    talk_page!(w, rx, parina, Q404, "30391-06.htm");
    assert_eq!(item_count(&w, PLAYER, BEAD_OF_SEASON), 1);
    for trinket in [1282, 1285, 1288, 1291] {
        assert_eq!(item_count(&w, PLAYER, trinket), 0);
    }
    assert!(quest_of(&w, PLAYER, Q404).is_none());
}

// ---------------------------------------------------------------------------
// Q405 Path to a Cleric
// ---------------------------------------------------------------------------

const Q405: &str = "Q00405_PathOfTheCleric";
const CLERIC: i32 = 15;
const MARK_OF_FATE: i32 = 1201;

fn q405_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1191..=1200);
    items.push((MARK_OF_FATE, "Mark of Fate", false));
    items
}

#[test]
fn q00405_gates_on_first_talk() {
    let (mut w, mut rx, n) = setup(19, &q405_items(), &[30022]);
    for (class, level, expect) in [
        (CLERIC, 19, "30022-02a.htm"),
        (FIGHTER, 19, "30022-02.htm"),
        (MAGE, 18, "30022-03.htm"),
        (MAGE, 19, "30022-01.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q405, expect);
    }
    give(&mut w, MARK_OF_FATE, 1);
    talk_page!(w, rx, n[0], Q405, "30022-04.htm");
}

#[test]
fn q00405_three_books_then_lionel_and_gallint() {
    let (mut w, mut rx, n) = setup(19, &q405_items(), &[30022, 30253, 30333, 30030, 30408, 30017]);
    let (zigaunt, simplon, praga, vivyan, lionel, gallint) = (n[0], n[1], n[2], n[3], n[4], n[5]);
    set_class(&mut w, MAGE);
    talk(&mut w, &mut rx, zigaunt, Q405);
    event_page!(w, rx, zigaunt, Q405, "30022-05.htm", "30022-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1191), 1, "1st Letter of Order");
    talk_page!(w, rx, zigaunt, Q405, "30022-06.htm");

    // Praga and Vivyan want Simplon's books first.
    talk_page!(w, rx, praga, Q405, "30333-02.htm");
    talk_page!(w, rx, simplon, Q405, "30253-01.htm");
    assert_eq!(item_count(&w, PLAYER, 1195), 3);
    talk_page!(w, rx, simplon, Q405, "30253-02.htm");
    talk_page!(w, rx, praga, Q405, "30333-01.htm");
    // Any cond-1 kill brings the pendant.
    kill_with(&mut w, 20026, &[]);
    assert_eq!(item_count(&w, PLAYER, 1198), 1, "Pendant of Mother");
    talk_page!(w, rx, praga, Q405, "30333-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q405), Some(1));
    talk_page!(w, rx, vivyan, Q405, "30030-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q405), Some(2));

    talk_page!(w, rx, lionel, Q405, "30408-02.htm");
    talk_page!(w, rx, zigaunt, Q405, "30022-08.htm");
    assert_eq!(item_count(&w, PLAYER, 1192), 1, "2nd Letter of Order");
    assert_eq!(item_count(&w, PLAYER, 1195), 0);
    talk_page!(w, rx, lionel, Q405, "30408-01.htm");
    talk_page!(w, rx, gallint, Q405, "30017-01.htm");
    talk_page!(w, rx, lionel, Q405, "30408-04.htm");
    talk_page!(w, rx, zigaunt, Q405, "30022-09.htm");
    assert_eq!(item_count(&w, PLAYER, MARK_OF_FATE), 1);
    assert!(quest_of(&w, PLAYER, Q405).is_none());
}

// ---------------------------------------------------------------------------
// Q406 Path to an Elven Knight
// ---------------------------------------------------------------------------

const Q406: &str = "Q00406_PathOfTheElvenKnight";
const ELVEN_FIGHTER: i32 = 18;
const ELVEN_KNIGHT: i32 = 19;
const ELVEN_KNIGHT_BROOCH: i32 = 1204;

fn q406_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1202, 1203, 1205, 1206, 1276]);
    items.push((ELVEN_KNIGHT_BROOCH, "Elven Knight Brooch", false));
    items
}

#[test]
fn q00406_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q406_items(), &[30327]);
    for (class, level, expect) in [
        (ELVEN_KNIGHT, 19, "30327-02a.htm"),
        (FIGHTER, 19, "30327-02.htm"),
        (ELVEN_FIGHTER, 18, "30327-03.htm"),
        (ELVEN_FIGHTER, 19, "30327-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q406, "30327-01.htm");
        event_page!(w, rx, n[0], Q406, "30327-05.htm", expect);
    }
    give(&mut w, ELVEN_KNIGHT_BROOCH, 1);
    event_page!(w, rx, n[0], Q406, "30327-05.htm", "30327-04.htm");
}

#[test]
fn q00406_topaz_and_emerald() {
    let (mut w, mut rx, n) = setup(19, &q406_items(), &[30327, 30317]);
    let (sorius, kluto) = (n[0], n[1]);
    set_class(&mut w, ELVEN_FIGHTER);
    talk(&mut w, &mut rx, sorius, Q406);
    event(&mut w, &mut rx, Q406, "30327-06.htm");
    talk_page!(w, rx, sorius, Q406, "30327-07.htm");
    kill_with(&mut w, 20035, &[7]);
    assert_eq!(item_count(&w, PLAYER, 1205), 0, "roll 7 misses");
    kill_with(&mut w, 20035, &[6]);
    talk_page!(w, rx, sorius, Q406, "30327-08.htm");
    for _ in 0..19 {
        kill_with(&mut w, 20060, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q406), Some(2));
    talk_page!(w, rx, sorius, Q406, "30327-09.htm");
    talk_page!(w, rx, kluto, Q406, "30317-01.htm");
    event_page!(w, rx, kluto, Q406, "30317-02.htm", "30317-02.htm");
    talk_page!(w, rx, kluto, Q406, "30317-03.htm");
    kill_with(&mut w, 20782, &[5]);
    assert_eq!(item_count(&w, PLAYER, 1206), 0, "roll 5 misses");
    for _ in 0..20 {
        kill_with(&mut w, 20782, &[4]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q406), Some(5));
    talk_page!(w, rx, kluto, Q406, "30317-05.htm");
    talk_page!(w, rx, sorius, Q406, "30327-10.htm");
    assert_eq!(item_count(&w, PLAYER, ELVEN_KNIGHT_BROOCH), 1);
    assert!(quest_of(&w, PLAYER, Q406).is_none());
}

// ---------------------------------------------------------------------------
// Q407 Path to an Elven Scout
// ---------------------------------------------------------------------------

const Q407: &str = "Q00407_PathOfTheElvenScout";
const ELVEN_SCOUT: i32 = 22;
const REISA_RECOMMENDATION: i32 = 1217;

fn q407_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1207, 1208, 1209, 1210, 1211, 1212, 1214, 1215, 1216, 1293]);
    items.push((REISA_RECOMMENDATION, "Reisa's Recommendation", false));
    items
}

#[test]
fn q00407_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q407_items(), &[30328]);
    for (class, level, expect) in [
        (ELVEN_SCOUT, 19, "30328-02a.htm"),
        (FIGHTER, 19, "30328-02.htm"),
        (ELVEN_FIGHTER, 18, "30328-03.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q407, "30328-01.htm");
        event_page!(w, rx, n[0], Q407, "30328-05.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q407));
    }
    set_level(&mut w, 19);
    give(&mut w, REISA_RECOMMENDATION, 1);
    event_page!(w, rx, n[0], Q407, "30328-05.htm", "30328-04.htm");
    assert!(!quest_started(&w, PLAYER, Q407));
}

#[test]
fn q00407_torn_letters_and_the_rusted_key() {
    let (mut w, mut rx, n) = setup(19, &q407_items(), &[30328, 30337, 30334, 30426]);
    let (reisa, moretti, babenco, prias) = (n[0], n[1], n[2], n[3]);
    set_class(&mut w, ELVEN_FIGHTER);
    talk(&mut w, &mut rx, reisa, Q407);
    event_page!(w, rx, reisa, Q407, "30328-05.htm", "30328-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1207), 1, "Reisa's letter");
    talk_page!(w, rx, moretti, Q407, "30337-01.htm");
    event_page!(w, rx, moretti, Q407, "30337-03.htm", "30337-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q407), Some(2));
    talk_page!(w, rx, babenco, Q407, "30334-01.htm");
    talk_page!(w, rx, moretti, Q407, "30337-04.htm");
    // Every Ol Mahum Patrol kill brings the next torn letter.
    for _ in 0..4 {
        kill_with(&mut w, 20053, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q407), Some(3));
    talk_page!(w, rx, moretti, Q407, "30337-06.htm");
    talk_page!(w, rx, prias, Q407, "30426-01.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q407), Some(5));
    kill_with(&mut w, 27031, &[6]);
    assert_eq!(quest_cond(&w, PLAYER, Q407), Some(5), "roll 6 misses the key");
    kill_with(&mut w, 27031, &[5]);
    assert_eq!(quest_cond(&w, PLAYER, Q407), Some(6));
    talk_page!(w, rx, prias, Q407, "30426-02.htm");
    talk_page!(w, rx, moretti, Q407, "30337-07.htm");
    talk_page!(w, rx, reisa, Q407, "30328-07.htm");
    assert_eq!(item_count(&w, PLAYER, REISA_RECOMMENDATION), 1);
    assert!(quest_of(&w, PLAYER, Q407).is_none());
}

// ---------------------------------------------------------------------------
// Q408 Path to an Elven Wizard
// ---------------------------------------------------------------------------

const Q408: &str = "Q00408_PathOfTheElvenWizard";
const ELVEN_MAGE: i32 = 25;
const ELVEN_WIZARD: i32 = 26;
const ETERNITY_DIAMOND: i32 = 1230;

fn q408_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1218, 1219, 1220, 1221, 1222, 1223, 1224, 1225, 1226, 1229, 1272, 1273, 1274]);
    items.push((ETERNITY_DIAMOND, "Eternity Diamond", false));
    items
}

#[test]
fn q00408_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q408_items(), &[30414]);
    for (class, level, expect) in [
        (ELVEN_WIZARD, 19, "30414-02a.htm"),
        (MAGE, 19, "30414-03.htm"),
        (ELVEN_MAGE, 18, "30414-04.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q408, "30414-01.htm");
        event_page!(w, rx, n[0], Q408, "30414-06.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q408));
    }
    set_level(&mut w, 19);
    give(&mut w, ETERNITY_DIAMOND, 1);
    event_page!(w, rx, n[0], Q408, "30414-06.htm", "30414-05.htm");
    assert!(!quest_started(&w, PLAYER, Q408));
}

/// The three errands, each ending in a gem; the third gem ends the quest.
#[test]
fn q00408_three_errands() {
    let (mut w, mut rx, n) = setup(19, &q408_items(), &[30414, 30157, 30371, 30423]);
    let (rosella, greenis, thalia, northwind) = (n[0], n[1], n[2], n[3]);
    set_class(&mut w, ELVEN_MAGE);
    talk(&mut w, &mut rx, rosella, Q408);
    event_page!(w, rx, rosella, Q408, "30414-06.htm", "30414-06.htm");
    assert_eq!(item_count(&w, PLAYER, 1229), 1, "Fertility Peridot");
    talk_page!(w, rx, rosella, Q408, "30414-11.htm");

    // Ruby: Rosella's letter → Greenis's charm → 5 red down → ruby.
    event_page!(w, rx, rosella, Q408, "30414-07.htm", "30414-07.htm");
    talk_page!(w, rx, rosella, Q408, "30414-08.htm");
    talk_page!(w, rx, greenis, Q408, "30157-01.htm");
    event_page!(w, rx, greenis, Q408, "30157-02.htm", "30157-02.htm");
    kill_with(&mut w, 20466, &[7]);
    assert_eq!(item_count(&w, PLAYER, 1219), 0, "roll 7 misses");
    for _ in 0..5 {
        kill_with(&mut w, 20466, &[6]);
    }
    talk_page!(w, rx, rosella, Q408, "30414-25.htm");
    talk_page!(w, rx, greenis, Q408, "30157-04.htm");
    assert_eq!(item_count(&w, PLAYER, 1220), 1, "Magical Powers Ruby");
    event_page!(w, rx, rosella, Q408, "30414-07.htm", "30414-10.htm");

    // Aquamarine: apple → Thalia's sap → 5 gold leaves → aquamarine.
    event_page!(w, rx, rosella, Q408, "30414-14.htm", "30414-14.htm");
    talk_page!(w, rx, thalia, Q408, "30371-01.htm");
    event_page!(w, rx, thalia, Q408, "30371-02.htm", "30371-02.htm");
    for _ in 0..5 {
        kill_with(&mut w, 20019, &[3]);
    }
    talk_page!(w, rx, thalia, Q408, "30371-04.htm");
    assert_eq!(item_count(&w, PLAYER, 1221), 1, "Pure Aquamarine");

    // Amethyst: Immortal Love → Northwind's potpourri → 2 amethysts.
    event_page!(w, rx, rosella, Q408, "30414-18.htm", "30414-18.htm");
    talk_page!(w, rx, northwind, Q408, "30423-01.htm");
    kill_with(&mut w, 20047, &[3]);
    kill_with(&mut w, 20047, &[3]);
    talk_page!(w, rx, northwind, Q408, "30423-03.htm");

    talk_page!(w, rx, rosella, Q408, "30414-24.htm");
    assert_eq!(item_count(&w, PLAYER, ETERNITY_DIAMOND), 1);
    assert!(quest_of(&w, PLAYER, Q408).is_none());
}

// ---------------------------------------------------------------------------
// Q409 Path to an Elven Oracle
// ---------------------------------------------------------------------------

const Q409: &str = "Q00409_PathOfTheElvenOracle";
const ORACLE: i32 = 29;
const LEAF_OF_ORACLE: i32 = 1235;

fn q409_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1231, 1232, 1233, 1234, 1236, 1275]);
    items.push((LEAF_OF_ORACLE, "Leaf of Oracle", false));
    items
}

#[test]
fn q00409_gates_on_first_talk() {
    let (mut w, mut rx, n) = setup(19, &q409_items(), &[30293]);
    for (class, level, expect) in [
        (ORACLE, 19, "30293-02a.htm"),
        (MAGE, 19, "30293-02.htm"),
        (ELVEN_MAGE, 18, "30293-03.htm"),
        (ELVEN_MAGE, 19, "30293-01.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q409, expect);
    }
    give(&mut w, LEAF_OF_ORACLE, 1);
    talk_page!(w, rx, n[0], Q409, "30293-04.htm");
}

#[test]
fn q00409_lizardmen_and_tamato() {
    let (mut w, mut rx, n) = setup(19, &q409_items(), &[30293, 30424, 30428]);
    let (manuel, allana, perrin) = (n[0], n[1], n[2]);
    for id in [27032, 27033, 27034, 27035] {
        register_npc(&mut w, id, "Monster", 20);
    }
    set_class(&mut w, ELVEN_MAGE);
    talk(&mut w, &mut rx, manuel, Q409);
    event_page!(w, rx, manuel, Q409, "30293-05.htm", "30293-05.htm");
    talk_page!(w, rx, allana, Q409, "30424-01.htm");
    // The ambush button spawns the three lizardmen and shows nothing.
    assert_eq!(event(&mut w, &mut rx, Q409, "spawn_lizards"), None);
    assert_eq!(quest_cond(&w, PLAYER, Q409), Some(2));
    for id in [27032, 27033, 27034] {
        assert_eq!(npcs_of(&mut w, id).len(), 1, "lizardman {id}");
    }
    // A second click at cond 2 spawns nothing more.
    event(&mut w, &mut rx, Q409, "spawn_lizards");
    assert_eq!(npcs_of(&mut w, 27032).len(), 1);
    talk_page!(w, rx, manuel, Q409, "30293-09.htm");
    kill_with(&mut w, 27033, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q409), Some(3));
    assert_eq!(item_count(&w, PLAYER, 1234), 1, "Lizard Captain's order");

    talk_page!(w, rx, allana, Q409, "30424-02.htm");
    talk_page!(w, rx, perrin, Q409, "30428-01.htm");
    event_page!(w, rx, perrin, Q409, "30428-06.htm", "30428-06.htm");
    assert_eq!(npcs_of(&mut w, 27035).len(), 1, "Tamato");
    kill_with(&mut w, 27035, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q409), Some(5));
    talk_page!(w, rx, allana, Q409, "30424-06.htm");
    talk_page!(w, rx, perrin, Q409, "30428-04.htm");
    talk_page!(w, rx, allana, Q409, "30424-04.htm");
    talk_page!(w, rx, manuel, Q409, "30293-08.htm");
    assert_eq!(item_count(&w, PLAYER, LEAF_OF_ORACLE), 1);
    assert!(quest_of(&w, PLAYER, Q409).is_none());
}
