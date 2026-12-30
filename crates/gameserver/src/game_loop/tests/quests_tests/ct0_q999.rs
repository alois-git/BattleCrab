//! Tests of quest 999, the NPCs of the tutorial, and of the Newbie Guides' scripts.

use super::ct0_q222_q263::{give, kill_with, quest_rows, set_level, set_race, setup};
use super::*;
use crate::game_loop::quests;

const Q: &str = "Q00999_Tutorial";
const TUTORIAL: &str = "Q00255_Tutorial";

const RECOMMENDATION_01: i32 = 1067;
const SOULSHOT_NOVICE: i32 = 5789;
const SPIRITSHOT_NOVICE: i32 = 5790;
const BLUE_GEM: i32 = 6353;
const TOKEN: i32 = 8542;
const SCROLL: i32 = 8594;
const GREMLIN: i32 = 18342;

const HELPER: i32 = 30009; // Talking Island fighter helper
const GRAND_MASTER: i32 = 30008; // Roien
const GUIDE: i32 = 30598; // Talking Island Newbie Guide

fn items() -> Vec<(i32, &'static str, bool)> {
    quest_rows([
        RECOMMENDATION_01,
        SOULSHOT_NOVICE,
        SPIRITSHOT_NOVICE,
        BLUE_GEM,
        TOKEN,
        SCROLL,
    ])
}

/// Q255 as the tutorial window leaves it before the helper (`Ex` -5).
fn seed_tutorial(world: &mut World, ex: i32) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    let qs = q.0.entry(TUTORIAL.to_string()).or_default();
    qs.state = model::quest::state::STARTED;
    qs.vars.insert("Ex".into(), ex.to_string());
}

fn ex(world: &World) -> i32 {
    quest_var_int(world, PLAYER, TUTORIAL, "Ex")
}

/// Click an NPC whose first talk a script owns; the window it sent.
fn first_talk(world: &mut World, rx: &mut Rx, oid: i32, npc_id: i32) -> Option<String> {
    drain(rx);
    assert!(quests::notify_first_talk(world, 1, PLAYER, oid, npc_id));
    world.objects.add_components(&PLAYER, LastFolkNpc(oid));
    last_html(&drain(rx))
}

/// A Newbie Guide with the HUMAN race its template declares.
fn add_guide(world: &mut World, oid: i32) {
    let mut t = crate::data::npc_data::default_template(GUIDE);
    t.type_name = "Folk".into();
    t.race = Some(0);
    world.data.npc_data.insert_for_test(t);
    add_test_npc(world, oid, GUIDE, "Folk", 70, 30, 0, 0);
}

#[test]
fn q00999_human_fighter_walks_helper_gremlin_and_grand_master() {
    let (mut w, mut rx, n) = setup(1, &items(), &[HELPER, GRAND_MASTER]);
    w.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    seed_tutorial(&mut w, -5);

    // The helper starts the tutorial's NPC half: Ex 0, step 1.
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30530-01.htm", n[0]))
    );
    assert_eq!(ex(&w), 0);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "step"), 1);

    // Without the gem: "go hunt the gremlin".
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30530-02.htm", n[0]))
    );

    // The first gremlin only advances Ex; the next one drops the gem.
    kill_with(&mut w, GREMLIN, &[0]);
    assert_eq!(ex(&w), 2);
    kill_with(&mut w, GREMLIN, &[0]);
    give(&mut w, BLUE_GEM, 1);

    // The gem buys the recommendation and 200 Soulshots.
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30009-03.htm", n[0]))
    );
    assert_eq!(item_count(&w, PLAYER, BLUE_GEM), 0);
    assert_eq!(item_count(&w, PLAYER, RECOMMENDATION_01), 1);
    assert_eq!(item_count(&w, PLAYER, SOULSHOT_NOVICE), 200);
    assert_eq!(ex(&w), 3);
    assert_eq!(quest_var_int(&w, PLAYER, TUTORIAL, "ucMemo"), 3);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30009-04.htm", n[0]))
    );

    // The grand master trades it for 50 SP and 200 more Soulshots, once.
    assert_eq!(
        first_talk(&mut w, &mut rx, n[1], GRAND_MASTER),
        Some(page(Q, "30008-02.htm", n[1]))
    );
    assert_eq!(
        event(&mut w, &mut rx, Q, "30008_02"),
        Some(page(Q, "30008-03.htm", n[1]))
    );
    assert_eq!(item_count(&w, PLAYER, RECOMMENDATION_01), 0);
    assert_eq!(item_count(&w, PLAYER, SOULSHOT_NOVICE), 400);
    assert_eq!(ex(&w), 4);
    assert_eq!(quest_var_int(&w, PLAYER, Q, "onlyone"), 1);
    event(&mut w, &mut rx, Q, "30008_02");
    assert_eq!(item_count(&w, PLAYER, SOULSHOT_NOVICE), 400, "only once");

    // Done: the helper only says goodbye, the grand master its step-4 page.
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30575-05.htm", n[0]))
    );
    assert_eq!(
        first_talk(&mut w, &mut rx, n[1], GRAND_MASTER),
        Some(page(Q, "30008-04.htm", n[1]))
    );
}

#[test]
fn q00999_gates() {
    let (mut w, mut rx, n) = setup(10, &items(), &[HELPER]);
    // No Q255 state: the plain chat window (no quest page).
    let html = first_talk(&mut w, &mut rx, n[0], HELPER);
    assert_ne!(html, Some(page(Q, "30530-01.htm", n[0])));
    // Level 10: the helper turns the player away.
    seed_tutorial(&mut w, -5);
    assert_eq!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30575-05.htm", n[0]))
    );
    // Another race's helper has nothing for a level 1 elf.
    set_level(&mut w, 1);
    set_race(&mut w, 1);
    assert_ne!(
        first_talk(&mut w, &mut rx, n[0], HELPER),
        Some(page(Q, "30530-01.htm", n[0]))
    );
    assert_eq!(ex(&w), -5);
}

#[test]
fn newbie_helper_gives_the_graduation_gifts_once() {
    let (mut w, mut rx, _) = setup(5, &items(), &[]);
    add_guide(&mut w, NPC_OID);
    w.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    // Before the grand master (Ex < 4): only the chat window.
    seed_tutorial(&mut w, 3);
    let html = first_talk(&mut w, &mut rx, NPC_OID, GUIDE).expect("chat window");
    assert!(html.contains("Script NewbieHelper advice"), "{html}");
    assert_eq!(item_count(&w, PLAYER, TOKEN), 0);

    seed_tutorial(&mut w, 4);
    w.force_rolls([0]);
    first_talk(&mut w, &mut rx, NPC_OID, GUIDE);
    assert_eq!(item_count(&w, PLAYER, SOULSHOT_NOVICE), 200);
    assert_eq!(item_count(&w, PLAYER, TOKEN), 12);
    assert_eq!(item_count(&w, PLAYER, SCROLL), 2);
    first_talk(&mut w, &mut rx, NPC_OID, GUIDE);
    assert_eq!(item_count(&w, PLAYER, TOKEN), 12, "once per character");
}

#[test]
fn newbie_helper_advice_and_travel_token() {
    let (mut w, mut rx, _) = setup(5, &items(), &[]);
    add_guide(&mut w, NPC_OID);
    first_talk(&mut w, &mut rx, NPC_OID, GUIDE);

    // Advice: the guide's own `default/30598-1.htm` for a first-class human.
    let html = event(&mut w, &mut rx, "NewbieHelper", "advice").expect("advice");
    assert_eq!(
        html,
        crate::data::htm_cache::read_htm(format!(
            "{}data/html/default/30598-1.htm",
            crate::data::DIST_GAME
        ))
        .unwrap()
        .replace("%objectId%", &NPC_OID.to_string())
    );
    set_race(&mut w, 2);
    let html = event(&mut w, &mut rx, "NewbieHelper", "advice").expect("other race");
    assert!(
        html.contains(
            &crate::data::htm_cache::read_htm(format!(
                "{}data/scripts/ai/others/NewbieHelper/30598-003.htm",
                crate::data::DIST_GAME
            ))
            .unwrap()[..20]
        )
    );
    set_race(&mut w, 0);

    assert_eq!(event(&mut w, &mut rx, "NewbieTravelToken", "30599"), None);
    give(&mut w, TOKEN, 2);
    event(&mut w, &mut rx, "NewbieTravelToken", "30599");
    assert_eq!(item_count(&w, PLAYER, TOKEN), 1);
    let p = w.objects.get_component::<Position>(&PLAYER).unwrap();
    assert_eq!((p.x, p.y), (46890, 51531));
}

#[test]
fn miss_queen_gives_one_coupon_before_and_one_after_the_class_change() {
    const TRAINEE_COUPON: i32 = 7832;
    let (mut w, mut rx, n) = setup(5, &quest_rows([TRAINEE_COUPON, 7833]), &[31760]);
    first_talk(&mut w, &mut rx, n[0], 31760).expect("her page");
    w.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    let mut ask =
        |w: &mut World, event_name: &str| event(w, &mut rx, "MissQueen", event_name).unwrap();
    assert!(
        ask(&mut w, "newbie_coupon").contains("not qualified"),
        "level 5"
    );
    set_level(&mut w, 6);
    assert!(ask(&mut w, "traveller_coupon").contains("not qualified"));
    assert!(ask(&mut w, "newbie_coupon").contains("Here's the coupon"));
    assert!(ask(&mut w, "newbie_coupon").contains("already received"));
    assert_eq!(item_count(&w, PLAYER, TRAINEE_COUPON), 1);
}

#[test]
fn an_adventure_guildsman_marks_a_raid_boss_on_the_map() {
    const TIRAK: i32 = 25038;
    let (mut w, mut rx, n) = setup(20, &items(), &[31729]);
    add_test_npc(&mut w, NPC_OID + 50, TIRAK, "RaidBoss", 28, 60, 4000, 5000);
    assert!(
        talk(&mut w, &mut rx, n[0], "RaidbossInfo")
            .unwrap()
            .contains("RaidbossInfo level20.htm")
    );
    let list = event(&mut w, &mut rx, "RaidbossInfo", "level20.htm").unwrap();
    assert!(list.contains("RaidbossInfo 25038"));
    drain(&mut rx);
    bypass_from_open_page(&mut w, 1, "Script RaidbossInfo 25038");
    let radar = drain(&mut rx)
        .iter()
        .filter(|p| p[0] == crate::network::server_packets::opcodes::RADAR_CONTROL)
        .count();
    assert_eq!(radar, 2);
}
