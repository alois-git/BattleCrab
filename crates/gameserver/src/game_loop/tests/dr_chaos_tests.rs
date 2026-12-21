//! `ai/bosses/DrChaos`.

use super::*;

use crate::game_loop::grand_boss::find_spawned;
use crate::game_loop::quests;
use crate::game_loop::space::position::pos_of;
use crate::scripts::dr_chaos::{self, CHAOS_GOLEM, status};

const DOCTOR: i32 = 32033;
const DOCTOR_LOC: (i32, i32, i32) = (96320, -110912, -3328);
const CID: u32 = 1;
const PLAYER: i32 = 9970;
const SECOND: u64 = 10;
const MINUTE: u64 = 60 * SECOND;

fn chaos_world(golem_status: i32) -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, link) = quest_test_world();
    register_npc_hp(&mut world, DOCTOR, "Folk", 70, 1000.0);
    register_npc_hp(&mut world, CHAOS_GOLEM, "GrandBoss", 52, 100_000.0);
    world.grand_bosses.insert(
        CHAOS_GOLEM,
        model::grand_boss::GrandBoss {
            boss_id: CHAOS_GOLEM,
            loc_x: 96080,
            loc_y: -110822,
            loc_z: -3343,
            heading: 0,
            respawn_time: 0,
            current_hp: 0.0,
            current_mp: 0.0,
            status: golem_status,
        },
    );
    (world, db, link)
}

fn player_near_doctor(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = DOCTOR_LOC;
    ingame_player(world, CID, PLAYER, x + 100, y, z)
}

fn golem_status(world: &World) -> i32 {
    world.grand_bosses[&CHAOS_GOLEM].status
}

fn patience(world: &World) -> i32 {
    let doctor = find_spawned(world, DOCTOR).unwrap();
    world
        .objects
        .get_component::<model::npc::Npc>(&doctor)
        .unwrap()
        .vars["patience"]
}

fn talk_to_doctor(world: &mut World) -> Option<String> {
    let doctor = find_spawned(world, DOCTOR).unwrap();
    let script = world.quests.by_name("DrChaos").unwrap();
    let mut ctx = quests::QuestCtx::new_for_test(world, CID, PLAYER, doctor, script.clone());
    script.on_first_talk(&mut ctx)
}

#[test]
fn the_stored_status_decides_who_is_there_after_a_restart() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    assert!(find_spawned(&world, DOCTOR).is_some());
    assert!(find_spawned(&world, CHAOS_GOLEM).is_none());

    let (mut world, _db, _link) = chaos_world(status::CRAZY);
    world.grand_bosses.get_mut(&CHAOS_GOLEM).unwrap().current_hp = 4321.0;
    dr_chaos::resolve_at_boot(&mut world);
    assert!(find_spawned(&world, DOCTOR).is_none());
    let golem = find_spawned(&world, CHAOS_GOLEM).expect("the golem is back");
    assert_eq!(
        world
            .objects
            .get_component::<Vitals>(&golem)
            .unwrap()
            .cur_hp,
        4321.0
    );

    let (mut world, _db, _link) = chaos_world(status::DEAD);
    dr_chaos::resolve_at_boot(&mut world);
    assert!(find_spawned(&world, DOCTOR).is_some(), "his time is over");
    assert_eq!(golem_status(&world), status::NORMAL);

    let (mut world, _db, _link) = chaos_world(status::DEAD);
    world
        .grand_bosses
        .get_mut(&CHAOS_GOLEM)
        .unwrap()
        .respawn_time = commons::util::now_millis() + 60_000;
    dr_chaos::resolve_at_boot(&mut world);
    assert!(find_spawned(&world, DOCTOR).is_none(), "one more minute");
    advance_ticks(&mut world, MINUTE);
    assert!(find_spawned(&world, DOCTOR).is_some());
}

#[test]
fn a_player_who_stays_near_him_wakes_the_golem() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    let _rx = player_near_doctor(&mut world);

    advance_ticks(&mut world, 29 * SECOND);
    assert_eq!(golem_status(&world), status::NORMAL);
    assert_eq!(patience(&world), 1);
    advance_ticks(&mut world, SECOND);
    assert_eq!(golem_status(&world), status::CRAZY);
    assert!(
        find_spawned(&world, CHAOS_GOLEM).is_none(),
        "he plays his scene first"
    );

    advance_ticks(&mut world, 17 * SECOND);
    assert!(find_spawned(&world, DOCTOR).is_none());
    let golem = find_spawned(&world, CHAOS_GOLEM).expect("the golem");
    assert_eq!(pos_of(&world, golem), Some((96080, -110822, -3343)));
}

#[test]
fn he_warns_when_half_his_patience_is_gone() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    let mut rx = player_near_doctor(&mut world);
    drain(&mut rx);

    advance_ticks(&mut world, 14 * SECOND);
    assert_eq!(drain_count(&mut rx, server_packets::opcodes::NPC_SAY), 0);
    advance_ticks(&mut world, SECOND);
    assert_eq!(drain_count(&mut rx, server_packets::opcodes::NPC_SAY), 1);
}

#[test]
fn the_dead_and_the_distant_do_not_bother_him() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    let _corpse_rx = player_near_doctor(&mut world);
    world
        .objects
        .get_component_mut::<Vitals>(&PLAYER)
        .unwrap()
        .dead = true;
    let (x, y, z) = DOCTOR_LOC;
    let _distant_rx = ingame_player(&mut world, 2, PLAYER + 1, x + 600, y, z);

    advance_ticks(&mut world, 10 * SECOND);

    assert_eq!(patience(&world), 30);
}

#[test]
fn talking_to_him_makes_him_angrier() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    let _rx = player_near_doctor(&mut world);
    let talk = |world: &mut World| {
        world.force_roll(4);
        let page = talk_to_doctor(world);
        world.clear_forced_rolls();
        page.unwrap_or_default()
    };

    assert!(talk(&mut world).contains("What?! Who are you?"));
    assert!(talk(&mut world).contains("Why are you standing here?"));
    talk(&mut world);
    assert!(talk(&mut world).contains("I know why you are here, traitor!"));
    talk(&mut world);
    assert_eq!(talk(&mut world), "");
    assert_eq!(golem_status(&world), status::CRAZY);
}

#[test]
fn the_golem_leaves_after_30_minutes_without_an_attack() {
    let (mut world, _db, _link) = chaos_world(status::CRAZY);
    dr_chaos::resolve_at_boot(&mut world);
    let (x, y, z) = (0, 0, 0);
    let _rx = ingame_player(&mut world, CID, PLAYER, x, y, z);
    let golem = find_spawned(&world, CHAOS_GOLEM).unwrap();

    advance_ticks(&mut world, 20 * MINUTE);
    quests::notify_attack(&mut world, PLAYER, golem, CHAOS_GOLEM, None, false);
    advance_ticks(&mut world, 30 * MINUTE);
    assert!(find_spawned(&world, CHAOS_GOLEM).is_some());

    advance_ticks(&mut world, MINUTE);
    assert!(find_spawned(&world, CHAOS_GOLEM).is_none());
    assert!(find_spawned(&world, DOCTOR).is_some());
    assert_eq!(golem_status(&world), status::NORMAL);
}

#[test]
fn a_golem_led_too_far_away_is_brought_back() {
    let (mut world, _db, _link) = chaos_world(status::NORMAL);
    dr_chaos::resolve_at_boot(&mut world);
    let _rx = player_near_doctor(&mut world);
    advance_ticks(&mut world, 48 * SECOND);
    let golem = find_spawned(&world, CHAOS_GOLEM).expect("the golem");

    crate::game_loop::npc::relocate_npc(&mut world, golem, 80_000, -110822, -3343, 0);
    advance_ticks(&mut world, 10 * SECOND);

    assert_eq!(pos_of(&world, golem), Some((96080, -110822, -3343)));
}

#[test]
fn the_doctor_returns_12_to_60_hours_after_the_golem_died() {
    let (mut world, _db, _link) = chaos_world(status::CRAZY);
    dr_chaos::resolve_at_boot(&mut world);
    let _rx = player_near_doctor(&mut world);
    let golem = find_spawned(&world, CHAOS_GOLEM).unwrap();

    crate::game_loop::npc::npc_do_die(&mut world, golem, PLAYER);

    assert_eq!(golem_status(&world), status::DEAD);
    let respawn_ms = world.grand_bosses[&CHAOS_GOLEM].respawn_time - commons::util::now_millis();
    let hours = respawn_ms as f64 / 3_600_000.0;
    assert!((11.9..=60.1).contains(&hours), "{hours} h");
    let has_reset_timer = |world: &World| {
        world
            .script_timers
            .keys()
            .any(|(_, name, ..)| name == "reset_drchaos")
    };
    assert!(has_reset_timer(&world));
}
