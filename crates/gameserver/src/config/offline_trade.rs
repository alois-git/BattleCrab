//! `Custom/OfflineTrade.ini`: private stores that stay open after their owner has left the
//! game.

use commons::config::PropertiesParser;

pub const OFFLINE_TRADE_CONFIG_FILE: &str = "config/Custom/OfflineTrade.ini";

#[derive(Debug, Clone)]
pub struct OfflineTradeConfig {
    /// `OfflineTradeEnable` — sell / package-sell / buy stores may go offline.
    pub trade_enable: bool,
    /// Manufacture stores can stay open too.
    pub craft_enable: bool,
    /// `OfflineModeInPeaceZone` — refuse offline mode outside a peace zone.
    pub mode_in_peace_zone: bool,
    /// `OfflineModeNoDamage` — an offline shop cannot be damaged.
    pub mode_no_damage: bool,
    /// Gives the names of offline traders another color. The value is a hex number.
    pub set_name_color: bool,
    pub name_color: i32,
    /// Visual effects for offline traders. Each trader gets one of them at random. Unknown
    /// names are skipped.
    pub abnormal_effects: Vec<i16>,
    /// `RestoreOffliners` — restore the stored shops at boot.
    pub restore_offliners: bool,
    /// Stores older than this many days are not restored. 0 means no limit.
    pub max_days: i32,
    /// `OfflineDisconnectFinished` — an offline shop that sells out (its store
    /// type drops to NONE) leaves the world instead of standing there empty.
    pub disconnect_finished: bool,
    /// `OfflineDisconnectSameAccount` — logging in on the same account kicks
    /// that account's offline shops out of the world.
    pub disconnect_same_account: bool,
    /// `StoreOfflineTradeInRealtime` — write the shop's rows after every
    /// transaction instead of only at shutdown.
    pub store_in_realtime: bool,
    /// `EnableOfflineCommand` — the `.offline` voiced command.
    pub enable_offline_command: bool,
}

impl Default for OfflineTradeConfig {
    /// The feature is off, and the other values are those of a missing file.
    fn default() -> Self {
        Self {
            trade_enable: false,
            craft_enable: false,
            mode_in_peace_zone: false,
            mode_no_damage: false,
            set_name_color: false,
            name_color: 0x0080_8080,
            abnormal_effects: Vec::new(),
            restore_offliners: false,
            max_days: 10,
            disconnect_finished: true,
            disconnect_same_account: false,
            store_in_realtime: true,
            enable_offline_command: true,
        }
    }
}

impl OfflineTradeConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, OFFLINE_TRADE_CONFIG_FILE))
    }

    fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            trade_enable: p.get_bool("OfflineTradeEnable", true),
            craft_enable: p.get_bool("OfflineCraftEnable", true),
            mode_in_peace_zone: p.get_bool("OfflineModeInPeaceZone", true),
            mode_no_damage: p.get_bool("OfflineModeNoDamage", true),
            set_name_color: p.get_bool("OfflineSetNameColor", true),
            // The ini file has a hex number without `0x`.
            name_color: i32::from_str_radix(p.get_string("OfflineNameColor", "808080").trim(), 16)
                .unwrap_or(d.name_color),
            abnormal_effects: p
                .get_string("OfflineAbnormalEffect", "")
                .split(&[',', ';'][..])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .filter_map(crate::model::skill::abnormal::abnormal_visual_index)
                .collect(),
            restore_offliners: p.get_bool("RestoreOffliners", true),
            max_days: p.get_int("OfflineMaxDays", 0),
            disconnect_finished: p.get_bool("OfflineDisconnectFinished", d.disconnect_finished),
            disconnect_same_account: p
                .get_bool("OfflineDisconnectSameAccount", d.disconnect_same_account),
            store_in_realtime: p.get_bool("StoreOfflineTradeInRealtime", d.store_in_realtime),
            enable_offline_command: p.get_bool("EnableOfflineCommand", d.enable_offline_command),
        }
    }

    pub fn any_enabled(&self) -> bool {
        self.trade_enable || self.craft_enable
    }
}
