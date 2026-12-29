//! NPCs and events of the world that run on a timer, even when no player is online. One of
//! them is Toma, who moves to another place every 30 minutes. The Merchants of Mammon are
//! here too.

use crate::game_loop::npc::despawn_npc_by_oid;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::space::position::pos_of;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::session::ClientSession;
use crate::world::World;

pub(crate) const TOMA: i32 = 30556;

/// The three places that Toma moves between.
const TOMA_LOCS: [(i32, i32, i32, i32); 3] = [
    (151680, -174891, -1782, 0),
    (154153, -220105, -3402, 0),
    (178834, -184336, -355, 41400),
];

/// 30 minutes.
const TOMA_RELOCATE_TICKS: u64 = 30 * 60 * 10;

/// Toma is not in the spawn data, so he is spawned here when the server starts.
pub(crate) fn spawn_at_boot(world: &mut World) {
    relocate_toma(world);
    let night = crate::game_loop::upkeep::game_time::is_night_at(commons::util::now_millis());
    // Places the monsters of the day or of the night.
    super::spawn_scripts::activate_at_boot(world);
    world.scheduler.schedule(
        world.tick + DAY_NIGHT_CHECK_TICKS,
        ScheduledTask::DayNightCheck { was_night: night },
    );
    world
        .scheduler
        .schedule(world.tick + FOG_REFRESH_TICKS, ScheduledTask::FogRefresh);
}

/// Forge of the Gods: how often the kill counter goes back to 0, 15 seconds.
const FOG_REFRESH_TICKS: u64 = 150;

pub(crate) fn handle_fog_refresh(world: &mut World) {
    world.fog_kill_count = 0;
    world
        .scheduler
        .schedule(world.tick + FOG_REFRESH_TICKS, ScheduledTask::FogRefresh);
}

/// Moves Toma to another place and plans the next move.
pub(crate) fn relocate_toma(world: &mut World) {
    if let Some(oid) = find_toma(world) {
        despawn_npc_by_oid(world, oid);
    }
    let (x, y, z, heading) = TOMA_LOCS[world.roll(3) as usize];
    crate::game_loop::npc::spawn_npc_at(world, TOMA, x, y, z, heading);
    world.scheduler.schedule(
        world.tick + TOMA_RELOCATE_TICKS,
        ScheduledTask::TomaRelocate,
    );
}

pub(crate) fn find_toma(world: &mut World) -> Option<i32> {
    find_by_npc_id(world, TOMA)
}

pub fn find_by_npc_id(world: &mut World, npc_id: i32) -> Option<i32> {
    let mut found = None;
    world.objects.for_each_mut::<(
        &crate::model::npc::Npc,
        &crate::model::components::space::Position,
    )>(|(n, _)| {
        if n.npc_id == npc_id {
            found = Some(n.object_id);
        }
    });
    found
}

/// The name of the nearest castle.
fn nearest_castle_name(world: &World, x: i32, y: i32, z: i32) -> String {
    world
        .data
        .zone_data
        .nearest_castle_at(x, y, z)
        .and_then(|id| world.castle(id))
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

/// Starts the countdown of a castle gatekeeper that teleports everybody at once. The caller
/// makes sure that only one countdown runs.
pub(crate) fn arm_castle_mass_teleport(world: &mut World, npc_oid: i32, delay_ms: u64) {
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::CastleMassTeleport { npc_oid },
    );
}

/// The mass teleport of a castle: takes everyone in the owner's area to the inner castle
/// and announces it. After that the gatekeeper can be used again.
pub(crate) fn handle_castle_mass_teleport(world: &mut World, npc_oid: i32) {
    let Some((npc_id, x, y, z)) = npc_id_of(world, npc_oid)
        .zip(pos_of(world, npc_oid))
        .map(|(id, (x, y, z))| (id, x, y, z))
    else {
        return; // the gatekeeper died/despawned before the timer fired
    };
    let Some(castle_id) = world.data.zone_data.nearest_castle_at(x, y, z) else {
        return;
    };

    crate::game_loop::siege::oust_all_players(world, castle_id);

    let name = nearest_castle_name(world, x, y, z);
    let say = server_packets::npc_say(
        npc_oid,
        server_packets::CHAT_NPC_SHOUT,
        npc_id,
        &format!("The defenders of {name} castle will be teleported to the inner castle."),
    );
    // Every player in the gatekeeper's map region hears the shout, even without seeing the
    // NPC.
    let from_region = world
        .data
        .map_region
        .region_at(x, y)
        .map(|r| r.name.clone());
    for cs in world.clients.values() {
        let ClientSession::InGame(s) = cs else {
            continue;
        };
        let other_pos = world
            .objects
            .get_component::<crate::model::components::space::Position>(&s.player_object_id());
        let Some(p) = other_pos else { continue };
        let other_region = world
            .data
            .map_region
            .region_at(p.x, p.y)
            .map(|r| r.name.clone());
        if from_region == other_region {
            cs.send(say.clone());
        }
    }

    // The gatekeeper can be used again.
    if let Some(n) = world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&npc_oid)
    {
        n.script_value = 0;
    }
}

/// How often the server checks whether day or night has begun: once a minute, which is 6
/// minutes in the game.
const DAY_NIGHT_CHECK_TICKS: u64 = 600;

/// Checks once a minute whether day or night has begun.
pub(crate) fn handle_day_night_check(world: &mut World, was_night: bool) {
    let night = crate::game_loop::upkeep::game_time::is_night_at(commons::util::now_millis());
    if night != was_night {
        // Some monsters only spawn by day or by night.
        super::spawn_scripts::on_day_night_change(world, night);
        crate::scripts::zaken::on_day_night_change(world, night);
        // Some skills only work at night, such as Shadow Sense.
        crate::game_loop::stats::night_stats::on_day_night_change(world, night);
    }
    world.scheduler.schedule(
        world.tick + DAY_NIGHT_CHECK_TICKS,
        ScheduledTask::DayNightCheck { was_night: night },
    );
}

fn npc_in_combat(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::npc::AggroList>(&oid)
        .is_some_and(|a| !a.0.is_empty())
}

/// 15 to 45 seconds.
const GUARD_WALK_MIN_TICKS: u64 = 150;
const GUARD_WALK_MAX_TICKS: u64 = 450;

/// Plans the next walk of a guard after a random time.
pub(crate) fn arm_guard_walk(world: &mut World, npc_oid: i32) {
    let span = (GUARD_WALK_MAX_TICKS - GUARD_WALK_MIN_TICKS) as i32;
    let delay = GUARD_WALK_MIN_TICKS + world.roll(span + 1) as u64;
    world.scheduler.schedule(
        world.tick + delay,
        ScheduledTask::GuardRandomWalk { npc_oid },
    );
}

/// A guard who is not fighting walks to a random point near its post, at most
/// `MaxDriftRange` away. A fighting guard stays, and the next walk is planned all the same.
pub(crate) fn handle_guard_random_walk(world: &mut World, npc_oid: i32) {
    let Some(spawn) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .map(|n| n.spawn_loc)
    else {
        return; // despawned — the beat dies with it
    };
    let alive = world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&npc_oid)
        .is_some_and(|v| !v.dead);
    if alive && !npc_in_combat(world, npc_oid) {
        // A random point around the spawn point.
        let drift = world.cfg.npc.max_drift_range;
        let (rx, ry) = (world.roll(drift + 1), world.roll(drift + 1));
        let angle = (world.roll(360) as f64).to_radians();
        let dest_x = spawn.0 + (rx as f64 * angle.cos()) as i32;
        let dest_y = spawn.1 + (ry as f64 * angle.sin()) as i32;
        let (vx, vy, vz) = world
            .geo
            .get_valid_location(spawn.0, spawn.1, spawn.2, dest_x, dest_y, spawn.2);
        crate::game_loop::ai::move_npc_to(world, npc_oid, vx, vy, vz);
    }
    arm_guard_walk(world, npc_oid);
}
