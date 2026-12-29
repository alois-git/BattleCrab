//! Damage of physical skills and dagger blows, and the chance of a blow, as in
//! aCis (`Formulas.getPhysicalSkillDamage`, `getBlowDamage`,
//! `getBackstabDamage`, `isBlowSuccess`). Normal hits have their own formula in
//! [`super::physical`].

use super::physical::CritDamage;
use crate::model::movement::Position;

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
/// skill (official C4): ×1 with one charge, ×2.2 with five.
pub fn charges_multiplier(charges: i32) -> f64 {
    1.0 + 0.3 * f64::from(charges - 1)
}

/// Inputs of [`calc_blow_damage`].
#[derive(Debug, Clone, Copy)]
pub struct BlowDam {
    pub p_atk: f64,
    pub power: f64,
    /// See [`PhysSkillDam::defence`].
    pub defence: f64,
    pub ss: bool,
    pub position: Position,
    pub cd: CritDamage,
    /// Random spread, traits, attribute and PvP.
    pub other_mul: f64,
    pub is_backstab: bool,
}

/// Damage of a blow that landed:
///
/// ```text
/// base = (pAtk · soulshot + power) · other factors
/// ((base + half the power, for a Backstab with a soulshot) · critical damage
///     + 6 · flat critical damage + base · position bonus) · 70 / pDef
/// ```
///
/// The soulshot doubles only the pAtk. The position adds 5 % of `base` from the
/// side and 20 % from behind. Half of a positional critical damage buff counts.
pub fn calc_blow_damage(i: &BlowDam) -> f64 {
    let soulshot_mul = if i.ss { SOULSHOT_MUL } else { 1.0 };
    let base = (i.p_atk * soulshot_mul + i.power) * i.other_mul;
    let backstab_shot_bonus = if i.is_backstab && i.ss {
        i.power / 2.0
    } else {
        0.0
    };
    let position_bonus = match i.position {
        Position::Front => 0.0,
        Position::Side => 0.05,
        Position::Back => 0.2,
    };
    let crit_mul = i.cd.crit_dmg * ((i.cd.position_mul - 1.0) / 2.0 + 1.0) * i.cd.defence_crit_dmg;
    let attack =
        (base + backstab_shot_bonus) * crit_mul + 6.0 * i.cd.crit_dmg_add + base * position_bonus;
    (attack * 70.0 / i.defence).max(1.0)
}

/// What decides whether a blow lands.
#[derive(Debug, Clone, Copy)]
pub struct BlowChance {
    /// Critical rate of the weapon alone, 12 for a dagger.
    pub weapon_critical_percent: f64,
    /// `chanceBonus` of the official data: 200 triples the rate. A skill
    /// without one never lands.
    pub chance_bonus: f64,
    pub dex_bonus: f64,
    /// Buffs like Focus Death: `blowRate`, and `critRate` for this position.
    pub blow_rate_mul: f64,
    pub position_buff_mul: f64,
    pub position: Position,
    /// How much higher the attacker stands.
    pub height_above_target: i32,
    pub is_backstab: bool,
}

impl BlowChance {
    /// The chance in percent, at most 80, or 100 for Backstab. Backstab lands
    /// only 3 % of the time from the front.
    pub fn percent(&self) -> f64 {
        if self.chance_bonus == 0.0 {
            return 0.0;
        }
        const BACKSTAB_FROM_FRONT_PERCENT: f64 = 3.0;
        let position_mul = self.position_buff_mul
            * match self.position {
                Position::Front => 1.0,
                Position::Side => 1.1,
                Position::Back => 1.3,
            };
        if self.is_backstab && position_mul == 1.0 {
            return BACKSTAB_FROM_FRONT_PERCENT;
        }
        // ×0.9 from 25 below, ×1.1 on level ground, ×1.3 from 25 above.
        let height = f64::from(self.height_above_target.clamp(-25, 25));
        let height_mul = 1.1 + height * 0.008;
        let highest_percent = if self.is_backstab { 100.0 } else { 80.0 };
        let percent = self.weapon_critical_percent
            * (1.0 + self.chance_bonus / 100.0)
            * self.dex_bonus
            * self.blow_rate_mul
            * position_mul
            * height_mul;
        percent.min(highest_percent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_lands_more_often_from_behind_and_from_above() {
        let mortal_blow = BlowChance {
            weapon_critical_percent: 12.0,
            chance_bonus: 200.0,
            dex_bonus: 1.0,
            blow_rate_mul: 1.0,
            position_buff_mul: 1.0,
            position: Position::Front,
            height_above_target: 0,
            is_backstab: false,
        };
        let is_near = |chance: BlowChance, percent: f64| (chance.percent() - percent).abs() < 0.01;
        assert!(is_near(mortal_blow, 39.6));
        let behind = BlowChance {
            position: Position::Back,
            ..mortal_blow
        };
        assert!(is_near(behind, 51.48));
        let above = BlowChance {
            height_above_target: 400,
            ..mortal_blow
        };
        assert!(is_near(above, 46.8));
        let capped = BlowChance {
            dex_bonus: 3.0,
            ..mortal_blow
        };
        assert!(is_near(capped, 80.0));
        let backstab = BlowChance {
            is_backstab: true,
            ..capped
        };
        assert!(is_near(backstab, 3.0));
        let backstab_behind = BlowChance {
            position: Position::Back,
            ..backstab
        };
        assert!(is_near(backstab_behind, 100.0));
    }

    #[test]
    fn a_soulshot_doubles_the_attack_and_helps_backstab_more() {
        let blow = BlowDam {
            p_atk: 100.0,
            power: 1000.0,
            defence: 70.0,
            ss: true,
            position: Position::Back,
            cd: CritDamage::default(),
            other_mul: 1.0,
            is_backstab: false,
        };
        assert!((calc_blow_damage(&blow) - 1200.0 * 1.2).abs() < 1e-9);
        let backstab = BlowDam {
            is_backstab: true,
            ..blow
        };
        assert!((calc_blow_damage(&backstab) - (1700.0 + 240.0)).abs() < 1e-9);
    }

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
    fn charges_after_the_first_add_30_percent_each() {
        assert!((charges_multiplier(1) - 1.0).abs() < 1e-9);
        assert!((charges_multiplier(5) - 2.2).abs() < 1e-9);
    }
}
