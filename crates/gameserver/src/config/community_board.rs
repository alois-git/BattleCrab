//! The community board settings in `General.ini` and `Custom/CommunityBoard.ini`.
//!
//! With `CustomCommunityBoard`, the board offers buffs, healing, teleports, shops and
//! premium time. The teleports are stored by the name that the `_bbsteleport;<name>` bypass
//! uses.

use std::collections::{HashMap, HashSet};

use commons::config::PropertiesParser;

use super::general::GENERAL_CONFIG_FILE;

pub const CUSTOM_COMMUNITY_BOARD_CONFIG_FILE: &str = "config/Custom/CommunityBoard.ini";

/// The settings of the community board.
#[derive(Debug, Clone)]
pub struct CommunityBoardConfig {
    /// `General.ini` `EnableCommunityBoard`: the master switch. When off the
    /// board answers `THE_COMMUNITY_SERVER_IS_CURRENTLY_OFFLINE`.
    pub enabled: bool,
    /// `BBSDefault`: the page that the board button opens (`RequestShowBoard`).
    pub bbs_default: String,
    /// `CustomCommunityBoard`: uses the custom board instead of the original forum. Its
    /// pages are in the folder `Custom/`.
    pub custom_enabled: bool,

    /// The item that pays for the actions of the board.
    pub currency_id: i32,
    pub enable_teleports: bool,
    pub enable_buffs: bool,
    pub enable_heal: bool,
    pub enable_delevel: bool,

    pub teleport_price: i64,
    pub buff_price: i64,
    pub heal_price: i64,
    pub delevel_price: i64,

    /// `CommunityKarmaDisabled`: refuse the board to players with negative
    /// reputation (karma).
    pub karma_disabled: bool,
    /// `CommunityCastAnimations`: play the buff cast animation to the caster.
    pub cast_animations: bool,

    /// Players can buy premium time on the board. The premium system must be on as well.
    pub community_premium_system: bool,
    /// The item that pays for premium time.
    pub premium_coin_id: i32,
    pub premium_price_per_day: i64,

    /// `CommunityAvailableBuffs`: the skills that the board may cast. Any other skill in a
    /// request is ignored, because a player could have forged it.
    pub available_buffs: HashSet<i32>,
    /// `CommunityTeleportList`: `_bbsteleport;<name>` → destination.
    pub available_teleports: HashMap<String, (i32, i32, i32)>,
}

impl Default for CommunityBoardConfig {
    fn default() -> Self {
        // Off by default, so that tests start with an ordinary server.
        Self {
            enabled: false,
            bbs_default: "_bbshome".to_string(),
            custom_enabled: false,
            currency_id: 57,
            enable_teleports: true,
            enable_buffs: true,
            enable_heal: true,
            enable_delevel: false,
            teleport_price: 0,
            buff_price: 0,
            heal_price: 0,
            delevel_price: 0,
            karma_disabled: true,
            cast_animations: false,
            community_premium_system: true,
            premium_coin_id: 57,
            premium_price_per_day: 1_000_000,
            available_buffs: HashSet::new(),
            available_teleports: HashMap::new(),
        }
    }
}

impl CommunityBoardConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        let general = PropertiesParser::load_rel(root, GENERAL_CONFIG_FILE);
        let cb = PropertiesParser::load_rel(root, CUSTOM_COMMUNITY_BOARD_CONFIG_FILE);
        Self::from_parsers(&general, &cb)
    }

    /// Separate from loading, so that tests can pass their own files.
    pub fn from_parsers(general: &PropertiesParser, cb: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enabled: general.get_bool("EnableCommunityBoard", true),
            bbs_default: general.get_string("BBSDefault", &d.bbs_default),
            custom_enabled: cb.get_bool("CustomCommunityBoard", d.custom_enabled),
            currency_id: cb.get_int("CommunityCurrencyId", d.currency_id),
            enable_teleports: cb.get_bool("CommunityEnableTeleports", d.enable_teleports),
            enable_buffs: cb.get_bool("CommunityEnableBuffs", d.enable_buffs),
            enable_heal: cb.get_bool("CommunityEnableHeal", d.enable_heal),
            enable_delevel: cb.get_bool("CommunityEnableDelevel", d.enable_delevel),
            teleport_price: cb.get_long("CommunityTeleportPrice", d.teleport_price),
            buff_price: cb.get_long("CommunityBuffPrice", d.buff_price),
            heal_price: cb.get_long("CommunityHealPrice", d.heal_price),
            delevel_price: cb.get_long("CommunityDelevelPrice", d.delevel_price),
            karma_disabled: cb.get_bool("CommunityKarmaDisabled", d.karma_disabled),
            cast_animations: cb.get_bool("CommunityCastAnimations", d.cast_animations),
            community_premium_system: cb
                .get_bool("CommunityPremiumSystem", false),
            premium_coin_id: cb.get_int("CommunityPremiumBuyCoinId", d.premium_coin_id),
            premium_price_per_day: cb
                .get_long("CommunityPremiumPricePerDay", d.premium_price_per_day),
            available_buffs: cb
                .get_string("CommunityAvailableBuffs", "1035,1036,1389,1045,1048,1059,1062,1388,1077,1078,1085,1086,1087,1204,1240,1242,1259,1268,1303,1304")
                .split(',')
                .filter_map(|s| s.trim().parse::<i32>().ok())
                .collect(),
            available_teleports: parse_teleport_list(
                &cb.get_string("CommunityTeleportList", SHIPPED_TELEPORT_LIST),
            ),
        }
    }
}

const SHIPPED_TELEPORT_LIST: &str = "Giran,82698,148638,-3473;Aden,147450,27064,-2208;\
     Goddard,147725,-56517,-2780;Rune,44070,-50243,-796;Dion,18748,145437,-3132;\
     Oren,82321,55139,-1529;Gludio,-14225,123540,-3121;Schuttgart,87358,-141982,-1341;\
     Heine,111115,219017,-3547;Gludin,-83063,150791,-3133;Hunters,116589,76268,-2734;";

/// Reads `name,x,y,z;…`. Malformed entries are skipped.
fn parse_teleport_list(raw: &str) -> HashMap<String, (i32, i32, i32)> {
    raw.split(';')
        .filter_map(|entry| {
            let fields: Vec<&str> = entry.split(',').map(str::trim).collect();
            match fields[..] {
                [name, x, y, z] if !name.is_empty() => Some((
                    name.to_string(),
                    (x.parse().ok()?, y.parse().ok()?, z.parse().ok()?),
                )),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(path: &str) -> String {
        format!("{}/../../dist/game/{path}", env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn loads_dist_community_board_values() {
        let general = PropertiesParser::load(dist("config/General.ini"));
        let cb = PropertiesParser::load(dist("config/Custom/CommunityBoard.ini"));
        let c = CommunityBoardConfig::from_parsers(&general, &cb);
        assert!(c.enabled, "EnableCommunityBoard=True");
        assert_eq!(c.bbs_default, "_bbshome", "BBSDefault=_bbshome");
        assert!(!c.custom_enabled, "CustomCommunityBoard=False");
        assert_eq!(c.currency_id, 57, "CommunityCurrencyId=57");
        assert!(c.enable_heal, "CommunityEnableHeal=True");
        assert!(!c.enable_delevel, "CommunityEnableDelevel=False");
        assert!(c.karma_disabled, "CommunityKarmaDisabled=True");
        assert!(
            c.available_buffs.contains(&1204),
            "Wind Walk (1204) whitelisted"
        );
        assert!(
            c.available_buffs.contains(&1085),
            "Acumen (1085) whitelisted"
        );
    }

    #[test]
    fn loads_the_shipped_teleport_list() {
        let general = PropertiesParser::load(dist("config/General.ini"));
        let cb = PropertiesParser::load(dist("config/Custom/CommunityBoard.ini"));
        let tps = CommunityBoardConfig::from_parsers(&general, &cb).available_teleports;
        assert_eq!(tps.len(), 11);
        assert_eq!(tps.get("Giran"), Some(&(82698, 148638, -3473)));
        assert_eq!(tps.get("Hunters"), Some(&(116589, 76268, -2734)));
    }
}
