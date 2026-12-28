//! The physical path (CT_0 `Formulas`): hit/miss, the critical roll, shield
//! block, and the `calcPhysDam` damage formula of normal hits. Physical skills
//! and blows are in [`super::physical_skill`].
//!
//! Every function takes the world-dependent terms as inputs so the
//! arithmetic can be swept against a transcription of Java's
//! (`tools/tests/formula_parity.rs`). The `ClassBalanceConfig` multiplier
//! tables are all 1 on this dist and are not carried.

use crate::model::movement::Position;

/// `Formulas.calcHitMiss`: chance-in-1000 =
/// `(80 + 2·(accuracy − evasion)) · 10 × conditionBonus`, clamped to
/// [200, 980]; the hit misses when `roll` (`Rnd.get(1000)`) lands above it.
pub fn calc_hit_miss(accuracy: i32, evasion: i32, condition_bonus: f64, roll: i32) -> bool {
    // `int chance; chance *= double` — Java's compound assignment truncates.
    let chance = (((80 + (2 * (accuracy - evasion))) * 10) as f64 * condition_bonus) as i32;
    let chance = chance.clamp(200, 980);
    chance < roll
}

/// `Formulas.calcCrit`'s auto-attack rate: `getCriticalHit()` (the capped,
/// rounded `critRate` stat, already per mille) times the attacker's
/// positional `CRITICAL_RATE` multiplier (Focus Chance 356).
pub fn auto_attack_crit_rate(crit_hit: f64, crit_position_mul: f64) -> f64 {
    crit_hit * crit_position_mul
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
/// No clamp, no position or height bonus and no level term (all Classic):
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

/// Damage multiplier of Fatal Counter and Death Link by the **caster's**
/// remaining HP, as on official C4: 0 from 90 % HP up, 0.8 at half, 1.8 close to
/// death.
pub fn hp_link_multiplier(caster_cur_hp: f64, caster_max_hp: f64) -> f64 {
    (1.8 - (2.0 * caster_cur_hp / caster_max_hp.max(1.0))).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Equal accuracy/evasion → 800‰ hit chance: roll 800 hits (strict `<`),
    /// 801 misses. Extreme gaps clamp to [200, 980].
    #[test]
    fn hit_miss_thresholds_and_clamps() {
        assert!(!calc_hit_miss(50, 50, 1.0, 800));
        assert!(calc_hit_miss(50, 50, 1.0, 801));
        assert!(!calc_hit_miss(0, 500, 1.0, 199));
        assert!(calc_hit_miss(0, 500, 1.0, 201));
        assert!(calc_hit_miss(500, 0, 1.0, 981));
    }

    /// CT_0 crit: per mille, strict `>`, no clamp.
    #[test]
    fn crit_roll_is_per_mille_and_unclamped() {
        let rate = auto_attack_crit_rate(44.0, 1.0);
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
    fn hp_link_grows_as_the_caster_loses_hp() {
        assert_eq!(hp_link_multiplier(1000.0, 1000.0), 0.0);
        assert!((hp_link_multiplier(500.0, 1000.0) - 0.8).abs() < 1e-9);
        assert!((hp_link_multiplier(100.0, 1000.0) - 1.6).abs() < 1e-9);
    }
}
