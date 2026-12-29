//! `Custom/AutoPlay.ini`: the auto-hunting that a player controls with `.play` and an HTML
//! panel.

use std::collections::HashSet;

use commons::config::PropertiesParser;

pub const AUTO_PLAY_CONFIG_FILE: &str = "config/Custom/AutoPlay.ini";

#[derive(Debug, Clone)]
pub struct AutoPlayConfig {
    pub enabled: bool,
    /// `EnableAutoPotion`, `EnableAutoSkill` and `EnableAutoItem` decide which parts the
    /// panel offers. What is not offered cannot be set up.
    pub potion: bool,
    pub skill: bool,
    pub item: bool,
    /// Party members attack the target of their leader, and follow the leader when there is
    /// no target.
    pub assist_leader: bool,
    /// `AutoPlayPremium`: only for premium accounts.
    pub premium_only: bool,
    /// `DisabledSkillIds` / `DisabledItemIds` — both empty here.
    pub disabled_skills: HashSet<i32>,
    pub disabled_items: HashSet<i32>,
}

impl Default for AutoPlayConfig {
    /// The three sub-panels are on unless the file says otherwise, so `Default` cannot be
    /// derived.
    fn default() -> Self {
        Self {
            enabled: false,
            potion: true,
            skill: true,
            item: true,
            assist_leader: false,
            premium_only: false,
            disabled_skills: HashSet::new(),
            disabled_items: HashSet::new(),
        }
    }
}

impl AutoPlayConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, AUTO_PLAY_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        let ids = |key: &str, default: &str| {
            p.get_string(key, default)
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect()
        };
        Self {
            enabled: p.get_bool("EnableAutoPlay", d.enabled),
            potion: p.get_bool("EnableAutoPotion", d.potion),
            skill: p.get_bool("EnableAutoSkill", d.skill),
            item: p.get_bool("EnableAutoItem", d.item),
            assist_leader: p.get_bool("AssistLeader", d.assist_leader),
            premium_only: p.get_bool("AutoPlayPremium", d.premium_only),
            disabled_skills: ids("DisabledSkillIds", "42"),
            disabled_items: ids("DisabledItemIds", ""),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_values_load() {
        let cfg = AutoPlayConfig::load_from(crate::data::DIST_GAME);
        assert!(!cfg.enabled, "EnableAutoPlay = False");
        assert!(cfg.potion && cfg.skill && cfg.item, "all three sub-panels");
        assert!(!cfg.assist_leader, "party assist ships off");
        assert!(!cfg.premium_only, "AutoPlayPremium = False");
        assert_eq!(
            cfg.disabled_skills,
            HashSet::from([42]),
            "DisabledSkillIds = 42"
        );
        assert!(cfg.disabled_items.is_empty());
    }

    #[test]
    fn the_sub_panels_default_on() {
        let d = AutoPlayConfig::default();
        assert!(d.potion && d.skill && d.item);
        assert!(!d.enabled, "but the feature itself is off");
    }
}
