//! The bonus of enchanted weapons, armor and shields.
//!
//! The first three levels give less than the levels after them. Armor gets 1 for each level
//! up to +3 and 3 for each further one, so +5 gives 9. Weapons get twice as much for each
//! level above +3.

use crate::data::item_data::SLOT_LR_HAND;
use crate::data::item_data::kinds::{CrystalType, WeaponType};

/// Splits the level into the part up to 3 and the rest.
fn split(enchant_level: i32) -> (f64, f64) {
    if enchant_level > 3 {
        (3.0, (enchant_level - 3) as f64)
    } else {
        (enchant_level as f64, 0.0)
    }
}

/// The bonus of armor, for every grade. A shield adds it to its shield defense, a jewel to
/// M. Def. and any other piece to P. Def.
pub fn enchant_def_bonus(enchant_level: i32) -> f64 {
    let (e, over) = split(enchant_level);
    e + 3.0 * over
}

/// The M. Atk. of a weapon per level: 4 for grade S, 3 for A, B and C, 2 below. It is twice
/// as much above +3.
pub fn enchant_m_atk_bonus(crystal: CrystalType, enchant_level: i32) -> f64 {
    let (e, over) = split(enchant_level);
    match crystal.plus() {
        CrystalType::S => 4.0 * e + 8.0 * over,
        CrystalType::A | CrystalType::B | CrystalType::C => 3.0 * e + 6.0 * over,
        _ => 2.0 * e + 4.0 * over,
    }
}

/// The P. Atk. of a weapon. Two-handed bows get the most, then other two-handed weapons,
/// then one-handed ones. Below grade C only the bow is different.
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
