//! `calcEffectLandRate` — whether a debuff sticks — plus the attribute
//! bonus and the resurrect restore percent that feed the same clamps.

/// The share of the lost exp a resurrection gives back: the WIT bonus of the
/// caster scales the power of the skill, by at most 20 points (C4).
pub fn calc_resurrect_restore_percent(base: f64, wit_bonus: f64) -> f64 {
    if base == 0.0 || base == 100.0 {
        return base;
    }
    (base * wit_bonus).min(base + 20.0).min(100.0)
}

/// `Player.ini`'s `MinAbnormalStateSuccessRate` and
/// `MaxAbnormalStateSuccessRate`, in percent. The defaults are the constants of
/// the official C4 server; CT_0 stops at 25 %.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandRateBounds {
    pub min: f64,
    pub max: f64,
}
impl Default for LandRateBounds {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 95.0,
        }
    }
}
impl LandRateBounds {
    pub fn of(cfg: &crate::config::CharacterConfig) -> Self {
        Self {
            min: cfg.min_abnormal_state_success_rate,
            max: cfg.max_abnormal_state_success_rate,
        }
    }
}

/// Inputs of [`calc_effect_land_rate`], one per term of CT_0's
/// `Formulas.calcEffectSuccess`.
#[derive(Debug, Clone, Copy)]
pub struct EffectSuccess {
    pub magic_level: i32,
    pub activate_rate: i32,
    pub lvl_bonus_rate: i32,
    /// The skill's `<basicProperty>` is a base stat; `false` for `NONE`.
    pub has_basic_property: bool,
    pub target_level: i32,
    /// The target's value of that base stat (`target.getMEN()`, …).
    pub target_base_stat: i32,
    /// `calcAttributeBonus(attacker, target, skill)`.
    pub element_mod: f64,
    /// `calcGeneralTraitBonus(attacker, target, traitType, false)`.
    pub trait_mod: f64,
    /// `getValue(isDebuff ? DEBUFF_VULN : BUFF_VULN, 1)` — the stat itself;
    /// the formula turns it into `1 + value/100`.
    pub vuln: f64,
    /// Magic skills only, see [`effect_m_atk_mod`]; 1 for a physical skill.
    pub m_atk_mod: f64,
    pub bounds: LandRateBounds,
}

/// CT_0 `Formulas.calcEffectSuccess` — a continuous skill's landing chance
/// in percent (the caller rolls `rate <= Rnd.get(100)` → resisted):
///
/// ```java
/// if ((activateRate == -1) || (basicProperty == BaseStat.NONE)) return true;
/// int magicLevel = skill.getMagicLevel();
/// if (magicLevel <= -1) magicLevel = target.getLevel() + 3;
/// final double baseMod = ((((((magicLevel - target.getLevel()) + 3) * skill.getLvlBonusRate())
///     + activateRate) + 30.0) - targetBaseStat);
/// final double buffDebuffMod = 1 + (target.getStat().getValue(isDebuff ? DEBUFF_VULN : BUFF_VULN, 1) / 100);
/// final double rate = baseMod * elementMod * traitMod * mAtkMod * buffDebuffMod;
/// final double finalRate = traitMod > 0 ? Math.clamp(rate, minChance, maxChance) : 0;
/// ```
///
/// The base stat named by `<basicProperty>` is subtracted from the base
/// rate — a high-MEN target shrugs off a MEN-keyed debuff. In CT_0 an
/// unmodified target reads `1 + 1/100 = 1.01`; here, as on C4, it reads 1.
///
/// CT_0 also lets an `activateRate` above 99 land without a roll. The official
/// C4 server (`CSkillInfo::ActivateSkill`, 0x799000) does not, so a debuff
/// enchanted to +30 Chance can still be resisted.
pub fn calc_effect_land_rate(i: &EffectSuccess) -> f64 {
    if i.activate_rate == -1 || !i.has_basic_property {
        return 100.0;
    }
    let magic_level = if i.magic_level <= -1 {
        i.target_level + 3
    } else {
        i.magic_level
    };
    // As in aCis a skill above the target's level gets a bonus. Official C4 caps
    // `magicLevel − targetLevel + 3` at 0.
    let level_gap_term = ((magic_level - i.target_level) + 3) * i.lvl_bonus_rate;
    let base_mod = (level_gap_term + i.activate_rate) as f64 + 30.0 - i.target_base_stat as f64;
    let buff_debuff_mod = 1.0 + (i.vuln / 100.0);
    let rate = base_mod * i.element_mod * i.trait_mod * i.m_atk_mod * buff_debuff_mod;
    if i.trait_mod > 0.0 {
        rate.clamp(i.bounds.min, i.bounds.max)
    } else {
        0.0
    }
}

/// The `mAtkMod` term of [`calc_effect_land_rate`]:
/// `sqrt(mAtk · spiritshot factor) / target mDef · 11`. The factor is 2 with a
/// spiritshot and 4 with a blessed one, as on the official C4 server; in CT_0
/// a normal spiritshot does nothing here.
pub fn effect_m_atk_mod(m_atk: f64, spiritshot_factor: f64, target_m_def: f64) -> f64 {
    ((m_atk * spiritshot_factor).sqrt() / target_m_def) * 11.0
}

/// CT_0 `Formulas.calcLvlBonusMod`:
/// `(1 + lvlBonusRate/100) · (1 + (attackerLvl − targetLvl)/100)`, where the
/// attacker level is the skill's magic level when positive.
pub fn calc_lvl_bonus_mod(attacker_level: i32, target_level: i32, lvl_bonus_rate: i32) -> f64 {
    (1.0 + (lvl_bonus_rate as f64 / 100.0))
        * (1.0 + ((attacker_level - target_level) as f64 / 100.0))
}

/// One dispel attempt on one buff.
#[derive(Debug, Clone, Copy)]
pub struct DispelAttempt {
    /// The rate of the dispel effect in the skill data.
    pub base_rate_percent: i32,
    pub dispel_magic_level: i32,
    pub buff_magic_level: i32,
    /// The full duration of the buff's skill, not the time that is left.
    pub buff_abnormal_time_seconds: i32,
    /// 1 without resistance, 0.4 under Ultimate Defense.
    pub target_factor: f64,
}

pub const CANCEL_CHANCE_RANGE_PERCENT: (f64, f64) = (25.0, 75.0);

/// The chance in percent that a dispel removes a buff, as on the official C4
/// server (`CCreature::DispelByCategory`, 0x501180).
///
/// For example, Cancellation (rate 5, magic level 72) on a 20 minute buff of
/// magic level 52 gives `20·2 + 5 + 10 = 55` %.
pub fn dispel_chance_percent(attempt: &DispelAttempt, (min, max): (f64, f64)) -> f64 {
    if attempt.base_rate_percent == 100 {
        return 100.0;
    }
    if attempt.buff_magic_level == -1 {
        return 0.0;
    }
    let level_gap = attempt.dispel_magic_level - attempt.buff_magic_level;
    let duration_bonus = attempt.buff_abnormal_time_seconds / 120;
    let chance = f64::from(level_gap * 2 + attempt.base_rate_percent + duration_bonus);
    (chance * attempt.target_factor).clamp(min, max)
}

/// The chance in percent that an effect which clears everything removes one
/// buff, as on the official C4 server (`DispelAll`, 0x501dd0). A buff without a
/// magic level is never removed.
pub fn dispel_all_chance_percent(dispel_magic_level: i32, buff_magic_level: i32) -> i32 {
    if buff_magic_level == -1 {
        return 0;
    }
    (2 * (dispel_magic_level - buff_magic_level) + 75).max(20)
}

/// What the level of the target makes of a lethal chance (aCis `IDeath`): the
/// full chance up to 1 level above the caster, ×0.41 at 5 levels, ×0.22 at 10.
pub fn lethal_level_factor(target_levels_above_caster: i32) -> f64 {
    let gap = f64::from(target_levels_above_caster.max(1));
    let correction = (gap - 1.0) * gap * (gap - 2.0) / (gap + 1.0).powi(6);
    1.0 - ((gap - 1.0) / gap).powf(2.35) + correction
}

/// CT_0 `Formulas.calcEffectAbnormalTime`'s debuff tail (only with
/// `DebuffDurationUsesResists`, off on this dist):
/// `ceil(clamp(time · resMod · lvlBonusMod · elementMod / statMod, time/2, time))`.
pub fn debuff_time_after_resists(
    time: i32,
    stat_mod: f64,
    res_mod: f64,
    lvl_bonus_mod: f64,
    element_mod: f64,
) -> i32 {
    let t = time as f64;
    (((t * res_mod * lvl_bonus_mod * element_mod) / stat_mod).clamp(t * 0.5, t)).ceil() as i32
}

/// `Formulas.calcAttributeBonus`'s arithmetic tail (PLAN_G19_ATTRIBUTES.md):
/// `diff = attack − defence`; a positive gap scales up as
/// `min(1.025 + √(diff³/2)·0.0001, 1.25)`, a negative one down as
/// `max(0.975 − √(−diff³/2)·0.0001, 0.75)`, zero is exactly 1. Note the
/// discontinuity at ±1 (1.0 jumps past 1.025) — Java's, kept.
pub fn calc_attribute_bonus(attack: f64, defence: f64) -> f64 {
    let diff = attack - defence;
    if diff > 0.0 {
        (1.025 + ((diff.powi(3) / 2.0).sqrt() * 0.0001)).min(1.25)
    } else if diff < 0.0 {
        (0.975 - (((-diff).powi(3) / 2.0).sqrt() * 0.0001)).max(0.75)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(activate_rate: i32, target_level: i32, target_base_stat: i32) -> EffectSuccess {
        EffectSuccess {
            magic_level: 40,
            activate_rate,
            lvl_bonus_rate: 2,
            has_basic_property: true,
            target_level,
            target_base_stat,
            element_mod: 1.0,
            trait_mod: 1.0,
            vuln: 0.0,
            m_atk_mod: 1.0,
            bounds: LandRateBounds {
                min: 0.0,
                max: 90.0,
            },
        }
    }

    /// `(40 − 40 + 3)·2 + 50 + 30 − MEN 25 = 61`.
    #[test]
    fn effect_land_rate_subtracts_the_basic_property_stat() {
        assert!((calc_effect_land_rate(&input(50, 40, 25)) - 61.0).abs() < 1e-9);
        assert!((calc_effect_land_rate(&input(50, 40, 40)) - 46.0).abs() < 1e-9);
        let mut v = input(50, 40, 25);
        v.vuln = 20.0;
        assert!((calc_effect_land_rate(&v) - 61.0 * 1.2).abs() < 1e-9);
    }

    #[test]
    fn the_land_rate_follows_the_level_gap_both_ways() {
        assert_eq!(calc_effect_land_rate(&input(50, 45, 25)), 51.0);
        assert_eq!(calc_effect_land_rate(&input(50, 50, 25)), 41.0);
        assert_eq!(calc_effect_land_rate(&input(50, 30, 25)), 81.0);
        assert_eq!(calc_effect_land_rate(&input(50, 10, 25)), 90.0, "highest rate");
    }

    #[test]
    fn a_higher_target_lowers_the_lethal_chance() {
        for (gap, expected) in [(-10, 1.0), (1, 1.0), (5, 0.409), (10, 0.22)] {
            assert!((lethal_level_factor(gap) - expected).abs() < 0.001, "{gap}");
        }
    }

    #[test]
    fn effect_land_rate_special_cases() {
        assert_eq!(calc_effect_land_rate(&input(-1, 40, 25)), 100.0);
        assert_eq!(calc_effect_land_rate(&input(100, 40, 75)), 61.0);
        let mut none = input(50, 40, 25);
        none.has_basic_property = false;
        assert_eq!(calc_effect_land_rate(&none), 100.0);
        // Clamp, and immunity short-circuits the floor.
        let mut immune = input(50, 40, 25);
        immune.bounds.min = 10.0;
        immune.trait_mod = 0.0;
        assert_eq!(calc_effect_land_rate(&immune), 0.0);
        let mut high = input(50, 10, 0);
        high.activate_rate = 99;
        assert_eq!(calc_effect_land_rate(&high), 90.0);
    }

    #[test]
    fn dispel_chance_follows_the_level_gap_and_the_duration() {
        let cancellation = DispelAttempt {
            base_rate_percent: 5,
            dispel_magic_level: 72,
            buff_magic_level: 52,
            buff_abnormal_time_seconds: 1200,
            target_factor: 1.0,
        };
        let cancel = |a| dispel_chance_percent(&a, CANCEL_CHANCE_RANGE_PERCENT);
        assert_eq!(cancel(cancellation), 55.0);
        let same_level = DispelAttempt {
            buff_magic_level: 72,
            ..cancellation
        };
        assert_eq!(cancel(same_level), 25.0, "5 + 10, raised to the floor");
        let resisted = DispelAttempt {
            target_factor: 0.4,
            ..cancellation
        };
        assert_eq!(cancel(resisted), 25.0);
        let low_buff = DispelAttempt {
            buff_magic_level: 1,
            ..cancellation
        };
        assert_eq!(cancel(low_buff), 75.0);
        let without_level = DispelAttempt {
            buff_magic_level: -1,
            ..cancellation
        };
        assert_eq!(cancel(without_level), 0.0);
        let certain = DispelAttempt {
            base_rate_percent: 100,
            ..same_level
        };
        assert_eq!(cancel(certain), 100.0);
    }
}
