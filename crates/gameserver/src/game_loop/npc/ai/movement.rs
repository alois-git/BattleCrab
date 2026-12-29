//! How NPCs walk: chases, the way home, and random walks.

use super::clear_aggro;
use super::set_active;
use super::stop_npc;
use crate::game_loop::combat;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::minions;
use crate::game_loop::npc::walkers::WalkState;
use crate::game_loop::safe_spots;
use crate::game_loop::space::position;
use crate::game_loop::space::position::MAX_PATH_SEARCH_DISTANCE;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::{abnormal, npc};
use crate::model::components::space::Movement;
use crate::model::components::space::Position;
use crate::model::components::stats::Speeds;
use crate::model::components::stats::Vitals;
use crate::model::movement::MoveData;
use crate::network::server_packets;
use crate::world::World;
/// If a monster is too far from its spawn point, it forgets every target and is teleported
/// home together with its minions. With `AggroDistanceCheckRestoreLife` it also gets all HP
/// back. Returns whether this happened.
///
/// It teleports instead of walking, so that players cannot pull it again on the way.
pub(super) fn npc_leash_return_home(world: &mut World, npc_oid: i32) -> bool {
    let Some(spawn) = leash_home_point(world, npc_oid) else {
        return false;
    };
    leash_send_home(world, npc_oid, spawn);
    // The minions go to the spawn point of their leader.
    for minion_oid in minions::live_pack(world, npc_oid) {
        leash_send_home(world, minion_oid, spawn);
    }
    true
}

/// The spawn point of a monster that is too far away from it. `None` for guards, grand
/// bosses and NPCs that walk a route. Raid bosses and monsters in instances have their own
/// settings.
fn leash_home_point(world: &World, npc_oid: i32) -> Option<(i32, i32, i32)> {
    let npc = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)?;
    let spawn = npc.spawn_loc;
    let chase_range = npc.chase_range;
    let t = npc.template(world)?;
    if !t.is_monster() || t.type_name == "GrandBoss" {
        return None;
    }
    let is_raid = t.is_raid();
    // An NPC on a route has no home.
    if world.objects.has_component::<WalkState>(&npc_oid) {
        return None;
    }
    if is_raid && !world.cfg.npc.aggro_distance_check_raids {
        return None;
    }
    if instance_of(world, npc_oid) != 0 && !world.cfg.npc.aggro_distance_check_instances {
        return None;
    }
    let range = if chase_range > 0 {
        chase_range.max(world.cfg.npc.max_drift_range)
    } else if is_raid {
        world.cfg.npc.aggro_distance_check_raid_range
    } else {
        world.cfg.npc.aggro_distance_check_range
    } as f64;
    let pos = world.objects.get_component::<Position>(&npc_oid)?;
    let dist_sq = ((spawn.0 - pos.x) as f64).powi(2) + ((spawn.1 - pos.y) as f64).powi(2);
    (dist_sq > range * range).then_some(spawn)
}

/// Sends one monster home: it forgets everyone and is teleported to the spawn point.
fn leash_send_home(world: &mut World, npc_oid: i32, spawn: (i32, i32, i32)) {
    if world.cfg.npc.aggro_distance_check_restore_life
        && let Some(v) = world.objects.get_component_mut::<Vitals>(&npc_oid)
    {
        v.cur_hp = v.max_hp as f64;
        v.cur_mp = v.max_mp as f64;
    }
    clear_aggro(world, npc_oid);
    set_active(world, npc_oid);
    // Otherwise the old chase would go on and drag the monster back out.
    stop_npc(world, npc_oid);
    let heading = world
        .objects
        .get_component::<Position>(&npc_oid)
        .map(|p| p.heading)
        .unwrap_or(0);
    npc::relocate_npc(world, npc_oid, spawn.0, spawn.1, spawn.2, heading);
}

/// Walks after the target until it is in reach. The path is computed again on every think.
/// If something is in the way, the monster looks for a way around it and does not go
/// through walls or floors.
pub(super) fn chase(world: &mut World, npc_oid: i32, target_oid: i32, reach: f64) {
    let Some(mover) = combat::combatant(world, npc_oid) else {
        return;
    };
    let Some(target) = combat::combatant(world, target_oid) else {
        return;
    };
    let Some((mut dest_x, mut dest_y, dest_z, _heading)) =
        combat::pawn_destination(&mover, &target, reach)
    else {
        return;
    };
    if world
        .objects
        .has_component::<crate::model::door::Door>(&target_oid)
    {
        let from = (mover.x, mover.y, mover.z);
        (dest_x, dest_y) = position::walk_end_before_door(world, from, (dest_x, dest_y));
    }
    npc_geo_move(
        world,
        npc_oid,
        (dest_x, dest_y, dest_z),
        Some(PawnRef {
            target_oid,
            offset: reach as i32,
            target_pos: (target.x, target.y, target.z),
        }),
    );
}

/// The target of a chase. A direct walk to it is sent as `MoveToPawn`.
struct PawnRef {
    target_oid: i32,
    offset: i32,
    target_pos: (i32, i32, i32),
}

/// Makes an NPC walk to a point.
pub(crate) fn move_npc_to(world: &mut World, npc_oid: i32, x: i32, y: i32, z: i32) {
    npc_geo_move(world, npc_oid, (x, y, z), None);
}

/// Starts any walk of an NPC. The one for players is in `position.rs`.
fn npc_geo_move(world: &mut World, npc_oid: i32, dest: (i32, i32, i32), pawn: Option<PawnRef>) {
    // A rooted monster does not move.
    if abnormal::is_movement_disabled(world, npc_oid) {
        safe_spots::reset_failed_path_searches(world, npc_oid);
        return;
    }
    let (speed, start, region) = {
        let Some(speed) = world
            .objects
            .get_component::<Speeds>(&npc_oid)
            .map(Speeds::move_speed)
        else {
            return;
        };
        let Some(pos) = maybe_position(world, npc_oid) else {
            return;
        };
        let Some(region) = region_cell_of(world, npc_oid) else {
            return;
        };
        (speed, (pos.x, pos.y, pos.z), region)
    };
    if speed <= 0.0 {
        return;
    }

    // Checks the way against the terrain. An NPC that flies or swims keeps its own height.
    let is_floating = position::is_flying_or_swimming(world, npc_oid);
    let uses_geodata = world.path_finding > 0 && !is_floating;
    let dest = if position::is_in_water(world, npc_oid) {
        position::cut_swim_destination(start, dest)
    } else {
        dest
    };
    let (mut x, mut y, mut z) = dest;
    let (original_x, original_y, original_z) = (x, y, z);
    let original_distance = {
        let dx = (x - start.0) as f64;
        let dy = (y - start.1) as f64;
        (dx * dx + dy * dy).sqrt()
    };
    // There is no exception for a target that is much higher or lower. Such a monster has
    // to look for the stairs and does not glide through the floors of a tower.
    if uses_geodata
        && original_distance <= MAX_PATH_SEARCH_DISTANCE
        && !(start.2 - z > 300 && original_distance < 300.0)
    {
        let (vx, vy, vz) = world
            .geo
            .get_valid_location(start.0, start.1, start.2, x, y, z);
        x = vx;
        y = vy;
        // A player keeps the height that the client asked for, an NPC takes the one of the
        // ground.
        z = vz;
    }

    let dx = (x - start.0) as f64;
    let dy = (y - start.1) as f64;
    let mut distance = (dx * dx + dy * dy).sqrt();

    // The direct way is blocked, so a path to the original destination is searched. The
    // walk starts when the answer comes, in `handle_path_result`.
    if uses_geodata
        && (original_distance - distance) > 30.0
        && !abnormal::is_control_blocked(world, npc_oid)
    {
        // One path request at a time. The chase asks again every second, which would fill
        // the queue with copies.
        if world
            .objects
            .has_component::<crate::model::components::space::PathWait>(&npc_oid)
        {
            return;
        }
        // An NPC has no client. The answer only uses this id for players.
        let no_client_id = 0;
        position::request_path(
            world,
            no_client_id,
            npc_oid,
            start,
            (original_x, original_y, original_z),
        );
        return;
    }

    if uses_geodata && original_distance <= MAX_PATH_SEARCH_DISTANCE {
        // Below a rock or a roof, the walk ends on another floor than the target.
        let floor_z = world.geo.get_height(x, y, original_z);
        let ends_on_other_floor = (floor_z - world.geo.get_height(x, y, z)).abs() > 16;
        let is_blocked = distance < 1.0 && original_distance > 16.0;
        if ends_on_other_floor || is_blocked {
            safe_spots::note_failed_path_search(world, npc_oid);
        } else {
            safe_spots::reset_failed_path_searches(world, npc_oid);
        }
    }
    if distance < 1.0 {
        return;
    }
    if is_floating {
        distance = distance.hypot((z - start.2) as f64);
    }
    let heading = crate::model::movement::calculate_heading(dx, dy);
    if let Some(pos) = world.objects.get_component_mut::<Position>(&npc_oid) {
        pos.heading = heading;
    }
    world.objects.add_components(
        &npc_oid,
        Movement(MoveData {
            npc_is_floating: is_floating,
            ..MoveData::new(start, (x, y, z), distance, world.tick)
        }),
    );
    // A direct chase is sent as `MoveToPawn`, everything else as `MoveToLocation`.
    let pkt = match &pawn {
        Some(p) => server_packets::move_to_pawn(
            npc_oid,
            p.target_oid,
            p.offset,
            start.0,
            start.1,
            start.2,
            p.target_pos.0,
            p.target_pos.1,
            p.target_pos.2,
        ),
        None => server_packets::move_to_location(npc_oid, x, y, z, start.0, start.1, start.2),
    };
    broadcast::broadcast_near_region_in(world, region, instance_of(world, npc_oid), &pkt);
}
