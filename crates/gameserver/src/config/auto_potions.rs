//! `Custom/AutoPotions.ini`: with `.apon`, a player drinks potions automatically when HP,
//! CP or MP is low.

use commons::config::PropertiesParser;

pub const AUTO_POTIONS_CONFIG_FILE: &str = "config/Custom/AutoPotions.ini";

/// One of the three pools the loop watches.
#[derive(Debug, Clone, Default)]
pub struct AutoPotionPool {
    pub enabled: bool,
    /// Below this percentage of the pool's maximum, drink.
    pub percentage: i32,
    /// The potions in order of preference. The first one that the player carries is used.
    pub item_ids: Vec<i32>,
}

impl AutoPotionPool {
    fn from_parser(p: &PropertiesParser, pool: &str, default_item_ids: &str) -> Self {
        Self {
            enabled: p.get_bool(&format!("Auto{pool}Enabled"), true),
            percentage: p.get_int(&format!("Auto{pool}Percentage"), 70),
            item_ids: p
                .get_string(&format!("Auto{pool}ItemIds"), default_item_ids)
                .split(',')
                .filter_map(|id| id.trim().parse().ok())
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AutoPotionsConfig {
    pub enabled: bool,
    /// If false, a player in a match is removed from the loop.
    pub in_olympiad: bool,
    /// `AutoPotionMinimumLevel` (1) — checked when the command is *typed*, not
    /// on the tick, so a lower-level character who somehow joined keeps going.
    pub minimum_level: i32,
    pub cp: AutoPotionPool,
    pub hp: AutoPotionPool,
    pub mp: AutoPotionPool,
}

impl AutoPotionsConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, AUTO_POTIONS_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        Self {
            enabled: p.get_bool("AutoPotionsEnabled", false),
            in_olympiad: p.get_bool("AutoPotionsInOlympiad", false),
            minimum_level: p.get_int("AutoPotionMinimumLevel", 1),
            cp: AutoPotionPool::from_parser(p, "Cp", "5592,5591"),
            hp: AutoPotionPool::from_parser(p, "Hp", "1540,1539,1061,1060"),
            mp: AutoPotionPool::from_parser(p, "Mp", "728"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_values_load() {
        let cfg = AutoPotionsConfig::load_from(crate::data::DIST_GAME);
        assert!(!cfg.enabled, "AutoPotionsEnabled = false");
        assert!(!cfg.in_olympiad, "and off during a match");
        assert_eq!(cfg.minimum_level, 1);
        assert!(cfg.hp.enabled && cfg.cp.enabled && cfg.mp.enabled);
        assert_eq!(cfg.hp.percentage, 70);
        assert_eq!(cfg.mp.percentage, 70);
        // The order is a preference ranking, so it has to survive the parse.
        assert_eq!(cfg.hp.item_ids, vec![1540, 1539, 1061, 1060]);
        assert_eq!(cfg.cp.item_ids, vec![5592, 5591]);
        assert_eq!(cfg.mp.item_ids, vec![728]);
    }
}
