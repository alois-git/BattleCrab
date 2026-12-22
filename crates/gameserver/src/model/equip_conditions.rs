//! The `<condition>` gates on a passive skill's stat modifiers — Java's
//! `ConditionUsingItemType` / `ConditionUsingSlotType` armour and weapon
//! checks, applied when composing a creature's modifier set.

use crate::data::GameData;

use super::components::skills::{SkillBook, SkillEnchants};
use super::inventory::Inventory;
use super::skill::active_buff::ActiveBuff;
use super::skill::effects::StatModifierEffect;

/// Port of CT_0 Interlude's `ConditionUsingItemType.testImpl` for a player
/// and an `<armorType>` mask.
///
/// When the mask names a body-armour kind (MAGIC/LIGHT/HEAVY — Java's
/// `_armor`), the chest/legs pair decides: nothing worn → NONE; a chest alone
/// → its own kind if it is a full-body piece, else NONE; a matching pair → that
/// kind; a mismatched pair → NONE. Legs without a chest, and a mask with no
/// body-armour kind (e.g. `SHIELD`, or `NONE` alone), fall through to
/// `(_mask & inv.getWearedMask()) != 0` — any equipped armour or accessory
/// whose kind is in the mask (an accessory's kind is NONE).
pub(crate) fn armor_condition_passes(
    mask: u8,
    inventory: &Inventory,
    items: &crate::data::item_data::ItemData,
) -> bool {
    use crate::data::item_data::kinds::ArmorType;
    use crate::data::item_data::{SLOT_FULL_ARMOR, TYPE2_ACCESSORY, TYPE2_SHIELD_ARMOR};
    use crate::model::inventory::PaperdollSlot;
    const NONE_BIT: u8 = ArmorType::None.mask_bit();
    const BODY_BITS: u8 =
        ArmorType::Magic.mask_bit() | ArmorType::Light.mask_bit() | ArmorType::Heavy.mask_bit();
    let none = mask & NONE_BIT == NONE_BIT;
    if mask & BODY_BITS != 0 {
        let chest = inventory.paperdoll_item(PaperdollSlot::Chest);
        let legs = inventory.paperdoll_item(PaperdollSlot::Legs);
        match (chest, legs) {
            (None, None) => return none,
            (Some(chest), None) => {
                let full = items
                    .get(chest.item_id)
                    .is_some_and(|t| t.body_part == SLOT_FULL_ARMOR);
                return if full {
                    mask & items.armor_type(chest.item_id).mask_bit() != 0
                } else {
                    none
                };
            }
            (Some(chest), Some(legs)) => {
                let chest_bit = items.armor_type(chest.item_id).mask_bit();
                return if chest_bit == items.armor_type(legs.item_id).mask_bit() {
                    mask & chest_bit != 0
                } else {
                    none
                };
            }
            (None, Some(_)) => {}
        }
    }
    // `getWearedMask()`: the OR of every equipped item's own type mask; only
    // armour and accessories carry an `ArmorType` bit.
    let weared = inventory
        .equipped_items()
        .into_iter()
        .filter(|i| {
            items
                .get(i.item_id)
                .is_some_and(|t| t.type2 == TYPE2_SHIELD_ARMOR || t.type2 == TYPE2_ACCESSORY)
        })
        .fold(0u8, |m, i| m | items.armor_type(i.item_id).mask_bit());
    mask & weared != 0
}

/// Whether a skill effect's `<weaponType>` condition (`mask`, an OR of
/// `WeaponType::mask_bit`s) is satisfied by the currently equipped weapon. No
/// weapon (or a type not in the mask) → `false`, so e.g. Weapon Mastery 249's
/// `-30% MagicalAttackSpeed` only bites a BOW/POLE user, not a staff caster.
/// Java `ConditionUsingSlotType(ItemTemplate.SLOT_LR_HAND)` — the equipped
/// weapon occupies **both** hands.
///
/// Read off the weapon template's `bodypart`, which is how the datapack marks
/// a two-hander, rather than by inferring it from the left hand being empty
/// (that would also match an unarmed or shield-less one-hander).
pub(crate) fn two_handed_weapon_equipped(
    inventory: &Inventory,
    items: &crate::data::item_data::ItemData,
) -> bool {
    use crate::model::inventory::PaperdollSlot;
    inventory
        .paperdoll_item(PaperdollSlot::RHand)
        .and_then(|w| items.get(w.item_id))
        .is_some_and(|t| t.body_part == crate::data::item_data::SLOT_LR_HAND)
}

pub(crate) fn weapon_condition_passes(
    mask: u32,
    inventory: &Inventory,
    items: &crate::data::item_data::ItemData,
) -> bool {
    use crate::model::inventory::PaperdollSlot;
    let Some(weapon) = inventory.paperdoll_item(PaperdollSlot::RHand) else {
        return false;
    };
    mask & items.weapon_type(weapon.item_id).mask_bit() != 0
}

/// The passive buffs a player's skill book contributes **right now**, with each
/// effect's own conditions evaluated against the state they name.
///
/// `hp_percent_now` is Java's `effected.getCurrentHpPercent()` —
/// `(int) ((currentHp * 100) / maxHp)` — read by the
/// `AbstractConditionalHpEffect` family. It is a parameter rather than a
/// component read because this runs from `Player::from_char`, before the
/// entity exists.
///
/// An enchanted passive (Blunt Mastery 205, Boost HP 211) contributes its
/// sub-level's effects: Java's known skill is the enchanted instance.
pub(crate) fn conditioned_passive_buffs(
    data: &GameData,
    skills: &SkillBook,
    enchants: &SkillEnchants,
    inventory: &Inventory,
    hp_percent_now: i32,
) -> Vec<ActiveBuff> {
    use crate::model::skill::effects::SkillEffect;
    use crate::model::skill::target::OperateType;
    let mut out = Vec::new();
    for (&skill_id, &level) in &skills.0 {
        let sub_level = enchants.0.get(&skill_id).copied().unwrap_or(0);
        let Some(skill) = data
            .skill_data
            .get_enchanted(skill_id, level, sub_level)
            .or_else(|| data.skill_data.get(skill_id, level))
        else {
            continue;
        };
        if skill.operate_type != OperateType::Passive {
            continue;
        }
        // Java `checkConditions(PASSIVE, …)` — a passive whose own
        // `<passiveConditions>` don't hold contributes nothing (G34 S1).
        if !crate::game_loop::skills::conditions::passive_stat_gate(
            skill,
            inventory,
            &data.item_data,
        ) {
            continue;
        }
        let applicable: Vec<StatModifierEffect> = skill
            .effects
            .iter()
            .filter_map(|e| match e {
                SkillEffect::StatModifier(m) => Some(*m),
                _ => None,
            })
            .filter(|m| {
                (m.armor_condition == 0 || armor_condition_passes(m.armor_condition, inventory, &data.item_data))
                    && (m.weapon_condition == 0 || weapon_condition_passes(m.weapon_condition, inventory, &data.item_data))
                    // `ConditionUsingSlotType(SLOT_LR_HAND)` — a *separate*
                    // axis from the weapon type: the same blunt bonus is off
                    // while a one-handed mace is equipped.
                    && (!m.two_handed || two_handed_weapon_equipped(inventory, &data.item_data))
                    // `AbstractConditionalHpEffect.canPump`:
                    // `(_hpPercent <= 0) || (effected.getCurrentHpPercent() <= _hpPercent)`.
                    && (m.hp_percent <= 0 || hp_percent_now <= m.hp_percent)
            })
            .collect();
        if applicable.is_empty() {
            continue;
        }
        out.push(ActiveBuff::passive_pump(skill_id, level, applicable));
    }
    out
}
