//! The write payloads a `DbCommand` carries: a new character and its
//! starting rows, and the full player snapshot the autosave flushes.

use super::super::ItemRow;
use super::rows::{PetRow, SkillBuffRow, SkillReuseRow, SummonRow};

/// A starting item, already slot-resolved by the game thread (see
/// `game_loop::handle_character_create`) so the DB thread just persists rows.
#[derive(Debug, Clone)]
pub struct NewItem {
    pub item_id: i32,
    pub count: i64,
    /// `Some(paperdoll_index)` if equipped, `None` for a plain inventory item.
    pub paperdoll_index: Option<usize>,
}

/// A shortcut that a new character starts with. For an item, `id` is the item id. The DB
/// thread replaces it with the object id of the created item.
#[derive(Debug, Clone, Copy)]
pub struct NewShortcut {
    pub slot: i32,
    pub page: i32,
    pub kind: crate::model::shortcut::ShortcutType,
    pub id: i32,
    pub level: i32,
}

/// A validated character to insert (built by the game thread from the template).
#[derive(Debug, Clone)]
pub struct NewCharacter {
    pub account: String,
    pub name: String,
    pub race: i32,
    pub class_id: i32,
    pub sex: i32,
    pub face: i32,
    pub hair_style: i32,
    pub hair_color: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub max_hp: i32,
    pub max_mp: i32,
    /// Initial `(skill_id, skill_level)` from the class skill tree.
    pub skills: Vec<(i32, i32)>,
    /// Initial equipment + starting adena, pre-resolved by the game thread.
    pub items: Vec<NewItem>,
    /// The first shortcuts from `initialShortcuts.xml`.
    pub shortcuts: Vec<NewShortcut>,
    /// Macro presets referenced by MACRO shortcuts above.
    pub macros: Vec<crate::model::shortcut::Macro>,
    /// Quests that the character starts with: the tutorial, unless `DisableTutorial` is on.
    pub started_quests: Vec<&'static str>,
}

/// The columns of `characters` that are saved with a player. All other columns keep their
/// stored values.
#[derive(Debug, Clone)]
pub struct PlayerSnapshot {
    pub object_id: i32,
    /// The base class's level, like `exp` and `sp` below, even while a subclass
    /// is being played. The subclasses' progress is in [`Self::subclasses`].
    pub level: i32,
    pub max_hp: i32,
    pub cur_hp: f64,
    pub max_cp: i32,
    pub cur_cp: f64,
    pub max_mp: i32,
    pub cur_mp: f64,
    pub face: i32,
    pub hair_style: i32,
    pub hair_color: i32,
    pub sex: i32,
    pub heading: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub exp: i64,
    pub sp: i64,
    pub karma: i32,
    pub pvp_kills: i32,
    pub pk_kills: i32,
    pub rec_have: i32,
    pub rec_left: i32,
    pub last_recom_date: i64,
    pub online_seconds: i64,
    pub race: i32,
    pub class_id: i32,
    pub base_class_id: i32,
    pub pccafe_points: i32,
    /// The total experience before the last death, 0 if there is nothing to restore. It is
    /// saved so that a resurrection after a relog can still give back the lost experience.
    ///
    /// The player itself only holds the lost part (`Player::lost_exp_on_death`).
    pub exp_before_death: i64,
    /// The player is a noble.
    pub noble: bool,
    /// The player is in a necropolis or catacomb.
    pub in_seven_signs_dungeon: bool,
    /// Every subclass held, with the active one's current progress.
    pub subclasses: Vec<crate::model::SubClass>,
}

impl PlayerSnapshot {
    pub fn of(
        p: &crate::model::Player,
        pos: &crate::model::components::space::Position,
        vitals: &crate::model::components::stats::Vitals,
        pvitals: &crate::model::components::stats::PlayerVitals,
    ) -> Self {
        let (base_level, base_exp, base_sp) = if p.class_index == 0 {
            (p.level, p.exp, p.sp)
        } else {
            (p.base_level, p.base_exp, p.base_sp)
        };
        let mut subclasses = p.subclasses.clone();
        if let Some(active) = subclasses
            .iter_mut()
            .find(|slot| slot.class_index == p.class_index)
        {
            active.level = p.level;
            active.exp = p.exp;
            active.sp = p.sp;
        }
        Self {
            object_id: p.object_id,
            level: base_level,
            max_hp: vitals.max_hp,
            cur_hp: vitals.cur_hp,
            max_cp: pvitals.max_cp,
            cur_cp: pvitals.cur_cp,
            max_mp: vitals.max_mp,
            cur_mp: vitals.cur_mp,
            face: p.face,
            hair_style: p.hair_style,
            hair_color: p.hair_color,
            sex: p.is_female as i32,
            heading: pos.heading,
            x: pos.x,
            y: pos.y,
            z: pos.z,
            exp: base_exp,
            sp: base_sp,
            karma: p.karma,
            pvp_kills: p.pvp_kills,
            pk_kills: p.pk_kills,
            rec_have: p.rec_have,
            rec_left: p.rec_left,
            last_recom_date: p.last_recom_date,
            online_seconds: p.online_seconds(),
            race: p.race,
            class_id: p.class_id,
            base_class_id: p.base_class_id,
            pccafe_points: p.pccafe_points,
            // The column holds the total before the death, so the current experience is
            // added to the lost part.
            exp_before_death: if p.lost_exp_on_death > 0 {
                p.exp + p.lost_exp_on_death
            } else {
                0
            },
            noble: p.is_noble,
            in_seven_signs_dungeon: p.in_seven_signs_dungeon,
            subclasses,
        }
    }
}

/// Everything that is saved for an online player. It is written in one transaction from
/// time to time, at logout, at a class change and at shutdown.
///
/// Between these saves, equipping, looting and learning skills only change the memory. A
/// client therefore cannot flood the database with packets.
#[derive(Debug, Clone)]
pub struct PlayerSaveData {
    /// The `characters` row (level/exp/vitals/position/appearance).
    pub base: PlayerSnapshot,
    /// Every item the character owns. A row that is missing here is deleted from the
    /// database.
    pub items: Vec<ItemRow>,
    /// Whether the items are saved this time (`UpdateItemsOnCharStore`). An empty list
    /// could not say this, because it would delete all items.
    pub store_items: bool,
    /// The learned skills of the active class, as `(skill id, level, enchant level)`.
    pub skills: Vec<(i32, i32, i32)>,
    /// The learned skills of the classes that are not active.
    pub skills_by_index: std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    /// Inactive indices' worn hennas.
    pub hennas_by_index: std::collections::HashMap<i32, Vec<(i32, i32)>>,
    /// Inactive indices' shortcut bars.
    pub shortcuts_by_index: std::collections::HashMap<i32, Vec<crate::model::shortcut::Shortcut>>,
    /// Which class index [`Self::skills`] belongs to.
    pub class_index: i32,
    /// Worn henna dyes as `(slot 1-3, symbol_id)` (class_index 0).
    pub hennas: Vec<(i32, i32)>,
    /// The known recipes as `(recipe id, is dwarven)`.
    pub recipe_book: Vec<(i32, bool)>,
    /// Panel/hotbar shortcuts (`Shortcuts` component).
    pub shortcuts: Vec<crate::model::shortcut::Shortcut>,
    /// Macro definitions (`Macros` component).
    pub macros: Vec<crate::model::shortcut::Macro>,
    /// Quest states + vars (`Quests` component), keyed by quest name.
    pub quests: std::collections::HashMap<String, crate::model::quest::QuestState>,
    /// The running cooldowns. Empty if `StoreSkillCooltime` is off.
    pub skill_reuses: Vec<SkillReuseRow>,
    /// The active buffs. Empty if `StoreSkillCooltime` is off.
    pub skill_buffs: Vec<SkillBuffRow>,
    /// `character_variables` rows (`PlayerVariables` component) as `(var, val)`.
    pub variables: Vec<(String, String)>,
    /// Every pet of the character. Missing pets are not deleted, because the collar may
    /// have been traded to somebody else.
    pub pets: Vec<PetRow>,
    /// The servitor that is out. It belongs to its owner and cannot be traded, so the old
    /// rows are replaced.
    pub summons: Vec<SummonRow>,
}
