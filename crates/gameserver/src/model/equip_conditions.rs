//! Conditions of passive skills on the worn weapon and armor.

use crate::data::GameData;

use super::components::skills::{SkillBook, SkillEnchants};
use super::inventory::Inventory;
use super::skill::active_buff::ActiveBuff;
use super::skill::effects::StatModifierEffect;

/// Whether the worn armor fits a mask of armor types.
///
/// If the mask names light, heavy or magic armor, the chest and the legs must both be of
/// that kind. A full-body armor counts for both. For other types, such as a shield, one
/// worn item of the type is enough.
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
    // The types of all worn armor and accessories.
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

/// Whether the worn weapon needs both hands. The template of the weapon decides this, not
/// an empty left hand.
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

/// The bonuses of the passive skills whose conditions are met at the moment. Enchanted
/// skills count with their enchantment.
///
/// `hp_percent_now` is a parameter because this also runs before the player's entity
/// exists.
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
        // A passive skill whose conditions are not met gives nothing.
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
                    // Whether the weapon is held in both hands. The weapon type does not
                    // say this: there are one-handed and two-handed blunt weapons.
                    && (!m.two_handed || two_handed_weapon_equipped(inventory, &data.item_data))
                    // Whether the HP is low enough. 0 means that there is no such
                    // condition.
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
