//! Moves creatures. Each tick a creature goes along a straight line as far as its speed
//! allows. A route around obstacles is a list of such lines.

const TICKS_PER_SECOND: f64 = 10.0;

/// The rest of a route around obstacles.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoPath {
    /// The points of the route in world coordinates.
    pub points: Vec<(i32, i32, i32)>,
    /// Index of the point the current segment is heading to.
    pub index: usize,
    /// Where the player wanted to go. The last line of the route ends exactly here.
    pub accurate_tx: i32,
    pub accurate_ty: i32,
    /// Geo cell of the requested destination, for the "re-click on the cell
    /// we are already pathing to" ignore check.
    pub gtx: i32,
    pub gty: i32,
}

impl GeoPath {
    pub fn has_next(&self) -> bool {
        self.index != self.points.len() - 1
    }
}

/// A walk in progress. A creature that stands still has none.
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
    /// The tick up to which `travelled_distance` is counted.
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

/// The heading that points along this direction.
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

/// On which side of the target the attacker stands. Hits from the side and from behind are
/// stronger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Position {
    Front,
    Side,
    Back,
}

/// Compares the direction the target looks in with the direction of the attack. If they are
/// about the same, the attacker is behind the target.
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

/// Moves a creature as far as it gets at `speed` since the last update. Returns the new
/// position and whether it has arrived.
///
/// The speed is read at every tick, so a slow or haste works on a walk that has already
/// started. The creature arrives on the tick that brings it closest to the destination, so
/// up to half a step can be missing.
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
    /// The players who moved. Only for them the region and the zones must be checked again.
    pub moved_players: Vec<i32>,
    /// Creatures that started the next line of their route. The caller sends
    /// `MoveToLocation` for it.
    pub route_advanced: Vec<i32>,
    /// Creatures that reached their destination.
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

/// The place on the ground at the end of a step, or `None` without geodata there. The step is
/// followed cell by cell, so that the walker stays on the same floor.
fn place_on_ground_after_step(
    geo: &crate::geo::GeoEngine,
    from: (i32, i32, i32),
    (to_x, to_y): (i32, i32),
) -> Option<(i32, i32, i32)> {
    if !geo.has_geo(to_x, to_y) {
        return None;
    }
    let (dx, dy) = (to_x - from.0, to_y - from.1);
    let cell_count = (dx.abs().max(dy.abs()) / crate::geo::CELL_SIZE + 1) as i64;
    let mut place = from;
    for cell in 1..=cell_count {
        let x = from.0 + (dx as i64 * cell / cell_count) as i32;
        let y = from.1 + (dy as i64 * cell / cell_count) as i32;
        place = geo.place_after_step(place, (x, y));
    }
    Some(place)
}

/// Moves every walking creature by one tick (100 ms). Nothing is sent for a normal arrival,
/// because the client works it out itself.
///
/// A creature follows the height of the ground, and stops in front of a door that has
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
        let (mut x, mut y, mut z, done) = advance(&mut m.0, speed, now);
        if uses_geodata {
            if !is_flying && geo.doors.is_walk_blocked(from, (x, y)) {
                out.stopped_by_door.extend(object_id);
                return;
            }
            if !is_floating && let Some(place) = place_on_ground_after_step(geo, from, (x, y)) {
                (x, y, z) = place;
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

/// Starts the next line of the route. Returns `false` if the route is finished or the
/// creature can no longer move.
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
        ..MoveData::new(
            (pos.x, pos.y, pos.z),
            (dest_x, dest_y, dest_z),
            distance,
            now,
        )
    };
    if distance != 0.0 {
        pos.heading = calculate_heading(dx, dy);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::place_on_ground_after_step;
    use crate::geo::region::{Region, encode_cell};
    use crate::geo::{GeoEngine, NSWE_ALL, NSWE_EAST};

    const CELL_WITHOUT_UPPER_FLOOR: (i32, i32) = (4, 4);
    const LOWER_FLOOR_Z: i32 = -64;

    /// Two floors, at 0 and -64. One cell has only the lower one. `upper_exits` are the open
    /// sides of the upper floor.
    fn two_floors(upper_exits: u8) -> GeoEngine {
        let mut multilayer_block = vec![2u8];
        for cell in 0..64 {
            let mut layers = vec![encode_cell(0, upper_exits)];
            if (cell / 8, cell % 8) == CELL_WITHOUT_UPPER_FLOOR {
                layers.clear();
            }
            layers.push(encode_cell(LOWER_FLOOR_Z as i16, NSWE_ALL));
            multilayer_block.push(layers.len() as u8);
            for layer in layers {
                multilayer_block.extend(layer.to_le_bytes());
            }
        }
        let mut data = multilayer_block;
        for _ in 1..256 * 256 {
            data.extend([0u8, 0, 0]);
        }
        let mut geo = GeoEngine::empty();
        geo.set_region(11, 10, Region::from_owned(data).expect("a valid region"));
        geo
    }

    fn height_after_walking_east_over_the_cell(geo: &GeoEngine) -> i32 {
        let middle_of = |cell_x: i32| {
            (
                geo.get_world_x(11 * 2048 + cell_x),
                geo.get_world_y(10 * 2048 + CELL_WITHOUT_UPPER_FLOOR.1),
            )
        };
        let (from_x, from_y) = middle_of(3);
        place_on_ground_after_step(geo, (from_x, from_y, 0), middle_of(6))
            .expect("geodata")
            .2
    }

    #[test]
    fn a_walk_that_cuts_a_wall_corner_stays_on_its_floor() {
        let geo = two_floors(NSWE_ALL & !NSWE_EAST);
        assert_eq!(height_after_walking_east_over_the_cell(&geo), 0);
    }

    #[test]
    fn a_walk_that_is_interrupted_over_a_wall_corner_stands_beside_it() {
        let geo = two_floors(NSWE_ALL & !NSWE_EAST);
        let y = geo.get_world_y(10 * 2048 + CELL_WITHOUT_UPPER_FLOOR.1);
        let (before, over) = (
            geo.get_world_x(11 * 2048 + 3),
            geo.get_world_x(11 * 2048 + 4),
        );
        let (x, _, z) = place_on_ground_after_step(&geo, (before, y, 0), (over, y)).unwrap();
        assert_eq!((geo.get_geo_x(x), z), (11 * 2048 + 3, 0));
    }

    #[test]
    fn a_creature_in_the_air_comes_down_with_its_first_step() {
        let geo = two_floors(NSWE_ALL);
        let (x, y) = (geo.get_world_x(11 * 2048), geo.get_world_y(10 * 2048));
        assert_eq!(
            place_on_ground_after_step(&geo, (x, y, 200), (x + 5, y)),
            Some((x + 5, y, 0))
        );
    }

    #[test]
    fn a_walk_over_an_open_edge_goes_down() {
        let geo = two_floors(NSWE_ALL);
        assert_eq!(height_after_walking_east_over_the_cell(&geo), LOWER_FLOOR_Z);
    }
}
