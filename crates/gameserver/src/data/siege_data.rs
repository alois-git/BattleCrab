//! The life and flame towers of the castles, from `config/Siege.ini`:
//! `<Castle>ControlTowerN = x,y,z,npcId` and
//! `<Castle>FlameTowerN = x,y,z,npcId,zoneIds`.

use std::collections::HashMap;

use commons::config::PropertiesParser;

use crate::data::xml;
use crate::data::xml::attr_str;
use crate::model::siege::SiegeSpawn;

const SIEGE_CONFIG_FILE: &str = "config/Siege.ini";

/// The nine Interlude castles, in `castle` table id order (the config keys are
/// prefixed with the castle name).
const CASTLE_NAMES: [(&str, i32); 9] = [
    ("Gludio", 1),
    ("Dion", 2),
    ("Giran", 3),
    ("Oren", 4),
    ("Aden", 5),
    ("Innadril", 6),
    ("Goddard", 7),
    ("Rune", 8),
    ("Schuttgart", 9),
];

/// A tower that keeps its castle's traps working.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FlameTower {
    pub spawn: SiegeSpawn,
    /// Each upgrade level turns on the next [`TRAP_ZONES_PER_LEVEL`] zones.
    pub trap_zone_ids: Vec<i32>,
}

/// One zone that slows down and one that hurts.
pub const TRAP_ZONES_PER_LEVEL: usize = 2;

impl FlameTower {
    pub fn trap_zones_at_level(&self, upgrade_level: i32) -> &[i32] {
        let count = upgrade_level.max(0) as usize * TRAP_ZONES_PER_LEVEL;
        &self.trap_zone_ids[..count.min(self.trap_zone_ids.len())]
    }
}

/// The life and flame towers of each castle.
pub fn load_siege_towers(file_path: &str) -> HashMap<i32, Vec<SiegeSpawn>> {
    let config = PropertiesParser::load(format!("{file_path}{SIEGE_CONFIG_FILE}"));
    let mut out = HashMap::new();
    for (name, castle_id) in CASTLE_NAMES {
        let towers: Vec<SiegeSpawn> = ["ControlTower", "FlameTower"]
            .into_iter()
            .flat_map(|kind| tower_lines(&config, name, kind))
            .map(|(spawn, _)| spawn)
            .collect();
        if !towers.is_empty() {
            out.insert(castle_id, towers);
        }
    }
    out
}

/// The flame towers of each castle, in the order of the chamberlain's trap page.
pub fn load_flame_towers(file_path: &str) -> HashMap<i32, Vec<FlameTower>> {
    let config = PropertiesParser::load(format!("{file_path}{SIEGE_CONFIG_FILE}"));
    CASTLE_NAMES
        .into_iter()
        .map(|(name, castle_id)| {
            let towers = tower_lines(&config, name, "FlameTower")
                .into_iter()
                .map(|(spawn, trap_zone_ids)| FlameTower {
                    spawn,
                    trap_zone_ids,
                })
                .collect();
            (castle_id, towers)
        })
        .collect()
}

/// The towers of one kind, numbered from 1, with the numbers after the NPC id.
fn tower_lines(
    config: &PropertiesParser,
    castle_name: &str,
    kind: &str,
) -> Vec<(SiegeSpawn, Vec<i32>)> {
    (1..)
        .map(|n| format!("{castle_name}{kind}{n}"))
        .take_while(|key| config.contains_key(key))
        .filter_map(|key| {
            let numbers: Vec<i32> = config
                .get_string(&key, "")
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            let &[x, y, z, npc_id, ref rest @ ..] = numbers.as_slice() else {
                return None;
            };
            let spawn = SiegeSpawn {
                npc_id,
                x,
                y,
                z,
                heading: 0,
            };
            Some((spawn, rest.to_vec()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_siege_towers_from_dist() {
        let towers = load_siege_towers(crate::data::DIST_GAME);
        // Giran (castle 3) has both control (13002) and flame (13004) towers.
        let giran = towers.get(&3).expect("Giran towers");
        assert!(giran.iter().any(|s| s.npc_id == 13002), "a control tower");
        assert!(giran.iter().any(|s| s.npc_id == 13004), "a flame tower");
        // GludioControlTower1=-18325,112811,-2377,13002.
        let gludio = towers.get(&1).expect("Gludio towers");
        assert!(
            gludio
                .iter()
                .any(|s| s.npc_id == 13002 && s.x == -18325 && s.y == 112811 && s.z == -2377),
            "GludioControlTower1 parsed at its coords"
        );
    }

    /// The zones a flame tower controls are traps of its own castle. Each level
    /// adds a slowing zone and a damaging one at the same place.
    #[test]
    fn flame_towers_control_the_traps_of_their_castle() {
        use crate::data::zone_data::{ZoneData, ZoneKind};
        let zones = ZoneData::load_from(crate::data::DIST_GAME);
        let towers = load_flame_towers(crate::data::DIST_GAME);
        for castle_id in 1..=9 {
            let castle_towers = &towers[&castle_id];
            assert_eq!(castle_towers.len(), 2, "castle {castle_id}");
            let levels = if castle_id == 5 { 4 } else { 1 };
            for tower in castle_towers {
                assert_eq!(tower.trap_zone_ids.len(), levels * TRAP_ZONES_PER_LEVEL);
                for level_zones in tower.trap_zone_ids.chunks(TRAP_ZONES_PER_LEVEL) {
                    let [slow, damage] = [0, 1].map(|i| {
                        let is_trap = |zone: &&crate::data::zone_data::Zone| {
                            zone.id == level_zones[i] && zone.castle_id == castle_id
                        };
                        zones.zones.iter().find(is_trap).unwrap_or_else(|| {
                            panic!("castle {castle_id} has no trap zone {}", level_zones[i])
                        })
                    });
                    assert_eq!(slow.kind, ZoneKind::Swamp);
                    assert_eq!(damage.kind, ZoneKind::Damage);
                    let suffix = |name: &str| name.rsplit('_').next().map(str::to_owned);
                    assert_eq!(suffix(&slow.name), suffix(&damage.name));
                    assert_eq!(slow.territory.min_z, damage.territory.min_z);
                    assert!(!slow.swamp.as_ref().unwrap().enabled);
                    assert!(!damage.damage.as_ref().unwrap().enabled);
                }
            }
        }
    }

    #[test]
    fn an_upgrade_level_turns_on_two_more_zones() {
        let towers = load_flame_towers(crate::data::DIST_GAME);
        let aden_first = &towers[&5][0];
        assert!(aden_first.trap_zones_at_level(0).is_empty());
        assert_eq!(aden_first.trap_zones_at_level(1), [70008, 70016]);
        assert_eq!(aden_first.trap_zones_at_level(4).len(), 8);
        assert_eq!(towers[&1][0].trap_zones_at_level(4), [70017, 70019]);
    }
}

const SIEGE_SCHEDULE_FILE: &str = "config/SiegeSchedule.xml";

/// The times at which castles are besieged.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SiegeSchedule {
    /// In the order in which castles take them.
    pub times: Vec<SiegeTime>,
    pub max_castles_per_time: usize,
}

/// A time of the week on the server's clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SiegeTime {
    /// Monday is 0 and Sunday is 6.
    pub weekday: u32,
    pub hour: u32,
}

pub fn load_siege_schedule(file_path: &str) -> SiegeSchedule {
    use quick_xml::events::Event;

    let mut schedule = SiegeSchedule::default();
    let path = format!("{file_path}{SIEGE_SCHEDULE_FILE}");
    let Ok(content) = std::fs::read_to_string(&path) else {
        return schedule;
    };
    for event in xml::events_trimmed(&content) {
        let (Event::Empty(element) | Event::Start(element)) = event else {
            continue;
        };
        let attribute = |name: &str| attr_str(&element, name);
        match element.name().as_ref() {
            "list" => {
                schedule.max_castles_per_time = attribute("maxCastlesPerTime")
                    .and_then(|count| count.parse().ok())
                    .unwrap_or(0);
            }
            "siegeTime" => {
                let weekday = attribute("day").and_then(|day| weekday_from_name(&day));
                let hour = attribute("hour").and_then(|hour| hour.parse().ok());
                if let (Some(weekday), Some(hour)) = (weekday, hour) {
                    schedule.times.push(SiegeTime { weekday, hour });
                }
            }
            _ => {}
        }
    }
    schedule
}

/// 0 for Monday to 6 for Sunday.
fn weekday_from_name(name: &str) -> Option<u32> {
    Some(match name.to_ascii_uppercase().as_str() {
        "MONDAY" => 0,
        "TUESDAY" => 1,
        "WEDNESDAY" => 2,
        "THURSDAY" => 3,
        "FRIDAY" => 4,
        "SATURDAY" => 5,
        "SUNDAY" => 6,
        _ => return None,
    })
}
