//! What a walk may not do: go through a closed door or a wall, take the client's
//! word for where it is, or pull a pet away from its order.

use super::*;
use crate::data::door_data::DoorOpenMethod;
use crate::game_loop::combat::death;
use crate::game_loop::servitor::{
    servitor_attack, servitor_follow_tick, servitor_of, summon_can_attack, summon_servitor,
    summon_stop, summon_toggle_follow,
};
use crate::game_loop::skills::cast::use_magic;
use crate::game_loop::space::position::{
    self, handle_cannot_move_anymore, handle_validate_position,
};
use crate::geo::worker::PathEvent;
use crate::model::components::space::PathWait;
use crate::model::components::summons::ServitorOf;
use crate::model::door::spawn_door_for_test;
use crate::network::server_packets::{opcodes, sm_ids};

const CLIENT: u32 = 1;
const WALKER: i32 = 3001;
const DOOR_ID: i32 = 9001;
const MOB_ID: i32 = 40001;
const PANTHER: i32 = 14799;

/// The fence stands at column 10 of this region, and nothing goes round it.
fn fence_world() -> (World, std::sync::mpsc::Receiver<PathRequest>) {
    let (mut world, _db, _l) = combat_test_world();
    let mut engine = crate::geo::GeoEngine::empty();
    engine.set_region(
        11,
        10,
        crate::geo::synthetic_region(crate::geo::fence_column),
    );
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    let (tx, rx) = std::sync::mpsc::channel();
    world.path = tx;
    (world, rx)
}

fn cell(world: &World, cell_x: i32, cell_y: i32) -> (i32, i32, i32) {
    use crate::geo::region::{REGION_CELLS_X, REGION_CELLS_Y};
    (
        world.geo.get_world_x(11 * REGION_CELLS_X + cell_x),
        world.geo.get_world_y(10 * REGION_CELLS_Y + cell_y),
        0,
    )
}

/// A world without geodata whose door crosses the x axis at 100, between z -100
/// and z 100.
fn door_world() -> World {
    let (mut world, _db, _l) = combat_test_world();
    world.path_finding = 1;
    spawn_door_for_test(&mut world, test_door(DOOR_ID, DoorOpenMethod::None));
    world
}

fn place(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world.objects.get_component::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z)
}

fn is_walking(world: &World, oid: i32) -> bool {
    world.objects.has_component::<Movement>(&oid)
}

fn walk_to(world: &mut World, to: (i32, i32, i32), movement_mode: i32) {
    let from = place(world, WALKER);
    handle_move_backward_to_location(world, CLIENT, &move_body(to, from, movement_mode));
}

fn count(packets: &[Vec<u8>], opcode: u8) -> usize {
    packets.iter().filter(|packet| packet[0] == opcode).count()
}

fn answer(world: &mut World, request: &PathRequest, path: Option<Vec<(i32, i32, i32)>>) {
    handle_path_result(
        world,
        PathEvent {
            seq: request.seq,
            client_id: request.client_id,
            object_id: request.object_id,
            to: request.to,
            path,
        },
    );
}

// Doors.

#[test]
fn a_door_that_closes_stops_whoever_walks_through() {
    let mut world = door_world();
    world.geo.doors.set_open(DOOR_ID, true);
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 0, 20, 0);
    walk_to(&mut world, (1000, 0, 0), 1);
    ai::move_npc_to(&mut world, NPC_OID, 1000, 20, 0);
    advance_world(&mut world, 3);
    world.geo.doors.set_open(DOOR_ID, false);
    drain(&mut rx);
    for _ in 0..20 {
        world.tick += 1;
        visibility::movement_tick(&mut world);
    }
    let packets = drain(&mut rx);
    for oid in [WALKER, NPC_OID] {
        let (x, ..) = place(&world, oid);
        assert!((50..=98).contains(&x), "{oid} stopped at x {x}");
        assert!(!is_walking(&world, oid));
        assert!(packets.iter().any(|p| is_for(p, opcodes::STOP_MOVE, oid)));
    }
}

#[test]
fn a_wyvern_flies_over_a_closed_door() {
    let mut world = door_world();
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&WALKER)
        .unwrap()
        .mount_type = 2;
    walk_to(&mut world, (300, 0, 0), 1);
    advance_world(&mut world, 60);
    assert_eq!(place(&world, WALKER).0, 300);
}

/// Many doors in the data start a little above the ground.
#[test]
fn a_door_above_the_feet_still_blocks_a_walk() {
    let mut world = door_world();
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    position::set_position(&mut world, WALKER, (0, 0, -150));
    walk_to(&mut world, (300, 0, -150), 1);
    advance_world(&mut world, 60);
    assert!(place(&world, WALKER).0 <= 98);
}

#[test]
fn a_servitor_can_be_sent_against_a_closed_door_it_sees() {
    let (mut world, _paths) = fence_world();
    register_npc(&mut world, PANTHER, "Servitor", 20);
    let (x, y, _) = cell(&world, 5, 5);
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, x, y);
    let summon = summon_servitor(&mut world, WALKER, PANTHER, 283, 0, 0, 0).unwrap();
    position::set_position(&mut world, summon, (x, y, 0));

    let door_at = |world: &mut World, door_id: i32, cell_x: i32| {
        let (door_x, door_y, _) = cell(world, cell_x, 5);
        let mut door = test_door(door_id, DoorOpenMethod::None);
        door.node_x = [door_x - 8, door_x + 8, door_x + 8, door_x - 8];
        door.node_y = [door_y - 50, door_y - 50, door_y + 50, door_y + 50];
        // The position of a real door is its hinge, which can be behind its outline.
        (door.x, door.y, door.z, door.node_z) = (door_x + 10, door_y, 0, -20);
        spawn_door_for_test(world, door)
    };
    let seen = door_at(&mut world, 1, 8);
    assert!(summon_can_attack(
        &mut world,
        CLIENT,
        WALKER,
        summon,
        Some(seen),
        true
    ));

    let mut engine = crate::geo::GeoEngine::empty();
    engine.set_region(
        11,
        10,
        crate::geo::synthetic_region(crate::geo::wall_column),
    );
    world.geo = Arc::new(engine);
    let hidden = door_at(&mut world, 2, 20);
    assert!(!summon_can_attack(
        &mut world,
        CLIENT,
        WALKER,
        summon,
        Some(hidden),
        true
    ));
}

/// The ground at the hinge of this gate is 400 units lower than the gate.
#[test]
fn the_main_gate_of_goddard_is_seen_from_both_sides() {
    let geodata = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../dist/game/data/geodata"
    ));
    let geo = crate::geo::GeoEngine::load(geodata);
    let (gate_x, gate_y) = (77646, -149632);
    if !geo.has_geo(gate_x, gate_y) {
        eprintln!("dist geodata not present; skipping");
        return;
    }
    let doors = crate::data::door_data::DoorData::load_from(crate::data::DIST_GAME);
    let gate = doors.get(22130001).unwrap();
    for y in [gate_y - 150, gate_y + 150] {
        let z = geo.get_height(gate_x, y, gate.node_z);
        let ct0_bottom_z = geo.get_height(gate.x, gate.y, gate.node_z) - 1;
        let ct0_z = ct0_bottom_z + gate.height / 4;
        assert!(!geo.is_terrain_transparent(gate_x, y, z, gate_x, gate_y, ct0_z));
        assert!(
            crate::game_loop::space::sight::can_see_door(&geo, (gate_x, y, z), gate),
            "from y {y}"
        );
    }
}

// Clicks behind an obstacle.

#[test]
fn without_a_path_a_walk_goes_up_to_the_wall() {
    let (mut world, paths) = fence_world();
    let start = cell(&world, 5, 5);
    let behind_fence = cell(&world, 25, 5);
    let in_front_of_fence = cell(&world, 9, 5);
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, start.0, start.1);
    add_test_npc(
        &mut world, NPC_OID, MOB_ID, "Monster", 5, start.0, start.1, 0,
    );
    walk_to(&mut world, behind_fence, 1);
    ai::move_npc_to(&mut world, NPC_OID, behind_fence.0, behind_fence.1, 0);
    let asked = requests(&paths);
    assert_eq!(asked.len(), 2);
    for request in &asked {
        answer(&mut world, request, None);
        let walk = &world
            .objects
            .get_component::<Movement>(&request.object_id)
            .expect("walks as close as it can")
            .0;
        assert_eq!((walk.dest_x, walk.dest_y, walk.dest_z), in_front_of_fence);
    }

    advance_world(&mut world, 30);
    assert_eq!(place(&world, WALKER), in_front_of_fence);
    walk_to(&mut world, behind_fence, 1);
    drain(&mut rx);
    answer(&mut world, &requests(&paths)[0], None);
    assert!(!is_walking(&world, WALKER));
    assert_eq!(count(&drain(&mut rx), opcodes::ACTION_FAIL), 1);
}

#[test]
fn a_path_that_ends_early_does_not_lead_on_through_the_wall() {
    let (mut world, paths) = fence_world();
    let start = cell(&world, 5, 5);
    let behind_fence = cell(&world, 25, 5);
    let closest = cell(&world, 9, 5);
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, start.0, start.1);
    walk_to(&mut world, behind_fence, 1);
    let bend = cell(&world, 7, 9);
    answer(&mut world, &requests(&paths)[0], Some(vec![bend, closest]));
    advance_world(&mut world, 60);
    assert_eq!(place(&world, WALKER), closest);
}

#[test]
fn a_far_click_stops_at_the_wall_too() {
    let (mut world, paths) = fence_world();
    let start = cell(&world, 5, 5);
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, start.0, start.1);
    walk_to(&mut world, (start.0 + 5000, start.1, 0), 1);
    assert!(requests(&paths).is_empty(), "too far for a path search");
    advance_world(&mut world, 60);
    assert_eq!(place(&world, WALKER), cell(&world, 9, 5));
}

#[test]
fn the_arrow_keys_stop_at_the_wall_without_a_path_search() {
    let (mut world, paths) = fence_world();
    world.cfg.character.keyboard_movement = true;
    let start = cell(&world, 5, 5);
    let behind_fence = cell(&world, 25, 5);
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, start.0, start.1);
    walk_to(&mut world, behind_fence, 0);
    assert!(requests(&paths).is_empty());
    advance_world(&mut world, 30);
    assert_eq!(place(&world, WALKER), cell(&world, 9, 5));
}

#[test]
fn a_click_on_the_own_position_ends_the_walk() {
    let mut world = door_world();
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    walk_to(&mut world, (0, 1000, 0), 1);
    advance_world(&mut world, 5);
    drain(&mut rx);
    let here = place(&world, WALKER);
    walk_to(&mut world, here, 1);
    assert!(!is_walking(&world, WALKER));
    let packets = drain(&mut rx);
    assert!(count(&packets, opcodes::STOP_MOVE) >= 1);
    assert_eq!(count(&packets, opcodes::ACTION_FAIL), 1);
    advance_world(&mut world, 10);
    assert_eq!(place(&world, WALKER), here);
}

#[test]
fn a_rooted_player_does_not_start_the_walk_it_had_queued() {
    let (mut world, _paths) = fence_world();
    let start = cell(&world, 5, 5);
    let (x, y, z) = cell(&world, 25, 5);
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, start.0, start.1);
    give_flag_buff(&mut world, WALKER, 9700, model::skill::effect_flag::ROOTED);
    world.objects.add_components(
        &WALKER,
        model::components::combat::QueuedAction::Move { x, y, z },
    );
    combat::run_queued_action(&mut world, WALKER);
    assert!(!world.objects.has_component::<PathWait>(&WALKER));
    assert!(!is_walking(&world, WALKER));
}

// ---------------------------------------------------------------------------
// The position that the client reports (M8)
// ---------------------------------------------------------------------------

fn report_blocked_at(world: &mut World, (x, y, z): (i32, i32, i32)) {
    let mut w = PacketWriter::new();
    for value in [x, y, z, 0] {
        w.write_i32(value);
    }
    handle_cannot_move_anymore(world, CLIENT, &w.into_bytes());
}

#[test]
fn a_blocked_client_stops_near_the_server_position_only() {
    for (reported_x_offset, is_accepted) in [(60, true), (101, false), (5000, false)] {
        let mut world = door_world();
        let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
        walk_to(&mut world, (0, 1000, 0), 1);
        advance_world(&mut world, 5);
        let (x, y, z) = place(&world, WALKER);
        drain(&mut rx);
        report_blocked_at(&mut world, (x + reported_x_offset, y, z));
        let expected_x = if is_accepted {
            x + reported_x_offset
        } else {
            x
        };
        assert_eq!(place(&world, WALKER), (expected_x, y, z));
        assert!(!is_walking(&world, WALKER));
        let packets = drain(&mut rx);
        let stop = packets
            .iter()
            .find(|p| is_for(p, opcodes::STOP_MOVE, WALKER))
            .expect("StopMove");
        assert_eq!(stop[5..9], expected_x.to_le_bytes());
    }
}

#[test]
fn a_blocked_client_cannot_step_through_a_door_or_move_while_standing() {
    let mut world = door_world();
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 60, 0);
    drain(&mut rx);
    report_blocked_at(&mut world, (90, 0, 0));
    assert_eq!(place(&world, WALKER), (60, 0, 0), "was not walking");
    let packets = drain(&mut rx);
    assert_eq!(count(&packets, opcodes::ACTION_FAIL), 1);
    assert_eq!(count(&packets, opcodes::STOP_MOVE), 0);

    walk_to(&mut world, (60, 500, 0), 1);
    report_blocked_at(&mut world, (140, 0, 0));
    assert_eq!(place(&world, WALKER), (60, 0, 0), "a door is in between");
}

#[test]
fn the_server_never_follows_a_client_on_foot() {
    let (mut world, _paths) = fence_world();
    let (x, y, z) = cell(&world, 100, 100);
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, x, y);
    zones::revalidate_zone(&mut world, WALKER, true);
    drain(&mut rx);
    let mut report = |world: &mut World, x_offset: i32, z_offset: i32| {
        handle_validate_position(
            world,
            CLIENT,
            &validate_position_body(x + x_offset, y, z + z_offset, 0),
        );
        assert_eq!(place(world, WALKER).0, x);
        drain(&mut rx)
    };
    assert!(report(&mut world, 499, 0).is_empty());
    assert!(report(&mut world, 0, 300).is_empty(), "stairs");
    let packets = report(&mut world, 501, 0);
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0][0], opcodes::VALIDATE_LOCATION);
    assert!(report(&mut world, 10, 0).is_empty(), "no correction loop");

    let packets = report(&mut world, 1100, 0);
    assert_eq!(count(&packets, opcodes::TELEPORT_TO_LOCATION), 1);
    assert!(report(&mut world, 1100, 0).is_empty(), "still loading");
    death::handle_appearing(&mut world, CLIENT);
    let packets = report(&mut world, 0, 0);
    assert_eq!(count(&packets, opcodes::VALIDATE_LOCATION), 0);
    assert_eq!(count(&packets, opcodes::TELEPORT_TO_LOCATION), 0);
}

#[test]
fn a_late_report_after_a_slide_is_ignored_once() {
    let mut world = door_world();
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    zones::revalidate_zone(&mut world, WALKER, true);
    position::slide_to(&mut world, WALKER, (0, 2000, 0));
    drain(&mut rx);
    handle_validate_position(&mut world, CLIENT, &validate_position_body(0, 0, 0, 0));
    assert_eq!(count(&drain(&mut rx), opcodes::TELEPORT_TO_LOCATION), 0);
    assert_eq!(place(&world, WALKER), (0, 2000, 0));
}

// ---------------------------------------------------------------------------
// Pets and servitors (M5, M7, M9)
// ---------------------------------------------------------------------------

fn servitor_world() -> (World, UnboundedReceiver<bytes::Bytes>, i32) {
    let (mut world, _db, _l) = combat_test_world();
    let mut template = crate::data::npc_data::default_template(PANTHER);
    template.type_name = "Servitor".into();
    template.collision_radius = 10.0;
    template.can_move = true;
    world.data.npc_data.insert_for_test(template);
    let mut foe_template = crate::data::npc_data::default_template(MOB_ID);
    foe_template.type_name = "Monster".into();
    world.data.npc_data.insert_for_test(foe_template);
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    let summon = summon_servitor(&mut world, WALKER, PANTHER, 283, 0, 0, 0).unwrap();
    position::set_position(&mut world, summon, (0, 0, 0));
    drain(&mut rx);
    (world, rx, summon)
}

fn is_following(world: &World, summon: i32) -> bool {
    world
        .objects
        .get_component::<ServitorOf>(&summon)
        .unwrap()
        .following
}

#[test]
fn a_servitor_returns_to_its_owner_after_the_fight_unless_told_to_hold() {
    for is_told_to_hold in [false, true] {
        let (mut world, _rx, summon) = servitor_world();
        if is_told_to_hold {
            summon_toggle_follow(&mut world, summon);
        }
        let foe = NPC_OID + 10;
        add_test_npc(&mut world, foe, MOB_ID, "Monster", 1, 600, 0, 0);
        assert!(servitor_attack(&mut world, WALKER, foe));
        advance_world(&mut world, 60);
        assert!(place(&world, summon).0 > 100, "it went to the target");

        world
            .objects
            .get_component_mut::<Vitals>(&foe)
            .unwrap()
            .dead = true;
        advance_world(&mut world, 200);
        assert_eq!(is_following(&world, summon), !is_told_to_hold);
        let has_returned = place(&world, summon).0 < 200;
        assert_eq!(has_returned, !is_told_to_hold);
    }
}

#[test]
fn stop_and_hold_are_shown_to_the_clients() {
    for is_stop in [false, true] {
        let (mut world, mut rx, summon) = servitor_world();
        assert_eq!(servitor_of(&world, WALKER), Some(summon));
        ai::move_npc_to(&mut world, summon, 1000, 0, 0);
        advance_world(&mut world, 3);
        drain(&mut rx);
        if is_stop {
            summon_stop(&mut world, summon);
        } else {
            summon_toggle_follow(&mut world, summon);
        }
        let packets = drain(&mut rx);
        assert!(
            packets
                .iter()
                .any(|p| is_for(p, opcodes::STOP_MOVE, summon))
        );
        assert!(!is_walking(&world, summon));
    }
}

#[test]
fn a_following_servitor_stops_next_to_its_owner_and_stays() {
    let (mut world, _rx, summon) = servitor_world();
    position::set_position(&mut world, WALKER, (600, 0, 0));
    for _ in 0..20 {
        servitor_follow_tick(&mut world, summon);
        for _ in 0..10 {
            world.tick += 1;
            visibility::movement_tick(&mut world);
        }
    }
    let owner_radius = world
        .objects
        .get_component::<model::components::space::Collision>(&WALKER)
        .unwrap()
        .radius;
    let distance = (600 - place(&world, summon).0) as f64;
    let wanted = 100.0 + 10.0 + owner_radius;
    assert!(
        (distance - wanted).abs() <= 6.0,
        "{distance} instead of {wanted}"
    );
    servitor_follow_tick(&mut world, summon);
    assert!(!is_walking(&world, summon));
}

// Targets behind a wall.

#[test]
fn a_skill_is_cancelled_when_the_target_goes_behind_a_door() {
    let mut world = door_world();
    world.geo.doors.set_open(DOOR_ID, true);
    let mut rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    spawn_targeted_monster(&mut world, &mut rx, NPC_OID, 200);
    use_magic(&mut world, CLIENT, WALKER, 1177, false, false);
    assert!(world.objects.has_component::<Casting>(&WALKER));
    world.geo.doors.set_open(DOOR_ID, false);
    drain(&mut rx);
    let hp_before = nvit(&world, NPC_OID).cur_hp;
    advance_ticks(&mut world, 60);
    let packets = drain(&mut rx);
    assert!(has_sm(&packets, sm_ids::CANNOT_SEE_TARGET));
    assert_eq!(count(&packets, opcodes::MAGIC_SKILL_CANCELD), 1);
    assert_eq!(count(&packets, opcodes::MAGIC_SKILL_LAUNCHED), 0);
    assert!(!world.objects.has_component::<Casting>(&WALKER));
    assert_eq!(nvit(&world, NPC_OID).cur_hp, hp_before);
}

#[test]
fn a_scattered_teleport_does_not_land_behind_the_wall() {
    let (mut world, _paths) = fence_world();
    let _rx = ingame_caster(&mut world, CLIENT, WALKER, 0, 0);
    let (x, y, _) = cell(&world, 8, 50);
    let (fence_x, ..) = cell(&world, 10, 50);
    world.cfg.character.max_offset_on_teleport = 50;
    world.cfg.character.offset_on_teleport_enabled = true;
    world.force_roll(100);
    world.force_roll(50);
    death::teleport_player_scattered(&mut world, WALKER, x, y, 0);
    assert!(place(&world, WALKER).0 < fence_x, "landed behind the fence");

    world.force_roll(100);
    world.force_roll(100);
    world.geo = Arc::new(crate::geo::GeoEngine::empty());
    death::teleport_player_scattered(&mut world, WALKER, x, y, 0);
    let (landed_x, landed_y, _) = place(&world, WALKER);
    assert_eq!((landed_x, landed_y), (x, y), "the walls are unknown there");
}

/// The monster stands on a plateau. The player below runs up to its foot, and the clients
/// must not hear of the height of the plateau: they would show the player up there.
#[test]
fn a_chase_stopped_by_a_rock_stays_on_the_ground() {
    let (mut world, _db, _l) = combat_test_world();
    let mut engine = crate::geo::GeoEngine::empty();
    engine.set_region(
        11,
        10,
        crate::geo::synthetic_region(|x, y| {
            if x > 10 {
                (200, crate::geo::NSWE_ALL)
            } else {
                crate::geo::wall_column(x, y)
            }
        }),
    );
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    let (x, y, _) = cell(&world, 1, 5);
    let (monster_x, monster_y, _) = cell(&world, 40, 5);
    let mut rx = ingame_player(&mut world, CLIENT, WALKER, x, y, 0);
    add_test_npc(
        &mut world, MOB_ID, MOB_ID, "Monster", 20, monster_x, monster_y, 200,
    );
    drain(&mut rx);

    crate::game_loop::combat::start_attack_intent(&mut world, CLIENT, WALKER, MOB_ID);

    let walk = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION)
        .expect("the player runs to the rock");
    let coordinate = |at: usize| i32::from_le_bytes(walk[at..at + 4].try_into().unwrap());
    let (foot_x, _, _) = cell(&world, 9, 5);
    assert_eq!((coordinate(5), coordinate(13)), (foot_x, 0));
    advance_world(&mut world, 20);
    assert_eq!(maybe_position(&world, WALKER).unwrap().z, 0);
}
