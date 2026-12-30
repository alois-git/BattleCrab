//! Where NPCs stand (`data/spawns/**/*.xml`): a fixed point or a random one inside a
//! territory, how many, and when they come back. [`crate::game_loop::boss_respawn`] saves
//! the respawn times of raid bosses.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;
use tracing::info;

pub const SPAWNS_DIR: &str = "data/spawns";

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SpawnTemplate {
    pub name: Option<String>,
    /// The path of the file below [`SPAWNS_DIR`], always with `/`. Shown to a GM who
    /// shift-clicks the NPC.
    pub file: String,
    /// The script that controls these spawns: `DayNightSpawns`, `NoRandomActivity` or
    /// `ClassMaster`.
    pub ai: Option<String>,
    /// Parameters for the script. Only `disableRandomWalk` and `disableRandomAnimation` of
    /// `NoRandomActivity` are used.
    pub parameters: std::collections::HashMap<String, String>,
    pub territories: Vec<Territory>,
    /// `<banned_territory>`: random spawn points never fall inside these.
    pub banned_territories: Vec<Territory>,
    pub groups: Vec<SpawnGroup>,
}

/// One `<group>` (or the implicit default group for bare `<npc>` children).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SpawnGroup {
    /// `dayTime` or `nightTime` for monsters that only appear then. Most groups have none.
    pub name: Option<String>,
    /// Whether the group appears at boot. If not, its script spawns it, as for monsters
    /// that only appear by day or by night.
    pub spawn_by_default: bool,
    /// `selection="random"`: only one of the group's lines is placed at a time,
    /// and a new one is drawn for every respawn.
    pub picks_one_line: bool,
    pub territories: Vec<Territory>,
    pub npcs: Vec<NpcSpawnDef>,
}

/// One `<npc>` line.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct NpcSpawnDef {
    pub npc_id: i32,
    pub count: i32,
    /// The fixed point, if `x`, `y` and `z` are all given. NPCs in a territory get a random
    /// heading instead.
    pub loc: Option<FixedLoc>,
    pub respawn_secs: i32,
    pub respawn_random_secs: i32,
    /// How far this monster follows a player, if it should differ from
    /// `AggroDistanceCheckRange`. 0 means the setting counts. It is never less than the
    /// monster's own walking radius.
    pub chase_range: i32,
    /// Whether HP, MP and the respawn time are saved in the table `npc_respawns` and
    /// survive a restart. Only raid bosses have it.
    pub db_save: bool,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct FixedLoc {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
}

/// An area in which NPCs appear at random points.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Territory {
    pub form: ZoneForm,
    pub min_z: i32,
    pub max_z: i32,
}

/// The three `ZoneForm` shapes (`ZoneNPoly`/`ZoneCuboid`/`ZoneCylinder`).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum ZoneForm {
    NPoly { xs: Vec<i32>, ys: Vec<i32> },
    Cuboid { x1: i32, x2: i32, y1: i32, y2: i32 },
    Cylinder { x: i32, y: i32, rad: i32 },
}

/// Makes a [`ZoneForm`] from the points in a spawn, zone or map region file. Returns `None`
/// if there are not enough points, for example fewer than three for a polygon.
///
/// The two corners of a cuboid can come in any order.
pub(crate) fn build_zone_form(
    shape: &str,
    xs: Vec<i32>,
    ys: Vec<i32>,
    rad: Option<i32>,
) -> Option<ZoneForm> {
    match shape {
        "Cuboid" if xs.len() >= 2 && ys.len() >= 2 => Some(ZoneForm::Cuboid {
            x1: xs[0].min(xs[1]),
            x2: xs[0].max(xs[1]),
            y1: ys[0].min(ys[1]),
            y2: ys[0].max(ys[1]),
        }),
        "Cylinder" if !xs.is_empty() && !ys.is_empty() => Some(ZoneForm::Cylinder {
            x: xs[0],
            y: ys[0],
            rad: rad.unwrap_or(0),
        }),
        _ if xs.len() >= 3 => Some(ZoneForm::NPoly { xs, ys }),
        _ => None,
    }
}

impl Territory {
    /// The smallest rectangle around the area.
    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        match &self.form {
            ZoneForm::NPoly { xs, ys } => (
                xs.iter().copied().min().unwrap_or(0),
                xs.iter().copied().max().unwrap_or(0),
                ys.iter().copied().min().unwrap_or(0),
                ys.iter().copied().max().unwrap_or(0),
            ),
            ZoneForm::Cuboid { x1, x2, y1, y2 } => (*x1, *x2, *y1, *y2),
            ZoneForm::Cylinder { x, y, rad } => (x - rad, x + rad, y - rad, y + rad),
        }
    }

    /// Whether the point is inside the shape and its height band.
    pub fn contains(&self, x: i32, y: i32, z: i32) -> bool {
        (self.min_z..=self.max_z).contains(&z) && self.contains_2d(x, y)
    }

    /// Whether the point is inside, without looking at the height. The caller checks that.
    pub fn contains_2d(&self, px: i32, py: i32) -> bool {
        match &self.form {
            ZoneForm::NPoly { xs, ys } => {
                // A point is inside if a line from it to one side crosses the border an odd
                // number of times.
                let (n, mut inside) = (xs.len(), false);
                let mut j = n - 1;
                for i in 0..n {
                    let (xi, yi) = (xs[i] as i64, ys[i] as i64);
                    let (xj, yj) = (xs[j] as i64, ys[j] as i64);
                    if ((yi > py as i64) != (yj > py as i64))
                        && ((px as i64 - xi) * (yj - yi) < (xj - xi) * (py as i64 - yi))
                            == (yj > yi)
                    {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            }
            ZoneForm::Cuboid { x1, x2, y1, y2 } => px >= *x1 && px <= *x2 && py >= *y1 && py <= *y2,
            ZoneForm::Cylinder { x, y, rad } => {
                let (dx, dy) = ((px - x) as i64, (py - y) as i64);
                dx * dx + dy * dy <= (*rad as i64) * (*rad as i64)
            }
        }
    }

    /// Whether the area and the rectangle overlap.
    pub fn intersects_rect(&self, (x1, x2): (i32, i32), (y1, y2): (i32, i32)) -> bool {
        match &self.form {
            ZoneForm::NPoly { xs, ys } => {
                let corner = |i: usize| (f64::from(xs[i]), f64::from(ys[i]));
                let rect_x = (f64::from(x1), f64::from(x2));
                let rect_y = (f64::from(y1), f64::from(y2));
                self.contains_2d(x1, y1)
                    || (0..xs.len()).any(|i| {
                        let next = (i + 1) % xs.len();
                        segment_crosses_rect(corner(i), corner(next), rect_x, rect_y)
                    })
            }
            ZoneForm::Cuboid {
                x1: left,
                x2: right,
                y1: top,
                y2: bottom,
            } => *left < x2 && *right > x1 && *top < y2 && *bottom > y1,
            ZoneForm::Cylinder { x, y, rad } => {
                let dx = i64::from(x - (*x).clamp(x1, x2));
                let dy = i64::from(y - (*y).clamp(y1, y2));
                dx * dx + dy * dy < i64::from(*rad) * i64::from(*rad)
            }
        }
    }

    /// The middle of the height range, from which the ground is searched.
    pub fn mid_z(&self) -> i32 {
        (self.min_z + self.max_z) / 2
    }

    /// The distance to the zone without the height. For a cuboid or a polygon it is the
    /// distance to the nearest corner and not to the nearest side, so a point next to a
    /// long wall counts as far away. This decides which castle is the nearest.
    pub fn distance_to_zone_2d(&self, px: i32, py: i32) -> f64 {
        let corner_dist = |cx: i32, cy: i32| {
            let (dx, dy) = ((cx - px) as f64, (cy - py) as f64);
            dx * dx + dy * dy
        };
        match &self.form {
            ZoneForm::NPoly { xs, ys } => xs
                .iter()
                .zip(ys)
                .map(|(&x, &y)| corner_dist(x, y))
                .fold(f64::INFINITY, f64::min)
                .sqrt(),
            ZoneForm::Cuboid { x1, x2, y1, y2 } => [
                corner_dist(*x1, *y1),
                corner_dist(*x1, *y2),
                corner_dist(*x2, *y1),
                corner_dist(*x2, *y2),
            ]
            .into_iter()
            .fold(f64::INFINITY, f64::min)
            .sqrt(),
            ZoneForm::Cylinder { x, y, rad } => {
                ((x - px) as f64).hypot((y - py) as f64) - *rad as f64
            }
        }
    }
}

/// Whether any part of the segment lies inside the rectangle, by clipping the
/// segment against each pair of sides.
fn segment_crosses_rect(
    from: (f64, f64),
    to: (f64, f64),
    rect_x: (f64, f64),
    rect_y: (f64, f64),
) -> bool {
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for (start, end, (low, high)) in [(from.0, to.0, rect_x), (from.1, to.1, rect_y)] {
        let length = end - start;
        if length == 0.0 {
            if start <= low || start >= high {
                return false;
            }
            continue;
        }
        let (at_low, at_high) = ((low - start) / length, (high - start) / length);
        enter = enter.max(at_low.min(at_high));
        leave = leave.min(at_low.max(at_high));
    }
    enter < leave
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SpawnData {
    pub spawns: Vec<SpawnTemplate>,
}

impl SpawnData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut spawns = Vec::new();
        let dir = std::path::PathBuf::from(format!("{file_path}{SPAWNS_DIR}"));
        for path in &xml::xml_files_under(&dir) {
            parse_file(path, &relative_spawn_path(&dir, path), &mut spawns);
        }
        info!(
            "SpawnData: Loaded {} spawns.",
            spawns.iter().map(Self::template_spawn_count).sum::<usize>()
        );
        Self { spawns }
    }

    /// The number of `<npc>` lines. One line can stand for several NPCs.
    fn template_spawn_count(t: &SpawnTemplate) -> usize {
        t.groups.iter().map(|g| g.npcs.len()).sum()
    }

    pub fn npc_line_count(&self) -> usize {
        self.spawns.iter().map(Self::template_spawn_count).sum()
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self { spawns: Vec::new() }
    }
}

/// The path below `data/spawns/`, with `/` on every system. A file outside this folder
/// keeps its full path.
fn relative_spawn_path(dir: &std::path::Path, path: &std::path::Path) -> String {
    path.strip_prefix(dir)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Parses a time such as `30sec`, `5min` or `2hour`.
pub fn parse_duration_secs(s: &str) -> Option<i32> {
    let split = s.find(|c: char| !c.is_ascii_digit())?;
    let value: i32 = s[..split].parse().ok()?;
    let mult = match s[split..].to_ascii_lowercase().as_str() {
        "sec" | "secs" => 1,
        "min" | "mins" => 60,
        "hour" | "hours" => 3600,
        "day" | "days" => 86400,
        _ => return None,
    };
    Some(value * mult)
}

fn parse_file(path: &std::path::Path, rel_path: &str, out: &mut Vec<SpawnTemplate>) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };

    let mut cur_spawn: Option<SpawnTemplate> = None;
    // The group that is being read. NPCs outside a `<group>` go into a default group.
    let mut cur_group: Option<SpawnGroup> = None;
    let mut default_group: Option<SpawnGroup> = None;
    let mut in_group = false;
    // <territories> scope: attach finished territories to the group when it's
    // open, else to the spawn template.
    let mut cur_territory: Option<PendingTerritory> = None;

    for event in xml::events(&content) {
        let (e, self_closing) = match event {
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::End(e) => {
                match e.name().as_ref() {
                    "spawn" => {
                        if let Some(mut s) = cur_spawn.take() {
                            if let Some(g) = default_group.take() {
                                s.groups.push(g);
                            }
                            out.push(s);
                        }
                    }
                    "group" => {
                        in_group = false;
                        if let (Some(s), Some(g)) = (cur_spawn.as_mut(), cur_group.take()) {
                            s.groups.push(g);
                        }
                    }
                    "territory" | "banned_territory" => finish_territory(
                        &mut cur_territory,
                        &mut cur_spawn,
                        &mut cur_group,
                        in_group,
                    ),
                    _ => {}
                }
                continue;
            }
            _ => continue,
        };

        match e.name().as_ref() {
            "spawn" => {
                cur_spawn = Some(SpawnTemplate {
                    name: attr_str(&e, "name"),
                    file: rel_path.to_string(),
                    ai: attr_str(&e, "ai"),
                    parameters: std::collections::HashMap::new(),
                    territories: Vec::new(),
                    banned_territories: Vec::new(),
                    groups: Vec::new(),
                });
            }
            "group" => {
                in_group = true;
                cur_group = Some(SpawnGroup {
                    name: attr_str(&e, "name"),
                    spawn_by_default: attr_str(&e, "spawnByDefault")
                        .map(|v| v != "false")
                        .unwrap_or(true),
                    picks_one_line: attr_str(&e, "selection").as_deref() == Some("random"),
                    territories: Vec::new(),
                    npcs: Vec::new(),
                });
            }
            tag @ ("territory" | "banned_territory") => {
                cur_territory = Some(PendingTerritory {
                    is_banned: tag == "banned_territory",
                    shape: attr_str(&e, "shape").unwrap_or_else(|| "NPoly".to_string()),
                    min_z: attr_i32(&e, "minZ").unwrap_or(0),
                    max_z: attr_i32(&e, "maxZ").unwrap_or(0),
                    rad: attr_i32(&e, "rad"),
                    xs: Vec::new(),
                    ys: Vec::new(),
                });
                if self_closing {
                    finish_territory(&mut cur_territory, &mut cur_spawn, &mut cur_group, in_group);
                }
            }
            // Parameters are only read on the spawn itself, not on a group.
            "param" => {
                if let (Some(sp), Some(name), Some(value)) = (
                    cur_spawn.as_mut(),
                    attr_str(&e, "name"),
                    attr_str(&e, "value"),
                ) {
                    sp.parameters.insert(name, value);
                }
            }
            "node" => {
                if let Some(t) = cur_territory.as_mut() {
                    t.xs.push(attr_i32(&e, "x").unwrap_or(0));
                    t.ys.push(attr_i32(&e, "y").unwrap_or(0));
                }
            }
            "npc" => {
                let Some(npc_id) = attr_i32(&e, "id") else {
                    continue;
                };
                let (x, y, z) = (attr_i32(&e, "x"), attr_i32(&e, "y"), attr_i32(&e, "z"));
                let loc = match (x, y, z) {
                    (Some(x), Some(y), Some(z)) => Some(FixedLoc {
                        x,
                        y,
                        z,
                        heading: attr_i32(&e, "heading").unwrap_or(0),
                    }),
                    _ => None,
                };
                let def = NpcSpawnDef {
                    npc_id,
                    count: attr_i32(&e, "count").unwrap_or(1),
                    loc,
                    respawn_secs: attr_str(&e, "respawnTime")
                        .as_deref()
                        .and_then(parse_duration_secs)
                        .unwrap_or(0),
                    respawn_random_secs: attr_str(&e, "respawnRandom")
                        .as_deref()
                        .and_then(parse_duration_secs)
                        .unwrap_or(0),
                    chase_range: attr_i32(&e, "chaseRange").unwrap_or(0),
                    db_save: attr_str(&e, "dbSave").as_deref() == Some("true"),
                };
                if in_group {
                    if let Some(g) = cur_group.as_mut() {
                        g.npcs.push(def);
                    }
                } else {
                    default_group
                        .get_or_insert_with(|| SpawnGroup {
                            name: None,
                            spawn_by_default: true,
                            picks_one_line: false,
                            territories: Vec::new(),
                            npcs: Vec::new(),
                        })
                        .npcs
                        .push(def);
                }
            }
            _ => {}
        }
    }
}

/// A `<territory>` mid-parse, before its `<node>` children are complete.
struct PendingTerritory {
    is_banned: bool,
    shape: String,
    min_z: i32,
    max_z: i32,
    rad: Option<i32>,
    xs: Vec<i32>,
    ys: Vec<i32>,
}

fn finish_territory(
    cur: &mut Option<PendingTerritory>,
    spawn: &mut Option<SpawnTemplate>,
    group: &mut Option<SpawnGroup>,
    in_group: bool,
) {
    let Some(PendingTerritory {
        is_banned,
        shape,
        min_z,
        max_z,
        rad,
        xs,
        ys,
    }) = cur.take()
    else {
        return;
    };
    // The shape is not valid, so nothing can appear in it.
    let Some(form) = build_zone_form(&shape, xs, ys, rad) else {
        return;
    };
    let territory = Territory { form, min_z, max_z };
    if is_banned {
        if let Some(s) = spawn.as_mut() {
            s.banned_territories.push(territory);
        }
    } else if in_group {
        if let Some(g) = group.as_mut() {
            g.territories.push(territory);
        }
    } else if let Some(s) = spawn.as_mut() {
        s.territories.push(territory);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    #[test]
    fn parses_durations() {
        assert_eq!(parse_duration_secs("60sec"), Some(60));
        assert_eq!(parse_duration_secs("9min"), Some(540));
        assert_eq!(parse_duration_secs("1hour"), Some(3600));
        assert_eq!(parse_duration_secs("2hours"), Some(7200));
        assert_eq!(parse_duration_secs("bogus"), None);
    }

    #[test]
    fn loads_real_dist_files() {
        let data = dist::spawns();
        // Every `<npc>` of every group in data/spawns.
        let lines = data.npc_line_count();
        assert_eq!(lines, 19576);

        // Giran/GiranNPCs.xml is a plain fixed-location file: first line is
        // <npc id="30080" x="83396" y="147904" z="-3404" heading="16384" respawnTime="60sec"/>.
        let giran = data
            .spawns
            .iter()
            .find(|s| s.name.as_deref() == Some("GiranNPCs"))
            .expect("GiranNPCs spawn template");
        // `NpcActionShift`'s %spawnfile%: the path below `data/spawns/`, with
        // the subdirectory kept.
        assert_eq!(giran.file, "Giran/GiranNPCs.xml");
        let first = &giran.groups[0].npcs[0];
        assert_eq!(first.npc_id, 30080);
        let loc = first.loc.expect("fixed loc");
        assert_eq!(
            (loc.x, loc.y, loc.z, loc.heading),
            (83396, 147904, -3404, 16384)
        );
        assert_eq!(first.respawn_secs, 60);

        let random_groups = data
            .spawns
            .iter()
            .flat_map(|s| &s.groups)
            .filter(|g| g.picks_one_line)
            .count();
        assert_eq!(
            random_groups, 1316,
            "treasure boxes, the Wasteland, Primeval Isle, Schuttgart, Uruka and Eilhalder"
        );
        let banned_areas: usize = data.spawns.iter().map(|s| s.banned_territories.len()).sum();
        assert_eq!(banned_areas, 87);

        // At least one template carries territories with a polygon.
        assert!(
            data.spawns.iter().any(|s| {
                let terr = s
                    .territories
                    .iter()
                    .chain(s.groups.iter().flat_map(|g| g.territories.iter()));
                terr.clone().count() > 0
            }),
            "no territories parsed"
        );
    }

    #[test]
    fn npoly_containment() {
        // A 100×100 square as an NPoly.
        let t = Territory {
            form: ZoneForm::NPoly {
                xs: vec![0, 100, 100, 0],
                ys: vec![0, 0, 100, 100],
            },
            min_z: -100,
            max_z: 100,
        };
        assert!(t.contains_2d(50, 50));
        assert!(!t.contains_2d(150, 50));
        assert!(!t.contains_2d(-1, 50));
        assert_eq!(t.bounds(), (0, 100, 0, 100));
        assert_eq!(t.mid_z(), 0);
    }
}
