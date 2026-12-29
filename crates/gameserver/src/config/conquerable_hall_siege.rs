//! `ConquerableHallSiege.ini`, CT_0 `ConquerableHallSiegeConfig`: the rules
//! shared by the six clan halls won in a siege.

use commons::config::PropertiesParser;

pub const CONQUERABLE_HALL_SIEGE_CONFIG_FILE: &str = "config/ConquerableHallSiege.ini";

#[derive(Debug, Clone)]
pub struct ConquerableHallSiegeConfig {
    /// `MinClanLevel`: the lowest clan level that may register.
    pub min_clan_level: i32,
    /// `MaxAttackers`: the most clans one hall accepts.
    pub max_attackers: usize,
}

/// The shipped values, built without a parser so that a default does not
/// log a missing-key warning per field.
impl Default for ConquerableHallSiegeConfig {
    fn default() -> Self {
        Self {
            min_clan_level: 4,
            max_attackers: 10,
        }
    }
}

impl ConquerableHallSiegeConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            CONQUERABLE_HALL_SIEGE_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        Self {
            min_clan_level: p.get_int("MinClanLevel", 4),
            max_attackers: p.get_int("MaxAttackers", 10).max(0) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_dist_file() {
        let cfg = ConquerableHallSiegeConfig::load_from(crate::data::DIST_GAME);
        assert_eq!(cfg.min_clan_level, 4);
        assert_eq!(cfg.max_attackers, 10);
    }
}
