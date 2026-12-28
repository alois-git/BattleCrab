//! The physical path (CT_0 `Formulas`): hit/miss, the critical roll, shield
//! block, and the `calcPhysDam` / `calcBlowDamage` / `calcBackstabDamage`
//! damage formulas with the blow landing roll.
//!
//! Every function takes the world-dependent terms as inputs so the
//! arithmetic can be swept against a transcription of Java's
//! (`tools/tests/formula_parity.rs`). The `ClassBalanceConfig` multiplier
//! tables are all 1 on this dist and are not carried.

use crate::model::movement::Position;

/// The chance that a normal hit lands, in percent, between 30 and 98 (aCis
/// `Formulas.isHitMiss`). It is 88 % when accuracy and evasion are equal, and
/// 1.2 times higher from the side and 1.3 times from behind.
///
/// `height_above_attacker` is the height of the target over the attacker.
pub fn hit_chance_percent(
    accuracy: i32,
    evasion: i32,
    is_between_playables: bool,
    position: Position,
    height_above_attacker: i32,
) -> f64 {
    let base = if is_between_playables { 26.0 } else { 29.0 };
    let gap = f64::from(accuracy - evasion) + base * 0.8;
    let chance = (gap.max(0.0) * 95f64.powi(3) / base).cbrt();
    let position_factor = match position {
        Position::Front => 1.0,
        Position::Side => 1.2,
        Position::Back => 1.3,
    };
    (chance * position_factor * hit_height_factor(height_above_attacker)).clamp(30.0, 98.0)
}

/// aCis `getHitHeightBonus`: a target more than 100 above or 300 below the
/// attacker is harder to hit. For example, 300 above it is 0.5.
fn hit_height_factor(height_above_attacker: i32) -> f64 {
    let height = f64::from(height_above_attacker);
    match height_above_attacker {
        ..=-1100 | 501.. => 0.0,
        -1099..=-300 => 1.0 + (height * 0.125 + 37.5) / 100.0,
        101..=500 => 1.0 + (25.0 - height * 0.25) / 100.0,
        _ => 1.0,
    }
}

pub fn is_hit(hit_chance_percent: f64, roll_1000: i32) -> bool {
    f64::from(roll_1000) < hit_chance_percent * 10.0
}

/// The critical rate of a normal hit, per mille (aCis `isCriticalSuccess`):
/// 1.1 times higher from the side, 1.3 times from behind, and 0.9 to 1.3 times
/// for an attacker who stands 25 lower to 25 higher than his target.
/// `crit_position_mul` is the stat of Focus Chance (356).
pub fn auto_attack_crit_rate(
    crit_hit: f64,
    crit_position_mul: f64,
    position: Position,
    height_above_target: i32,
) -> f64 {
    const MAX_CRIT_HIT: f64 = 500.0;
    let position_factor = match position {
        Position::Front => 1.0,
        Position::Side => 1.1,
        Position::Back => 1.3,
    };
    let height = f64::from(height_above_target.clamp(-25, 25));
    let height_factor = 1.0 + (height * 0.8 + 10.0) / 100.0;
    crit_hit.min(MAX_CRIT_HIT) * crit_position_mul * position_factor * height_factor
}

/// `Formulas.calcCrit`'s skill rate: `skill.getBaseCritRate() · 10 ·
/// STR bonus`, per mille.
pub fn skill_crit_rate(base_crit_rate: f64, str_bonus: f64) -> f64 {
    base_crit_rate * 10.0 * str_bonus
}

/// `Formulas.calcCrit`'s roll:
///
/// ```java
/// return (target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE, rate)
///     + target.getStat().getValue(Stat.DEFENCE_CRITICAL_RATE_ADD, 0)) > Rnd.get(1000);
/// ```
///
/// No clamp and no level term (both Classic):
/// the defender's multiplier scales the attacker's rate and the `_ADD` stat
/// shifts it.
pub fn calc_crit(rate: f64, defence_mul: f64, defence_add: f64, roll_1000: i32) -> bool {
    (defence_mul * rate) + defence_add > roll_1000 as f64
}

/// `Creature.getRandomDamageMultiplier`: `1 + Rnd.get(-r, r)/100` — the
/// caller rolls `Rnd.get(-r, r)` (test-forceable) and passes it in.
pub fn random_damage_multiplier(roll_neg_r_to_r: i32) -> f64 {
    1.0 + roll_neg_r_to_r as f64 / 100.0
}

/// `Formulas.calcShldUse` result: no block / normal block (shield def added to
/// pDef) / perfect block (damage reduced to 1).
pub const SHIELD_NONE: u8 = 0;

pub const SHIELD_SUCCEED: u8 = 1;

pub const SHIELD_PERFECT: u8 = 2;

/// What kind of hit a shield roll is against. Official C4 multiplies the
/// block rate differently for each (`CAttackAction::CheckShieldDefense` and
/// `CCreature::IsShieldDefend`): an auto-attack ×3 from a bow and ×3 on a
/// crit, a fatal blow ×3, any other physical or magic skill ×1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShieldAttack {
    AutoAttack { bow: bool, crit: bool },
    Blow,
    Skill,
}

impl ShieldAttack {
    fn rate_multiplier(self) -> f64 {
        match self {
            ShieldAttack::AutoAttack { bow, crit } => {
                (if bow { 3.0 } else { 1.0 }) * (if crit { 3.0 } else { 1.0 })
            }
            ShieldAttack::Blow => 3.0,
            ShieldAttack::Skill => 1.0,
        }
    }
}

/// Half-width of the arc a shield defends, centred on the defender's facing
/// (official C4: 45° each side, a 90° front cone).
pub const SHIELD_ARC_HALF_WIDTH_DEGREES: f64 = 45.0;

/// The shield roll as official C4 makes it. `shield_rate` is the defender's
/// `SHIELD_RATE` stat times its DEX bonus (0 without a shield) and
/// `out_of_arc` the attacker outside the defended arc. The block succeeds
/// when `block_roll` (0..100) is under the multiplied rate. Only a block can
/// become perfect (damage 1): `perfect_roll` (0..100) at most `2 × dex_bonus`
/// percent, so about 2 % at DEX 20 and 2.4 % at DEX 40.
///
/// CT_0 differs on purpose here: it rolls a flat 10 % perfect block on every
/// in-arc hit, independent of the block, and its bow factor is ×1.3.
pub fn calc_shield_use(
    shield_rate: f64,
    attack: ShieldAttack,
    out_of_arc: bool,
    dex_bonus: f64,
    block_roll: f64,
    perfect_roll: f64,
) -> u8 {
    if shield_rate <= 1e-6 || out_of_arc {
        return SHIELD_NONE;
    }
    if block_roll >= shield_rate * attack.rate_multiplier() {
        return SHIELD_NONE;
    }
    if perfect_roll <= dex_bonus * 2.0 {
        SHIELD_PERFECT
    } else {
        SHIELD_SUCCEED
    }
}

/// Whether an attacker at `bearing_degrees` (seen from the defender) is
/// outside the shield arc of a defender facing `facing_degrees`, with
/// `extra_angle_degrees` (Aegis' `SHIELD_DEFENCE_ANGLE`) widening the whole
/// arc. The difference wraps around 360°: facing 10° with the attacker at
/// 350° is 20° apart.
pub fn outside_shield_arc(
    facing_degrees: f64,
    bearing_degrees: f64,
    extra_angle_degrees: f64,
) -> bool {
    let half_width = SHIELD_ARC_HALF_WIDTH_DEGREES + extra_angle_degrees / 2.0;
    if half_width >= 180.0 {
        return false;
    }
    crate::model::movement::angle_between_degrees(bearing_degrees, facing_degrees) > half_width
}

/// `attacker.isBehind(target) ? 1.2 : attacker.isInFrontOf(target) ? 1 : 1.1`
/// — the proximity bonus every CT_0 physical formula shares.
pub fn proximity_bonus(position: Position) -> f64 {
    match position {
        Position::Back => 1.2,
        Position::Front => 1.0,
        Position::Side => 1.1,
    }
}

/// The critical-damage stats one attacker/target pair carries:
/// `getValue(CRITICAL_DAMAGE, 1)`, the attacker's positional
/// `CRITICAL_DAMAGE` multiplier, the target's
/// `getValue(DEFENCE_CRITICAL_DAMAGE, 1)`, and the two flat adds.
/// [`Self::default`] is the stat-free identity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CritDamage {
    pub crit_dmg: f64,
    pub position_mul: f64,
    pub defence_crit_dmg: f64,
    pub crit_dmg_add: f64,
    pub defence_crit_dmg_add: f64,
}
impl Default for CritDamage {
    fn default() -> Self {
        Self {
            crit_dmg: 1.0,
            position_mul: 1.0,
            defence_crit_dmg: 1.0,
            crit_dmg_add: 0.0,
            defence_crit_dmg_add: 0.0,
        }
    }
}

/// Inputs of [`calc_phys_dam`] — CT_0 `Formulas.calcPhysDam`, shared by
/// auto-attacks (`skill_power == None`) and `PhysicalDamage` skills.
#[derive(Debug, Clone, Copy)]
pub struct PhysDam {
    pub p_atk: f64,
    /// `target.getPDef(attacker)`, × the PvP defence stat in PvP, plus the
    /// shield's sDef on a normal block. A perfect block never reaches here.
    pub defence: f64,
    /// `skill.getPower(...)`; `None` for an auto-attack.
    pub skill_power: Option<f64>,
    /// `skill.isSoulshotPowerBoost()` — the soulshot doubles the power too.
    pub soulshot_power_boost: bool,
    pub ss: bool,
    pub crit: bool,
    pub position: Position,
    pub cd: CritDamage,
    /// `calcAttackTraitBonus(attacker, target)`.
    pub attack_trait: f64,
    /// `getRandomDamageMultiplier()`, or 1 when the matching `Randomize*`
    /// config is off.
    pub random_mul: f64,
    /// PvP only: `PVP_PHYSICAL_DMG` (auto-attack) or `PVP_PHYS_SKILL_DMG`
    /// (skill); 1 otherwise.
    pub pvp_dmg: f64,
    /// Skills only: the attacker's `PHYSICAL_SKILL_POWER` `(mul, add)`.
    pub skill_power_stat: (f64, f64),
    /// `calcAttributeBonus(attacker, target, skill)`.
    pub attribute: f64,
    /// Attackable target only: `PVE_BOW_DMG`/`PVE_BOW_SKILL_DMG` for a bow,
    /// `PVE_PHYSICAL_DMG` otherwise; 1 for any other target.
    pub pve_dmg: f64,
}

/// CT_0 `Formulas.calcPhysDam` (the "H5 damage formula"):
///
/// ```java
/// // ss: 2 or 1
/// if (skill == null) damage *= ssBoost;
/// else if (skill.isSoulshotPowerBoost()) damage = (damage + power) * ssBoost;
/// else damage = (damage * ssBoost) + power;
/// if (crit) {
///     damage = 2 * critDmg * critDmgPos * defCritDmg * ((76 * damage * proximityBonus) / defence);
///     damage += (critDmgAdd * 77) / defence;
///     damage += defCritDmgAdd;
/// } else damage = (76 * damage * proximityBonus) / defence;
/// damage *= calcAttackTraitBonus(attacker, target);
/// damage *= randomDamageMultiplier;
/// if ((damage > 0) && (damage < 1)) damage = 1; else if (damage < 0) damage = 0;
/// damage *= pvpDmg; damage = getValue(PHYSICAL_SKILL_POWER, damage) (skills);
/// damage *= calcAttributeBonus(...); damage *= pveDmg;
/// ```
///
/// Unlike Classic there is no 154/70 ranged weapon mod, no level mod and no
/// split ranged crit: a bow swings through the same expression as a sword.
pub fn calc_phys_dam(i: &PhysDam) -> f64 {
    let ss_boost = if i.ss { 2.0 } else { 1.0 };
    let mut damage = match i.skill_power {
        None => i.p_atk * ss_boost,
        Some(power) if i.soulshot_power_boost => (i.p_atk + power) * ss_boost,
        Some(power) => (i.p_atk * ss_boost) + power,
    };
    let prox = proximity_bonus(i.position);
    if i.crit {
        damage = 2.0
            * i.cd.crit_dmg
            * i.cd.position_mul
            * i.cd.defence_crit_dmg
            * ((76.0 * damage * prox) / i.defence);
        damage += (i.cd.crit_dmg_add * 77.0) / i.defence;
        damage += i.cd.defence_crit_dmg_add;
    } else {
        damage = (76.0 * damage * prox) / i.defence;
    }
    damage *= i.attack_trait;
    damage *= i.random_mul;
    if damage > 0.0 && damage < 1.0 {
        damage = 1.0;
    } else if damage < 0.0 {
        damage = 0.0;
    }
    damage *= i.pvp_dmg;
    if i.skill_power.is_some() {
        damage = (i.skill_power_stat.0 * damage) + i.skill_power_stat.1;
    }
    damage *= i.attribute;
    damage *= i.pve_dmg;
    damage
}

/// Inputs of [`calc_normal_hit_damage`].
#[derive(Debug, Clone, Copy)]
pub struct NormalHit {
    pub p_atk: f64,
    pub defence: f64,
    /// 1 without a soulshot, else [`soulshot_factor`].
    pub soulshot_factor: f64,
    pub crit: bool,
    pub position: Position,
    pub cd: CritDamage,
    /// Random spread, traits, element and PvP or PvE bonus, multiplied.
    pub other_factors: f64,
}

/// A pair of swords or fists gives a player a slightly stronger soulshot.
pub fn soulshot_factor(is_player_with_dual_weapon: bool) -> f64 {
    if is_player_with_dual_weapon { 2.04 } else { 2.0 }
}

/// The damage of a normal hit (aCis `Formulas.getPhysicalAttackDamage`):
///
/// ```text
/// base = pAtk · soulshot · other factors
/// damage = (base · critical factors + critical add + base · position bonus) · 70 / pDef
/// ```
///
/// The position bonus is 0.05 from the side and 0.2 from behind. It is added,
/// so a critical hit does not double it.
pub fn calc_normal_hit_damage(hit: &NormalHit) -> f64 {
    let base = hit.p_atk * hit.soulshot_factor * hit.other_factors;
    let position_bonus = match hit.position {
        Position::Front => 0.0,
        Position::Side => 0.05,
        Position::Back => 0.2,
    };
    let mut attack = base;
    let mut flat_damage = 0.0;
    if hit.crit {
        let cd = &hit.cd;
        attack = base * 2.0 * cd.crit_dmg * cd.position_mul * cd.defence_crit_dmg + cd.crit_dmg_add;
        flat_damage = cd.defence_crit_dmg_add;
    }
    let damage = (attack + base * position_bonus) * 70.0 / hit.defence.max(1.0) + flat_damage;
    if damage < 0.0 { 0.0 } else { damage.max(1.0) }
}

/// Inputs of [`calc_energy_dam`] — CT_0 `EnergyDamage.instant`'s inline
/// formula.
#[derive(Debug, Clone, Copy)]
pub struct EnergyDam {
    pub p_atk: f64,
    /// The effect's own `power` param.
    pub power: f64,
    /// `getPDef(attacker)` (+ sDef on a normal block), × `PVP_PHYS_SKILL_DEF`
    /// against a player target. A perfect block never reaches here.
    pub defence: f64,
    pub ss: bool,
    /// `((charges + chargeConsume) − 1) · 0.2 + 1`.
    pub charges_boost: f64,
    /// A bow swings on 70 instead of 77.
    pub bow: bool,
    /// `calcWeaponTraitBonus · calcAttributeBonus · calcGeneralTraitBonus(…, true)`.
    pub damage_multiplier: f64,
    /// Player target only: `PVP_PHYS_SKILL_DMG` and the `PHYSICAL_SKILL_POWER`
    /// `(mul, add)`; `None` otherwise.
    pub player_target: Option<(f64, (f64, f64))>,
    pub crit: bool,
}

/// CT_0 `EnergyDamage.instant`:
///
/// ```java
/// attack = (pAtk + power) · ssBoost · energyChargesBoost · (bow ? 70 : 77);
/// damage = attack / defence · damageMultiplier;
/// if (effected.isPlayer()) { damage *= PVP_PHYS_SKILL_DMG; damage = getValue(PHYSICAL_SKILL_POWER, damage); }
/// if (critical) damage *= 2;
/// ```
pub fn calc_energy_dam(i: &EnergyDam) -> f64 {
    let ss_boost = if i.ss { 2.0 } else { 1.0 };
    let weapon_boost = if i.bow { 70.0 } else { 77.0 };
    let attack = (i.p_atk + i.power) * ss_boost * i.charges_boost * weapon_boost;
    let mut damage = attack / i.defence;
    damage *= i.damage_multiplier;
    if let Some((pvp_dmg, (mul, add))) = i.player_target {
        damage *= pvp_dmg;
        damage = mul * damage + add;
    }
    if i.crit {
        damage *= 2.0;
    }
    damage
}

/// Inputs of [`calc_blow_damage`] — CT_0 `calcBlowDamage` (`FatalBlow`) and
/// `calcBackstabDamage` (`Backstab`).
#[derive(Debug, Clone, Copy)]
pub struct BlowDam {
    pub p_atk: f64,
    pub power: f64,
    /// `getPDef(attacker)` × the PvP skill defence in PvP, plus sDef on a
    /// normal block. A perfect block never reaches here (`return 1`).
    pub defence: f64,
    pub ss: bool,
    pub position: Position,
    pub cd: CritDamage,
    /// PvP only: `PVP_PHYS_SKILL_DMG`; 1 otherwise.
    pub pvp_bonus: f64,
    /// `calcWeaponTraitBonus` — FatalBlow only; Backstab does not read it.
    pub weapon_trait: f64,
    /// `calcGeneralTraitBonus(attacker, target, skill.getTraitType(), false)`.
    pub general_trait: f64,
    pub attribute: f64,
    pub random_mul: f64,
    pub backstab: bool,
}

/// CT_0 `Formulas.calcBlowDamage` / `calcBackstabDamage`:
///
/// ```java
/// final double ssboost = ss ? 1.458 : 1;
/// // FatalBlow:  baseMod = (77 * (power + (pAtk * ssboost))) / defence;
/// // Backstab:   baseMod = ((77 * (power + pAtk)) / defence) * ssboost;
/// final double criticalMod = getValue(CRITICAL_DAMAGE, 1);
/// final double criticalModPos = ((getPositionTypeValue(CRITICAL_DAMAGE, pos) - 1) / 2) + 1;
/// final double criticalVulnMod = target.getValue(DEFENCE_CRITICAL_DAMAGE, 1);
/// final double criticalAddMod = (getValue(CRITICAL_DAMAGE_ADD, 0) * 6.1 * 77) / defence;
/// final double criticalAddVuln = target.getValue(DEFENCE_CRITICAL_DAMAGE_ADD, 0);
/// damage = (baseMod * criticalMod * criticalModPos * criticalVulnMod * proximityBonus * pvpBonus)
///        + criticalAddMod + criticalAddVuln;
/// damage *= weaponTraitMod (FatalBlow only) * generalTraitMod * attributeMod * weaponMod;
/// return Math.max(damage, 1);
/// ```
pub fn calc_blow_damage(i: &BlowDam) -> f64 {
    let ss_boost = if i.ss { 1.458 } else { 1.0 };
    let base_mod = if i.backstab {
        ((77.0 * (i.power + i.p_atk)) / i.defence) * ss_boost
    } else {
        (77.0 * (i.power + (i.p_atk * ss_boost))) / i.defence
    };
    let critical_mod_pos = ((i.cd.position_mul - 1.0) / 2.0) + 1.0;
    let critical_add_mod = (i.cd.crit_dmg_add * 6.1 * 77.0) / i.defence;
    let mut damage = (base_mod
        * i.cd.crit_dmg
        * critical_mod_pos
        * i.cd.defence_crit_dmg
        * proximity_bonus(i.position)
        * i.pvp_bonus)
        + critical_add_mod
        + i.cd.defence_crit_dmg_add;
    if !i.backstab {
        damage *= i.weapon_trait;
    }
    damage *= i.general_trait;
    damage *= i.attribute;
    damage *= i.random_mul;
    damage.max(1.0)
}

/// CT_0 `Formulas.calcBlowSuccess` — does the blow land:
///
/// ```java
/// final double sideMod = isInFrontOf ? 1 : isBehind ? 2 : 1.5;
/// final double baseRate = blowChance * DEX.calcBonus(creature) * sideMod;
/// final double rate = creature.getStat().getValue(Stat.BLOW_RATE, baseRate);
/// return Rnd.get(100) < rate;
/// ```
///
/// `blow_rate` is the attacker's `BLOW_RATE` `(mul, add)` (`blowRate`
/// StatModify — Focus Death, Critical Blow…).
pub fn calc_blow_success(
    blow_chance: f64,
    dex_bonus: f64,
    position: Position,
    blow_rate: (f64, f64),
    roll: i32,
) -> bool {
    let side_mod = match position {
        Position::Front => 1.0,
        Position::Back => 2.0,
        Position::Side => 1.5,
    };
    let base_rate = blow_chance * dex_bonus * side_mod;
    let rate = (blow_rate.0 * base_rate) + blow_rate.1;
    (roll as f64) < rate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_chance_follows_acis() {
        let front =
            |accuracy, evasion| hit_chance_percent(accuracy, evasion, false, Position::Front, 0);
        assert!((front(50, 50) - 88.19).abs() < 0.01);
        assert_eq!(front(0, 500), 30.0);
        assert_eq!(front(500, 0), 98.0);
        // 15 points of evasion more than accuracy.
        assert!((front(50, 65) - 62.35).abs() < 0.1);
        let between_players = hit_chance_percent(50, 65, true, Position::Front, 0);
        assert!(between_players < front(50, 65));
        let side = hit_chance_percent(50, 65, false, Position::Side, 0);
        let back = hit_chance_percent(50, 65, false, Position::Back, 0);
        assert!((side / front(50, 65) - 1.2).abs() < 1e-9);
        assert!((back / front(50, 65) - 1.3).abs() < 1e-9);
    }

    #[test]
    fn a_target_far_above_or_below_is_harder_to_hit() {
        let at_height = |height| hit_chance_percent(50, 50, false, Position::Front, height);
        let level = at_height(0);
        assert_eq!(at_height(100), level);
        assert_eq!(at_height(-300), level);
        assert!((at_height(300) / level - 0.5).abs() < 1e-9);
        assert!((at_height(-700) / level - 0.5).abs() < 1e-9);
        assert_eq!(at_height(501), 30.0);
        assert_eq!(at_height(-1100), 30.0);
    }

    #[test]
    fn crit_roll_is_per_mille_and_unclamped() {
        let rate = 44.0;
        assert!(calc_crit(rate, 1.0, 0.0, 43));
        assert!(!calc_crit(rate, 1.0, 0.0, 44));
        // The defender's multiplier scales the rate, the add shifts it.
        assert!(!calc_crit(rate, 0.5, 0.0, 22));
        assert!(calc_crit(rate, 1.0, 10.0, 53));
        // No 3 % floor: a zero rate never crits.
        assert!(!calc_crit(0.0, 1.0, 0.0, 0));
        // Skill rate: baseCritRate 15 × 10 × STR bonus 1.2 = 180‰.
        assert!((skill_crit_rate(15.0, 1.2) - 180.0).abs() < 1e-9);
    }

    #[test]
    fn a_normal_hit_is_critical_more_often_from_behind_and_from_above() {
        let rate = |position, height| auto_attack_crit_rate(100.0, 1.0, position, height);
        assert!((rate(Position::Front, 0) - 110.0).abs() < 1e-9);
        assert!((rate(Position::Side, 0) - 121.0).abs() < 1e-9);
        assert!((rate(Position::Back, 0) - 143.0).abs() < 1e-9);
        assert!((rate(Position::Front, 500) - 130.0).abs() < 1e-9);
        assert!((rate(Position::Front, -500) - 90.0).abs() < 1e-9);
        // The 50 % limit applies before the position.
        assert!((auto_attack_crit_rate(900.0, 1.0, Position::Back, 0) - 715.0).abs() < 1e-9);
    }

    #[test]
    fn a_critical_hit_does_not_double_the_position_bonus() {
        let damage = |crit, position| {
            calc_normal_hit_damage(&NormalHit {
                p_atk: 100.0,
                defence: 70.0,
                soulshot_factor: 1.0,
                crit,
                position,
                cd: CritDamage {
                    crit_dmg_add: 30.0,
                    ..Default::default()
                },
                other_factors: 1.0,
            })
        };
        let is = |damage: f64, expected: f64| (damage - expected).abs() < 1e-9;
        assert!(is(damage(false, Position::Front), 100.0));
        assert!(is(damage(false, Position::Side), 105.0));
        assert!(is(damage(false, Position::Back), 120.0));
        assert!(is(damage(true, Position::Front), 230.0));
        assert!(is(damage(true, Position::Back), 250.0));
    }

    #[test]
    fn shield_block_rolls() {
        let plain = ShieldAttack::AutoAttack {
            bow: false,
            crit: false,
        };
        // No shield, or out of the defended arc: never blocks.
        assert_eq!(
            calc_shield_use(0.0, plain, false, 1.0, 0.0, 0.0),
            SHIELD_NONE
        );
        assert_eq!(
            calc_shield_use(50.0, plain, true, 1.0, 0.0, 0.0),
            SHIELD_NONE
        );
        // Normal block: `roll < rate`.
        assert_eq!(
            calc_shield_use(20.0, plain, false, 1.0, 19.9, 99.0),
            SHIELD_SUCCEED
        );
        assert_eq!(
            calc_shield_use(20.0, plain, false, 1.0, 20.0, 0.0),
            SHIELD_NONE
        );
        // A failed block is never perfect, however lucky the perfect roll.
        assert_eq!(
            calc_shield_use(20.0, plain, false, 1.2, 50.0, 0.0),
            SHIELD_NONE
        );
        // A block turns perfect at `2 × DEX bonus` %: 2.4 % at a 1.2 bonus.
        assert_eq!(
            calc_shield_use(20.0, plain, false, 1.2, 0.0, 2.4),
            SHIELD_PERFECT
        );
        assert_eq!(
            calc_shield_use(20.0, plain, false, 1.2, 0.0, 2.5),
            SHIELD_SUCCEED
        );
        // Bow ×3 and crit ×3 on auto-attacks; blows ×3; other skills ×1.
        let bow = ShieldAttack::AutoAttack {
            bow: true,
            crit: false,
        };
        let bow_crit = ShieldAttack::AutoAttack {
            bow: true,
            crit: true,
        };
        assert_eq!(
            calc_shield_use(20.0, bow, false, 1.0, 59.0, 99.0),
            SHIELD_SUCCEED
        );
        assert_eq!(
            calc_shield_use(10.0, bow_crit, false, 1.0, 89.0, 99.0),
            SHIELD_SUCCEED
        );
        assert_eq!(
            calc_shield_use(20.0, ShieldAttack::Blow, false, 1.0, 59.0, 99.0),
            SHIELD_SUCCEED
        );
        assert_eq!(
            calc_shield_use(20.0, ShieldAttack::Skill, false, 1.0, 20.0, 99.0),
            SHIELD_NONE
        );
    }

    #[test]
    fn the_shield_arc_is_a_90_degree_front_cone_that_wraps_around() {
        // 45° each side of the facing.
        assert!(!outside_shield_arc(90.0, 135.0, 0.0));
        assert!(outside_shield_arc(90.0, 136.0, 0.0));
        // Across 0°: facing 10°, attacker at 350° is 20° away, in front.
        assert!(!outside_shield_arc(10.0, 350.0, 0.0));
        assert!(!outside_shield_arc(350.0, 10.0, 0.0));
        assert!(outside_shield_arc(10.0, 300.0, 0.0));
        // Aegis' 360 extra degrees: every side is covered.
        assert!(!outside_shield_arc(10.0, 190.0, 360.0));
    }

    fn phys(crit: bool, position: Position, skill_power: Option<f64>) -> PhysDam {
        PhysDam {
            p_atk: 500.0,
            defence: 400.0,
            skill_power,
            soulshot_power_boost: false,
            ss: false,
            crit,
            position,
            cd: CritDamage::default(),
            attack_trait: 1.0,
            random_mul: 1.0,
            pvp_dmg: 1.0,
            skill_power_stat: (1.0, 0.0),
            attribute: 1.0,
            pve_dmg: 1.0,
        }
    }

    #[test]
    fn phys_dam_matches_java() {
        let front = calc_phys_dam(&phys(false, Position::Front, None));
        assert!((front - 76.0 * 500.0 / 400.0).abs() < 1e-9);
        let back = calc_phys_dam(&phys(false, Position::Back, None));
        assert!((back - 76.0 * 500.0 * 1.2 / 400.0).abs() < 1e-9);
        let crit = calc_phys_dam(&phys(true, Position::Side, None));
        assert!((crit - 2.0 * 76.0 * 500.0 * 1.1 / 400.0).abs() < 1e-9);
        // A skill adds its power after the soulshot doubling…
        let mut ss = phys(false, Position::Front, Some(100.0));
        ss.ss = true;
        assert!((calc_phys_dam(&ss) - 76.0 * (1000.0 + 100.0) / 400.0).abs() < 1e-9);
        // …unless it is a soulshot-power-boost skill.
        ss.soulshot_power_boost = true;
        assert!((calc_phys_dam(&ss) - 76.0 * 1200.0 / 400.0).abs() < 1e-9);
        // Below 1 rounds up to 1.
        let mut tiny = phys(false, Position::Front, None);
        tiny.p_atk = 1.0;
        tiny.defence = 1000.0;
        assert_eq!(calc_phys_dam(&tiny), 1.0);
    }

    #[test]
    fn blow_damage_matches_java() {
        let blow = |backstab, ss, position| BlowDam {
            p_atk: 500.0,
            power: 1000.0,
            defence: 400.0,
            ss,
            position,
            cd: CritDamage::default(),
            pvp_bonus: 1.0,
            weapon_trait: 1.0,
            general_trait: 1.0,
            attribute: 1.0,
            random_mul: 1.0,
            backstab,
        };
        let fb = calc_blow_damage(&blow(false, true, Position::Back));
        assert!((fb - 77.0 * (1000.0 + 500.0 * 1.458) / 400.0 * 1.2).abs() < 1e-9);
        let bs = calc_blow_damage(&blow(true, true, Position::Side));
        assert!((bs - 77.0 * 1500.0 / 400.0 * 1.458 * 1.1).abs() < 1e-9);
    }

    #[test]
    fn blow_success_is_chance_times_dex_times_side() {
        // blowChance 20 × DEX 1.5 × back 2 = 60.
        assert!(calc_blow_success(20.0, 1.5, Position::Back, (1.0, 0.0), 59));
        assert!(!calc_blow_success(
            20.0,
            1.5,
            Position::Back,
            (1.0, 0.0),
            60
        ));
        // Side 1.5 → 45; front 1 → 30.
        assert!(!calc_blow_success(
            20.0,
            1.5,
            Position::Side,
            (1.0, 0.0),
            45
        ));
        assert!(calc_blow_success(
            20.0,
            1.5,
            Position::Front,
            (1.0, 0.0),
            29
        ));
        // BLOW_RATE scales it.
        assert!(calc_blow_success(
            20.0,
            1.5,
            Position::Front,
            (1.5, 0.0),
            44
        ));
        // No blowChance: never lands.
        assert!(!calc_blow_success(0.0, 1.5, Position::Back, (1.0, 0.0), 0));
    }
}
