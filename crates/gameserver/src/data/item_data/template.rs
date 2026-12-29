//! One item of the item files, with its stats, its trade and drop flags and the items that
//! it can contain.

use super::SLOT_NONE;
use super::kinds::{ActionType, CrystalType, EtcItemType, ItemHandler, ItemKind};
use crate::data::item_cond::ItemCondition;
use crate::model::stats::Stat;

/// One possible content of a package. `chance` is multiplied by 1000 and compared with
/// `World::roll(100_000)`.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct CapsuledItem {
    pub item_id: i32,
    pub min: i64,
    pub max: i64,
    pub chance: i32,
}

/// The stats that an equipped item gives. They are used in two ways (see
/// `Player::recalculate_stats`):
///
/// - A weapon's `pAtk`, `mAtk`, `pAtkSpd`, `critRate` and `mCritRate` replace the
///   character's own base value.
/// - `pDef`, `mDef`, `accCombat`, `rEvas`, `maxHp`, `maxMp` and the like are added up over
///   all worn items.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ItemStats {
    /// The stats that the item gives, in the order of the file. Kinds that the server does
    /// not use are left out.
    pub bonuses: Vec<(Stat, f64)>,
    /// The range of the weapon. It replaces the character's own.
    pub atk_range: Option<i32>,
    /// How much the damage of the weapon varies. It replaces the character's own value.
    pub random_damage: Option<i32>,
    /// `sDef`: what the shield adds to the P. Def. when it blocks.
    pub shield_def: Option<i32>,
    /// `rShld`: the shield's block rate in percent, before the DEX bonus.
    pub shield_rate: Option<i32>,
}

/// What an item does besides simply giving its `item_skills` to its wearer. Each is
/// `(skill_id, skill_level)`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WornItemSkills {
    /// Given to the wearer once the item is enchanted to +4 or more.
    pub on_enchant_4: Option<(i32, i32)>,
    /// Cast on the target of each critical hit.
    pub on_critical: Option<(i32, i32)>,
    pub on_magic: Option<MagicProcSkill>,
    /// `<set name="equip_reuse_delay">`: an active skill of the item starts with
    /// this much reuse when the item is put on.
    pub equip_reuse_delay_seconds: i32,
}

/// Cast on the target of a spell, with `chance_percent` rolled once per cast.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MagicProcSkill {
    pub skill_id: i32,
    pub skill_level: i32,
    pub chance_percent: f64,
}

/// What a player may do with the item. Everything is allowed unless the file says
/// otherwise, and `Default` does the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TradeFlags {
    /// Can be dropped by the player or on death.
    pub dropable: bool,
    /// Whether the item can be given to another player, by trade, private store or mail.
    pub tradable: bool,
    pub destroyable: bool,
    /// Whether the item can be put into a warehouse. Quest items never can. A private
    /// warehouse also takes items that cannot be traded, but a clan warehouse does not.
    pub depositable: bool,
}

impl Default for TradeFlags {
    fn default() -> Self {
        Self {
            dropable: true,
            tradable: true,
            destroyable: true,
            depositable: true,
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ItemTemplate {
    pub item_id: i32,
    pub name: String,
    pub kind: ItemKind,
    /// The grade of the item. If it is too high for the player, there is a penalty
    /// (`refresh_expertise_penalty`).
    pub crystal_type: CrystalType,
    /// How many crystals the item breaks into. 0 if it cannot be crystallized.
    pub crystal_count: i32,
    /// The reach and angle of the weapon's swing (`damage_range`). A pole reaches 66 and a
    /// sword 40, both with 120 degrees. Without the tag the angle is 0, and the weapon only
    /// hits its target.
    pub attack_radius: i32,
    pub attack_angle: i32,
    /// The MP that a bow uses for each shot.
    pub mp_consume: i32,
    /// With this chance in percent a shot only costs `reduced_mp_consume`.
    pub reduced_mp_consume: i32,
    pub reduced_mp_consume_chance: i32,
    /// The base time in ms until a bow can shoot again: `reuseDelay * 333 / pAtkSpd`.
    pub reuse_delay: i32,
    pub body_part: i32,
    pub weight: i32,
    pub is_stackable: bool,
    /// Ammunition that is never used up. No item has this at the moment.
    pub is_infinite: bool,
    pub type1: i32,
    pub type2: i32,
    pub is_quest_item: bool,
    /// Whether a merchant buys the item. The default in the files is true, but the derived
    /// `Default` gives false.
    pub is_sellable: bool,
    /// Whether the item can be sent to another character of the account
    /// (`RequestPackageSend`). The default is false.
    pub is_freightable: bool,
    /// See [`TradeFlags`].
    pub trade_flags: TradeFlags,
    /// How many minutes the item lasts, or -1 for ever. No item has this at the moment.
    /// Such items are not dropped on death, but they do not expire.
    pub time: i32,
    /// How many minutes a shadow item can be worn, or -1 for a normal item. See
    /// [`crate::game_loop::items::item_mana`].
    pub duration: i32,
    /// The reference price. A shop pays half of it. 0 if the file has none.
    pub price: i64,
    /// `<set name="handler">`, resolved to a typed dispatch target.
    pub handler: ItemHandler,
    /// `<capsuled_items>` children, in document order (`ExtractableItems`
    /// rolls each entry independently against its `chance`).
    pub capsuled_items: Vec<CapsuledItem>,
    /// The fewest different items that the package gives. If it is above 0, the list is
    /// rolled again until enough were found.
    pub extractable_count_min: i32,
    /// The opening stops after this many different items. 0 means no limit.
    pub extractable_count_max: i32,
    /// The item's skills as `(skill_id, skill_level)`, in the order of the file.
    pub item_skills: Vec<(i32, i32)>,
    /// `<set name="etcitem_type">`, narrowed to enchant classification.
    pub etc_item_type: EtcItemType,
    /// Whether the item can be enchanted.
    pub enchant_enabled: bool,
    /// Whether the weapon is for mages. Their enchant chances differ.
    pub is_magic_weapon: bool,
    /// With either one, the item's skills work at once instead of being cast.
    /// `immediate_effect` also helps to decide whether the item is used up.
    pub immediate_effect: bool,
    pub ex_immediate_effect: bool,
    /// What a click on the item does. Only the values that matter for using it up are kept,
    /// see [`ActionType`].
    pub default_action: ActionType,
    /// The conditions for using the item. All must be true, and each has its own message.
    /// See [`crate::data::item_cond`].
    pub pre_conditions: Vec<ItemCondition>,
    /// Whether the item is forbidden in Olympiad matches.
    pub is_oly_restricted: bool,
    /// Whether the item is forbidden during an event.
    pub is_event_restricted: bool,
    /// Whether a pet can use the item.
    pub for_npc: bool,
    /// The weapon that a skill changes this one into, or 0.
    pub change_weapon_id: i32,
}

#[cfg(test)]
impl ItemTemplate {
    /// For tests: an item with the defaults of the files. The derived `Default` differs:
    ///
    /// | field | derived `Default` | here |
    /// |---|---|---|
    /// | `time` / `duration` | `0` | `-1` (permanent) |
    /// | `attack_radius` | `0` | `40` (single-target melee reach) |
    /// | `is_sellable` | `false` | `true` |
    pub(crate) fn for_test() -> Self {
        Self {
            time: -1,
            duration: -1,
            attack_radius: 40,
            is_sellable: true,
            ..Default::default()
        }
    }
}

impl ItemTemplate {
    pub fn is_equipable(&self) -> bool {
        self.kind != ItemKind::Etc && self.body_part != SLOT_NONE
    }

    /// The crystals that the item gives at this enchant level. Each level adds the grade's
    /// bonus, and more above +3. For one-piece armor this starts one level later, as in C4.
    pub fn crystal_count_at(&self, enchant_level: i32) -> i32 {
        let bonus = match self.type2 {
            super::TYPE2_SHIELD_ARMOR | super::TYPE2_ACCESSORY => {
                self.crystal_type.crystal_enchant_bonus_armor()
            }
            super::TYPE2_WEAPON => self.crystal_type.crystal_enchant_bonus_weapon(),
            _ => return self.crystal_count,
        };
        let steps = match (enchant_level, self.type2) {
            (..=0, _) => 0,
            (1..=3, _) => enchant_level,
            (_, super::TYPE2_WEAPON) => 2 * enchant_level - 3,
            _ if self.body_part == super::SLOT_FULL_ARMOR => 3 * enchant_level - 8,
            _ => 3 * enchant_level - 6,
        };
        self.crystal_count + bonus * steps
    }

    pub fn is_crystallizable(&self) -> bool {
        self.crystal_type != CrystalType::None && self.crystal_count > 0
    }

    /// Whether the item can be enchanted. The caller also checks the setting
    /// `EnchantBlackList`.
    pub fn is_enchantable(&self) -> bool {
        self.enchant_enabled
    }

    /// Whether the item can be dropped, by the player or on death.
    pub fn is_dropable(&self) -> bool {
        self.trade_flags.dropable
    }

    /// Whether the item can be given to another player, by trade, private store or mail.
    pub fn is_tradable(&self) -> bool {
        self.trade_flags.tradable
    }

    /// Whether the player can destroy the item.
    pub fn is_destroyable(&self) -> bool {
        self.trade_flags.destroyable
    }

    /// Whether the item can go into a warehouse. The clan warehouse and the freight only
    /// take items that can be traded. The caller checks that it is not equipped.
    pub fn is_depositable(&self, private_warehouse: bool) -> bool {
        self.trade_flags.depositable && (private_warehouse || self.is_tradable())
    }

    /// Whether the item only lasts for some time. Such items are not dropped on death.
    pub fn is_time_limited(&self) -> bool {
        self.time > 0
    }

    /// What a merchant pays for one item: half of its reference price. For a stack,
    /// multiply this by the count, because the halving must come first.
    pub fn sell_price(&self) -> i64 {
        self.price / 2
    }
}
