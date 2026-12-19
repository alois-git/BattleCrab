//! The magic path (CT_0 `Formulas`): `calcMagicDam`, `calcManaDam`, the
//! magic-crit roll, the `calcMagicSuccess` resist check, `calcProbability`
//! and `calcMagicAffected`.

/// The outcome of `calcMagicDam`'s `ALT_GAME_MAGICFAILURES` block — how a
/// failed [`calc_magic_success`] roll reshapes the damage. Rolled by the
/// caller (it needs the RNG and sends the system messages) and handed to
/// [`calc_magic_dam`] so the adjustment lands at Java's point in the formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MagicFailure {
    /// The spell landed (or `MagicFailures = False`).
    #[default]
    None,
    /// First roll failed, second succeeded within 9 levels — `damage /= 2`.
    Half,
    /// Otherwise — `damage = 1`.
    Resisted,
    /// A failed roll by a non-player caster: Java skips both the reduction
    /// (it is `isPlayer()`-gated) and the `else if (mcrit)` multiplier.
    Unchanged,
}

/// Inputs of [`calc_magic_dam`].
#[derive(Debug, Clone, Copy)]
pub struct MagicDam {
    pub m_atk: f64,
    /// `target.getMDef(attacker, skill)`, × the PvP defence stat in PvP,
    /// plus sDef on a normal block. A perfect block never reaches here.
    pub m_def: f64,
    /// `skill.getPower(...)`.
    pub power: f64,
    /// `bss ? 4 : sps ? 2 : 1`, applied to mAtk.
    pub shots_mul: f64,
    pub failure: MagicFailure,
    pub mcrit: bool,
    /// `getValue(MAGIC_CRIT_DMG, 1)`.
    pub mcrit_dmg: f64,
    /// `getRandomDamageMultiplier()` (`RandomizeMagicalSkillDamage`).
    pub random_mul: f64,
    /// PvP only: `PVP_MAGICAL_DMG` (or `PVP_PHYS_SKILL_DMG` for a
    /// non-magic skill); 1 otherwise.
    pub pvp_dmg: f64,
    pub attribute: f64,
    /// Attackable target only: `PVE_MAGICAL_DMG`; 1 otherwise.
    pub pve_dmg: f64,
}

/// CT_0 `Formulas.calcMagicDam`:
///
/// ```java
/// mAtk *= bss ? 4 : sps ? 2 : 1;
/// double damage = ((91 * Math.sqrt(mAtk)) / mDef) * skill.getPower(...);
/// if (MAGICFAILURES && !calcMagicSuccess(...)) { /2 or = 1 }
/// else if (mcrit) { damage *= 4; damage *= getValue(MAGIC_CRIT_DMG, 1); }
/// damage *= randomDamageMultiplier; damage *= pvpDmg;
/// damage *= calcAttributeBonus(...); damage *= pveDmg;
/// ```
///
/// A resisted spell never crits (`else if`), and there is no trait term
/// and no `MAGICAL_SKILL_POWER` (both Classic).
pub fn calc_magic_dam(i: &MagicDam) -> f64 {
    let m_atk = i.m_atk * i.shots_mul;
    let mut damage = ((91.0 * m_atk.sqrt()) / i.m_def) * i.power;
    match i.failure {
        MagicFailure::Half => damage /= 2.0,
        MagicFailure::Resisted => damage = 1.0,
        MagicFailure::Unchanged => {}
        MagicFailure::None => {
            if i.mcrit {
                damage *= 4.0;
                damage *= i.mcrit_dmg;
            }
        }
    }
    damage *= i.random_mul;
    damage *= i.pvp_dmg;
    damage *= i.attribute;
    damage *= i.pve_dmg;
    damage
}

/// CT_0 `Formulas.calcProbability` — the chance gate on `Confuse`/
/// `RandomizeHate`/…:
///
/// ```java
/// return Rnd.get(100) < ((((((skill.getMagicLevel() + baseChance) - target.getLevel()) + 30)
///     - target.getINT()) * calcAttributeBonus(...)) * calcGeneralTraitBonus(...));
/// ```
///
/// Unclamped: it can go negative (never lands) or above 100.
pub fn calc_probability(
    magic_level: i32,
    base_chance: i32,
    target_level: i32,
    target_int: i32,
    attribute_mod: f64,
    trait_mod: f64,
    roll: i32,
) -> bool {
    let threshold = (magic_level + base_chance - target_level + 30 - target_int) as f64
        * attribute_mod
        * trait_mod;
    (roll as f64) < threshold
}

/// CT_0 `Formulas.calcManaDam`:
///
/// ```java
/// mAtk *= bss ? 4 : sps ? 2 : 1;
/// double damage = (Math.sqrt(mAtk) * power * (mp / 97)) / mDef;
/// damage *= calcGeneralTraitBonus(...);   // ignoreResistance = false
/// damage *= pveMagicalDmg;                // attackable target
/// if (MAGICFAILURES && !calcMagicSuccess(...)) damage /= 2;
/// if (mcrit) damage *= 3;
/// ```
///
/// No crit cap (Classic's per-skill `criticalLimit`).
#[allow(clippy::too_many_arguments)]
pub fn calc_mana_dam(
    m_atk: f64,
    m_def: f64,
    target_max_mp: f64,
    power: f64,
    shots_mul: f64,
    failed: bool,
    mcrit: bool,
    trait_bonus: f64,
    pve_dmg: f64,
) -> f64 {
    let m_atk = m_atk * shots_mul;
    let mut damage = (m_atk.sqrt() * power * (target_max_mp / 97.0)) / m_def;
    damage *= trait_bonus;
    damage *= pve_dmg;
    if failed {
        damage /= 2.0;
    }
    if mcrit {
        damage *= 3.0;
    }
    damage
}

/// `Formulas.calcMagicAffected` — the drain's own landing roll:
///
/// ```java
/// double defence = (skill.isActive() && skill.hasNegativeEffect()) ? target.getMDef(actor, skill) : 0;
/// final double attack = 2 * actor.getMAtk() * calcGeneralTraitBonus(actor, target, skill.getTraitType(), false);
/// double d = (attack - defence) / (attack + defence);
/// d += 0.5 * Rnd.nextGaussian();
/// return d > 0;
/// ```
///
/// (The `DEBUFF_IMMUNITY` refusal for a debuff is the caller's.)
pub fn calc_magic_affected(m_atk: f64, defence: f64, trait_bonus: f64, gaussian: f64) -> bool {
    let attack = 2.0 * m_atk * trait_bonus;
    let sum = attack + defence;
    // Java would divide by zero here for a 0-mAtk actor and get NaN, which
    // compares false; guard explicitly rather than relying on that.
    if sum <= 0.0 {
        return false;
    }
    let d = ((attack - defence) / sum) + (0.5 * gaussian);
    d > 0.0
}

/// CT_0 `Formulas.calcMCrit(mRate)`: `mRate > Rnd.get(1000)`, where `mRate` is
/// `getMCriticalHit` — the truncated `mCritRate` stat capped at
/// `MaxMCritRate` (already folded into `CombatStats::m_crit_hit`).
pub fn calc_magic_crit(m_crit_rate: f64, roll: i32) -> bool {
    m_crit_rate > roll as f64
}

/// CT_0 `Formulas.calcMagicSuccess` — the percent chance (may fall below 0,
/// meaning "always fails") that a magic attack is not resisted:
///
/// ```java
/// final double lvlModifier = MathUtil.pow(1.3, target.getLevel() - level);
/// final double resModifier = target.getStat().getValue(Stat.MAGIC_SUCCESS_RES, 1);
/// final int rate = 100 - Math.round((float) (lvlModifier * resModifier));
/// ```
///
/// `effective_level` is the skill's magic level under
/// `CalculateMagicSuccessBySkillMagicLevel` when positive, else the
/// caster's level. (A skill with `power == -1` always succeeds — the
/// caller's.) No PvP magic-accuracy table and no NPC level penalty (both
/// Classic).
pub fn calc_magic_success_rate(target_level: i32, effective_level: i32, res_modifier: f64) -> i32 {
    let lvl_modifier = 1.3f64.powi(target_level - effective_level);
    100 - java_round_float(lvl_modifier * res_modifier)
}

/// `Rnd.get(100) < rate` — `roll` is 0-99.
pub fn calc_magic_success(
    target_level: i32,
    effective_level: i32,
    res_modifier: f64,
    roll: i32,
) -> bool {
    roll < calc_magic_success_rate(target_level, effective_level, res_modifier)
}

/// Java `Math.round(float)`, which is `(int) floor(a + 0.5f)` — *not* Rust's
/// `f64::round` (half away from zero). The narrowing to `f32` first matters
/// too: `1.3^n` grows past `f32::MAX` around n = 330, where both languages
/// saturate the cast to `Integer.MAX_VALUE` / `i32::MAX`.
fn java_round_float(v: f64) -> i32 {
    ((v as f32) + 0.5f32).floor() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dam(failure: MagicFailure, mcrit: bool) -> MagicDam {
        MagicDam {
            m_atk: 100.0,
            m_def: 60.0,
            power: 12.0,
            shots_mul: 1.0,
            failure,
            mcrit,
            mcrit_dmg: 1.0,
            random_mul: 1.0,
            pvp_dmg: 1.0,
            attribute: 1.0,
            pve_dmg: 1.0,
        }
    }

    /// power 12, mAtk 100, mDef 60: 91·√100/60·12 = 182; a crit ×4.
    #[test]
    fn magic_dam_matches_java_formula() {
        let base = calc_magic_dam(&dam(MagicFailure::None, false));
        assert!((base - 182.0).abs() < 1e-9);
        assert!((calc_magic_dam(&dam(MagicFailure::None, true)) - 728.0).abs() < 1e-9);
        let mut bss = dam(MagicFailure::None, false);
        bss.shots_mul = 4.0;
        assert!((calc_magic_dam(&bss) - 364.0).abs() < 1e-9);
    }

    /// A failed roll halves or floors the hit — and a resisted spell does not
    /// crit (`else if`).
    #[test]
    fn magic_failure_replaces_the_crit() {
        assert!((calc_magic_dam(&dam(MagicFailure::Half, true)) - 91.0).abs() < 1e-9);
        assert_eq!(calc_magic_dam(&dam(MagicFailure::Resisted, true)), 1.0);
    }

    #[test]
    fn magic_success_rate_follows_the_1_3_power_curve() {
        assert_eq!(calc_magic_success_rate(40, 40, 1.0), 99);
        // 1.3^9 = 10.6 → 100 − 11 = 89.
        assert_eq!(calc_magic_success_rate(49, 40, 1.0), 89);
        // Lower targets saturate at 100 − 0.
        assert_eq!(calc_magic_success_rate(20, 40, 1.0), 100);
        assert!(calc_magic_success(40, 40, 1.0, 98));
        assert!(!calc_magic_success(40, 40, 1.0, 99));
    }

    #[test]
    fn mana_dam_matches_java() {
        // √(100·2)·50·(970/97)/50 = √200·10.
        let d = calc_mana_dam(100.0, 50.0, 970.0, 50.0, 2.0, false, false, 1.0, 1.0);
        assert!((d - 200f64.sqrt() * 10.0).abs() < 1e-9);
        let c = calc_mana_dam(100.0, 50.0, 970.0, 50.0, 2.0, true, true, 1.0, 1.0);
        assert!((c - d * 1.5).abs() < 1e-9);
    }

    #[test]
    fn probability_subtracts_target_int() {
        // 40 + 80 − 40 + 30 − 30 = 80.
        assert!(calc_probability(40, 80, 40, 30, 1.0, 1.0, 79));
        assert!(!calc_probability(40, 80, 40, 30, 1.0, 1.0, 80));
    }
}
