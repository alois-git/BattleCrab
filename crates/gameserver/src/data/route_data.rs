//! The routes of NPCs that walk around (`data/routes/*.xml`), such as the walkers in the
//! towns and the raid boss Gordon. The files only use the styles `cycle` and `back`.

use crate::data::xml;
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const ROUTES_DIR: &str = "data/routes";

/// What an NPC does at the end of its route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RepeatStyle {
    /// Walks to the last point and then the same way back.
    GoBack,
    /// Walks to the last point and then straight to the first.
    GoFirst,
    /// Walks to the last point and is then teleported to the first.
    TeleportFirst,
    /// Walks to any point, in no order.
    Random,
    /// Stops at the last point.
    None,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WalkNode {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// Seconds to pause on arrival before setting off again.
    pub delay: i32,
    /// Walk or run this leg.
    pub run: bool,
    /// What the NPC says at this point. Usually empty.
    pub chat: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WalkRoute {
    pub name: String,
    pub repeat: bool,
    pub repeat_style: RepeatStyle,
    pub nodes: Vec<WalkNode>,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct RouteData {
    pub routes: Vec<WalkRoute>,
    /// The index in [`Self::routes`] by NPC id. An NPC has at most one route.
    by_npc: HashMap<i32, usize>,
}

impl RouteData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut routes: Vec<WalkRoute> = Vec::new();
        let mut by_npc = HashMap::new();
        // `parseDatapackDirectory("data/routes", false)`.
        for path in xml::xml_files_in(format!("{file_path}{ROUTES_DIR}")) {
            if let Ok(content) = std::fs::read_to_string(&path) {
                parse_file(&content, &mut routes, &mut by_npc);
            }
        }
        info!(
            "RouteData: Loaded {} walking routes for {} NPCs.",
            routes.len(),
            by_npc.len()
        );
        Self { routes, by_npc }
    }

    pub fn route_for_npc(&self, npc_id: i32) -> Option<(usize, &WalkRoute)> {
        let idx = *self.by_npc.get(&npc_id)?;
        Some((idx, self.routes.get(idx)?))
    }

    pub fn get(&self, idx: usize) -> Option<&WalkRoute> {
        self.routes.get(idx)
    }

    /// Test hook: attach `npc_id` to a route index directly.
    #[doc(hidden)]
    pub fn attach_for_test(&mut self, npc_id: i32, route_idx: usize) {
        self.by_npc.insert(npc_id, route_idx);
    }

    pub fn attached_npcs(&self) -> usize {
        self.by_npc.len()
    }
}

fn attr(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref().eq_ignore_ascii_case(key))
        .map(|a| a.value.into_owned())
}

fn attr_i(e: &quick_xml::events::BytesStart, key: &str) -> i32 {
    attr(e, key).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// One `data/routes/*.xml` file into the running route list. `by_npc` indexes
/// into `routes`, so it is shared across files.
fn parse_file(content: &str, routes: &mut Vec<WalkRoute>, by_npc: &mut HashMap<i32, usize>) {
    let mut cur: Option<WalkRoute> = None;
    for event in xml::events(content) {
        let e = match event {
            Event::Start(e) | Event::Empty(e) => e,
            Event::End(e) => {
                if e.name().as_ref() == "route"
                    && let Some(r) = cur.take()
                    && !r.nodes.is_empty()
                {
                    routes.push(r);
                }
                continue;
            }
            _ => continue,
        };
        match e.name().as_ref() {
            "route" => {
                let repeat = attr(&e, "repeat").as_deref() == Some("true");
                let repeat_style = match attr(&e, "repeatStyle").as_deref() {
                    Some("back") => RepeatStyle::GoBack,
                    Some("cycle") => RepeatStyle::GoFirst,
                    Some("conveyor") => RepeatStyle::TeleportFirst,
                    Some("random") => RepeatStyle::Random,
                    _ => RepeatStyle::None,
                };
                cur = Some(WalkRoute {
                    name: attr(&e, "name").unwrap_or_default(),
                    repeat,
                    repeat_style,
                    nodes: Vec::new(),
                });
            }
            "target" => {
                if let Some(id) = attr(&e, "id").and_then(|v| v.parse().ok()) {
                    // The route is pushed at `</route>`, so its index is
                    // the current length.
                    by_npc.insert(id, routes.len());
                }
            }
            "point" => {
                if let Some(r) = cur.as_mut() {
                    r.nodes.push(WalkNode {
                        x: attr_i(&e, "X"),
                        y: attr_i(&e, "Y"),
                        z: attr_i(&e, "Z"),
                        delay: attr(&e, "delay").and_then(|v| v.parse().ok()).unwrap_or(0),
                        run: attr(&e, "run").as_deref() == Some("true"),
                        chat: attr(&e, "string").unwrap_or_default(),
                    });
                }
            }
            _ => {}
        }
    }

    // Drop attachments whose route was discarded (empty node list).
    by_npc.retain(|_, &mut idx| idx < routes.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    #[test]
    fn loads_real_dist_routes() {
        let d = RouteData::load_from(DIST);
        assert_eq!(d.routes.len(), 13, "expected the dist's 13 walking routes");
        // 13 targets across those routes: `running_boy` names two NPCs and
        // `FPC_Giran_Evi` names 80000, which has no template.
        assert_eq!(d.attached_npcs(), 14);

        // Porter Remy 31356 paces an 18-node cycle.
        let (_, remy) = d.route_for_npc(31356).expect("31356 has a route");
        assert_eq!(remy.name, "porter_remy");
        assert_eq!(remy.repeat_style, RepeatStyle::GoFirst);
        assert!(remy.repeat);
        assert_eq!(remy.nodes.len(), 18);

        // Scribe Leandro retraces his path.
        let (_, leandro) = d.route_for_npc(31357).expect("31357 has a route");
        assert_eq!(leandro.repeat_style, RepeatStyle::GoBack);

        // Only these two styles occur here.
        for r in &d.routes {
            assert!(
                matches!(r.repeat_style, RepeatStyle::GoBack | RepeatStyle::GoFirst),
                "unexpected repeat style on {}",
                r.name
            );
        }
    }
}
