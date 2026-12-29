//! How slowly karma goes down, by level (`data/stats/players/karmaLoss.xml`). The XP gained
//! is divided by this number. It is 0.77 at level 1 and 33 at level 80, so a high-level
//! character needs about 40 times as much XP.

use crate::data::xml;
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const KARMA_FILE: &str = "data/stats/players/karmaLoss.xml";

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct KarmaData {
    by_level: HashMap<i32, f64>,
}

impl KarmaData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let full_path = format!("{file_path}{KARMA_FILE}");
        let content = std::fs::read_to_string(&full_path).unwrap_or_else(|e| {
            let cwd = std::env::current_dir().unwrap();
            panic!("KarmaData: cannot read {full_path}: {e}, CWD: {cwd:?}")
        });
        let mut by_level = HashMap::new();
        for event in xml::events(&content) {
            match event {
                Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "modifier" => {
                    let attr = |key: &str| xml::attr_str(&e, key);
                    let (Some(level), Some(val)) = (
                        attr("level").and_then(|v| v.parse::<i32>().ok()),
                        attr("val").and_then(|v| v.parse::<f64>().ok()),
                    ) else {
                        continue;
                    };
                    by_level.insert(level, val);
                }
                _ => {}
            }
        }
        info!("KarmaData: Loaded {} karma modifiers.", by_level.len());
        Self { by_level }
    }

    /// The divisor for this level. Above the last level in the file, the last one counts.
    pub fn multiplier(&self, level: i32) -> Option<f64> {
        self.by_level.get(&level).copied().or_else(|| {
            self.by_level
                .iter()
                .filter(|(l, _)| **l <= level)
                .max_by_key(|(l, _)| **l)
                .map(|(_, v)| *v)
        })
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            by_level: HashMap::new(),
        }
    }

    #[cfg(test)]
    pub fn insert_for_test(&mut self, level: i32, val: f64) {
        self.by_level.insert(level, val);
    }
}

#[cfg(test)]
mod tests {
    use crate::data::dist;

    /// The divisor grows quickly with the level, so a character of a high level loses less
    /// karma for each monster.
    #[test]
    fn real_dist_karma_table_loads() {
        let d = dist::karma();
        assert_eq!(
            d.multiplier(1),
            Some(0.772184315),
            "the level-1 divisor, verbatim from CT_0's karmaLoss.xml"
        );
        assert_eq!(d.multiplier(80), Some(29.77769028), "and the last row");

        let (low, high) = (d.multiplier(20).unwrap(), d.multiplier(70).unwrap());
        assert!(
            high > low * 5.0,
            "the divisor grows by more than 5x over 50 levels ({low} → {high})"
        );

        // Above the last level in the file, the last one counts.
        assert_eq!(d.multiplier(150), d.multiplier(80));
    }
}
