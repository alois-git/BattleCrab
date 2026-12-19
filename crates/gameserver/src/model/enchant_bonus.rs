//! CT_0 `IStatFunction.calcEnchantedItemBonus` — the extra P.Atk / M.Atk /
//! P.Def / M.Def / shield defence an **enchanted** piece of gear contributes.
//!
//! These are not `Formulas` entries; they live on Java's `IStatFunction`
//! interface and are folded into `PAttackFinalizer`, `MAttackFinalizer`,
//! `PDefenseFinalizer`, `MDefenseFinalizer` and `ShieldDefenceFinalizer`
//! before those apply their stat bonus and level mod.
//!
//! **The shape that matters in every table** is `k·min(enchant, 3) +
//! 3k·max(0, enchant − 3)`: CT_0 caps `enchant` at 3 and counts the rest as
//! `overenchant`, so the first three enchant levels pay `k` each and every
//! level past +3 pays three times that. (Classic multiplied the *whole*
//! enchant by `k`, so its +5 paid 11 where CT_0's pays 9.)
//!
//! The olympiad enchant limit (`OlympiadConfig.OLYMPIAD_ENCHANT_LIMIT`) is
//! not applied here.

use crate::data::item_data::SLOT_LR_HAND;
use crate::data::item_data::kinds::{CrystalType, WeaponType};

/// `(enchant, overenchant)` as `calcEnchantedItemBonus` splits them.
fn split(enchant_level: i32) -> (f64, f64) {
    if enchant_level > 3 {
        (3.0, (enchant_level - 3) as f64)
    } else {
        (enchant_level as f64, 0.0)
    }
}

/// Armor: `enchant + 3·overenchant`, whatever the grade — a shield adds it to
/// sDef, a jewel to mDef, every other armor piece to pDef.
pub fn enchant_def_bonus(enchant_level: i32) -> f64 {
    let (e, over) = split(enchant_level);
    e + 3.0 * over
}

/// Weapons, `Stat.MAGIC_ATTACK`: 4/8 for S, 3/6 for A/B/C, 2/4 below.
pub fn enchant_m_atk_bonus(crystal: CrystalType, enchant_level: i32) -> f64 {
    let (e, over) = split(enchant_level);
    match crystal.plus() {
        CrystalType::S => 4.0 * e + 8.0 * over,
        CrystalType::A | CrystalType::B | CrystalType::C => 3.0 * e + 6.0 * over,
        _ => 2.0 * e + 4.0 * over,
    }
}

/// Weapons, `Stat.POWER_ATTACK`. Two-handed (`LR_HAND` and not a pole) bows
/// take the largest step, other two-handers the middle one, one-handers the
/// smallest; below C grade only the bow is special.
pub fn enchant_p_atk_bonus(
    crystal: CrystalType,
    body_part: i32,
    weapon_type: WeaponType,
    enchant_level: i32,
) -> f64 {
    let (e, over) = split(enchant_level);
    let two_hand = body_part == SLOT_LR_HAND && weapon_type != WeaponType::Pole;
    let bow = weapon_type == WeaponType::Bow;
    let k = match crystal.plus() {
        CrystalType::S => match (two_hand, bow) {
            (true, true) => 10.0,
            (true, false) => 6.0,
            (false, _) => 5.0,
        },
        CrystalType::A => match (two_hand, bow) {
            (true, true) => 8.0,
            (true, false) => 5.0,
            (false, _) => 4.0,
        },
        CrystalType::B | CrystalType::C => match (two_hand, bow) {
            (true, true) => 6.0,
            (true, false) => 4.0,
            (false, _) => 3.0,
        },
        _ => {
            if bow {
                4.0
            } else {
                2.0
            }
        }
    };
    k * e + 2.0 * k * over
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enchant_caps_at_three_and_triples_past_it() {
        assert_eq!(enchant_def_bonus(0), 0.0);
        assert_eq!(enchant_def_bonus(3), 3.0);
        // CT_0: 3 + 3·2 = 9 (Classic's `5 + 3·2` was 11).
        assert_eq!(enchant_def_bonus(5), 9.0);
        assert_eq!(
            enchant_m_atk_bonus(CrystalType::S, 6),
            4.0 * 3.0 + 8.0 * 3.0
        );
        assert_eq!(enchant_m_atk_bonus(CrystalType::D, 2), 4.0);
        assert_eq!(
            enchant_p_atk_bonus(CrystalType::A, SLOT_LR_HAND, WeaponType::Bow, 4),
            8.0 * 3.0 + 16.0
        );
        assert_eq!(
            enchant_p_atk_bonus(CrystalType::B, SLOT_LR_HAND, WeaponType::Pole, 4),
            3.0 * 3.0 + 6.0
        );
        assert_eq!(
            enchant_p_atk_bonus(CrystalType::None, 0, WeaponType::Bow, 1),
            4.0
        );
    }
}
