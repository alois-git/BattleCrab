//! Port of `data/xml/StaticObjectData` — `data/StaticObjects.xml` (29
//! entries: town map panels, castle thrones and arena signboards).
//! What a click on one does is in `game_loop::space::static_objects`.

use crate::data::xml;
use crate::data::xml::attr_str;
use quick_xml::events::Event;
use tracing::info;

pub const STATIC_OBJECT_FILE: &str = "data/StaticObjects.xml";

/// The `type` values of `StaticObjects.xml`.
pub const TOWN_MAP: i32 = 0;
pub const THRONE: i32 = 1;
pub const SIGNBOARD: i32 = 2;

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct StaticObjectTemplate {
    pub id: i32,
    pub name: String,
    /// One of [`TOWN_MAP`], [`THRONE`] and [`SIGNBOARD`]. The info packet does
    /// not carry it.
    pub kind: i32,
    /// The client texture of a town map, without its `town_map.` package.
    pub map_texture: String,
    /// Where the town map marks "you are here".
    pub map_x: i32,
    pub map_y: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct StaticObjectData {
    pub objects: Vec<StaticObjectTemplate>,
}

impl StaticObjectData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut objects = Vec::new();
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{STATIC_OBJECT_FILE}")) {
            for event in xml::events(&content) {
                let e = match event {
                    Event::Start(e) | Event::Empty(e) => e,
                    _ => continue,
                };
                if e.name().as_ref() != "object" {
                    continue;
                }
                let attr = |key: &str| attr_str(&e, key);
                let get_i32 = |key: &str| attr(key).and_then(|v| v.parse::<i32>().ok());
                let (Some(id), Some(x), Some(y), Some(z)) =
                    (get_i32("id"), get_i32("x"), get_i32("y"), get_i32("z"))
                else {
                    continue;
                };
                objects.push(StaticObjectTemplate {
                    id,
                    name: attr("name").unwrap_or_default(),
                    kind: get_i32("type").unwrap_or(TOWN_MAP),
                    map_texture: attr("texture").unwrap_or_else(|| "none".to_string()),
                    map_x: get_i32("map_x").unwrap_or(0),
                    map_y: get_i32("map_y").unwrap_or(0),
                    x,
                    y,
                    z,
                });
            }
        }
        info!("StaticObjectData: Loaded {} static objects.", objects.len());
        Self { objects }
    }

    pub fn get(&self, static_id: i32) -> Option<&StaticObjectTemplate> {
        self.objects.iter().find(|t| t.id == static_id)
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_real_dist_file() {
        let data = StaticObjectData::load_from(crate::data::DIST_GAME);
        // CT_0 StaticObjects.xml: 29 <object> lines, none commented out.
        assert_eq!(data.objects.len(), 29);
        let map = data
            .objects
            .iter()
            .find(|o| o.id == 17250001)
            .expect("talking island town map");
        assert_eq!(map.kind, 0);
        assert_eq!((map.x, map.y, map.z), (-82873, 244808, -3717));
        assert_eq!(map.name, "town_map_talking_1");
        assert_eq!(map.map_texture, "town_map_talking_t00");
        assert_eq!((map.map_x, map.map_y), (365, 152));
        assert_eq!(data.objects.iter().filter(|o| o.kind == 1).count(), 9);
    }
}
