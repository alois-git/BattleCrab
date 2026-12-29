//! The small files in `config/Custom/`, with one struct for each file.

use commons::config::PropertiesParser;

pub const ALLOWED_PLAYER_RACES_CONFIG_FILE: &str = "config/Custom/AllowedPlayerRaces.ini";
pub const BANKING_CONFIG_FILE: &str = "config/Custom/Banking.ini";
pub const BOSS_ANNOUNCEMENTS_CONFIG_FILE: &str = "config/Custom/BossAnnouncements.ini";
pub const ONLINE_INFO_CONFIG_FILE: &str = "config/Custom/OnlineInfo.ini";
pub const PRIVATE_STORE_RANGE_CONFIG_FILE: &str = "config/Custom/PrivateStoreRange.ini";
pub const WALKER_BOT_PROTECTION_CONFIG_FILE: &str = "config/Custom/WalkerBotProtection.ini";
pub const CUSTOM_MAIL_MANAGER_CONFIG_FILE: &str = "config/Custom/CustomMailManager.ini";

/// `Custom/CustomMailManager.ini` — the inbound `custom_mail` table poll.
#[derive(Debug, Clone)]
pub struct CustomMailConfig {
    pub enabled: bool,
    /// The seconds between two checks for new mail.
    pub query_delay_secs: i32,
}

impl Default for CustomMailConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            query_delay_secs: 30,
        }
    }
}

impl CustomMailConfig {
    pub fn load_from(root: &str) -> Self {
        let d = Self::default();
        let p = PropertiesParser::load_rel(root, CUSTOM_MAIL_MANAGER_CONFIG_FILE);
        Self {
            enabled: p.get_bool("CustomMailManagerEnabled", d.enabled),
            query_delay_secs: p.get_int("DatabaseQueryDelay", d.query_delay_secs),
        }
    }
}

/// `Custom/AllowedPlayerRaces.ini`: the races that players can create.
#[derive(Debug, Clone)]
pub struct AllowedRacesConfig {
    /// By race: 0 human, 1 elf, 2 dark elf, 3 orc, 4 dwarf.
    allowed: [bool; 5],
}

impl Default for AllowedRacesConfig {
    fn default() -> Self {
        Self { allowed: [true; 5] }
    }
}

impl AllowedRacesConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            ALLOWED_PLAYER_RACES_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        Self {
            allowed: [
                p.get_bool("AllowHuman", true),
                p.get_bool("AllowElf", true),
                p.get_bool("AllowDarkElf", true),
                p.get_bool("AllowOrc", true),
                p.get_bool("AllowDwarf", true),
            ],
        }
    }

    /// Test seam: build a config with an explicit allow-list.
    pub fn with_allowed_for_test(allowed: [bool; 5]) -> Self {
        Self { allowed }
    }

    /// Whether characters of this race can be created. An unknown race is allowed.
    pub fn allows(&self, race: i32) -> bool {
        usize::try_from(race)
            .ok()
            .and_then(|i| self.allowed.get(i).copied())
            .unwrap_or(true)
    }
}

/// `Custom/Banking.ini` — the `.deposit` / `.withdraw` voiced commands that
/// swap adena for goldbars at a fixed rate.
#[derive(Debug, Clone)]
pub struct BankingConfig {
    pub enabled: bool,
    /// `BankingGoldbarCount`: how many gold bars a deposit gives.
    pub goldbars: i64,
    /// `BankingAdenaCount`: how much adena a deposit costs.
    pub adena: i64,
}

impl Default for BankingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            goldbars: 1,
            adena: 500_000_000,
        }
    }
}

impl BankingConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, BANKING_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enabled: p.get_bool("BankingEnabled", d.enabled),
            goldbars: p.get_long("BankingGoldbarCount", d.goldbars),
            adena: p.get_long("BankingAdenaCount", 1000000000),
        }
    }
}

/// `Custom/BossAnnouncements.ini`: tells everyone when a boss appears. The two keys for
/// instances also announce a boss that appears inside one. There are no messages for a
/// defeat.
#[derive(Debug, Clone, Default)]
pub struct BossAnnouncementsConfig {
    pub raidboss_spawn: bool,
    pub raidboss_instance: bool,
    pub grandboss_spawn: bool,
    pub grandboss_instance: bool,
}

impl BossAnnouncementsConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            BOSS_ANNOUNCEMENTS_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        Self {
            raidboss_spawn: p.get_bool("RaidBossSpawnAnnouncements", false),
            raidboss_instance: p.get_bool("RaidBossInstanceAnnouncements", false),
            grandboss_spawn: p.get_bool("GrandBossSpawnAnnouncements", false),
            grandboss_instance: p.get_bool("GrandBossInstanceAnnouncements", false),
        }
    }
}

/// Three small files with one or a few keys each: `Custom/OnlineInfo.ini`,
/// `Custom/PrivateStoreRange.ini` and `Custom/WalkerBotProtection.ini`.
#[derive(Debug, Clone)]
pub struct CustomMiscConfig {
    /// `EnableOnlineCommand` — the `.online` player count.
    pub online_command: bool,
    /// How far a private store must be from other players who are sitting. This keeps the
    /// stores apart from each other.
    pub shop_min_range_from_player: i32,
    /// `ShopMinRangeFromNpc` (100) — the same distance from any NPC.
    pub shop_min_range_from_npc: i32,
    /// `L2WalkerProtection` — refuse a whisper whose text opens with an
    /// L2Walker bot-client command, and punish the sender.
    pub walker_protection: bool,
}

impl Default for CustomMiscConfig {
    fn default() -> Self {
        Self {
            online_command: false,
            shop_min_range_from_player: 50,
            shop_min_range_from_npc: 100,
            walker_protection: false,
        }
    }
}

impl CustomMiscConfig {
    pub fn load_from(root: &str) -> Self {
        let d = Self::default();
        let online = PropertiesParser::load_rel(root, ONLINE_INFO_CONFIG_FILE);
        let shop = PropertiesParser::load_rel(root, PRIVATE_STORE_RANGE_CONFIG_FILE);
        let walker = PropertiesParser::load_rel(root, WALKER_BOT_PROTECTION_CONFIG_FILE);
        Self {
            online_command: online.get_bool("EnableOnlineCommand", d.online_command),
            shop_min_range_from_player: shop
                .get_int("ShopMinRangeFromPlayer", d.shop_min_range_from_player),
            shop_min_range_from_npc: shop.get_int("ShopMinRangeFromNpc", d.shop_min_range_from_npc),
            walker_protection: walker.get_bool("L2WalkerProtection", d.walker_protection),
        }
    }
}

/// Commands that the bot program L2Walker sends as whispers. A whisper that starts with one
/// of them gives the bot away.
pub const WALKER_COMMAND_LIST: [&str; 8] = [
    "USESKILL", "USEITEM", "BUYITEM", "SELLITEM", "SAVEITEM", "LOADITEM", "MSG", "SET",
];

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    #[test]
    fn dist_values_load() {
        let banking = BankingConfig::load_from(DIST);
        assert!(!banking.enabled, "BankingEnabled = False");
        assert_eq!(banking.goldbars, 1);
        assert_eq!(banking.adena, 1_000_000_000);

        let misc = CustomMiscConfig::load_from(DIST);
        assert!(!misc.online_command, "EnableOnlineCommand = False");
        assert!(!misc.walker_protection, "L2WalkerProtection = False");
        assert_eq!(misc.shop_min_range_from_player, 50);
        assert_eq!(misc.shop_min_range_from_npc, 100);

        let boss = BossAnnouncementsConfig::load_from(DIST);
        assert!(
            !boss.raidboss_spawn && !boss.grandboss_spawn,
            "spawn lines off"
        );

        let races = AllowedRacesConfig::load_from(DIST);
        assert!(
            (0..5).all(|r| races.allows(r)),
            "every race is allowed on this dist"
        );
    }

    #[test]
    fn an_unknown_race_is_allowed() {
        let races = AllowedRacesConfig {
            allowed: [false; 5],
        };
        assert!(!races.allows(0));
        assert!(races.allows(9), "no arm for it in Java either");
        assert!(races.allows(-1));
    }
}
