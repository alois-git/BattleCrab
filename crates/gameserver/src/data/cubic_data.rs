//! Port of `data/xml/CubicData` + `model/cubic/CubicTemplate` (G29): the cubic
//! templates in `dist/game/data/stats/cubics/*.xml`.
//!
//! A cubic is a floating satellite that casts skills on its owner's behalf. It is **not** a world object — it lives on the player, which
//! is why this needs no NPC template and no spawn.
//!
//! 12 of the 28 `SummonCubic` skills are learnable on this dist, which is what
//! made cubics the next slice ahead of agathions (166 `SummonAgathion` skills,
//! **zero** of them on any skill tree).

use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

const CUBICS_DIR: &str = "data/stats/cubics";

/// `targetType`: whom a cubic acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum CubicTargetType {
    /// The creature its owner attacks.
    #[default]
    Target,
    /// The most wounded of the owner and their party.
    Heal,
}

/// One `<skill>` a cubic can cast.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct CubicSkill {
    pub skill_id: i32,
    pub skill_level: i32,
}

/// One cubic template, keyed by `(id, level)`.
///
/// The `<conditions>` of the XML are not read: the HP a target needs follows
/// official C4 (`game_loop/skills/cubic.rs`), and a creature under attack is
/// always within reach.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CubicTemplate {
    pub id: i32,
    pub level: i32,
    /// Which of the owner's cubic slots this occupies (display position).
    pub slot: i32,
    /// Seconds the cubic lives before expiring.
    pub duration: i32,
    /// Seconds before the cubic can act again.
    pub delay: i32,
    /// After this many uses the cubic stays, but its `delay` is 5 times longer.
    pub max_count: i32,
    pub power: f64,
    pub target_type: CubicTargetType,
    /// Each use picks one of them at random.
    pub skills: Vec<CubicSkill>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CubicData {
    by_key: HashMap<(i32, i32), CubicTemplate>,
}

impl CubicData {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Java `CubicData.getCubicTemplate(id, level)`.
    pub fn get(&self, id: i32, level: i32) -> Option<&CubicTemplate> {
        self.by_key.get(&(id, level))
    }

    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    pub fn insert_for_test(&mut self, t: CubicTemplate) {
        self.by_key.insert((t.id, t.level), t);
    }

    pub fn load_from(base: &str) -> Self {
        let dir = std::path::Path::new(base).join(CUBICS_DIR);
        let mut out = Self::default();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            info!("cubic data: {} not found, no cubics loaded", dir.display());
            return out;
        };
        let mut files: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "xml"))
            .collect();
        files.sort();
        for f in files {
            out.load_file(&f);
        }
        info!("cubic data: {} templates", out.by_key.len());
        out
    }

    fn load_file(&mut self, path: &std::path::Path) {
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        let mut reader = Reader::from_str(&text);
        reader.config_mut().trim_text(true);
        let mut buf = Vec::new();
        let mut cur: Option<CubicTemplate> = None;

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let name = e.name();
                    let tag = name.as_ref().to_string();
                    let attr = |key: &str| super::xml::attr_str(&e, key);
                    match tag.as_str() {
                        "cubic" => {
                            let mut t = CubicTemplate {
                                id: attr("id").and_then(|v| v.parse().ok()).unwrap_or(0),
                                level: attr("level").and_then(|v| v.parse().ok()).unwrap_or(1),
                                slot: attr("slot").and_then(|v| v.parse().ok()).unwrap_or(1),
                                duration: attr("duration")
                                    .and_then(|v| v.parse().ok())
                                    .unwrap_or(0),
                                delay: attr("delay").and_then(|v| v.parse().ok()).unwrap_or(0),
                                max_count: attr("maxCount")
                                    .and_then(|v| v.parse().ok())
                                    .unwrap_or(0),
                                power: attr("power").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                                target_type: match attr("targetType").as_deref() {
                                    Some("HEAL") => CubicTargetType::Heal,
                                    _ => CubicTargetType::Target,
                                },
                                ..Default::default()
                            };
                            // `<cubic .../>` self-closing would end here; the
                            // real files always nest, but don't assume it.
                            if matches!(reader.read_event_into(&mut Vec::new()), Ok(Event::Eof)) {
                                self.by_key.insert((t.id, t.level), std::mem::take(&mut t));
                                break;
                            }
                            cur = Some(t);
                        }
                        "skill" => {
                            if let Some(t) = cur.as_mut() {
                                t.skills.push(CubicSkill {
                                    skill_id: attr("id").and_then(|v| v.parse().ok()).unwrap_or(0),
                                    skill_level: attr("level")
                                        .and_then(|v| v.parse().ok())
                                        .unwrap_or(1),
                                });
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::End(e)) => {
                    if e.name().as_ref() == "cubic"
                        && let Some(t) = cur.take()
                    {
                        self.by_key.insert((t.id, t.level), t);
                    }
                }
                Ok(Event::Eof) => break,
                Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    /// The real datapack parses, and the first Storm Cubic level carries the
    /// values the XML shows.
    #[test]
    fn the_real_cubic_table_parses() {
        let data = CubicData::load_from(DIST);
        // The 67 templates of CT_0 and the beginners' Life Cubic (3, level 20).
        assert_eq!(data.len(), 68);

        let storm = data.get(1, 1).expect("cubic 1 level 1");
        assert_eq!(storm.duration, 900);
        assert_eq!(storm.delay, 10);
        assert_eq!(storm.max_count, 30);
        assert_eq!(storm.power, 282.0);
        assert_eq!(storm.target_type, CubicTargetType::Target);
        assert_eq!(storm.skills.len(), 1);
        assert_eq!(
            (storm.skills[0].skill_id, storm.skills[0].skill_level),
            (4049, 1)
        );

        assert_eq!(data.get(5, 1).expect("Poltergeist Cubic").skills.len(), 3);
        assert_eq!(
            data.get(3, 1).expect("Life Cubic").target_type,
            CubicTargetType::Heal
        );
    }
}
