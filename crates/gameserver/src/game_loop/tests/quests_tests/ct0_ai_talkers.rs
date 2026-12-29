//! Tests of Abercrombie, Asamah, Kier and Dorian.

use super::ct0_q222_q263::{give, quest_rows, setup};
use super::*;
use crate::game_loop::quests;

fn ai_page(dir: &str, file: &str, oid: i32) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/others/{dir}/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {dir}/{file}"))
    .replace("%objectId%", &oid.to_string())
}

fn first_talk(world: &mut World, rx: &mut Rx, oid: i32, npc_id: i32) -> Option<String> {
    drain(rx);
    assert!(quests::notify_first_talk(world, 1, PLAYER, oid, npc_id));
    world.objects.add_components(&PLAYER, LastFolkNpc(oid));
    last_html(&drain(rx))
}

fn complete(world: &mut World, quest: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(quest.to_string()).or_default().state = model::quest::state::COMPLETED;
}

#[test]
fn abercrombie_greets_by_badge() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([7246, 7247]), &[31555]);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 31555),
        Some(ai_page("Abercrombie", "31555-09.html", n[0]))
    );
    give(&mut w, 7246, 1);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 31555),
        Some(ai_page("Abercrombie", "31555-01.html", n[0]))
    );
    give(&mut w, 7247, 1);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 31555),
        Some(ai_page("Abercrombie", "31555-07.html", n[0]))
    );
}

#[test]
fn asamah_deals_after_q111() {
    let (mut w, mut rx, n) = setup(75, &[], &[32115]);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 32115),
        Some(ai_page("Asamah", "32115-02.htm", n[0]))
    );
    complete(&mut w, "Q00111_ElrokianHuntersProof");
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 32115),
        Some(ai_page("Asamah", "32115-01.htm", n[0]))
    );
    assert_eq!(
        event(&mut w, &mut rx, "Asamah", "32115-03.htm"),
        Some(ai_page("Asamah", "32115-03.htm", n[0]))
    );
    assert_eq!(
        event(&mut w, &mut rx, "Asamah", "32115-02.htm"),
        None,
        "only 03 and 04"
    );
}

#[test]
fn kier_talks_until_q115_is_done() {
    let (mut w, mut rx, n) = setup(50, &[], &[32022]);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 32022),
        Some(ai_page("Kier", "32022-02.html", n[0]))
    );
    seed_started(&mut w, PLAYER, "Q00115_TheOtherSideOfTruth", 1);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 32022),
        Some(ai_page("Kier", "32022-01.html", n[0]))
    );
    complete(&mut w, "Q00115_TheOtherSideOfTruth");
    assert_eq!(first_talk(&mut w, &mut rx, n[0], 32022), None);
}

#[test]
fn dorian_breaks_the_silver_cross_on_sight() {
    let (mut w, _rx, _) = setup(65, &quest_rows([7153, 7154]), &[]);
    let mut t = crate::data::npc_data::default_template(25332);
    t.type_name = "Monster".into();
    t.aggro_range = 500;
    w.data.npc_data.insert_for_test(t);
    add_test_npc(&mut w, NPC_OID + 50, 25332, "Monster", 66, 100, 0, 0);
    seed_started(&mut w, PLAYER, "Q00024_InhabitantsOfTheForestOfTheDead", 3);
    give(&mut w, 7153, 1);

    quests::handle_creature_see_sweep(&mut w);
    assert_eq!(item_count(&w, PLAYER, 7153), 0);
    assert_eq!(item_count(&w, PLAYER, 7154), 1);
    assert_eq!(
        quest_var_int(&w, PLAYER, "Q00024_InhabitantsOfTheForestOfTheDead", "cond"),
        4
    );
}

#[test]
fn selina_sells_buffs_for_golden_ram_coins() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([7246, 7247, 7251]), &[31556]);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 31556),
        Some(ai_page("Selina", "31556-09.html", n[0]))
    );
    give(&mut w, 7247, 1);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], 31556),
        Some(ai_page("Selina", "31556-08.html", n[0]))
    );
    // Haste costs 6 coins: 5 is not enough.
    give(&mut w, 7251, 5);
    assert_eq!(
        event(&mut w, &mut rx, "Selina", "4357"),
        Some(ai_page("Selina", "31556-02.html", n[0]))
    );
    give(&mut w, 7251, 1);
    event(&mut w, &mut rx, "Selina", "4357");
    assert_eq!(
        item_count(&w, PLAYER, 7251),
        6,
        "paid when the cast lands, not before"
    );
    quests::notify_spell_finished(&mut w, n[0], 31556, 4357, PLAYER);
    assert_eq!(item_count(&w, PLAYER, 7251), 0);
}

#[test]
fn town_pets_wander_near_their_spawn() {
    let (mut w, _rx, n) = setup(10, &[], &[31205]); // Katz, at (50, 0)
    let key = ("TownPets", "move".to_string(), n[0], 0);
    quests::notify_spawn(&mut w, n[0], 31205);
    let seq = *w.script_timers.get(&key).expect("move timer on spawn");
    w.force_rolls([100, 0]); // spawn + (50, -50)
    quests::handle_script_timer(&mut w, "TownPets", "move".into(), n[0], 0, seq, 0);
    let seq2 = *w.script_timers.get(&key).expect("rescheduled");
    assert_ne!(seq, seq2, "the next move is queued");
}

fn pos(w: &World) -> (i32, i32) {
    let p = w.objects.get_component::<Position>(&PLAYER).unwrap();
    (p.x, p.y)
}

fn move_back(w: &mut World) {
    *w.objects.get_component_mut::<Position>(&PLAYER).unwrap() = Position {
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
    };
}

#[test]
fn oracle_teleport_dawn_priest_and_temple_return() {
    // Priest of Dawn 31080 (index 2 in TELEPORTERS) and a temple priest.
    let (mut w, mut rx, n) = setup(40, &[], &[31080, 31127]);
    talk(&mut w, &mut rx, n[0], "OracleTeleport");
    assert_eq!(pos(&w), (-80157, 111344), "to the Oracle of Dawn");
    assert_eq!(quest_var_int(&w, PLAYER, "OracleTeleport", "id"), 2);

    move_back(&mut w);
    talk(&mut w, &mut rx, n[1], "OracleTeleport");
    event(&mut w, &mut rx, "OracleTeleport", "Return");
    assert_eq!(pos(&w), (16354, 142820), "back to RETURN_LOCS[2]");
    assert!(
        quest_of(&w, PLAYER, "OracleTeleport").is_none(),
        "state exited"
    );
}

#[test]
fn oracle_teleport_ziggurat_takes_the_fee() {
    let (mut w, mut rx, n) = setup(45, &quest_rows([7079]), &[31095]);
    assert_eq!(
        talk(&mut w, &mut rx, n[0], "OracleTeleport"),
        Some(ai_page("OracleTeleport", "ziggurat_nofrag.htm", n[0]))
    );
    give(&mut w, 7079, 1);
    give(&mut w, 57, 7999);
    assert_eq!(
        talk(&mut w, &mut rx, n[0], "OracleTeleport"),
        Some(ai_page("OracleTeleport", "ziggurat_noadena.htm", n[0]))
    );
    give(&mut w, 57, 1);
    assert_eq!(
        talk(&mut w, &mut rx, n[0], "OracleTeleport"),
        Some(ai_page("OracleTeleport", "ziggurat.htm", n[0]))
    );
    event(&mut w, &mut rx, "OracleTeleport", "zigurratDimensional");
    assert_eq!(item_count(&w, PLAYER, 57), 0);
    assert_eq!(pos(&w), (-114755, -179466), "into the rift entrance");
}
