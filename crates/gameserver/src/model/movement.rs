//! Port of `Creature.MoveData`/`Creature.updatePosition`: each tick moves the
//! creature along a straight line by the distance it covers at its current
//! speed, plus multi-segment route following when the move carries a geodata
//! path (`geoPath`/`onGeodataPathIndex`/`moveToNextRoutePoint`). Java's
//! `disregardingGeodata` flag has no equivalent — the conditions it tracks
//! (inactive region, flying, water, vehicles) don't exist yet.

const TICKS_PER_SECOND: f64 = 10.0;

/// The geodata route attached to a pathfound move — Java `MoveData.geoPath` +
/// `onGeodataPathIndex`/`geoPathAccurateTx`/`geoPathAccurateTy`/`geoPathGtx`/
/// `geoPathGty` flattened into one struct (present ⇔ the Java index != -1).
#[derive(Debug, Clone, PartialEq)]
pub struct GeoPath {
    /// Route points in world coordinates (`CellPathFinding.findPath` output).
    pub points: Vec<(i32, i32, i32)>,
    /// Index of the point the current segment is heading to.
    pub index: usize,
    /// The player-requested destination — the final segment aims here rather
    /// than at the last cell-centre route point.
    pub accurate_tx: i32,
    pub accurate_ty: i32,
    /// Geo cell of the requested destination, for the "re-click on the cell
    /// we are already pathing to" ignore check.
    pub gtx: i32,
    pub gty: i32,
}

impl GeoPath {
    /// Java `isOnGeodataPath()`: false once the final route point is the
    /// active segment — arrival there ends the move.
    pub fn has_next(&self) -> bool {
        self.index != self.points.len() - 1
    }
}

/// Java `Creature.MoveData`. `Some` on the `Movement` component ⇔ the
/// creature is currently moving (mirrors Java's nullable `_move`).
#[derive(Debug, Clone, PartialEq)]
pub struct MoveData {
    pub start_x: i32,
    pub start_y: i32,
    pub start_z: i32,
    pub dest_x: i32,
    pub dest_y: i32,
    pub dest_z: i32,
    /// Length of the walk. It includes the height only for a creature that
    /// flies or swims.
    pub distance: f64,
    pub travelled_distance: f64,
    /// `world.tick` up to which `travelled_distance` is counted.
    pub last_update_tick: u64,
    /// The remaining pathfound route, `None` for plain straight moves.
    pub geo_path: Option<GeoPath>,
    /// Whether an NPC flies or swims on this walk. The state of a player is read
    /// at each step instead.
    pub npc_is_floating: bool,
}

impl MoveData {
    pub fn new(
        (start_x, start_y, start_z): (i32, i32, i32),
        (dest_x, dest_y, dest_z): (i32, i32, i32),
        distance: f64,
        now: u64,
    ) -> Self {
        Self {
            start_x,
            start_y,
            start_z,
            dest_x,
            dest_y,
            dest_z,
            distance,
            travelled_distance: 0.0,
            last_update_tick: now,
            geo_path: None,
            npc_is_floating: false,
        }
    }
}

/// How many ticks a walk takes at a steady speed (units per second).
pub fn walk_duration_ticks(distance: f64, speed: f64) -> u64 {
    ((TICKS_PER_SECOND * distance / speed).round() as u64).max(1)
}

/// Port of `Util.calculateHeadingFrom(double dx, double dy)`.
pub fn calculate_heading(dx: f64, dy: f64) -> i32 {
    let mut angle_target = dy.atan2(dx).to_degrees();
    if angle_target < 0.0 {
        angle_target += 360.0;
    }
    (angle_target * 182.044444444) as i32
}

/// How far apart two directions are, in degrees (0 to 180). The difference
/// wraps around 360°: directions of 350° and 10° are 20° apart.
pub fn angle_between_degrees(a_degrees: f64, b_degrees: f64) -> f64 {
    let difference = (a_degrees - b_degrees).abs() % 360.0;
    if difference > 180.0 {
        360.0 - difference
    } else {
        difference
    }
}

/// Port of `enums/Position` — where the attacker stands relative to the
/// target's facing (drives positional crit/hit bonuses and the proximity
/// damage bonus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Position {
    Front,
    Side,
    Back,
}

/// `Position.getPosition(from, to)`: compare the target's heading with the
/// from→to direction. `diff` near 0 (same facing, attacker behind) = BACK,
/// near 0x8000 (facing each other) = FRONT, the quarter-turn bands = SIDE.
pub fn get_position(from_x: i32, from_y: i32, to_x: i32, to_y: i32, to_heading: i32) -> Position {
    let heading_to = calculate_heading((to_x - from_x) as f64, (to_y - from_y) as f64);
    let diff = (to_heading - heading_to).abs();
    if (0x2000..=0x6000).contains(&diff) || ((diff - 0xA000) as u32 as u64) <= 0x4000 {
        Position::Side
    } else if ((diff - 0x2000) as u32 as u64) <= 0xC000 {
        Position::Front
    } else {
        Position::Back
    }
}

/// Moves one creature forward by what it covers at `speed` since the last
/// update. Returns its new position and whether it has arrived.
///
/// The speed is read again at each tick, so a slow or a haste changes the pace
/// of a walk that is already under way, without a jump in position. The creature
/// arrives on the tick that brings it closest to the destination, which is why
/// half a step may be missing.
fn advance(m: &mut MoveData, speed: f64, now: u64) -> (i32, i32, i32, bool) {
    let elapsed_ticks = now.saturating_sub(m.last_update_tick);
    m.last_update_tick = now;
    let step_distance = speed / TICKS_PER_SECOND;
    m.travelled_distance += step_distance * elapsed_ticks as f64;
    let has_arrived = elapsed_ticks > 0
        && (m.travelled_distance >= m.distance
            || m.travelled_distance + step_distance / 2.0 > m.distance);
    if has_arrived {
        return (m.dest_x, m.dest_y, m.dest_z, true);
    }
    let travelled_share = if m.distance > 0.0 {
        (m.travelled_distance / m.distance).min(1.0)
    } else {
        0.0
    };
    (
        m.start_x + ((m.dest_x - m.start_x) as f64 * travelled_share).round() as i32,
        m.start_y + ((m.dest_y - m.start_y) as f64 * travelled_share).round() as i32,
        m.start_z + ((m.dest_z - m.start_z) as f64 * travelled_share).round() as i32,
        false,
    )
}

/// What `tick` observed, so the caller can fire the follow-up packets/events.
#[derive(Debug, Default)]
pub struct TickOutcome {
    /// NPCs whose position changed (region re-index/visibility deltas).
    pub moved_npcs: Vec<i32>,
    /// Players whose position changed — the only players whose region/zone
    /// membership can have moved with it, so `visibility::movement_tick`
    /// revalidates exactly these instead of sweeping everyone online. Every
    /// *other* Position writer (teleports, respawn, slides) already calls
    /// `update_region`/`revalidate_zone` itself; the debug region-index check
    /// keeps that contract honest.
    pub moved_players: Vec<i32>,
    /// Movers that finished a route segment and started the next one — the
    /// caller broadcasts `MoveToLocation` for the new segment (Java
    /// `moveToNextRoutePoint` → `broadcastMoveToLocation`).
    pub route_advanced: Vec<i32>,
    /// Movers that reached their destination this tick — Java's
    /// `CreatureAI.onEvtArrived`. Only the `AI_INTENTION_MOVE_TO` → `ACTIVE`
    /// reset is ported off it (see `visibility::movement_tick`).
    pub arrived: Vec<i32>,
    /// Movers whose next step would go through a closed door. They stay where
    /// they are, and the caller ends their walk.
    pub stopped_by_door: Vec<i32>,
    /// How far down each walking player went in this step: (object id, height).
    /// Negative when going up.
    pub player_descents: Vec<(i32, i32)>,
}

/// A walk that stood still longer than this makes one long step, whose descent
/// says nothing about a fall.
const MAX_FALL_STEP_TICKS: u64 = 8;

/// The height of the ground at the end of a step, or `None` without geodata
/// there. The step is followed cell by cell, so that the walker stays on the
/// same floor.
fn ground_z_after_step(
    geo: &crate::geo::GeoEngine,
    (from_x, from_y, from_z): (i32, i32, i32),
    (to_x, to_y): (i32, i32),
) -> Option<i32> {
    const CELL_SIZE: i32 = 16;
    if !geo.has_geo(to_x, to_y) {
        return None;
    }
    let (dx, dy) = (to_x - from_x, to_y - from_y);
    let cell_count = (dx.abs().max(dy.abs()) / CELL_SIZE + 1) as i64;
    let mut z = from_z;
    for cell in 1..=cell_count {
        let x = from_x + (dx as i64 * cell / cell_count) as i32;
        let y = from_y + (dy as i64 * cell / cell_count) as i32;
        z = geo.get_height(x, y, z);
    }
    Some(z)
}

/// `Creature.updatePosition`: advance **every** mover — player or NPC — one
/// tick in a single presence-filtered sweep (only entities carrying
/// `Movement` are visited; arrivals are collected and their component
/// removed after the iteration). Called unconditionally every game-loop
/// iteration (100 ms), not gated like the slower fixed-rate systems —
/// movement must keep the server's authoritative position current.
/// A mover that finishes a segment of a geodata path advances to the next
/// route point instead of arriving (`Creature.moveToNextRoutePoint`: new
/// destination, heading updated); the
/// final segment aims at the accurate requested destination. Plain arrivals
/// need no broadcast — the client self-predicts.
///
/// A walker follows the ground of the geodata, and stops in front of a door that
/// closed on its way.
pub fn tick(world: &mut crate::world::World) -> TickOutcome {
    use crate::model::components::space::{Movement, Position};
    use crate::model::components::stats::Speeds;
    let now = world.tick;
    let mut out = TickOutcome::default();
    let mut arrived: Vec<i32> = Vec::new();
    let crate::world::World {
        objects,
        geo,
        data,
        path_finding,
        ..
    } = world;
    let uses_geodata = *path_finding > 0;
    objects.for_each_mut::<(
        &mut Movement,
        &mut Position,
        Option<&Speeds>,
        Option<&crate::model::Player>,
        Option<&crate::model::npc::Npc>,
    )>(|(mut m, mut pos, speeds, player, npc)| {
        let speed = speeds.map(Speeds::move_speed).unwrap_or(0.0);
        let object_id = player.map(|p| p.object_id).or(npc.map(|n| n.object_id));
        let elapsed_ticks = now.saturating_sub(m.0.last_update_tick);
        let is_flying = player.map_or(m.0.npc_is_floating, |p| p.is_flying());
        let is_floating = is_flying
            || (player.is_some()
                && speeds.is_some_and(|s| s.swimming)
                && !data.zone_data.in_castle_zone(pos.x, pos.y, pos.z));
        let from = (pos.x, pos.y, pos.z);
        let (x, y, mut z, done) = advance(&mut m.0, speed, now);
        if uses_geodata {
            if !is_flying && geo.doors.is_walk_blocked(from, (x, y)) {
                out.stopped_by_door.extend(object_id);
                return;
            }
            if !is_floating && let Some(ground_z) = ground_z_after_step(geo, from, (x, y)) {
                z = ground_z;
                if let Some(player) = player
                    && z != from.2
                    && elapsed_ticks <= MAX_FALL_STEP_TICKS
                {
                    out.player_descents.push((player.object_id, from.2 - z));
                }
            }
        }
        pos.x = x;
        pos.y = y;
        pos.z = z;
        if let Some(npc) = npc {
            out.moved_npcs.push(npc.object_id);
        }
        if let Some(player) = player {
            out.moved_players.push(player.object_id);
        }
        if done && let Some(id) = object_id {
            if advance_route(&mut m.0, &mut pos, speed, now) {
                out.route_advanced.push(id);
            } else {
                arrived.push(id);
            }
        }
    });
    for &id in &arrived {
        objects.remove_component::<Movement>(&id);
    }
    out.arrived = arrived;
    out
}

/// `Creature.moveToNextRoutePoint`, minus the packet send (the caller's job):
/// rewrite `m` in place for the next segment of its geodata path. Returns
/// false — final arrival — when there is no next route point or the mover
/// can no longer move (speed ≤ 0).
fn advance_route(
    m: &mut MoveData,
    pos: &mut crate::model::components::space::Position,
    speed: f64,
    now: u64,
) -> bool {
    let Some(path) = &mut m.geo_path else {
        return false;
    };
    if !path.has_next() || speed <= 0.0 {
        return false;
    }
    path.index += 1;
    // The last segment heads to the accurate (requested) destination, not
    // the cell-centre route point.
    let (dest_x, dest_y, dest_z) = if path.index == path.points.len() - 1 {
        (
            path.accurate_tx,
            path.accurate_ty,
            path.points[path.index].2,
        )
    } else {
        path.points[path.index]
    };
    let dx = (dest_x - pos.x) as f64;
    let dy = (dest_y - pos.y) as f64;
    let distance = (dx * dx + dy * dy).sqrt();
    let geo_path = m.geo_path.take();
    *m = MoveData {
        geo_path,
        ..MoveData::new((pos.x, pos.y, pos.z), (dest_x, dest_y, dest_z), distance, now)
    };
    if distance != 0.0 {
        pos.heading = calculate_heading(dx, dy);
    }
    true
}
