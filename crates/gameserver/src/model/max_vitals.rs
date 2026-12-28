//! `calc_max_hp` / `_mp` / `_cp` — the class-template curve plus equipment and
//! modifiers, and the vitals helpers that read the result.

use crate::data::GameData;
use crate::data::player_template::PlayerTemplate;

use super::components::stats::StatModifiers;
use super::inventory::Inventory;
use super::stats::Stat;

/// Java `Creature.getCurrentHpPercent()` — `(int) ((currentHp * 100) / maxHp)`.
///
/// The integer truncation is Java's and is kept: at 30.9 % HP this answers 30,
/// so a `<hpPercent>30</hpPercent>` effect is already up. A max of 0 answers 0
/// rather than dividing by zero, which keeps a not-yet-initialised creature on
/// the "hurt" side — the same side Java's `0/0 = NaN` comparison would fail to.
pub(crate) fn hp_percent_of(cur_hp: f64, max_hp: i32) -> i32 {
    if max_hp <= 0 {
        return 0;
    }
    ((cur_hp * 100.0) / max_hp as f64) as i32
}

/// Sum of one `<stat>` across every equipped piece — the flat additive item
/// term the `MaxHp`/`MaxMp` finalizers apply *after* the CON/MEN multiply
/// (Java's `for (Item item : inv.getPaperdollItems()) maxHp += getStats(...)`).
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

/// CT_0 `MaxHpFinalizer`: `mul·(baseHpMax(level)·CON bonus) + add`, plus
/// the enchanted-armour HP bonus *after* the modifiers, floored at 1 — no
/// `MaxHP` cap and no item `maxHp` add (CT_0's finalizer reads neither).
/// `inventory = None` for the pre-equip char-creation preview.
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

/// CT_0 `MaxHpFinalizer`'s enchant loop: every enchanted armour piece worn on
/// CHEST, FEET, GLOVES, HEAD, LEGS, BACK, FULL_ARMOR, UNDERWEAR or L_HAND
/// (a shield) adds its `EnchantItemHPBonusData` value.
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
            data.enchant_hp_bonus
                .bonus(t.crystal_type, inventory.stat_enchant_level(item), t.body_part)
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

/// `MaxCpFinalizer`: `mul·(baseCpMax(level)·CON bonus) + add`. No item bonus —
/// no item in this dist carries `maxCp`, and Java's `MaxCpFinalizer` has no
/// paperdoll loop.
pub fn calc_max_cp(data: &GameData, t: &PlayerTemplate, level: i32, mods: &StatModifiers) -> f64 {
    let base = t.base_cp_max(level) * data.stat_bonus.con_bonus(t.base_con);
    let mul = mods.mul.get(&Stat::MaxCp).copied().unwrap_or(1.0);
    let add = mods.add.get(&Stat::MaxCp).copied().unwrap_or(0.0);
    (mul * base + add).max(1.0)
}
