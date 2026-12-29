//! The XP needed for each level (`data/stats/players/experience.xml`) and the highest
//! level.
//!
//! [`ExperienceData::max_level`] is one more than the highest level a character can reach,
//! here 81 for level 80. The most XP a character can have is one point less than what level
//! 81 needs, so the table must have that extra row.
//!
//! `max_level` is the smaller one of the table's `maxLevel` + 1 and the setting
//! `MaximumPlayerLevel` + 1. Rows above it are not loaded, and asking for them gives the
//! last row.

use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

pub const EXPERIENCE_FILE: &str = "data/stats/players/experience.xml";

/// `MaximumPlayerLevel` + 1 with the default settings, for the tests. The server passes the
/// real value in `DataOptions`.
pub const DIST_PLAYER_MAXIMUM_LEVEL: i32 = 81;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ExperienceData {
    /// The total XP needed to reach each level.
    exp_for_level: Vec<i64>,
    /// One more than the highest level a player can reach (see the module description).
    pub max_level: u8,
}

impl ExperienceData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    /// The table with the default `MaximumPlayerLevel`.
    pub fn load_from(file_path: &str) -> Self {
        Self::load_from_with(file_path, DIST_PLAYER_MAXIMUM_LEVEL)
    }

    /// `player_maximum_level` is the setting + 1, as stored in
    /// [`crate::config::CharacterConfig::maximum_player_level`].
    pub fn load_from_with(file_path: &str, player_maximum_level: i32) -> Self {
        let full_path = format!("{file_path}{EXPERIENCE_FILE}");
        let content = std::fs::read_to_string(&full_path).unwrap_or_else(|e| {
            let cwd = std::env::current_dir().unwrap();
            panic!("ExperienceData: cannot read {full_path}: {e}, CWD: {cwd:?}")
        });
        let mut reader = Reader::from_str(&content);
        let mut table_max_level = 0i32;
        let mut entries: Vec<(u8, i64)> = Vec::new();

        loop {
            match reader.read_event() {
                Ok(Event::Empty(e)) | Ok(Event::Start(e)) => match e.name().as_ref() {
                    "table" => {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref() == "maxLevel" {
                                table_max_level = a.value.parse().unwrap_or(0);
                            }
                        }
                    }
                    "experience" => {
                        let mut level = 0i32;
                        let mut tolevel = 0i64;
                        for a in e.attributes().flatten() {
                            match a.key.as_ref() {
                                "level" => level = a.value.parse().unwrap_or(0),
                                "tolevel" => tolevel = a.value.parse().unwrap_or(0),
                                _ => {}
                            }
                        }
                        // Skip the rows above the highest level.
                        let max_level = (table_max_level + 1).min(player_maximum_level);
                        if level > player_maximum_level || level > max_level {
                            continue;
                        }
                        entries.push((level as u8, tolevel));
                    }
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Err(e) => panic!("ExperienceData: parse error in {EXPERIENCE_FILE}: {e}"),
                _ => {}
            }
        }

        // One more than the highest level in the file, but at most the highest level that
        // players can reach.
        let max_level = (table_max_level + 1).min(player_maximum_level).max(0) as u8;
        let top = entries.iter().map(|(l, _)| *l).max().unwrap_or(0) as usize;
        let mut exp_for_level = vec![0i64; top + 1];
        for (level, tolevel) in entries {
            exp_for_level[level as usize] = tolevel;
        }
        info!("ExperienceData: Loaded {} levels.", top);
        info!("ExperienceData: Max Player Level is {}.", max_level - 1);
        Self {
            exp_for_level,
            max_level,
        }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            exp_for_level: vec![0, 0],
            max_level: 0,
        }
    }

    /// Synthetic cumulative table for unit tests: `table[level] = tolevel`.
    #[doc(hidden)]
    pub fn from_table(exp_for_level: Vec<i64>, max_level: u8) -> Self {
        Self {
            exp_for_level,
            max_level,
        }
    }

    /// The total XP needed for the level. A level above the table gives the last row.
    pub fn exp_for_level(&self, level: i32) -> i64 {
        let idx = level.clamp(1, self.exp_for_level.len() as i32 - 1) as usize;
        self.exp_for_level[idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    /// The table and the setting both say 80, so `max_level` is 81.
    #[test]
    fn the_dist_table_is_clamped_to_the_configured_maximum() {
        let data = ExperienceData::load_from(DIST);
        assert_eq!(data.max_level, 81, "MAX_LEVEL = min(80 + 1, 80 + 1)");

        // Rows above the limit were not loaded, so they give the last one.
        let at_cap = data.exp_for_level(81);
        assert!(at_cap > 0, "level 81's row is the cap's own threshold");
        assert_eq!(data.exp_for_level(86), at_cap, "row 86 was not loaded");
        assert_eq!(data.exp_for_level(999), at_cap);
    }

    /// If the setting allows more, the table's own maximum counts.
    #[test]
    fn the_table_keeps_its_own_maximum_when_the_config_allows() {
        let data = ExperienceData::load_from_with(DIST, 200);
        // The table's highest row is level 81, with 6,300,000,000 XP.
        assert_eq!(data.max_level, 81, "80 + 1, unclamped");
        assert_eq!(
            data.exp_for_level(81),
            6_300_000_000,
            "the top row is loaded"
        );
        assert!(data.exp_for_level(81) > data.exp_for_level(80));
        assert_eq!(data.exp_for_level(200), data.exp_for_level(81));
    }

    /// A lower `MaximumPlayerLevel` moves both halves: the cap and how much of
    /// the table is read.
    #[test]
    fn a_lower_maximum_player_level_truncates_the_table() {
        let data = ExperienceData::load_from_with(DIST, 41);
        assert_eq!(data.max_level, 41, "a level-40 server");
        let at_cap = data.exp_for_level(41);
        assert_eq!(data.exp_for_level(42), at_cap, "nothing above 41 loaded");
        assert!(at_cap > data.exp_for_level(40));
    }
}
