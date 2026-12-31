//! `Custom/PvpRewardItem.ini`, `Custom/PvpTitleColor.ini`,
//! `Custom/ChatModeration.ini` and `Custom/NoblessMaster.ini`.

use commons::config::PropertiesParser;

pub const PVP_REWARD_ITEM_CONFIG_FILE: &str = "config/Custom/PvpRewardItem.ini";
pub const PVP_TITLE_COLOR_CONFIG_FILE: &str = "config/Custom/PvpTitleColor.ini";
pub const CHAT_MODERATION_CONFIG_FILE: &str = "config/Custom/ChatModeration.ini";
pub const NOBLESS_MASTER_CONFIG_FILE: &str = "config/Custom/NoblessMaster.ini";

/// `Custom/PvpRewardItem.ini`: an item for the killer after a PvP or PK kill.
#[derive(Debug, Clone)]
pub struct PvpRewardConfig {
    /// Reward for killing a flagged player.
    pub reward_pvp: bool,
    pub pvp_item_id: i32,
    pub pvp_item_amount: i64,
    /// `RewardPvpItemMessage` — send the "you obtained" line with it.
    pub pvp_message: bool,
    /// `RewardPkItem`: also gives the reward for killing a player who was not flagged.
    pub reward_pk: bool,
    pub pk_item_id: i32,
    pub pk_item_amount: i64,
    pub pk_message: bool,
    /// `DisableRewardsInInstances` and `DisableRewardsInPvpZones`. They apply to both
    /// rewards.
    pub disable_in_instances: bool,
    pub disable_in_pvp_zones: bool,
}

impl Default for PvpRewardConfig {
    fn default() -> Self {
        Self {
            reward_pvp: false,
            pvp_item_id: 57,
            pvp_item_amount: 1000,
            pvp_message: false,
            reward_pk: false,
            pk_item_id: 57,
            pk_item_amount: 500,
            pk_message: false,
            disable_in_instances: false,
            disable_in_pvp_zones: false,
        }
    }
}

impl PvpRewardConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            PVP_REWARD_ITEM_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            reward_pvp: p.get_bool("RewardPvpItem", d.reward_pvp),
            pvp_item_id: p.get_int("RewardPvpItemId", d.pvp_item_id),
            pvp_item_amount: p.get_long("RewardPvpItemAmount", d.pvp_item_amount),
            pvp_message: p.get_bool("RewardPvpItemMessage", true),
            reward_pk: p.get_bool("RewardPkItem", d.reward_pk),
            pk_item_id: p.get_int("RewardPkItemId", d.pk_item_id),
            pk_item_amount: p.get_long("RewardPkItemAmount", d.pk_item_amount),
            pk_message: p.get_bool("RewardPkItemMessage", true),
            disable_in_instances: p.get_bool("DisableRewardsInInstances", true),
            disable_in_pvp_zones: p.get_bool("DisableRewardsInPvpZones", true),
        }
    }
}

/// One rung of the PvP title ladder: at `kills` or more (and below the next
/// rung's), wear `title` in `color`.
#[derive(Debug, Clone)]
pub struct PvpRank {
    pub kills: i32,
    /// The color in the byte order of the client: blue, green, red.
    pub color: i32,
    pub title: String,
}

/// `Custom/PvpTitleColor.ini`: players get another title and color as their PvP kills grow.
#[derive(Debug, Clone, Default)]
pub struct PvpTitleColorConfig {
    pub enabled: bool,
    /// The five ranks, lowest first.
    pub ranks: Vec<PvpRank>,
}

impl PvpTitleColorConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            PVP_TITLE_COLOR_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        const SHIPPED: [(i32, &str, &str); 5] = [
            (500, "9C9C9C", "Sergeant"),
            (1000, "696969", "Lieutenant"),
            (1500, "4F4F4F", "Captain"),
            (2500, "363636", "Major"),
            (5000, "1C1C1C", "General"),
        ];
        let ranks = (1..=5)
            .zip(SHIPPED)
            .map(|(i, (kills, color, title))| PvpRank {
                kills: p.get_int(&format!("PvpAmount{i}"), kills),
                color: parse_hex_color(&p.get_string(&format!("ColorForAmount{i}"), color)),
                title: p.get_string(&format!("PvPTitleForAmount{i}"), title),
            })
            .collect();
        Self {
            enabled: p.get_bool("EnablePvPColorSystem", false),
            ranks,
        }
    }

    /// The highest rank that this number of kills earns, or `None` below the first.
    pub fn rank_for(&self, pvp_kills: i32) -> Option<&PvpRank> {
        if !self.enabled {
            return None;
        }
        self.ranks
            .iter()
            .rev()
            .find(|r| pvp_kills >= r.kills && r.kills != i32::MAX)
    }
}

fn parse_hex_color(raw: &str) -> i32 {
    i32::from_str_radix(raw.trim(), 16).unwrap_or(0)
}

/// `Custom/ChatModeration.ini` + `Custom/NoblessMaster.ini`.
#[derive(Debug, Clone)]
pub struct CustomNpcConfig {
    /// `ChatAdmin`: allows `.banchat` and `.unbanchat`. The player needs the same access
    /// level as for the `//` commands.
    pub chat_admin: bool,
    /// The Noblesse Master sells the noblesse status from a certain level on. No spawn file
    /// places this NPC (1003000), so a GM has to spawn it.
    pub nobless_master_enabled: bool,
    pub nobless_master_level: i32,
    /// `ItemId` / `ItemCount` — the price of the nobless (none when the
    /// count is 0).
    pub nobless_master_item_id: i32,
    pub nobless_master_item_count: i64,
    /// `RewardTiara`: also gives the Noblesse Tiara (7694).
    pub nobless_master_tiara: bool,
}

impl Default for CustomNpcConfig {
    fn default() -> Self {
        Self {
            chat_admin: false,
            nobless_master_enabled: false,
            nobless_master_level: 80,
            nobless_master_item_id: 57,
            nobless_master_item_count: 0,
            nobless_master_tiara: true,
        }
    }
}

impl CustomNpcConfig {
    pub fn load_from(root: &str) -> Self {
        let d = Self::default();
        let chat = PropertiesParser::load_rel(root, CHAT_MODERATION_CONFIG_FILE);
        let nobless = PropertiesParser::load_rel(root, NOBLESS_MASTER_CONFIG_FILE);
        Self {
            chat_admin: chat.get_bool("ChatAdmin", true),
            nobless_master_enabled: nobless.get_bool("Enabled", d.nobless_master_enabled),
            nobless_master_level: nobless.get_int("LevelRequirement", d.nobless_master_level),
            nobless_master_item_id: nobless.get_int("ItemId", d.nobless_master_item_id),
            nobless_master_item_count: i64::from(
                nobless.get_int("ItemCount", d.nobless_master_item_count as i32),
            ),
            nobless_master_tiara: nobless.get_bool("RewardTiara", d.nobless_master_tiara),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    #[test]
    fn dist_values_load() {
        let pvp = PvpRewardConfig::load_from(DIST);
        assert!(!pvp.reward_pvp, "RewardPvpItem = False");
        assert_eq!((pvp.pvp_item_id, pvp.pvp_item_amount), (57, 1000));
        assert!(!pvp.reward_pk, "the PK arm ships off");
        assert!(pvp.disable_in_instances && pvp.disable_in_pvp_zones);

        let npc = CustomNpcConfig::load_from(DIST);
        assert!(npc.chat_admin && !npc.nobless_master_enabled);
        assert_eq!(npc.nobless_master_level, 80);
    }

    /// The ladder: below the first rung nothing applies; each threshold is
    /// inclusive; the top rung is open-ended.
    #[test]
    fn the_pvp_ladder_picks_the_right_rung() {
        let mut cfg = PvpTitleColorConfig::load_from(DIST);
        assert!(!cfg.enabled, "EnablePvPColorSystem = False");
        cfg.enabled = true;
        assert!(cfg.rank_for(499).is_none(), "below the first rung");
        assert_eq!(cfg.rank_for(500).unwrap().title, "Sergeant");
        assert_eq!(cfg.rank_for(999).unwrap().title, "Sergeant");
        assert_eq!(cfg.rank_for(1000).unwrap().title, "Lieutenant");
        assert_eq!(cfg.rank_for(4999).unwrap().title, "Major");
        assert_eq!(cfg.rank_for(1_000_000).unwrap().title, "General");
        // `9C9C9C` is read as the client's BBGGRR int, not as RGB.
        assert_eq!(cfg.rank_for(500).unwrap().color, 0x9C_9C_9C);
    }

    /// Disabled → no rung at any count, so nothing overwrites a player's title.
    #[test]
    fn a_disabled_ladder_never_applies() {
        let mut cfg = PvpTitleColorConfig::load_from(DIST);
        cfg.enabled = false;
        assert!(cfg.rank_for(1_000_000).is_none());
    }
}
