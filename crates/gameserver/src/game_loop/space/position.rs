//! Movement/position handlers (`MoveToLocation`, `CannotMoveAnymore`,
//! `ValidatePosition`, `StartRotating`/`FinishRotating`) and the path-worker reply handler (`handle_path_result`).

use crate::game_loop::helpers;
use crate::model::components;

use crate::geo::worker::{PathEvent, PathRequest};
use crate::model::Player;

use crate::model::movement::GeoPath;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::world::World;

use crate::game_loop::net::broadcast;
use crate::model;

/// The player clicked on the ground. If there is an obstacle on the straight way, a way
/// around it is searched in the background, and the walk starts in [`handle_path_result`].
pub(crate) fn handle_move_backward_to_location(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::movement::MoveToLocation::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if world.objects.get_component::<Player>(&object_id).is_none() {
        return;
    }
    // The player walks on and does not sit down on arrival any more.
    world
        .objects
        .remove_component::<crate::model::components::player::SitOnArrival>(&object_id);
    let Some(cur) = maybe_position(world, object_id) else {
        return;
    };
    if crate::game_loop::stats::weight::is_overloaded(world, object_id) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::YOU_CANNOT_MOVE_YOU_ARE_TOO_ENCUMBERED,
        );
        helpers::send_action_failed(world, client_id);
        return;
    }

    if pkt.target_x == pkt.origin_x && pkt.target_y == pkt.origin_y && pkt.target_z == pkt.origin_z
    {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        crate::game_loop::combat::stop_follow(world, object_id);
        stop_movement(world, object_id);
        helpers::send_to_client(
            world,
            client_id,
            server_packets::stop_move(object_id, cur.x, cur.y, cur.z, cur.heading),
        );
        helpers::send_action_failed(world, client_id);
        return;
    }

    // `_movementMode == 0` is a cursor-key move: ignored unless
    // `KeyboardMovement` is on (or the player is spectating).
    let uses_arrow_keys = pkt.movement_mode == 0;
    if uses_arrow_keys
        && !world.cfg.character.keyboard_movement
        && !world
            .objects
            .has_component::<components::player::Observing>(&object_id)
    {
        return;
    }
    let target_z = pkt.target_z;

    // A game master may have switched the click to a teleport. This comes first, so it also
    // works while stunned or sitting.
    if take_admin_tele_mode(
        world,
        object_id,
        (pkt.target_x, pkt.target_y, target_z),
        client_id,
    ) {
        return;
    }

    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }

    // "Can't move if character is trying to move a huge distance" (> 9900).
    let (fdx, fdy) = ((pkt.target_x - cur.x) as f64, (pkt.target_y - cur.y) as f64);
    if fdx * fdx + fdy * fdy > 98_010_000.0 {
        helpers::send_action_failed(world, client_id);
        return;
    }

    if crate::game_loop::abnormal::is_movement_disabled(world, object_id) {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::stop_move(object_id, cur.x, cur.y, cur.z, cur.heading),
        );
        helpers::send_action_failed(world, client_id);
        return;
    }
    // A sitting player stays where they are, also while sitting down or standing up.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    if helpers::is_dead(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // A click during a cast or an attack is remembered, and the player walks when it is
    // over.
    let mid_swing = world
        .objects
        .get_component::<components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if mid_swing
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        world.objects.add_components(
            &object_id,
            components::combat::QueuedAction::Move {
                x: pkt.target_x,
                y: pkt.target_y,
                z: target_z,
            },
        );
        helpers::send_action_failed(world, client_id);
        return;
    }
    // A manual move click replaces an attack loop (MOVE_TO intention).
    if world
        .objects
        .has_component::<components::combat::Intent>(&object_id)
    {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
    }

    intention_move_to(
        world,
        client_id,
        object_id,
        cur,
        (pkt.target_x, pkt.target_y, target_z),
        uses_arrow_keys,
    );
}

/// Game masters can change what a click on the ground does. Returns true if the click was
/// used that way.
///
/// | mode | what happens | after the click |
/// |---|---|---|
/// | `DEMONIC` | a teleport with the loading screen | switched off |
/// | `SAYUNE` | a quick move without the loading screen | switched off |
/// | `CHARGE` | the same with an animation | stays on |
fn take_admin_tele_mode(
    world: &mut World,
    object_id: i32,
    dest: (i32, i32, i32),
    client_id: u32,
) -> bool {
    let mode = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(crate::enums::AdminTeleportType::Normal, |p| p.tele_mode);
    let (x, y, z) = dest;
    match mode {
        crate::enums::AdminTeleportType::Normal => return false,
        crate::enums::AdminTeleportType::ZoneBuild => {
            helpers::send_action_failed(world, client_id);
            crate::game_loop::admin::zone_builder::add_corner(world, client_id, object_id, dest);
        }
        crate::enums::AdminTeleportType::Demonic => {
            helpers::send_action_failed(world, client_id);
            crate::game_loop::death::teleport_player(world, object_id, x, y, z);
            set_tele_mode(world, object_id, crate::enums::AdminTeleportType::Normal);
        }
        crate::enums::AdminTeleportType::Sayune => {
            slide_to(world, object_id, dest);
            set_tele_mode(world, object_id, crate::enums::AdminTeleportType::Normal);
        }
        crate::enums::AdminTeleportType::Charge => {
            let Some(pos) = maybe_position(world, object_id) else {
                return true;
            };
            let skill_use = world
                .objects
                .get_component::<Player>(&object_id)
                .map(|p| {
                    let mut at = pos;
                    at.x = x;
                    at.y = y;
                    at.z = z;
                    server_packets::magic_skill_use(
                        p,
                        &at,
                        (object_id, x, y, z),
                        CHARGE_SKILL_ID,
                        CHARGE_SKILL_LEVEL,
                        500,
                        0,
                    )
                })
                .unwrap_or_default();
            slide_to(world, object_id, dest);
            broadcast::broadcast_including_self(world, object_id, &skill_use);
            let launched = server_packets::magic_skill_launched(
                object_id,
                CHARGE_SKILL_ID,
                CHARGE_SKILL_LEVEL,
                &[object_id],
            );
            broadcast::broadcast_including_self(world, object_id, &launched);
            helpers::send_action_failed(world, client_id);
        }
    }
    true
}

/// The animation of the `CHARGE` mode.
const CHARGE_SKILL_ID: i32 = 30012;
const CHARGE_SKILL_LEVEL: i32 = 10;

fn set_tele_mode(world: &mut World, object_id: i32, mode: crate::enums::AdminTeleportType) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.tele_mode = mode;
    }
}

/// Moves a creature at once without the loading screen. The clients get `ValidateLocation`.
pub(crate) fn slide_to(world: &mut World, object_id: i32, dest: (i32, i32, i32)) {
    let Some(from) = maybe_position(world, object_id) else {
        return;
    };
    let (x, y, z) = dest;
    let packet = server_packets::validate_location(object_id, x, y, z, from.heading);
    move_at_once(world, object_id, dest, &packet);
}

/// Moves a creature by a skill: a throw or a charge.
pub(crate) fn fly_to(
    world: &mut World,
    object_id: i32,
    dest: (i32, i32, i32),
    kind: server_packets::FlightKind,
) {
    let Some(from) = maybe_position(world, object_id) else {
        return;
    };
    let from = (from.x, from.y, from.z);
    let packet = server_packets::fly_to_location(object_id, dest, from, kind);
    move_at_once(world, object_id, dest, &packet);
}

fn move_at_once(world: &mut World, object_id: i32, dest: (i32, i32, i32), packet: &[u8]) {
    set_position(world, object_id, dest);
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.blink_active = true;
    }
    // Without this the creature would go on walking from the new place towards its old
    // destination.
    world
        .objects
        .remove_component::<components::space::Movement>(&object_id);
    world
        .objects
        .remove_component::<components::space::PathWait>(&object_id);
    broadcast::broadcast_including_self(world, object_id, packet);
    if world.objects.has_component::<Player>(&object_id) {
        super::visibility::update_region(world, object_id);
    } else {
        super::visibility::update_npc_region(world, object_id);
    }
    super::zones::revalidate_zone(world, object_id, false);
}

/// Whether the creature is in water and moves without following the ground. The moat of a
/// castle does not count, although a player swims there at swimming speed.
pub(crate) fn is_in_water(world: &World, object_id: i32) -> bool {
    let Some(pos) = maybe_position(world, object_id) else {
        return false;
    };
    // The zone flags are kept up to date for players only.
    let is_in_water_zone = if world.objects.has_component::<Player>(&object_id) {
        world
            .objects
            .get_component::<components::stats::Speeds>(&object_id)
            .is_some_and(|s| s.swimming)
    } else {
        is_water_point(world, (pos.x, pos.y, pos.z))
    };
    is_in_water_zone && !world.data.zone_data.in_castle_zone(pos.x, pos.y, pos.z)
}

pub(crate) fn is_water_point(world: &World, (x, y, z): (i32, i32, i32)) -> bool {
    world
        .data
        .zone_data
        .zones_at(x, y, z)
        .any(|zone| zone.kind == crate::data::zone_data::ZoneKind::Water)
}

/// Whether the creature flies or swims. It then moves in a straight line and does not
/// follow the ground.
pub(crate) fn is_flying_or_swimming(world: &World, object_id: i32) -> bool {
    let is_flying = match world.objects.get_component::<Player>(&object_id) {
        Some(player) => player.is_flying(),
        None => crate::game_loop::npc::npc_template(world, object_id).is_some_and(|t| t.flying),
    };
    is_flying || is_in_water(world, object_id)
}

/// Cuts a swim to its first 700 units, on all three axes. A long click under
/// water becomes a series of short legs that the client can keep up with.
pub(crate) fn cut_swim_destination(
    from: (i32, i32, i32),
    dest: (i32, i32, i32),
) -> (i32, i32, i32) {
    const MAX_SWIM_DISTANCE: f64 = 700.0;
    let (dx, dy, dz) = (
        (dest.0 - from.0) as f64,
        (dest.1 - from.1) as f64,
        (dest.2 - from.2) as f64,
    );
    let distance = (dx * dx + dy * dy).sqrt();
    if distance <= MAX_SWIM_DISTANCE {
        return dest;
    }
    let share = MAX_SWIM_DISTANCE / distance;
    (
        from.0 + (share * dx) as i32,
        from.1 + (share * dy) as i32,
        from.2 + (share * dz) as i32,
    )
}

/// The end of a walk to a door, for example to attack it. The middle of a door is
/// inside its outline, which no walk can enter, so the walk ends in front of it.
pub(crate) fn walk_end_before_door(
    world: &World,
    from: (i32, i32, i32),
    (x, y): (i32, i32),
) -> (i32, i32) {
    const GAP_TO_DOOR: f64 = 10.0;
    let Some(share) = world.geo.doors.walk_share_before_door(from, (x, y)) else {
        return (x, y);
    };
    let (dx, dy) = ((x - from.0) as f64, (y - from.1) as f64);
    let distance = dx.hypot(dy);
    let kept_share = ((share * distance - GAP_TO_DOOR) / distance).max(0.0);
    (
        from.0 + (dx * kept_share) as i32,
        from.1 + (dy * kept_share) as i32,
    )
}

/// A click farther than this walks straight ahead, up to the first obstacle.
pub(crate) const MAX_PATH_SEARCH_DISTANCE: f64 = 3000.0;

/// Asks the path worker for a way to `to`. The walk starts in
/// [`handle_path_result`], and a newer request replaces this one.
pub(crate) fn request_path(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    from: (i32, i32, i32),
    to: (i32, i32, i32),
) {
    let seq = world.next_path_seq();
    world
        .objects
        .add_components(&object_id, components::space::PathWait { seq });
    let playable = world.objects.has_component::<Player>(&object_id);
    let _ = world.path.send(PathRequest {
        seq,
        client_id,
        object_id,
        from,
        to,
        playable,
    });
}

/// Starts to walk to a place. The caller has checked that the player may move.
///
/// The arrow keys send a new point all the time, so such a walk stops at a wall and no way
/// around it is searched. The same goes for a click far away.
pub(crate) fn intention_move_to(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    cur: components::space::Position,
    target: (i32, i32, i32),
    uses_arrow_keys: bool,
) {
    let (mut target_x, mut target_y, mut target_z) = target;
    let mut dx = (target_x - cur.x) as f64;
    let mut dy = (target_y - cur.y) as f64;
    if dx * dx + dy * dy > 98_010_000.0 {
        // The limit for one click is 9900 units.
        helpers::send_action_failed(world, client_id);
        return;
    }
    let mut distance = (dx * dx + dy * dy).sqrt();

    // Flying and swimming creatures move in a straight line and do not follow the ground.
    let is_flying = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(Player::is_flying);
    let in_water = is_in_water(world, object_id);
    let floating = is_flying || in_water;

    if in_water {
        (target_x, target_y, target_z) =
            cut_swim_destination((cur.x, cur.y, cur.z), (target_x, target_y, target_z));
        dx = (target_x - cur.x) as f64;
        dy = (target_y - cur.y) as f64;
        distance = (dx * dx + dy * dy).sqrt();
    }

    let (original_x, original_y, original_z) = (target_x, target_y, target_z);
    let original_distance = distance;
    if world.path_finding > 0 && !floating {
        // A second click on the same place is ignored.
        let gtx = world.geo.get_geo_x(original_x);
        let gty = world.geo.get_geo_y(original_y);
        if let Some(mv) = world
            .objects
            .get_component_mut::<components::space::Movement>(&object_id)
            && let Some(gp) = &mv.0.geo_path
            && gp.has_next()
        {
            if gp.gtx == gtx && gp.gty == gty {
                return;
            }
            mv.0.geo_path = None;
        }
    }

    if world.path_finding > 0 && !floating {
        (target_x, target_y, target_z) = world
            .geo
            .get_valid_location(cur.x, cur.y, cur.z, target_x, target_y, target_z);
        dx = (target_x - cur.x) as f64;
        dy = (target_y - cur.y) as f64;
        distance = (dx * dx + dy * dy).sqrt();

        // Something is in the way, so search a way around it. The walk starts in
        // [`handle_path_result`].
        if (original_distance - distance) > 30.0
            && original_distance <= MAX_PATH_SEARCH_DISTANCE
            && !uses_arrow_keys
            && !crate::game_loop::abnormal::is_control_blocked(world, object_id)
        {
            request_path(
                world,
                client_id,
                object_id,
                (cur.x, cur.y, cur.z),
                (original_x, original_y, original_z),
            );
            return;
        }
    }

    // There is nowhere to go. Flying straight up or down is the exception.
    if distance < 1.0 && !(is_flying && target_z != cur.z) {
        stop_movement(world, object_id);
        helpers::send_action_failed(world, client_id);
        return;
    }

    start_move(
        world,
        client_id,
        object_id,
        cur,
        (target_x, target_y, target_z),
        None,
    );
}

/// The search for a way is done. Without a result the creature walks straight ahead to the
/// first obstacle. It may have died or been stunned in the meantime, so this is checked
/// again.
pub(crate) fn handle_path_result(world: &mut World, ev: PathEvent) {
    let PathEvent {
        seq,
        client_id,
        object_id,
        to,
        path,
    } = ev;
    // The player has left or clicked somewhere else in the meantime.
    match world
        .objects
        .get_component::<components::space::PathWait>(&object_id)
    {
        Some(w) if w.seq == seq => {}
        _ => return,
    }
    world
        .objects
        .remove_component::<components::space::PathWait>(&object_id);

    // The player may not be able to move any more.
    let is_dead = helpers::is_dead(world, object_id);
    if world
        .objects
        .has_component::<components::combat::Casting>(&object_id)
        || is_dead
        || crate::game_loop::abnormal::is_movement_disabled(world, object_id)
    {
        if world.objects.has_component::<Player>(&object_id) {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    let Some(cur) = maybe_position(world, object_id) else {
        return;
    };

    let Some(points) = path.filter(|points| points.len() > 1) else {
        crate::game_loop::safe_spots::note_failed_path_search(world, object_id);
        walk_straight_to_obstacle(world, client_id, object_id, cur, to);
        return;
    };
    // A path to an unreachable place ends at the closest point.
    let last = points[points.len() - 1];
    let reaches_target = (last.0 - to.0).abs() <= 16 && (last.1 - to.1).abs() <= 16;
    if reaches_target {
        crate::game_loop::safe_spots::reset_failed_path_searches(world, object_id);
    } else {
        crate::game_loop::safe_spots::note_failed_path_search(world, object_id);
    }
    let (accurate_tx, accurate_ty) = if reaches_target {
        (to.0, to.1)
    } else {
        (last.0, last.1)
    };

    let first = points[0];
    let geo_path = GeoPath {
        points,
        index: 0,
        accurate_tx,
        accurate_ty,
        gtx: world.geo.get_geo_x(to.0),
        gty: world.geo.get_geo_y(to.1),
    };
    start_move(world, client_id, object_id, cur, first, Some(geo_path));
}

/// When there is no path, or none that leads closer.
fn walk_straight_to_obstacle(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    cur: components::space::Position,
    to: (i32, i32, i32),
) {
    let dest = world
        .geo
        .get_valid_location(cur.x, cur.y, cur.z, to.0, to.1, to.2);
    let can_get_closer = (dest.0 - cur.x).abs().max((dest.1 - cur.y).abs()) >= 1;
    if can_get_closer {
        start_move(world, client_id, object_id, cur, dest, None);
        return;
    }
    if world.objects.has_component::<Player>(&object_id) {
        stop_movement(world, object_id);
        crate::game_loop::combat::pause_blocked_chase(world, object_id);
        helpers::send_action_failed(world, client_id);
    }
}

/// Units per second at the current gait, 0 for a creature without speeds.
pub(crate) fn current_speed(world: &World, object_id: i32) -> f64 {
    world
        .objects
        .get_component::<components::stats::Speeds>(&object_id)
        .map_or(0.0, components::stats::Speeds::move_speed)
}

/// Starts the movement and tells everyone who can see it. The player's own client also
/// waits for this packet before it moves.
pub(crate) fn start_move(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    cur: components::space::Position,
    dest: (i32, i32, i32),
    geo_path: Option<GeoPath>,
) {
    // `if ((speed <= 0) || isMovementDisabled())` at the head of
    // `moveToLocation`.
    if crate::game_loop::abnormal::is_movement_disabled(world, object_id)
        || current_speed(world, object_id) <= 0.0
    {
        if world.objects.has_component::<Player>(&object_id) {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    let (target_x, target_y, target_z) = dest;
    let dx = (target_x - cur.x) as f64;
    let dy = (target_y - cur.y) as f64;
    let mut distance = (dx * dx + dy * dy).sqrt();
    // When flying or swimming, the height counts for the duration.
    if is_flying_or_swimming(world, object_id) {
        let dz = (target_z - cur.z) as f64;
        distance = (distance * distance + dz * dz).sqrt();
    }
    let (start_x, start_y, start_z) = (cur.x, cur.y, cur.z);
    let heading = model::movement::calculate_heading(dx, dy);

    if let Some(pos) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        pos.heading = heading;
    }
    world.objects.add_components(
        &object_id,
        components::space::Movement(model::movement::MoveData {
            geo_path,
            ..model::movement::MoveData::new(
                (start_x, start_y, start_z),
                dest,
                distance,
                world.tick,
            )
        }),
    );

    let move_pkt = server_packets::move_to_location(
        object_id, target_x, target_y, target_z, start_x, start_y, start_z,
    );
    if world.objects.has_component::<Player>(&object_id) {
        helpers::send_to_client(world, client_id, move_pkt.clone());
    }
    broadcast::broadcast_to_others(world, object_id, &move_pkt);
}

const IGNORED_GAP_ON_FOOT: f64 = 500.0;
const IGNORED_GAP_IN_AIR_OR_WATER: f64 = 300.0;
const TELEPORT_BACK_GAP: f64 = 1024.0;

/// `ValidatePosition`: compares the position that the client reports with the server's own.
/// The server never moves a walking player to the reported position, because a modified
/// client could then teleport.
///
/// On foot, a gap under 500 units is ignored. From 500 the server sends its own position,
/// and above 1024 it teleports the player back, as the official server does.
pub(crate) fn handle_validate_position(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::movement::ValidatePosition::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    // During a teleport the client reports its old position until it has loaded. Without
    // this check the player would be moved back and the client would stay on the loading
    // screen.
    if world
        .objects
        .has_component::<components::combat::Casting>(&object_id)
        || world
            .objects
            .has_component::<components::player::Observing>(&object_id)
        || world
            .objects
            .get_component::<Player>(&object_id)
            .is_none_or(|p| p.teleporting)
    {
        return;
    }

    if pkt.x == 0
        && pkt.y == 0
        && world
            .objects
            .get_component::<components::space::Position>(&object_id)
            .is_some_and(|p| p.x != 0)
    {
        return;
    }

    // On a boat, the position of the boat counts.
    if world
        .objects
        .has_component::<crate::model::boat::InVehicle>(&object_id)
    {
        return;
    }

    // Without geodata the server only guesses the height, so the client knows
    // better.
    let has_ground = world
        .objects
        .get_component::<components::space::Position>(&object_id)
        .is_some_and(|pos| world.path_finding > 0 && world.geo.has_geo(pos.x, pos.y));

    let Some((mut player, mut pos, speeds, mut client)) = world.objects.get_many_mut::<(
        &mut Player,
        &mut components::space::Position,
        &components::stats::Speeds,
        &mut components::space::ClientPos,
    )>(&object_id) else {
        return;
    };
    client.x = pkt.x;
    client.y = pkt.y;
    client.z = pkt.z;
    client.heading = pkt.heading;

    let is_floating = player.is_flying() || speeds.swimming;
    if is_floating || !has_ground {
        pos.z = pkt.z;
    }
    let dx = (pkt.x - pos.x) as f64;
    let dy = (pkt.y - pos.y) as f64;
    let dz = (pkt.z - pos.z) as f64;
    let horizontal_gap = dx.hypot(dy);
    let gap = horizontal_gap.hypot(dz);
    // After a slide, the client may still report the place it left.
    let has_just_slid = std::mem::take(&mut player.blink_active);
    let server_position = *pos;

    if !has_just_slid {
        if !is_floating && horizontal_gap > TELEPORT_BACK_GAP {
            crate::game_loop::death::teleport_player(
                world,
                object_id,
                server_position.x,
                server_position.y,
                server_position.z,
            );
            return;
        }
        let ignored_gap = if is_floating {
            IGNORED_GAP_IN_AIR_OR_WATER
        } else {
            IGNORED_GAP_ON_FOOT
        };
        if gap >= ignored_gap {
            helpers::send_to_client(
                world,
                client_id,
                server_packets::validate_location(
                    object_id,
                    server_position.x,
                    server_position.y,
                    server_position.z,
                    server_position.heading,
                ),
            );
        }
    }

    super::zones::revalidate_zone(world, object_id, false);
}

/// `CannotMoveAnymore`: the client reports that something blocks the way. The walk ends at
/// the reported place if the player could be there by now, otherwise at the server's own
/// position.
pub(crate) fn handle_cannot_move_anymore(world: &mut World, client_id: u32, body: &[u8]) {
    let mut r = commons::network::PacketReader::new(body);
    let Some([x, y, z, heading]) = r.read_i32_array::<4>() else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };

    let is_teleporting = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|player| player.teleporting);
    let is_moving = world
        .objects
        .has_component::<components::space::Movement>(&object_id);
    if is_teleporting || !is_moving || helpers::is_dead(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    let server_position = position(world, object_id);
    // A player who wanted to attack or talk to someone goes on doing so.
    let clear = matches!(
        world
            .objects
            .get_component::<components::combat::Intent>(&object_id)
            .map(|i| i.0),
        Some(
            crate::model::PlayerIntent::Cast { .. }
                | crate::model::PlayerIntent::CastItemSkill { .. }
        )
    );
    if clear {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
    }

    let end = walk_end_position(world, object_id, server_position, (x, y, z));
    set_position_heading(world, object_id, end, heading);
    stop_movement(world, object_id);
    super::visibility::update_region(world, object_id);
    super::zones::revalidate_zone(world, object_id, true);
}

/// The point where a blocked walk ends, see [`handle_cannot_move_anymore`].
fn walk_end_position(
    world: &World,
    object_id: i32,
    from: components::space::Position,
    (x, y, z): (i32, i32, i32),
) -> (i32, i32, i32) {
    const MAX_DISTANCE_FROM_SERVER: f64 = 100.0;
    let is_close = crate::geo::distance::dist3d_xyz(from.x, from.y, from.z, x, y, z)
        <= MAX_DISTANCE_FROM_SERVER;
    if !is_close {
        return (from.x, from.y, from.z);
    }
    if world.path_finding == 0 || is_flying_or_swimming(world, object_id) {
        return (x, y, z);
    }
    if world
        .geo
        .can_move_to_target(from.x, from.y, from.z, x, y, z)
    {
        (x, y, world.geo.get_height(x, y, z))
    } else {
        (from.x, from.y, from.z)
    }
}

/// `StartRotating` (0x4A): the player turns with the keyboard. The others must see it too.
pub(crate) fn handle_start_rotating(world: &mut World, client_id: u32, body: &[u8]) {
    if !world.cfg.character.keyboard_movement {
        return;
    }
    let mut r = commons::network::PacketReader::new(body);
    let Some([degree, side]) = r.read_i32_array::<2>() else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::start_rotation(object_id, degree, side, 0),
    );
}

/// `FinishRotating` (0x4B): the player has stopped turning with the keyboard. Only now the
/// server stores the direction.
pub(crate) fn handle_finish_rotating(world: &mut World, client_id: u32, body: &[u8]) {
    if !world.cfg.character.keyboard_movement {
        return;
    }
    let mut r = commons::network::PacketReader::new(body);
    let Some([degree, _unknown]) = r.read_i32_array::<2>() else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if let Some(pos) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        pos.heading = degree;
    }
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::stop_rotation(object_id, degree, 0),
    );
}

/// `CannotMoveAnymoreInVehicle` (0x5D): the player has stopped on the deck of a boat. The
/// position is relative to the boat. Ignored if the player is not on this boat.
pub(crate) fn handle_cannot_move_anymore_in_vehicle(
    world: &mut World,
    client_id: u32,
    body: &[u8],
) {
    let mut r = commons::network::PacketReader::new(body);
    let Some([boat_id, x, y, z, heading]) = r.read_i32_array::<5>() else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    use crate::model::boat::InVehicle;
    let aboard = world
        .objects
        .get_component::<InVehicle>(&object_id)
        .is_some_and(|v| v.boat_object_id == boat_id);
    if !aboard {
        return;
    }
    if let Some(v) = world.objects.get_component_mut::<InVehicle>(&object_id) {
        v.seat_x = x;
        v.seat_y = y;
        v.seat_z = z;
    }
    if let Some(pos) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        pos.heading = heading;
    }
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::stop_move_in_vehicle(object_id, boat_id, x, y, z, heading),
    );
}

/// The coordinates of an object, or `None` if it has left the world.
pub(crate) fn pos_of(world: &World, object_id: i32) -> Option<(i32, i32, i32)> {
    crate::geo::distance::position_of(world, object_id)
}

/// Sets the position of an object and does nothing else. The caller must also update its
/// region and send the packets. Otherwise the wrong players see the object. Does nothing if
/// the object has left the world.
pub(crate) fn set_position(world: &mut World, object_id: i32, (x, y, z): (i32, i32, i32)) {
    if let Some(p) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        p.x = x;
        p.y = y;
        p.z = z;
    }
}

/// Like [`set_position`], but also sets the direction. Otherwise a new creature would look
/// to the east.
pub(crate) fn set_position_heading(
    world: &mut World,
    object_id: i32,
    (x, y, z): (i32, i32, i32),
    heading: i32,
) {
    if let Some(p) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        p.x = x;
        p.y = y;
        p.z = z;
        p.heading = heading;
    }
}

/// Stops a creature and tells everyone who can see it. A search for a way that is still
/// running is dropped too. Sends nothing if the creature does not move.
pub(crate) fn stop_movement(world: &mut World, object_id: i32) {
    world
        .objects
        .remove_component::<components::space::PathWait>(&object_id);
    if !world
        .objects
        .has_component::<components::space::Movement>(&object_id)
    {
        return;
    }
    world
        .objects
        .remove_component::<components::space::Movement>(&object_id);
    if let Some(pos) = maybe_position(world, object_id) {
        broadcast::broadcast_including_self(
            world,
            object_id,
            &server_packets::stop_move(object_id, pos.x, pos.y, pos.z, pos.heading),
        );
    }
}

/// The region where an object is registered, or `None` if it has left the world.
/// [`crate::world::region_of`] computes a region from coordinates instead.
pub(crate) fn region_cell_of(world: &World, object_id: i32) -> Option<(i32, i32)> {
    world
        .objects
        .get_component::<components::space::RegionCell>(&object_id)
        .map(|r| r.0)
}

/// The position of an object with its direction, or `None` if it has left the world. Use
/// [`pos_of`] if only the coordinates are needed.
pub(crate) fn maybe_position(world: &World, object_id: i32) -> Option<components::space::Position> {
    world
        .objects
        .get_component::<components::space::Position>(&object_id)
        .copied()
}

/// Like [`maybe_position`], for an object that must be in the world. Panics if it is not,
/// because that is a mistake in the caller.
pub(crate) fn position(world: &World, object_id: i32) -> components::space::Position {
    maybe_position(world, object_id)
        .unwrap_or_else(|| panic!("object {} must have position", object_id))
}
