//! `PVP.ini`: how long a player stays flagged, and what happens after a PK kill.
//!
//! Some of its keys are read elsewhere: those for vampiric attacks in `character`, and
//! those for dropped items in `rates`. The anti-feed keys have no effect.

use commons::config::PropertiesParser;

pub const PVP_CONFIG_FILE: &str = "config/PVP.ini";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PvpConfig {
    /// `PvPVsNormalTime` (ms) — how long the flag lasts once the player has
    /// attacked somebody who was not flagged.
    pub pvp_normal_time_ms: i32,
    /// `PvPVsPvPTime` (ms) — the shorter flag for everything else.
    pub pvp_pvp_time_ms: i32,
    /// Whether killing a player with karma counts as a PvP kill.
    pub karma_award_pk_kill: bool,
    /// Whether a GM drops items at death like other players.
    pub karma_drop_gm: bool,
}

impl Default for PvpConfig {
    fn default() -> Self {
        Self {
            pvp_normal_time_ms: 40_000,
            pvp_pvp_time_ms: 20_000,
            karma_award_pk_kill: false,
            karma_drop_gm: false,
        }
    }
}

impl PvpConfig {
    pub fn load_from(root: &str) -> Self {
        let d = Self::default();
        let p = PropertiesParser::load_rel(root, PVP_CONFIG_FILE);
        Self {
            pvp_normal_time_ms: p.get_int("PvPVsNormalTime", d.pvp_normal_time_ms),
            pvp_pvp_time_ms: p.get_int("PvPVsPvPTime", d.pvp_pvp_time_ms),
            karma_award_pk_kill: p.get_bool("AwardPKKillPVPPoint", d.karma_award_pk_kill),
            karma_drop_gm: p.get_bool("CanGMDropEquipment", d.karma_drop_gm),
        }
    }

    /// The flag duration in 100 ms ticks, which is what the PvP flag task
    /// counts in.
    pub fn normal_ticks(&self) -> u64 {
        crate::scheduler::ms_to_ticks(self.pvp_normal_time_ms)
    }
    pub fn pvp_ticks(&self) -> u64 {
        crate::scheduler::ms_to_ticks(self.pvp_pvp_time_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The defaults above claim to be the shipped values; hold them to it, the
    /// way `grand_boss` does. A drifted default is a production/test split that
    /// nothing else would catch.
    #[test]
    fn default_config_matches_the_shipped_ini() {
        let loaded = PvpConfig::load_from(crate::data::DIST_GAME);
        assert_eq!(loaded, PvpConfig::default());
        assert!(!loaded.karma_award_pk_kill, "killing a PK is no pvp kill");
    }
}
