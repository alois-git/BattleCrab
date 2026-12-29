//! The maximum HP, MP and CP: the class and level, the equipment and the buffs.

use crate::data::GameData;
use crate::data::player_template::PlayerTemplate;

use super::components::stats::StatModifiers;
use super::inventory::Inventory;
use super::stats::Stat;

/// The remaining HP in percent, rounded down. At 30.9 % it returns 30, so an effect that
/// needs 30 % or less already works. Returns 0 if the maximum is 0.
pub(crate) fn hp_percent_of(cur_hp: f64, max_hp: i32) -> i32 {
    if max_hp <= 0 {
        return 0;
    }
    ((cur_hp * 100.0) / max_hp as f64) as i32
}

/// The sum of one stat over all equipped items.
fn equipped_stat_sum(inventory: &Inventory, data: &GameData, stat: Stat) -> f64 {
    inventory
        .equipped_items()
        .iter()
        .filter_map(|item| data.item_data.item_stats(item.item_id))
        .flat_map(|s| s.bonuses.iter())
        .filter(|(st, _)| *st == stat)
        .map(|(_, v)| *v)
        .sum()
}

/// `(base HP × CON bonus) × mul + add`, plus the HP of enchanted armor, and at least 1.
/// `inventory` is `None` for the preview at character creation.
pub fn calc_max_hp(
    data: &GameData,
    t: &PlayerTemplate,
    level: i32,
    inventory: Option<&Inventory>,
    mods: &StatModifiers,
) -> f64 {
    let base = t.base_hp_max(level) * data.stat_bonus.con_bonus(t.base_con);
    let mul = mods.mul.get(&Stat::MaxHp).copied().unwrap_or(1.0);
    let add = mods.add.get(&Stat::MaxHp).copied().unwrap_or(0.0);
    let enchant = inventory
        .map(|inv| enchanted_armour_hp(inv, data))
        .unwrap_or(0.0);
    (mul * base + add + enchant).max(1.0)
}

/// The HP that enchanted armor adds. Every armor piece and the shield count.
fn enchanted_armour_hp(inventory: &Inventory, data: &GameData) -> f64 {
    use crate::data::item_data::kinds::ItemKind;
    use crate::data::item_data::{
        SLOT_BACK, SLOT_CHEST, SLOT_FEET, SLOT_FULL_ARMOR, SLOT_GLOVES, SLOT_HEAD, SLOT_L_HAND,
        SLOT_LEGS, SLOT_UNDERWEAR,
    };
    inventory
        .equipped_items()
        .iter()
        .filter(|item| inventory.stat_enchant_level(item) > 0)
        .filter_map(|item| data.item_data.get(item.item_id).map(|t| (item, t)))
        .filter(|(_, t)| t.kind == ItemKind::Armor)
        .filter(|(_, t)| {
            matches!(
                t.body_part,
                SLOT_CHEST
                    | SLOT_FEET
                    | SLOT_GLOVES
                    | SLOT_HEAD
                    | SLOT_LEGS
                    | SLOT_BACK
                    | SLOT_FULL_ARMOR
                    | SLOT_UNDERWEAR
                    | SLOT_L_HAND
            )
        })
        .map(|(item, t)| {
            data.enchant_hp_bonus.bonus(
                t.crystal_type,
                inventory.stat_enchant_level(item),
                t.body_part,
            )
        })
        .sum()
}

/// `mul · (baseMpMax(level) · MEN bonus) + add`, plus the items' `maxMp`, floored
/// at 1. As on the official C4 server the items' part comes last, so neither MEN
/// nor a buff raises it: a robe with 665 MP gives exactly 665.
pub fn calc_max_mp(
    data: &GameData,
    t: &PlayerTemplate,
    level: i32,
    inventory: Option<&Inventory>,
    mods: &StatModifiers,
) -> f64 {
    let item = inventory
        .map(|inv| equipped_stat_sum(inv, data, Stat::MaxMp))
        .unwrap_or(0.0);
    let base = t.base_mp_max(level) * data.stat_bonus.men_bonus(t.base_men);
    let mul = mods.mul.get(&Stat::MaxMp).copied().unwrap_or(1.0);
    let add = mods.add.get(&Stat::MaxMp).copied().unwrap_or(0.0);
    (mul * base + add + item).max(1.0)
}

/// `(base CP × CON bonus) × mul + add`. Items do not add CP.
pub fn calc_max_cp(data: &GameData, t: &PlayerTemplate, level: i32, mods: &StatModifiers) -> f64 {
    let base = t.base_cp_max(level) * data.stat_bonus.con_bonus(t.base_con);
    let mul = mods.mul.get(&Stat::MaxCp).copied().unwrap_or(1.0);
    let add = mods.add.get(&Stat::MaxCp).copied().unwrap_or(0.0);
    (mul * base + add).max(1.0)
}
