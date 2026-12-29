//! The settings of the game server, read from the `.ini` files in `dist/game/config`.

pub mod auto_play;
pub mod auto_potions;
pub mod champion;
pub mod character;
pub mod chat_filter;
pub mod community_board;
pub mod conquerable_hall_siege;
pub mod custom_misc;
pub mod custom_pvp;
pub mod dualbox;
pub mod feature;
pub mod flood_protector;
pub mod general;
pub mod geoengine;
pub mod hexid;
pub mod ipconfig;
pub mod network;
pub mod npc;
pub mod offline_trade;
pub mod premium;
pub mod rates;
pub mod security;
pub mod sell_buffs;
pub mod server;

pub use auto_play::AutoPlayConfig;
pub use auto_potions::AutoPotionsConfig;
pub use champion::ChampionConfig;
pub use character::CharacterConfig;
pub use chat_filter::ChatFilterConfig;
pub use community_board::CommunityBoardConfig;
pub use conquerable_hall_siege::ConquerableHallSiegeConfig;
pub use custom_misc::{
    AllowedRacesConfig, BankingConfig, BossAnnouncementsConfig, CustomMailConfig, CustomMiscConfig,
};
pub use custom_pvp::{CustomNpcConfig, PvpRewardConfig, PvpTitleColorConfig, RandomSpawnsConfig};
pub use dualbox::DualboxConfig;
pub use feature::FeatureConfig;
pub use flood_protector::FloodProtectorsConfig;
pub use general::GeneralConfig;
pub use geoengine::GeoEngineConfig;
pub use hexid::HexId;
pub use ipconfig::IpConfig;
pub use npc::NpcConfig;
pub use offline_trade::OfflineTradeConfig;
pub use premium::PremiumConfig;
pub use sell_buffs::SellBuffsConfig;
mod common;
pub mod grand_boss;
pub mod olympiad;
pub mod pvp;

pub use grand_boss::GrandBossConfig;
pub use olympiad::OlympiadConfig;
pub use pvp::PvpConfig;
pub use rates::RatesConfig;
pub use security::SecurityConfig;
pub use server::ServerConfig;

/// The settings that the game thread needs while the server runs.
#[derive(Debug, Clone, Default)]
pub struct CombatConfig {
    /// `Server.ini`. The game loop needs it for the scheduled restarts.
    pub server: ServerConfig,
    pub character: CharacterConfig,
    pub npc: NpcConfig,
    pub rates: RatesConfig,
    /// `PVP.ini`: how long the PvP flag lasts, and what happens after a kill.
    pub pvp: PvpConfig,
    /// `Olympiad.ini`: the seasons, the points and the rules of the matches.
    pub olympiad: OlympiadConfig,
    /// `GrandBoss.ini`: when the grand bosses come back.
    pub grand_boss: GrandBossConfig,
    /// `General.ini`, except for the keys about the login of a GM, which are in `data.gm`.
    pub general: GeneralConfig,
    /// Community board (BBS) settings + the buff/teleport whitelists.
    pub community_board: CommunityBoardConfig,
    /// `Custom/PremiumSystem.ini` — the account-premium reward multipliers.
    pub premium: PremiumConfig,
    /// `Feature.ini`: castles, wyverns and clan reputation.
    pub feature: FeatureConfig,
    /// `ConquerableHallSiege.ini`: the rules for clan halls that are won in a siege.
    pub conquerable_hall_siege: ConquerableHallSiegeConfig,
    /// `Custom/OfflineTrade.ini` — the offline-shop lifecycle.
    pub offline_trade: OfflineTradeConfig,
    /// `Custom/DualboxCheck.ini` — the per-IP participation caps.
    pub dualbox: DualboxConfig,
    /// `Custom/ChampionMonsters.ini`: stronger versions of ordinary monsters.
    pub champion: ChampionConfig,
    /// `Custom/Banking.ini` — the adena ↔ goldbar voiced commands.
    pub banking: BankingConfig,
    /// `Custom/BossAnnouncements.ini`: the messages when a boss appears.
    pub boss_announcements: BossAnnouncementsConfig,
    /// `Custom/OnlineInfo.ini`, `PrivateStoreRange.ini` and `WalkerBotProtection.ini`
    pub custom_misc: CustomMiscConfig,
    /// `Custom/AllowedPlayerRaces.ini` — read by character creation, which runs
    /// on the game thread like everything else.
    pub allowed_races: AllowedRacesConfig,
    /// `Custom/PvpRewardItem.ini` — the per-kill item payout.
    pub pvp_reward: PvpRewardConfig,
    /// `Custom/PvpTitleColor.ini` — the PvP-count title/colour ladder.
    pub pvp_title_color: PvpTitleColorConfig,
    /// `Custom/RandomSpawns.ini` — the monster spawn-point jitter.
    pub random_spawns: RandomSpawnsConfig,
    /// `Custom/ChatModeration.ini` + `Custom/NoblessMaster.ini`.
    pub custom_npc: CustomNpcConfig,
    /// `Custom/SellBuffs.ini` — the player buff shop.
    pub sell_buffs: SellBuffsConfig,
    /// `Custom/AutoPotions.ini` — the `.apon` self-healing loop.
    pub auto_potions: AutoPotionsConfig,
    /// `Custom/CustomMailManager.ini` — the inbound mail table poll.
    pub custom_mail: CustomMailConfig,
    /// `Custom/AutoPlay.ini` — the `.play` auto-hunt panel and loops.
    pub auto_play: AutoPlayConfig,
    /// `FloodProtector.ini`: how often a client may send certain packets.
    pub flood_protector: FloodProtectorsConfig,
    /// The forbidden words in chat.
    pub chat_filter: ChatFilterConfig,
}

/// All settings. They are loaded once and passed to the parts that need them.
pub struct Config {
    pub server: ServerConfig,
    pub character: CharacterConfig,
    pub feature: FeatureConfig,
    pub general: GeneralConfig,
    pub conquerable_hall_siege: ConquerableHallSiegeConfig,
    pub geoengine: GeoEngineConfig,
    pub npc: NpcConfig,
    pub rates: RatesConfig,
    pub pvp: PvpConfig,
    pub olympiad: OlympiadConfig,
    pub grand_boss: GrandBossConfig,
    pub community_board: CommunityBoardConfig,
    pub premium: PremiumConfig,
    pub offline_trade: OfflineTradeConfig,
    pub dualbox: DualboxConfig,
    pub champion: ChampionConfig,
    pub banking: BankingConfig,
    pub boss_announcements: BossAnnouncementsConfig,
    pub custom_misc: CustomMiscConfig,
    pub allowed_races: AllowedRacesConfig,
    pub pvp_reward: PvpRewardConfig,
    pub pvp_title_color: PvpTitleColorConfig,
    pub random_spawns: RandomSpawnsConfig,
    pub custom_npc: CustomNpcConfig,
    pub sell_buffs: SellBuffsConfig,
    pub auto_potions: AutoPotionsConfig,
    pub custom_mail: CustomMailConfig,
    pub auto_play: AutoPlayConfig,
    pub flood_protector: FloodProtectorsConfig,
    /// `Network.ini`: which packets are dropped when a client is too slow.
    pub network: network::NetworkConfig,
    /// `Security.ini`: limits on connections and packets.
    pub security: SecurityConfig,
    pub chat_filter: ChatFilterConfig,

    /// Network (subnet, host) pairs advertised to the login server.
    pub ip_config: IpConfig,

    /// How the game server identifies itself to the login server.
    pub hex_id: Vec<u8>,
    pub server_id: i32,

    /// Whether the login server keeps this server's address for the login. There is no
    /// setting for it.
    pub reserve_host_on_login: bool,
    /// The server registers as open only to GMs. It also goes back to this state when a
    /// shutdown is cancelled.
    pub server_gmonly: bool,
}

/// Joins a path from an ini file with the data directory. A leading `./` is removed. An
/// absolute path is returned as it is.
pub(crate) fn datapack_path(root: &str, value: &str) -> String {
    if std::path::Path::new(value).is_absolute() {
        return value.to_string();
    }
    format!("{root}{}", value.trim_start_matches("./"))
}

impl Config {
    /// Loads from the working directory.
    pub fn load() -> Self {
        Self::load_from("")
    }

    /// Loads all files under `root`, a prefix that must end in `/` or be empty.
    ///
    /// The server does not change its working directory. Paths that do not belong to the
    /// data, such as the SQLite `URL`, are therefore not affected by `root`.
    pub fn load_from(root: &str) -> Self {
        let server = ServerConfig::load_from(root);
        let character = CharacterConfig::load_from(root);
        let feature = FeatureConfig::load_from(root);
        let general = GeneralConfig::load_from(root);
        let server_gm_only = general.server_gm_only;
        let conquerable_hall_siege = ConquerableHallSiegeConfig::load_from(root);
        let geoengine = GeoEngineConfig::load_from(root);
        let npc = NpcConfig::load_from(root);
        let rates = RatesConfig::load_from(root);
        let pvp = PvpConfig::load_from(root);
        let olympiad = OlympiadConfig::load_from(root);
        let grand_boss = GrandBossConfig::load_from(root);
        let community_board = CommunityBoardConfig::load_from(root);
        let premium = PremiumConfig::load_from(root);
        let offline_trade = OfflineTradeConfig::load_from(root);
        let dualbox = DualboxConfig::load_from(root);
        let champion = ChampionConfig::load_from(root);
        let banking = BankingConfig::load_from(root);
        let boss_announcements = BossAnnouncementsConfig::load_from(root);
        let custom_misc = CustomMiscConfig::load_from(root);
        let allowed_races = AllowedRacesConfig::load_from(root);
        let pvp_reward = PvpRewardConfig::load_from(root);
        let pvp_title_color = PvpTitleColorConfig::load_from(root);
        let random_spawns = RandomSpawnsConfig::load_from(root);
        let custom_npc = CustomNpcConfig::load_from(root);
        let sell_buffs = SellBuffsConfig::load_from(root);
        let auto_potions = AutoPotionsConfig::load_from(root);
        let custom_mail = CustomMailConfig::load_from(root);
        let auto_play = AutoPlayConfig::load_from(root);
        let flood_protector = FloodProtectorsConfig::load_from(root);
        let network = network::NetworkConfig::load_from(root);
        let security = SecurityConfig::load_from(root);
        let chat_filter = ChatFilterConfig::load_from(root);
        let ip_config = IpConfig::load_from(root);
        let hex = HexId::load_from(root, server.request_id);
        Self {
            server,
            character,
            feature,
            general,
            conquerable_hall_siege,
            geoengine,
            npc,
            rates,
            pvp,
            olympiad,
            grand_boss,
            community_board,
            premium,
            offline_trade,
            dualbox,
            champion,
            banking,
            boss_announcements,
            custom_misc,
            allowed_races,
            pvp_reward,
            pvp_title_color,
            random_spawns,
            custom_npc,
            sell_buffs,
            auto_potions,
            custom_mail,
            auto_play,
            flood_protector,
            network,
            security,
            chat_filter,
            ip_config,
            hex_id: hex.hex_id,
            server_id: hex.server_id,
            reserve_host_on_login: false,
            server_gmonly: server_gm_only,
        }
    }

    /// The runtime bundle the game thread keeps on `World`.
    pub fn combat(&self) -> CombatConfig {
        CombatConfig {
            server: ServerConfig::default(),
            character: self.character.clone(),
            npc: self.npc.clone(),
            rates: self.rates.clone(),
            pvp: self.pvp,
            olympiad: self.olympiad.clone(),
            grand_boss: self.grand_boss.clone(),
            general: self.general.clone(),
            community_board: self.community_board.clone(),
            premium: self.premium.clone(),
            feature: self.feature.clone(),
            conquerable_hall_siege: self.conquerable_hall_siege.clone(),
            offline_trade: self.offline_trade.clone(),
            dualbox: self.dualbox.clone(),
            champion: self.champion.clone(),
            banking: self.banking.clone(),
            boss_announcements: self.boss_announcements.clone(),
            custom_misc: self.custom_misc.clone(),
            allowed_races: self.allowed_races.clone(),
            pvp_reward: self.pvp_reward.clone(),
            pvp_title_color: self.pvp_title_color.clone(),
            random_spawns: self.random_spawns.clone(),
            custom_npc: self.custom_npc.clone(),
            sell_buffs: self.sell_buffs.clone(),
            auto_potions: self.auto_potions.clone(),
            custom_mail: self.custom_mail.clone(),
            auto_play: self.auto_play.clone(),
            flood_protector: self.flood_protector.clone(),
            chat_filter: self.chat_filter.clone(),
        }
    }
}

#[cfg(test)]
mod datapack_path_tests {
    use super::datapack_path;

    #[test]
    fn joins_relative_paths_onto_the_root() {
        assert_eq!(
            datapack_path("dist/game/", "data/html"),
            "dist/game/data/html"
        );
    }

    #[test]
    fn strips_the_leading_dot_slash_the_inis_actually_use() {
        // The shipped values are written this way; `{root}./data/...` would
        // only work by accident of path normalisation.
        assert_eq!(
            datapack_path("dist/game/", "./data/geodata/"),
            "dist/game/data/geodata/"
        );
    }

    #[test]
    fn keeps_parent_traversal_so_backup_path_still_escapes_the_datapack() {
        // A leading `../` must stay, or the backups would end up inside the data directory.
        assert_eq!(
            datapack_path("dist/game/", "../backup/"),
            "dist/game/../backup/"
        );
    }

    #[test]
    fn leaves_absolute_paths_alone() {
        assert_eq!(
            datapack_path("dist/game/", "/srv/l2/geodata"),
            "/srv/l2/geodata"
        );
    }

    #[test]
    fn an_empty_root_is_the_working_directory() {
        assert_eq!(datapack_path("", "./data/geodata/"), "data/geodata/");
    }
}
