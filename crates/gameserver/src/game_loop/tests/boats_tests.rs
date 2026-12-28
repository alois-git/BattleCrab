//! CT_0 boats: `BoatManager` sailing the `BoatData.xml` routes station by
//! station, the fare collected on departure, and the passenger packets.

use super::*;
use crate::data::boat_data::{BoatAction, BoatData, BoatHolder, BoatStation};
use crate::game_loop::space::boats;
use crate::model::boat::{Boat, InVehicle};
use crate::model::components::space::Position;
use crate::network::server_packets::opcodes;

/// The message id of a boat `CreatureSay` (opcode, i32 objId=0, i32
/// chatType, i32 charId, i32 messageId), if `p` is one.
fn boat_say_id(p: &[u8]) -> Option<i32> {
    let int = |at: usize| i32::from_le_bytes([p[at], p[at + 1], p[at + 2], p[at + 3]]);
    (p.len() == 17
        && p[0] == opcodes::CREATURE_SAY
        && int(5) == crate::enums::ChatType::Boat.client_id()
        && int(9) == 801)
        .then(|| int(13))
}

fn announced(packets: &[Vec<u8>], message_id: i32) -> bool {
    packets.iter().any(|p| boat_say_id(p) == Some(message_id))
}

/// A plain station at `(x, 1000)` with test-scale speeds.
fn station(x: i32) -> BoatStation {
    BoatStation {
        x,
        y: 1000,
        z: -3600,
        move_speed: 200,
        rotation_speed: 800,
        ..Default::default()
    }
}

fn action(message_id: i32, wait: i32) -> BoatAction {
    BoatAction {
        sound: None,
        message_id,
        message_id2: 0,
        wait,
    }
}

/// A route over `stations`, its announcements heard around (1000, 1000), its
/// engine starting at once.
fn route(stations: Vec<BoatStation>) -> BoatHolder {
    BoatHolder {
        id: 99,
        name: "test_ship".into(),
        heading: 0,
        initial_delay: 0,
        broadcast_points: vec![(1000, 1000, -3600)],
        stations,
    }
}

/// Add `holder` to the loaded boat routes and spawn its boat.
fn spawn_route(world: &mut World, holder: BoatHolder) -> i32 {
    world.data.boats.boats.push(holder);
    let index = world.data.boats.boats.len() - 1;
    boats::spawn_boat(world, index)
}

fn boat(world: &World, oid: i32) -> Boat {
    *world.objects.get_component::<Boat>(&oid).unwrap()
}

fn xy(world: &World, oid: i32) -> (i32, i32) {
    let p = world.objects.get_component::<Position>(&oid).unwrap();
    (p.x, p.y)
}

/// "Boat Ticket: Talking Island to Gludin".
const BOAT_TICKET: i32 = 1074;

/// A dock at (1000, 1000) that charges [`BOAT_TICKET`] (ticketless riders go
/// ashore at (900, 900)), then a station 400 units east.
fn ticket_route() -> BoatHolder {
    route(vec![
        BoatStation {
            dock_id: 1,
            kick: Some((900, 900, -3600)),
            ticket: Some((BOAT_TICKET, 900, 900, -3600)),
            ..station(1000)
        },
        station(1400),
    ])
}

/// A route that never leaves its first station, for the boarding tests.
fn moored_route() -> BoatHolder {
    BoatHolder {
        initial_delay: 10_000_000,
        ..route(vec![station(1000), station(1400)])
    }
}

#[test]
fn spawn_boats_places_every_boat_data_route_at_its_first_station() {
    let (mut world, _tx, _db, _l) = test_world();
    world.data.boats = BoatData::load_from(crate::data::DIST_GAME);
    boats::spawn_boats(&mut world);

    assert_eq!(world.boats.len(), 5, "one boat per BoatData route");
    let talking = world.boats[0];
    let p = *world.objects.get_component::<Position>(&talking).unwrap();
    assert_eq!((p.x, p.y, p.z, p.heading), (-96622, 261660, -3610, 32768));
    let b = boat(&world, talking);
    assert_eq!((b.station, b.dock, b.moving), (0, 1, false));
}

#[test]
fn talking_island_ferry_announces_its_arrival_after_the_initial_delay() {
    let (mut world, _tx, _db, _l) = test_world();
    world.data.boats = BoatData::load_from(crate::data::DIST_GAME);
    let mut rx = ingame_player(&mut world, 1, 100, -96622, 261660, -3610);
    boats::spawn_boats(&mut world);
    drain(&mut rx);

    advance_ticks(&mut world, 1799);
    assert!(!announced(&drain(&mut rx), 979), "not before initialDelay");
    advance_ticks(&mut world, 1);
    let out = drain(&mut rx);
    assert!(
        announced(&out, 979) && announced(&out, 980),
        "messageId + messageId2"
    );
    assert!(
        out.iter().any(|p| p[0] == opcodes::PLAY_SOUND),
        "with the ship_arrival_departure horn"
    );
}

#[test]
fn station_actions_wait_then_depart_delay_then_departure() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let dock = BoatStation {
        depart_delay: 200,
        actions: vec![
            BoatAction {
                sound: Some("itemsound.ship_5min".into()),
                message_id2: 7002,
                ..action(7001, 300)
            },
            action(7003, 0),
            action(7004, 0),
        ],
        ..station(1000)
    };
    let oid = spawn_route(&mut world, route(vec![dock, station(1400)]));
    drain(&mut rx);

    advance_ticks(&mut world, 1);
    let out = drain(&mut rx);
    assert!(announced(&out, 7001) && announced(&out, 7002));
    assert!(out.iter().any(|p| p[0] == opcodes::PLAY_SOUND));
    assert!(!announced(&out, 7003), "the first action waits 300 ms");

    advance_ticks(&mut world, 3);
    let out = drain(&mut rx);
    assert!(
        announced(&out, 7003) && announced(&out, 7004),
        "actions without a wait run back to back"
    );
    assert!(
        !boat(&world, oid).moving,
        "the departure delay is still running"
    );

    advance_ticks(&mut world, 2);
    let out = drain(&mut rx);
    let b = boat(&world, oid);
    assert!(b.moving);
    assert_eq!(b.station, 1, "sailing to the next station");
    assert!(has_opcode(&out, opcodes::VEHICLE_START));
    assert!(has_opcode(&out, opcodes::VEHICLE_DEPARTURE));
}

#[test]
fn boat_stops_at_each_station_and_loops_its_route() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, route(vec![station(1000), station(1400)]));
    advance_ticks(&mut world, 1);
    drain(&mut rx);

    // 400 units at 200/s.
    advance_ticks(&mut world, 10);
    assert!(boat(&world, oid).moving);
    assert_eq!(xy(&world, oid), (1200, 1000), "half way after a second");
    advance_ticks(&mut world, 10);
    let out = drain(&mut rx);
    assert_eq!(xy(&world, oid), (1400, 1000));
    assert!(!boat(&world, oid).moving, "stopped at the station");
    assert!(has_opcode(&out, opcodes::VEHICLE_START));
    assert!(has_opcode(&out, opcodes::VEHICLE_INFO));

    advance_ticks(&mut world, 1);
    let b = boat(&world, oid);
    assert!(
        b.moving && b.station == 0,
        "the last station sails back to the first"
    );
    advance_ticks(&mut world, 20);
    assert_eq!(xy(&world, oid), (1000, 1000));
}

#[test]
fn boat_waits_for_a_busy_dock_and_shouts_once() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let holder = spawn_route(
        &mut world,
        BoatHolder {
            initial_delay: 10_000_000,
            ..route(vec![
                BoatStation {
                    dock_id: 5,
                    ..station(1000)
                },
                station(600),
            ])
        },
    );
    let waiting = spawn_route(
        &mut world,
        route(vec![
            BoatStation {
                busy_message_id: 1485,
                ..station(1800)
            },
            BoatStation {
                dock_id: 5,
                ..station(1000)
            },
        ]),
    );
    drain(&mut rx);

    advance_ticks(&mut world, 1);
    assert!(announced(&drain(&mut rx), 1485), "the busy message");
    assert!(!boat(&world, waiting).moving);
    advance_ticks(&mut world, 50);
    assert!(
        !announced(&drain(&mut rx), 1485),
        "shouted on the first try only"
    );
    assert!(!boat(&world, waiting).moving, "still waiting");

    world
        .objects
        .get_component_mut::<Boat>(&holder)
        .unwrap()
        .dock = 0;
    advance_ticks(&mut world, 50);
    let b = boat(&world, waiting);
    assert!(b.moving, "departs once the dock is free");
    assert_eq!(b.dock, 5, "and holds it");
}

#[test]
fn departure_takes_the_ticket_or_puts_the_rider_ashore() {
    let (mut world, _tx, _db, _l) = test_world();
    world.cfg.character.offset_on_teleport_enabled = false;
    let mut rx_payer = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let mut rx_stow = ingame_player(&mut world, 2, 200, 1000, 1000, -3600);
    give_item(&mut world, 100, 9_000_100, BOAT_TICKET, 1);
    let oid = spawn_route(&mut world, ticket_route());
    boats::get_on(&mut world, 100, oid, (0, 0, 0));
    boats::get_on(&mut world, 200, oid, (0, 0, 0));
    drain(&mut rx_payer);
    drain(&mut rx_stow);

    advance_ticks(&mut world, 1);
    assert!(boat(&world, oid).moving);

    let payer = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert!(payer.passenger, "the ticket holder rides on");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&100)
            .unwrap()
            .count_of(BOAT_TICKET),
        0
    );
    assert!(has_sm(
        &drain(&mut rx_payer),
        server_packets::sm_ids::S1_HAS_DISAPPEARED
    ));

    let out = drain(&mut rx_stow);
    assert!(has_sm(
        &out,
        server_packets::sm_ids::YOU_DO_NOT_POSSESS_THE_CORRECT_TICKET_TO_BOARD_THE_BOAT
    ));
    assert!(has_opcode(&out, opcodes::GET_OFF_VEHICLE));
    assert!(world.objects.get_component::<InVehicle>(&200).is_none());
    assert_eq!(
        xy(&world, 200),
        (900, 900),
        "put ashore at the ticket point"
    );
}

#[test]
fn passengers_sail_with_the_boat() {
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    give_item(&mut world, 100, 9_000_100, BOAT_TICKET, 1);
    let oid = spawn_route(&mut world, ticket_route());
    boats::get_on(&mut world, 100, oid, (10, -5, 0));

    advance_ticks(&mut world, 11);
    assert_eq!(xy(&world, 100), (1200, 1000), "carried mid leg");
    advance_ticks(&mut world, 10);
    assert_eq!(xy(&world, 100), xy(&world, oid));
    assert_eq!(xy(&world, 100), (1400, 1000));
}

#[test]
fn get_on_vehicle_boards_a_stopped_boat_in_range() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1100, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    drain(&mut rx);

    let mut body = vec![cop::REQUEST_GET_ON_VEHICLE];
    for v in [oid, 20, 30, 0] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    on_packet(&mut world, 1, body);

    let v = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert_eq!((v.boat_object_id, v.seat_x, v.seat_y), (oid, 20, 30));
    assert!(!v.passenger, "only a departure registers passengers");
    assert_eq!(xy(&world, 100), (1000, 1000), "stands where the boat is");
    assert!(has_opcode(&drain(&mut rx), opcodes::GET_ON_VEHICLE));
    assert!(crate::game_loop::space::zones::has_zone_flag(
        &world,
        100,
        crate::data::zone_data::ZoneKind::Peace
    ));
}

#[test]
fn get_on_vehicle_refuses_a_far_or_sailing_boat() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 3000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    drain(&mut rx);

    boats::get_on(&mut world, 100, oid, (0, 0, 0));
    assert!(world.objects.get_component::<InVehicle>(&100).is_none());
    assert!(has_opcode(&drain(&mut rx), opcodes::ACTION_FAIL));

    let sailing = spawn_route(&mut world, route(vec![station(3000), station(9000)]));
    advance_ticks(&mut world, 1);
    drain(&mut rx);
    boats::get_on(&mut world, 100, sailing, (0, 0, 0));
    assert!(world.objects.get_component::<InVehicle>(&100).is_none());
    assert!(has_opcode(&drain(&mut rx), opcodes::ACTION_FAIL));
}

/// A forged deck move must not put a player on a boat they could not board:
/// it would grant the peace zone, then a free ride through `get_on`.
#[test]
fn a_deck_move_only_boards_a_stopped_boat_in_range() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 3000, 1000, -3600);
    let moored = spawn_route(&mut world, moored_route());
    let sailing = spawn_route(&mut world, route(vec![station(3000), station(9000)]));
    advance_ticks(&mut world, 1);
    drain(&mut rx);
    for refused in [moored, sailing] {
        boats::move_in_vehicle(&mut world, 100, refused, (50, 0, 0), (0, 0, 0));
        assert!(world.objects.get_component::<InVehicle>(&100).is_none());
        assert!(has_opcode(&drain(&mut rx), opcodes::ACTION_FAIL));
    }
    assert_eq!(xy(&world, 100), (3000, 1000));

    let _rx = ingame_player(&mut world, 2, 200, 1100, 1000, -3600);
    boats::move_in_vehicle(&mut world, 200, moored, (50, 0, 0), (0, 0, 0));
    let aboard = |world: &World| {
        world
            .objects
            .get_component::<InVehicle>(&200)
            .map(|v| v.boat_object_id)
    };
    assert_eq!(aboard(&world), Some(moored), "beside a stopped boat");
    boats::move_in_vehicle(&mut world, 200, sailing, (50, 0, 0), (0, 0, 0));
    assert_eq!(aboard(&world), Some(moored), "no hopping to another boat");
}

#[test]
fn get_off_vehicle_lands_the_player_while_the_boat_is_stopped() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (5, 5, 0));
    drain(&mut rx);

    let mut body = vec![cop::REQUEST_GET_OFF_VEHICLE];
    for v in [oid, 1050, 1000, -3600] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    on_packet(&mut world, 1, body);

    assert!(world.objects.get_component::<InVehicle>(&100).is_none());
    assert_eq!(xy(&world, 100), (1050, 1000));
    let out = drain(&mut rx);
    assert!(has_opcode(&out, opcodes::STOP_MOVE_IN_VEHICLE));
    assert!(has_opcode(&out, opcodes::GET_OFF_VEHICLE));
}

#[test]
fn get_off_vehicle_is_refused_while_sailing() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    give_item(&mut world, 100, 9_000_100, BOAT_TICKET, 1);
    let oid = spawn_route(&mut world, ticket_route());
    boats::get_on(&mut world, 100, oid, (0, 0, 0));
    advance_ticks(&mut world, 1);
    drain(&mut rx);

    boats::get_off(&mut world, 100, oid, (1000, 1000, -3600));
    assert!(world.objects.get_component::<InVehicle>(&100).is_some());
    assert!(has_opcode(&drain(&mut rx), opcodes::ACTION_FAIL));
}

#[test]
fn walking_on_deck_moves_the_deck_position_only() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (0, 0, 0));
    drain(&mut rx);

    let mut body = vec![cop::REQUEST_MOVE_TO_LOCATION_IN_VEHICLE];
    for v in [oid, 50, -20, 0, 0, 0, 0] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    on_packet(&mut world, 1, body);

    let v = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert_eq!((v.seat_x, v.seat_y), (50, -20));
    assert_eq!(xy(&world, 100), (1000, 1000), "still where the boat is");
    assert!(has_opcode(
        &drain(&mut rx),
        opcodes::MOVE_TO_LOCATION_IN_VEHICLE
    ));

    boats::move_in_vehicle(&mut world, 100, oid, (60, 60, 0), (60, 60, 0));
    let out = drain(&mut rx);
    assert!(has_opcode(&out, opcodes::STOP_MOVE_IN_VEHICLE));
    assert!(!has_opcode(&out, opcodes::MOVE_TO_LOCATION_IN_VEHICLE));
    let v = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert_eq!(
        (v.seat_x, v.seat_y),
        (50, -20),
        "a stop keeps the deck spot"
    );
}

#[test]
fn a_stop_on_deck_updates_the_deck_position_and_heading() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (0, 0, 0));
    drain(&mut rx);

    let mut body = vec![cop::CANNOT_MOVE_ANYMORE_IN_VEHICLE];
    for v in [oid, 40, -15, 0, 12345] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    on_packet(&mut world, 1, body);

    let v = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert_eq!((v.seat_x, v.seat_y, v.seat_z), (40, -15, 0));
    assert_eq!(
        world
            .objects
            .get_component::<Position>(&100)
            .unwrap()
            .heading,
        12345
    );
    assert!(has_opcode(&drain(&mut rx), opcodes::STOP_MOVE_IN_VEHICLE));
}

#[test]
fn a_stop_on_deck_for_the_wrong_boat_is_ignored() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (7, 7, 0));
    drain(&mut rx);

    let mut body = vec![cop::CANNOT_MOVE_ANYMORE_IN_VEHICLE];
    for v in [oid + 999, 40, -15, 0, 12345] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    on_packet(&mut world, 1, body);

    let v = *world.objects.get_component::<InVehicle>(&100).unwrap();
    assert_eq!((v.seat_x, v.seat_y), (7, 7));
    assert!(drain(&mut rx).is_empty());
}

#[test]
fn a_rider_is_described_with_the_boat_and_deck_position() {
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (12, 34, 0));

    let state = crate::game_loop::character::player_info::char_info_state(&world, 100);
    assert_eq!(state.vehicle, Some((oid, (12, 34, 0))));
}

#[test]
fn a_player_entering_the_world_near_a_boat_is_shown_it() {
    let (mut world, _tx, _db, _l) = test_world();
    let oid = spawn_route(&mut world, moored_route());
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    drain(&mut rx);

    crate::game_loop::space::visibility::on_enter_world(&world, 1, 100);
    let out = drain(&mut rx);
    assert!(
        out.iter()
            .any(|p| p[0] == opcodes::VEHICLE_INFO && p[1..5] == oid.to_le_bytes())
    );
}

/// CT_0 `isInBoat()` gates: a passenger cannot attack (SM 1129) and cannot
/// duel (SM 2027).
#[test]
fn a_rider_can_neither_attack_nor_duel() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, -3600);
    let _other = ingame_player(&mut world, 2, 101, 1010, 1000, -3600);
    let oid = spawn_route(&mut world, moored_route());
    boats::get_on(&mut world, 100, oid, (12, 34, 0));
    drain(&mut rx);

    handle_attack_request(&mut world, 1, &attack_request_body(101));
    let out = drain(&mut rx);
    assert!(out.iter().any(|p| sysmsg_id(p)
        == Some(server_packets::sm_ids::THIS_IS_NOT_ALLOWED_WHILE_RIDING_A_FERRY_OR_BOAT)));
    assert!(!world.objects.has_component::<Intent>(&100));

    assert_eq!(
        crate::game_loop::combat::duel::can_duel(&world, 100),
        Err(server_packets::sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_RIDING_A_BOAT_WYVERN_OR_STRIDER)
    );
}
