//! `Player.ini`.
//!
//! These keys of the file have no effect: `AbilityMaxPoints`, `AbilityPointsResetAdena`,
//! `FeeDeleteSubClassSkills`, `FeeDeleteDualClassSkills`, `MaxNewbieBuffLevel`,
//! `MentorPenaltyForMenteeComplete` and `MentorPenaltyForMenteeLeave`.

use std::collections::HashMap;

use crate::config::common::parse_tuples_separated_by_semicolon;
use commons::config::PropertiesParser;

pub const PLAYER_CONFIG_FILE: &str = "config/Player.ini";
/// Only `CharacterDataStoreInterval` is read from this file.
const GENERAL_CONFIG_FILE: &str = "config/General.ini";

#[derive(Debug, Clone)]
pub struct CharacterConfig {
    /// Whether clan members lose the castle's circlet when the clan loses the castle or
    /// when they leave the clan.
    pub remove_castle_circlets: bool,
    /// `DeleteCharAfterDays`: 0 = delete immediately, else mark with a timer.
    pub delete_days: i32,
    /// `StartingAdena`: adena a freshly created character receives.
    pub starting_adena: i64,
    /// The most adena one player can hold. A negative value means `i32::MAX`.
    pub max_adena: i64,
    pub warehouse_slots_clan: i32,
    /// Whether a character with karma may use the warehouse and the freight.
    pub alt_karma_player_can_use_warehouse: bool,
    /// The adena for each item slot that is sent through the freight.
    pub freight_price: i32,
    pub freight_slots: i32,
    /// The chance in percent that a death raises the Death Penalty (skill 5076) by one
    /// level.
    pub death_penalty_chance: i32,
    /// Whether a character can turn with the keyboard. If false, other players do not see
    /// the turning.
    pub keyboard_movement: bool,
    pub restore_pet_on_reconnect: bool,
    pub restore_servitor_on_reconnect: bool,
    /// Drops of monsters go straight into the inventory.
    pub auto_loot: bool,
    /// The same for the drops of raid bosses.
    pub auto_loot_raids: bool,
    pub disable_tutorial: bool,
    /// `RaidLootRightsInterval` (seconds): how long a raid drop stays owned by
    /// the privileged command channel's leader.
    pub raid_loot_rights_interval: u64,
    /// `RaidLootRightsCCSize`: the minimum command-channel member count that
    /// earns raid looting rights.
    pub raid_loot_rights_cc_size: i32,
    /// `RespawnRestoreCP/HP/MP` (percent of max on revive).
    pub respawn_restore_cp: f64,
    pub respawn_restore_hp: f64,
    pub respawn_restore_mp: f64,
    /// `MaxPvtStoreBuySlotsDwarf` and `MaxPvtStoreBuySlotsOther`: how many lines a private
    /// store that buys may have.
    pub max_pvtstore_buy_slots_dwarf: i32,
    pub max_pvtstore_buy_slots_other: i32,
    /// `AltPartyRange`: also the max reward distance from a killed monster.
    pub alt_party_range: i32,
    /// Whether a death costs experience. The loss can cost any number of levels.
    pub player_delevel: bool,
    /// A death in a peace zone drops no item and costs no experience.
    pub peace_zone_death_no_penalty: bool,
    /// `RandomRespawnInTownEnabled`: pick a random town respawn point instead
    /// of the first.
    pub random_respawn_in_town: bool,
    pub alt_party_max_members: usize,
    /// When the leader leaves, another member leads the party. Otherwise the party ends.
    pub alt_leave_party_leader: bool,
    pub petitioning_allowed: bool,
    /// `MaxPetitionsPerPlayer`: petitions one player may submit per period (5).
    pub max_petitions_per_player: i32,
    /// `MaxPetitionsPending`: total pending petitions the queue holds (25).
    pub max_petitions_pending: i32,
    /// Decides which members share the experience of a party. With "highfive", the share
    /// depends on the difference in level.
    pub party_xp_cutoff_method: String,
    pub party_xp_cutoff_level: i32,
    pub party_xp_cutoff_percent: f64,
    pub party_xp_cutoff_gaps: Vec<(i32, i32)>,
    pub party_xp_cutoff_gap_percents: Vec<i32>,
    /// Multiplies the weight a character can carry.
    pub alt_weight_limit: f64,
    pub inventory_max_no_dwarf: i32,
    pub inventory_max_dwarf: i32,
    /// `MaximumSlotsForGMPlayer` — GMs get their own, larger cap.
    pub inventory_max_gm: i32,
    pub crafting_enabled: bool,
    /// `CraftingInCombat`: whether a player in attack stance may craft from
    /// their own recipe book.
    pub crafting_in_combat: bool,
    /// How many recipes fit into each recipe book.
    pub dwarf_recipe_limit: i32,
    pub common_recipe_limit: i32,
    /// Whether a recipe can give its rare product. Interlude has no such results, so this
    /// is only on in tests.
    pub craft_masterwork: bool,
    /// Crafting takes time and gives experience and SP. If false, the item is ready at
    /// once.
    pub alt_game_creation: bool,
    /// A player can add a subclass without the quests Fate's Whisper and Mimir's Elixir.
    pub alt_sub_class_without_quests: bool,
    pub alt_game_creation_speed: f64,
    /// Multiply the experience and SP of a craft. The bonus for rare items does not exist
    /// in Interlude and stays 1.
    pub alt_game_creation_xp_rate: f64,
    pub alt_game_creation_sp_rate: f64,
    pub alt_game_creation_rare_xpsp_rate: f64,
    /// Players learn all skills for their level at login and at every level-up.
    pub auto_learn_skills: bool,
    /// `AutoLearnSkills` also teaches skills that normally need a book.
    pub auto_learn_skills_without_items: bool,
    /// `FeeDeleteTransferSkills`: the adena a healer trainer asks before he
    /// cleanses the Holy Pomander.
    pub fee_delete_transfer_skills: i64,
    /// `AutoLearnSkills` also teaches Divine Inspiration (skill 1405). GMs always learn it.
    pub auto_learn_divine_inspiration: bool,
    /// Whether Divine Inspiration costs its book. If false, the skill does not cost SP
    /// either, but the player must still have enough SP.
    pub divine_inspiration_sp_book_needed: bool,
    /// The first step of each enchant route (+1, level 101 or 141) uses up a Secret Book of
    /// Giants (6622).
    pub enchant_skill_sp_book_needed: bool,
    /// A trainer offers the skills of every class he teaches. They cost twice the SP for
    /// another class, and three times between fighters and mages.
    pub alt_game_skill_learn: bool,
    /// Equipment above the character's grade gives a grade penalty.
    pub expertise_penalty: bool,
    /// A skill that needs a higher level than the character has now falls back to the
    /// highest level that is still allowed, or is removed.
    pub decrease_skill_level: bool,
    /// Removes a skill as soon as the character is below its level. Without this, a skill
    /// stays for 9 more levels. Always false outside tests.
    pub strict_delevel_skill_removal: bool,
    /// How often each online player is saved, in game ticks. The ini file has minutes. A
    /// crash loses at most this much progress.
    pub character_data_store_interval_ticks: u64,
    /// The highest values that stats can reach, and a bonus to the running speed.
    pub run_spd_boost: f64,
    pub max_p_atk: f64,
    pub max_m_atk: f64,
    pub max_p_crit_rate: f64,
    pub max_m_crit_rate: f64,
    pub max_p_atk_speed: f64,
    pub max_m_atk_speed: f64,
    pub max_evasion: f64,
    /// The highest running speed of a player. GMs can be faster.
    pub max_run_speed: f64,
    /// Summons have no speed limit, so this is `f64::MAX`.
    pub max_run_speed_summon: f64,
    /// The most SP a player can have. A negative value means no limit, see
    /// [`Self::sp_ceiling`].
    pub max_sp: i64,
    /// `MinAbnormalStateSuccessRate` / `MaxAbnormalStateSuccessRate`: the
    /// bounds of a debuff's landing chance, see
    /// [`crate::model::formulas::land_rate::calc_effect_land_rate`].
    pub min_abnormal_state_success_rate: f64,
    pub max_abnormal_state_success_rate: f64,
    /// The base number of slots in a private warehouse. The skill Expand Warehouse adds
    /// more.
    pub warehouse_slots_dwarf: i32,
    pub warehouse_slots_no_dwarf: i32,
    /// `AltMaxNumOfClansInAlly` — how many clans one alliance may hold.
    pub max_num_of_clans_in_ally: usize,
    /// `AltClanMembersForWar` — the member count both sides need before a clan
    /// war may be declared (alongside clan level 3).
    pub clan_members_for_war: usize,
    /// The highest grade that shops and recipe lists offer. `EVENT` shows everything and is
    /// only changed in tests.
    pub max_equipable_item_grade: crate::data::item_data::kinds::CrystalType,
    /// `MaxBuffAmount` (20): how many buffs, songs and dances a creature can
    /// hold in all. The oldest one leaves when a new one does not fit.
    pub max_buff_count: i32,
    /// `MaxSubclass` (5) — how many subclass slots a character may hold.
    pub max_subclass: i32,
    /// Each dance or song already active adds half of its MP cost to the next one.
    pub dance_consume_additional_mp: bool,
    /// Buffs and cooldowns are saved at logout and restored at login.
    pub store_skill_cooltime: bool,
    /// Dances and songs also survive a relog.
    pub alt_store_dances: bool,
    /// A buff cannot replace a debuff of the same abnormal type and level.
    pub debuff_overrides_buff: bool,
    /// Up to this level, the normal teleports of gatekeepers are free.
    pub max_free_teleport_level: i32,
    /// A character may recommend the same person more than once a day.
    pub alt_recommend: bool,
    /// Whether a character with karma may use gatekeepers.
    pub alt_karma_player_can_use_gk: bool,
    /// Whether a character with karma may talk to merchants and fishermen. If not, the page
    /// `<npcId>-pk.htm` is shown, for NPCs that have one.
    pub alt_karma_player_can_shop: bool,

    /// Whether a character with karma can be attacked in a peace zone.
    pub alt_karma_player_can_be_killed_in_peace_zone: bool,
    /// Whether a character with karma may trade.
    pub alt_karma_player_can_trade: bool,
    /// For this many seconds after entering the world, monsters do not attack the character
    /// and its summon is invulnerable. The protection ends with the player's first action.
    pub player_spawn_protection: i32,
    /// `OffsetOnTeleportEnabled` and `MaxOffsetOnTeleport`: players arrive at a random
    /// point near the destination, so they do not all stand on the same spot.
    pub offset_on_teleport_enabled: bool,
    pub max_offset_on_teleport: i32,

    /// Items that can never be enchanted.
    pub enchant_black_list: Vec<i32>,
    /// `AugmentationBlackList`: items that cannot be augmented.
    pub augmentation_black_list: Vec<i32>,
    /// `RetailLikeAugmentation`: rolls from `retailchances.xml` instead of using the skill,
    /// glow and base stat chances below. It is off, as in aCis.
    pub retail_like_augmentation: bool,
    /// `RetailLikeAugmentation{No,Mid,High,Top}GradeChance`: the chance of yellow, blue,
    /// purple and red for each grade of life stone.
    pub retail_like_augmentation_grade_chance: [[i32; 4]; 4],
    /// `Augmentation{NG,Mid,High,Top}SkillChance`, by the grade of the life stone.
    pub augmentation_skill_chance: [i32; 4],
    /// `Augmentation{NG,Mid,High,Top}GlowChance`, by the grade of the life stone.
    pub augmentation_glow_chance: [i32; 4],
    /// `AugmentationBaseStatChance`
    pub augmentation_base_stat_chance: i32,
    /// Refuses a scroll if the item has already reached the limit of the scroll or of the
    /// item.
    pub disable_over_enchanting: bool,
    /// At login, items with a higher enchantment than `EnchantItemGroups.xml` allows are
    /// destroyed and the owner is punished.
    ///
    /// The limit for accessories comes from the names of the enchant groups. If no name
    /// matches, the limit for armor is used. Without this, every enchanted ring and
    /// necklace would be destroyed.
    pub over_enchant_protection: bool,
    /// `OverEnchantPunishment`: what happens to the owner of such an item.
    pub over_enchant_punishment: crate::model::punishment::IllegalActionPunishment,
    /// Whether augmented items can be traded, sold, dropped and sent by freight.
    pub alt_allow_augment_trade: bool,
    /// `AltBlacksmithUseRecipes`: multisell crafting consumes the recipe.
    pub alt_blacksmith_use_recipes: bool,

    /// `DaysBeforeJoinAClan`: how long a player who left a clan cannot join another one,
    /// and how long the clan cannot invite after dismissing a member.
    pub alt_clan_join_days: i32,
    /// How many days a clan has to wait after it stopped a war, before it can declare war on
    /// the same clan again.
    pub days_before_same_clan_war: i32,
    /// How many days the leader of a dissolved clan has to wait before founding a new one.
    pub alt_clan_create_days: i32,
    /// `DaysToPassToDissolveAClan` — the delay between requesting dissolution
    /// and it taking effect.
    pub alt_clan_dissolve_days: i32,
    /// How many days a clan has to wait in each case: after it left an alliance, after it
    /// was dismissed from one, after it dismissed another clan and after it dissolved its
    /// alliance.
    pub alt_ally_join_days_when_leaved: i32,
    pub alt_ally_join_days_when_dismissed: i32,
    pub alt_accept_clan_days_when_dismissed: i32,
    pub alt_create_ally_days_when_dissolved: i32,
    /// If true, the privilege `CL_VIEW_WAREHOUSE` is enough to take items out. If false,
    /// only the clan leader can do it.
    pub alt_members_can_withdraw_from_clan_wh: bool,
    /// A new clan leader takes over at once. Otherwise it happens in the daily task.
    pub alt_clan_leader_instant_activation: bool,
    /// The area skills of a party do not hit other parties of its command channel.
    pub alt_command_channel_friends: bool,
    /// Clan skills use up their required items when the leader learns them.
    pub life_crystal_needed: bool,

    /// Whether damage can interrupt a cast. The setting is `cast` or `all` for this. The
    /// value `bow` has no effect of its own.
    pub alt_game_cancel_cast: bool,
    /// A hit on a stunned target may free them. `true` outside tests.
    pub alt_game_stun_break: bool,
    /// `EffectTickRatio`: the length of an effect tick in milliseconds. An effect with
    /// `ticks="N"` works every `N × ratio` ms, each time with `power × N × ratio / 1000`.
    pub effect_tick_ratio_ms: i64,

    /// Text that a character name may not contain, such as parts of "announcement". Upper
    /// and lower case count as the same.
    pub forbidden_names: Vec<String>,
    /// Whether herbs go straight to the player. `AutoLoot` does not include them, because
    /// players are meant to walk over them.
    pub auto_loot_herbs: bool,
    /// `AutoLootItemIds`: items that are always looted automatically. 0 stands for none.
    pub auto_loot_item_ids: std::collections::HashSet<i32>,

    /// The highest level of the game plus one: 81 when the setting is 80. The experience
    /// table and all comparisons use it this way.
    pub maximum_player_level: i32,

    /// `BaseSubclassLevel` — the level (and matching exp) a newly added
    /// subclass starts on.
    pub base_subclass_level: i32,
    /// The highest level of a subclass.
    pub max_subclass_level: i32,
    /// Every village master adds subclasses. Otherwise only those who fit the race and kind
    /// of the class do.
    pub alt_game_subclass_everywhere: bool,

    /// Whether gatekeepers teleport to and from a castle town while its siege is running.
    pub teleport_while_siege_in_progress: bool,
    /// The cast time of `/unstuck` in seconds.
    pub unstuck_interval: i32,
    /// How long a character may stay in a teleport before the server finishes it, in game
    /// ticks. 0 turns this off.
    ///
    /// A teleport is only complete when the client answers with `Appearing`. Until then the
    /// character is invisible to everyone. If a client never answers, only a relog would
    /// help. Values below about 60 seconds are dangerous, because a slow client may still
    /// be loading.
    pub teleport_watchdog_timeout_ticks: u64,
    /// Whether the success of a magic skill depends on the level of the skill instead of
    /// the level of the caster. Spoil also uses this.
    pub calculate_magic_success_by_skill_magic_level: bool,
    /// Whether magic can be resisted. If false, magic always does full damage.
    pub magic_failures: bool,
    pub skill_duration_list: HashMap<i32, i32>,
}

impl Default for CharacterConfig {
    fn default() -> Self {
        Self {
            remove_castle_circlets: true,
            delete_days: 1,
            starting_adena: 0,
            max_adena: 2_000_000_000,
            warehouse_slots_clan: 150,
            alt_karma_player_can_use_warehouse: false,
            freight_price: 1000,
            freight_slots: 200,
            death_penalty_chance: 20,
            keyboard_movement: true,
            restore_pet_on_reconnect: true,
            restore_servitor_on_reconnect: true,
            auto_loot: false,
            auto_loot_raids: false,
            disable_tutorial: false,
            raid_loot_rights_interval: 900,
            raid_loot_rights_cc_size: 45,
            respawn_restore_cp: 0.0,
            respawn_restore_hp: 65.0,
            respawn_restore_mp: 0.0,
            alt_party_range: 1500,
            max_pvtstore_buy_slots_dwarf: 5,
            max_pvtstore_buy_slots_other: 4,
            player_delevel: true,
            peace_zone_death_no_penalty: true,
            random_respawn_in_town: true,
            alt_party_max_members: 7,
            alt_leave_party_leader: false,
            petitioning_allowed: true,
            max_petitions_per_player: 5,
            max_petitions_pending: 25,
            party_xp_cutoff_method: "level".to_string(),
            party_xp_cutoff_level: 20,
            party_xp_cutoff_percent: 3.0,
            party_xp_cutoff_gaps: vec![(0, 9), (10, 14), (15, 99)],
            party_xp_cutoff_gap_percents: vec![100, 30, 0],
            alt_weight_limit: 1.0,
            inventory_max_no_dwarf: 80,
            inventory_max_dwarf: 100,
            inventory_max_gm: 250,
            crafting_enabled: true,
            crafting_in_combat: false,
            dwarf_recipe_limit: 100,
            common_recipe_limit: 100,
            craft_masterwork: true,
            alt_game_creation: false,
            alt_sub_class_without_quests: false,
            alt_game_creation_speed: 1.0,
            alt_game_creation_xp_rate: 1.0,
            alt_game_creation_sp_rate: 1.0,
            alt_game_creation_rare_xpsp_rate: 1.0,
            auto_learn_skills: false,
            auto_learn_skills_without_items: true,
            fee_delete_transfer_skills: 10_000_000,
            auto_learn_divine_inspiration: false,
            divine_inspiration_sp_book_needed: true,
            enchant_skill_sp_book_needed: true,
            alt_game_skill_learn: false,
            expertise_penalty: true,
            decrease_skill_level: true,
            // Most tests rely on this default.
            strict_delevel_skill_removal: false,
            character_data_store_interval_ticks: 15 * 600,
            run_spd_boost: 0.0,
            max_p_atk: 999_999.0,
            max_m_atk: 999_999.0,
            max_p_crit_rate: 500.0,
            max_m_crit_rate: 200.0,
            max_p_atk_speed: 1500.0,
            max_m_atk_speed: 1999.0,
            max_evasion: 250.0,
            max_run_speed: 250.0,
            max_run_speed_summon: 350.0,
            max_sp: 50_000_000_000,
            min_abnormal_state_success_rate: 0.0,
            max_abnormal_state_success_rate: 95.0,
            warehouse_slots_dwarf: 120,
            warehouse_slots_no_dwarf: 100,
            max_num_of_clans_in_ally: 3,
            clan_members_for_war: 15,
            max_equipable_item_grade: crate::data::item_data::kinds::CrystalType::S,
            max_buff_count: 20,
            max_subclass: 5,
            dance_consume_additional_mp: true,
            store_skill_cooltime: true,
            alt_store_dances: false,
            debuff_overrides_buff: false,
            max_free_teleport_level: 99,
            alt_recommend: false,
            alt_karma_player_can_use_gk: false,
            alt_karma_player_can_shop: false,
            alt_karma_player_can_be_killed_in_peace_zone: false,
            alt_karma_player_can_trade: true,
            player_spawn_protection: 600,
            offset_on_teleport_enabled: true,
            max_offset_on_teleport: 50,
            enchant_black_list: Vec::new(),
            augmentation_black_list: Vec::new(),
            retail_like_augmentation: false,
            retail_like_augmentation_grade_chance: [[55, 35, 7, 3]; 4],
            augmentation_skill_chance: [15, 30, 45, 60],
            augmentation_glow_chance: [0, 40, 70, 100],
            augmentation_base_stat_chance: 1,
            disable_over_enchanting: true,
            over_enchant_protection: true,
            over_enchant_punishment: crate::model::punishment::IllegalActionPunishment::Jail,
            alt_allow_augment_trade: false,
            alt_blacksmith_use_recipes: true,
            alt_clan_join_days: 1,
            days_before_same_clan_war: 5,
            alt_clan_create_days: 10,
            alt_clan_dissolve_days: 1,
            alt_ally_join_days_when_leaved: 1,
            alt_ally_join_days_when_dismissed: 1,
            alt_accept_clan_days_when_dismissed: 1,
            alt_create_ally_days_when_dissolved: 1,
            alt_members_can_withdraw_from_clan_wh: false,
            alt_clan_leader_instant_activation: false,
            alt_command_channel_friends: true,
            life_crystal_needed: true,
            alt_game_cancel_cast: true,
            alt_game_stun_break: true,
            effect_tick_ratio_ms: 666,
            forbidden_names: Vec::new(),
            auto_loot_herbs: false,
            auto_loot_item_ids: std::collections::HashSet::new(),
            // One more than the highest level, see the field.
            maximum_player_level: 81,
            base_subclass_level: 40,
            max_subclass_level: 80,
            alt_game_subclass_everywhere: true,
            teleport_while_siege_in_progress: true,
            unstuck_interval: 300,
            teleport_watchdog_timeout_ticks: 0,
            calculate_magic_success_by_skill_magic_level: true,
            magic_failures: true,
            skill_duration_list: HashMap::new(),
        }
    }
}

/// Reads `AltGameCancelByHit` as (cancels casts, cancels bow shots). `all` sets both, and
/// an unknown value sets none.
fn cancel_by_hit(raw: &str) -> (bool, bool) {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cast" => (true, false),
        "bow" => (false, true),
        "all" => (true, true),
        _ => (false, false),
    }
}

/// Reads the four chances in percent for yellow, blue, purple and red. Returns `None` for a
/// malformed value.
fn parse_color_chances(raw: &str) -> Option<[i32; 4]> {
    let parts: Vec<i32> = raw
        .split(',')
        .map(|s| s.trim().parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Reads a list of ids and sorts it, because it is searched with a binary search.
fn parse_id_list(raw: &str) -> Vec<i32> {
    let mut ids: Vec<i32> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

impl CharacterConfig {
    /// How far a scattered teleport can end from its destination, or 0 if that is turned
    /// off. Only a few teleports are scattered. Gatekeepers and quests always hit the exact
    /// point.
    pub fn teleport_offset(&self) -> i32 {
        if self.offset_on_teleport_enabled {
            self.max_offset_on_teleport.max(0)
        } else {
            0
        }
    }

    /// The highest SP. A negative `MaxSp` means no limit.
    pub fn sp_ceiling(&self) -> i64 {
        if self.max_sp >= 0 {
            self.max_sp
        } else {
            i64::MAX
        }
    }

    /// The number of inventory slots. Dwarves have more.
    pub fn inventory_limit(&self, race: i32) -> i32 {
        if race == crate::enums::Race::Dwarf as i32 {
            self.inventory_max_dwarf
        } else {
            self.inventory_max_no_dwarf
        }
    }

    /// The number of inventory slots before skills add more. GMs have their own number,
    /// whatever their race.
    pub fn inventory_limit_for(&self, race: i32, is_gm: bool) -> i32 {
        if is_gm {
            self.inventory_max_gm
        } else {
            self.inventory_limit(race)
        }
    }

    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        let p = PropertiesParser::load_rel(root, PLAYER_CONFIG_FILE);
        let general = PropertiesParser::load_rel(root, GENERAL_CONFIG_FILE);
        let d = Self::default();
        Self {
            delete_days: p.get_int("DeleteCharAfterDays", 7),
            starting_adena: p.get_int("StartingAdena", 0) as i64,
            // A negative value means no limit, and one that is too large falls back to the
            // default.
            max_adena: match p.get_long("MaxAdena", d.max_adena) {
                v if v > i64::from(i32::MAX) => d.max_adena,
                v if v < 0 => i64::from(i32::MAX),
                v => v,
            },
            warehouse_slots_clan: p.get_int("MaximumWarehouseSlotsForClan", 200),
            alt_karma_player_can_use_warehouse: p.get_bool(
                "AltKarmaPlayerCanUseWareHouse",
                d.alt_karma_player_can_use_warehouse,
            ),
            freight_price: p.get_int("FreightPrice", d.freight_price),
            freight_slots: p.get_int("MaximumFreightSlots", d.freight_slots),
            death_penalty_chance: p.get_int("DeathPenaltyChance", d.death_penalty_chance),
            keyboard_movement: p.get_bool("KeyboardMovement", true),
            restore_pet_on_reconnect: p.get_bool("RestorePetOnReconnect", true),
            restore_servitor_on_reconnect: p.get_bool("RestoreServitorOnReconnect", true),
            remove_castle_circlets: p.get_bool("RemoveCastleCirclets", d.remove_castle_circlets),
            auto_loot: p.get_bool("AutoLoot", d.auto_loot),
            auto_loot_raids: p.get_bool("AutoLootRaids", d.auto_loot_raids),
            disable_tutorial: p.get_bool("DisableTutorial", d.disable_tutorial),
            raid_loot_rights_interval: p.get_int("RaidLootRightsInterval", 300) as u64,
            raid_loot_rights_cc_size: p.get_int("RaidLootRightsCCSize", 18),
            respawn_restore_cp: p.get_float("RespawnRestoreCP", 0.0) as f64,
            respawn_restore_hp: p.get_float("RespawnRestoreHP", 65.0) as f64,
            respawn_restore_mp: p.get_float("RespawnRestoreMP", 0.0) as f64,
            max_pvtstore_buy_slots_dwarf: p
                .get_int("MaxPvtStoreBuySlotsDwarf", d.max_pvtstore_buy_slots_dwarf),
            max_pvtstore_buy_slots_other: p
                .get_int("MaxPvtStoreBuySlotsOther", d.max_pvtstore_buy_slots_other),
            alt_party_range: p.get_int("AltPartyRange", d.alt_party_range),
            player_delevel: p.get_bool("Delevel", d.player_delevel),
            peace_zone_death_no_penalty: p
                .get_bool("PeaceZoneDeathNoPenalty", d.peace_zone_death_no_penalty),
            random_respawn_in_town: p
                .get_bool("RandomRespawnInTownEnabled", d.random_respawn_in_town),
            alt_party_max_members: p.get_int("AltPartyMaxMembers", 9).max(2) as usize,
            alt_leave_party_leader: p.get_bool("AltLeavePartyLeader", true),
            petitioning_allowed: p.get_bool("PetitioningAllowed", d.petitioning_allowed),
            max_petitions_per_player: p
                .get_int("MaxPetitionsPerPlayer", d.max_petitions_per_player),
            max_petitions_pending: p.get_int("MaxPetitionsPending", d.max_petitions_pending),
            party_xp_cutoff_method: p.get_string("PartyXpCutoffMethod", "level").to_lowercase(),
            party_xp_cutoff_level: p.get_int("PartyXpCutoffLevel", 20),
            party_xp_cutoff_percent: p.get_float("PartyXpCutoffPercent", 3.0) as f64,
            party_xp_cutoff_gaps: parse_tuples_separated_by_semicolon(
                &p.get_string("PartyXpCutoffGaps", "0,9;10,14;15,99"),
            ),
            party_xp_cutoff_gap_percents: p
                .get_string("PartyXpCutoffGapPercent", "100;30;0")
                .split(';')
                .filter_map(|v| v.trim().parse().ok())
                .collect(),
            alt_weight_limit: p.get_float("AltWeightLimit", d.alt_weight_limit as f32) as f64,
            inventory_max_no_dwarf: p.get_int("MaximumSlotsForNoDwarf", d.inventory_max_no_dwarf),
            inventory_max_dwarf: p.get_int("MaximumSlotsForDwarf", d.inventory_max_dwarf),
            inventory_max_gm: p.get_int("MaximumSlotsForGMPlayer", d.inventory_max_gm),
            crafting_enabled: p.get_bool("CraftingEnabled", d.crafting_enabled),
            crafting_in_combat: p.get_bool("CraftingInCombat", d.crafting_in_combat),
            dwarf_recipe_limit: p.get_int("DwarfRecipeLimit", 50),
            common_recipe_limit: p.get_int("CommonRecipeLimit", 50),
            // Interlude has no masterwork items.
            craft_masterwork: false,
            alt_game_creation: p.get_bool("AltGameCreation", d.alt_game_creation),
            alt_sub_class_without_quests: p
                .get_bool("AltSubClassWithoutQuests", d.alt_sub_class_without_quests),
            alt_game_creation_speed: f64::from(p.get_float("AltGameCreationSpeed", 1.0)),
            alt_game_creation_xp_rate: f64::from(p.get_float("AltGameCreationXpRate", 1.0)),
            alt_game_creation_sp_rate: f64::from(p.get_float("AltGameCreationSpRate", 1.0)),
            alt_game_creation_rare_xpsp_rate: 1.0,
            auto_learn_skills: p.get_bool("AutoLearnSkills", d.auto_learn_skills),
            auto_learn_skills_without_items: p.get_bool(
                "AutoLearnSkillsWithoutItems",
                false),
            fee_delete_transfer_skills: i64::from(p.get_int("FeeDeleteTransferSkills", 10_000_000)),
            auto_learn_divine_inspiration: p.get_bool(
                "AutoLearnDivineInspiration",
                d.auto_learn_divine_inspiration,
            ),
            divine_inspiration_sp_book_needed: p.get_bool(
                "DivineInspirationSpBookNeeded",
                d.divine_inspiration_sp_book_needed,
            ),
            enchant_skill_sp_book_needed: p
                .get_bool("EnchantSkillSpBookNeeded", d.enchant_skill_sp_book_needed),
            alt_game_skill_learn: p.get_bool("AltGameSkillLearn", d.alt_game_skill_learn),
            expertise_penalty: p.get_bool("ExpertisePenalty", d.expertise_penalty),
            decrease_skill_level: p.get_bool("DecreaseSkillOnDelevel", d.decrease_skill_level),
            strict_delevel_skill_removal: false,
            character_data_store_interval_ticks: general
                .get_int("CharacterDataStoreInterval", 15)
                .max(1) as u64
                * 600,
            run_spd_boost: p.get_float("RunSpeedBoost", 0.0) as f64,
            max_p_atk: p.get_float("MaxPAtk", 999_999.0) as f64,
            max_m_atk: p.get_float("MaxMAtk", 999_999.0) as f64,
            max_p_crit_rate: p.get_float("MaxPCritRate", 500.0) as f64,
            max_m_crit_rate: p.get_float("MaxMCritRate", 200.0) as f64,
            max_p_atk_speed: p.get_float("MaxPAtkSpeed", 1500.0) as f64,
            max_m_atk_speed: p.get_float("MaxMAtkSpeed", 1999.0) as f64,
            max_evasion: p.get_float("MaxEvasion", 250.0) as f64,
            max_run_speed: p.get_float("MaxRunSpeed", 250.0) as f64,
            max_run_speed_summon: f64::MAX,
            max_sp: p.get_long("MaxSp", 2000000000),
            min_abnormal_state_success_rate: f64::from(p.get_int("MinAbnormalStateSuccessRate", 0)),
            max_abnormal_state_success_rate: f64::from(
                p.get_int("MaxAbnormalStateSuccessRate", 95),
            ),
            warehouse_slots_dwarf: p.get_int("MaximumWarehouseSlotsForDwarf", 120),
            warehouse_slots_no_dwarf: p.get_int("MaximumWarehouseSlotsForNoDwarf", 100),
            max_num_of_clans_in_ally: p.get_int("AltMaxNumOfClansInAlly", 3).max(0) as usize,
            clan_members_for_war: p.get_int("AltClanMembersForWar", 15).max(0) as usize,
            max_equipable_item_grade: crate::data::item_data::kinds::CrystalType::Event,
            max_buff_count: p.get_int("MaxBuffAmount", 20),
            max_subclass: p.get_int("MaxSubclass", 3),
            dance_consume_additional_mp: p
                .get_bool("DanceConsumeAdditionalMP", d.dance_consume_additional_mp),
            store_skill_cooltime: p.get_bool("StoreSkillCooltime", d.store_skill_cooltime),
            alt_store_dances: p.get_bool("AltStoreDances", true),
            debuff_overrides_buff: p.get_bool("DebuffOverridesBuff", d.debuff_overrides_buff),
            max_free_teleport_level: p.get_int("MaxFreeTeleportLevel", 40),
            alt_recommend: p.get_bool("AltRecommend", d.alt_recommend),
            alt_karma_player_can_use_gk: p
                .get_bool("AltKarmaPlayerCanUseGK", d.alt_karma_player_can_use_gk),
            alt_karma_player_can_shop: p
                .get_bool("AltKarmaPlayerCanShop", d.alt_karma_player_can_shop),
            alt_karma_player_can_be_killed_in_peace_zone: p.get_bool(
                "AltKarmaPlayerCanBeKilledInPeaceZone",
                d.alt_karma_player_can_be_killed_in_peace_zone,
            ),
            alt_karma_player_can_trade: p
                .get_bool("AltKarmaPlayerCanTrade", d.alt_karma_player_can_trade),
            player_spawn_protection: p.get_int("PlayerSpawnProtection", d.player_spawn_protection),
            offset_on_teleport_enabled: p
                .get_bool("OffsetOnTeleportEnabled", d.offset_on_teleport_enabled),
            max_offset_on_teleport: p.get_int("MaxOffsetOnTeleport", d.max_offset_on_teleport),
            enchant_black_list: parse_id_list(&p.get_string("EnchantBlackList", "7816,7817,7818,7819,7820,7821,7822,7823,7824,7825,7826,7827,7828,7829,7830,7831,13293,13294,13296")),
            augmentation_black_list: parse_id_list(&p.get_string("AugmentationBlackList", "6656,6657,6658,6659,6660,6661,6662,8191")),
            retail_like_augmentation: p
                .get_bool("RetailLikeAugmentation", d.retail_like_augmentation),
            retail_like_augmentation_grade_chance: std::array::from_fn(|i| {
                let grade = ["No", "Mid", "High", "Top"][i];
                parse_color_chances(
                    &p.get_string(
                        &format!("RetailLikeAugmentation{grade}GradeChance"),
                        "55,35,7,3",
                    ),
                )
                .unwrap_or(d.retail_like_augmentation_grade_chance[i])
            }),
            augmentation_skill_chance: {
                let k = d.augmentation_skill_chance;
                [
                    p.get_int("AugmentationNGSkillChance", k[0]),
                    p.get_int("AugmentationMidSkillChance", k[1]),
                    p.get_int("AugmentationHighSkillChance", k[2]),
                    p.get_int("AugmentationTopSkillChance", k[3]),
                ]
            },
            augmentation_glow_chance: {
                let k = d.augmentation_glow_chance;
                [
                    p.get_int("AugmentationNGGlowChance", k[0]),
                    p.get_int("AugmentationMidGlowChance", k[1]),
                    p.get_int("AugmentationHighGlowChance", k[2]),
                    p.get_int("AugmentationTopGlowChance", k[3]),
                ]
            },
            augmentation_base_stat_chance: p.get_int(
                "AugmentationBaseStatChance",
                d.augmentation_base_stat_chance,
            ),
            disable_over_enchanting: p.get_bool("DisableOverEnchanting", d.disable_over_enchanting),
            over_enchant_protection: p.get_bool("OverEnchantProtection", d.over_enchant_protection),
            over_enchant_punishment:
                crate::model::punishment::IllegalActionPunishment::find_by_name(
                    &p.get_string("OverEnchantPunishment", "JAIL"),
                ),
            alt_allow_augment_trade: p.get_bool("AltAllowAugmentTrade", d.alt_allow_augment_trade),
            alt_blacksmith_use_recipes: p
                .get_bool("AltBlacksmithUseRecipes", d.alt_blacksmith_use_recipes),
            alt_clan_join_days: p.get_int("DaysBeforeJoinAClan", d.alt_clan_join_days),
            days_before_same_clan_war: p
                .get_int("DaysBeforeSameClanWar", d.days_before_same_clan_war),
            alt_clan_create_days: p.get_int("DaysBeforeCreateAClan", d.alt_clan_create_days),
            alt_clan_dissolve_days: p
                .get_int("DaysToPassToDissolveAClan", 7),
            alt_ally_join_days_when_leaved: p.get_int(
                "DaysBeforeJoinAllyWhenLeaved",
                d.alt_ally_join_days_when_leaved,
            ),
            alt_ally_join_days_when_dismissed: p.get_int(
                "DaysBeforeJoinAllyWhenDismissed",
                d.alt_ally_join_days_when_dismissed,
            ),
            alt_accept_clan_days_when_dismissed: p.get_int(
                "DaysBeforeAcceptNewClanWhenDismissed",
                d.alt_accept_clan_days_when_dismissed,
            ),
            alt_create_ally_days_when_dissolved: p.get_int(
                "DaysBeforeCreateNewAllyWhenDissolved",
                10),
            alt_members_can_withdraw_from_clan_wh: p.get_bool(
                "AltMembersCanWithdrawFromClanWH",
                d.alt_members_can_withdraw_from_clan_wh,
            ),
            alt_clan_leader_instant_activation: p.get_bool(
                "AltClanLeaderInstantActivation",
                d.alt_clan_leader_instant_activation,
            ),
            alt_command_channel_friends: p
                .get_bool("AltCommandChannelFriends", false),
            life_crystal_needed: p.get_bool("LifeCrystalNeeded", d.life_crystal_needed),
            alt_game_cancel_cast: cancel_by_hit(&p.get_string("AltGameCancelByHit", "cast")).0,
            alt_game_stun_break: true,
            effect_tick_ratio_ms: p.get_long("EffectTickRatio", d.effect_tick_ratio_ms),
            forbidden_names: p
                .get_string("ForbiddenNames", "annou,ammou,amnou,anmou,anou,amou")
                .split(',')
                .map(|n| n.trim().to_ascii_lowercase())
                .filter(|n| !n.is_empty())
                .collect(),
            auto_loot_herbs: p.get_bool("AutoLootHerbs", d.auto_loot_herbs),
            auto_loot_item_ids: p
                .get_string("AutoLootItemIds", "0")
                .split(',')
                .filter_map(|id| id.trim().parse().ok())
                .collect(),
            // The setting names the last level a player can reach, so the limit is one
            // higher.
            maximum_player_level: p.get_int("MaximumPlayerLevel", 80) + 1,
            base_subclass_level: p.get_int("BaseSubclassLevel", d.base_subclass_level),
            max_subclass_level: p.get_int("MaxSubclassLevel", d.max_subclass_level),
            alt_game_subclass_everywhere: p
                .get_bool("AltSubclassEverywhere", false),
            teleport_while_siege_in_progress: p.get_bool(
                "TeleportWhileSiegeInProgress",
                false),
            unstuck_interval: p.get_int("UnstuckInterval", d.unstuck_interval),
            // The game runs 10 ticks per second. A negative value counts as 0.
            teleport_watchdog_timeout_ticks: p.get_int("TeleportWatchdogTimeout", 0).max(0) as u64
                * 10,
            calculate_magic_success_by_skill_magic_level: p.get_bool(
                "CalculateMagicSuccessBySkillMagicLevel",
                d.calculate_magic_success_by_skill_magic_level,
            ),
            magic_failures: p.get_bool("MagicFailures", d.magic_failures),
            skill_duration_list: if p
                .get_bool("EnableModifySkillDuration", false)
            {
                parse_tuples_separated_by_semicolon(&p.get_string("SkillDurationList", ""))
            } else {
                HashMap::new()
            },
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn cancel_by_hit_parses_its_four_settings() {
        assert_eq!(cancel_by_hit("cast"), (true, false));
        assert_eq!(cancel_by_hit("bow"), (false, true));
        assert_eq!(cancel_by_hit("all"), (true, true));
        assert_eq!(cancel_by_hit("  ALL "), (true, true), "trimmed, any case");
        assert_eq!(cancel_by_hit("none"), (false, false));
        assert_eq!(cancel_by_hit(""), (false, false));
    }

    #[test]
    fn id_lists_are_sorted_and_deduped_like_javas() {
        assert_eq!(parse_id_list("3,1,2"), vec![1, 2, 3]);
        assert_eq!(parse_id_list("5, 5 ,4"), vec![4, 5], "trimmed and deduped");
        assert_eq!(parse_id_list(""), Vec::<i32>::new());
        assert_eq!(parse_id_list("7,,8"), vec![7, 8], "empty entries skipped");
        assert_eq!(parse_id_list("9,oops,10"), vec![9, 10], "junk skipped");
        // The property the lookup depends on.
        let ids = parse_id_list("7827,7816,7820");
        assert!(ids.binary_search(&7816).is_ok());
        assert!(ids.binary_search(&7817).is_err());
    }

    use super::*;

    #[test]
    fn skill_duration_list_parses_id_second_pairs() {
        // The value can end with `;` and contain spaces and malformed parts.
        let m: HashMap<i32, i32> =
            parse_tuples_separated_by_semicolon("1078,7200;1085,7200; 264,3600 ;bad;309,");
        assert_eq!(m.get(&1078), Some(&7200));
        assert_eq!(m.get(&1085), Some(&7200));
        assert_eq!(m.get(&264), Some(&3600));
        assert_eq!(m.get(&309), None, "missing value is skipped, not defaulted");
        assert_eq!(m.len(), 3);
    }
}
