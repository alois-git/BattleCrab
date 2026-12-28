//! Damage of physical skills, as in aCis (`Formulas.getPhysicalSkillDamage`).
//! Normal hits have their own formula in [`super::physical`].

/// How much a charged soulshot multiplies: a little more for a player with dual
/// swords or fist weapons.
pub const SOULSHOT_MUL: f64 = 2.0;
pub const DUAL_WEAPON_SOULSHOT_MUL: f64 = 2.04;

/// Inputs of [`calc_phys_skill_dam`].
#[derive(Debug, Clone, Copy)]
pub struct PhysSkillDam {
    pub p_atk: f64,
    pub power: f64,
    /// The target's pDef, with its PvP defence and its shield if it blocked. A
    /// perfect block never reaches here.
    pub defence: f64,
    /// 1 without a soulshot.
    pub soulshot_mul: f64,
    pub crit: bool,
    /// The random spread of the weapon, 1 for charge skills.
    pub random_mul: f64,
    /// Every other factor: weapon and race traits, attribute, PvP and PvE.
    pub other_mul: f64,
}

/// `(pAtk + power) · soulshot · 70 / pDef`, at least 1, doubled by a critical.
/// The soulshot multiplies the power too, and the side does not matter.
pub fn calc_phys_skill_dam(i: &PhysSkillDam) -> f64 {
    let base = (i.p_atk + i.power) * i.soulshot_mul * 70.0 / i.defence;
    let crit_mul = if i.crit { 2.0 } else { 1.0 };
    let damage = base * i.random_mul * i.other_mul * crit_mul;
    if damage > 0.0 { damage.max(1.0) } else { 0.0 }
}

/// What the Force charges held before the cast make of the damage of a charge
/// skill: ×1 with one charge, ×2.4 with eight.
pub fn charges_multiplier(charges: i32) -> f64 {
    0.8 + (0.2 * f64::from(charges))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_soulshot_multiplies_the_power_and_a_critical_doubles() {
        let plain = PhysSkillDam {
            p_atk: 100.0,
            power: 300.0,
            defence: 70.0,
            soulshot_mul: 1.0,
            crit: false,
            random_mul: 1.0,
            other_mul: 1.0,
        };
        assert_eq!(calc_phys_skill_dam(&plain), 400.0);
        let shot = PhysSkillDam {
            soulshot_mul: SOULSHOT_MUL,
            ..plain
        };
        assert_eq!(calc_phys_skill_dam(&shot), 800.0);
        assert_eq!(
            calc_phys_skill_dam(&PhysSkillDam { crit: true, ..shot }),
            1600.0
        );
        let tiny = PhysSkillDam {
            defence: 1e9,
            ..plain
        };
        assert_eq!(calc_phys_skill_dam(&tiny), 1.0);
    }

    #[test]
    fn charges_add_a_fifth_each() {
        assert!((charges_multiplier(1) - 1.0).abs() < 1e-9);
        assert!((charges_multiplier(8) - 2.4).abs() < 1e-9);
    }
}
