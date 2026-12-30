//! A stored character row, as loaded for the selection screen
//! (`CharSelectInfoPackage`) and cached by the `InLobby` session for slot →
//! object-id mapping.

/// A row of the `items` table. The owner is known from the context.
#[derive(Debug, Clone)]
pub struct ItemRow {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant_level: i32,
    /// `ItemLocation` name (`"INVENTORY"`, `"PAPERDOLL"`, …) as stored.
    pub loc: String,
    /// Paperdoll slot index when `loc == "PAPERDOLL"`; unused otherwise.
    pub loc_data: i32,
    pub custom_type1: i32,
    pub custom_type2: i32,
    pub mana_left: i32,
    pub time: i32,
    /// `item_augmentations.augAttributes`, 0 for an item without augmentation.
    pub augmentation_id: i32,
}

/// A friend from `character_friends`, with the data of the friend's character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendInfo {
    pub char_id: i32,
    pub name: String,
    pub level: i32,
    pub class_id: i32,
}

/// One row of the `characters` table, restored for character selection.
#[derive(Debug, Clone, Default)]
pub struct CharData {
    pub object_id: i32,
    pub name: String,
    pub account_name: String,
    pub level: i32,
    pub max_hp: i32,
    pub cur_hp: f64,
    pub max_mp: i32,
    pub cur_mp: f64,
    /// Only the current CP is stored. The maximum is calculated again when the character
    /// enters the world.
    pub cur_cp: f64,
    pub face: i32,
    pub hair_style: i32,
    pub hair_color: i32,
    pub sex: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub exp: i64,
    pub sp: i64,
    /// The XP that a resurrection can still give back.
    pub lost_exp_on_death: i64,
    pub karma: i32,
    pub pk_kills: i32,
    pub pvp_kills: i32,
    pub rec_have: i32,
    pub rec_left: i32,
    pub last_recom_date: i64,
    /// The total time in the game, up to the last save.
    pub online_seconds: i64,
    /// The characters recommended today, from `character_recommends`.
    pub recommended: Vec<i32>,
    pub clan_id: i32,
    /// The clan rights. The leader has all of them.
    pub clan_privs: i32,
    /// Until when the character cannot create a new clan.
    pub clan_create_expiry_time: i64,
    /// Until when the character cannot join a clan.
    pub clan_join_expiry_time: i64,
    /// The birthday of the character as `YYYY-MM-DD` (`/mybirthday`).
    pub create_date: String,
    /// The rank in the clan. 0 was never set and becomes 5 at login.
    pub power_grade: i32,
    /// The part of the clan, 0 for the main clan.
    pub pledge_type: i32,
    /// Above 0 for a member of the clan academy.
    pub lvl_joined_academy: i32,
    /// The two sides of an academy sponsorship.
    pub apprentice: i32,
    pub sponsor: i32,
    pub race: i32,
    pub class_id: i32,
    pub base_class_id: i32,
    pub delete_time: i64,
    pub last_access: i64,
    /// The PC cafe points.
    pub pccafe_points: i32,
    pub newbie: bool,
    pub in_seven_signs_dungeon: bool,
    /// Account-scoped `account_gsdata` "PRIME_POINTS" (NCoin balance). Loaded at
    /// selection alongside the character row; not a `characters` column.
    pub prime_points: i32,
    pub access_level: i32,
    pub noble: bool,
    /// The base class's progress. `level`, `exp` and `sp` above belong to the
    /// class being played, which may be a subclass.
    pub base_level: i32,
    pub base_exp: i64,
    pub base_sp: i64,
    /// `character_subclasses` rows for this character (class index 1..N).
    pub subclasses: Vec<crate::model::SubClass>,
    pub char_slot: i32,
    pub items: Vec<ItemRow>,
    /// `character_skills` rows of the active class: (skill_id, skill_level,
    /// skill_sub_level). The sub-level is the enchant step, 0 for a skill that is not
    /// enchanted.
    pub skills: Vec<(i32, i32, i32)>,
    /// Every class index's learned skills, so a subclass switch can restore the
    /// target slot's book instead of re-deriving it.
    pub skills_by_index: std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    pub hennas_by_index: std::collections::HashMap<i32, Vec<(i32, i32)>>,
    pub shortcuts_by_index: std::collections::HashMap<i32, Vec<crate::model::shortcut::Shortcut>>,
    /// `character_hennas` rows: (slot 1-3, dye/symbol id).
    pub hennas: Vec<(i32, i32)>,
    /// `character_recipebook` rows: recipe-list ids (dwarven/common split
    /// derived from `RecipeData` at `PlayerData::from_char`).
    pub recipe_book: Vec<i32>,
    /// The `character_variables` rows as name and value.
    pub variables: Vec<(String, String)>,
    /// The pets of this character, by the object id of their collar.
    pub pets: Vec<crate::db::PetRow>,
    /// The servitor that was out at logout.
    pub summons: Vec<crate::db::SummonRow>,
    /// `character_shortcuts` rows (class_index 0).
    pub shortcuts: Vec<crate::model::shortcut::Shortcut>,
    /// `character_macroses` rows, commands already decoded.
    pub macros: Vec<crate::model::shortcut::Macro>,
    /// `character_friends` joined with each friend's character row
    /// (`relation = 0`).
    pub friends: Vec<FriendInfo>,
    /// `character_quests` rows grouped by quest name. Only quests with a `<state>` row
    /// count.
    pub quests: std::collections::HashMap<String, crate::model::quest::QuestState>,
    /// Skills that were still on cooldown at logout. Expired ones are left out.
    pub skill_reuses: Vec<crate::db::SkillReuseRow>,
    /// Buffs that were active at logout. They are applied again with their remaining time
    /// when the character enters the world.
    pub skill_buffs: Vec<crate::db::SkillBuffRow>,
}
