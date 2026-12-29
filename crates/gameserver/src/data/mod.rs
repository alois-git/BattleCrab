//! The game's fixed data, read from the XML files in `dist/game/data`.

pub mod admin_data;
pub mod armor_set_data;
pub mod augmentation_data;
pub mod boat_data;
pub mod buy_list_data;
pub mod castle_garrisons;
pub mod castle_zone_data;
pub mod category_data;
pub mod clan_hall_data;
pub mod clan_hall_deco_data;
pub mod class_list_data;
pub mod class_master_data;
pub mod cubic_data;
pub mod cursed_weapon_data;
pub mod dimensional_rift_data;
/// The real game data, loaded once per process, for the tests.
#[cfg(test)]
pub(crate) mod dist;
pub mod door_data;
pub mod enchant_data;
pub mod enchant_hp_bonus;
pub mod enchant_skill_tree_data;
pub mod experience;
pub mod four_sepulchers_data;
pub mod henna_data;
pub mod htm_cache;
pub mod initial_equipment;
pub mod initial_shortcut;
pub mod instance_data;
pub mod interlude_fishing_data;
pub mod item_cond;
pub mod item_data;
pub mod karma_data;
pub mod manor_data;
pub mod map_region;
pub mod mercenary_tickets;
pub mod merchant_price_config;
pub mod multisell_data;
pub mod npc_ai_skills;
pub mod npc_data;
pub mod option_data;
pub mod pet_data;
pub mod pet_skill_data;
pub mod player_template;
pub mod pledge_skill_tree;
pub mod recipe_data;

pub mod route_data;
pub mod sell_buff_data;
pub mod siege_data;
pub mod skill_data;
pub mod skill_expr;
pub mod skill_learn_data;
pub mod skill_tree;
/// A saved copy of the loaded data, for the tests only. The server always reads the files.
#[cfg(test)]
pub(crate) mod snapshot;
pub mod soul_crystal_data;
pub mod spawn_data;
pub mod stat_bonus;
pub mod static_object_data;
pub mod teleporter_data;
pub mod xml;
pub mod xp_lost;
pub mod zone_data;

pub use admin_data::AdminData;
pub use buy_list_data::BuyListData;
pub use category_data::CategoryData;
pub use cubic_data::CubicData;
pub use cursed_weapon_data::CursedWeaponData;
pub use dimensional_rift_data::DimensionalRiftData;
pub use door_data::DoorData;
pub use enchant_data::EnchantData;
pub use enchant_hp_bonus::EnchantHpBonusData;
pub use experience::ExperienceData;
pub use four_sepulchers_data::FourSepulchersData;
pub use henna_data::HennaData;
pub use initial_equipment::InitialEquipmentData;
pub use initial_shortcut::InitialShortcutData;
pub use item_data::ItemData;
pub use karma_data::KarmaData;
pub use map_region::MapRegionData;
pub use multisell_data::MultisellData;
pub use npc_ai_skills::{AiSkillScope, NpcAiSkillIndex, NpcAiSkills};
pub use npc_data::NpcData;
pub use option_data::OptionData;
pub use pet_skill_data::PetSkillData;
pub use player_template::PlayerTemplateData;
pub use pledge_skill_tree::PledgeSkillTreeData;
pub use recipe_data::RecipeData;
pub use route_data::RouteData;
pub use skill_data::SkillData;
pub use skill_tree::SkillTreeData;
pub use soul_crystal_data::SoulCrystalData;
pub use spawn_data::SpawnData;
pub use stat_bonus::StatBonus;
pub use static_object_data::StaticObjectData;
pub use teleporter_data::TeleporterData;
pub use xp_lost::PlayerXpPercentLostData;
pub use zone_data::ZoneData;

/// The data folder in this repository, for tests that load the real files. It does not
/// depend on the working directory.
///
/// `game_loop::bench_api::DIST_ROOT` uses it without `cfg(test)`, so the `bench-api`
/// feature must stay in the condition, or the benchmarks do not compile.
#[cfg(any(test, feature = "bench-api"))]
pub(crate) const DIST_GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game/");

/// The upper limits of the stats and the bonus to the run speed, from `Player.ini`
/// (`MaxPAtk`, `MaxEvasion`, `RunSpeedBoost`, …). `main.rs` sets the configured values at
/// boot, and tests use the defaults.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct CombatCaps {
    pub run_spd_boost: f64,
    pub max_p_atk: f64,
    pub max_m_atk: f64,
    pub max_p_crit_rate: f64,
    pub max_m_crit_rate: f64,
    pub max_p_atk_speed: f64,
    pub max_m_atk_speed: f64,
    pub max_evasion: f64,
    pub max_run_speed: f64,
    /// `MaxRunSpeedSummon`: the limit for pets and servitors. Other NPCs have none.
    pub max_run_speed_summon: f64,
    /// `MaxBuffAmount` (20), see [`crate::config::character::CharacterConfig::max_buff_count`].
    pub max_buff_count: i32,
}

impl Default for CombatCaps {
    fn default() -> Self {
        Self {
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
            max_buff_count: 20,
        }
    }
}

/// The `GM…` settings of `General.ini` that apply when a GM enters the world. `main.rs`
/// sets the configured values at boot, and tests use the defaults.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct GmSettings {
    pub hero_aura: bool,
    pub startup_builder_hide: bool,
    pub startup_invulnerable: bool,
    pub startup_invisible: bool,
    pub startup_silence: bool,
    pub startup_auto_list: bool,
    pub startup_diet_mode: bool,
    /// Give a GM extra skills when entering the world. They are not saved.
    pub give_special_skills: bool,
    pub give_special_aura_skills: bool,
}

/// The `SkillCheck…` settings of `General.ini`. They are part of [`GameData`] because
/// `Player::from_char` needs them and does not see the `World`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct SkillCheckSettings {
    pub enable: bool,
    /// Whether skills that fail the check are removed. Otherwise they are only reported.
    pub remove: bool,
    /// `SkillCheckGM`: also check the skills of a GM.
    pub gm: bool,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct GameData {
    pub experience: ExperienceData,
    pub player_templates: PlayerTemplateData,
    pub skill_trees: SkillTreeData,
    /// The skills that a player can sell as buffs.
    pub sell_buff_data: sell_buff_data::SellBuffData,
    pub pledge_skill_trees: PledgeSkillTreeData,
    pub stat_bonus: StatBonus,
    /// The skill levels of servitors, for `RequestActionUse`.
    pub pet_skill_data: PetSkillData,
    pub item_data: ItemData,
    pub initial_equipment: InitialEquipmentData,
    pub initial_shortcuts: InitialShortcutData,
    pub skill_data: SkillData,
    pub npc_data: NpcData,
    pub cubic_data: CubicData,
    /// See [`interlude_fishing_data`].
    pub interlude_fishing: interlude_fishing_data::InterludeFishingData,
    pub soul_crystal_data: SoulCrystalData,
    pub four_sepulchers: FourSepulchersData,
    /// The Dimensional Rift's monsters, see [`dimensional_rift_data`].
    pub dimensional_rift: DimensionalRiftData,
    pub pet_data: pet_data::PetData,
    pub npc_ai_skills: NpcAiSkillIndex,
    pub spawn_data: SpawnData,
    /// Decides how fast karma goes down.
    pub karma: KarmaData,
    /// The HP that enchanted armour gives.
    pub enchant_hp_bonus: EnchantHpBonusData,
    pub xp_lost: PlayerXpPercentLostData,
    pub map_region: MapRegionData,
    pub zone_data: ZoneData,
    pub door_data: DoorData,
    pub static_object_data: StaticObjectData,
    pub buy_lists: BuyListData,
    /// Multisell exchange lists (`data/multisell/*`, incl. the custom CB shop
    /// lists), see [`MultisellData`].
    pub multisells: MultisellData,

    /// See [`instance_data`].
    pub instance_templates: instance_data::InstanceData,
    /// The buffs that the community board offers.
    pub hennas: HennaData,
    pub manor: manor_data::ManorData,
    pub recipes: RecipeData,
    /// The routes that NPCs walk.
    pub routes: RouteData,
    pub categories: CategoryData,
    pub class_list: class_list_data::ClassListData,
    /// The class master's switches and payment options (`config/ClassMaster.xml`).
    pub class_master: class_master_data::ClassMasterData,
    pub cursed_weapons: CursedWeaponData,
    /// Life and flame towers per castle, from `Siege.ini`.
    pub siege_towers: std::collections::HashMap<i32, Vec<crate::model::siege::SiegeSpawn>>,
    pub flame_towers: std::collections::HashMap<i32, Vec<siege_data::FlameTower>>,
    pub siege_schedule: siege_data::SiegeSchedule,
    /// Where the defenders of each castle come back to life while the control towers stand,
    /// from `castle_hall.xml`.
    pub castle_restart_points:
        std::collections::HashMap<i32, castle_zone_data::CastleRespawnPoints>,
    pub hall_restart_points: std::collections::HashMap<i32, castle_zone_data::CastleRespawnPoints>,
    /// The clan halls by id. Their owners are added to `World::clan_halls` at boot.
    pub clan_halls: std::collections::HashMap<i32, crate::model::clan_hall::ClanHall>,
    pub mercenary_tickets: mercenary_tickets::MercenaryTickets,
    /// Per castle.
    pub garrisons: std::collections::HashMap<i32, castle_garrisons::Garrison>,
    /// What the clan hall functions cost (`data/ClanHallDeco.xml`).
    pub clan_hall_deco: clan_hall_deco_data::ClanHallDecoData,
    pub merchant_prices: merchant_price_config::MerchantPriceTable,
    /// See [`TeleporterData`].
    pub teleporters: TeleporterData,
    pub armor_sets: armor_set_data::ArmorSetData,
    /// Enchant chance engine (rate groups + branded scrolls), see [`EnchantData`].
    pub enchant: EnchantData,
    /// See [`enchant_skill_tree_data`].
    pub enchant_skill_tree: enchant_skill_tree_data::EnchantSkillTreeData,
    /// The classes that each trainer teaches.
    pub skill_learn: skill_learn_data::SkillLearnData,
    /// See [`augmentation_data`].
    pub augmentation: augmentation_data::AugmentationData,
    /// See [`boat_data`].
    pub boats: boat_data::BoatData,
    /// Augment option bonuses (`data/stats/augmentation/options`).
    pub options: OptionData,
    /// See [`AdminData`].
    pub admin: AdminData,
    pub combat_caps: CombatCaps,
    pub gm: GmSettings,
    pub skill_check: SkillCheckSettings,
    /// `DefaultAccessLevel` of `General.ini`. It is here because `Player::from_char` needs
    /// it and does not see the `World`.
    pub default_access_level: i32,
    /// The path in front of `data/`, or `""` when the server runs in `dist/game`.
    pub root: String,
}

/// The settings that the loaders need. `Default` has the values of the shipped files, which
/// the tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataOptions {
    /// `MaxEquipableItemGrade`: shops and multisells leave out items of a higher grade.
    pub max_equipable_item_grade: item_data::kinds::CrystalType,
    /// The setting + 1. Levels above it are not loaded.
    pub maximum_player_level: i32,
    /// `CorrectPrices`: shops never sell below the price at which players sell the item
    /// back.
    pub correct_prices: bool,
    /// The `Custom…Load` settings: whether each loader also reads its `custom/` folder.
    pub custom_npc_data: bool,
    pub custom_skills_load: bool,
    pub custom_items_load: bool,
    pub custom_multisell_load: bool,
    pub custom_buylist_load: bool,
}

impl Default for DataOptions {
    fn default() -> Self {
        Self {
            max_equipable_item_grade: item_data::kinds::CrystalType::S,
            maximum_player_level: experience::DIST_PLAYER_MAXIMUM_LEVEL,
            correct_prices: true,
            // The values of the shipped settings. The TvT event needs the custom NPCs.
            custom_npc_data: true,
            custom_skills_load: true,
            custom_items_load: true,
            custom_multisell_load: true,
            custom_buylist_load: true,
        }
    }
}

impl GameData {
    /// Whether the skill comes from what a character wears (an item or an armour
    /// set). Such skills are in the skill book only while the gear is worn and are
    /// never saved. No skill tree teaches one of them.
    pub fn is_skill_from_gear(&self, skill_id: i32) -> bool {
        self.armor_sets.is_armor_set_skill(skill_id)
            || (self.item_data.is_worn_item_skill(skill_id)
                && !self.is_cursed_weapon_skill(skill_id))
    }

    /// The skill of Zariche or Akamanah. The item lists it too, but its level
    /// follows the number of kills, so the cursed weapon code gives it.
    pub fn is_cursed_weapon_skill(&self, skill_id: i32) -> bool {
        self.cursed_weapons
            .weapons
            .iter()
            .any(|w| w.skill_id == skill_id)
    }

    /// Loads everything with the default settings, for the tests. The server uses
    /// [`Self::load_from_with`].
    pub fn load_from(file_path: &str) -> Self {
        Self::load_from_with(file_path, DataOptions::default())
    }

    pub fn load_from_with(file_path: &str, opts: DataOptions) -> Self {
        let DataOptions {
            max_equipable_item_grade,
            maximum_player_level,
            correct_prices,
            custom_npc_data,
            custom_skills_load,
            custom_items_load,
            custom_multisell_load,
            custom_buylist_load,
        } = opts;
        // Buy lists read item reference prices (`CorrectPrices`), so items
        // load first.
        let item_data = ItemData::load_from_with(file_path, custom_items_load);
        let buy_lists = BuyListData::load_from(
            file_path,
            &item_data,
            max_equipable_item_grade,
            custom_buylist_load,
            correct_prices,
        );
        let multisells =
            MultisellData::load_from(file_path, &item_data, custom_multisell_load, correct_prices);
        let instance_templates = instance_data::InstanceData::load_from(file_path);
        // The skills are sorted by how the monster AI uses them, so this needs both the
        // skills and the NPCs.
        let skill_data = SkillData::load_from_with(file_path, custom_skills_load);
        let npc_data = NpcData::load_from_with(file_path, custom_npc_data);
        let cubic_data = CubicData::load_from(file_path);
        let soul_crystal_data = SoulCrystalData::load_from(file_path);
        let four_sepulchers = FourSepulchersData::load_from(file_path);
        let dimensional_rift = DimensionalRiftData::load_from(file_path);
        let npc_ai_skills = NpcAiSkillIndex::build(&npc_data, &skill_data);
        let mut data = Self {
            root: file_path.to_string(),
            experience: ExperienceData::load_from_with(file_path, maximum_player_level),
            player_templates: PlayerTemplateData::load_from(file_path),
            skill_trees: SkillTreeData::load_from(file_path),
            sell_buff_data: sell_buff_data::SellBuffData::load_from(file_path),
            pledge_skill_trees: PledgeSkillTreeData::load_from(file_path),
            stat_bonus: StatBonus::load_from(file_path),
            pet_skill_data: PetSkillData::load_from(file_path),
            item_data,
            initial_equipment: InitialEquipmentData::load_from(file_path),
            initial_shortcuts: InitialShortcutData::load_from(file_path),
            skill_data,
            npc_data,
            cubic_data,
            interlude_fishing: interlude_fishing_data::InterludeFishingData::load_from(file_path),
            soul_crystal_data,
            four_sepulchers,
            dimensional_rift,
            pet_data: pet_data::PetData::load_from(file_path),
            npc_ai_skills,
            spawn_data: SpawnData::load_from(file_path),
            karma: KarmaData::load_from(file_path),
            enchant_hp_bonus: EnchantHpBonusData::load_from(file_path),
            xp_lost: PlayerXpPercentLostData::load_from(file_path),
            map_region: MapRegionData::load_from(file_path),
            zone_data: ZoneData::load_from(file_path),
            door_data: DoorData::load_from(file_path),
            static_object_data: StaticObjectData::load_from(file_path),
            buy_lists,
            multisells,
            instance_templates,
            hennas: HennaData::load_from(file_path),
            manor: manor_data::ManorData::load_from(file_path),
            recipes: RecipeData::load_from(file_path),
            routes: RouteData::load_from(file_path),
            categories: CategoryData::load_from(file_path),
            class_list: class_list_data::ClassListData::load_from(file_path),
            class_master: class_master_data::ClassMasterData::load_from(file_path),
            cursed_weapons: CursedWeaponData::load_from(file_path),
            siege_towers: siege_data::load_siege_towers(file_path),
            flame_towers: siege_data::load_flame_towers(file_path),
            siege_schedule: siege_data::load_siege_schedule(file_path),
            castle_restart_points: castle_zone_data::load_castle_restart_points(file_path),
            hall_restart_points: castle_zone_data::load_hall_restart_points(file_path),
            clan_halls: clan_hall_data::load_clan_halls(file_path),
            mercenary_tickets: mercenary_tickets::MercenaryTickets::load_from(file_path),
            garrisons: castle_garrisons::load_garrisons(file_path),
            clan_hall_deco: clan_hall_deco_data::ClanHallDecoData::load_from(file_path),
            merchant_prices: merchant_price_config::MerchantPriceTable::load_from(file_path),
            teleporters: TeleporterData::load_from(file_path),
            armor_sets: armor_set_data::ArmorSetData::load_from(file_path),
            enchant: EnchantData::load_from(file_path),
            enchant_skill_tree: enchant_skill_tree_data::EnchantSkillTreeData::load_from(file_path),
            skill_learn: skill_learn_data::SkillLearnData::load_from(file_path),
            augmentation: augmentation_data::AugmentationData::load_from(file_path),
            boats: boat_data::BoatData::load_from(file_path),
            options: OptionData::load_from(file_path),
            admin: AdminData::load_from(file_path),
            // `main.rs` sets the configured values at boot.
            combat_caps: CombatCaps::default(),
            // `main.rs` sets the configured values at boot.
            gm: GmSettings::default(),
            skill_check: SkillCheckSettings::default(),
            default_access_level: 0,
        };
        // Report unknown parts of the skill files only now. The skill trees are needed to
        // tell whether a player can learn the skill.
        skill_data::parse::log_gaps(
            data.skill_data.gaps(),
            &data.skill_trees.all_learnable_skill_ids(),
        );
        // The NPCs of a clan hall are found by where they stand, so this needs the NPCs and
        // their spawns.
        clan_hall_data::attach_agents(
            &mut data.clan_halls,
            file_path,
            &data.npc_data,
            &data.spawn_data,
        );
        data
    }
    pub fn load() -> Self {
        Self::load_from("")
    }

    /// Empty data bundle for tests that don't exercise the loaders.
    #[doc(hidden)]
    #[cfg(test)]
    pub fn for_test() -> Self {
        Self {
            root: String::new(),
            experience: ExperienceData::empty(),
            player_templates: PlayerTemplateData::empty(),
            skill_trees: SkillTreeData::empty(),
            sell_buff_data: sell_buff_data::SellBuffData::default(),
            pledge_skill_trees: PledgeSkillTreeData::empty(),
            stat_bonus: StatBonus::empty(),
            pet_skill_data: PetSkillData::empty(),
            item_data: ItemData::empty(),
            initial_equipment: InitialEquipmentData::empty(),
            initial_shortcuts: InitialShortcutData::empty(),
            skill_data: SkillData::empty(),
            npc_data: NpcData::empty(),
            cubic_data: CubicData::empty(),
            interlude_fishing: interlude_fishing_data::InterludeFishingData::empty(),
            soul_crystal_data: SoulCrystalData::empty(),
            four_sepulchers: FourSepulchersData::empty(),
            dimensional_rift: DimensionalRiftData::empty(),
            pet_data: Default::default(),
            npc_ai_skills: NpcAiSkillIndex::default(),
            spawn_data: SpawnData::empty(),
            karma: KarmaData::empty(),
            enchant_hp_bonus: EnchantHpBonusData::empty(),
            xp_lost: PlayerXpPercentLostData::empty(),
            map_region: MapRegionData::empty(),
            zone_data: ZoneData::empty(),
            door_data: DoorData::empty(),
            static_object_data: StaticObjectData::empty(),
            buy_lists: BuyListData::empty(),
            multisells: MultisellData::empty(),
            instance_templates: instance_data::InstanceData::empty(),
            hennas: HennaData::empty(),
            manor: manor_data::ManorData::empty(),
            recipes: RecipeData::empty(),
            routes: RouteData::default(),
            categories: CategoryData::empty(),
            class_list: class_list_data::ClassListData::empty(),
            class_master: class_master_data::ClassMasterData::default(),
            cursed_weapons: CursedWeaponData::empty(),
            siege_towers: std::collections::HashMap::new(),
            flame_towers: std::collections::HashMap::new(),
            siege_schedule: Default::default(),
            castle_restart_points: std::collections::HashMap::new(),
            hall_restart_points: std::collections::HashMap::new(),
            clan_halls: std::collections::HashMap::new(),
            mercenary_tickets: Default::default(),
            garrisons: Default::default(),
            clan_hall_deco: clan_hall_deco_data::ClanHallDecoData::default(),
            merchant_prices: Default::default(),
            teleporters: TeleporterData::empty(),
            armor_sets: armor_set_data::ArmorSetData::empty(),
            enchant: EnchantData::empty(),
            enchant_skill_tree: enchant_skill_tree_data::EnchantSkillTreeData::empty(),
            skill_learn: skill_learn_data::SkillLearnData::empty(),
            augmentation: augmentation_data::AugmentationData::empty(),
            boats: boat_data::BoatData::empty(),
            options: OptionData::empty(),
            admin: AdminData::empty(),
            combat_caps: CombatCaps::default(),
            gm: GmSettings::default(),
            skill_check: SkillCheckSettings::default(),
            default_access_level: 0,
        }
    }
}
