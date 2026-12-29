//! Where players appear in a castle after a death or when they are expelled, from the
//! `CastleZone`s in `data/zones/castle_hall.xml`.

use std::collections::HashMap;

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;

const CASTLE_HALL_FILE: &str = "data/zones/castle_hall.xml";
const CLAN_HALL_FILE: &str = "data/zones/clan_hall.xml";

/// The four lists of points of a castle. The `type` of a `<spawn>` says which list it
/// belongs to, and no type means the owner's. The lists are separate places: most points
/// are outside the castle, so mixing them would send defenders to a village.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CastleRespawnPoints {
    /// Where the owner and the defenders appear.
    pub spawn: Vec<(i32, i32, i32)>,
    /// A town away from the castle, for the others in a siege.
    pub other: Vec<(i32, i32, i32)>,
    /// Used instead of `spawn` for players with karma.
    pub chaotic: Vec<(i32, i32, i32)>,
    /// Where players who do not own the castle are expelled to.
    pub banish: Vec<(i32, i32, i32)>,
}

impl CastleRespawnPoints {
    /// Picks a point. The caller supplies the random number `pick`. Without a list for
    /// players with karma, the normal one is used.
    pub fn pick(&self, chaotic: bool, pick: usize) -> Option<(i32, i32, i32)> {
        let list = if chaotic && !self.chaotic.is_empty() {
            &self.chaotic
        } else {
            &self.spawn
        };
        (!list.is_empty()).then(|| list[pick % list.len()])
    }
}

/// The points of each castle, by castle id.
pub fn load_castle_restart_points(file_path: &str) -> HashMap<i32, CastleRespawnPoints> {
    load_restart_points(&format!("{file_path}{CASTLE_HALL_FILE}"), "castleId")
}

/// The same lists for the clan halls.
pub fn load_hall_restart_points(file_path: &str) -> HashMap<i32, CastleRespawnPoints> {
    load_restart_points(&format!("{file_path}{CLAN_HALL_FILE}"), "clanHallId")
}

fn load_restart_points(zone_file: &str, id_stat: &str) -> HashMap<i32, CastleRespawnPoints> {
    let Ok(content) = std::fs::read_to_string(zone_file) else {
        return HashMap::new();
    };
    let mut out: HashMap<i32, CastleRespawnPoints> = HashMap::new();

    // The id and the `<spawn>` list both sit under the open `<zone>`, so we
    // accumulate the spawns and only commit them once the id is known.
    let mut residence_id = 0i32;
    let mut pts = CastleRespawnPoints::default();

    for event in xml::events(&content) {
        let e = match event {
            Event::Start(e) | Event::Empty(e) => e,
            Event::End(e) => {
                if e.name().as_ref() == "zone" {
                    if residence_id > 0 {
                        let slot = out.entry(residence_id).or_default();
                        slot.spawn.append(&mut pts.spawn);
                        slot.other.append(&mut pts.other);
                        slot.chaotic.append(&mut pts.chaotic);
                        slot.banish.append(&mut pts.banish);
                    }
                    residence_id = 0;
                    pts = CastleRespawnPoints::default();
                }
                continue;
            }
            _ => continue,
        };
        match e.name().as_ref() {
            "zone" => {
                residence_id = 0;
                pts = CastleRespawnPoints::default();
            }
            "stat" if attr_str(&e, "name").as_deref() == Some(id_stat) => {
                residence_id = attr_i32(&e, "val").unwrap_or(0);
            }
            "spawn" => {
                let x = attr_i32(&e, "X").or_else(|| attr_i32(&e, "x")).unwrap_or(0);
                let y = attr_i32(&e, "Y").or_else(|| attr_i32(&e, "y")).unwrap_or(0);
                let z = attr_i32(&e, "Z").or_else(|| attr_i32(&e, "z")).unwrap_or(0);
                // Ignore an unknown type instead of adding it to another list.
                match attr_str(&e, "type").as_deref() {
                    None | Some("") => pts.spawn.push((x, y, z)),
                    Some("other") => pts.other.push((x, y, z)),
                    Some("chaotic") => pts.chaotic.push((x, y, z)),
                    Some("banish") => pts.banish.push((x, y, z)),
                    Some(_) => {}
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_castle_restart_points_from_dist() {
        let pts = load_castle_restart_points(crate::data::DIST_GAME);
        // All nine castles carry an owner_restart_point_list.
        assert_eq!(pts.len(), 9, "nine castle residence zones");
        // Gludio (castle 1): first owner_restart_point is -16554,109382,-1799.
        let gludio = pts.get(&1).expect("Gludio restart points");
        assert!(
            gludio.spawn.contains(&(-16554, 109382, -1799)),
            "gludio_castle owner restart point parsed"
        );
    }

    /// The lists stay separate. Gludio's owner points are inside the castle, `other` is
    /// Gludin village, and `chaotic` is the camp north of it.
    #[test]
    fn spawn_types_are_not_pooled() {
        let pts = load_castle_restart_points(crate::data::DIST_GAME);
        let gludio = pts.get(&1).expect("Gludio restart points");
        assert_eq!(gludio.spawn.len(), 4, "owner_restart_point_list");
        assert!(!gludio.other.is_empty(), "other_restart_village_list");
        assert!(!gludio.chaotic.is_empty(), "chao_restart_point_list");
        for typed in gludio.other.iter().chain(&gludio.chaotic) {
            assert!(
                !gludio.spawn.contains(typed),
                "typed point {typed:?} leaked into the owner list"
            );
        }
        // `pick` honours the karma split, and falls back when a castle
        // declares no chaotic points.
        assert!(gludio.spawn.contains(&gludio.pick(false, 0).unwrap()));
        assert!(gludio.chaotic.contains(&gludio.pick(true, 0).unwrap()));
        let lawful_only = CastleRespawnPoints {
            spawn: vec![(1, 2, 3)],
            ..Default::default()
        };
        assert_eq!(lawful_only.pick(true, 0), Some((1, 2, 3)));
        assert_eq!(CastleRespawnPoints::default().pick(false, 0), None);
    }
}
