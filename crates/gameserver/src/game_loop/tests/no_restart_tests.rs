//! Logging out and in again in an area where players may not restart, such as the lair of
//! Antharas.

use super::*;
use crate::data::zone_data::{NoRestartParams, ZoneData, ZoneKind};
use crate::game_loop::space::no_restart;

const PLAYER: i32 = 5001;
const LAIR: (i32, i32) = (180_000, 115_000);
const SERVER_START_GRACE_TICKS: u64 = 18_000;
const RETURN_TIMEOUT_TICKS: u64 = 3_000;

fn player_in_lair(server_start_grace_seconds: u32) -> World {
    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.data.map_region =
        crate::data::map_region::MapRegionData::load_from(crate::data::DIST_GAME);
    let _out_rx = ingame_player(&mut world, 1, PLAYER, LAIR.0, LAIR.1, 0);
    world.data.zone_data.insert(crate::data::zone_data::Zone {
        id: 0,
        name: "lair".into(),
        kind: ZoneKind::NoRestart,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: LAIR.0 - 1000,
                x2: LAIR.0 + 1000,
                y1: LAIR.1 - 1000,
                y2: LAIR.1 + 1000,
            },
            min_z: -1000,
            max_z: 1000,
        },
        castle_id: 0,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
        no_restart: Some(NoRestartParams {
            server_start_grace_seconds,
            return_timeout_seconds: 300,
        }),
    });
    world
}

/// Whether the player is still in the lair after a login.
fn stays_after_login(world: &mut World) -> bool {
    no_restart::on_enter_world(world, PLAYER);
    let pos = crate::game_loop::space::position::position(world, PLAYER);
    (pos.x, pos.y) == LAIR
}

#[test]
fn a_player_may_come_back_to_the_lair_within_five_minutes() {
    let mut world = player_in_lair(1800);
    world.tick = 2 * SERVER_START_GRACE_TICKS;
    no_restart::remember_logout(&mut world, PLAYER);
    world.tick += RETURN_TIMEOUT_TICKS - 1;
    assert!(stays_after_login(&mut world));
}

#[test]
fn a_player_who_comes_back_later_wakes_up_in_town() {
    let mut world = player_in_lair(1800);
    world.tick = 2 * SERVER_START_GRACE_TICKS;
    no_restart::remember_logout(&mut world, PLAYER);
    world.tick += RETURN_TIMEOUT_TICKS;
    assert!(!stays_after_login(&mut world));
}

#[test]
fn a_player_may_come_back_once_after_a_server_start() {
    let mut world = player_in_lair(1800);
    world.tick = 10;
    assert!(stays_after_login(&mut world), "the first login");
    assert!(!stays_after_login(&mut world), "the second login");
}

#[test]
fn an_area_without_a_restart_time_always_sends_to_town() {
    let mut world = player_in_lair(0);
    world.tick = 10;
    no_restart::remember_logout(&mut world, PLAYER);
    assert!(!stays_after_login(&mut world));
}

#[test]
fn the_lair_of_antharas_has_the_times_of_acis() {
    let zones = ZoneData::load_from(crate::data::DIST_GAME);
    let rules: Vec<_> = zones
        .zones_at(180_000, 115_000, -7700)
        .filter_map(|zone| zone.no_restart)
        .collect();
    assert_eq!(
        rules,
        [NoRestartParams {
            server_start_grace_seconds: 1800,
            return_timeout_seconds: 300,
        }]
    );
}
