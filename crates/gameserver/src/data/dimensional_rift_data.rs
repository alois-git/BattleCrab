//! The Dimensional Rift's monsters, `data/DimensionalRift.xml` (CT_0
//! `DimensionalRiftManager.loadSpawns`): per area and room, which monsters,
//! how many, and their respawn delay. The rooms themselves are the
//! `dimensional_rift` table.

use crate::data::xml;

/// One `<spawn>` line: `count` monsters of `npc_id` in room `room` of area
/// `area`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RiftSpawnLine {
    pub area: u8,
    pub room: u8,
    pub npc_id: i32,
    pub count: u32,
    pub respawn_seconds: u32,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DimensionalRiftData {
    pub spawns: Vec<RiftSpawnLine>,
}

impl DimensionalRiftData {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn load_from(base: &str) -> Self {
        let path = format!("{base}data/DimensionalRift.xml");
        let Ok(text) = std::fs::read_to_string(&path) else {
            tracing::warn!("DimensionalRiftManager: Couldn't find {path}");
            return Self::default();
        };
        let mut out = Self::default();
        let (mut area, mut room) = (0u8, 0u8);
        for event in xml::events(&text) {
            let (quick_xml::events::Event::Empty(e) | quick_xml::events::Event::Start(e)) = event
            else {
                continue;
            };
            let attr = |key: &str| xml::attr_i32(&e, key).unwrap_or(0);
            match e.name().as_ref() {
                "area" => area = attr("type") as u8,
                "room" => room = attr("id") as u8,
                "spawn" => out.spawns.push(RiftSpawnLine {
                    area,
                    room,
                    npc_id: attr("mobId"),
                    count: attr("count").max(0) as u32,
                    respawn_seconds: attr("delay").max(0) as u32,
                }),
                _ => {}
            }
        }
        out
    }
}
