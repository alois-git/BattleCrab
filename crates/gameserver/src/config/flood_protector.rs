//! `FloodProtector.ini`: fifteen limits on how often a client may do something.
//!
//! Each limit allows one request in a number of game ticks (100 ms each). Requests that
//! come too early are dropped. A client that sends more than `PunishmentLimit` of them can
//! be kicked, banned or jailed.

use commons::config::PropertiesParser;

pub const FLOOD_PROTECTOR_CONFIG_FILE: &str = "config/FloodProtector.ini";

/// The fifteen protector slots. The discriminant doubles as the index into
/// [`FloodProtectorsConfig::by_action`] and into the per-client runtime state,
/// so the two arrays cannot drift out of step with this list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum FloodAction {
    UseItem = 0,
    RollDice,
    ItemPetSummon,
    HeroVoice,
    GlobalChat,
    Subclass,
    DropItem,
    ServerBypass,
    MultiSell,
    Transaction,
    Manufacture,
    SendMail,
    CharacterSelect,
    ItemAuction,
    PlayerAction,
}

/// Every limit, in the order of the enum.
pub const ALL_FLOOD_ACTIONS: [FloodAction; FloodAction::COUNT] = [
    FloodAction::UseItem,
    FloodAction::RollDice,
    FloodAction::ItemPetSummon,
    FloodAction::HeroVoice,
    FloodAction::GlobalChat,
    FloodAction::Subclass,
    FloodAction::DropItem,
    FloodAction::ServerBypass,
    FloodAction::MultiSell,
    FloodAction::Transaction,
    FloodAction::Manufacture,
    FloodAction::SendMail,
    FloodAction::CharacterSelect,
    FloodAction::ItemAuction,
    FloodAction::PlayerAction,
];

impl FloodAction {
    pub const COUNT: usize = 15;

    pub fn index(self) -> usize {
        self as usize
    }

    /// The part of the key that names the limit, as in `FloodProtector<name>Interval`.
    pub fn key_stem(self) -> &'static str {
        match self {
            FloodAction::UseItem => "UseItem",
            FloodAction::RollDice => "RollDice",
            FloodAction::ItemPetSummon => "ItemPetSummon",
            FloodAction::HeroVoice => "HeroVoice",
            FloodAction::GlobalChat => "GlobalChat",
            FloodAction::Subclass => "Subclass",
            FloodAction::DropItem => "DropItem",
            FloodAction::ServerBypass => "ServerBypass",
            FloodAction::MultiSell => "MultiSell",
            FloodAction::Transaction => "Transaction",
            FloodAction::Manufacture => "Manufacture",
            FloodAction::SendMail => "SendMail",
            FloodAction::CharacterSelect => "CharacterSelect",
            FloodAction::ItemAuction => "ItemAuction",
            FloodAction::PlayerAction => "PlayerAction",
        }
    }

    /// The name of the limit in the log.
    pub fn type_name(self) -> &'static str {
        match self {
            FloodAction::UseItem => "UseItemFloodProtector",
            FloodAction::RollDice => "RollDiceFloodProtector",
            FloodAction::ItemPetSummon => "ItemPetSummonFloodProtector",
            FloodAction::HeroVoice => "HeroVoiceFloodProtector",
            FloodAction::GlobalChat => "GlobalChatFloodProtector",
            FloodAction::Subclass => "SubclassFloodProtector",
            FloodAction::DropItem => "DropItemFloodProtector",
            FloodAction::ServerBypass => "ServerBypassFloodProtector",
            FloodAction::MultiSell => "MultiSellFloodProtector",
            FloodAction::Transaction => "TransactionFloodProtector",
            FloodAction::Manufacture => "ManufactureFloodProtector",
            FloodAction::SendMail => "SendMailFloodProtector",
            FloodAction::CharacterSelect => "CharacterSelectFloodProtector",
            FloodAction::ItemAuction => "ItemAuctionFloodProtector",
            FloodAction::PlayerAction => "PlayerActionFloodProtector",
        }
    }

    /// The interval if the key is missing.
    fn default_interval(self) -> i32 {
        match self {
            FloodAction::UseItem => 0,
            FloodAction::RollDice => 42,
            FloodAction::ItemPetSummon => 16,
            FloodAction::HeroVoice => 100,
            FloodAction::GlobalChat => 5,
            FloodAction::Subclass => 20,
            FloodAction::DropItem => 10,
            FloodAction::ServerBypass => 3,
            FloodAction::MultiSell => 10,
            FloodAction::Transaction => 10,
            FloodAction::Manufacture => 3,
            FloodAction::SendMail => 100,
            FloodAction::CharacterSelect => 30,
            FloodAction::ItemAuction => 9,
            FloodAction::PlayerAction => 1,
        }
    }
}

/// What happens to a client that sends too many requests. Unknown values mean no
/// punishment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloodPunishment {
    #[default]
    None,
    Kick,
    Ban,
    Jail,
}

impl FloodPunishment {
    fn parse(raw: &str) -> Self {
        match raw {
            "kick" => FloodPunishment::Kick,
            "ban" => FloodPunishment::Ban,
            "jail" => FloodPunishment::Jail,
            "none" | "" => FloodPunishment::None,
            other => {
                // Warn about a misspelled value, because it turns the punishment off.
                tracing::warn!(
                    "FloodProtector: unknown PunishmentType '{other}' — no punishment applied."
                );
                FloodPunishment::None
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FloodProtectorConfig {
    /// The number of game ticks (100 ms) in which only one request is allowed. 0 turns the
    /// limit off.
    pub interval: i32,
    pub log_flooding: bool,
    /// How many requests in one interval lead to the punishment. 0 means never.
    pub punishment_limit: i32,
    pub punishment_type: FloodPunishment,
    /// 0 means forever. The ini file has minutes.
    pub punishment_time_millis: i64,
}

impl FloodProtectorConfig {
    pub fn is_enabled(&self) -> bool {
        self.interval > 0
    }
}

/// All fifteen slots, indexed by [`FloodAction::index`].
#[derive(Debug, Clone)]
pub struct FloodProtectorsConfig {
    by_action: [FloodProtectorConfig; FloodAction::COUNT],
}

impl Default for FloodProtectorsConfig {
    /// The values for a missing file: the default intervals, without logging or punishment.
    fn default() -> Self {
        let mut by_action = [FloodProtectorConfig::default(); FloodAction::COUNT];
        for action in ALL_FLOOD_ACTIONS {
            by_action[action.index()] = FloodProtectorConfig {
                interval: action.default_interval(),
                ..Default::default()
            };
        }
        Self { by_action }
    }
}

impl FloodProtectorsConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            FLOOD_PROTECTOR_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let mut by_action = [FloodProtectorConfig::default(); FloodAction::COUNT];
        for action in ALL_FLOOD_ACTIONS {
            let stem = action.key_stem();
            by_action[action.index()] = FloodProtectorConfig {
                interval: p.get_int(
                    &format!("FloodProtector{stem}Interval"),
                    action.default_interval(),
                ),
                log_flooding: p.get_bool(&format!("FloodProtector{stem}LogFlooding"), false),
                punishment_limit: p.get_int(&format!("FloodProtector{stem}PunishmentLimit"), 0),
                punishment_type: FloodPunishment::parse(
                    p.get_string(&format!("FloodProtector{stem}PunishmentType"), "none")
                        .trim(),
                ),
                punishment_time_millis: p.get_int(&format!("FloodProtector{stem}PunishmentTime"), 0)
                    as i64
                    * 60_000,
            };
        }
        Self { by_action }
    }

    pub fn get(&self, action: FloodAction) -> &FloodProtectorConfig {
        &self.by_action[action.index()]
    }

    /// Turns all limits off. Tests use it because they send many requests within one tick.
    pub fn disabled() -> Self {
        Self {
            by_action: [FloodProtectorConfig::default(); FloodAction::COUNT],
        }
    }

    /// Turns one limit off and keeps the others. For example, a test client selects a
    /// character again much faster than a human can.
    pub fn disable(&mut self, action: FloodAction) {
        self.by_action[action.index()].interval = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parser(body: &str) -> PropertiesParser {
        PropertiesParser::from_content("FloodProtector.ini", body)
    }

    #[test]
    fn reads_the_dist_shape() {
        let p = parser(
            "FloodProtectorUseItemInterval = 0\n\
             FloodProtectorTransactionInterval = 10\n\
             FloodProtectorTransactionLogFlooding = True\n\
             FloodProtectorTransactionPunishmentLimit = 5\n\
             FloodProtectorTransactionPunishmentType = jail\n\
             FloodProtectorTransactionPunishmentTime = 3\n",
        );
        let cfg = FloodProtectorsConfig::from_parser(&p);

        let tx = cfg.get(FloodAction::Transaction);
        assert_eq!(tx.interval, 10);
        assert!(tx.log_flooding);
        assert_eq!(tx.punishment_limit, 5);
        assert_eq!(tx.punishment_type, FloodPunishment::Jail);
        assert_eq!(tx.punishment_time_millis, 180_000, "the ini is in minutes");

        assert!(
            !cfg.get(FloodAction::UseItem).is_enabled(),
            "interval 0 disables the protector — the dist ships UseItem off to match retail"
        );
    }

    #[test]
    fn missing_keys_fall_back_to_the_shipped_values() {
        let cfg = FloodProtectorsConfig::from_parser(&parser(""));
        assert_eq!(cfg.get(FloodAction::ServerBypass).interval, 3);
        assert_eq!(cfg.get(FloodAction::PlayerAction).interval, 1);
        assert_eq!(cfg.get(FloodAction::RollDice).interval, 42);
        assert_eq!(cfg.get(FloodAction::UseItem).interval, 0);
        assert_eq!(
            cfg.get(FloodAction::Transaction).punishment_type,
            FloodPunishment::None
        );
    }

    #[test]
    fn an_unknown_punishment_type_disables_the_punishment() {
        let cfg = FloodProtectorsConfig::from_parser(&parser(
            "FloodProtectorDropItemPunishmentType = explode\n",
        ));
        assert_eq!(
            cfg.get(FloodAction::DropItem).punishment_type,
            FloodPunishment::None
        );
    }

    /// Each limit must have its own index, otherwise two limits share one counter.
    #[test]
    fn every_action_indexes_its_own_slot() {
        for (i, action) in ALL_FLOOD_ACTIONS.iter().enumerate() {
            assert_eq!(action.index(), i, "{} is misplaced", action.type_name());
        }
        assert_eq!(ALL_FLOOD_ACTIONS.len(), FloodAction::COUNT);
    }
}
