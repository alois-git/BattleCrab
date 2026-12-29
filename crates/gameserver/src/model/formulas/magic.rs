//! The magic path: official C4's spell damage, level resist and spoil chance,
//! and CT_0's `calcManaDam`, `calcProbability` and `calcMagicAffected`.

/// How much of a damage spell the target resisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MagicResist {
    #[default]
    None,
    /// Half damage.
    Half,
    /// The spell deals 1 damage (4 on a critical).
    Full,
}

/// Inputs of [`calc_magic_dam`].
#[derive(Debug, Clone, Copy)]
pub struct MagicDam {
    pub m_atk: f64,
    /// The target's mDef, × its PvP defence stat in PvP.
    pub m_def: f64,
    /// `skill.getPower(...)`.
    pub power: f64,
    /// `bss ? 4 : sps ? 2 : 1`, applied to mAtk.
    pub shots_mul: f64,
    pub resist: MagicResist,
    pub mcrit: bool,
    /// `getValue(MAGIC_CRIT_DMG, 1)`.
    pub mcrit_dmg: f64,
    /// PvP only: `PVP_MAGICAL_DMG` (or `PVP_PHYS_SKILL_DMG` for a
    /// non-magic skill); 1 otherwise.
    pub pvp_dmg: f64,
    pub attribute: f64,
    /// Attackable target only: `PVE_MAGICAL_DMG`; 1 otherwise.
    pub pve_dmg: f64,
}

/// Damage of a spell, as official C4 deals it (`CSkillEffect_i_m_attack`):
/// `91·√mAtk·power / mDef`, reduced by the level resist, ×4 on a critical.
///
/// Differs from CT_0, where the weapon's random spread applies, a shield can
/// block the spell, and a resisted spell cannot be a critical.
pub fn calc_magic_dam(i: &MagicDam) -> f64 {
    let m_atk = i.m_atk * i.shots_mul;
    let unresisted = 91.0 * m_atk.sqrt() * i.power / i.m_def * i.pvp_dmg * i.attribute * i.pve_dmg;
    let damage = match i.resist {
        MagicResist::None => unresisted,
        MagicResist::Half => unresisted / 2.0,
        MagicResist::Full => 1.0,
    };
    if i.mcrit {
        damage * 4.0 * i.mcrit_dmg
    } else {
        damage
    }
}

/// Inputs of the two resist chances of a damage spell.
#[derive(Debug, Clone, Copy)]
pub struct MagicResistChance {
    pub target_level: i32,
    pub skill_magic_level: i32,
    pub target_wit_bonus: f64,
    pub caster_wit_bonus: f64,
    /// The caster wields a weapon above their grade.
    pub weapon_grade_penalty: bool,
}

impl MagicResistChance {
    /// Percent chance that the spell deals only 1 damage. With equal WIT this
    /// starts 19 levels above the skill (3 %) and reaches 80 % at 30.
    pub fn full_percent(&self) -> f64 {
        let base = if self.is_high_level_target() { -30.0 } else { -130.0 };
        self.percent(base, 0.0)
    }

    /// Percent chance that a spell which was not fully resisted deals half
    /// damage. With equal WIT: 5 % at a gap of 15, 40 % at 20.
    pub fn half_percent(&self, lowest_percent: f64) -> f64 {
        let base = if self.is_high_level_target() { 0.0 } else { -100.0 };
        self.percent(base, lowest_percent)
    }

    /// aCis has other numbers for targets from level 78 on: a level 74 spell is
    /// half resisted by a level 85 target in 29 % of the casts.
    fn is_high_level_target(&self) -> bool {
        self.target_level >= 78
    }

    fn percent(&self, base: f64, lowest_percent: f64) -> f64 {
        const HIGHEST_PERCENT: f64 = 95.0;
        let grade_penalty = if self.weapon_grade_penalty {
            160.0
        } else {
            0.0
        };
        let (percent_per_level, wit_exponent) = if self.is_high_level_target() {
            (2.64, 0.5)
        } else {
            (7.0, 2.0)
        };
        let level_gap = f64::from(self.target_level - self.skill_magic_level);
        let wit_ratio = (self.target_wit_bonus / self.caster_wit_bonus).powf(wit_exponent);
        ((percent_per_level * level_gap + base + grade_penalty) * wit_ratio)
            .min(HIGHEST_PERCENT)
            .max(lowest_percent)
    }
}

/// Percent chance to spoil a monster (official C4 `CSkillEffect_i_spoil`):
/// certain up to the skill's level, then 5 % less for every level the monster
/// is above it, and never below 5 %.
pub fn spoil_chance_percent(monster_level: i32, skill_magic_level: i32) -> i32 {
    let level_gap = (monster_level - skill_magic_level).max(0);
    (5 * (20 - level_gap)).max(5)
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

/// The chance of a magic critical before buffs, in per mille: 0.5 % × WIT
/// bonus as on official C4, with or without a weapon. CT_0 starts from 1 %.
pub fn base_magic_crit_per_mille(wit_bonus: f64) -> f64 {
    5.0 * wit_bonus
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

    fn dam(resist: MagicResist, mcrit: bool) -> MagicDam {
        MagicDam {
            m_atk: 100.0,
            m_def: 60.0,
            power: 12.0,
            shots_mul: 1.0,
            resist,
            mcrit,
            mcrit_dmg: 1.0,
            pvp_dmg: 1.0,
            attribute: 1.0,
            pve_dmg: 1.0,
        }
    }

    /// power 12, mAtk 100, mDef 60: 91·√100/60·12 = 182; a crit ×4.
    #[test]
    fn magic_dam_follows_the_official_formula() {
        let base = calc_magic_dam(&dam(MagicResist::None, false));
        assert!((base - 182.0).abs() < 1e-9);
        assert!((calc_magic_dam(&dam(MagicResist::None, true)) - 728.0).abs() < 1e-9);
        let mut bss = dam(MagicResist::None, false);
        bss.shots_mul = 4.0;
        assert!((calc_magic_dam(&bss) - 364.0).abs() < 1e-9);
    }

    #[test]
    fn a_resisted_spell_can_still_be_a_critical() {
        assert!((calc_magic_dam(&dam(MagicResist::Half, false)) - 91.0).abs() < 1e-9);
        assert!((calc_magic_dam(&dam(MagicResist::Half, true)) - 364.0).abs() < 1e-9);
        assert_eq!(calc_magic_dam(&dam(MagicResist::Full, false)), 1.0);
        assert_eq!(calc_magic_dam(&dam(MagicResist::Full, true)), 4.0);
    }

    #[test]
    fn the_resist_chances_grow_7_percent_a_level() {
        let at = |level_gap| MagicResistChance {
            target_level: level_gap + 10,
            skill_magic_level: 10,
            target_wit_bonus: 1.0,
            caster_wit_bonus: 1.0,
            weapon_grade_penalty: false,
        };
        assert_eq!(at(10).full_percent(), 0.0);
        assert_eq!(at(10).half_percent(1.0), 1.0);
        assert_eq!(at(10).half_percent(3.0), 3.0);
        assert_eq!(at(15).half_percent(1.0), 5.0);
        assert_eq!(at(20).full_percent(), 10.0);
        assert_eq!(at(20).half_percent(1.0), 40.0);
        assert_eq!(at(60).full_percent(), 95.0);

        let penalty = MagicResistChance {
            weapon_grade_penalty: true,
            ..at(0)
        };
        assert_eq!(penalty.full_percent(), 30.0);
        let twice_the_wit = MagicResistChance {
            target_wit_bonus: 2.0,
            ..at(20)
        };
        assert_eq!(twice_the_wit.full_percent(), 40.0);
        let high_level = MagicResistChance {
            target_level: 85,
            skill_magic_level: 74,
            ..at(0)
        };
        assert!((high_level.half_percent(1.0) - 29.04).abs() < 1e-9);
        assert_eq!(high_level.full_percent(), 0.0);
    }

    #[test]
    fn the_spoil_chance_drops_5_percent_a_level() {
        assert_eq!(spoil_chance_percent(30, 40), 100);
        assert_eq!(spoil_chance_percent(40, 40), 100);
        assert_eq!(spoil_chance_percent(45, 40), 75);
        assert_eq!(spoil_chance_percent(60, 40), 5);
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
