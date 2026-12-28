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

/// Port of `clientpackets/MoveToLocation.runImpl` +
/// `Creature.moveToLocation`'s geodata movement checks: the requested
/// destination is clamped to the last walkable cell via
/// `GeoEngine.getValidLocation`, and when the clamp shortens the move by
/// more than 30 units the destination goes to the path worker instead —
/// the move then starts from `handle_path_result` when the route lands
/// (Java runs `CellPathFinding.findPath` synchronously at this point).
/// Door-crossing is skipped as out of scope; the GM teleport-mode switch is
/// ported (see [`take_admin_tele_mode`]). Java's "remove queued skill upon move request" is
/// covered by the busy branch overwriting the `QueuedAction` slot — outside
/// a cast/swing the slot is always empty, so there is nothing to clear.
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
    // A new MOVE_TO drops a queued sit (`NextAction(ARRIVED, MOVE_TO, …)` is
    // removed by the MOVE_TO intention).
    world
        .objects
        .remove_component::<crate::model::components::player::SitOnArrival>(&object_id);
    let Some(cur) = maybe_position(world, object_id) else {
        return;
    };
    // `if (player.isOverloaded())` — refused with the weight message before
    // anything else.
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

    // Java `MoveBackwardToLocation`'s `switch (player.getTeleMode())`, armed
    // from the GM "Additional Movement Options" window (`//instant_move`,
    // `//teleto sayune|charge`). It sits here — *before* the movement-disabled
    // / rest / dead gates, which live inside `PlayerAI.onIntentionMoveTo`, i.e.
    // inside the `default:` arm — so an armed GM warps even while stunned or
    // seated. `NORMAL` falls through to the ordinary walk below.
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

    // Stunned/asleep/paralyzed or rooted players can't move either — the rest
    // of `isMovementDisabled`'s effect-driven terms.
    if crate::game_loop::abnormal::is_movement_disabled(world, object_id) {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::stop_move(object_id, cur.x, cur.y, cur.z, cur.heading),
        );
        helpers::send_action_failed(world, client_id);
        return;
    }
    // `PlayerAI.onIntentionMoveTo`'s first branch: `if (getIntention() ==
    // AI_INTENTION_REST) { clientActionFailed(); return; }` — a seated player
    // stays put, and stays seated: Java neither stands them up nor moves them,
    // it just drops the click. The refusal outlives the 2.5 s sit animation and
    // covers the 2.5 s stand-up animation too, since REST is only released by
    // `StandUpTask` (which clears the seated flag in the same breath).
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // Dead players can't move at all (`isMovementDisabled`).
    if helpers::is_dead(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // Java `PlayerAI.onIntentionMoveTo`: a move request while busy (mid-cast
    // or mid-swing, `isCastingNow || isAttackingNow`) is rejected with
    // ActionFailed (the cast/swing is NOT aborted) but saved as the next
    // intention (`saveNextIntention`), replayed when the cast stops
    // (`stop_casting`) or the swing ends (`AttackFinish`). The click also
    // displaces a pending attack loop — afterwards the player moves, not
    // swings.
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

/// The GM click-to-move latch (`Player.getTeleMode()`) armed from the
/// "Additional Movement Options" window — `MoveBackwardToLocation`'s
/// `switch (teleMode)`. Returns `true` when the click was consumed by a mode
/// and must not start an ordinary walk.
///
/// The three armed modes differ in how the GM travels and in whether the latch
/// survives the click:
///
/// | mode | travel | latch after |
/// |---|---|---|
/// | `DEMONIC` | `teleToLocation` — full teleport, loading screen | cleared |
/// | `SAYUNE` | `setXYZ` — silent slide, no loading screen | cleared |
/// | `CHARGE` | `setXYZ` + charge animation (skill 30012) | **kept** |
///
/// `CHARGE` keeping the latch is Java's, not an oversight here: its arm is the
/// only one of the three that never calls `setTeleMode(NORMAL)`, so charge mode
/// stays on until "Normal mode" (`//teleto end`) turns it off.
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
        crate::enums::AdminTeleportType::Demonic => {
            helpers::send_action_failed(world, client_id);
            crate::game_loop::death::teleport_player(world, object_id, x, y, z);
            set_tele_mode(world, object_id, crate::enums::AdminTeleportType::Normal);
        }
        crate::enums::AdminTeleportType::Sayune => {
            // Java sends `ExFlyMove` to the GM and `ExFlyMoveBroadcast` to
            // everyone else around the Sayune hop, then `setXYZ`.
            //
            // SKIP(protocol): those two are `0xFE:0xE8` / `0xFE:0x108`,
            // Ertheia-era ex-opcodes with no counterpart in the Interlude
            // protocol this server speaks. This is not deferred work — the
            // client on the other end has no handler for them, so there is
            // nothing to send and nothing a later milestone could change. The
            // hop itself (the `setXYZ` half) is ported; the port substitutes a
            // `FlyToLocation(DUMMY)` — the Interlude "slide, no animation"
            // packet — so the client actually follows the server instead of
            // staying put and being snapped back.
            slide_to(world, object_id, dest, crate::enums::FlyType::Dummy);
            set_tele_mode(world, object_id, crate::enums::AdminTeleportType::Normal);
        }
        crate::enums::AdminTeleportType::Charge => {
            // Java: `setXYZ` first, then MagicSkillUse(30012, lvl 10, 500ms) →
            // FlyToLocation(CHARGE) → MagicSkillLaunched, all to self and known
            // players, then ActionFailed. Because `setXYZ` runs first, Java's
            // `FlyToLocation` constructor reads the *destination* as its origin
            // — the client flies to `dest` regardless, so the port keeps that
            // ordering rather than "fixing" the origin.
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
            slide_to(world, object_id, dest, crate::enums::FlyType::Charge);
            // The two skill packets bracket the fly in Java; the fly itself is
            // sent by `slide_to`, which also moves the server position.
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

/// Java `AdminTeleport`'s charge animation — "Rush Impact"-style flourish the
/// CHARGE tele mode plays on arrival (`new MagicSkillUse(player, 30012, 10,
/// 500, 0)`).
const CHARGE_SKILL_ID: i32 = 30012;
const CHARGE_SKILL_LEVEL: i32 = 10;

fn set_tele_mode(world: &mut World, object_id: i32, mode: crate::enums::AdminTeleportType) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.tele_mode = mode;
    }
}

/// The point `reach` away from `origin` along `Math.PI + heading + course` —
/// the one expression `SkillCaster.handleSkillFly` and the `Blink` effect both
/// place a flier with, each axis truncated toward zero by Java's `(int)` cast.
/// A `course` of π is straight ahead of `heading`, 0 straight behind it.
pub(crate) fn heading_offset(
    origin: &components::space::Position,
    heading: i32,
    course: f64,
    reach: f64,
) -> (i32, i32, i32) {
    let radian = crate::game_loop::skills::affect::heading_to_degree(heading).to_radians();
    let angle = std::f64::consts::PI + radian + course;
    (
        origin.x + (angle.cos() * reach) as i32,
        origin.y + (angle.sin() * reach) as i32,
        origin.z,
    )
}

/// CT_0 `SkillCaster.handleSkillFly`: `setXYZ` + `revalidateZone` — move a
/// creature without a teleport (no fade, no decay/respawn round trip). The
/// Interlude protocol has no `FlyToLocation`, so the clients are told with a
/// `ValidateLocation` broadcast — what CT_0's `TeleportToTarget` sends — rather
/// than left to discover the jump on the next position check.
pub(crate) fn slide_to(
    world: &mut World,
    object_id: i32,
    dest: (i32, i32, i32),
    _fly_type: crate::enums::FlyType,
) {
    let Some(from) = maybe_position(world, object_id) else {
        return;
    };
    let (x, y, z) = dest;
    set_position(world, object_id, (x, y, z));
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.blink_active = true;
    }
    // A slide leaves any in-flight walk behind: without dropping it the mover
    // keeps interpolating from the new point toward the old destination.
    world
        .objects
        .remove_component::<components::space::Movement>(&object_id);
    world
        .objects
        .remove_component::<components::space::PathWait>(&object_id);
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::validate_location(object_id, x, y, z, from.heading),
    );
    if world.objects.has_component::<Player>(&object_id) {
        super::visibility::update_region(world, object_id);
    } else {
        super::visibility::update_npc_region(world, object_id);
    }
    super::zones::revalidate_zone(world, object_id, false);
}

/// Java `Creature.moveToLocation`'s `isInWater` local:
/// `isInsideZone(ZoneId.WATER) && !isInsideZone(ZoneId.CASTLE)`. **Not** the
/// same predicate as [`Speeds::swimming`] — the speed branch has no castle
/// exception, so a player in a castle moat swims at swim speed but still moves
/// under geodata. Nor is it `Player.isInWater()`, which in Java means "the
/// drowning task is running" (see [`super::water`]).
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

/// `_isFlying || isInWater` — such a creature moves in a straight line in three
/// dimensions, and the geodata does not hold it.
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

/// The movement pipeline behind the intention gates — geodata clamping,
/// path-worker handoff, or a straight move (`Creature.moveToLocation`'s
/// body). Entered from the move packet handler and from the queued-move
/// replay when a cast stops.
///
/// The arrow keys send a new point all the time, so such a walk stops at a wall
/// and never looks for a way round it. The same goes for a far click.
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
        // 9900² — Java's max single-click move distance.
        helpers::send_action_failed(world, client_id);
        return;
    }
    let mut distance = (dx * dx + dy * dy).sqrt();

    // Java `Creature.moveToLocation` gates the whole geodata section on
    // `!_isFlying && !isInWater` (`isInWater` = WATER zone, minus castle
    // moats): a wyvern rider or swimmer moves in a straight 3D line — no
    // destination clamp, no pathfinder, no "no path found" abort. Without
    // this exemption every flight click was snapped back to the terrain.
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

    // GEODATA MOVEMENT CHECKS AND PATHFINDING (`Creature.moveToLocation`).
    let (original_x, original_y, original_z) = (target_x, target_y, target_z);
    let original_distance = distance;
    if world.path_finding > 0 && !floating {
        // A re-click onto the geo cell we're already pathing to is ignored;
        // a click elsewhere abandons route following on the in-flight move
        // (Java `isOnGeodataPath()` → same gtx/gty return / index = -1).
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

        // The clamp shortened the move by > 30 units — hand the original
        // destination to the path worker; the move starts in
        // `handle_path_result` when the reply lands.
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

    // Java: `(distance < 1) && (Config.PATHFINDING > 0 || isPlayable())` —
    // a fully clamped-away (or degenerate) move is canceled. Exception:
    // `verticalMovementOnly` (flying, dx=dy=0, dz≠0) sets `distance = |dz|`
    // first, so a straight up/down flight click goes through.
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

/// The path worker's reply (`geo::worker::PathEvent`): start the route move.
/// Without a path the mover walks straight ahead, up to the first obstacle. The
/// extra liveness re-checks cover state changes during the round-trip, which
/// the synchronous Java flow can't see.
pub(crate) fn handle_path_result(world: &mut World, ev: PathEvent) {
    let PathEvent {
        seq,
        client_id,
        object_id,
        to,
        path,
    } = ev;
    // Stale reply: the player left, or clicked again (newer seq) — drop it.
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

    // Move gates re-checked after the round-trip (same set as the click).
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

    // Java `found = (geoPath != null) && (geoPath.size() > 1)`.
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

/// The tail of `Creature.moveToLocation`: store the `MoveData` (heading,
/// distance, optional geodata route) and broadcast
/// `MoveToLocation` — including the mover, who does not self-predict and
/// only starts walking on the server's confirmation (Java `broadcastPacket`,
/// which `Player` overrides with `includeSelf == true`).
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
    // Java: when floating (flying / swimming) the Z leg is real travel, so it
    // counts toward the move duration (`distance = Math.hypot(distance, dz)`).
    // Same `_isFlying || isInWater` pair as the geodata gate — castle moats
    // included, so a moat crossing is timed as flat ground like Java does.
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
    // The mover's own copy (Java's `includeSelf` override on `Player`); an NPC
    // has no client, and `broadcast_to_others` covers the onlookers either way.
    if world.objects.has_component::<Player>(&object_id) {
        helpers::send_to_client(world, client_id, move_pkt.clone());
    }
    broadcast::broadcast_to_others(world, object_id, &move_pkt);
}

const IGNORED_GAP_ON_FOOT: f64 = 500.0;
const IGNORED_GAP_IN_AIR_OR_WATER: f64 = 300.0;
const TELEPORT_BACK_GAP: f64 = 1024.0;

/// `ValidatePosition`: compares the position that the client reports with the
/// server's own. The server never moves a walker to the reported position,
/// because a modified client could then teleport itself.
///
/// On foot, the official server ignores a gap under 500 units, sends the
/// server's position back from 500, and teleports the player back when the
/// horizontal gap is over 1024.
pub(crate) fn handle_validate_position(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::movement::ValidatePosition::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    // Java bails while casting, teleporting, or in observer mode. The
    // teleporting bail is load-bearing: during a far teleport
    // the client keeps reporting its OLD position until it finishes loading
    // and sends Appearing — without the bail, the out-of-sync snap below
    // reverts the server position to the pre-teleport spot and the client
    // hangs on the black loading screen.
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

    // A player aboard a boat stands where the boat is; the client's report is
    // not reconciled (Java `ValidatePosition`'s `isInVehicle()` bail).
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

/// `CannotMoveAnymore`: the client reports that its walk is blocked.
///
/// The walk ends at the reported point if the player could be there by now.
/// Otherwise it ends at the server's own position.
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
    // `if (getIntention() == MOVE_TO || getIntention() == CAST) setIntention(ACTIVE)`
    // — an attack or interact intention survives, and its own think re-issues
    // the walk.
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
    if world.geo.can_move_to_target(from.x, from.y, from.z, x, y, z) {
        (x, y, world.geo.get_height(x, y, z))
    } else {
        (from.x, from.y, from.z)
    }
}

/// `StartRotating` (0x4A) — the client turning on the spot with the keyboard,
/// mirrored to everyone who can see it so the character faces the same way on
/// their screens mid-turn. `Player.broadcastPacket` includes the mover.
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

/// `FinishRotating` (0x4B) — the turn settled. Unlike its opening half this
/// one **commits the heading server-side**, which is what makes a keyboard
/// turn survive the next `ValidatePosition`.
pub(crate) fn handle_finish_rotating(world: &mut World, client_id: u32, body: &[u8]) {
    if !world.cfg.character.keyboard_movement {
        return;
    }
    let mut r = commons::network::PacketReader::new(body);
    // The second int is Java's `readInt(); // Unknown.`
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

/// `CannotMoveAnymoreInVehicle` (0x5D) — the deck-walking counterpart of
/// [`handle_cannot_move_anymore`]: the player stopped while standing on a
/// boat, so the position that changes is the **seat offset**, not a world
/// coordinate.
///
/// Java checks the boat id off the wire against the one the player is actually
/// on, which is what stops a forged packet re-seating someone onto a boat they
/// are not aboard.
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
    // `player.isInBoat() && player.getBoat().getObjectId() == _boatId`.
    use crate::model::boat::InVehicle;
    let aboard = world
        .objects
        .get_component::<InVehicle>(&object_id)
        .is_some_and(|v| v.boat_object_id == boat_id);
    if !aboard {
        return;
    }
    // `setInVehiclePosition` — the deck spot relative to the boat.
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

/// The world coordinates of any object carrying a [`Position`], or `None` if
/// it has despawned.
///
/// Delegates to the geo layer's own accessor so there is exactly one
/// implementation; `crate::geo` cannot depend on `game_loop`, so the
/// definition has to live down there.
pub(crate) fn pos_of(world: &World, object_id: i32) -> Option<(i32, i32, i32)> {
    crate::geo::distance::position_of(world, object_id)
}

/// Java `Creature.setXYZ` — put an object at `(x, y, z)` by writing its
/// [`Position`] outright.
///
/// **Teleport semantics, not movement.** This changes where the object *is* and
/// nothing else: no region re-index, no knownlist update, no packet. Every
/// caller pairs it with the rest — `set_player_region` /
/// `visibility::update_npc_region`, a `TeleportToLocation` or `FlyToLocation`
/// broadcast, sometimes an instance change — and dropping one of those is how
/// an object ends up visible to the wrong people or invisible to everyone.
/// [`crate::game_loop::space::position`] is where movement the world watches happen
/// lives.
///
/// A no-op for an object that has left the world.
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

/// [`set_position`] that also faces the object — Java's
/// `setXYZ` + `setHeading` pair, which the respawn and summon paths do
/// together because a creature placed without a heading faces due east.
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

/// Halt a creature mid-path and tell everyone where it stopped — Java
/// `Creature.stopMove` followed by the `StopMove` broadcast.
///
/// A walk that still waits for its path is dropped too. Nothing is sent for a
/// creature that isn't currently moving. Every intent that interrupts a walk
/// (attack, cast, sit, target change) opens with this.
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

/// The region cell an object is binned into, or `None` once it has left the
/// world.
///
/// The key for [`broadcast_near_region`] and the visibility grids — almost
/// every caller feeds the answer straight to one of those.
///
/// Distinct from [`crate::world::region_of`], which derives a region from raw
/// coordinates; this reads the cell the object is actually registered in.
pub(crate) fn region_cell_of(world: &World, object_id: i32) -> Option<(i32, i32)> {
    world
        .objects
        .get_component::<components::space::RegionCell>(&object_id)
        .map(|r| r.0)
}

/// The full [`Position`] component of an object — coordinates *and* heading —
/// or `None` once it has left the world.
///
/// [`pos_of`] is the same read narrowed to `(x, y, z)`; take this one where the
/// heading matters or the whole struct gets passed on.
pub(crate) fn maybe_position(world: &World, object_id: i32) -> Option<components::space::Position> {
    world
        .objects
        .get_component::<components::space::Position>(&object_id)
        .copied()
}

/// [`maybe_position`] for the call sites that hold something which cannot be
/// anywhere but in the world — panics rather than inventing an origin, because
/// a missing position there is a bug in the caller, not a despawn.
pub(crate) fn position(world: &World, object_id: i32) -> components::space::Position {
    maybe_position(world, object_id)
        .unwrap_or_else(|| panic!("object {} must have position", object_id))
}
