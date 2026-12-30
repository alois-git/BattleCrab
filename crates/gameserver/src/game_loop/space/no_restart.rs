//! Logging out in the lair of a grand boss and similar areas. A player who stays away too
//! long wakes up in town, so nobody can wait there for the boss while being offline.

use std::collections::{HashMap, HashSet};

use crate::data::zone_data::NoRestartParams;
use crate::game_loop::space::position::maybe_position;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// What the server remembers about players who log out in a `NoRestartZone`. A server start
/// clears it.
#[derive(Default)]
pub struct NoRestartLogins {
    /// Until when each player may come back to the place of their logout.
    return_deadline_ticks: HashMap<i32, u64>,
    /// The players who already came back once after the server start.
    returned_after_server_start: HashSet<i32>,
}

fn no_restart_rules_at_player(world: &World, player: i32) -> Vec<NoRestartParams> {
    let Some(pos) = maybe_position(world, player) else {
        return Vec::new();
    };
    world
        .data
        .zone_data
        .zones_at(pos.x, pos.y, pos.z)
        .filter_map(|zone| zone.no_restart)
        .collect()
}

pub(crate) fn remember_logout(world: &mut World, player: i32) {
    let shortest_timeout_seconds = no_restart_rules_at_player(world, player)
        .iter()
        .map(|rules| rules.return_timeout_seconds)
        .min();
    let logins = &mut world.no_restart_logins.return_deadline_ticks;
    match shortest_timeout_seconds {
        Some(seconds) => {
            logins.insert(player, world.tick + seconds_to_ticks(seconds));
        }
        None => {
            logins.remove(&player);
        }
    }
}

pub(crate) fn on_enter_world(world: &mut World, player: i32) {
    let rules = no_restart_rules_at_player(world, player);
    if !rules.is_empty() && !may_stay(world, player, &rules) {
        crate::game_loop::death::teleport_to_town(world, player, 0);
    }
}

fn may_stay(world: &mut World, player: i32, rules: &[NoRestartParams]) -> bool {
    let grace_seconds = rules
        .iter()
        .map(|rules| rules.server_start_grace_seconds)
        .min()
        .unwrap_or(0);
    if grace_seconds == 0 {
        return false;
    }
    let logins = &mut world.no_restart_logins;
    // The ticks count from the server start.
    if world.tick < seconds_to_ticks(grace_seconds)
        && logins.returned_after_server_start.insert(player)
    {
        return true;
    }
    logins
        .return_deadline_ticks
        .get(&player)
        .is_some_and(|&deadline| world.tick < deadline)
}

fn seconds_to_ticks(seconds: u32) -> u64 {
    ms_to_ticks(i64::from(seconds) * 1000)
}
