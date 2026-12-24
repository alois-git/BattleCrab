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
use gameserver::model::formulas::heal::HealCaster;
use gameserver::model::formulas::land_rate::{EffectSuccess, LandRateBounds};
use gameserver::model::formulas::magic::{MagicDam, MagicFailure};
use gameserver::model::formulas::physical::{BlowDam, CritDamage, EnergyDam, PhysDam};
use gameserver::model::movement::Position;
use gameserver::model::skill::Skill;
use gameserver::model::skill::target::OperateType;

/// Transcriptions of CT_0's expressions. Each function quotes the source it
/// came from; nothing here calls the port.
mod java {
    use super::Position;

    /// `attacker.isBehind(target) ? 1.2 : attacker.isInFrontOf(target) ? 1 : 1.1`
    pub fn proximity(position: Position) -> f64 {
        match position {
            Position::Back => 1.2,
            Position::Front => 1.0,
            Position::Side => 1.1,
        }
    }

    /// `Formulas.calcPhysDam` (shield and `ClassBalanceConfig` terms folded
    /// out — the caller adds sDef to `defence`; the tables are all 1):
    ///
    /// ```java
    /// final int ssBoost = ss ? 2 : 1;
    /// if (skill == null) damage *= ssBoost;
    /// else if (skill.isSoulshotPowerBoost()) damage = (damage + skill.getPower(...)) * ssBoost;
    /// else damage = (damage * ssBoost) + skill.getPower(...);
    /// if (crit) {
    ///     damage = 2 * attacker.getStat().getValue(Stat.CRITICAL_DAMAGE, 1) * attacker.getStat().getPositionTypeValue(Stat.CRITICAL_DAMAGE, ...) * target.getStat().getValue(Stat.DEFENCE_CRITICAL_DAMAGE, 1) * ((76 * damage * proximityBonus) / defence);
    ///     damage += ((attacker.getStat().getValue(Stat.CRITICAL_DAMAGE_ADD, 0) * 77) / defence);
    ///     damage += target.getStat().getValue(Stat.DEFENCE_CRITICAL_DAMAGE_ADD, 0);
    /// } else damage = (76 * damage * proximityBonus) / defence;
    /// damage *= calcAttackTraitBonus(attacker, target);
    /// damage *= attacker.getRandomDamageMultiplier();
    /// if ((damage > 0) && (damage < 1)) damage = 1; else if (damage < 0) damage = 0;
    /// if (isPvP) damage *= attacker.getStat().getValue(skill == null ? Stat.PVP_PHYSICAL_DMG : Stat.PVP_PHYS_SKILL_DMG, 1);
    /// if (skill != null) damage = attacker.getStat().getValue(Stat.PHYSICAL_SKILL_POWER, damage);
    /// damage *= calcAttributeBonus(attacker, target, skill);
    /// if (target.isAttackable()) damage *= attacker.getStat().getValue(Stat.PVE_..._DMG, 1);
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn phys_dam(
        p_atk: f64,
        defence: f64,
        power: Option<f64>,
        soulshot_power_boost: bool,
        ss: bool,
        crit: bool,
        position: Position,
        crit_dmg: f64,
        crit_dmg_pos: f64,
        def_crit_dmg: f64,
        crit_dmg_add: f64,
        def_crit_dmg_add: f64,
        attack_trait: f64,
        random: f64,
        pvp: f64,
        skill_power: (f64, f64),
        attribute: f64,
        pve: f64,
    ) -> f64 {
        let proximity_bonus = proximity(position);
        let mut damage = p_atk;
        let ss_boost = if ss { 2.0 } else { 1.0 };
        match power {
            None => damage *= ss_boost,
            Some(p) if soulshot_power_boost => damage = (damage + p) * ss_boost,
            Some(p) => damage = (damage * ss_boost) + p,
        }
        if crit {
            damage = 2.0
                * crit_dmg
                * crit_dmg_pos
                * def_crit_dmg
                * ((76.0 * damage * proximity_bonus) / defence);
            damage += (crit_dmg_add * 77.0) / defence;
            damage += def_crit_dmg_add;
        } else {
            damage = (76.0 * damage * proximity_bonus) / defence;
        }
        damage *= attack_trait;
        damage *= random;
        if damage > 0.0 && damage < 1.0 {
            damage = 1.0;
        } else if damage < 0.0 {
            damage = 0.0;
        }
        damage *= pvp;
        if power.is_some() {
            damage = skill_power.0 * damage + skill_power.1;
        }
        damage *= attribute;
        damage *= pve;
        damage
    }

    /// `Formulas.calcMagicDam`:
    ///
    /// ```java
    /// mAtk *= bss ? 4 : sps ? 2 : 1;
    /// double damage = ((91 * Math.sqrt(mAtk)) / mDef) * skill.getPower(...);
    /// if (ALT_GAME_MAGICFAILURES && !calcMagicSuccess(...)) {
    ///     if (attacker.isPlayer()) {
    ///         if (calcMagicSuccess(...) && ((target.getLevel() - attacker.getLevel()) <= 9)) damage /= 2;
    ///         else damage = 1;
    ///     }
    /// } else if (mcrit) { damage *= 4; damage *= attacker.getStat().getValue(Stat.MAGIC_CRIT_DMG, 1); }
    /// damage *= attacker.getRandomDamageMultiplier();
    /// if (isPvP) damage *= attacker.getStat().getValue(stat, 1);
    /// damage *= calcAttributeBonus(attacker, target, skill);
    /// if (target.isAttackable()) damage *= attacker.getStat().getValue(Stat.PVE_MAGICAL_DMG, 1);
    /// ```
    ///
    /// `failure`: 0 = succeeded, 1 = player half, 2 = player resisted,
    /// 3 = failed but not a player caster (damage untouched, no crit).
    #[allow(clippy::too_many_arguments)]
    pub fn magic_dam(
        m_atk: f64,
        m_def: f64,
        power: f64,
        sps: bool,
        bss: bool,
        failure: u8,
        mcrit: bool,
        mcrit_dmg: f64,
        random: f64,
        pvp: f64,
        attribute: f64,
        pve: f64,
    ) -> f64 {
        let m_atk = m_atk
            * if bss {
                4.0
            } else if sps {
                2.0
            } else {
                1.0
            };
        let mut damage = ((91.0 * m_atk.sqrt()) / m_def) * power;
        if failure != 0 {
            if failure == 1 {
                damage /= 2.0;
            } else if failure == 2 {
                damage = 1.0;
            }
        } else if mcrit {
            damage *= 4.0;
            damage *= mcrit_dmg;
        }
        damage *= random;
        damage *= pvp;
        damage *= attribute;
        damage *= pve;
        damage
    }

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

    /// `Formulas.calcBlowDamage` (FatalBlow) / `calcBackstabDamage` (Backstab):
    ///
    /// ```java
    /// final double ssboost = ss ? 1.458 : 1;
    /// // calcBlowDamage:
    /// final double baseMod = ((77 * (power + (attacker.getPAtk() * ssboost))) / defence);
    /// // calcBackstabDamage:
    /// final double baseMod = ((77 * (skill.getPower(isPvP, isPvE) + attacker.getPAtk())) / defence) * ssboost;
    /// final double criticalMod = (attacker.getStat().getValue(Stat.CRITICAL_DAMAGE, 1));
    /// final double criticalModPos = (((attacker.getStat().getPositionTypeValue(Stat.CRITICAL_DAMAGE, ...) - 1) / 2) + 1);
    /// final double criticalVulnMod = (target.getStat().getValue(Stat.DEFENCE_CRITICAL_DAMAGE, 1));
    /// final double criticalAddMod = ((attacker.getStat().getValue(Stat.CRITICAL_DAMAGE_ADD, 0) * 6.1 * 77) / defence);
    /// final double criticalAddVuln = target.getStat().getValue(Stat.DEFENCE_CRITICAL_DAMAGE_ADD, 0);
    /// damage = (baseMod * criticalMod * criticalModPos * criticalVulnMod * proximityBonus * pvpBonus) + criticalAddMod + criticalAddVuln;
    /// damage *= weaponTraitMod;   // calcBlowDamage only
    /// damage *= generalTraitMod;
    /// damage *= attributeMod;
    /// damage *= weaponMod;        // getRandomDamageMultiplier
    /// return Math.max(damage, 1);
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn blow_dam(
        backstab: bool,
        p_atk: f64,
        power: f64,
        defence: f64,
        ss: bool,
        position: Position,
        crit_dmg: f64,
        crit_dmg_pos: f64,
        def_crit_dmg: f64,
        crit_dmg_add: f64,
        def_crit_dmg_add: f64,
        pvp_bonus: f64,
        weapon_trait: f64,
        general_trait: f64,
        attribute: f64,
        random: f64,
    ) -> f64 {
        let ssboost = if ss { 1.458 } else { 1.0 };
        let base_mod = if backstab {
            ((77.0 * (power + p_atk)) / defence) * ssboost
        } else {
            (77.0 * (power + (p_atk * ssboost))) / defence
        };
        let critical_mod_pos = ((crit_dmg_pos - 1.0) / 2.0) + 1.0;
        let critical_add_mod = (crit_dmg_add * 6.1 * 77.0) / defence;
        let mut damage = (base_mod
            * crit_dmg
            * critical_mod_pos
            * def_crit_dmg
            * proximity(position)
            * pvp_bonus)
            + critical_add_mod
            + def_crit_dmg_add;
        if !backstab {
            damage *= weapon_trait;
        }
        damage *= general_trait;
        damage *= attribute;
        damage *= random;
        damage.max(1.0)
    }

    /// `EnergyDamage.instant` (`ClassBalanceConfig` folded out):
    ///
    /// ```java
    /// attack += _power; attack *= ssBoost; attack *= energyChargesBoost; attack *= weaponTypeBoost; // 70 bow, 77 else
    /// if (effected.isPlayer()) defence *= effected.getStat().getValue(Stat.PVP_PHYS_SKILL_DEF, 1.0);
    /// damage = attack / defence;
    /// damage *= damageMultiplier;
    /// if (effected.isPlayer()) {
    ///     damage *= attacker.getStat().getValue(Stat.PVP_PHYS_SKILL_DMG, 1.0);
    ///     damage = attacker.getStat().getValue(Stat.PHYSICAL_SKILL_POWER, damage);
    /// }
    /// if (critical) damage *= 2;
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn energy_dam(
        p_atk: f64,
        power: f64,
        defence: f64,
        ss: bool,
        charges_boost: f64,
        bow: bool,
        damage_multiplier: f64,
        player_target: Option<(f64, (f64, f64))>,
        crit: bool,
    ) -> f64 {
        let mut attack = p_atk;
        attack += power;
        attack *= if ss { 2.0 } else { 1.0 };
        attack *= charges_boost;
        attack *= if bow { 70.0 } else { 77.0 };
        let mut damage = attack / defence;
        damage *= damage_multiplier;
        if let Some((pvp, (mul, add))) = player_target {
            damage *= pvp;
            damage = mul * damage + add;
        }
        if crit {
            damage *= 2.0;
        }
        damage
    }

    /// `Formulas.calcHitMiss`:
    ///
    /// ```java
    /// int chance = (80 + (2 * (attacker.getAccuracy() - target.getEvasionRate()))) * 10;
    /// chance *= HitConditionBonusData.getInstance().getConditionBonus(attacker, target);
    /// chance = Math.max(chance, 200);
    /// chance = Math.min(chance, 980);
    /// return chance < Rnd.get(1000);
    /// ```
    pub fn hit_miss(accuracy: i32, evasion: i32, condition_bonus: f64, roll: i32) -> bool {
        let mut chance: i32 = (80 + (2 * (accuracy - evasion))) * 10;
        chance = (chance as f64 * condition_bonus) as i32;
        chance = chance.max(200);
        chance = chance.min(980);
        chance < roll
    }

    /// `Formulas.calcCrit`:
    ///
    /// ```java
    /// if (skill != null) rate = skill.getBaseCritRate() * 10 * BaseStat.STR.calcBonus(attacker);
    /// else rate = attacker.getStat().getCriticalHit() * attacker.getStat().getPositionTypeValue(Stat.CRITICAL_RATE, ...);
    /// return (target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE, rate) + target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE_ADD, 0)) > Rnd.get(1000);
    /// ```
    ///
    /// `getValue(stat, base)` is `mul · base + add`; the `DEFENCE_CRITICAL_RATE`
    /// add is folded into `defence_add` with the `_ADD` stat.
    pub fn crit(
        skill_base_crit: Option<(f64, f64)>,
        crit_hit: f64,
        pos_mul: f64,
        def_mul: f64,
        def_add: f64,
        roll: i32,
    ) -> bool {
        let rate = match skill_base_crit {
            Some((base, str_bonus)) => base * 10.0 * str_bonus,
            None => crit_hit * pos_mul,
        };
        (def_mul * rate) + def_add > roll as f64
    }

    /// `Formulas.calcBlowSuccess`:
    ///
    /// ```java
    /// final double sideMod = (creature.isInFrontOf(target)) ? 1 : (creature.isBehind(target)) ? 2 : 1.5;
    /// final double baseRate = blowChance * dexMod * sideMod;
    /// final double rate = creature.getStat().getValue(Stat.BLOW_RATE, baseRate);
    /// return Rnd.get(100) < rate;
    /// ```
    pub fn blow_success(
        blow_chance: f64,
        dex_mod: f64,
        position: Position,
        mul: f64,
        add: f64,
        roll: i32,
    ) -> bool {
        let side_mod = match position {
            Position::Front => 1.0,
            Position::Back => 2.0,
            Position::Side => 1.5,
        };
        let base_rate = blow_chance * dex_mod * side_mod;
        let rate = mul * base_rate + add;
        (roll as f64) < rate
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

    /// `Formulas.calcCancelSuccess` with `calcCancelEffects`' resist:
    ///
    /// ```java
    /// final double resMod = 1 + (((vuln + prof) * -1) / 100);
    /// final double finalRate = rate / resMod;
    /// final int chance = (int) (rate * (magicLevel > 0 ? 1 + ((cancelMagicLvl - magicLevel) / 100.) : 1));
    /// return Rnd.get(100) < Math.clamp(chance, skill.getMinChance(), skill.getMaxChance());
    /// ```
    pub fn cancel_success(
        rate: i32,
        vuln: f64,
        cancel_magic_lvl: i32,
        magic_level: i32,
        min: f64,
        max: f64,
        roll: i32,
    ) -> bool {
        let res_mod = 1.0 - (vuln / 100.0);
        let final_rate = (rate as f64 / res_mod) as i32;
        let chance = (final_rate as f64
            * if magic_level > 0 {
                1.0 + ((cancel_magic_lvl - magic_level) as f64 / 100.0)
            } else {
                1.0
            }) as i32;
        (roll as f64) < (chance as f64).clamp(min, max)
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

    /// `Formulas.calculateSkillResurrectRestorePercent`:
    ///
    /// ```java
    /// if ((baseRestorePercent == 0) || (baseRestorePercent == 100)) return baseRestorePercent;
    /// double restorePercent = baseRestorePercent * BaseStat.WIT.calcBonus(caster);
    /// if ((restorePercent - baseRestorePercent) > 20.0) restorePercent += 20.0;
    /// restorePercent = Math.max(restorePercent, baseRestorePercent);
    /// restorePercent = Math.min(restorePercent, 90.0);
    /// ```
    pub fn resurrect_restore(base: f64, wit_bonus: f64) -> f64 {
        if base == 0.0 || base == 100.0 {
            return base;
        }
        let mut restore = base * wit_bonus;
        if (restore - base) > 20.0 {
            restore += 20.0;
        }
        restore = restore.max(base);
        restore.min(90.0)
    }

    /// `Formulas.calcAtkSpd`:
    ///
    /// ```java
    /// if (skill.isMagic()) return (int) ((skillTime / attacker.getMAtkSpd()) * 333);
    /// return (int) ((skillTime / attacker.getPAtkSpd()) * 300);
    /// ```
    pub fn atk_spd(magic: bool, skill_time: f64, m_atk_spd: i32, p_atk_spd: i32) -> i32 {
        if magic {
            ((skill_time / m_atk_spd as f64) * 333.0) as i32
        } else {
            ((skill_time / p_atk_spd as f64) * 300.0) as i32
        }
    }

    /// `SkillCaster.calcSkillTiming`:
    ///
    /// ```java
    /// int skillTime = skill.getHitTime();
    /// if (!skill.isChanneling() || (skill.getChannelingSkillId() == 0)) {
    ///     if (!skill.isStatic()) skillTime = Formulas.calcAtkSpd(creature, skill, skillTime);
    ///     if (skill.isMagic() && (sps || bss)) skillTime = (int) (0.6 * skillTime);
    /// }
    /// if (skill.isMagic() && ((skill.getHitTime() + skill.getCoolTime()) > 550) && (skillTime < 550)) skillTime = 550;
    /// else if (!skill.isStatic() && ((skill.getHitTime() + skill.getCoolTime()) >= 500) && (skillTime < 500)) skillTime = 500;
    /// _hitTime = Math.max(skillTime - 400, 0);
    /// _cancelTime = Math.min(skillTime, 400);
    /// _coolTime = Formulas.calcAtkSpd(creature, skill, skill.getCoolTime());
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn skill_timing(
        magic_type: i32,
        channeling: bool,
        hit_time: i32,
        cool_time: i32,
        shot: bool,
        m_atk_spd: i32,
        p_atk_spd: i32,
    ) -> (i32, i32, i32) {
        let magic = magic_type == 1;
        let is_static = magic_type == 2;
        let mut skill_time = hit_time;
        if !channeling {
            if !is_static {
                skill_time = atk_spd(magic, skill_time as f64, m_atk_spd, p_atk_spd);
            }
            if magic && shot {
                skill_time = (0.6 * skill_time as f64) as i32;
            }
        }
        if magic && (hit_time + cool_time) > 550 && skill_time < 550 {
            skill_time = 550;
        } else if !is_static && (hit_time + cool_time) >= 500 && skill_time < 500 {
            skill_time = 500;
        }
        (
            (skill_time - 400).max(0),
            skill_time.min(400),
            atk_spd(magic, cool_time as f64, m_atk_spd, p_atk_spd),
        )
    }

    /// `Formulas.calculateTimeBetweenAttacks`:
    /// `return Math.max(50, (int) (500000 / attackSpeed));`
    pub fn time_between_attacks(attack_speed: i32) -> i32 {
        50.max((500_000.0 / attack_speed as f64) as i32)
    }

    /// `Formulas.calculateTimeToHit`:
    ///
    /// ```java
    /// case BOW: return (int) (totalAttackTime * 0.95);
    /// case DUALDAGGER: case DUAL: case DUALFIST: return secondHit ? (int) (totalAttackTime * 0.6) : (int) (totalAttackTime * 0.2726);
    /// default: return twoHanded ? (int) (totalAttackTime * 0.735) : (int) (totalAttackTime * 0.644);
    /// ```
    pub fn time_to_hit(total: i32, bow: bool, dual: bool, two_handed: bool, second: bool) -> i32 {
        let t = total as f64;
        if bow {
            (t * 0.95) as i32
        } else if dual {
            if second {
                (t * 0.6) as i32
            } else {
                (t * 0.2726) as i32
            }
        } else if two_handed {
            (t * 0.735) as i32
        } else {
            (t * 0.644) as i32
        }
    }

    /// `Formulas.calculateReuseTime`:
    /// `return (int) ((weapon.getReuseDelay() * 333) / creature.getStat().getPAtkSpd());`
    pub fn reuse_time(reuse_delay: i32, p_atk_spd: i32) -> i32 {
        (reuse_delay * 333) / p_atk_spd
    }

    /// `Heal.instant` (the amount, before `HEAL_EFFECT`):
    ///
    /// ```java
    /// if (((sps || bss) && (effector.isPlayer() && effector.asPlayer().isMageClass())) || effector.isSummon()) {
    ///     staticShotBonus = skill.getMpConsume(); mAtkMul = bss ? 4 : 2; staticShotBonus *= bss ? 2.4 : 1.0;
    /// } else if ((sps || bss) && effector.isNpc()) { staticShotBonus = 2.4 * skill.getMpConsume(); mAtkMul = 4; }
    /// else mAtkMul = bss ? mAtkMul * 4 : mAtkMul + 1;
    /// if (!skill.isStatic()) amount += staticShotBonus + Math.sqrt(mAtkMul * effector.getMAtk(effector, null));
    /// ```
    ///
    /// `caster`: 0 player mage, 1 player fighter, 2 summon, 3 NPC.
    pub fn heal(
        power: f64,
        m_atk: f64,
        sps: bool,
        bss: bool,
        mp_consume: i32,
        caster: u8,
        is_static: bool,
    ) -> f64 {
        let mut amount = power;
        let mut static_shot_bonus = 0.0;
        let mut m_atk_mul = 1.0;
        if ((sps || bss) && caster == 0) || caster == 2 {
            static_shot_bonus = mp_consume as f64;
            m_atk_mul = if bss { 4.0 } else { 2.0 };
            static_shot_bonus *= if bss { 2.4 } else { 1.0 };
        } else if (sps || bss) && caster == 3 {
            static_shot_bonus = 2.4 * mp_consume as f64;
            m_atk_mul = 4.0;
        } else {
            m_atk_mul = if bss {
                m_atk_mul * 4.0
            } else {
                m_atk_mul + 1.0
            };
        }
        if !is_static {
            amount += static_shot_bonus + (m_atk_mul * m_atk).sqrt();
        }
        amount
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
fn physical_damage_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &p_atk in &[1.0, 120.0, 900.0, 4_500.0] {
        for &defence in &[1.0, 80.0, 600.0, 2_500.0] {
            for &power in &[None, Some(0.0), Some(250.0), Some(3_000.0)] {
                for &(ss, boost) in &[(false, false), (true, false), (true, true)] {
                    for &crit in &[false, true] {
                        for &position in &POSITIONS {
                            for &(cd, cdp, dcd, cda, dcda) in
                                &[(1.0, 1.0, 1.0, 0.0, 0.0), (1.3, 1.5, 0.8, 200.0, -15.0)]
                            {
                                for &(attack_trait, random, pvp, attribute, pve) in &[
                                    (1.0, 1.0, 1.0, 1.0, 1.0),
                                    (0.6, 1.1, 1.2, 1.25, 0.9),
                                    (0.05, 0.9, 1.0, 0.75, 1.0),
                                ] {
                                    let skill_power = (1.1, 25.0);
                                    let ours = formulas::physical::calc_phys_dam(&PhysDam {
                                        p_atk,
                                        defence,
                                        skill_power: power,
                                        soulshot_power_boost: boost,
                                        ss,
                                        crit,
                                        position,
                                        cd: CritDamage {
                                            crit_dmg: cd,
                                            position_mul: cdp,
                                            defence_crit_dmg: dcd,
                                            crit_dmg_add: cda,
                                            defence_crit_dmg_add: dcda,
                                        },
                                        attack_trait,
                                        random_mul: random,
                                        pvp_dmg: pvp,
                                        skill_power_stat: skill_power,
                                        attribute,
                                        pve_dmg: pve,
                                    });
                                    let theirs = java::phys_dam(
                                        p_atk,
                                        defence,
                                        power,
                                        boost,
                                        ss,
                                        crit,
                                        position,
                                        cd,
                                        cdp,
                                        dcd,
                                        cda,
                                        dcda,
                                        attack_trait,
                                        random,
                                        pvp,
                                        skill_power,
                                        attribute,
                                        pve,
                                    );
                                    assert!(
                                        same(ours, theirs),
                                        "calcPhysDam diverged — pAtk {p_atk}, def {defence}, power \
                                         {power:?}, ss {ss}/{boost}, crit {crit}, {position:?}: \
                                         {ours} vs {theirs}"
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
    assert!(cases > 5_000, "the grid collapsed to {cases} cases");
}

#[test]
fn magic_damage_matches_java_across_the_grid() {
    let failures = [
        (MagicFailure::None, 0u8),
        (MagicFailure::Half, 1),
        (MagicFailure::Resisted, 2),
        (MagicFailure::Unchanged, 3),
    ];
    let mut cases = 0usize;
    for &m_atk in &[1.0, 200.0, 1_500.0] {
        for &m_def in &[1.0, 150.0, 900.0] {
            for &power in &[0.0, 12.0, 90.0] {
                for &(sps, bss) in &[(false, false), (true, false), (false, true)] {
                    for &(failure, code) in &failures {
                        for &mcrit in &[false, true] {
                            for &(mcrit_dmg, random, pvp, attribute, pve) in
                                &[(1.0, 1.0, 1.0, 1.0, 1.0), (1.3, 1.1, 1.2, 0.8, 1.05)]
                            {
                                let ours = formulas::magic::calc_magic_dam(&MagicDam {
                                    m_atk,
                                    m_def,
                                    power,
                                    shots_mul: if bss {
                                        4.0
                                    } else if sps {
                                        2.0
                                    } else {
                                        1.0
                                    },
                                    failure,
                                    mcrit,
                                    mcrit_dmg,
                                    random_mul: random,
                                    pvp_dmg: pvp,
                                    attribute,
                                    pve_dmg: pve,
                                });
                                let theirs = java::magic_dam(
                                    m_atk, m_def, power, sps, bss, code, mcrit, mcrit_dmg, random,
                                    pvp, attribute, pve,
                                );
                                assert!(
                                    same(ours, theirs),
                                    "calcMagicDam diverged — mAtk {m_atk}, mDef {m_def}, power \
                                     {power}, sps {sps}, bss {bss}, {failure:?}, mcrit {mcrit}: \
                                     {ours} vs {theirs}"
                                );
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
fn blow_damage_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &backstab in &[false, true] {
        for &p_atk in &[1.0, 500.0, 3_000.0] {
            for &power in &[0.0, 600.0, 4_000.0] {
                for &defence in &[1.0, 300.0, 2_000.0] {
                    for &ss in &[false, true] {
                        for &position in &POSITIONS {
                            for &(cd, cdp, dcd, cda, dcda) in
                                &[(1.0, 1.0, 1.0, 0.0, 0.0), (1.3, 1.6, 0.7, 150.0, 20.0)]
                            {
                                for &(pvp, weapon_trait, general_trait, attribute, random) in &[
                                    (1.0, 1.0, 1.0, 1.0, 1.0),
                                    (1.2, 0.6, 0.8, 1.1, 0.95),
                                    (1.0, 0.0, 1.0, 1.0, 1.0),
                                ] {
                                    let ours = formulas::physical::calc_blow_damage(&BlowDam {
                                        p_atk,
                                        power,
                                        defence,
                                        ss,
                                        position,
                                        cd: CritDamage {
                                            crit_dmg: cd,
                                            position_mul: cdp,
                                            defence_crit_dmg: dcd,
                                            crit_dmg_add: cda,
                                            defence_crit_dmg_add: dcda,
                                        },
                                        pvp_bonus: pvp,
                                        weapon_trait,
                                        general_trait,
                                        attribute,
                                        random_mul: random,
                                        backstab,
                                    });
                                    let theirs = java::blow_dam(
                                        backstab,
                                        p_atk,
                                        power,
                                        defence,
                                        ss,
                                        position,
                                        cd,
                                        cdp,
                                        dcd,
                                        cda,
                                        dcda,
                                        pvp,
                                        weapon_trait,
                                        general_trait,
                                        attribute,
                                        random,
                                    );
                                    assert!(
                                        same(ours, theirs),
                                        "blow damage diverged — backstab {backstab}, pAtk {p_atk}, \
                                         power {power}, def {defence}, ss {ss}, {position:?}: \
                                         {ours} vs {theirs}"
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
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn energy_damage_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &p_atk in &[1.0, 700.0, 3_500.0] {
        for &power in &[0.0, 369.0, 2_000.0] {
            for &defence in &[1.0, 400.0, 2_000.0] {
                for &ss in &[false, true] {
                    for &charges in &[1, 2, 5, 8] {
                        let charges_boost = ((charges - 1) as f64 * 0.2) + 1.0;
                        for &bow in &[false, true] {
                            for &damage_multiplier in &[1.0, 0.6, 1.25] {
                                for &player_target in &[None, Some((1.2, (1.1, 30.0)))] {
                                    for &crit in &[false, true] {
                                        let ours =
                                            formulas::physical::calc_energy_dam(&EnergyDam {
                                                p_atk,
                                                power,
                                                defence,
                                                ss,
                                                charges_boost,
                                                bow,
                                                damage_multiplier,
                                                player_target,
                                                crit,
                                            });
                                        let theirs = java::energy_dam(
                                            p_atk,
                                            power,
                                            defence,
                                            ss,
                                            charges_boost,
                                            bow,
                                            damage_multiplier,
                                            player_target,
                                            crit,
                                        );
                                        assert!(same(ours, theirs), "EnergyDamage diverged");
                                        cases += 1;
                                    }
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
fn hit_and_crit_rolls_match_java_across_the_grid() {
    let mut cases = 0usize;
    for &accuracy in &[0, 50, 120, 300] {
        for &evasion in &[0, 50, 120, 300] {
            for &bonus in &[1.0, 0.85, 1.1, 1.33] {
                for &roll in ROLLS_1000 {
                    assert_eq!(
                        formulas::physical::calc_hit_miss(accuracy, evasion, bonus, roll),
                        java::hit_miss(accuracy, evasion, bonus, roll),
                        "calcHitMiss diverged — acc {accuracy}, eva {evasion}, bonus {bonus}, \
                         roll {roll}"
                    );
                    cases += 1;
                }
            }
        }
    }
    for &skill in &[None, Some((5.0, 1.0)), Some((15.0, 1.4)), Some((30.0, 0.8))] {
        for &crit_hit in &[0.0, 44.0, 300.0, 500.0] {
            for &pos_mul in &[1.0, 1.3] {
                for &(def_mul, def_add) in &[(1.0, 0.0), (0.7, 0.0), (1.0, -50.0), (0.85, 20.0)] {
                    for &roll in ROLLS_1000 {
                        let rate = match skill {
                            Some((base, str_bonus)) => {
                                formulas::physical::skill_crit_rate(base, str_bonus)
                            }
                            None => formulas::physical::auto_attack_crit_rate(crit_hit, pos_mul),
                        };
                        assert_eq!(
                            formulas::physical::calc_crit(rate, def_mul, def_add, roll),
                            java::crit(skill, crit_hit, pos_mul, def_mul, def_add, roll),
                            "calcCrit diverged"
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 1_000, "the grid collapsed to {cases} cases");
}

#[test]
fn blow_success_matches_java_across_the_grid() {
    let mut cases = 0usize;
    for &chance in &[0.0, 20.0, 35.0, 70.0] {
        for &dex in &[0.8, 1.0, 1.3, 1.6] {
            for &position in &POSITIONS {
                for &(mul, add) in &[(1.0, 0.0), (1.5, 0.0), (1.0, 10.0), (0.5, -5.0)] {
                    for &roll in ROLLS_100 {
                        assert_eq!(
                            formulas::physical::calc_blow_success(
                                chance,
                                dex,
                                position,
                                (mul, add),
                                roll
                            ),
                            java::blow_success(chance, dex, position, mul, add, roll),
                            "calcBlowSuccess diverged"
                        );
                        cases += 1;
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
        for &activate_rate in &[-1, 0, 30, 60, 99, 100] {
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
                    formulas::land_rate::effect_m_atk_mod(m_atk, bss, m_def),
                    java::m_atk_mod(m_atk, bss, m_def)
                ));
                cases += 1;
            }
        }
    }
    assert!(cases > 5_000, "the grid collapsed to {cases} cases");
}

#[test]
fn probability_and_cancel_rolls_match_java_across_the_grid() {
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
    for &rate in &[0, 25, 40, 75, 100] {
        for &vuln in &[0.0, -30.0, 20.0] {
            for &cancel_lvl in &[1, 40, 76] {
                for &buff_lvl in &[0, 20, 52, 78] {
                    for &(min, max) in &[(0.0, 25.0), (25.0, 75.0)] {
                        for &roll in ROLLS_100 {
                            let resisted =
                                formulas::land_rate::cancel_rate_after_resist(rate, vuln, 0.0);
                            assert_eq!(
                                formulas::land_rate::calc_cancel_success(
                                    resisted,
                                    cancel_lvl,
                                    buff_lvl,
                                    LandRateBounds { min, max },
                                    roll
                                ),
                                java::cancel_success(
                                    rate, vuln, cancel_lvl, buff_lvl, min, max, roll
                                ),
                                "calcCancelSuccess diverged"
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
fn attribute_and_resurrect_bonuses_match_java_across_the_band() {
    for attack in (-50..=400).step_by(7) {
        for defence in (-50..=400).step_by(11) {
            assert!(same(
                formulas::land_rate::calc_attribute_bonus(attack as f64, defence as f64),
                java::attribute_bonus(attack, defence)
            ));
        }
    }
    for &base in &[0.0, 10.0, 20.0, 40.0, 70.0, 100.0] {
        for &wit in &[0.7, 1.0, 1.2, 1.6, 2.5] {
            assert!(same(
                formulas::land_rate::calc_resurrect_restore_percent(base, wit),
                java::resurrect_restore(base, wit)
            ));
        }
    }
}

#[test]
fn timing_formulas_match_java_across_the_grid() {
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
                                java::skill_timing(
                                    magic_type,
                                    channeling,
                                    hit_time,
                                    cool_time,
                                    shot,
                                    spd,
                                    spd + 13
                                ),
                                "calcSkillTiming diverged — magicType {magic_type}, channeling \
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
        for &total in &[50, 900, 1_500] {
            for &(weapon, bow, dual) in &[
                (WeaponType::Bow, true, false),
                (WeaponType::Dual, false, true),
                (WeaponType::DualDagger, false, true),
                (WeaponType::DualFist, false, true),
                (WeaponType::Sword, false, false),
                (WeaponType::Pole, false, false),
            ] {
                for &two_handed in &[false, true] {
                    for &second in &[false, true] {
                        assert_eq!(
                            formulas::timing::calculate_time_to_hit(
                                total, weapon, two_handed, second
                            ),
                            java::time_to_hit(total, bow, dual, two_handed, second),
                            "calculateTimeToHit diverged — {weapon:?}"
                        );
                        cases += 1;
                    }
                }
            }
        }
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
fn heal_amount_matches_java_with_a_shot_and_the_official_rule_without() {
    let casters = [
        (HealCaster::PlayerMage, 0u8),
        (HealCaster::PlayerFighter, 1),
        (HealCaster::Summon, 2),
        (HealCaster::Npc, 3),
    ];
    for &power in &[0.0, 50.0, 300.0] {
        for &m_atk in &[1.0, 400.0, 2_000.0] {
            for &(sps, bss) in &[(false, false), (true, false), (false, true)] {
                for &mp in &[0, 35, 120] {
                    for &(caster, code) in &casters {
                        for &is_static in &[false, true] {
                            let ours = formulas::heal::calc_heal(
                                power, m_atk, sps, bss, mp, caster, is_static,
                            );
                            // Without a shot the official rule applies (see
                            // `calc_heal`): plain √MAtk, no bonus.
                            let expected = if sps || bss {
                                java::heal(power, m_atk, sps, bss, mp, code, is_static)
                            } else if is_static {
                                power
                            } else {
                                power + m_atk.sqrt()
                            };
                            assert!(
                                same(ours, expected),
                                "Heal diverged — {caster:?}, sps {sps}, bss {bss}"
                            );
                        }
                    }
                }
            }
        }
    }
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
