//! Falling damage: a player walks off a cliff, down some stairs, or is moved
//! down by something else than a walk.

use super::*;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::death;
use crate::game_loop::space::falling::falling_damage_tick;
use crate::game_loop::space::position;
use crate::geo::region::{REGION_CELLS_X, REGION_CELLS_Y};
use crate::geo::synthetic_region;
use crate::model::components::player::AdminFlags;
use crate::network::server_packets::sm_ids;

const CLIENT: u32 = 1;
const PLAYER: i32 = 4001;
const EDGE_CELL: i32 = 20;
const SAFE_FALL_HEIGHT: i32 = 256;

/// A player with 1000 HP who stands five cells before the edge. The ground after
/// the edge is `drop` lower, or goes down by `drop` in steps of 16 per cell.
fn cliff_world(drop: i32, is_stairs: bool) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _l) = combat_test_world();
    let mut template = world.data.player_templates.get(0).unwrap().clone();
    template.base_safe_fall_height = SAFE_FALL_HEIGHT;
    world.data.player_templates =
        crate::data::player_template::PlayerTemplateData::from_vec(vec![template]);
    let mut engine = crate::geo::GeoEngine::empty();
    engine.set_region(
        11,
        10,
        synthetic_region(move |x, _| {
            let cells_after_edge = (x - EDGE_CELL).max(0);
            let height = if is_stairs {
                (cells_after_edge * 16).min(drop)
            } else if cells_after_edge > 0 {
                drop
            } else {
                0
            };
            (-height as i16, crate::geo::NSWE_ALL)
        }),
    );
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    let (x, y) = cell(&world, EDGE_CELL - 5);
    let rx = ingame_caster(&mut world, CLIENT, PLAYER, x, y);
    let vitals = world.objects.get_component_mut::<Vitals>(&PLAYER).unwrap();
    vitals.max_hp = 1000;
    vitals.cur_hp = 1000.0;
    (world, rx)
}

fn cell(world: &World, cell_x: i32) -> (i32, i32) {
    (
        world.geo.get_world_x(11 * REGION_CELLS_X + cell_x),
        world.geo.get_world_y(10 * REGION_CELLS_Y + 50),
    )
}

fn run_ticks(world: &mut World, ticks: usize) {
    for _ in 0..ticks {
        world.tick += 1;
        visibility::movement_tick(world);
        falling_damage_tick(world);
    }
}

fn walk_over_the_edge(world: &mut World, cells: i32, bottom_z: i32) {
    let from = *world.objects.get_component::<Position>(&PLAYER).unwrap();
    let (x, y) = cell(world, EDGE_CELL + cells);
    handle_move_backward_to_location(
        world,
        CLIENT,
        &move_body((x, y, bottom_z), (from.x, from.y, from.z), 1),
    );
    run_ticks(world, 100);
    let pos = world.objects.get_component::<Position>(&PLAYER).unwrap();
    assert_eq!((pos.x, pos.y, pos.z), (x, y, bottom_z));
}

fn hp_lost(world: &World) -> f64 {
    1000.0 - hp_of(world, PLAYER)
}

#[test]
fn a_fall_costs_the_square_of_a_tenth_of_the_excess() {
    for (drop, expected_loss) in [(256, 0.0), (456, 400.0), (2000, 999.0)] {
        let (mut world, mut rx) = cliff_world(drop, false);
        drain(&mut rx);
        walk_over_the_edge(&mut world, 5, -drop);
        assert_eq!(hp_lost(&world), expected_loss, "after a fall of {drop}");
        assert_eq!(
            has_sm(
                &drain(&mut rx),
                sm_ids::YOU_RECEIVED_S1_DAMAGE_FROM_TAKING_A_HIGH_FALL
            ),
            expected_loss > 0.0
        );
    }
}

#[test]
fn stairs_and_slopes_do_not_hurt() {
    let (mut world, _rx) = cliff_world(1600, true);
    let speeds = world.objects.get_component_mut::<Speeds>(&PLAYER).unwrap();
    speeds.run_spd = 250.0;
    walk_over_the_edge(&mut world, 110, -1600);
    assert_eq!(hp_lost(&world), 0.0);
}

#[test]
fn acrobatics_makes_the_fall_less_high() {
    let (mut world, _rx) = cliff_world(456, false);
    set_add_modifier(&mut world, PLAYER, Stat::Fall, -100.0);
    walk_over_the_edge(&mut world, 5, -456);
    assert_eq!(hp_lost(&world), 100.0);
}

#[test]
fn a_fall_into_water_costs_a_tenth() {
    let (mut world, _rx) = cliff_world(456, false);
    let (x, y) = cell(&world, EDGE_CELL + 1);
    insert_zone(
        &mut world,
        ZoneKind::Water,
        x - 8,
        x + 400,
        y - 100,
        y + 100,
    );
    let (goal_x, goal_y) = cell(&world, EDGE_CELL + 5);
    let from = *world.objects.get_component::<Position>(&PLAYER).unwrap();
    handle_move_backward_to_location(
        &mut world,
        CLIENT,
        &move_body((goal_x, goal_y, -456), (from.x, from.y, from.z), 1),
    );
    run_ticks(&mut world, 100);
    assert_eq!(hp_lost(&world), 40.0);
}

#[test]
fn nobody_is_hurt_when_invulnerable_or_when_the_damage_is_switched_off() {
    let (mut world, _rx) = cliff_world(456, false);
    world.cfg.general.enable_falling_damage = false;
    walk_over_the_edge(&mut world, 5, -456);
    assert_eq!(hp_lost(&world), 0.0);

    let (mut world, _rx) = cliff_world(456, false);
    world.objects.add_components(
        &PLAYER,
        AdminFlags {
            invul: true,
            ..Default::default()
        },
    );
    walk_over_the_edge(&mut world, 5, -456);
    assert_eq!(hp_lost(&world), 0.0);
}

#[test]
fn only_a_walk_can_be_a_fall() {
    let (mut world, _rx) = cliff_world(1456, false);
    let (x, y) = cell(&world, EDGE_CELL + 5);
    let from = *world.objects.get_component::<Position>(&PLAYER).unwrap();

    position::slide_to(&mut world, PLAYER, (x, y, -1456));
    run_ticks(&mut world, 20);
    position::set_position(&mut world, PLAYER, (from.x, from.y, 0));
    death::teleport_player(&mut world, PLAYER, x, y, -1456);
    death::handle_appearing(&mut world, CLIENT);
    run_ticks(&mut world, 20);
    position::set_position(&mut world, PLAYER, (from.x, from.y, 0));
    crate::game_loop::space::position::handle_validate_position(
        &mut world,
        CLIENT,
        &validate_position_body(from.x, from.y, -1456, 0),
    );
    run_ticks(&mut world, 20);
    assert_eq!(hp_lost(&world), 0.0);
}

#[test]
fn a_long_server_pause_is_not_a_fall() {
    let (mut world, _rx) = cliff_world(1600, true);
    let (x, y) = cell(&world, EDGE_CELL + 110);
    let from = *world.objects.get_component::<Position>(&PLAYER).unwrap();
    handle_move_backward_to_location(
        &mut world,
        CLIENT,
        &move_body((x, y, -1600), (from.x, from.y, 0), 1),
    );
    world.tick += 100;
    run_ticks(&mut world, 100);
    assert_eq!(hp_lost(&world), 0.0);
}

#[test]
fn a_walker_follows_the_ground_instead_of_a_straight_line() {
    let (mut world, _rx) = cliff_world(1600, true);
    let (x, y) = cell(&world, EDGE_CELL - 5);
    add_test_npc(&mut world, NPC_OID, 40001, "Monster", 5, x, y, 0);
    let (goal_x, goal_y) = cell(&world, EDGE_CELL + 100);
    handle_move_backward_to_location(
        &mut world,
        CLIENT,
        &move_body((goal_x, goal_y, -1600), (x, y, 0), 1),
    );
    ai::move_npc_to(&mut world, NPC_OID, goal_x, goal_y, -1600);
    let mut followed_height_count = 0;
    for _ in 0..60 {
        world.tick += 1;
        visibility::movement_tick(&mut world);
        for oid in [PLAYER, NPC_OID] {
            let pos = *world.objects.get_component::<Position>(&oid).unwrap();
            assert_eq!(pos.z, world.geo.get_height(pos.x, pos.y, pos.z));
            followed_height_count += i32::from(pos.z < 0);
        }
    }
    assert!(followed_height_count > 0);
}

#[test]
fn each_class_has_its_own_safe_height() {
    let templates =
        crate::data::player_template::PlayerTemplateData::load_from(crate::data::DIST_GAME);
    let heights: Vec<i32> = [0, 18, 31, 44, 53]
        .iter()
        .map(|&class_id| templates.get(class_id).unwrap().base_safe_fall_height)
        .collect();
    assert!(
        heights.iter().all(|height| (180..=350).contains(height)),
        "{heights:?}"
    );
    assert!(
        heights.iter().any(|&height| height != heights[0]),
        "{heights:?}"
    );
}
