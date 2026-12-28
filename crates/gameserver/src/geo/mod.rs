//! Port of `geoengine/GeoEngine` + `geoengine/geodata/GeoData` — geodata
//! loading from the stock `.l2j` region files and the position-validation
//! queries built on it (`canSeeTarget`, `canMoveToTarget`,
//! `getValidLocation`, spawn heights).
//!
//! Pathfinding (`CellPathFinding`) lives in [`path`] and runs on the
//! dedicated [`worker`] thread. Door collision lives in [`doors`] — closed
//! doors block LOS/movement via the segment checks Java runs at the head of
//! these queries (G12). Runtime NSWE editing (the `//geoenable*`/
//! `//geodisable*` admin commands) layers over the immutable regions through
//! the override map, and [`GeoEngine::save_region`] writes those edits back
//! out in the `.l2j` on-disk format. Not ported: fence checks (no fences
//! exist on the Rust side).

pub mod distance;
pub mod doors;
pub mod line;
pub mod path;
pub mod region;
pub mod worker;

use std::path::Path;

use line::LinePointIterator;
use region::{REGION_CELLS_X, REGION_CELLS_Y, Region};
use tracing::{info, warn};

/// `geodata/Cell` NSWE bits.
pub const NSWE_EAST: u8 = 1 << 0;
pub const NSWE_WEST: u8 = 1 << 1;
pub const NSWE_SOUTH: u8 = 1 << 2;
pub const NSWE_NORTH: u8 = 1 << 3;
pub const NSWE_NORTH_EAST: u8 = NSWE_NORTH | NSWE_EAST;
pub const NSWE_NORTH_WEST: u8 = NSWE_NORTH | NSWE_WEST;
pub const NSWE_SOUTH_EAST: u8 = NSWE_SOUTH | NSWE_EAST;
pub const NSWE_SOUTH_WEST: u8 = NSWE_SOUTH | NSWE_WEST;
pub const NSWE_ALL: u8 = NSWE_EAST | NSWE_WEST | NSWE_SOUTH | NSWE_NORTH;

/// `GeoData.WORLD_MIN_X/Y`: geo-grid origin. Note these are *not*
/// `World.WORLD_X/Y_MIN` — the geo grid is anchored at map tile (0,0)
/// (world tile numbering has tile 20 at world x=0), so a region file's
/// `x_y` filename equals `geoX / REGION_CELLS_X` directly.
pub const WORLD_MIN_X: i32 = -655360;
pub const WORLD_MIN_Y: i32 = -589824;

/// `GeoData.GEO_REGIONS_X/Y`.
const GEO_REGIONS_X: i32 = 32;
const GEO_REGIONS_Y: i32 = 32;
const GEO_REGIONS: usize = (GEO_REGIONS_X * GEO_REGIONS_Y) as usize;

/// `World.TILE_X_MIN..TILE_X_MAX` / `TILE_Y_MIN..TILE_Y_MAX` — the region
/// filename ranges scanned at load.
pub const TILE_X_MIN: i32 = 11;
pub const TILE_X_MAX: i32 = 28;
pub const TILE_Y_MIN: i32 = 10;
pub const TILE_Y_MAX: i32 = 26;

const EYE_HEIGHT: i32 = 40;
const EYE_GAP_UNDER_CEILING: i32 = 5;
const SIGHT_PROBE_DISTANCE: f64 = 64.0;
const SIGHT_PROBE_HEIGHT_ABOVE_EYES: f64 = 16.0;
const MAX_SIGHT_STEP_UP_HEIGHT: i32 = 32;
const SPAWN_Z_DELTA_LIMIT: i32 = 100;

pub struct GeoEngine {
    /// 32×32 grid; `None` = no geodata (Java `NullRegion`: everything passable
    /// and `worldZ` echoed back).
    regions: Vec<Option<Region>>,
    /// Door collision polygons + open flags (registered at boot before the
    /// engine is shared; open flags are atomics, flipped through `&self`).
    pub doors: doors::DoorGrid,
    /// Runtime NSWE edits (admin `//geoenable*`/`//geodisable*`), keyed by
    /// `(geo_x, geo_y, nearest_z)` → the cell's overridden NSWE bits. The base
    /// regions are immutable (mmap/shared), so edits layer on top here.
    /// [`has_overrides`](Self::has_overrides) gates the query hot path so an
    /// unedited engine never touches the lock.
    nswe_overrides: std::sync::RwLock<std::collections::HashMap<(i32, i32, i32), u8>>,
    has_overrides: std::sync::atomic::AtomicBool,
}

impl GeoEngine {
    /// No geodata at all — every query behaves like Java's `NullRegion`.
    pub fn empty() -> Self {
        Self {
            regions: (0..GEO_REGIONS).map(|_| None).collect(),
            doors: doors::DoorGrid::default(),
            nswe_overrides: std::sync::RwLock::new(std::collections::HashMap::new()),
            has_overrides: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// The effective NSWE bits of the cell nearest `world_z` (runtime override
    /// if edited, else the base region; `NSWE_ALL` on unloaded geodata).
    pub fn nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32) -> u8 {
        if self
            .has_overrides
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            let nz = self.get_nearest_z(geo_x, geo_y, world_z);
            if let Some(&ov) = self.nswe_overrides.read().unwrap().get(&(geo_x, geo_y, nz)) {
                return ov;
            }
        }
        self.region(geo_x, geo_y)
            .map_or(NSWE_ALL, |r| r.nearest_nswe(geo_x, geo_y, world_z))
    }

    /// Admin `//geoenable<dir>` — OR `nswe` into the nearest cell's flags.
    pub fn set_nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32, nswe: u8) {
        self.edit_nswe(geo_x, geo_y, world_z, |cur| cur | nswe);
    }

    /// Admin `//geodisable<dir>` — clear `nswe` from the nearest cell's flags.
    pub fn unset_nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32, nswe: u8) {
        self.edit_nswe(geo_x, geo_y, world_z, |cur| cur & !nswe);
    }

    fn edit_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32, f: impl FnOnce(u8) -> u8) {
        let cur = self.nearest_nswe(geo_x, geo_y, world_z);
        let nz = self.get_nearest_z(geo_x, geo_y, world_z);
        self.nswe_overrides
            .write()
            .unwrap()
            .insert((geo_x, geo_y, nz), f(cur));
        self.has_overrides
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Number of runtime NSWE edits currently applied (admin `//geosave`).
    pub fn override_count(&self) -> usize {
        self.nswe_overrides.read().unwrap().len()
    }

    /// The region-file tiles that carry geodata, in `x_y` order — Java's
    /// `//geosaveall` sweep, which walks every tile and skips `NullRegion`s.
    pub fn loaded_tiles(&self) -> Vec<(i32, i32)> {
        (0..GEO_REGIONS_X)
            .flat_map(|x| (0..GEO_REGIONS_Y).map(move |y| (x, y)))
            .filter(|&(x, y)| self.regions[(x * GEO_REGIONS_Y + y) as usize].is_some())
            .collect()
    }

    /// Java `Region.saveToFile` for one tile: write `{x}_{y}.l2j` into `dir`
    /// with this tile's runtime NSWE edits folded into the cells they changed.
    /// `None` when the tile has no geodata (Java's `NullRegion` branch —
    /// "Could not find region"), else whether the write succeeded.
    pub fn save_region(&self, tile_x: i32, tile_y: i32, dir: &Path) -> Option<bool> {
        // Out-of-grid tiles read as "no region", like `region()` — a GM standing
        // at an absurd coordinate must not index past the tile array.
        if !(0..GEO_REGIONS_X).contains(&tile_x) || !(0..GEO_REGIONS_Y).contains(&tile_y) {
            return None;
        }
        let region = self.regions[(tile_x * GEO_REGIONS_Y + tile_y) as usize].as_ref()?;
        let (min_x, min_y) = (tile_x * REGION_CELLS_X, tile_y * REGION_CELLS_Y);
        let edits: std::collections::HashMap<(i32, i32, i32), u8> = self
            .nswe_overrides
            .read()
            .unwrap()
            .iter()
            .filter(|((gx, gy, _), _)| {
                (min_x..min_x + REGION_CELLS_X).contains(gx)
                    && (min_y..min_y + REGION_CELLS_Y).contains(gy)
            })
            .map(|(&k, &v)| (k, v))
            .collect();
        Some(region.save_to_file(&dir.join(format!("{tile_x}_{tile_y}.l2j")), &edits))
    }

    /// Admin `//geomap` — the geodata tile (region file) coords a world position
    /// falls in, plus that tile's world bounds: `((tile_x, tile_y), (min_x,
    /// min_y), (max_x, max_y))`.
    pub fn geomap_tile(&self, world_x: i32, world_y: i32) -> ((i32, i32), (i32, i32), (i32, i32)) {
        let tile_x = self.get_geo_x(world_x) / REGION_CELLS_X;
        let tile_y = self.get_geo_y(world_y) / REGION_CELLS_Y;
        let (size_x, size_y) = (REGION_CELLS_X * 16, REGION_CELLS_Y * 16);
        let min_x = tile_x * size_x + WORLD_MIN_X;
        let min_y = tile_y * size_y + WORLD_MIN_Y;
        (
            (tile_x, tile_y),
            (min_x, min_y),
            (min_x + size_x - 1, min_y + size_y - 1),
        )
    }

    /// Java `GeoEngine()` constructor: scan `geodata_path` for
    /// `{regionX}_{regionY}.l2j` over the world's tile range and mmap each
    /// file found. A missing directory or file is not an error (regions
    /// simply stay `None`); a corrupt file is skipped with a warning.
    pub fn load(geodata_path: &Path) -> Self {
        let mut engine = Self::empty();
        let mut loaded = 0;
        for region_x in TILE_X_MIN..=TILE_X_MAX {
            for region_y in TILE_Y_MIN..=TILE_Y_MAX {
                let file = geodata_path.join(format!("{region_x}_{region_y}.l2j"));
                if !file.exists() {
                    continue;
                }
                match Region::load(&file) {
                    Ok(region) => {
                        engine.regions[(region_x * GEO_REGIONS_Y + region_y) as usize] =
                            Some(region);
                        loaded += 1;
                    }
                    Err(e) => warn!("GeoEngine: failed to load {}: {e}", file.display()),
                }
            }
        }
        info!("GeoEngine: Loaded {loaded} regions.");
        engine
    }

    /// Install a region directly (tests / geo editor).
    pub fn set_region(&mut self, region_x: i32, region_y: i32, region: Region) {
        self.regions[(region_x * GEO_REGIONS_Y + region_y) as usize] = Some(region);
    }

    fn region(&self, geo_x: i32, geo_y: i32) -> Option<&Region> {
        if geo_x < 0 || geo_y < 0 {
            return None;
        }
        let idx = (geo_x / REGION_CELLS_X) * GEO_REGIONS_Y + (geo_y / REGION_CELLS_Y);
        self.regions.get(idx as usize)?.as_ref()
    }

    // --- Coordinate transforms (`GeoData`) ---

    pub fn get_geo_x(&self, world_x: i32) -> i32 {
        (world_x - WORLD_MIN_X) / 16
    }

    pub fn get_geo_y(&self, world_y: i32) -> i32 {
        (world_y - WORLD_MIN_Y) / 16
    }

    pub fn get_world_x(&self, geo_x: i32) -> i32 {
        (geo_x * 16) + WORLD_MIN_X + 8
    }

    pub fn get_world_y(&self, geo_y: i32) -> i32 {
        (geo_y * 16) + WORLD_MIN_Y + 8
    }

    // --- Cell queries (`GeoData`, `NullRegion` behaviour when unloaded) ---

    pub fn has_geo_pos(&self, geo_x: i32, geo_y: i32) -> bool {
        self.region(geo_x, geo_y).is_some()
    }

    pub fn check_nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32, nswe: u8) -> bool {
        if self
            .has_overrides
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            let nz = self.get_nearest_z(geo_x, geo_y, world_z);
            if let Some(&ov) = self.nswe_overrides.read().unwrap().get(&(geo_x, geo_y, nz)) {
                return (ov & nswe) == nswe;
            }
        }
        self.region(geo_x, geo_y)
            .is_none_or(|r| r.check_nearest_nswe(geo_x, geo_y, world_z, nswe))
    }

    pub fn get_nearest_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        self.region(geo_x, geo_y)
            .map_or(world_z, |r| r.nearest_z(geo_x, geo_y, world_z))
    }

    pub fn get_next_lower_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        self.region(geo_x, geo_y)
            .map_or(world_z, |r| r.next_lower_z(geo_x, geo_y, world_z))
    }

    pub fn get_next_higher_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        self.region(geo_x, geo_y)
            .map_or(world_z, |r| r.next_higher_z(geo_x, geo_y, world_z))
    }

    /// Java `checkNearestNsweAntiCornerCut`: a diagonal step is allowed only
    /// when both cells beside it can also be crossed.
    pub fn check_nearest_nswe_anti_corner_cut(
        &self,
        geo_x: i32,
        geo_y: i32,
        world_z: i32,
        nswe: u8,
    ) -> bool {
        let mut can = true;
        if (nswe & NSWE_NORTH_EAST) == NSWE_NORTH_EAST {
            can = self.check_nearest_nswe(geo_x, geo_y - 1, world_z, NSWE_EAST)
                && self.check_nearest_nswe(geo_x + 1, geo_y, world_z, NSWE_NORTH);
        }
        if can && (nswe & NSWE_NORTH_WEST) == NSWE_NORTH_WEST {
            can = self.check_nearest_nswe(geo_x, geo_y - 1, world_z, NSWE_WEST)
                && self.check_nearest_nswe(geo_x - 1, geo_y, world_z, NSWE_NORTH);
        }
        if can && (nswe & NSWE_SOUTH_EAST) == NSWE_SOUTH_EAST {
            can = self.check_nearest_nswe(geo_x, geo_y + 1, world_z, NSWE_EAST)
                && self.check_nearest_nswe(geo_x + 1, geo_y, world_z, NSWE_SOUTH);
        }
        if can && (nswe & NSWE_SOUTH_WEST) == NSWE_SOUTH_WEST {
            can = self.check_nearest_nswe(geo_x, geo_y + 1, world_z, NSWE_WEST)
                && self.check_nearest_nswe(geo_x - 1, geo_y, world_z, NSWE_SOUTH);
        }
        can && self.check_nearest_nswe(geo_x, geo_y, world_z, nswe)
    }

    // --- World-coordinate helpers ---

    /// Java `hasGeo(x, y)`.
    pub fn has_geo(&self, world_x: i32, world_y: i32) -> bool {
        self.has_geo_pos(self.get_geo_x(world_x), self.get_geo_y(world_y))
    }

    /// Java `getHeight`: nearest geodata z at a world position.
    pub fn get_height(&self, world_x: i32, world_y: i32, world_z: i32) -> i32 {
        self.get_nearest_z(self.get_geo_x(world_x), self.get_geo_y(world_y), world_z)
    }

    /// Java `getSpawnHeight`: snap a spawn z down onto the geodata surface,
    /// unless it is implausibly far (> 100 units) from the requested z.
    pub fn get_spawn_height(&self, world_x: i32, world_y: i32, world_z: i32) -> i32 {
        let geo_x = self.get_geo_x(world_x);
        let geo_y = self.get_geo_y(world_y);
        if !self.has_geo_pos(geo_x, geo_y) {
            return world_z;
        }
        let next_lower_z = self.get_next_lower_z(geo_x, geo_y, world_z + 20);
        if (next_lower_z - world_z).abs() <= SPAWN_Z_DELTA_LIMIT {
            next_lower_z
        } else {
            world_z
        }
    }

    /// Port of `canSeeTarget`: is there a clear line of sight between two
    /// positions?
    ///
    /// Both ends are raised to eye level. A probe point is placed 64 units from
    /// the higher end, toward the lower one, and 16 units above the higher eyes.
    /// The probe must see both ends, and both ends must see the probe. Going
    /// through the probe is what lets a creature look over a small bump or down
    /// from a ledge. A closed door always blocks the sight. Fence checks are not
    /// ported, because this server has no fences.
    pub fn can_see_target(&self, x: i32, y: i32, z: i32, tx: i32, ty: i32, tz: i32) -> bool {
        !self.doors.is_sight_blocked((x, y, z), (tx, ty, tz))
            && self.is_terrain_transparent(x, y, z, tx, ty, tz)
    }

    /// The sight line of [`Self::can_see_target`], as if every door were open.
    pub fn is_terrain_transparent(
        &self,
        x: i32,
        y: i32,
        z: i32,
        tx: i32,
        ty: i32,
        tz: i32,
    ) -> bool {
        let (upper, lower) = if tz < z {
            ((x, y, z), (tx, ty, tz))
        } else {
            ((tx, ty, tz), (x, y, z))
        };
        let offset_x = (lower.0 - upper.0) as f64;
        let offset_y = (lower.1 - upper.1) as f64;
        let offset_z = (lower.2 - upper.2) as f64;
        if offset_x * offset_x + offset_y * offset_y + offset_z * offset_z < 0.5 {
            return true;
        }

        let horizontal_distance = (offset_x * offset_x + offset_y * offset_y).sqrt();
        let probe_ratio = if horizontal_distance > 0.0 {
            SIGHT_PROBE_DISTANCE.min(horizontal_distance) / horizontal_distance
        } else {
            0.0
        };
        let upper_eye = (upper.0 as f64, upper.1 as f64, self.eye_z(upper) as f64);
        let lower_eye = (lower.0 as f64, lower.1 as f64, self.eye_z(lower) as f64);
        let probe = (
            upper_eye.0 + offset_x * probe_ratio,
            upper_eye.1 + offset_y * probe_ratio,
            upper_eye.2 + SIGHT_PROBE_HEIGHT_ABOVE_EYES,
        );
        self.is_sight_line_clear(probe, upper_eye)
            && self.is_sight_line_clear(upper_eye, probe)
            && self.is_sight_line_clear(probe, lower_eye)
            && self.is_sight_line_clear(lower_eye, probe)
    }

    /// Port of `getVerticalLimit`: 40 units above the feet, but below the
    /// ceiling when there is a floor above, and never under the ground.
    fn eye_z(&self, (x, y, z): (i32, i32, i32)) -> i32 {
        let (geo_x, geo_y) = (self.get_geo_x(x), self.get_geo_y(y));
        let ceiling_z = self
            .region(geo_x, geo_y)
            .filter(|region| region.is_multilayer(geo_x, geo_y))
            .and_then(|region| region.upper_z(geo_x, geo_y, z + 1));
        match ceiling_z {
            Some(ceiling_z) => (ceiling_z - EYE_GAP_UNDER_CEILING)
                .min(z + EYE_HEIGHT)
                .max(self.get_base_z(geo_x, geo_y, z)),
            None => z + EYE_HEIGHT,
        }
    }

    /// Port of `checkSightLine`: follows the line cell by cell, and stops when
    /// the line goes under the ground or cannot enter the next cell.
    fn is_sight_line_clear(&self, from: (f64, f64, f64), to: (f64, f64, f64)) -> bool {
        let (dx, dy, dz) = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
        if dx * dx + dy * dy + dz * dz < 0.5 {
            return true;
        }
        let mut geo_x = self.get_geo_x(from.0 as i32);
        let mut geo_y = self.get_geo_y(from.1 as i32);
        let target_geo_x = self.get_geo_x(to.0 as i32);
        let target_geo_y = self.get_geo_y(to.1 as i32);
        let step_x = if geo_x < target_geo_x { 1 } else { -1 };
        let step_y = if geo_y < target_geo_y { 1 } else { -1 };
        let cells_x = (target_geo_x - geo_x).abs();
        let cells_y = (target_geo_y - geo_y).abs();
        let x_is_dominant = cells_y <= cells_x;
        let major = cells_x.max(cells_y);
        let minor = cells_x.min(cells_y);
        let step_z = if major > 0 { dz / major as f64 } else { dz };
        let mut sight_z = from.2;
        if major == 0 {
            return !self.is_under_ground(geo_x, geo_y, sight_z, step_z.abs());
        }

        let mut error = minor * 2 - major;
        let mut cell_z = self.get_base_z(geo_x, geo_y, from.2 as i32);
        for _ in 0..major {
            if self.is_under_ground(geo_x, geo_y, sight_z, step_z.abs()) {
                return false;
            }
            let here = (geo_x, geo_y, cell_z);
            let line_z = sight_z as i32;
            let beside_x = (geo_x + step_x, geo_y);
            let beside_y = (geo_x, geo_y + step_y);
            let (next_cell, next_z) = if error < 1 {
                error += minor * 2;
                let next_cell = if x_is_dominant { beside_x } else { beside_y };
                (next_cell, self.next_sight_z(here, next_cell, line_z))
            } else {
                error += (minor - major) * 2;
                let diagonal = (geo_x + step_x, geo_y + step_y);
                let through = |beside: (i32, i32)| {
                    let beside_z = self.next_sight_z(here, beside, line_z)?;
                    self.next_sight_z((beside.0, beside.1, beside_z), diagonal, line_z)
                };
                (diagonal, through(beside_x).or_else(|| through(beside_y)))
            };
            let Some(next_z) = next_z else {
                return false;
            };
            (geo_x, geo_y) = next_cell;
            cell_z = next_z;
            sight_z += step_z;
        }
        true
    }

    /// Port of `isUnderGround`. The ground is looked up one vertical step above
    /// the line, so a steep line cannot jump over a thin floor.
    fn is_under_ground(&self, geo_x: i32, geo_y: i32, sight_z: f64, step_height: f64) -> bool {
        if step_height <= 0.0 || !self.has_geo_pos(geo_x, geo_y) {
            return false;
        }
        let z = sight_z as i32;
        z < self.get_base_z(geo_x, geo_y, z + step_height as i32)
    }

    /// Port of `getNextSightZ`: the height of the next cell, or `None` when the
    /// sight cannot enter it. The sight may go down from a ledge that has no
    /// exit on that side, as long as one could climb back up.
    fn next_sight_z(&self, from: (i32, i32, i32), to: (i32, i32), sight_z: i32) -> Option<i32> {
        self.next_cell_z(from, to, sight_z).or_else(|| {
            let base_z = self.get_base_z(to.0, to.1, sight_z);
            let steps_back = sight_z >= base_z
                && self.next_cell_z((to.0, to.1, base_z), (from.0, from.1), base_z) == Some(from.2);
            steps_back.then_some(base_z)
        })
    }

    /// Port of `getNextCellZ`: an open side leads to the ground of the next
    /// cell. A closed side can only be passed by a step of at most 32 units up.
    fn next_cell_z(&self, from: (i32, i32, i32), to: (i32, i32), z: i32) -> Option<i32> {
        let direction = compute_nswe(from.0, from.1, to.0, to.1);
        if self.check_nearest_nswe(from.0, from.1, from.2, direction) {
            return Some(self.get_base_z(to.0, to.1, z));
        }
        let upper_z = match self.region(to.0, to.1) {
            Some(region) => region.upper_z(to.0, to.1, z)?,
            None => z,
        };
        (upper_z <= z + MAX_SIGHT_STEP_UP_HEIGHT).then_some(upper_z)
    }

    /// Port of `getBaseZ`: the ground under a height.
    fn get_base_z(&self, geo_x: i32, geo_y: i32, z: i32) -> i32 {
        self.region(geo_x, geo_y)
            .map_or(z, |region| region.base_z(geo_x, geo_y, z))
    }

    /// Java `getValidLocation` (fence checks omitted — none exist yet):
    /// walk the cell line towards the destination and return the last
    /// walkable location — the destination itself if nothing blocks. A
    /// closed door across the line keeps the mover at the origin.
    pub fn get_valid_location(
        &self,
        x: i32,
        y: i32,
        z: i32,
        tx: i32,
        ty: i32,
        tz: i32,
    ) -> (i32, i32, i32) {
        let geo_x = self.get_geo_x(x);
        let geo_y = self.get_geo_y(y);
        let nearest_from_z = self.get_nearest_z(geo_x, geo_y, z);
        let t_geo_x = self.get_geo_x(tx);
        let t_geo_y = self.get_geo_y(ty);
        let nearest_to_z = self.get_nearest_z(t_geo_x, t_geo_y, tz);

        if self
            .doors
            .is_walk_blocked((x, y, nearest_from_z), (tx, ty))
        {
            return (x, y, self.get_height(x, y, nearest_from_z));
        }

        let mut line = LinePointIterator::new(geo_x, geo_y, t_geo_x, t_geo_y);
        line.advance(); // first point is our own cell
        let mut prev_x = line.x();
        let mut prev_y = line.y();
        let mut prev_z = nearest_from_z;

        while line.advance() {
            let cur_x = line.x();
            let cur_y = line.y();
            let cur_z = self.get_nearest_z(cur_x, cur_y, prev_z);
            if self.has_geo_pos(prev_x, prev_y)
                && !self.check_nearest_nswe_anti_corner_cut(
                    prev_x,
                    prev_y,
                    prev_z,
                    compute_nswe(prev_x, prev_y, cur_x, cur_y),
                )
            {
                // Can't continue — return the last walkable cell.
                return (self.get_world_x(prev_x), self.get_world_y(prev_y), prev_z);
            }
            prev_x = cur_x;
            prev_y = cur_y;
            prev_z = cur_z;
        }
        if self.has_geo_pos(prev_x, prev_y) && prev_z != nearest_to_z {
            // Different floor reached than requested — stay at the origin.
            (x, y, nearest_from_z)
        } else {
            (tx, ty, nearest_to_z)
        }
    }

    /// Java `canMoveToTarget` (fence checks omitted): can a character walk
    /// the straight cell line from one location to the other? Closed doors
    /// block (this is also the path worker's postfilter, so routes never
    /// thread a closed door).
    pub fn can_move_to_target(&self, x: i32, y: i32, z: i32, tx: i32, ty: i32, tz: i32) -> bool {
        let geo_x = self.get_geo_x(x);
        let geo_y = self.get_geo_y(y);
        let nearest_from_z = self.get_nearest_z(geo_x, geo_y, z);
        let t_geo_x = self.get_geo_x(tx);
        let t_geo_y = self.get_geo_y(ty);
        let nearest_to_z = self.get_nearest_z(t_geo_x, t_geo_y, tz);

        if self
            .doors
            .is_walk_blocked((x, y, nearest_from_z), (tx, ty))
        {
            return false;
        }

        let mut line = LinePointIterator::new(geo_x, geo_y, t_geo_x, t_geo_y);
        line.advance();
        let mut prev_x = line.x();
        let mut prev_y = line.y();
        let mut prev_z = nearest_from_z;

        while line.advance() {
            let cur_x = line.x();
            let cur_y = line.y();
            let cur_z = self.get_nearest_z(cur_x, cur_y, prev_z);
            if self.has_geo_pos(prev_x, prev_y)
                && !self.check_nearest_nswe_anti_corner_cut(
                    prev_x,
                    prev_y,
                    prev_z,
                    compute_nswe(prev_x, prev_y, cur_x, cur_y),
                )
            {
                return false;
            }
            prev_x = cur_x;
            prev_y = cur_y;
            prev_z = cur_z;
        }
        !self.has_geo_pos(prev_x, prev_y) || prev_z == nearest_to_z
    }
}

/// Java `GeoUtils.computeNswe` — the direction mask of a single-cell step.
/// Callers never pass identical points (the 2D iterator always advances an
/// axis; the LOS loop skips z-only steps).
fn compute_nswe(last_x: i32, last_y: i32, x: i32, y: i32) -> u8 {
    use std::cmp::Ordering::*;
    match (x.cmp(&last_x), y.cmp(&last_y)) {
        (Greater, Greater) => NSWE_SOUTH_EAST,
        (Greater, Less) => NSWE_NORTH_EAST,
        (Greater, Equal) => NSWE_EAST,
        (Less, Greater) => NSWE_SOUTH_WEST,
        (Less, Less) => NSWE_NORTH_WEST,
        (Less, Equal) => NSWE_WEST,
        (Equal, Greater) => NSWE_SOUTH,
        (Equal, Less) => NSWE_NORTH,
        (Equal, Equal) => unreachable!("computeNswe called with identical points"),
    }
}

/// Build an all-complex synthetic region where each cell's (height, nswe)
/// comes from `f(geo_x_in_region, geo_y_in_region)`. Test/tooling helper —
/// production regions come from `Region::load`.
pub fn synthetic_region(f: impl Fn(i32, i32) -> (i16, u8)) -> Region {
    use region::encode_cell;
    let mut img =
        Vec::with_capacity(region::REGION_BLOCKS as usize * (1 + region::BLOCK_CELLS as usize * 2));
    for bx in 0..region::REGION_BLOCKS_X {
        for by in 0..region::REGION_BLOCKS_Y {
            img.push(1u8); // complex
            for cx in 0..region::BLOCK_CELLS_X {
                for cy in 0..region::BLOCK_CELLS_Y {
                    let (h, nswe) = f(bx * 8 + cx, by * 8 + cy);
                    img.extend_from_slice(&encode_cell(h, nswe).to_le_bytes());
                }
            }
        }
    }
    Region::from_owned(img).expect("synthetic region image is well-formed")
}

/// The wall terrain three test modules build for [`synthetic_region`]: cell
/// column x = 10 is a 200-unit wall with no exits, the approach column x = 9 is
/// walkable but cannot be stepped out of eastward, everything else is open
/// ground.
///
/// LOS ([`GeoEngine::can_see_target`]), pathfinding ([`path::find_path`]) and
/// the game-loop aggro tests each need this same obstacle, and a wall is only a
/// wall if all three agree on its shape — a stray `NSWE_EAST` in one copy turns
/// that module's "blocked" assertion into a tautology.
pub fn wall_column(x: i32, _y: i32) -> (i16, u8) {
    if x == 10 {
        (200, 0) // the wall itself: 200 units high, no exits
    } else if x == 9 {
        (0, NSWE_ALL & !NSWE_EAST) // ground before it: can't step east
    } else {
        (0, NSWE_ALL)
    }
}

/// [`wall_column`] lowered to a 32-unit fence. A creature west of it sees over it
/// but cannot walk through it. The top of the fence has exits, as in real
/// geodata, because one can step down from it.
pub fn fence_column(x: i32, y: i32) -> (i16, u8) {
    match wall_column(x, y) {
        (200, _) => (32, NSWE_ALL),
        cell => cell,
    }
}

/// [`wall_column`] pierced by an open doorway over the local cell rows in
/// `gap` — the classic walk-around case for the path search, which must find
/// the gap instead of the blocked straight line.
///
/// Callers pick the rows: the scene has to sit far from the region edges,
/// because cells outside a loaded region are fully passable (Java
/// `NullRegion`) and a wall near an edge can be legally skirted through the
/// void rather than through the gap under test.
pub fn wall_column_with_gap(gap: std::ops::Range<i32>) -> impl Fn(i32, i32) -> (i16, u8) {
    move |x, y| {
        if gap.contains(&y) {
            (0, NSWE_ALL) // the doorway: open ground straight through
        } else {
            wall_column(x, y)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Region (11, 10) — the world's lowest tile — so local cell (0,0) is at
    /// geo (11*2048, 10*2048).
    const BASE_GEO_X: i32 = 11 * REGION_CELLS_X;
    const BASE_GEO_Y: i32 = 10 * REGION_CELLS_Y;

    fn engine_with(f: impl Fn(i32, i32) -> (i16, u8)) -> GeoEngine {
        let mut engine = GeoEngine::empty();
        engine.set_region(11, 10, synthetic_region(f));
        engine
    }

    /// World coords of the centre of local cell (cx, cy) of the test region.
    fn world(g: &GeoEngine, cx: i32, cy: i32) -> (i32, i32) {
        (
            g.get_world_x(BASE_GEO_X + cx),
            g.get_world_y(BASE_GEO_Y + cy),
        )
    }

    /// Runtime NSWE edits (admin `//geodisable*`/`//geoenable*`) layer over the
    /// immutable base region and change what `check_nearest_nswe` reports — so a
    /// disabled direction actually blocks movement.
    #[test]
    fn runtime_nswe_override_edits_passability() {
        let g = engine_with(|_, _| (0, NSWE_ALL));
        let (gx, gy, z) = (BASE_GEO_X + 5, BASE_GEO_Y + 5, 0);
        assert!(g.has_geo_pos(gx, gy));
        assert!(
            g.check_nearest_nswe(gx, gy, z, NSWE_NORTH),
            "open before edit"
        );

        g.unset_nearest_nswe(gx, gy, z, NSWE_NORTH);
        assert!(
            !g.check_nearest_nswe(gx, gy, z, NSWE_NORTH),
            "north blocked after //geodisablenorth"
        );
        assert!(
            g.check_nearest_nswe(gx, gy, z, NSWE_SOUTH),
            "other directions untouched"
        );
        assert_eq!(g.override_count(), 1, "one cell edited");

        g.set_nearest_nswe(gx, gy, z, NSWE_NORTH);
        assert!(
            g.check_nearest_nswe(gx, gy, z, NSWE_NORTH),
            "north re-enabled after //geoenablenorth"
        );

        // An unedited cell still reads from the base region (no override lookup
        // false-positives).
        assert!(
            g.check_nearest_nswe(gx + 1, gy, z, NSWE_ALL),
            "neighbour cell unaffected"
        );
    }

    #[test]
    fn coordinate_transforms_round_trip() {
        let g = GeoEngine::empty();
        // Giran: 82698, 148638 → region file 22_22 (world tile 20_18 is the
        // grid origin; 82698 >> 15 = 2 tiles east, 148638 >> 15 = 4 south).
        let gx = g.get_geo_x(82698);
        let gy = g.get_geo_y(148638);
        assert_eq!(gx / REGION_CELLS_X, 22);
        assert_eq!(gy / REGION_CELLS_Y, 22);
        // World→geo→world lands on the cell centre, within one cell (16 units).
        assert!((g.get_world_x(gx) - 82698).abs() <= 16);
        assert!((g.get_world_y(gy) - 148638).abs() <= 16);
    }

    /// Loads the real datapack geodata (mmap, so cheap) and sanity-checks
    /// queries around Giran against known world geometry — same "test against
    /// the real dist files" convention as the item/skill loaders.
    #[test]
    fn loads_real_dist_geodata() {
        let path = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/data/geodata"
        ));
        let g = GeoEngine::load(path);
        // Giran town square: ground height must be within a step of retail z.
        assert!(
            g.has_geo(82698, 148638),
            "Giran region 22_22 should be loaded"
        );
        let height = g.get_height(82698, 148638, -3473);
        assert!((height - -3473).abs() <= 32, "Giran ground z, got {height}");
        // Open square: adjacent points see each other and are walkable.
        assert!(g.can_see_target(82698, 148638, height, 82900, 148700, height));
        assert!(g.can_move_to_target(82698, 148638, height, 82900, 148700, height));
        // Spawn snapping pulls a mid-air z back to the ground.
        assert_eq!(g.get_spawn_height(82698, 148638, height + 60), height);
    }

    /// A wall column (tall, non-enterable, approach cells blocked east) must
    /// stop both sight and movement; `get_valid_location` walks up to it.
    #[test]
    fn wall_blocks_los_and_movement() {
        let g = engine_with(wall_column);
        let (x0, y0) = world(&g, 5, 5);
        let (x1, y1) = world(&g, 15, 5);
        assert!(
            !g.can_see_target(x0, y0, 0, x1, y1, 0),
            "wall must block LOS"
        );
        assert!(!g.can_move_to_target(x0, y0, 0, x1, y1, 0));
        // Last walkable cell before the wall is x = 9.
        let (vx, vy, vz) = g.get_valid_location(x0, y0, 0, x1, y1, 0);
        assert_eq!((vx, vy, vz), (g.get_world_x(BASE_GEO_X + 9), y0, 0));
        // Same side of the wall: everything passes.
        let (x2, y2) = world(&g, 8, 5);
        assert!(g.can_see_target(x0, y0, 0, x2, y2, 0));
        assert!(g.can_move_to_target(x0, y0, 0, x2, y2, 0));
        assert_eq!(g.get_valid_location(x0, y0, 0, x2, y2, 0), (x2, y2, 0));
    }

    /// A low fence can be seen over but not walked through.
    #[test]
    fn low_fence_allows_sight_but_not_movement() {
        let g = engine_with(fence_column);
        let (x0, y0) = world(&g, 5, 5);
        let (x1, y1) = world(&g, 15, 5);
        assert!(g.can_see_target(x0, y0, 0, x1, y1, 0), "sees over it");
        assert!(!g.can_move_to_target(x0, y0, 0, x1, y1, 0));
    }

    /// A step to the north-west passes between the cell to the north and the
    /// cell to the west. A wall on the west cell must stop it.
    #[test]
    fn north_west_step_is_blocked_by_a_wall_on_the_west_cell() {
        let g = engine_with(|x, y| match (x, y) {
            (9, 10) => (0, NSWE_ALL & !NSWE_NORTH),
            _ => (0, NSWE_ALL),
        });
        let (from_x, from_y) = world(&g, 10, 10);
        let (to_x, to_y) = world(&g, 9, 9);
        assert!(!g.can_move_to_target(from_x, from_y, 0, to_x, to_y, 0));
        assert_eq!(
            g.get_valid_location(from_x, from_y, 0, to_x, to_y, 0),
            (from_x, from_y, 0)
        );
        let (north_x, north_y) = world(&g, 10, 9);
        assert!(g.can_move_to_target(from_x, from_y, 0, north_x, north_y, 0));
    }

    /// Two creatures stand on flat ground with a block between them. They see
    /// over a block of 32 units, which is below their eyes, but not over one of
    /// 120 units.
    #[test]
    fn standing_creatures_see_from_eye_level() {
        let block_height = |height| {
            engine_with(move |x, _| match x {
                7 => (height, NSWE_ALL),
                6 | 8 => (0, NSWE_ALL & !(NSWE_EAST | NSWE_WEST)),
                _ => (0, NSWE_ALL),
            })
        };
        let sees_over = |height| {
            let g = block_height(height);
            let (x0, y0) = world(&g, 4, 5);
            let (x1, y1) = world(&g, 15, 5);
            g.can_see_target(x0, y0, 0, x1, y1, 0)
        };
        assert!(sees_over(32));
        assert!(!sees_over(120));
    }

    /// A creature on a ledge sees the one below it, although the ledge has no
    /// exit on that side.
    #[test]
    fn a_creature_on_a_ledge_sees_the_ground_below() {
        let g = engine_with(|x, _| {
            if x < 8 {
                (160, if x == 7 { NSWE_ALL & !NSWE_EAST } else { NSWE_ALL })
            } else {
                (0, NSWE_ALL)
            }
        });
        let (x0, y0) = world(&g, 7, 5);
        let (x1, y1) = world(&g, 14, 5);
        assert!(g.can_see_target(x0, y0, 160, x1, y1, 0));
        assert!(g.can_see_target(x1, y1, 0, x0, y0, 160));
    }

    /// Places where the old sight check refused a target that CT_0 and the
    /// official server both see.
    #[test]
    fn real_hillsides_do_not_hide_a_target() {
        let g = GeoEngine::load(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/data/geodata"
        )));
        for (from, to) in [
            ((16904, 142984, -2720), (17144, 143112, -2904)),
            ((-9304, 175576, -4016), (-9080, 175608, -4112)),
            ((50552, 141800, -2992), (50312, 141880, -3712)),
            ((4792, 126008, -3576), (4632, 126200, -3640)),
        ] {
            assert!(
                g.can_see_target(from.0, from.1, from.2, to.0, to.1, to.2),
                "{from:?} should see {to:?}"
            );
        }
    }

    #[test]
    fn empty_engine_behaves_like_null_region() {
        let g = GeoEngine::empty();
        assert!(!g.has_geo(82698, 148638));
        assert_eq!(g.get_height(82698, 148638, -3473), -3473);
        assert!(g.can_see_target(0, 0, 0, 5000, 5000, 500));
        assert!(g.can_move_to_target(0, 0, 0, 5000, 5000, 500));
        assert_eq!(
            g.get_valid_location(0, 0, 0, 5000, 5000, 500),
            (5000, 5000, 500)
        );
        assert_eq!(g.get_spawn_height(82698, 148638, -3473), -3473);
    }
}
