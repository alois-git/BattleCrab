//! The clan-hall definitions, assembled from where CT_0 Interlude keeps them.
//!
//! Classic read one `data/residences/clanHalls/**` XML per hall; CT_0 has no
//! such files. Its `data/sql/ClanHallTable` reads the hall rows from the
//! `clanhall` table (seeded by `clanhall.sql`), `ClanHallAuctionManager` holds
//! each hall's opening bid in `ITEM_INIT_DATA`, `DoorData` tags each hall door
//! with `clanhallId`, the `ClanHallZone`/`SiegableHallZone` in
//! `data/zones/clan_hall.xml` carries the restart and banish points, and the
//! hall's agents (`ClanHallManager`, `ClanHallDoorman`) find their hall with
//! `ClanHallTable.getNearbyClanHall(x, y, 500)`. This module reproduces each
//! of those:
//!
//! * [`AUCTIONABLE_HALLS`] — the 38 `clanhall.sql` rows (id, name, lease,
//!   `Grade`) with the `ITEM_INIT_DATA` starting bid; [`SIEGABLE_HALLS`] — the
//!   six `siegable_clanhall.sql` rows. Transcribed because the static half of
//!   the definition is needed before the database answers; the ownership half
//!   is still overlaid from the `clanhall` table at boot.
//! * doors from `DoorData.xml`, restart/banish points from the hall zone;
//! * agents by [`attach_agents`], once NPC templates and spawns are loaded.

use std::collections::HashMap;

use quick_xml::events::Event;

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use crate::model::clan_hall::{ClanHall, ClanHallGrade, ClanHallType};

const DOOR_FILE: &str = "data/DoorData.xml";
const ZONE_FILE: &str = "data/zones/clan_hall.xml";

/// `(id, name, lease, Grade)` from CT_0 `clanhall.sql`, plus the
/// `startingBid` CT_0 `ClanHallAuctionManager.ITEM_INIT_DATA` opens its
/// auction at.
#[rustfmt::skip]
pub const AUCTIONABLE_HALLS: &[(i32, &str, i64, i32, i64)] = &[
    (22, "Moonstone Hall", 500_000, 2, 20_000_000),
    (23, "Onyx Hall", 500_000, 2, 20_000_000),
    (24, "Topaz Hall", 500_000, 2, 20_000_000),
    (25, "Ruby Hall", 500_000, 2, 20_000_000),
    (26, "Crystal Hall", 500_000, 2, 20_000_000),
    (27, "Onyx Hall", 500_000, 2, 20_000_000),
    (28, "Sapphire Hall", 500_000, 2, 20_000_000),
    (29, "Moonstone Hall", 500_000, 2, 20_000_000),
    (30, "Emerald Hall", 500_000, 2, 20_000_000),
    (31, "The Atramental Barracks", 200_000, 1, 8_000_000),
    (32, "The Scarlet Barracks", 200_000, 1, 8_000_000),
    (33, "The Viridian Barracks", 200_000, 1, 8_000_000),
    (36, "The Golden Chamber", 1_000_000, 3, 50_000_000),
    (37, "The Silver Chamber", 1_000_000, 3, 50_000_000),
    (38, "The Mithril Chamber", 1_000_000, 3, 50_000_000),
    (39, "Silver Manor", 1_000_000, 3, 50_000_000),
    (40, "Gold Manor", 1_000_000, 3, 50_000_000),
    (41, "The Bronze Chamber", 1_000_000, 3, 50_000_000),
    (42, "The Golden Chamber", 1_000_000, 3, 50_000_000),
    (43, "The Silver Chamber", 1_000_000, 3, 50_000_000),
    (44, "The Mithril Chamber", 1_000_000, 3, 50_000_000),
    (45, "The Bronze Chamber", 1_000_000, 3, 50_000_000),
    (46, "Silver Manor", 1_000_000, 3, 50_000_000),
    (47, "Moonstone Hall", 1_000_000, 3, 50_000_000),
    (48, "Onyx Hall", 1_000_000, 3, 50_000_000),
    (49, "Emerald Hall", 1_000_000, 3, 50_000_000),
    (50, "Sapphire Hall", 1_000_000, 3, 50_000_000),
    (51, "Mont Chamber", 1_000_000, 3, 50_000_000),
    (52, "Astaire Chamber", 1_000_000, 3, 50_000_000),
    (53, "Aria Chamber", 1_000_000, 3, 50_000_000),
    (54, "Yiana Chamber", 1_000_000, 3, 50_000_000),
    (55, "Roien Chamber", 1_000_000, 3, 50_000_000),
    (56, "Luna Chamber", 1_000_000, 3, 50_000_000),
    (57, "Traban Chamber", 1_000_000, 3, 50_000_000),
    (58, "Eisen Hall", 500_000, 2, 20_000_000),
    (59, "Heavy Metal Hall", 500_000, 2, 20_000_000),
    (60, "Molten Ore Hall", 500_000, 2, 20_000_000),
    (61, "Titan Hall", 500_000, 2, 20_000_000),
];

/// `(clanHallId, name)` from CT_0 `siegable_clanhall.sql`.
pub const SIEGABLE_HALLS: &[(i32, &str)] = &[
    (21, "Fortress of Resistance"),
    (34, "Devastated Castle"),
    (35, "Bandit StrongHold"),
    (62, "Rainbow Springs"),
    (63, "Beast Farm"),
    (64, "Fortress of the Dead"),
];

/// CT_0 stores a hall's grade as the integer `Grade` column (1..3, the
/// function-level ceiling `ClanHallManager` reads). Mapped onto the Classic
/// enum by rank; nothing in BattleCrab reads the grade yet.
fn grade(level: i32) -> ClanHallGrade {
    match level {
        1 => ClanHallGrade::C,
        2 => ClanHallGrade::B,
        3 => ClanHallGrade::A,
        _ => ClanHallGrade::None,
    }
}

fn blank(id: i32, name: &str, hall_type: ClanHallType) -> ClanHall {
    ClanHall {
        id,
        name: name.to_string(),
        grade: ClanHallGrade::None,
        hall_type,
        min_bid: 0,
        lease: 0,
        deposit: 0,
        npcs: Vec::new(),
        doors: Vec::new(),
        owner_restart: (0, 0, 0),
        banish: (0, 0, 0),
        challenger_restarts: Vec::new(),
        owner_id: 0,
        paid_until: 0,
    }
}

/// One hall zone: its polygon (several zones may share a hall id).
type Polygon = Vec<(i32, i32)>;

/// Every clan hall, keyed by id, without its agent NPCs (see
/// [`attach_agents`]). Ownership fields start unowned; the `clanhall` table is
/// overlaid at boot.
pub fn load_clan_halls(file_path: &str) -> HashMap<i32, ClanHall> {
    let mut out = HashMap::new();
    for &(id, name, lease, level, bid) in AUCTIONABLE_HALLS {
        let mut hall = blank(id, name, ClanHallType::Auctionable);
        hall.grade = grade(level);
        hall.lease = lease;
        hall.min_bid = bid;
        out.insert(id, hall);
    }
    for &(id, name) in SIEGABLE_HALLS {
        out.insert(id, blank(id, name, ClanHallType::Siegeable));
    }

    let doors = std::fs::read_to_string(format!("{file_path}{DOOR_FILE}")).unwrap_or_default();
    for event in xml::events(&doors) {
        if let Event::Start(e) | Event::Empty(e) = event
            && e.name().as_ref() == "door"
            && let (Some(door), Some(hall)) = (attr_i32(&e, "id"), attr_i32(&e, "clanhallId"))
            && let Some(h) = out.get_mut(&hall)
        {
            h.doors.push(door);
        }
    }

    for (id, (restart, banish, _, challengers)) in parse_zones(file_path) {
        if let Some(h) = out.get_mut(&id) {
            h.owner_restart = restart.unwrap_or_default();
            h.banish = banish.unwrap_or_default();
            h.challenger_restarts = challengers;
        }
    }
    out
}

type ZoneInfo = (
    Option<(i32, i32, i32)>,
    Option<(i32, i32, i32)>,
    Vec<Polygon>,
    Vec<(i32, i32, i32)>,
);

/// Hall id → (first owner-restart spawn, first banish spawn, polygons).
fn parse_zones(file_path: &str) -> HashMap<i32, ZoneInfo> {
    let content = std::fs::read_to_string(format!("{file_path}{ZONE_FILE}")).unwrap_or_default();
    let mut out: HashMap<i32, ZoneInfo> = HashMap::new();
    let mut hall: Option<i32> = None;
    let mut restart = None;
    let mut banish = None;
    let mut challengers = Vec::new();
    let mut poly: Polygon = Vec::new();
    for event in xml::events(&content) {
        match event {
            Event::Start(e) if e.name().as_ref() == "zone" => {
                hall = None;
                restart = None;
                banish = None;
                challengers.clear();
                poly.clear();
            }
            Event::End(e) if e.name().as_ref() == "zone" => {
                if let Some(id) = hall.take() {
                    let slot = out.entry(id).or_default();
                    slot.0 = slot.0.or(restart);
                    slot.1 = slot.1.or(banish);
                    slot.2.push(std::mem::take(&mut poly));
                    slot.3.append(&mut challengers);
                }
            }
            Event::Empty(e) | Event::Start(e) => match e.name().as_ref() {
                "stat" if attr_str(&e, "name").as_deref() == Some("clanHallId") => {
                    hall = attr_i32(&e, "val");
                }
                "node" => poly.push((
                    attr_i32(&e, "X").unwrap_or(0),
                    attr_i32(&e, "Y").unwrap_or(0),
                )),
                "spawn" => {
                    let p = (
                        attr_i32(&e, "X").unwrap_or(0),
                        attr_i32(&e, "Y").unwrap_or(0),
                        attr_i32(&e, "Z").unwrap_or(0),
                    );
                    match attr_str(&e, "type").as_deref() {
                        None => restart = restart.or(Some(p)),
                        Some("banish") => banish = banish.or(Some(p)),
                        Some("challenger") => challengers.push(p),
                        Some(_) => {}
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    out
}

/// Planar distance from `p` to the polygon: 0 inside, else to the nearest edge.
fn distance_to(p: (i32, i32), poly: &[(i32, i32)]) -> f64 {
    let (px, py) = (f64::from(p.0), f64::from(p.1));
    let n = poly.len();
    if n == 0 {
        return f64::INFINITY;
    }
    let mut inside = false;
    let mut best = f64::INFINITY;
    for i in 0..n {
        let (ax, ay) = (f64::from(poly[i].0), f64::from(poly[i].1));
        let (bx, by) = (
            f64::from(poly[(i + 1) % n].0),
            f64::from(poly[(i + 1) % n].1),
        );
        if (ay > py) != (by > py) && px < (bx - ax) * (py - ay) / (by - ay) + ax {
            inside = !inside;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let len = dx * dx + dy * dy;
        let t = if len == 0.0 {
            0.0
        } else {
            (((px - ax) * dx + (py - ay) * dy) / len).clamp(0.0, 1.0)
        };
        best = best.min((px - ax - t * dx).hypot(py - ay - t * dy));
    }
    if inside { 0.0 } else { best }
}

/// Java `ClanHallTable.getNearbyClanHall(x, y, 500)` as the hall agents run it
/// on spawn: every spawned `ClanHallManager` / `ClanHallDoorman` belongs to the
/// hall whose zone lies within 500 of it (the nearest, should two). Fills each
/// hall's `npcs`, sorted.
pub fn attach_agents(
    halls: &mut HashMap<i32, ClanHall>,
    file_path: &str,
    npcs: &crate::data::NpcData,
    spawns: &crate::data::SpawnData,
) {
    let zones = parse_zones(file_path);
    for spawn in &spawns.spawns {
        for group in &spawn.groups {
            for def in &group.npcs {
                let Some(loc) = def.loc.as_ref() else {
                    continue;
                };
                let is_agent = npcs.get(def.npc_id).is_some_and(|t| {
                    matches!(t.type_name.as_str(), "ClanHallManager" | "ClanHallDoorman")
                });
                if !is_agent {
                    continue;
                }
                let nearest = zones
                    .iter()
                    .map(|(&id, (_, _, polys, _))| {
                        let d = polys
                            .iter()
                            .map(|p| distance_to((loc.x, loc.y), p))
                            .fold(f64::INFINITY, f64::min);
                        (d, id)
                    })
                    .filter(|&(d, _)| d <= 500.0)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, id)) = nearest
                    && let Some(h) = halls.get_mut(&id)
                    && !h.npcs.contains(&def.npc_id)
                {
                    h.npcs.push(def.npc_id);
                }
            }
        }
    }
    for h in halls.values_mut() {
        h.npcs.sort_unstable();
    }
}
