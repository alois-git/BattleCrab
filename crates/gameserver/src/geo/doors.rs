//! Door collision — the port of `DoorData.checkIfDoorsBetween`, the check
//! Java runs at the head of `GeoEngine.canSeeTarget` / `getValidLocation` /
//! `canMoveToTarget` (doors don't carve the geodata; every geo query just
//! also tests the segment against nearby closed doors' collision polygons).
//!
//! The grid lives *inside* [`super::GeoEngine`] like Java, so the path
//! worker's `canMoveToTarget` postfilter sees doors for free. Geometry is
//! registered once at boot (`&mut` before the engine is `Arc`-wrapped);
//! the only mutable state — each door's open flag — is an `AtomicBool` the
//! game thread flips through the shared handle (`set_open`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

/// One door's collision state (Java `Door`'s geometry accessors + `_open`).
pub struct DoorShape {
    pub door_id: i32,
    node_x: [i32; 4],
    node_y: [i32; 4],
    z_min: i32,
    z_max: i32,
    open: AtomicBool,
}

#[derive(Default)]
pub struct DoorGrid {
    doors: Vec<DoorShape>,
    by_id: HashMap<i32, u32>,
    /// Visibility-region cell (`world::REGION_SHIFT`) → door indexes. Doors
    /// register into their own cell *and* the 8 surrounding ones (Java
    /// `WorldRegion.addVisibleObject` pushes a door into every surrounding
    /// region's `_doors`), so a lookup at a segment's start cell finds every
    /// door near it.
    by_region: HashMap<(i32, i32), Vec<u32>>,
}

impl DoorGrid {
    pub fn is_empty(&self) -> bool {
        self.doors.is_empty()
    }

    /// Register a door's collision polygon (boot / tests; `&mut` — geometry
    /// is fixed once the engine is shared).
    pub fn register(
        &mut self,
        door_id: i32,
        node_x: [i32; 4],
        node_y: [i32; 4],
        z_min: i32,
        z_max: i32,
        open: bool,
    ) {
        let idx = self.doors.len() as u32;
        self.doors.push(DoorShape {
            door_id,
            node_x,
            node_y,
            z_min,
            z_max,
            open: AtomicBool::new(open),
        });
        self.by_id.insert(door_id, idx);
        let region = (
            (self.doors[idx as usize].node_x.iter().sum::<i32>() / 4) >> crate::world::REGION_SHIFT,
            (self.doors[idx as usize].node_y.iter().sum::<i32>() / 4) >> crate::world::REGION_SHIFT,
        );
        for dx in -1..=1 {
            for dy in -1..=1 {
                self.by_region
                    .entry((region.0 + dx, region.1 + dy))
                    .or_default()
                    .push(idx);
            }
        }
    }

    /// Flip a door's open state (game thread, through the shared engine).
    pub fn set_open(&self, door_id: i32, open: bool) {
        if let Some(&idx) = self.by_id.get(&door_id) {
            self.doors[idx as usize].open.store(open, Ordering::Relaxed);
        }
    }

    pub fn is_open(&self, door_id: i32) -> bool {
        self.by_id
            .get(&door_id)
            .is_some_and(|&idx| self.doors[idx as usize].open.load(Ordering::Relaxed))
    }

    /// Closed doors in the region of a point and the regions around it.
    fn closed_doors_near(&self, x: i32, y: i32) -> impl Iterator<Item = &DoorShape> {
        let region = (
            x >> crate::world::REGION_SHIFT,
            y >> crate::world::REGION_SHIFT,
        );
        self.by_region
            .get(&region)
            .into_iter()
            .flatten()
            .map(|&idx| &self.doors[idx as usize])
            .filter(|door| !door.open.load(Ordering::Relaxed))
    }

    /// Port of `DoorData.checkIfDoorsBetween` with `doubleFaceCheck`: a closed
    /// door blocks the sight when the line crosses two of its faces. One can see
    /// into a doorway, but not through it.
    pub fn is_sight_blocked(
        &self,
        (x, y, z): (i32, i32, i32),
        (tx, ty, tz): (i32, i32, i32),
    ) -> bool {
        self.closed_doors_near(x, y).any(|door| {
            crossed_edges(&door.node_x, &door.node_y, (x, y), (tx, ty))
                .filter(|share| {
                    let crossing_z = (z as f64 + share * (tz - z) as f64).round() as i32;
                    crossing_z > door.z_min && crossing_z < door.z_max
                })
                .count()
                >= 2
        })
    }

    /// The official rule for a walk: a closed door blocks when the line crosses
    /// its outline and the walker starts at about the height of the door.
    pub fn is_walk_blocked(&self, (x, y, z): (i32, i32, i32), to: (i32, i32)) -> bool {
        self.closed_doors_near(x, y).any(|door| {
            door.is_at_walking_height(z)
                && crossed_edges(&door.node_x, &door.node_y, (x, y), to)
                    .next()
                    .is_some()
        })
    }

    /// How much of a walk (0 to 1) is left before the first closed door, or `None`
    /// when no door is in the way.
    pub fn walk_share_before_door(
        &self,
        (x, y, z): (i32, i32, i32),
        to: (i32, i32),
    ) -> Option<f64> {
        self.closed_doors_near(x, y)
            .filter(|door| door.is_at_walking_height(z))
            .filter_map(|door| share_before_outline(&door.node_x, &door.node_y, (x, y), to))
            .min_by(f64::total_cmp)
    }

    /// The closed doors that a path starting at `start` must go round, among
    /// those inside a box in world coordinates.
    pub fn path_obstacles(
        &self,
        start: (i32, i32),
        (min_x, min_y): (i32, i32),
        (max_x, max_y): (i32, i32),
    ) -> Vec<PathObstacle> {
        self.doors
            .iter()
            .filter(|door| !door.open.load(Ordering::Relaxed))
            .filter(|door| {
                door.node_x.iter().any(|x| (min_x..=max_x).contains(x))
                    && door.node_y.iter().any(|y| (min_y..=max_y).contains(y))
            })
            .map(|door| PathObstacle::new(door, start))
            .collect()
    }
}

impl DoorShape {
    fn is_at_walking_height(&self, z: i32) -> bool {
        is_at_walking_height(z, self.z_min, self.z_max)
    }
}

fn is_at_walking_height(z: i32, door_bottom_z: i32, door_top_z: i32) -> bool {
    (door_bottom_z - 100..=door_top_z - 40).contains(&z)
}

/// A closed door as the path search sees it.
///
/// Its outline is one geodata cell larger on each side, as in CT_0
/// `PathBlocker`. Otherwise a path could slip through the gap between the door
/// and the wall that holds it. A walker who stands closer than that would be
/// locked in, so the real outline is used for them.
pub struct PathObstacle {
    node_x: [i32; 4],
    node_y: [i32; 4],
    z_min: i32,
    z_max: i32,
}

impl PathObstacle {
    const CLEARANCE: i32 = 16;

    fn new(door: &DoorShape, start: (i32, i32)) -> Self {
        let center_x = door.node_x.iter().sum::<i32>() / 4;
        let center_y = door.node_y.iter().sum::<i32>() / 4;
        let grow = |node: i32, center: i32| {
            if node >= center {
                node + Self::CLEARANCE
            } else {
                node - Self::CLEARANCE
            }
        };
        let grown_x = door.node_x.map(|x| grow(x, center_x));
        let grown_y = door.node_y.map(|y| grow(y, center_y));
        let (node_x, node_y) = if is_inside_outline(&grown_x, &grown_y, start) {
            (door.node_x, door.node_y)
        } else {
            (grown_x, grown_y)
        };
        Self {
            node_x,
            node_y,
            z_min: door.z_min,
            z_max: door.z_max,
        }
    }

    pub fn blocks_step(&self, (x, y, z): (i32, i32, i32), to: (i32, i32)) -> bool {
        is_at_walking_height(z, self.z_min, self.z_max)
            && crossed_edges(&self.node_x, &self.node_y, (x, y), to)
                .next()
                .is_some()
    }
}

/// The edges of an outline that a line crosses, each given as the share of the
/// line (0 to 1) at which it is crossed.
fn crossed_edges<'a>(
    node_x: &'a [i32; 4],
    node_y: &'a [i32; 4],
    (x, y): (i32, i32),
    (tx, ty): (i32, i32),
) -> impl Iterator<Item = f64> + 'a {
    (0..4usize).filter_map(move |i| {
        let j = (i + 1) % 4;
        // Segment-segment intersection via the two line-equation
        // multipliers (integer denominator like Java — 0 = parallel).
        let denominator = ((ty - y) as i64 * (node_x[i] - node_x[j]) as i64)
            - ((tx - x) as i64 * (node_y[i] - node_y[j]) as i64);
        if denominator == 0 {
            return None;
        }
        let share_of_line = (((node_x[j] - node_x[i]) as i64 * (y - node_y[i]) as i64)
            - ((node_y[j] - node_y[i]) as i64 * (x - node_x[i]) as i64))
            as f64
            / denominator as f64;
        let share_of_edge = (((tx - x) as i64 * (y - node_y[i]) as i64)
            - ((ty - y) as i64 * (x - node_x[i]) as i64)) as f64
            / denominator as f64;
        ((0.0..=1.0).contains(&share_of_line) && (0.0..=1.0).contains(&share_of_edge))
            .then_some(share_of_line)
    })
}

/// How much of a line (0 to 1) is left before it enters an outline.
pub fn share_before_outline(
    node_x: &[i32; 4],
    node_y: &[i32; 4],
    from: (i32, i32),
    to: (i32, i32),
) -> Option<f64> {
    crossed_edges(node_x, node_y, from, to).min_by(f64::total_cmp)
}

fn is_inside_outline(node_x: &[i32; 4], node_y: &[i32; 4], (x, y): (i32, i32)) -> bool {
    let sides = (0..4usize).map(|i| {
        let j = (i + 1) % 4;
        (node_x[j] - node_x[i]) as i64 * (y - node_y[i]) as i64
            - (node_y[j] - node_y[i]) as i64 * (x - node_x[i]) as i64
    });
    sides.clone().all(|side| side >= 0) || sides.clone().all(|side| side <= 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_with_door(open: bool) -> DoorGrid {
        let mut g = DoorGrid::default();
        // A door across the x axis: a thin wall segment from (100,-50) to
        // (100,50), z band [-100, 100].
        g.register(1, [98, 102, 102, 98], [-50, -50, 50, 50], -100, 100, open);
        g
    }

    #[test]
    fn closed_door_blocks_crossing_segment() {
        let g = grid_with_door(false);
        // Straight through the door plane (crosses both faces).
        assert!(g.is_walk_blocked((0, 0, 0), (200, 0)));
        assert!(g.is_sight_blocked((0, 0, 0), (200, 0, 0)));
        // Segment ending before the door.
        assert!(!g.is_walk_blocked((0, 0, 0), (90, 0)));
        // Segment passing beside the door.
        assert!(!g.is_walk_blocked((0, 100, 0), (200, 100)));
        // Above the door's z band.
        assert!(!g.is_walk_blocked((0, 0, 500), (200, 0)));
    }

    #[test]
    fn open_door_blocks_nothing_and_flag_flips() {
        let g = grid_with_door(true);
        assert!(!g.is_walk_blocked((0, 0, 0), (200, 0)));
        assert!(g.is_open(1));
        g.set_open(1, false);
        assert!(!g.is_open(1));
        assert!(g.is_walk_blocked((0, 0, 0), (200, 0)));
    }

    #[test]
    fn a_walk_cannot_enter_a_door_but_the_sight_can() {
        let g = grid_with_door(false);
        // A line that ends inside the door crosses only one face.
        assert!(g.is_walk_blocked((0, 0, 0), (100, 0)));
        assert!(!g.is_sight_blocked((0, 0, 0), (100, 0, 0)));
    }

    /// The door stands from z -100 to z 100.
    #[test]
    fn a_door_stops_walkers_from_a_little_below_to_near_its_top() {
        let g = grid_with_door(false);
        for (walker_z, is_blocked) in [
            (-201, false),
            (-200, true),
            (-100, true),
            (60, true),
            (61, false),
        ] {
            assert_eq!(
                g.is_walk_blocked((0, 0, walker_z), (200, 0)),
                is_blocked,
                "at z {walker_z}"
            );
        }
        assert!(!g.is_sight_blocked((0, 0, -150), (200, 0, -150)));
    }

    /// The engine-level wiring: a closed door blocks `can_see_target` /
    /// `can_move_to_target` and pins `get_valid_location` to the origin,
    /// even with no geodata loaded (`NullRegion` everywhere); opening it
    /// restores all three.
    #[test]
    fn geo_engine_queries_respect_doors() {
        let mut engine = crate::geo::GeoEngine::empty();
        engine
            .doors
            .register(7, [98, 102, 102, 98], [-50, -50, 50, 50], -100, 100, false);

        assert!(!engine.can_see_target(0, 0, 0, 200, 0, 0));
        assert!(!engine.can_move_to_target(0, 0, 0, 200, 0, 0));
        assert_eq!(engine.get_valid_location(0, 0, 0, 200, 0, 0), (0, 0, 0));

        engine.doors.set_open(7, true);
        assert!(engine.can_see_target(0, 0, 0, 200, 0, 0));
        assert!(engine.can_move_to_target(0, 0, 0, 200, 0, 0));
        assert_eq!(engine.get_valid_location(0, 0, 0, 200, 0, 0), (200, 0, 0));
    }
}
