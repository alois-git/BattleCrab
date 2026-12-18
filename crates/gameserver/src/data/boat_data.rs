//! Port of CT_0 Interlude's `data/xml/BoatData` — `data/BoatData.xml`, the
//! ferry routes as data: per `<boat id name heading initialDelay>`, the
//! `<broadcastPoint>`s its announcements are heard around and the ordered
//! `<station>`s it sails (`x y z dockId moveSpeed rotationSpeed departDelay
//! busyMessageId`), a docking station carrying its `<kick>` point, its
//! `<action sound messageId messageId2 wait>` announcement schedule and its
//! `<ticket itemId x y z>` fare.
//!
//! BattleCrab's ferry engine (`game_loop/space/boats.rs`) predates this file —
//! Classic has no `BoatData.xml` — and still sails four hard-coded routes; CT_0
//! ships five (it adds `rune_glu_ship`). Driving the engine from this table is
//! recorded in `docs/PURE_INTERLUDE.md`.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;
use tracing::{info, warn};

pub const BOAT_DATA_FILE: &str = "data/BoatData.xml";

/// Java `BoatActionHolder`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BoatAction {
    pub sound: Option<String>,
    pub message_id: i32,
    pub message_id2: i32,
    pub wait: i32,
}

/// Java `BoatStationHolder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BoatStation {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// 0 for a waypoint, else the dock this station berths at.
    pub dock_id: i32,
    pub move_speed: i32,
    pub rotation_speed: i32,
    pub depart_delay: i32,
    pub busy_message_id: i32,
    pub kick: Option<(i32, i32, i32)>,
    /// `(itemId, x, y, z)` — the fare and where the ticketless are put ashore.
    pub ticket: Option<(i32, i32, i32, i32)>,
    pub actions: Vec<BoatAction>,
}

/// Java `BoatHolder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BoatHolder {
    pub id: i32,
    pub name: String,
    pub heading: i32,
    pub initial_delay: i32,
    pub broadcast_points: Vec<(i32, i32, i32)>,
    pub stations: Vec<BoatStation>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BoatData {
    pub boats: Vec<BoatHolder>,
}

fn xyz(e: &quick_xml::events::BytesStart) -> (i32, i32, i32) {
    (
        attr_i32(e, "x").unwrap_or(0),
        attr_i32(e, "y").unwrap_or(0),
        attr_i32(e, "z").unwrap_or(0),
    )
}

fn station_of(e: &quick_xml::events::BytesStart) -> BoatStation {
    let (x, y, z) = xyz(e);
    BoatStation {
        x,
        y,
        z,
        dock_id: attr_i32(e, "dockId").unwrap_or(0),
        move_speed: attr_i32(e, "moveSpeed").unwrap_or(0),
        rotation_speed: attr_i32(e, "rotationSpeed").unwrap_or(0),
        depart_delay: attr_i32(e, "departDelay").unwrap_or(0),
        busy_message_id: attr_i32(e, "busyMessageId").unwrap_or(0),
        ..Default::default()
    }
}

impl BoatData {
    pub fn load_from(file_path: &str) -> Self {
        let content =
            std::fs::read_to_string(format!("{file_path}{BOAT_DATA_FILE}")).unwrap_or_default();
        let mut boats = Vec::new();
        let mut boat: Option<BoatHolder> = None;
        let mut station: Option<BoatStation> = None;
        for event in xml::events(&content) {
            let is_start = matches!(event, Event::Start(_));
            match event {
                Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "boat" => {
                    boat = Some(BoatHolder {
                        id: attr_i32(&e, "id").unwrap_or(0),
                        name: attr_str(&e, "name").unwrap_or_default(),
                        heading: attr_i32(&e, "heading").unwrap_or(0),
                        initial_delay: attr_i32(&e, "initialDelay").unwrap_or(0),
                        ..Default::default()
                    });
                }
                Event::End(e) if e.name().as_ref() == "boat" => {
                    if let Some(b) = boat.take() {
                        // Java: "Boat N needs at least two stations." — skipped.
                        if b.stations.len() < 2 {
                            warn!("BoatData: Boat {} needs at least two stations.", b.id);
                        } else {
                            boats.push(b);
                        }
                    }
                }
                Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "station" => {
                    let s = station_of(&e);
                    if is_start {
                        station = Some(s);
                    } else if let Some(b) = boat.as_mut() {
                        // A self-closing station is a plain waypoint.
                        b.stations.push(s);
                    }
                }
                Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                    "broadcastPoint" => {
                        if let Some(b) = boat.as_mut() {
                            b.broadcast_points.push(xyz(&e));
                        }
                    }
                    "kick" => {
                        if let Some(s) = station.as_mut() {
                            s.kick = Some(xyz(&e));
                        }
                    }
                    "action" => {
                        if let Some(s) = station.as_mut() {
                            s.actions.push(BoatAction {
                                sound: attr_str(&e, "sound"),
                                message_id: attr_i32(&e, "messageId").unwrap_or(0),
                                message_id2: attr_i32(&e, "messageId2").unwrap_or(0),
                                wait: attr_i32(&e, "wait").unwrap_or(0),
                            });
                        }
                    }
                    "ticket" => {
                        if let Some(s) = station.as_mut() {
                            let (x, y, z) = xyz(&e);
                            s.ticket = Some((attr_i32(&e, "itemId").unwrap_or(0), x, y, z));
                        }
                    }
                    _ => {}
                },
                Event::End(e) if e.name().as_ref() == "station" => {
                    if let (Some(s), Some(b)) = (station.take(), boat.as_mut()) {
                        b.stations.push(s);
                    }
                }
                _ => {}
            }
        }
        if !boats.is_empty() {
            info!("BoatData: Loaded {} boats.", boats.len());
        }
        Self { boats }
    }

    pub fn empty() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CT_0 ships five ferries (Java logs "Loaded 5 boats."); station counts
    /// and fares counted off `BoatData.xml`.
    #[test]
    fn ct0_boats_load() {
        let d = BoatData::load_from(crate::data::DIST_GAME);
        let summary: Vec<(i32, &str, usize)> = d
            .boats
            .iter()
            .map(|b| (b.id, b.name.as_str(), b.stations.len()))
            .collect();
        assert_eq!(
            summary,
            vec![
                (1, "glu_talk_ship", 24),
                (2, "giran_talk_ship", 37),
                (3, "rune_glu_ship", 50),
                (4, "innadrile_tour_ship", 38),
                (5, "rune_primeval_ship", 12),
            ]
        );
        let talk = &d.boats[0];
        assert_eq!((talk.heading, talk.initial_delay), (32768, 180_000));
        assert_eq!(talk.broadcast_points.len(), 2);
        let dock = &talk.stations[0];
        assert_eq!(
            (dock.x, dock.y, dock.z, dock.dock_id),
            (-96622, 261660, -3610, 1)
        );
        assert_eq!(
            (dock.move_speed, dock.depart_delay, dock.busy_message_id),
            (150, 10_000, 1485)
        );
        assert_eq!(dock.kick, Some((-96970, 258945, -3600)));
        assert_eq!(dock.ticket, Some((1074, -96970, 258945, -3600)));
        assert_eq!(dock.actions.len(), 5);
        assert_eq!(dock.actions[0].message_id2, 980);
        assert_eq!(dock.actions[0].wait, 300_000);
        // A bare waypoint, and one with a lone announcement.
        assert_eq!(talk.stations[1].dock_id, 0);
        assert!(talk.stations[1].actions.is_empty());
        assert_eq!(talk.stations[3].actions[0].message_id, 1159);
        assert_eq!(talk.stations[3].actions[0].sound, None);
        let tickets: usize = d
            .boats
            .iter()
            .flat_map(|b| &b.stations)
            .filter(|s| s.ticket.is_some())
            .count();
        assert_eq!(tickets, 8, "Innadril's tour sells no ticket");
    }
}
