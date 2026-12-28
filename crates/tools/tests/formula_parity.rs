//! **Formula parity** — the port's combat maths against a literal
//! transcription of L2J Mobius CT_0 Interlude's, swept over an input grid
//! instead of spot-checked.
//!
//! A hand-computed case finds a wrong constant; it does not find a *missing
//! term*, because a term that is absent from both the port and the expected
//! value agrees with itself. This file compares two independent expressions:
//!
//! * [`java`] holds transcriptions written **from the CT_0 source**
//!   (`mechanics/stats/Formulas.java`, `IStatFunction.java`, the skill effect
//!   handlers), quoted above each one;
//! * the port side calls `model::formulas` exactly as the game does.
//!
//! Then it sweeps. A divergence anywhere in the grid fails with the inputs
//! that produced it.
//!
//! The damage of spells and the cast times follow the official C4 server
//! instead; [`c4`] holds their transcriptions. Physical skills and blows follow
//! aCis, see [`acis`].
//!
//! # What a failure here means
//!
//! The two expressions disagree and the Java side is the specification — read
//! the transcription, find which term differs, and fix the port. A deliberate
//! narrowing (a stat with no carrier on this dist, the `ClassBalanceConfig`
//! multiplier tables that are all 1) belongs in the sweep as a fixed input,
//! not as a tolerance.

use gameserver::data::item_data::kinds::{CrystalType, WeaponType};
use gameserver::model::components::stats::CombatStats;
use gameserver::model::formulas;
use gameserver::model::formulas::land_rate::{EffectSuccess, LandRateBounds};
use gameserver::model::formulas::magic::{MagicDam, MagicResist};
use gameserver::model::formulas::physical::CritDamage;
use gameserver::model::formulas::physical_skill::{BlowDam, PhysSkillDam};
use gameserver::model::movement::Position;
use gameserver::model::skill::Skill;
use gameserver::model::skill::target::OperateType;

/// The two rules that follow the official C4 server instead of CT_0,
/// transcribed from the decompiled `L2Server.exe`.
mod c4 {
    /// `CSkillEffect_i_m_attack` (0x7a8c20). `resist`: 0 = none, 1 = half,
    /// 2 = full.
    pub fn magic_dam(m_atk: f64, m_def: f64, power: f64, resist: u8, mcrit: bool) -> f64 {
        let mut damage = m_atk.sqrt() * power * 91.0 / m_def;
        if resist == 2 {
            damage = 1.0;
        } else if resist == 1 {
            damage *= 0.5;
        }
        if mcrit { damage * 4.0 } else { damage }
    }

    /// `CSkillAction2`: `(until the launch, from the launch to the effect,
    /// cool time)` in ms, the times of the data divided by one speed.
    pub fn cast_times(
        magic_type: i32,
        channeling: bool,
        hit_time: i32,
        cool_time: i32,
        shot: bool,
        m_atk_spd: i32,
        p_atk_spd: i32,
    ) -> (i32, i32, i32) {
        let mut speed = match magic_type {
            1 => m_atk_spd as f64 / 333.0,
            2 => 1.0,
            _ => p_atk_spd as f64 / 333.0,
        };
        if magic_type == 1 && shot {
            speed *= 1.4;
        }
        let at_speed = |ms: i32| (ms as f64 / speed).round() as i32;
        if hit_time == 0 && cool_time == 0 {
            return (0, 0, 0);
        }
        let total = if channeling {
            hit_time
        } else {
            at_speed(hit_time)
        };
        ((total - 500).max(0), 500, at_speed(cool_time))
    }
}

/// Transcriptions from aCis (`Formulas.java`), which physical skills and
/// blows follow.
mod acis {
    use super::Position;

    /// `getPhysicalSkillDamage`; `factors` is the product of its multipliers.
    pub fn phys_skill_dam(p_atk: f64, power: f64, defence: f64, factors: f64, crit: bool) -> f64 {
        let mut damage = ((p_atk + power) * factors) * 70.0 / defence;
        if crit {
            damage *= 2.0;
        }
        if damage < 0.0 {
            0.0
        } else if damage > 0.0 && damage < 1.0 {
            1.0
        } else {
            damage
        }
    }

    pub struct Blow {
        pub is_backstab: bool,
        pub p_atk: f64,
        pub power: f64,
        pub defence: f64,
        pub ss: bool,
        pub position: Position,
        /// `CRITICAL_DAMAGE`, `CRITICAL_DAMAGE_POS`, `DEFENCE_CRITICAL_DAMAGE`
        /// and `CRITICAL_DAMAGE_ADD`.
        pub crit: [f64; 4],
        /// `rndMul * weaponTraitMod * generalTraitMod * pvpMul`.
        pub factors: f64,
    }

    /// `getBlowDamage` and `getBackstabDamage`.
    pub fn blow_dam(i: &Blow) -> f64 {
        let mut attack_power = i.p_atk;
        let add_crit_power = i.crit[3] * 6.0;
        if i.ss {
            attack_power *= 2.0;
        }
        let crit_dam_pos_mul = (i.crit[1] - 1.0) / 2.0 + 1.0;
        let pos_mul = match i.position {
            Position::Front => 1.0,
            Position::Side => 1.05,
            Position::Back => 1.2,
        };
        let damage_base = (attack_power + i.power) * i.factors;
        let pos_bonus = damage_base * (pos_mul - 1.0);
        let add_ss_bonus = if i.is_backstab && i.ss {
            i.power / 2.0
        } else {
            0.0
        };
        let damage = ((damage_base + add_ss_bonus) * i.crit[0] * crit_dam_pos_mul * i.crit[2]
            + add_crit_power
            + pos_bonus)
            * 70.0
            / i.defence;
        damage.max(1.0)
    }

    /// `isBlowSuccess`, `getCriticalPositionBonus` and `getCriticalHeightBonus`,
    /// as the chance in percent. `blow_mul` is `BLOW_RATE`, `pos_stat` is
    /// `CRITICAL_RATE_POS`.
    #[allow(clippy::too_many_arguments)]
    pub fn blow_rate(
        is_backstab: bool,
        base_rate: f64,
        weapon_crit_rate: f64,
        dex_mul: f64,
        blow_mul: f64,
        pos_stat: f64,
        position: Position,
        height_diff: i32,
    ) -> f64 {
        let pos_mul = match position {
            Position::Side => 1.1 * pos_stat,
            Position::Back => 1.3 * pos_stat,
            Position::Front => pos_stat,
        };
        if is_backstab && pos_mul == 1.0 {
            return 3.0;
        }
        let height_mul = (f64::from(height_diff.clamp(-25, 25)) * 4.0 / 5.0 + 10.0) / 100.0 + 1.0;
        let chance_boost_mod = (100.0 + base_rate) / 100.0;
        let blow_rate =
            weapon_crit_rate * chance_boost_mod * dex_mul * blow_mul * pos_mul * height_mul;
        blow_rate.min(if is_backstab { 100.0 } else { 80.0 })
    }
}

/// Transcriptions of CT_0's expressions. Each function quotes the source it
/// came from; nothing here calls the port.
mod java {
    /// `Formulas.calcManaDam`:
    ///
    /// ```java
    /// mAtk *= bss ? 4 : sps ? 2 : 1;
    /// double damage = (Math.sqrt(mAtk) * skill.getPower(...) * (mp / 97)) / mDef;
    /// damage *= calcGeneralTraitBonus(attacker, target, skill.getTraitType(), false);
    /// if (target.isAttackable()) damage *= attacker.getStat().getValue(Stat.PVE_MAGICAL_DMG, 1);
    /// if (ALT_GAME_MAGICFAILURES && !calcMagicSuccess(...)) { if (attacker.isPlayer()) damage /= 2; }
    /// if (mcrit) damage *= 3;
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn mana_dam(
        m_atk: f64,
        m_def: f64,
        mp: f64,
        power: f64,
        shots: f64,
        failed: bool,
        mcrit: bool,
        trait_bonus: f64,
        pve: f64,
    ) -> f64 {
        let m_atk = m_atk * shots;
        let mut damage = (m_atk.sqrt() * power * (mp / 97.0)) / m_def;
        damage *= trait_bonus;
        damage *= pve;
        if failed {
            damage /= 2.0;
        }
        if mcrit {
            damage *= 3.0;
        }
        damage
    }

    /// `Formulas.calcCrit`:
    ///
    /// ```java
    /// rate = skill.getBaseCritRate() * 10 * BaseStat.STR.calcBonus(attacker);
    /// return (target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE, rate) + target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE_ADD, 0)) > Rnd.get(1000);
    /// ```
    ///
    /// `getValue(stat, base)` is `mul · base + add`; the `DEFENCE_CRITICAL_RATE`
    /// add is folded into `defence_add` with the `_ADD` stat.
    pub fn crit((base, str_bonus): (f64, f64), def_mul: f64, def_add: f64, roll: i32) -> bool {
        let rate = base * 10.0 * str_bonus;
        (def_mul * rate) + def_add > roll as f64
    }

    /// `Formulas.calcShldUse` from the rate onwards (`shldRate` already ×
    /// DEX bonus; `outOfArc` is the `degreeside` test):
    ///
    /// ```java
    /// if (shldRate <= 1e-6) return 0;
    /// if ((degreeside < 360) && (Math.abs(...) > (degreeside / 2))) return 0;
    /// if (bow) shldRate *= 1.3;
    /// if (crit) shldRate *= 3;
    /// if ((shldRate > 0) && ((100 - ALT_PERFECT_SHLD_BLOCK) < Rnd.get(100))) shldSuccess = SHIELD_DEFENSE_PERFECT_BLOCK;
    /// else if (shldRate > Rnd.get(100)) shldSuccess = SHIELD_DEFENSE_SUCCEED;
    /// ```
    #[allow(clippy::too_many_arguments)]
    /// `Formulas.calcMagicSuccess`:
    ///
    /// ```java
    /// final double lvlModifier = MathUtil.pow(1.3, target.getLevel() - level);
    /// final double resModifier = target.getStat().getValue(Stat.MAGIC_SUCCESS_RES, 1);
    /// final int rate = 100 - Math.round((float) (lvlModifier * resModifier));
    /// ```
    pub fn magic_success_rate(target_level: i32, level: i32, res: f64) -> i32 {
        let lvl_modifier = 1.3f64.powf((target_level - level) as f64);
        let product = (lvl_modifier * res) as f32;
        100 - (product + 0.5f32).floor() as i32
    }

    /// `Formulas.calcEffectSuccess` from `activateRate` onwards:
    ///
    /// ```java
    /// if ((activateRate == -1) || (activateRate > 99) || (basicProperty == BaseStat.NONE)) return true;
    /// if (magicLevel <= -1) magicLevel = target.getLevel() + 3;
    /// final double baseMod = ((((((magicLevel - target.getLevel()) + 3) * skill.getLvlBonusRate()) + activateRate) + 30.0) - targetBaseStat);
    /// final double buffDebuffMod = 1 + (target.getStat().getValue(isDebuff ? Stat.DEBUFF_VULN : Stat.BUFF_VULN, 1) / 100);
    /// final double rate = baseMod * elementMod * traitMod * mAtkMod * buffDebuffMod;
    /// final double finalRate = traitMod > 0 ? Math.clamp(rate, skill.getMinChance(), skill.getMaxChance()) : 0;
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn effect_rate(
        magic_level: i32,
        activate_rate: i32,
        lvl_bonus_rate: i32,
        has_basic_property: bool,
        target_level: i32,
        target_base_stat: i32,
        element_mod: f64,
        trait_mod: f64,
        vuln: f64,
        m_atk_mod: f64,
        min: f64,
        max: f64,
    ) -> f64 {
        if activate_rate == -1 || activate_rate > 99 || !has_basic_property {
            return 100.0;
        }
        let magic_level = if magic_level <= -1 {
            target_level + 3
        } else {
            magic_level
        };
        let base_mod = ((((((magic_level - target_level) + 3) * lvl_bonus_rate) + activate_rate)
            as f64)
            + 30.0)
            - target_base_stat as f64;
        let buff_debuff_mod = 1.0 + (vuln / 100.0);
        let rate = base_mod * element_mod * trait_mod * m_atk_mod * buff_debuff_mod;
        if trait_mod > 0.0 {
            rate.clamp(min, max)
        } else {
            0.0
        }
    }

    /// `calcEffectSuccess`'s `mAtkMod`:
    ///
    /// ```java
    /// if (attacker.isChargedShot(ShotType.BLESSED_SPIRITSHOTS)) val = mAtk * 3.0;
    /// val += mAtk;
    /// val = (Math.sqrt(val) / target.getMDef(null, null)) * 11.0;
    /// ```
    pub fn m_atk_mod(m_atk: f64, bss: bool, m_def: f64) -> f64 {
        let mut val = 0.0;
        if bss {
            val = m_atk * 3.0;
        }
        val += m_atk;
        (val.sqrt() / m_def) * 11.0
    }

    /// `Formulas.calcProbability`:
    ///
    /// ```java
    /// return Rnd.get(100) < ((((((skill.getMagicLevel() + baseChance) - target.getLevel()) + 30) - target.getINT()) * calcAttributeBonus(...)) * calcGeneralTraitBonus(...));
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn probability(
        magic_level: i32,
        base_chance: f64,
        target_level: i32,
        target_int: i32,
        attribute: f64,
        trait_mod: f64,
        roll: i32,
    ) -> bool {
        (roll as f64)
            < (((((magic_level as f64 + base_chance) - target_level as f64) + 30.0)
                - target_int as f64)
                * attribute)
                * trait_mod
    }

    /// `Formulas.calcMagicAffected` (gaussian passed in):
    ///
    /// ```java
    /// final double attack = 2 * actor.getMAtk() * calcGeneralTraitBonus(...);
    /// double d = (attack - defence) / (attack + defence);
    /// d += 0.5 * Rnd.nextGaussian();
    /// return d > 0;
    /// ```
    pub fn magic_affected(m_atk: f64, defence: f64, trait_bonus: f64, gaussian: f64) -> bool {
        let attack = 2.0 * m_atk * trait_bonus;
        let mut d = (attack - defence) / (attack + defence);
        d += 0.5 * gaussian;
        d > 0.0
    }

    /// `Formulas.calcAtkBreak` (cast branch applies):
    ///
    /// ```java
    /// init = 15;
    /// init += Math.sqrt(13 * dmg);
    /// init -= ((BaseStat.MEN.calcBonus(target) * 100) - 100);
    /// double rate = target.getStat().getValue(Stat.ATTACK_CANCEL, init);
    /// rate = Math.clamp(rate, 1, 99);
    /// return Rnd.get(100) < rate;
    /// ```
    pub fn atk_break(dmg: f64, men_bonus: f64, mul: f64, add: f64, roll: i32) -> bool {
        let mut init = 15.0;
        init += (13.0 * dmg).sqrt();
        init -= (men_bonus * 100.0) - 100.0;
        let rate = (mul * init + add).clamp(1.0, 99.0);
        (roll as f64) < rate
    }

    /// `Formulas.calcAttributeBonus`'s tail:
    ///
    /// ```java
    /// if (diff > 0) return Math.min(1.025 + (Math.sqrt(MathUtil.pow(diff, 3) / 2) * 0.0001), 1.25);
    /// else if (diff < 0) return Math.max(0.975 - (Math.sqrt(MathUtil.pow(-diff, 3) / 2) * 0.0001), 0.75);
    /// return 1;
    /// ```
    pub fn attribute_bonus(attack: i32, defence: i32) -> f64 {
        let diff = attack - defence;
        if diff > 0 {
            (1.025 + (((diff as f64).powi(3) / 2.0).sqrt() * 0.0001)).min(1.25)
        } else if diff < 0 {
            (0.975 - ((((-diff) as f64).powi(3) / 2.0).sqrt() * 0.0001)).max(0.75)
        } else {
            1.0
        }
    }

    /// `Formulas.calculateTimeBetweenAttacks`:
    /// `return Math.max(50, (int) (500000 / attackSpeed));`
    pub fn time_between_attacks(attack_speed: i32) -> i32 {
        50.max((500_000.0 / attack_speed as f64) as i32)
    }

    /// `Formulas.calculateReuseTime`:
    /// `return (int) ((weapon.getReuseDelay() * 333) / creature.getStat().getPAtkSpd());`
    pub fn reuse_time(reuse_delay: i32, p_atk_spd: i32) -> i32 {
        (reuse_delay * 333) / p_atk_spd
    }

    /// `IStatFunction.calcEnchantedItemBonus`, one item:
    ///
    /// ```java
    /// if (enchant > 3) { overenchant = enchant - 3; enchant = 3; }
    /// // armour: value += enchant + (3 * overenchant);
    /// // MAGIC_ATTACK: S (4, 8) / A,B,C (3, 6) / else (2, 4)
    /// // POWER_ATTACK: isTwoHanded = (bodyPart == LR_HAND) && (type != POLE)
    /// //   S: 2H bow (10, 20), 2H (6, 12), else (5, 10)
    /// //   A: 2H bow (8, 16),  2H (5, 10), else (4, 8)
    /// //   B, C: 2H bow (6, 12), 2H (4, 8), else (3, 6)
    /// //   default: bow (4, 8), else (2, 4)
    /// ```
    pub fn enchant_split(enchant_level: i32) -> (f64, f64) {
        let mut enchant = enchant_level;
        let mut overenchant = 0;
        if enchant > 3 {
            overenchant = enchant - 3;
            enchant = 3;
        }
        (enchant as f64, overenchant as f64)
    }

    pub fn enchant_def(enchant_level: i32) -> f64 {
        let (e, o) = enchant_split(enchant_level);
        e + (3.0 * o)
    }

    /// `grade` is `getCrystalTypePlus()` as 0 = none/D, 1 = C, 2 = B,
    /// 3 = A, 4 = S.
    pub fn enchant_m_atk(grade: u8, enchant_level: i32) -> f64 {
        let (e, o) = enchant_split(enchant_level);
        match grade {
            4 => (4.0 * e) + (8.0 * o),
            1..=3 => (3.0 * e) + (6.0 * o),
            _ => (2.0 * e) + (4.0 * o),
        }
    }

    pub fn enchant_p_atk(grade: u8, two_handed: bool, bow: bool, enchant_level: i32) -> f64 {
        let (e, o) = enchant_split(enchant_level);
        let (a, b) = match grade {
            4 => {
                if two_handed {
                    if bow { (10.0, 20.0) } else { (6.0, 12.0) }
                } else {
                    (5.0, 10.0)
                }
            }
            3 => {
                if two_handed {
                    if bow { (8.0, 16.0) } else { (5.0, 10.0) }
                } else {
                    (4.0, 8.0)
                }
            }
            1 | 2 => {
                if two_handed {
                    if bow { (6.0, 12.0) } else { (4.0, 8.0) }
                } else {
                    (3.0, 6.0)
                }
            }
            _ => {
                if bow {
                    (4.0, 8.0)
                } else {
                    (2.0, 4.0)
                }
            }
        };
        (a * e) + (b * o)
    }

    /// `Creature.getRandomDamageMultiplier`:
    /// `return (1 + ((double) Rnd.get(0 - random, random) / 100));`
    pub fn random_damage_multiplier(roll: i32) -> f64 {
        1.0 + (roll as f64 / 100.0)
    }
}

const POSITIONS: [Position; 3] = [Position::Front, Position::Side, Position::Back];
const ROLLS_100: &[i32] = &[0, 1, 10, 24, 25, 50, 75, 89, 90, 98, 99];
const ROLLS_1000: &[i32] = &[0, 1, 99, 100, 199, 200, 500, 800, 801, 979, 980, 981, 999];

fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn magic_damage_matches_c4_across_the_grid() {
    let resists = [
        (MagicResist::None, 0u8),
        (MagicResist::Half, 1),
        (MagicResist::Full, 2),
    ];
    let mut cases = 0usize;
    for &m_atk in &[1.0, 200.0, 1_500.0] {
        for &m_def in &[1.0, 150.0, 900.0] {
            for &power in &[0.0, 12.0, 90.0] {
                for &shots_mul in &[1.0, 2.0, 4.0] {
                    for &(resist, code) in &resists {
                        for &mcrit in &[false, true] {
                            let ours = formulas::magic::calc_magic_dam(&MagicDam {
                                m_atk,
                                m_def,
                                power,
                                shots_mul,
                                resist,
                                mcrit,
                                mcrit_dmg: 1.0,
                                pvp_dmg: 1.0,
                                attribute: 1.0,
                                pve_dmg: 1.0,
                            });
                            let theirs =
                                c4::magic_dam(m_atk * shots_mul, m_def, power, code, mcrit);
                            assert!(
                                same(ours, theirs),
                                "mAtk {m_atk}, mDef {m_def}, power {power}, shots {shots_mul}, \
                                 {resist:?}, mcrit {mcrit}: {ours} vs {theirs}"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 400, "the grid collapsed to {cases} cases");
}

#[test]
fn mana_damage_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &m_atk in &[1.0, 300.0, 2_000.0] {
        for &m_def in &[1.0, 200.0, 1_000.0] {
            for &mp in &[0.0, 500.0, 3_000.0] {
                for &power in &[1.0, 40.0] {
                    for &shots in &[1.0, 2.0, 4.0] {
                        for &failed in &[false, true] {
                            for &mcrit in &[false, true] {
                                for &(trait_bonus, pve) in &[(1.0, 1.0), (0.4, 1.2)] {
                                    let ours = formulas::magic::calc_mana_dam(
                                        m_atk,
                                        m_def,
                                        mp,
                                        power,
                                        shots,
                                        failed,
                                        mcrit,
                                        trait_bonus,
                                        pve,
                                    );
                                    let theirs = java::mana_dam(
                                        m_atk,
                                        m_def,
                                        mp,
                                        power,
                                        shots,
                                        failed,
                                        mcrit,
                                        trait_bonus,
                                        pve,
                                    );
                                    assert!(same(ours, theirs), "calcManaDam diverged");
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn blow_damage_matches_acis_across_the_grid() {
    let mut cases = 0usize;
    for &is_backstab in &[false, true] {
        for &p_atk in &[1.0, 500.0, 3_000.0] {
            for &power in &[0.0, 600.0, 4_000.0] {
                for &defence in &[1.0, 300.0, 2_000.0] {
                    for &ss in &[false, true] {
                        for &position in &POSITIONS {
                            for &crit in &[[1.0, 1.0, 1.0, 0.0], [1.3, 1.6, 0.7, 150.0]] {
                                for &factors in &[1.0, 0.95, 1.2, 0.0] {
                                    let ours =
                                        formulas::physical_skill::calc_blow_damage(&BlowDam {
                                            p_atk,
                                            power,
                                            defence,
                                            ss,
                                            position,
                                            cd: CritDamage {
                                                crit_dmg: crit[0],
                                                position_mul: crit[1],
                                                defence_crit_dmg: crit[2],
                                                crit_dmg_add: crit[3],
                                                defence_crit_dmg_add: 0.0,
                                            },
                                            other_mul: factors,
                                            is_backstab,
                                        });
                                    let theirs = acis::blow_dam(&acis::Blow {
                                        is_backstab,
                                        p_atk,
                                        power,
                                        defence,
                                        ss,
                                        position,
                                        crit,
                                        factors,
                                    });
                                    assert!(same(ours, theirs), "{ours} vs {theirs}");
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn physical_skill_damage_matches_acis_across_the_grid() {
    let mut cases = 0usize;
    for &p_atk in &[1.0, 700.0, 3_500.0] {
        for &power in &[0.0, 369.0, 2_000.0] {
            for &defence in &[1.0, 400.0, 2_000.0] {
                for &soulshot_mul in &[1.0, 2.0, 2.04] {
                    for &(random_mul, other_mul) in &[(1.0, 1.0), (0.9, 1.25), (1.1, 0.0)] {
                        for &crit in &[false, true] {
                            let ours =
                                formulas::physical_skill::calc_phys_skill_dam(&PhysSkillDam {
                                    p_atk,
                                    power,
                                    defence,
                                    soulshot_mul,
                                    crit,
                                    random_mul,
                                    other_mul,
                                });
                            let factors = soulshot_mul * random_mul * other_mul;
                            let theirs = acis::phys_skill_dam(p_atk, power, defence, factors, crit);
                            assert!(same(ours, theirs), "{ours} vs {theirs}");
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 400, "the grid collapsed to {cases} cases");
}

#[test]
fn skill_crit_rolls_match_java_across_the_grid() {
    let mut cases = 0usize;
    for &skill in &[(5.0, 1.0), (15.0, 1.4), (30.0, 0.8)] {
        for &(def_mul, def_add) in &[(1.0, 0.0), (0.7, 0.0), (1.0, -50.0), (0.85, 20.0)] {
            for &roll in ROLLS_1000 {
                let rate = formulas::physical::skill_crit_rate(skill.0, skill.1);
                assert_eq!(
                    formulas::physical::calc_crit(rate, def_mul, def_add, roll),
                    java::crit(skill, def_mul, def_add, roll),
                    "calcCrit diverged"
                );
                cases += 1;
            }
        }
    }
    assert!(
        cases >= 12 * ROLLS_1000.len(),
        "the grid collapsed to {cases} cases"
    );
}

#[test]
fn blow_chance_matches_acis_across_the_grid() {
    let mut cases = 0usize;
    for &is_backstab in &[false, true] {
        for &chance_bonus in &[150.0, 200.0, 400.0] {
            for &weapon in &[4.0, 8.0, 12.0] {
                for &dex in &[0.8, 1.0, 1.6] {
                    for &position in &POSITIONS {
                        for &(blow_mul, pos_stat) in &[(1.0, 1.0), (1.2, 1.3), (1.0, 0.7)] {
                            for &height in &[-300, -25, 0, 10, 300] {
                                let ours = formulas::physical_skill::BlowChance {
                                    weapon_critical_percent: weapon,
                                    chance_bonus,
                                    dex_bonus: dex,
                                    blow_rate_mul: blow_mul,
                                    position_buff_mul: pos_stat,
                                    position,
                                    height_above_target: height,
                                    is_backstab,
                                }
                                .percent();
                                let theirs = acis::blow_rate(
                                    is_backstab,
                                    chance_bonus,
                                    weapon,
                                    dex,
                                    blow_mul,
                                    pos_stat,
                                    position,
                                    height,
                                );
                                assert!(same(ours, theirs), "{ours} vs {theirs}");
                                cases += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

/// The shield roll deliberately follows the official C4 server, not CT_0's
/// `calcShldUse` (see `docs/PURE_INTERLUDE.md`, "Shield block"), so it is
/// checked against a transcription of `CAttackAction::CheckShieldDefense`.
#[test]
fn shield_use_matches_the_official_rule_across_the_grid() {
    use formulas::physical::ShieldAttack;
    let mut cases = 0usize;
    let attacks = [
        ShieldAttack::AutoAttack {
            bow: false,
            crit: false,
        },
        ShieldAttack::AutoAttack {
            bow: true,
            crit: false,
        },
        ShieldAttack::AutoAttack {
            bow: false,
            crit: true,
        },
        ShieldAttack::AutoAttack {
            bow: true,
            crit: true,
        },
        ShieldAttack::Blow,
        ShieldAttack::Skill,
    ];
    for &rate in &[0.0, 1e-7, 10.0, 20.0, 45.0] {
        for &attack in &attacks {
            for &out_of_arc in &[false, true] {
                for &dex_bonus in &[0.85, 1.0, 1.2, 1.72] {
                    for &block_roll in &[0.0, 9.99, 10.0, 29.99, 59.99, 99.99] {
                        for &perfect_roll in &[0.0, 1.7, 2.0, 2.4, 3.44, 50.0] {
                            assert_eq!(
                                formulas::physical::calc_shield_use(
                                    rate,
                                    attack,
                                    out_of_arc,
                                    dex_bonus,
                                    block_roll,
                                    perfect_roll
                                ),
                                official::shield_use(
                                    rate,
                                    attack,
                                    out_of_arc,
                                    dex_bonus,
                                    block_roll,
                                    perfect_roll
                                ),
                                "shield roll diverged"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 5_000, "the grid collapsed to {cases} cases");
}

/// Transcriptions of the official C4 server's rules, for the formulas that
/// follow it rather than CT_0.
mod official {
    use super::formulas::physical::ShieldAttack;

    /// `CAttackAction::CheckShieldDefense` / `CCreature::IsShieldDefend`:
    /// block when the 0..100 roll is under the rate (×3 bow and ×3 crit on an
    /// auto-attack, ×3 on a fatal blow), then perfect when a second roll is at
    /// most `DEX bonus × 2`.
    pub fn shield_use(
        rate: f64,
        attack: ShieldAttack,
        out_of_arc: bool,
        dex_bonus: f64,
        block_roll: f64,
        perfect_roll: f64,
    ) -> u8 {
        if rate <= 1e-6 || out_of_arc {
            return 0;
        }
        let multiplier = match attack {
            ShieldAttack::AutoAttack { bow, crit } => {
                (if bow { 3.0 } else { 1.0 }) * (if crit { 3.0 } else { 1.0 })
            }
            ShieldAttack::Blow => 3.0,
            ShieldAttack::Skill => 1.0,
        };
        if block_roll >= rate * multiplier {
            0
        } else if perfect_roll <= dex_bonus * 2.0 {
            2
        } else {
            1
        }
    }
}

#[test]
fn magic_success_and_affected_match_java_across_the_grid() {
    let mut cases = 0usize;
    for &target_level in &[1, 20, 40, 60, 80, 85] {
        for &level in &[1, 20, 40, 58, 80] {
            for &res in &[1.0, 0.5, 1.3, 2.0] {
                assert_eq!(
                    formulas::magic::calc_magic_success_rate(target_level, level, res),
                    java::magic_success_rate(target_level, level, res),
                    "calcMagicSuccess diverged — tLvl {target_level}, lvl {level}, res {res}"
                );
                cases += 1;
            }
        }
    }
    for &m_atk in &[1.0, 100.0, 1_000.0] {
        for &defence in &[0.0, 50.0, 400.0, 3_000.0] {
            for &trait_bonus in &[1.0, 0.5, 0.05] {
                for &gaussian in &[-3.0, -1.0, -0.2, 0.0, 0.2, 1.0, 3.0] {
                    assert_eq!(
                        formulas::magic::calc_magic_affected(m_atk, defence, trait_bonus, gaussian),
                        java::magic_affected(m_atk, defence, trait_bonus, gaussian),
                        "calcMagicAffected diverged"
                    );
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 300, "the grid collapsed to {cases} cases");
}

#[test]
fn effect_land_rate_matches_java_with_the_level_gap_capped() {
    let mut cases = 0usize;
    for &magic_level in &[-1, 0, 20, 40, 66, 80] {
        // Above 99 the port follows the official server, which still rolls.
        for &activate_rate in &[-1, 0, 30, 60, 99] {
            for &lvl_bonus_rate in &[0, 1, 2, 30] {
                for &has_basic_property in &[false, true] {
                    for &target_level in &[1, 40, 80] {
                        for &target_base_stat in &[0, 21, 40] {
                            for &(element_mod, trait_mod, vuln, m_atk_mod) in &[
                                (1.0, 1.0, 1.0, 1.0),
                                (1.1, 0.7, -30.0, 2.5),
                                (0.9, 0.0, 1.0, 1.0),
                            ] {
                                for &(min, max) in &[(0.0, 25.0), (10.0, 90.0)] {
                                    let ours = formulas::land_rate::calc_effect_land_rate(
                                        &EffectSuccess {
                                            magic_level,
                                            activate_rate,
                                            lvl_bonus_rate,
                                            has_basic_property,
                                            target_level,
                                            target_base_stat,
                                            element_mod,
                                            trait_mod,
                                            vuln,
                                            m_atk_mod,
                                            bounds: LandRateBounds { min, max },
                                        },
                                    );
                                    // The official server caps the level-gap term at
                                    // 0 (see `calc_effect_land_rate`); where Java's term
                                    // is positive, compare with the term dropped.
                                    let effective_level = if magic_level <= -1 {
                                        target_level + 3
                                    } else {
                                        magic_level
                                    };
                                    let capped_bonus_rate =
                                        if effective_level - target_level + 3 > 0 {
                                            0
                                        } else {
                                            lvl_bonus_rate
                                        };
                                    let theirs = java::effect_rate(
                                        magic_level,
                                        activate_rate,
                                        capped_bonus_rate,
                                        has_basic_property,
                                        target_level,
                                        target_base_stat,
                                        element_mod,
                                        trait_mod,
                                        vuln,
                                        m_atk_mod,
                                        min,
                                        max,
                                    );
                                    assert!(
                                        same(ours, theirs),
                                        "calcEffectSuccess diverged — mLvl {magic_level}, rate \
                                         {activate_rate}, tLvl {target_level}: {ours} vs {theirs}"
                                    );
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for &m_atk in &[1.0, 300.0, 2_500.0] {
        for &bss in &[false, true] {
            for &m_def in &[1.0, 200.0, 1_500.0] {
                assert!(same(
                    formulas::land_rate::effect_m_atk_mod(m_atk, if bss { 4.0 } else { 1.0 }, m_def),
                    java::m_atk_mod(m_atk, bss, m_def)
                ));
                cases += 1;
            }
        }
    }
    assert!(cases > 5_000, "the grid collapsed to {cases} cases");
}

#[test]
fn probability_rolls_match_java_across_the_grid() {
    let mut cases = 0usize;
    for &magic_level in &[1, 30, 60, 80] {
        for &base_chance in &[0, 20, 80] {
            for &target_level in &[1, 40, 80] {
                for &target_int in &[10, 21, 41] {
                    for &(attribute, trait_mod) in &[(1.0, 1.0), (1.25, 0.5), (0.75, 0.0)] {
                        for &roll in ROLLS_100 {
                            assert_eq!(
                                formulas::magic::calc_probability(
                                    magic_level,
                                    base_chance,
                                    target_level,
                                    target_int,
                                    attribute,
                                    trait_mod,
                                    roll
                                ),
                                java::probability(
                                    magic_level,
                                    base_chance as f64,
                                    target_level,
                                    target_int,
                                    attribute,
                                    trait_mod,
                                    roll
                                ),
                                "calcProbability diverged"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(cases > 3_000, "the grid collapsed to {cases} cases");
}

#[test]
fn atk_break_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &dmg in &[0.0, 1.0, 50.0, 500.0, 5_000.0, 50_000.0] {
        for &men_bonus in &[0.7, 1.0, 1.18, 1.5] {
            for &(mul, add) in &[(1.0, 0.0), (0.5, 0.0), (1.4, 30.0), (1.0, -20.0)] {
                for &roll in ROLLS_100 {
                    assert_eq!(
                        formulas::progression::calc_atk_break(dmg, men_bonus, roll, add, mul, true),
                        java::atk_break(dmg, men_bonus, mul, add, roll),
                        "calcAtkBreak diverged — dmg {dmg}, men {men_bonus}, x{mul}+{add}, roll \
                         {roll}"
                    );
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn attribute_bonuses_match_java_across_the_band() {
    for attack in (-50..=400).step_by(7) {
        for defence in (-50..=400).step_by(11) {
            assert!(same(
                formulas::land_rate::calc_attribute_bonus(attack as f64, defence as f64),
                java::attribute_bonus(attack, defence)
            ));
        }
    }
}

#[test]
fn timing_formulas_match_their_source_across_the_grid() {
    let mut cases = 0usize;
    for &magic_type in &[0, 1, 2, 3] {
        for &channeling in &[false, true] {
            for &hit_time in &[0, 200, 500, 1_080, 4_000] {
                for &cool_time in &[0, 300, 720] {
                    for &shot in &[false, true] {
                        for &spd in &[1, 120, 333, 700, 1_500] {
                            let combat = CombatStats {
                                m_atk_spd: spd,
                                p_atk_spd: spd + 13,
                                ..Default::default()
                            };
                            let skill = Skill {
                                magic_type,
                                hit_time,
                                cool_time,
                                operate_type: if channeling {
                                    OperateType::Channeling
                                } else {
                                    OperateType::Active
                                },
                                channeling_skill_id: if channeling { 1_000 } else { 0 },
                                ..Default::default()
                            };
                            assert_eq!(
                                formulas::timing::calc_cast_times(&combat, &skill, shot),
                                c4::cast_times(
                                    magic_type,
                                    channeling,
                                    hit_time,
                                    cool_time,
                                    shot,
                                    spd,
                                    spd + 13
                                ),
                                "the cast times diverged — magicType {magic_type}, channeling \
                                 {channeling}, hit {hit_time}, cool {cool_time}, shot {shot}, \
                                 spd {spd}"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    for &spd in &[1, 100, 333, 1_000, 9_999, 20_000] {
        assert_eq!(
            formulas::timing::calculate_time_between_attacks(spd),
            java::time_between_attacks(spd)
        );
        for &reuse in &[0, 820, 1_500] {
            assert_eq!(
                formulas::timing::calculate_reuse_time(reuse, spd),
                java::reuse_time(reuse, spd)
            );
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn enchant_bonus_tables_match_java_across_the_grid() {
    use gameserver::data::item_data::{SLOT_LR_HAND, SLOT_R_HAND};
    use gameserver::model::enchant_bonus::{
        enchant_def_bonus, enchant_m_atk_bonus, enchant_p_atk_bonus,
    };

    // `getCrystalTypePlus()`: S80/S84 fold onto S.
    let grades = [
        (CrystalType::None, 0u8),
        (CrystalType::D, 0),
        (CrystalType::C, 1),
        (CrystalType::B, 2),
        (CrystalType::A, 3),
        (CrystalType::S, 4),
        (CrystalType::S80, 4),
        (CrystalType::S84, 4),
    ];
    let shapes = [
        (SLOT_R_HAND, WeaponType::Sword),
        (SLOT_LR_HAND, WeaponType::Sword),
        (SLOT_LR_HAND, WeaponType::Pole),
        (SLOT_LR_HAND, WeaponType::Bow),
        (SLOT_R_HAND, WeaponType::Bow),
    ];
    let mut cases = 0usize;
    for enchant in 0..=20 {
        assert_eq!(enchant_def_bonus(enchant), java::enchant_def(enchant));
        for &(grade, code) in &grades {
            assert_eq!(
                enchant_m_atk_bonus(grade, enchant),
                java::enchant_m_atk(code, enchant),
                "mAtk enchant bonus diverged — {grade:?} +{enchant}"
            );
            for &(body_part, weapon_type) in &shapes {
                let two_handed = body_part == SLOT_LR_HAND && weapon_type != WeaponType::Pole;
                assert_eq!(
                    enchant_p_atk_bonus(grade, body_part, weapon_type, enchant),
                    java::enchant_p_atk(code, two_handed, weapon_type == WeaponType::Bow, enchant),
                    "pAtk enchant bonus diverged — {grade:?} +{enchant}, {weapon_type:?}"
                );
                cases += 1;
            }
        }
    }
    assert!(cases > 500, "the grid collapsed to {cases} cases");
}

#[test]
fn random_damage_multiplier_matches_java_across_the_band() {
    for roll in -20..=20 {
        assert!(same(
            formulas::physical::random_damage_multiplier(roll),
            java::random_damage_multiplier(roll)
        ));
    }
}
