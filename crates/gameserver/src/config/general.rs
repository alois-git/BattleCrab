//! `General.ini`, together with `Development.ini` and `IdManager.ini`.
//!
//! These keys have no effect: `StoryQuestRewardBuff`, `LogAutoAnnouncements`, `Developer`
//! and `BookmarkConsumeItemId`. Teleport bookmarks do not exist in the server.

use commons::config::PropertiesParser;

/// Who receives the messages of the trade and shout channels. An unknown value turns the
/// channel off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatScope {
    /// `ON` — the speaker's map region.
    #[default]
    Region,
    /// `GM`: the region, but only for a GM who may skip chat conditions.
    GmOnly,
    /// `GLOBAL` — the whole server, behind the flood protector.
    Global,
    /// Anything else: no branch matches and nothing is sent.
    Off,
}

impl ChatScope {
    pub fn parse(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case("on") {
            Self::Region
        } else if raw.eq_ignore_ascii_case("gm") {
            Self::GmOnly
        } else if raw.eq_ignore_ascii_case("global") {
            Self::Global
        } else {
            Self::Off
        }
    }
}

pub const GENERAL_CONFIG_FILE: &str = "config/General.ini";
/// The switches for developers and the log of packets.
pub const DEVELOPMENT_CONFIG_FILE: &str = "config/Development.ini";
/// Only `DatabaseCleanUp` is read from this file.
pub const ID_MANAGER_CONFIG_FILE: &str = "config/IdManager.ini";

/// What happens to a GM at login, and whether a GM has the hero glow.
#[derive(Debug, Clone, Default)]
pub struct GeneralConfig {
    /// GMs glow like heroes.
    pub gm_hero_aura: bool,
    /// Hides GMs at login. The four startup settings below are then ignored.
    pub gm_startup_builder_hide: bool,
    /// `GMStartupInvulnerable`: auto-set invulnerable on login.
    pub gm_startup_invulnerable: bool,
    /// Makes GMs invisible at login and in the character selection.
    pub gm_startup_invisible: bool,
    /// `GMStartupSilence`: auto-enable silence (whisper block) on login.
    pub gm_startup_silence: bool,
    /// `AllowWear`: whether players can try on items in a shop.
    pub allow_wear: bool,
    /// `WearDelay`: how many seconds the tried items stay on.
    pub wear_delay: i32,
    /// The adena for each item that is tried on.
    pub wear_price: i32,
    pub gm_startup_auto_list: bool,
    /// `GMStartupDietMode`: auto-enable diet mode (no weight overload) on login.
    pub gm_startup_diet_mode: bool,
    /// GMs get extra skills at login. These skills are never saved.
    pub gm_give_special_skills: bool,
    pub gm_give_special_aura_skills: bool,

    /// How many seconds a dropped item stays on the ground. 0 means forever. Items dropped
    /// by players only disappear if [`Self::destroy_dropped_player_item`] is on.
    pub autodestroy_item_after: u64,
    /// The same for herbs. It also works when `AutoDestroyDroppedItemAfter` is 0.
    pub herb_auto_destroy_time: u64,
    /// Whether items dropped by players disappear too. Otherwise they stay until somebody
    /// picks them up or the server restarts.
    pub destroy_dropped_player_item: bool,
    /// `DestroyEquipableItem`: extends [`Self::destroy_dropped_player_item`] to
    /// equipable player drops (weapons/armor). When false, only non-equipable
    /// player drops auto-destroy.
    pub destroy_equipable_player_item: bool,
    /// Items that never disappear from the ground.
    pub protected_items: Vec<i32>,
    /// Whether a jailed character may not drop items.
    pub jail_disable_transaction: bool,
    /// The repeatable quests of the starter villages (Q257 and later) do not pay the extra
    /// adena for 10 or more items.
    pub alt_villages_rep_quest_reward: bool,
    /// Whether a jailed character may not chat. GMs with `CHAT_CONDITIONS` still can.
    pub jail_disable_chat: bool,

    /// Whether characters can drown. They swim slowly in either case.
    pub allow_water: bool,

    /// Starts the server without any NPC.
    pub alt_dev_no_spawns: bool,
    /// Logs every script that is not a quest, such as those for AI and events.
    pub alt_dev_show_scripts_load_in_logs: bool,
    /// Logs the opcode of every packet from a client.
    pub debug_client_packets: bool,
    /// The same for extended packets (`0xD0`).
    pub debug_ex_client_packets: bool,
    pub debug_server_packets: bool,
    /// Packets that are not logged, separated by commas, for example `0x49` or
    /// `0xD0:0x005F`.
    pub excluded_packets: Vec<String>,
    /// Keeps every region active, so NPCs act even without players near. Always false
    /// outside tests.
    pub grids_always_on: bool,
    /// How many seconds after a player arrives the neighboring regions wake up. 0 outside
    /// tests: they wake at once.
    pub grid_neighbor_turn_on_secs: i32,
    /// How many seconds a region stays awake after the last player left. 0 outside tests:
    /// it sleeps at once.
    pub grid_neighbor_turn_off_secs: i32,
    /// Shows `html/servnews.htm` at login, unless the clan has a notice to show.
    pub show_server_news: bool,

    /// When peace zones work:
    ///
    /// - 0: always.
    /// - 1: not for players who take part in a siege. This is only checked when they enter
    ///   the zone.
    /// - 2: never.
    pub peace_zone_mode: i32,
    /// Whether players can fight in the jail.
    pub jail_is_pvp: bool,
    /// How many minutes a dead player can stay in an instance. 0 means no limit. An
    /// instance can have its own value.
    pub eject_dead_player_time_seconds: i32,
    /// A player who logged out in an instance comes back into it at the next login.
    pub restore_player_instance: bool,

    /// Sorts the quests of an NPC by their id. Always true outside tests.
    pub order_quest_list_by_quest_id: bool,
    /// Whether the saved rows of a quest that no longer exists are also deleted from the
    /// database. The character forgets the quest in either case.
    pub auto_delete_invalid_quest_data: bool,
    /// Starts the server without any quest.
    pub alt_dev_no_quests: bool,
    /// Logs every quest that is registered.
    pub alt_dev_show_quests_load_in_logs: bool,

    /// Whether the warehouses work. If not, the NPC still shows the links, but they do
    /// nothing.
    pub allow_warehouse: bool,
    /// Whether players can buy back the items they sold to a merchant.
    pub allow_refund: bool,
    /// GMs with `ZONE_CONDITIONS` can always fish.
    pub allow_fishing: bool,
    /// How far from a boat's route players hear its announcements.
    pub boat_broadcast_radius: i32,
    /// If false, cursed weapons neither drop nor work.
    pub allow_cursed_weapons: bool,
    /// Whether players can drop items. GMs with `DROP_ALL_ITEMS` always can.
    pub allow_discard_item: bool,
    /// Who hears trade and shout messages:
    ///
    /// - `on`: the map region of the speaker.
    /// - `gm`: the same, but only GMs with `CHAT_CONDITIONS` can speak.
    /// - `global`: the whole server, with a limit on how often one can speak.
    ///
    /// With any other value, the messages disappear without a notice.
    pub trade_chat: ChatScope,
    pub global_chat: ChatScope,
    /// Below this level, players cannot use the general, shout and whisper channels. GMs
    /// with `CHAT_CONDITIONS` always can.
    pub minimum_chat_level: i32,

    /// Also loads `stats/npcs/custom/`.
    pub custom_npc_data: bool,
    /// Also loads `stats/skills/custom/`.
    pub custom_skills_load: bool,
    /// Also loads `stats/items/custom/`.
    pub custom_items_load: bool,
    /// Also loads `multisell/custom/`, the shops of the community board.
    pub custom_multisell_load: bool,
    /// Also loads `buylists/custom/`, the shops for GMs.
    pub custom_buylist_load: bool,
    /// Raises shop prices that are below what a merchant pays for the item. Otherwise
    /// players could earn adena by buying and selling.
    pub correct_prices: bool,
    /// Loads all HTML files at boot. A file that is added later is only found after
    /// `//reload html`. If false, each file is loaded when it is first needed.
    pub htm_cache: bool,
    /// Warns about HTML files with characters outside ASCII.
    pub check_html_encoding: bool,
    /// Shows certain links in the chat window that are normally hidden, by removing the
    /// `-h` flag. The client removes the flag before sending, so the server gets the same
    /// command. Always false.
    pub hide_bypass_removal: bool,
    /// Logs where each page comes from and which actions it allows.
    pub html_action_cache_debug: bool,

    /// Saves the items on the ground, so that they survive a restart.
    pub save_dropped_item: bool,
    /// The minutes between two saves of the items on the ground.
    pub save_dropped_item_interval_minutes: i32,
    /// Empties the table right after the saved items are loaded.
    pub empty_dropped_item_table_after_load: bool,
    /// Empties the table at boot when `SaveDroppedItem` is off. Otherwise old items would
    /// come back when it is turned on again.
    pub clear_dropped_item_table: bool,
    /// Players can destroy every item, even cursed weapons. If false, only GMs with
    /// `DESTROY_ALL_ITEMS` can destroy protected items, and nobody can destroy cursed
    /// weapons.
    pub destroy_all_items: bool,
    /// Several non-stackable items are created as separate items. If false, only one is
    /// created and the rest is lost.
    pub multiple_item_drop: bool,
    /// Whether the regular save of a player includes the inventory, warehouse and freight.
    pub update_items_on_char_store: bool,
    /// Deletes rows at boot whose character, clan or item no longer exists.
    pub database_clean_up: bool,

    /// Whether the conditions of skills also apply to GMs with `SKILL_CONDITIONS`.
    pub gm_skill_restriction: bool,
    /// Whether the conditions of items also apply to GMs with `ITEM_CONDITIONS`.
    pub gm_item_restriction: bool,
    /// Whether GMs can drop, trade and store items that cannot normally be traded, such as
    /// quest items.
    pub gm_trade_restricted_items: bool,
    /// Whether a GM may log out or restart during a fight.
    pub gm_restart_fighting: bool,
    /// Adds the name of the GM to `//announce`. It does not affect `//announce_screen`.
    pub gm_announcer_name: bool,
    /// Tells a GM in chat which file each HTML page comes from.
    pub gm_debug_html_paths: bool,
    /// `//gmspeed` works like `//superhaste` instead of multiplying the running speed.
    pub use_super_haste_as_gm_speed: bool,
    /// The access level of every ordinary character. 0 changes nothing. A GM level here
    /// would make everybody a GM.
    pub default_access_level: i32,
    /// A shop item with the price 0 is refused and punished for everyone except GMs.
    pub only_gm_items_free: bool,
    /// Whether only GMs can log in when the server starts. `//server_gm_only` and
    /// `//server_all` change it while the server runs.
    pub server_gm_only: bool,

    /// Checks at login whether the class can really learn each saved skill.
    pub skill_check_enable: bool,
    /// Removes the skills that fail the check. If false, they are only reported.
    pub skill_check_remove: bool,
    /// Whether the check also covers GMs with `SKILL_CONDITIONS`.
    pub skill_check_gm: bool,

    /// Whether a fall costs HP.
    pub enable_falling_damage: bool,

    pub allow_manor: bool,
    /// The hour when the manor day ends and the new production starts.
    pub alt_manor_refresh_time: i32,
    pub alt_manor_refresh_min: i32,
    /// How many minutes the maintenance lasts after that. Then the castle owners can change
    /// their settings.
    pub alt_manor_maintenance_min: i32,
    /// The hour when the castle owners can no longer change their settings.
    pub alt_manor_approve_time: i32,
    pub alt_manor_approve_min: i32,

    pub allow_lottery: bool,
    /// The prize of a new round when nothing is left from the last one.
    pub alt_lottery_prize: i64,
    pub alt_lottery_ticket_price: i64,
    /// The share of the prize for five correct numbers.
    pub alt_lottery_5_number_rate: f64,
    /// The share of the prize for four correct numbers.
    pub alt_lottery_4_number_rate: f64,
    /// The share of the prize for three correct numbers.
    pub alt_lottery_3_number_rate: f64,
    /// The adena for one or two correct numbers.
    pub alt_lottery_2and1_number_prize: i64,
    /// The weekly Fishing Championship.
    pub alt_fish_championship_enabled: bool,
    pub alt_fish_championship_reward_item: i32,
    /// The reward for the five best fishers, first place first.
    pub alt_fish_championship_rewards: [i32; 5],

    pub allow_race: bool,

    /// The `Dimension Rift` section.
    pub rift: RiftConfig,

    // Which events are written to the audit log (`commons::audit`).
    pub log_chat: bool,
    /// `LogItems`: record item ownership and count changes.
    pub log_items: bool,
    /// Records only adena and equipment. It works even if [`Self::log_items`] is off.
    pub log_items_small_log: bool,
    /// `LogItemsIdsOnly`: narrow item records to [`Self::log_items_ids_list`],
    /// with the same override semantics as the small log.
    pub log_items_ids_only: bool,
    /// `LogItemsIdsList`: the ids [`Self::log_items_ids_only`] admits.
    pub log_items_ids_list: Vec<i32>,
    /// `LogItemEnchants`: record item enchant attempts and their outcome.
    pub log_item_enchants: bool,
    /// `LogSkillEnchants`: record skill enchant attempts and their outcome.
    pub log_skill_enchants: bool,
    /// `GMAudit`: record every GM command, its target and its arguments.
    pub gm_audit: bool,
    /// What happens to a player who sends an invalid packet.
    pub default_punish: crate::model::punishment::IllegalActionPunishment,
    /// How long a ban or jail sentence lasts, in seconds. 0 means one hundred years.
    pub default_punish_param: i64,
}

/// The section `Dimension Rift`.
#[derive(Debug, Clone, PartialEq)]
pub struct RiftConfig {
    /// `RiftMinPartySize`: the party size needed to enter, and to stay.
    pub min_party_size: usize,
    /// `MaxRiftJumps`: rooms a party passes through, the first included.
    pub max_jumps: u8,
    /// `RiftSpawnDelay`: from entering a room to its monsters appearing.
    pub spawn_delay_ms: i64,
    /// `AutoJumpsDelayMin` and `AutoJumpsDelayMax`, in seconds.
    pub auto_jump_min_seconds: i32,
    pub auto_jump_max_seconds: i32,
    /// `BossRoomTimeMultiply`.
    pub boss_room_time_multiplier: f32,
    /// `RecruitCost` to `HeroCost`: Dimensional Fragments each member pays,
    /// by area (index 0 is the Recruits' area, type 1).
    pub enter_costs: [i64; 6],
}

impl Default for RiftConfig {
    fn default() -> Self {
        Self {
            min_party_size: 5,
            max_jumps: 4,
            spawn_delay_ms: 10_000,
            auto_jump_min_seconds: 480,
            auto_jump_max_seconds: 600,
            boss_room_time_multiplier: 1.5,
            enter_costs: [18, 21, 24, 27, 30, 33],
        }
    }
}

impl RiftConfig {
    fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        let cost_keys = [
            "RecruitCost",
            "SoldierCost",
            "OfficerCost",
            "CaptainCost",
            "CommanderCost",
            "HeroCost",
        ];
        let mut enter_costs = d.enter_costs;
        for (cost, key) in enter_costs.iter_mut().zip(cost_keys) {
            *cost = i64::from(p.get_int(key, *cost as i32));
        }
        Self {
            min_party_size: p.get_int("RiftMinPartySize", 2).max(0) as usize,
            // A value outside 1 to 8 counts as 4.
            max_jumps: match p.get_int("MaxRiftJumps", i32::from(d.max_jumps)) {
                jumps @ 1..=8 => jumps as u8,
                _ => 4,
            },
            spawn_delay_ms: i64::from(p.get_int("RiftSpawnDelay", d.spawn_delay_ms as i32)),
            auto_jump_min_seconds: p.get_int("AutoJumpsDelayMin", d.auto_jump_min_seconds),
            auto_jump_max_seconds: p.get_int("AutoJumpsDelayMax", d.auto_jump_max_seconds),
            boss_room_time_multiplier: p
                .get_float("BossRoomTimeMultiply", d.boss_room_time_multiplier),
            enter_costs,
        }
    }
}

impl GeneralConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        Self::from_parsers(
            &PropertiesParser::load_rel(root, GENERAL_CONFIG_FILE),
            &PropertiesParser::load_rel(root, DEVELOPMENT_CONFIG_FILE),
            &PropertiesParser::load_rel(root, ID_MANAGER_CONFIG_FILE),
        )
    }

    /// Reads only `General.ini`, for tests.
    #[cfg(test)]
    fn from_parser(p: &PropertiesParser) -> Self {
        let empty = PropertiesParser::from_content("Development.ini", "");
        Self::from_parsers(p, &empty, &empty)
    }

    /// `dev` is `Development.ini` and `id_manager` is `IdManager.ini`.
    fn from_parsers(
        p: &PropertiesParser,
        dev: &PropertiesParser,
        id_manager: &PropertiesParser,
    ) -> Self {
        let d = Self::default();
        Self {
            gm_hero_aura: p.get_bool("GMHeroAura", d.gm_hero_aura),
            gm_startup_builder_hide: p.get_bool("GMStartupBuilderHide", true),
            gm_startup_invulnerable: p.get_bool("GMStartupInvulnerable", true),
            gm_startup_invisible: p.get_bool("GMStartupInvisible", true),
            gm_startup_silence: p.get_bool("GMStartupSilence", d.gm_startup_silence),
            allow_wear: p.get_bool("AllowWear", true),
            wear_delay: p.get_int("WearDelay", 5),
            wear_price: p.get_int("WearPrice", 10),
            gm_startup_auto_list: p.get_bool("GMStartupAutoList", d.gm_startup_auto_list),
            gm_startup_diet_mode: p.get_bool("GMStartupDietMode", d.gm_startup_diet_mode),
            gm_give_special_skills: p.get_bool("GMGiveSpecialSkills", d.gm_give_special_skills),
            gm_give_special_aura_skills: p
                .get_bool("GMGiveSpecialAuraSkills", d.gm_give_special_aura_skills),
            autodestroy_item_after: p.get_int("AutoDestroyDroppedItemAfter", 600).max(0) as u64,
            herb_auto_destroy_time: p.get_int("AutoDestroyHerbTime", 60).max(0) as u64,
            destroy_dropped_player_item: p
                .get_bool("DestroyPlayerDroppedItem", d.destroy_dropped_player_item),
            destroy_equipable_player_item: p
                .get_bool("DestroyEquipableItem", d.destroy_equipable_player_item),
            protected_items: p
                .get_string("ListOfProtectedItems", "0")
                .split(',')
                .filter_map(|s| s.trim().parse::<i32>().ok())
                .collect(),
            jail_disable_transaction: p
                .get_bool("JailDisableTransaction", d.jail_disable_transaction),
            alt_villages_rep_quest_reward: p.get_bool("AltVillagesRepQuestReward", false),
            jail_disable_chat: p.get_bool("JailDisableChat", true),
            allow_water: p.get_bool("AllowWater", true),
            enable_falling_damage: p.get_bool("EnableFallingDamage", true),
            alt_dev_no_spawns: dev.get_bool("NoSpawns", false),
            alt_dev_show_scripts_load_in_logs: dev.get_bool("ShowScriptLoadInLogs", false),
            debug_client_packets: dev.get_bool("DebugClientPackets", false),
            debug_ex_client_packets: dev.get_bool("DebugExClientPackets", false),
            debug_server_packets: dev.get_bool("DebugServerPackets", false),
            excluded_packets: dev
                .get_string(
                    "ExcludedPacketList",
                    "AbnormalStatusUpdate, AcquireSkillList, Attack, AutoAttackStart, \
                     AutoAttackStop, DeleteObject, ExAutoSoulShot, ExPacket, ExStorageMaxCount, \
                     MoveToLocation, NpcInfo, NpcSay, SkillCoolTime, SocialAction, StatusUpdate, \
                     UserInfo, ValidatePosition",
                )
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            grids_always_on: false,
            grid_neighbor_turn_on_secs: 0,
            grid_neighbor_turn_off_secs: 0,
            show_server_news: p.get_bool("ShowServerNews", false),
            peace_zone_mode: p.get_int("PeaceZoneMode", 0),
            jail_is_pvp: p.get_bool("JailIsPvp", false),
            eject_dead_player_time_seconds: p.get_int("EjectDeadPlayerTime", 60),
            restore_player_instance: p.get_bool("RestorePlayerInstance", true),
            order_quest_list_by_quest_id: true,
            auto_delete_invalid_quest_data: p.get_bool("AutoDeleteInvalidQuestData", false),
            alt_dev_no_quests: dev.get_bool("NoQuests", false),
            alt_dev_show_quests_load_in_logs: dev.get_bool("ShowQuestLoadInLogs", false),
            allow_warehouse: p.get_bool("AllowWarehouse", true),
            allow_refund: p.get_bool("AllowRefund", true),
            allow_fishing: p.get_bool("AllowFishing", true),
            boat_broadcast_radius: p.get_int("BoatBroadcastRadius", 20000),
            allow_cursed_weapons: p.get_bool("AllowCursedWeapons", true),
            allow_discard_item: p.get_bool("AllowDiscardItem", true),
            trade_chat: ChatScope::parse(&p.get_string("TradeChat", "ON")),
            global_chat: ChatScope::parse(&p.get_string("GlobalChat", "ON")),
            minimum_chat_level: p.get_int("MinimumChatLevel", 0),
            custom_npc_data: p.get_bool("CustomNpcData", true),
            custom_skills_load: p.get_bool("CustomSkillsLoad", true),
            custom_items_load: p.get_bool("CustomItemsLoad", true),
            custom_multisell_load: p.get_bool("CustomMultisellLoad", true),
            custom_buylist_load: p.get_bool("CustomBuyListLoad", true),
            correct_prices: p.get_bool("CorrectPrices", true),
            htm_cache: p.get_bool("HtmCache", false),
            check_html_encoding: p.get_bool("CheckHtmlEncoding", true),
            hide_bypass_removal: false,
            html_action_cache_debug: dev.get_bool("HtmlActionCacheDebug", false),
            save_dropped_item: p.get_bool("SaveDroppedItem", false),
            save_dropped_item_interval_minutes: p.get_int("SaveDroppedItemInterval", 60),
            empty_dropped_item_table_after_load: p
                .get_bool("EmptyDroppedItemTableAfterLoad", false),
            clear_dropped_item_table: p.get_bool("ClearDroppedItemTable", false),
            destroy_all_items: p.get_bool("DestroyAllItems", false),
            multiple_item_drop: p.get_bool("MultipleItemDrop", true),
            update_items_on_char_store: p.get_bool("UpdateItemsOnCharStore", true),
            database_clean_up: id_manager.get_bool("DatabaseCleanUp", true),
            gm_skill_restriction: p.get_bool("GMSkillRestriction", true),
            gm_item_restriction: p.get_bool("GMItemRestriction", true),
            gm_trade_restricted_items: p.get_bool("GMTradeRestrictedItems", false),
            gm_restart_fighting: p.get_bool("GMRestartFighting", true),
            gm_announcer_name: p.get_bool("GMShowAnnouncerName", false),
            gm_debug_html_paths: p.get_bool("GMDebugHtmlPaths", true),
            use_super_haste_as_gm_speed: p.get_bool("UseSuperHasteAsGMSpeed", false),
            server_gm_only: p.get_bool("ServerGMOnly", false),
            only_gm_items_free: p.get_bool("OnlyGMItemsFree", true),
            default_access_level: 0,
            skill_check_enable: p.get_bool("SkillCheckEnable", true),
            skill_check_remove: p.get_bool("SkillCheckRemove", true),
            skill_check_gm: p.get_bool("SkillCheckGM", false),
            allow_manor: p.get_bool("AllowManor", true),
            alt_manor_refresh_time: p.get_int("AltManorRefreshTime", 20),
            alt_manor_refresh_min: p.get_int("AltManorRefreshMin", 0),
            alt_manor_maintenance_min: p.get_int("AltManorMaintenanceMin", 6),
            alt_manor_approve_time: p.get_int("AltManorApproveTime", 6),
            alt_manor_approve_min: p.get_int("AltManorApproveMin", 0),
            allow_lottery: p.get_bool("AllowLottery", true),
            alt_lottery_prize: p.get_int("AltLotteryPrize", 50000) as i64,
            alt_lottery_ticket_price: p.get_int("AltLotteryTicketPrice", 2000) as i64,
            alt_lottery_5_number_rate: p.get_float("AltLottery5NumberRate", 0.6) as f64,
            alt_lottery_4_number_rate: p.get_float("AltLottery4NumberRate", 0.2) as f64,
            alt_lottery_3_number_rate: p.get_float("AltLottery3NumberRate", 0.2) as f64,
            alt_lottery_2and1_number_prize: p.get_int("AltLottery2and1NumberPrize", 200) as i64,
            alt_fish_championship_enabled: p.get_bool("AltFishChampionshipEnabled", true),
            alt_fish_championship_reward_item: p.get_int("AltFishChampionshipRewardItemId", 57),
            alt_fish_championship_rewards: [
                p.get_int("AltFishChampionshipReward1", 800000),
                p.get_int("AltFishChampionshipReward2", 500000),
                p.get_int("AltFishChampionshipReward3", 300000),
                p.get_int("AltFishChampionshipReward4", 200000),
                p.get_int("AltFishChampionshipReward5", 100000),
            ],
            allow_race: p.get_bool("AllowRace", true),
            rift: RiftConfig::from_parser(p),
            log_chat: p.get_bool("LogChat", d.log_chat),
            log_items: p.get_bool("LogItems", d.log_items),
            log_items_small_log: p.get_bool("LogItemsSmallLog", d.log_items_small_log),
            log_items_ids_only: p.get_bool("LogItemsIdsOnly", d.log_items_ids_only),
            log_items_ids_list: p
                .get_string("LogItemsIdsList", "4356")
                .split(',')
                .filter_map(|s| s.trim().parse::<i32>().ok())
                .collect(),
            log_item_enchants: p.get_bool("LogItemEnchants", d.log_item_enchants),
            log_skill_enchants: p.get_bool("LogSkillEnchants", d.log_skill_enchants),
            gm_audit: p.get_bool("GMAudit", d.gm_audit),
            default_punish: crate::model::punishment::IllegalActionPunishment::find_by_name(
                &p.get_string("DefaultPunish", "KICK"),
            ),
            // One hundred years in seconds.
            default_punish_param: match p.get_int("DefaultPunishParam", 0) as i64 {
                0 => 3_155_695_200,
                v => v,
            },
        }
    }

    /// Whether a change of this item is recorded. The two narrower settings record their
    /// own items even when the general one is off.
    pub fn should_log_item(&self, item_id: i32, equipable: bool) -> bool {
        const ADENA_ID: i32 = crate::data::item_data::ADENA_ID;
        (self.log_items && !self.log_items_small_log && !self.log_items_ids_only)
            || (self.log_items_small_log && (equipable || item_id == ADENA_ID))
            || (self.log_items_ids_only && self.log_items_ids_list.contains(&item_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_loads_html_lazily() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/config/General.ini"
        );
        let g = GeneralConfig::from_parser(&PropertiesParser::load(path));
        assert!(!g.htm_cache, "HtmCache=False");
    }

    #[test]
    fn loads_dist_gm_startup_values() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/config/General.ini"
        );
        let g = GeneralConfig::from_parser(&PropertiesParser::load(path));
        assert!(!g.gm_hero_aura, "GMHeroAura=False");
        assert!(g.gm_startup_builder_hide, "GMStartupBuilderHide=True");
        assert!(g.gm_startup_invulnerable, "GMStartupInvulnerable=True");
        assert!(g.gm_startup_invisible, "GMStartupInvisible=True");
        assert!(!g.gm_startup_silence, "GMStartupSilence=False");
        assert!(!g.gm_startup_auto_list, "GMStartupAutoList=False");
        assert!(!g.gm_startup_diet_mode, "GMStartupDietMode=False");
        assert!(!g.gm_give_special_skills, "GMGiveSpecialSkills=False");
        assert!(g.allow_manor, "AllowManor=True");
        // Manor cutover times (guards the key names against a config rename).
        assert_eq!(g.alt_manor_refresh_time, 20, "AltManorRefreshTime=20");
        assert_eq!(g.alt_manor_refresh_min, 0, "AltManorRefreshMin=0");
        assert_eq!(g.alt_manor_maintenance_min, 6, "AltManorMaintenanceMin=6");
        assert_eq!(g.alt_manor_approve_time, 6, "AltManorApproveTime=6");
        assert_eq!(g.alt_manor_approve_min, 0, "AltManorApproveMin=0");
        assert!(g.allow_lottery, "AllowLottery=True");
        assert_eq!(g.alt_lottery_prize, 50000, "AltLotteryPrize=50000");
        assert_eq!(
            g.alt_lottery_ticket_price, 2000,
            "AltLotteryTicketPrice=2000"
        );
        // Parsed via get_float (f32) → f64, so compare with tolerance.
        assert!(
            (g.alt_lottery_5_number_rate - 0.6).abs() < 1e-6,
            "AltLottery5NumberRate=0.6"
        );
        assert_eq!(
            g.alt_lottery_2and1_number_prize, 200,
            "AltLottery2and1NumberPrize=200"
        );
        assert!(
            g.alt_fish_championship_enabled,
            "AltFishChampionshipEnabled=True"
        );
        assert_eq!(g.alt_fish_championship_reward_item, 57);
        assert_eq!(
            g.alt_fish_championship_rewards,
            [800000, 500000, 300000, 200000, 100000]
        );
        assert!(g.allow_race, "AllowRace=True");
    }

    #[test]
    fn loads_dist_ground_item_autodestroy_values() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/config/General.ini"
        );
        let g = GeneralConfig::from_parser(&PropertiesParser::load(path));
        assert_eq!(
            g.autodestroy_item_after, 600,
            "AutoDestroyDroppedItemAfter=600"
        );
        assert!(
            !g.destroy_dropped_player_item,
            "DestroyPlayerDroppedItem=False"
        );
        assert!(
            !g.destroy_equipable_player_item,
            "DestroyEquipableItem=False"
        );
        assert_eq!(g.protected_items, vec![0], "ListOfProtectedItems=0");
    }
}
