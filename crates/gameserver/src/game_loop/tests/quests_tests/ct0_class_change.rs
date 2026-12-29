//! Tests of the CT_0 first class-change quests (Q402–Q418). Same patterns as
//! `ct0_q222_q263.rs`: real bypasses, pages compared with the shipped files.

use super::ct0_q222_q263::{
    event_page, give, quest_rows, said, set_level, setup, talk_and_click, talk_page,
};
use super::*;

/// The `PlayerClass` ordinals the gates check.
const FIGHTER: i32 = 0;
const KNIGHT: i32 = 4;
const MAGE: i32 = 10;

/// Hits a fresh `npc_id` once, then kills it with the forced `rolls`.
fn kill_with(world: &mut World, npc_id: i32, rolls: &[i32]) {
    kill_after_hits(world, npc_id, &[None], rolls);
}

/// As [`kill_with`]; each hit is a skill, or `None` for a plain blow.
fn kill_after_hits(world: &mut World, npc_id: i32, hits: &[Option<i32>], rolls: &[i32]) {
    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    add_test_npc(world, oid, npc_id, "Monster", 40, 30, 0, 0);
    for &skill in hits {
        quests::notify_attack(world, PLAYER, oid, npc_id, skill, false);
    }
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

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
    assert_eq!(item_count(&w, PLAYER, 1180), 0, "Neti keeps Bezique's letter");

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
    let (mut w, mut rx, n) = setup(
        19,
        &q404_items(),
        &[30391, 30411, 30412, 30410, 30413, 30409],
    );
    let (parina, salamander, sylph, lizardman, undine, snake) =
        (n[0], n[1], n[2], n[3], n[4], n[5]);
    set_class(&mut w, MAGE);
    talk(&mut w, &mut rx, parina, Q404);
    event_page!(w, rx, parina, Q404, "30391-08.htm", "30391-08.htm");
    talk_page!(w, rx, parina, Q404, "30391-05.htm");

    talk_page!(w, rx, salamander, Q404, "30411-01.htm");
    talk_page!(w, rx, salamander, Q404, "30411-02.htm");
    kill_with(&mut w, 20359, &[8]);
    assert_eq!(
        quest_cond(&w, PLAYER, Q404),
        Some(2),
        "roll 8 misses the key"
    );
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
    assert_eq!(
        quest_cond(&w, PLAYER, Q404),
        Some(11),
        "roll 2 misses the soil"
    );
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
    let (mut w, mut rx, n) = setup(
        19,
        &q405_items(),
        &[30022, 30253, 30333, 30030, 30408, 30017],
    );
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
    assert_eq!(
        quest_cond(&w, PLAYER, Q407),
        Some(5),
        "roll 6 misses the key"
    );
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
    let mut items = quest_rows([
        1218, 1219, 1220, 1221, 1222, 1223, 1224, 1225, 1226, 1229, 1272, 1273, 1274,
    ]);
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
const OTHER: i32 = 3002;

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
    // The lizardmen of one player do not keep another player from calling theirs.
    let _other_rx = ingame_player(&mut w, 2, OTHER, 0, 0, 0);
    seed_started(&mut w, OTHER, Q409, 2);
    bypass_from_open_page(&mut w, 2, &format!("npc_{allana}_Script {Q409}"));
    bypass_from_open_page(&mut w, 2, &format!("Script {Q409} spawn_lizards"));
    let others_lizardmen: Vec<i32> = [27032, 27033, 27034].map(|id| npcs_of(&mut w, id)[1]).into();
    assert_eq!(others_lizardmen.len(), 3);
    for lizardman in others_lizardmen {
        npc::despawn_npc_by_oid(&mut w, lizardman);
    }
    // Allana calls them again when they are gone.
    for id in [27032, 27033, 27034] {
        let lizardman = npcs_of(&mut w, id)[0];
        npc::despawn_npc_by_oid(&mut w, lizardman);
    }
    talk_and_click(&mut w, &mut rx, allana, Q409, &["30424-08.htm", "spawn_lizards"]);
    assert_eq!(npcs_of(&mut w, 27032).len(), 1);
    talk_page!(w, rx, manuel, Q409, "30293-09.htm");
    kill_with(&mut w, 27033, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q409), Some(3));
    assert_eq!(item_count(&w, PLAYER, 1234), 1, "Lizard Captain's order");

    talk_page!(w, rx, allana, Q409, "30424-02.htm");
    talk_page!(w, rx, perrin, Q409, "30428-01.htm");
    event_page!(w, rx, perrin, Q409, "30428-06.htm", "30428-06.htm");
    talk_and_click(&mut w, &mut rx, perrin, Q409, &["30428-03.htm", "30428-06.htm"]);
    assert_eq!(npcs_of(&mut w, 27035).len(), 1, "one Tamil at a time");
    kill_with(&mut w, 27035, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q409), Some(5));
    talk_page!(w, rx, allana, Q409, "30424-06.htm");
    talk_page!(w, rx, perrin, Q409, "30428-04.htm");
    talk_page!(w, rx, allana, Q409, "30424-04.htm");
    talk_page!(w, rx, manuel, Q409, "30293-08.htm");
    assert_eq!(item_count(&w, PLAYER, LEAF_OF_ORACLE), 1);
    assert!(quest_of(&w, PLAYER, Q409).is_none());
}

// ---------------------------------------------------------------------------
// Q410 Path to a Palus Knight
// ---------------------------------------------------------------------------

const Q410: &str = "Q00410_PathOfThePalusKnight";
const DARK_FIGHTER: i32 = 31;
const PALUS_KNIGHT: i32 = 32;
const GAZE_OF_ABYSS: i32 = 1244;

fn q410_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1237..=1243);
    items.push((GAZE_OF_ABYSS, "Gaze of Abyss", false));
    items
}

#[test]
fn q00410_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q410_items(), &[30329]);
    for (class, level, expect) in [
        (PALUS_KNIGHT, 19, "30329-02a.htm"),
        (FIGHTER, 19, "30329-03.htm"),
        (DARK_FIGHTER, 18, "30329-02.htm"),
        (DARK_FIGHTER, 19, "30329-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q410, "30329-01.htm");
        event_page!(w, rx, n[0], Q410, "30329-05.htm", expect);
    }
    give(&mut w, GAZE_OF_ABYSS, 1);
    event_page!(w, rx, n[0], Q410, "30329-05.htm", "30329-04.htm");
}

#[test]
fn q00410_skulls_silk_and_carapace() {
    let (mut w, mut rx, n) = setup(19, &q410_items(), &[30329, 30422]);
    let (virgil, kalinta) = (n[0], n[1]);
    set_class(&mut w, DARK_FIGHTER);
    talk(&mut w, &mut rx, virgil, Q410);
    event(&mut w, &mut rx, Q410, "30329-06.htm");
    talk_page!(w, rx, virgil, Q410, "30329-07.htm");
    for _ in 0..13 {
        kill_with(&mut w, 20049, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q410), Some(2));
    talk_page!(w, rx, virgil, Q410, "30329-09.htm");
    event_page!(w, rx, virgil, Q410, "30329-10.htm", "30329-10.htm");
    talk_page!(w, rx, kalinta, Q410, "30422-01.htm");
    event_page!(w, rx, kalinta, Q410, "30422-02.htm", "30422-02.htm");
    // Five silks without the carapace stay at cond 4; the carapace then ends it.
    for _ in 0..6 {
        kill_with(&mut w, 20043, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 1242), 5);
    assert_eq!(quest_cond(&w, PLAYER, Q410), Some(4));
    talk_page!(w, rx, kalinta, Q410, "30422-03.htm");
    kill_with(&mut w, 20038, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q410), Some(5));
    talk_page!(w, rx, kalinta, Q410, "30422-05.htm");
    event_page!(w, rx, kalinta, Q410, "30422-06.htm", "30422-06.htm");
    talk_page!(w, rx, virgil, Q410, "30329-11.htm");
    assert_eq!(item_count(&w, PLAYER, GAZE_OF_ABYSS), 1);
    assert!(quest_of(&w, PLAYER, Q410).is_none());
}

// ---------------------------------------------------------------------------
// Q411 Path to an Assassin
// ---------------------------------------------------------------------------

const Q411: &str = "Q00411_PathOfTheAssassin";
const ASSASSIN: i32 = 35;
const IRON_HEART: i32 = 1252;

fn q411_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1245, 1246, 1247, 1248, 1250, 1251]);
    items.push((IRON_HEART, "Iron Heart", false));
    items
}

#[test]
fn q00411_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q411_items(), &[30416]);
    for (class, level, expect) in [
        (ASSASSIN, 19, "30416-02a.htm"),
        (FIGHTER, 19, "30416-02.htm"),
        (DARK_FIGHTER, 18, "30416-03.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q411, "30416-01.htm");
        event_page!(w, rx, n[0], Q411, "30416-05.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q411));
    }
    set_level(&mut w, 19);
    give(&mut w, IRON_HEART, 1);
    event_page!(w, rx, n[0], Q411, "30416-05.htm", "30416-04.htm");
}

#[test]
fn q00411_molars_and_shilens_tears() {
    let (mut w, mut rx, n) = setup(19, &q411_items(), &[30416, 30419, 30382]);
    let (triskel, arkenia, leikan) = (n[0], n[1], n[2]);
    set_class(&mut w, DARK_FIGHTER);
    talk(&mut w, &mut rx, triskel, Q411);
    event_page!(w, rx, triskel, Q411, "30416-05.htm", "30416-05.htm");
    talk_page!(w, rx, triskel, Q411, "30416-11.htm");
    talk_page!(w, rx, arkenia, Q411, "30419-01.htm");
    event_page!(w, rx, arkenia, Q411, "30419-05.htm", "30419-05.htm");
    talk_page!(w, rx, leikan, Q411, "30382-01.htm");
    event_page!(w, rx, leikan, Q411, "30382-03.htm", "30382-03.htm");
    talk_page!(w, rx, leikan, Q411, "30382-05.htm");
    for _ in 0..10 {
        kill_with(&mut w, 20369, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q411), Some(4));
    talk_page!(w, rx, leikan, Q411, "30382-07.htm");
    talk_page!(w, rx, triskel, Q411, "30416-09.htm");
    kill_with(&mut w, 27036, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q411), Some(6));
    talk_page!(w, rx, arkenia, Q411, "30419-08.htm");
    talk_page!(w, rx, triskel, Q411, "30416-06.htm");
    assert_eq!(item_count(&w, PLAYER, IRON_HEART), 1);
    assert!(quest_of(&w, PLAYER, Q411).is_none());
}

// ---------------------------------------------------------------------------
// Q412 Path to a Dark Wizard
// ---------------------------------------------------------------------------

const Q412: &str = "Q00412_PathOfTheDarkWizard";
const DARK_MAGE: i32 = 38;
const DARK_WIZARD: i32 = 39;
const JEWEL_OF_DARKNESS: i32 = 1261;

fn q412_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([
        1253, 1254, 1255, 1256, 1257, 1258, 1259, 1260, 1277, 1278, 1279,
    ]);
    items.push((JEWEL_OF_DARKNESS, "Jewel of Darkness", false));
    items
}

#[test]
fn q00412_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q412_items(), &[30421]);
    for (class, level, expect) in [
        (DARK_WIZARD, 19, "30421-02a.htm"),
        (MAGE, 19, "30421-03.htm"),
        (DARK_MAGE, 18, "30421-02.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q412, "30421-01.htm");
        event_page!(w, rx, n[0], Q412, "30421-05.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q412));
    }
    set_level(&mut w, 19);
    give(&mut w, JEWEL_OF_DARKNESS, 1);
    event_page!(w, rx, n[0], Q412, "30421-05.htm", "30421-04.htm");
}

/// The three seeds, in any order; the third ends the quest at Varika.
#[test]
fn q00412_three_seeds() {
    let (mut w, mut rx, n) = setup(19, &q412_items(), &[30421, 30415, 30418, 30419]);
    let (varika, charkeren, annika, arkenia) = (n[0], n[1], n[2], n[3]);
    set_class(&mut w, DARK_MAGE);
    talk(&mut w, &mut rx, varika, Q412);
    event_page!(w, rx, varika, Q412, "30421-05.htm", "30421-05.htm");
    talk_page!(w, rx, varika, Q412, "30421-17.htm");

    // Seed of Anger: Charkeren's key, 3 family remains.
    talk_page!(w, rx, charkeren, Q412, "30415-01.htm");
    event_page!(w, rx, charkeren, Q412, "30415-03.htm", "30415-03.htm");
    event_page!(w, rx, varika, Q412, "30421-07.htm", "30421-08.htm");
    kill_with(&mut w, 20015, &[5]);
    assert_eq!(item_count(&w, PLAYER, 1257), 0, "roll 5 misses");
    for _ in 0..3 {
        kill_with(&mut w, 20015, &[4]);
    }
    talk_page!(w, rx, charkeren, Q412, "30415-05.htm");
    event_page!(w, rx, varika, Q412, "30421-07.htm", "30421-06.htm");

    // Seed of Horror: Annika's candle, 2 knee bones.
    event_page!(w, rx, annika, Q412, "30418-02.htm", "30418-02.htm");
    kill_with(&mut w, 20517, &[0]);
    talk_page!(w, rx, annika, Q412, "30418-03.htm");
    kill_with(&mut w, 20022, &[0]);
    talk_page!(w, rx, annika, Q412, "30418-04.htm");
    assert_eq!(item_count(&w, PLAYER, 1255), 1, "Seed of Horror");

    // Seed of Lunacy: Arkenia's scent, 3 hearts.
    talk_page!(w, rx, arkenia, Q412, "30419-01.htm");
    for _ in 0..3 {
        kill_with(&mut w, 20045, &[0]);
    }
    talk_page!(w, rx, arkenia, Q412, "30419-03.htm");

    talk_page!(w, rx, varika, Q412, "30421-16.htm");
    assert_eq!(item_count(&w, PLAYER, JEWEL_OF_DARKNESS), 1);
    assert!(quest_of(&w, PLAYER, Q412).is_none());
}

// ---------------------------------------------------------------------------
// Q413 Path to a Shillien Oracle
// ---------------------------------------------------------------------------

const Q413: &str = "Q00413_PathOfTheShillienOracle";
const SHILLIEN_ORACLE: i32 = 42;
const ORB_OF_ABYSS: i32 = 1270;

fn q413_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1262..=1269);
    items.push((ORB_OF_ABYSS, "Orb of Abyss", false));
    items
}

#[test]
fn q00413_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q413_items(), &[30330]);
    for (class, level, expect) in [
        (SHILLIEN_ORACLE, 19, "30330-02a.htm"),
        (MAGE, 19, "30330-03.htm"),
        (DARK_MAGE, 18, "30330-02.htm"),
        (DARK_MAGE, 19, "30330-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q413, "30330-01.htm");
        event_page!(w, rx, n[0], Q413, "30330-05.htm", expect);
    }
    give(&mut w, ORB_OF_ABYSS, 1);
    event_page!(w, rx, n[0], Q413, "30330-05.htm", "30330-04.htm");
}

#[test]
fn q00413_runes_and_ashen_bones() {
    let (mut w, mut rx, n) = setup(19, &q413_items(), &[30330, 30377, 30375]);
    let (sidra, talbot, adonius) = (n[0], n[1], n[2]);
    set_class(&mut w, DARK_MAGE);
    talk(&mut w, &mut rx, sidra, Q413);
    event_page!(w, rx, sidra, Q413, "30330-06.htm", "30330-06.htm");
    talk_page!(w, rx, talbot, Q413, "30377-01.htm");
    event_page!(w, rx, talbot, Q413, "30377-02.htm", "30377-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1263), 5, "blank sheets");
    talk_page!(w, rx, talbot, Q413, "30377-03.htm");
    // Each Zombie Soldier kill turns a blank sheet into a bloody rune.
    for _ in 0..5 {
        kill_with(&mut w, 20776, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 1263), 0);
    assert_eq!(quest_cond(&w, PLAYER, Q413), Some(3));
    talk_page!(w, rx, talbot, Q413, "30377-05.htm");
    talk_page!(w, rx, adonius, Q413, "30375-01.htm");
    event_page!(w, rx, adonius, Q413, "30375-04.htm", "30375-04.htm");
    talk_page!(w, rx, adonius, Q413, "30375-06.htm");
    for _ in 0..10 {
        kill_with(&mut w, 20457, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q413), Some(6));
    talk_page!(w, rx, adonius, Q413, "30375-07.htm");
    talk_page!(w, rx, sidra, Q413, "30330-10.htm");
    assert_eq!(item_count(&w, PLAYER, ORB_OF_ABYSS), 1);
    assert!(quest_of(&w, PLAYER, Q413).is_none());
}

// ---------------------------------------------------------------------------
// Q414 Path to an Orc Raider
// ---------------------------------------------------------------------------

const Q414: &str = "Q00414_PathOfTheOrcRaider";
const ORC_FIGHTER: i32 = 44;
const ORC_RAIDER: i32 = 45;
const GREEN_BLOOD: i32 = 1578;
const MARK_OF_RAIDER: i32 = 1592;

fn q414_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1578, 1579, 1580, 1589, 1590, 1591, 8544]);
    items.push((MARK_OF_RAIDER, "Mark of Raider", false));
    items
}

#[test]
fn q00414_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q414_items(), &[30570]);
    for (class, level, expect) in [
        (ORC_RAIDER, 19, "30570-02a.htm"),
        (FIGHTER, 19, "30570-03.htm"),
        (ORC_FIGHTER, 18, "30570-02.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q414, "30570-01.htm");
        event_page!(w, rx, n[0], Q414, "30570-05.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q414));
    }
    set_level(&mut w, 19);
    give(&mut w, MARK_OF_RAIDER, 1);
    event_page!(w, rx, n[0], Q414, "30570-05.htm", "30570-04.htm");
}

/// Green blood piles up until `count <= getRandom(20)` fails; then it is
/// spilled and a Kuruka Ratman Leader appears where the goblin fell.
#[test]
fn q00414_green_blood_summons_the_ratman_leader() {
    let (mut w, mut rx, n) = setup(19, &q414_items(), &[30570]);
    register_npc(&mut w, 27045, "Monster", 20);
    set_class(&mut w, ORC_FIGHTER);
    talk(&mut w, &mut rx, n[0], Q414);
    event(&mut w, &mut rx, Q414, "30570-05.htm");
    kill_with(&mut w, 20320, &[0]);
    assert_eq!(item_count(&w, PLAYER, GREEN_BLOOD), 1, "0 <= roll 0");
    kill_with(&mut w, 20320, &[1]);
    assert_eq!(item_count(&w, PLAYER, GREEN_BLOOD), 2, "1 <= roll 1");
    assert!(npcs_of(&mut w, 27045).is_empty());
    kill_with(&mut w, 20320, &[1]);
    assert_eq!(
        item_count(&w, PLAYER, GREEN_BLOOD),
        0,
        "2 > roll 1 spills it"
    );
    assert_eq!(npcs_of(&mut w, 27045).len(), 1, "Kuruka Ratman Leader");
}

#[test]
fn q00414_kasman_ending() {
    let (mut w, mut rx, n) = setup(19, &q414_items(), &[30570, 30501]);
    let (karukia, kasman) = (n[0], n[1]);
    set_class(&mut w, ORC_FIGHTER);
    talk(&mut w, &mut rx, karukia, Q414);
    event_page!(w, rx, karukia, Q414, "30570-05.htm", "30570-05.htm");
    for _ in 0..10 {
        kill_with(&mut w, 27045, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q414), Some(2));
    talk_page!(w, rx, karukia, Q414, "30570-07.htm");
    event_page!(w, rx, karukia, Q414, "30570-07a.htm", "30570-07a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q414), Some(3));
    talk_page!(w, rx, kasman, Q414, "30501-01.htm");
    kill_with(&mut w, 27054, &[2]);
    talk_page!(w, rx, kasman, Q414, "30501-01.htm");
    kill_with(&mut w, 27054, &[1]);
    talk_page!(w, rx, kasman, Q414, "30501-02.htm");
    kill_with(&mut w, 27054, &[1]);
    assert_eq!(quest_cond(&w, PLAYER, Q414), Some(4));
    talk_page!(w, rx, kasman, Q414, "30501-03.htm");
    assert_eq!(item_count(&w, PLAYER, MARK_OF_RAIDER), 1);
    assert!(quest_of(&w, PLAYER, Q414).is_none());
}

#[test]
fn q00414_tazeer_ending() {
    let (mut w, mut rx, n) = setup(19, &q414_items(), &[30570, 31978]);
    let (karukia, tazeer) = (n[0], n[1]);
    seed_started(&mut w, PLAYER, Q414, 2);
    give(&mut w, 1579, 1); // Goblin dwelling map
    give(&mut w, 1580, 10);
    talk_and_click(&mut w, &mut rx, karukia, Q414, &["30570-07b.htm"]);
    talk_and_click(&mut w, &mut rx, tazeer, Q414, &["31978-02.htm", "31978-03.htm"]);
    assert_eq!(item_count(&w, PLAYER, 1590), 1, "Karukia's report");
    assert_eq!(quest_cond(&w, PLAYER, Q414), Some(6));
    kill_with(&mut w, 27320, &[5]);
    talk_page!(w, rx, tazeer, Q414, "31978-05.htm");
    assert_eq!(item_count(&w, PLAYER, 1590), 0);
    assert_eq!(item_count(&w, PLAYER, MARK_OF_RAIDER), 1);
    assert!(quest_of(&w, PLAYER, Q414).is_none());
}

// ---------------------------------------------------------------------------
// Q415 Path to a Monk
// ---------------------------------------------------------------------------

const Q415: &str = "Q00415_PathOfTheOrcMonk";
const ORC_MONK: i32 = 47;
const KHAVATARI_TOTEM: i32 = 1615;

fn q415_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows((1593..=1614).chain([8545, 8546]));
    items.push((KHAVATARI_TOTEM, "Khavatari Totem", false));
    items
}

fn q415_started(npcs: &[i32]) -> (World, Rx, Vec<i32>) {
    let (mut w, mut rx, n) = setup(19, &q415_items(), npcs);
    set_class(&mut w, ORC_FIGHTER);
    talk(&mut w, &mut rx, n[0], Q415);
    event(&mut w, &mut rx, Q415, "30587-06.htm");
    (w, rx, n)
}

#[test]
fn q00415_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q415_items(), &[30587]);
    for (class, level, expect) in [
        (ORC_MONK, 19, "30587-02a.htm"),
        (FIGHTER, 19, "30587-02.htm"),
        (ORC_FIGHTER, 18, "30587-03.htm"),
        (ORC_FIGHTER, 19, "30587-05.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q415, "30587-01.htm");
        event_page!(w, rx, n[0], Q415, "30587-05.htm", expect);
    }
    give(&mut w, KHAVATARI_TOTEM, 1);
    event_page!(w, rx, n[0], Q415, "30587-05.htm", "30587-04.htm");
}

/// A kill with a sword in hand gives nothing and keeps the quest; fist weapons are fine.
#[test]
fn q00415_only_fists() {
    const SWORD: i32 = 1;
    const FIST: i32 = 4789;
    let (mut w, mut rx, n) = q415_started(&[30587, 30590]);
    w.data
        .item_data
        .set_weapon_type_for_test(SWORD, crate::data::item_data::kinds::WeaponType::Sword);
    w.data
        .item_data
        .set_weapon_type_for_test(FIST, crate::data::item_data::kinds::WeaponType::DualFist);
    talk_page!(w, rx, n[1], Q415, "30590-01.htm");
    equip_weapon_row(&mut w, PLAYER, FIST);
    kill_with(&mut w, 20479, &[]);
    assert_eq!(item_count(&w, PLAYER, 1600), 1, "a Kasha Bear claw");
    // `equip_weapon_row` also empties the bag.
    equip_weapon_row(&mut w, PLAYER, SWORD);
    kill_with(&mut w, 20479, &[]);
    assert_eq!(item_count(&w, PLAYER, 1600), 0, "nothing for a sword");
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(2), "the quest goes on");
}

/// Rosheek's three pouches, then Gantaki's choice: Kasman's ending.
#[test]
fn q00415_pouches_and_the_kasman_ending() {
    let (mut w, mut rx, n) = q415_started(&[30587, 30590, 30501, 30591]);
    let (gantaki, rosheek, kasman, toruku) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, gantaki, Q415, "30587-07.htm");
    talk_page!(w, rx, rosheek, Q415, "30590-01.htm");
    for _ in 0..5 {
        kill_with(&mut w, 20479, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(3));
    assert_eq!(item_count(&w, PLAYER, 1597), 1, "1st full pouch");
    talk_page!(w, rx, rosheek, Q415, "30590-03.htm");
    for _ in 0..5 {
        kill_with(&mut w, 20478, &[]);
    }
    talk_page!(w, rx, rosheek, Q415, "30590-05.htm");
    for _ in 0..5 {
        kill_with(&mut w, 20415, &[]);
    }
    talk_page!(w, rx, rosheek, Q415, "30590-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(8));
    talk_page!(w, rx, gantaki, Q415, "30587-09.htm");
    event_page!(w, rx, gantaki, Q415, "30587-09a.htm", "30587-09a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(9));
    talk_page!(w, rx, kasman, Q415, "30501-01.htm");
    talk_page!(w, rx, toruku, Q415, "30591-01.htm");
    for mob in [20014, 20017, 20024] {
        for _ in 0..3 {
            kill_with(&mut w, mob, &[]);
        }
    }
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(11));
    for _ in 0..3 {
        kill_with(&mut w, 20359, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(12));
    talk_page!(w, rx, toruku, Q415, "30591-03.htm");
    talk_page!(w, rx, kasman, Q415, "30501-04.htm");
    assert_eq!(item_count(&w, PLAYER, KHAVATARI_TOTEM), 1);
    assert!(quest_of(&w, PLAYER, Q415).is_none());
}

/// Gantaki's other choice: Aren's errands and Moira's ending.
#[test]
fn q00415_the_aren_and_moira_ending() {
    let (mut w, mut rx, n) = q415_started(&[30587, 32056, 31979]);
    let (gantaki, aren, moira) = (n[0], n[1], n[2]);
    set_quest_cond(&mut w, PLAYER, Q415, 8);
    give(&mut w, 1603, 1); // Fiery Spirit Scroll
    give(&mut w, 1604, 1); // Rosheek's letter
    event_page!(w, rx, gantaki, Q415, "30587-09b.htm", "30587-09b.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(14));
    talk_page!(w, rx, aren, Q415, "32056-01.htm");
    event_page!(w, rx, aren, Q415, "32056-03.htm", "32056-03.htm");
    // Kasha spider teeth drop on getRandomBoolean() (roll 0 of 2).
    kill_with(&mut w, 20476, &[1]);
    assert_eq!(item_count(&w, PLAYER, 8545), 0, "roll 1 misses");
    for _ in 0..6 {
        kill_with(&mut w, 20476, &[0]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(16));
    talk_page!(w, rx, aren, Q415, "32056-05.htm");
    kill_with(&mut w, 21118, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q415), Some(18));
    // Closing Aren's page does not lose his last lesson.
    talk_page!(w, rx, aren, Q415, "32056-07.htm");
    talk_page!(w, rx, aren, Q415, "32056-07.htm");
    event_page!(w, rx, aren, Q415, "32056-08.htm", "32056-08.htm");
    talk_page!(w, rx, moira, Q415, "31979-01.htm");
    event_page!(w, rx, moira, Q415, "31979-03.htm", "31979-03.htm");
    assert_eq!(item_count(&w, PLAYER, KHAVATARI_TOTEM), 1);
    assert!(quest_of(&w, PLAYER, Q415).is_none());
}

// ---------------------------------------------------------------------------
// Q416 Path to an Orc Shaman
// ---------------------------------------------------------------------------

const Q416: &str = "Q00416_PathOfTheOrcShaman";
const ORC_MAGE: i32 = 49;
const ORC_SHAMAN: i32 = 50;
const MASK_OF_MEDIUM: i32 = 1631;

fn q416_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(1616..=1630);
    items.push((MASK_OF_MEDIUM, "Mask of Medium", false));
    items
}

/// Started, then through Tataru and the Hestui totem spirit to cond 4.
fn q416_at_cond_4(npcs: &[i32]) -> (World, Rx, Vec<i32>) {
    let mut all = vec![30585, 30592];
    all.extend_from_slice(npcs);
    let (mut w, mut rx, n) = setup(19, &q416_items(), &all);
    let (tataru, hestui) = (n[0], n[1]);
    set_class(&mut w, ORC_MAGE);
    talk(&mut w, &mut rx, tataru, Q416);
    event_page!(w, rx, tataru, Q416, "30585-06.htm", "30585-06.htm");
    talk_page!(w, rx, tataru, Q416, "30585-07.htm");
    kill_with(&mut w, 20479, &[]);
    kill_with(&mut w, 20479, &[]);
    assert_eq!(item_count(&w, PLAYER, 1617), 1, "one pelt only");
    kill_with(&mut w, 20478, &[]);
    kill_with(&mut w, 20415, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(2));
    talk_page!(w, rx, tataru, Q416, "30585-08.htm");
    talk_page!(w, rx, hestui, Q416, "30592-01.htm");
    event_page!(w, rx, hestui, Q416, "30592-03.htm", "30592-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(4));
    talk_page!(w, rx, tataru, Q416, "30585-10.htm");
    (w, rx, n)
}

#[test]
fn q00416_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q416_items(), &[30585]);
    for (class, level, expect) in [
        (ORC_SHAMAN, 19, "30585-02a.htm"),
        (ORC_FIGHTER, 19, "30585-02.htm"),
        (ORC_MAGE, 18, "30585-03.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q416, "30585-01.htm");
        event_page!(w, rx, n[0], Q416, "30585-05.htm", expect);
        event(&mut w, &mut rx, Q416, "30585-06.htm");
        assert!(!quest_started(&w, PLAYER, Q416));
    }
    set_level(&mut w, 19);
    give(&mut w, MASK_OF_MEDIUM, 1);
    event_page!(w, rx, n[0], Q416, "30585-05.htm", "30585-04.htm");
}

/// Umos's ending, which CT_0 never lets finish: grizzly blood, the Duda-Mara spirit's net and a Durka
/// Spirit that the parasites summon.
#[test]
fn q00416_umos_ending() {
    let (mut w, mut rx, n) = q416_at_cond_4(&[30502, 30593]);
    let (tataru, umos, duda_mara) = (n[0], n[2], n[3]);
    register_npc(&mut w, 27056, "Monster", 20);
    event_page!(w, rx, tataru, Q416, "30585-11b.htm", "30585-11b.htm");
    talk_page!(w, rx, umos, Q416, "30502-01.htm");
    for _ in 0..3 {
        kill_with(&mut w, 20335, &[]);
    }
    talk_page!(w, rx, umos, Q416, "30502-03.htm");
    talk_page!(w, rx, duda_mara, Q416, "30593-01.htm");
    event_page!(w, rx, duda_mara, Q416, "30593-03.htm", "30593-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(9));
    for _ in 0..5 {
        kill_with(&mut w, 20038, &[0]);
    }
    assert_eq!(
        item_count(&w, PLAYER, 1629),
        5,
        "parasites below 5 never summon"
    );
    kill_with(&mut w, 20043, &[1]);
    assert_eq!(item_count(&w, PLAYER, 1629), 6, "at 5 only roll 0 summons");
    kill_with(&mut w, 20043, &[1]);
    assert_eq!(item_count(&w, PLAYER, 1629), 0, "at 6 roll 1 summons");
    assert_eq!(npcs_of(&mut w, 27056).len(), 1, "Durka Spirit");
    kill_with(&mut w, 27056, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(10));
    talk_page!(w, rx, duda_mara, Q416, "30593-05.htm");
    talk_page!(w, rx, umos, Q416, "30502-06.htm");
    event_page!(w, rx, umos, Q416, "30502-07.htm", "30502-07.htm");
    assert_eq!(item_count(&w, PLAYER, MASK_OF_MEDIUM), 1);
    assert!(quest_of(&w, PLAYER, Q416).is_none());
}

/// Moira's ending: the spirit of Gandi and three Black Leopard hunts (the
/// first leopard at cond 14 only sets the `leopard` var).
#[test]
fn q00416_moira_ending() {
    let (mut w, mut rx, n) = q416_at_cond_4(&[31979, 32057, 32090]);
    let (tataru, moira, gandi, carcass) = (n[0], n[2], n[3], n[4]);
    event_page!(w, rx, tataru, Q416, "30585-11c.htm", "30585-11c.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(12));
    talk_page!(w, rx, moira, Q416, "31979-01.htm");
    talk_page!(w, rx, gandi, Q416, "32057-01.htm");
    event_page!(w, rx, gandi, Q416, "32057-02.htm", "32057-02.htm");
    kill_with(&mut w, 27319, &[]);
    assert_eq!(
        quest_cond(&w, PLAYER, Q416),
        Some(14),
        "first leopard: var only"
    );
    talk_page!(w, rx, carcass, Q416, "32090-01a.htm");
    kill_with(&mut w, 27319, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(15));
    talk_page!(w, rx, carcass, Q416, "32090-01.htm");
    drain(&mut rx);
    kill_with(&mut w, 27319, &[1]);
    assert!(said(
        &drain(&mut rx),
        "Listen to Tejakar Gandi, young Oroka!"
    ));
    assert_eq!(quest_cond(&w, PLAYER, Q416), Some(17));
    event_page!(w, rx, carcass, Q416, "32090-04.htm", "32090-04.htm");
    kill_with(&mut w, 27319, &[]);
    talk_page!(w, rx, carcass, Q416, "32090-06.htm");
    talk_page!(w, rx, gandi, Q416, "32057-04.htm");
    event_page!(w, rx, gandi, Q416, "32057-05.htm", "32057-05.htm");
    talk_page!(w, rx, moira, Q416, "31979-03.htm");
    assert_eq!(item_count(&w, PLAYER, MASK_OF_MEDIUM), 1);
    assert!(quest_of(&w, PLAYER, Q416).is_none());
}

// ---------------------------------------------------------------------------
// Q417 Path to become a Scavenger
// ---------------------------------------------------------------------------

const Q417: &str = "Q00417_PathOfTheScavenger";
const DWARVEN_FIGHTER: i32 = 53;
const SCAVENGER: i32 = 54;
const RING_OF_RAVEN: i32 = 1642;

fn q417_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows((1643..=1657).chain([8543]));
    items.push((RING_OF_RAVEN, "Ring of Raven", false));
    items
}

/// `kill_with`, using Spoil once.
fn kill_spoiled(world: &mut World, npc_id: i32, rolls: &[i32]) {
    const SPOIL: i32 = 254;
    kill_after_hits(world, npc_id, &[None, Some(SPOIL)], rolls);
}

#[test]
fn q00417_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q417_items(), &[30524]);
    for (class, level, expect) in [
        (SCAVENGER, 19, "30524-02a.htm"),
        (FIGHTER, 19, "30524-08.htm"),
        (DWARVEN_FIGHTER, 18, "30524-02.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q417, "30524-01.htm");
        event_page!(w, rx, n[0], Q417, "30524-05.htm", expect);
        assert!(!quest_started(&w, PLAYER, Q417));
    }
    set_level(&mut w, 19);
    give(&mut w, RING_OF_RAVEN, 1);
    event_page!(w, rx, n[0], Q417, "30524-05.htm", "30524-04.htm");
}

/// Mion's errands (the `id` var), the honey bears, the spoiled tarantulas
/// and Raut's ending.
#[test]
fn q00417_full_path_through_raut() {
    let (mut w, mut rx, n) = setup(
        19,
        &q417_items(),
        &[30524, 30519, 30538, 30556, 30316, 30557, 31958],
    );
    let (pippi, mion, zimenf, toma, raut, torai) = (n[0], n[1], n[2], n[3], n[4], n[5]);
    register_npc(&mut w, 27058, "Monster", 25);
    set_class(&mut w, DWARVEN_FIGHTER);
    talk(&mut w, &mut rx, pippi, Q417);
    event_page!(w, rx, pippi, Q417, "30524-05.htm", "30524-05.htm");
    talk_page!(w, rx, mion, Q417, "30519-01.htm");
    w.force_rolls([0]);
    event_page!(w, rx, mion, Q417, "30519_1", "30519-02.htm");
    assert_eq!(item_count(&w, PLAYER, 1649), 1, "Zimenf's potion");
    talk_page!(w, rx, mion, Q417, "30519-05.htm");
    for delivery in 1..=5 {
        talk_page!(w, rx, zimenf, Q417, if delivery < 3 { "30538-01.htm" } else { "30538-02.htm" });
        assert_eq!(quest_cond(&w, PLAYER, Q417), Some(if delivery < 3 { 2 } else { 3 }));
        if delivery < 5 {
            w.force_rolls([0]);
            talk_and_click(&mut w, &mut rx, mion, Q417, &["30519_2"]);
            assert_eq!(item_count(&w, PLAYER, 1649), 1, "potion after delivery {delivery}");
        }
    }
    talk_page!(w, rx, mion, Q417, "30519-15.htm");
    assert_eq!((quest_cond(&w, PLAYER, Q417), item_count(&w, PLAYER, 1646)), (Some(4), 1));

    talk_page!(w, rx, toma, Q417, "30556-01.htm");
    for _ in 0..21 {
        kill_with(&mut w, 20777, &[]);
    }
    assert!(npcs_of(&mut w, 27058).is_empty());
    kill_with(&mut w, 20777, &[11]);
    assert!(npcs_of(&mut w, 27058).is_empty(), "step 21: 10 < roll 11");
    kill_with(&mut w, 20777, &[20]);
    assert_eq!(npcs_of(&mut w, 27058).len(), 1, "step 22: 20 >= roll 20");
    kill_with(&mut w, 27058, &[]);
    assert_eq!(item_count(&w, PLAYER, 1655), 0, "not spoiled");
    for _ in 0..5 {
        kill_spoiled(&mut w, 27058, &[]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q417), Some(6));
    talk_page!(w, rx, toma, Q417, "30556-03.htm");
    kill_spoiled(&mut w, 20403, &[33]);
    assert_eq!(item_count(&w, PLAYER, 1656), 0, "Hunter Tarantula: 33%");
    for _ in 0..20 {
        kill_spoiled(&mut w, 20508, &[59]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q417), Some(8));
    talk_page!(w, rx, toma, Q417, "30556-05a.htm");
    event_page!(w, rx, toma, Q417, "30556-05b.htm", "30556-05b.htm");
    talk_page!(w, rx, raut, Q417, "30316-01.htm");
    event_page!(w, rx, raut, Q417, "30316-02.htm", "30316-02.htm");
    talk_page!(w, rx, torai, Q417, "30557-01.htm");
    event_page!(w, rx, torai, Q417, "30557-03.htm", "30557-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q417), Some(11));
    assert!(npcs_of(&mut w, 30557).is_empty(), "Torai leaves");
    talk_page!(w, rx, toma, Q417, "30556-07.htm");
    talk_page!(w, rx, raut, Q417, "30316-05.htm");
    assert_eq!(item_count(&w, PLAYER, RING_OF_RAVEN), 1);
    assert!(quest_of(&w, PLAYER, Q417).is_none());
}

/// After three deliveries Mion gives in to a player who refuses four times.
#[test]
fn q00417_mion_gives_in_to_refusals() {
    let (mut w, mut rx, n) = setup(19, &q417_items(), &[30519]);
    let mion = n[0];
    seed_started(&mut w, PLAYER, Q417, 2);
    give(&mut w, 1649, 1); // Zimenf's potion
    talk_and_click(&mut w, &mut rx, mion, Q417, &["30519-07.htm"]);
    for _ in 0..3 {
        talk_and_click(&mut w, &mut rx, mion, Q417, &["30519-09.htm"]);
    }
    assert_eq!(quest_cond(&w, PLAYER, Q417), Some(2), "not before three deliveries");
    set_quest_cond(&mut w, PLAYER, Q417, 3);
    talk_and_click(&mut w, &mut rx, mion, Q417, &["30519-09.htm"]);
    talk_and_click(&mut w, &mut rx, mion, Q417, &["30519-09.htm"]);
    assert_eq!((quest_cond(&w, PLAYER, Q417), item_count(&w, PLAYER, 1646)), (Some(4), 1));
}

#[test]
fn q00417_yasheni_ending() {
    let (mut w, mut rx, n) = setup(19, &q417_items(), &[30556, 31958]);
    seed_started(&mut w, PLAYER, Q417, 8);
    give(&mut w, 1654, 1); // Tarantula picture
    give(&mut w, 1656, 20);
    talk_and_click(&mut w, &mut rx, n[0], Q417, &["30556-06b.htm"]);
    talk_page!(w, rx, n[0], Q417, "30556-06c.htm");
    talk_and_click(&mut w, &mut rx, n[1], Q417, &["31958-02.htm"]);
    assert_eq!(item_count(&w, PLAYER, RING_OF_RAVEN), 1);
    assert!(quest_of(&w, PLAYER, Q417).is_none());
}

// ---------------------------------------------------------------------------
// Q418 Path to an Artisan
// ---------------------------------------------------------------------------

const Q418: &str = "Q00418_PathOfTheArtisan";
const ARTISAN: i32 = 56;
const FINAL_PASS_CERTIFICATE: i32 = 1635;

fn q418_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([1632, 1633, 1634, 1636, 1637, 1638, 1639, 1640, 1641]);
    items.push((FINAL_PASS_CERTIFICATE, "Final Pass Certificate", false));
    items
}

/// Started and through the boogle ratman teeth to cond 2.
fn q418_at_cond_2(npcs: &[i32]) -> (World, Rx, Vec<i32>) {
    let mut all = vec![30527];
    all.extend_from_slice(npcs);
    let (mut w, mut rx, n) = setup(19, &q418_items(), &all);
    set_class(&mut w, DWARVEN_FIGHTER);
    talk(&mut w, &mut rx, n[0], Q418);
    event_page!(w, rx, n[0], Q418, "30527-06.htm", "30527-06.htm");
    talk_page!(w, rx, n[0], Q418, "30527-07.htm");
    kill_with(&mut w, 20389, &[7]);
    assert_eq!(item_count(&w, PLAYER, 1636), 0, "70%: roll 7 misses");
    for _ in 0..10 {
        kill_with(&mut w, 20389, &[6]);
    }
    kill_with(&mut w, 20390, &[4]);
    kill_with(&mut w, 20390, &[4]);
    assert_eq!(quest_cond(&w, PLAYER, Q418), Some(2));
    talk_page!(w, rx, n[0], Q418, "30527-08.htm");
    (w, rx, n)
}

#[test]
fn q00418_class_and_level_gates() {
    let (mut w, mut rx, n) = setup(19, &q418_items(), &[30527]);
    for (class, level, expect) in [
        (ARTISAN, 19, "30527-02a.htm"),
        (FIGHTER, 19, "30527-02.htm"),
        (DWARVEN_FIGHTER, 18, "30527-03.htm"),
    ] {
        set_class(&mut w, class);
        set_level(&mut w, level);
        talk_page!(w, rx, n[0], Q418, "30527-01.htm");
        event_page!(w, rx, n[0], Q418, "30527-05.htm", expect);
        event(&mut w, &mut rx, Q418, "30527-06.htm");
        assert!(!quest_started(&w, PLAYER, Q418));
    }
    set_level(&mut w, 19);
    give(&mut w, FINAL_PASS_CERTIFICATE, 1);
    event_page!(w, rx, n[0], Q418, "30527-05.htm", "30527-04.htm");
}

#[test]
fn q00418_kluto_ending() {
    let (mut w, mut rx, n) = q418_at_cond_2(&[30317, 30298]);
    let (silvera, kluto, pinter) = (n[0], n[1], n[2]);
    event_page!(w, rx, silvera, Q418, "30527-08a.htm", "30527-08a.htm");
    talk_page!(w, rx, kluto, Q418, "30317-01.htm");
    event_page!(w, rx, kluto, Q418, "30317-04.htm", "30317-04.htm");
    talk_page!(w, rx, pinter, Q418, "30298-01.htm");
    event_page!(w, rx, pinter, Q418, "30298-03.htm", "30298-03.htm");
    kill_with(&mut w, 20017, &[2]);
    assert_eq!(quest_cond(&w, PLAYER, Q418), Some(5));
    kill_with(&mut w, 20017, &[1]);
    talk_page!(w, rx, pinter, Q418, "30298-05.htm");
    event_page!(w, rx, pinter, Q418, "30298-06.htm", "30298-06.htm");
    talk_page!(w, rx, kluto, Q418, "30317-09.htm");
    event_page!(w, rx, kluto, Q418, "30317-10.htm", "30317-10.htm");
    assert_eq!(item_count(&w, PLAYER, FINAL_PASS_CERTIFICATE), 1);
    assert!(quest_of(&w, PLAYER, Q418).is_none());
}

/// Kluto's second answer passes the player too.
#[test]
fn q00418_klutos_other_answer() {
    let (mut w, mut rx, n) = setup(19, &q418_items(), &[30317]);
    seed_started(&mut w, PLAYER, Q418, 7);
    for id in [1633, 1634, 1641] {
        give(&mut w, id, 1);
    }
    talk_and_click(&mut w, &mut rx, n[0], Q418, &["30317-11.htm", "30317-12.htm"]);
    assert_eq!(item_count(&w, PLAYER, FINAL_PASS_CERTIFICATE), 1);
}

/// Hitchi's answers lead to four different judges, who all give the certificate.
#[test]
fn q00418_every_obi_hitchi_ending_finishes() {
    const OBI: usize = 1;
    const HITCHI: usize = 2;
    const LOCKIRIN: usize = 3;
    const RYDEL: usize = 4;
    let endings: [(&[&str], usize, &[&str]); 4] = [
        (&["31963-02.htm", "31963-03.htm"], LOCKIRIN, &["30531-02.htm", "30531-03.htm", "30531-04.htm", "30531-05.htm"]),
        (&["31963-02.htm", "31963-05.htm"], OBI, &["32052-08.htm", "32052-09.htm", "32052-10.htm", "32052-11.htm"]),
        (&["31963-06.htm", "31963-07.htm"], RYDEL, &["31956-02.htm", "31956-03.htm", "31956-04.htm"]),
        (&["31963-06.htm"], HITCHI, &["31963-06.htm", "31963-09.htm", "31963-10.htm"]),
    ];
    for (answers_to_hitchi, judge, answers_to_judge) in endings {
        let (mut w, mut rx, n) = q418_at_cond_2(&[32052, 31963, 30531, 31956]);
        talk_and_click(&mut w, &mut rx, n[0], Q418, &["30527-08b.htm"]);
        let to_the_story = ["32052-03.htm", "32052-04.htm", "32052-05.htm", "32052-06.htm"];
        talk_and_click(&mut w, &mut rx, n[OBI], Q418, &to_the_story);
        talk_and_click(&mut w, &mut rx, n[HITCHI], Q418, answers_to_hitchi);
        talk_and_click(&mut w, &mut rx, n[judge], Q418, answers_to_judge);
        assert_eq!(item_count(&w, PLAYER, FINAL_PASS_CERTIFICATE), 1, "judge {judge}");
        assert!(quest_of(&w, PLAYER, Q418).is_none());
    }
}
