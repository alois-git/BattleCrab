//! Port of CT_0's `data/xml/KarmaLossData` (Classic's `KarmaData`) —
//! `data/stats/players/karmaLoss.xml` (`<modifier level= val=>`), the per-level
//! divisor in `Formulas.calculateKarmaLost` (`getModifier(player.getLevel())`).
//!
//! One number per level, and it is what makes karma decay *slower* the higher a
//! PK is: the level-1 divisor is 0.77 and the level-80 one is 33, so the same
//! experience buys a level-80 character roughly a 40th of the redemption it
//! buys a beginner. Without this table the port had no karma decay at all — a
//! PK could never work their reputation off by hunting, only by dying.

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

    /// Java `KarmaLossData.getModifier(level)`.
    ///
    /// CT_0 keeps a `double[PLAYER_MAXIMUM_LEVEL]` (81 here) pre-filled with
    /// `1.0`, skips rows at `level >= PLAYER_MAXIMUM_LEVEL`, and answers a level
    /// at or past the cap with the array's last slot (80). The shipped file
    /// declares every level 1–80, so answering from the declared row — and,
    /// past the file's end, from the highest row below — gives Java's value at
    /// every level a character can hold.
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

    /// The shipped table loads, and the divisor climbs steeply with level —
    /// which is the whole mechanic: redemption by hunting gets slower the
    /// deeper a PK is.
    #[test]
    fn real_dist_karma_table_loads() {
        let d = dist::karma();
        assert_eq!(
            d.multiplier(1),
            Some(0.772184315),
            "the level-1 divisor, verbatim from CT_0's karmaLoss.xml"
        );
        assert_eq!(d.multiplier(80), Some(32.98828968), "and the last row");

        let (low, high) = (d.multiplier(20).unwrap(), d.multiplier(70).unwrap());
        assert!(
            high > low * 5.0,
            "the divisor grows by more than 5x over 50 levels ({low} → {high})"
        );

        // Past the file's end, the top row stands in rather than vanishing.
        // (Java: `getModifier(level >= 81)` → `_levelModifiers[80]`.)
        assert_eq!(d.multiplier(150), d.multiplier(80));
    }
}
