//! Compares the combat formulas with a second, independent version of each, over a grid of
//! inputs.
//!
//! A single worked example finds a wrong constant, but not a term that is missing in both
//! places. Here the second version is written directly from the reference source, and a
//! difference fails with the inputs that caused it.
//!
//! - [`java`]: the reference server's formulas.
//! - [`c4`]: spell damage and cast times, which follow the official C4 server.
//! - [`acis`]: physical skills and blows, which follow aCis.
//!
//! When a test fails, compare the two versions and correct the game's formula. An effect
//! that the game leaves out should be a fixed input here, not a tolerance.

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

/// The two rules that follow the official C4 server, from the decompiled `L2Server.exe`.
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

/// The formulas of physical skills and blows, as in aCis.
mod acis {
    use super::Position;

    /// The damage of a physical skill. `factors` is the product of its multipliers.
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

    /// The damage of a blow and of a backstab.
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

    /// The chance of a blow in percent, with the bonuses for position and height.
    /// `blow_mul` is `BLOW_RATE` and `pos_stat` is `CRITICAL_RATE_POS`.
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

/// The reference server's formulas. Nothing here calls the game's own code.
mod java {
    /// The MP that a mana burn takes: `sqrt(mAtk) * power * (mp / 97) / mDef`, halved when
    /// the target resists. A spiritshot doubles `mAtk` and a blessed one multiplies it by
    /// 4. A critical hit triples the result.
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

    /// A skill is critical when `baseCritRate * 10 * STR bonus`, changed by the target's
    /// critical defence, is above a roll of 0 to 999. `defence_add` contains both
    /// additions.
    pub fn crit((base, str_bonus): (f64, f64), def_mul: f64, def_add: f64, roll: i32) -> bool {
        let rate = base * 10.0 * str_bonus;
        (def_mul * rate) + def_add > roll as f64
    }

    /// The shield block. `shldRate` already contains the DEX bonus, and `outOfArc` means
    /// that the attack does not come from the shield's side.
    ///
    /// A bow multiplies the rate by 1.3 and a critical hit by 3. The block is perfect when
    /// a roll is above `100 - ALT_PERFECT_SHLD_BLOCK`. Otherwise it succeeds when the rate
    /// is above another roll.
    #[allow(clippy::too_many_arguments)]
    /// The chance in percent that a spell is not resisted: `100 - 1.3^(target level -
    /// level) * resistance`.
    pub fn magic_success_rate(target_level: i32, level: i32, res: f64) -> i32 {
        let lvl_modifier = 1.3f64.powf((target_level - level) as f64);
        let product = (lvl_modifier * res) as f32;
        100 - (product + 0.5f32).floor() as i32
    }

    /// The chance in percent that an effect applies.
    ///
    /// It always applies when the rate is -1 or above 99, or when no base stat resists it.
    /// Otherwise the base is `(magicLevel - target level + 3) * levelBonusRate +
    /// activateRate + 30 - target's stat`. It is multiplied by the element, trait, magic
    /// attack and buff factors, and stays between the skill's lowest and highest chance.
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

    /// The magic attack factor of an effect's chance: `sqrt(mAtk) / mDef * 11`. A blessed
    /// spiritshot multiplies `mAtk` by 4.
    pub fn m_atk_mod(m_atk: f64, bss: bool, m_def: f64) -> f64 {
        let mut val = 0.0;
        if bss {
            val = m_atk * 3.0;
        }
        val += m_atk;
        (val.sqrt() / m_def) * 11.0
    }

    /// The chance of effects that INT resists: `(magicLevel + baseChance - target level +
    /// 30 - target's INT) * element * trait`.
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

    /// Whether magic affects the target: `(attack - defence) / (attack + defence)` plus
    /// half a Gaussian roll must be above 0. `attack` is twice the magic attack.
    pub fn magic_affected(m_atk: f64, defence: f64, trait_bonus: f64, gaussian: f64) -> bool {
        let attack = 2.0 * m_atk * trait_bonus;
        let mut d = (attack - defence) / (attack + defence);
        d += 0.5 * gaussian;
        d > 0.0
    }

    /// The chance in percent that damage interrupts a cast: `15 + sqrt(13 * damage) - (MEN
    /// bonus * 100 - 100)`, changed by the target's stat and kept between 1 and 99.
    pub fn atk_break(dmg: f64, men_bonus: f64, mul: f64, add: f64, roll: i32) -> bool {
        let mut init = 15.0;
        init += (13.0 * dmg).sqrt();
        init -= (men_bonus * 100.0) - 100.0;
        let rate = (mul * init + add).clamp(1.0, 99.0);
        (roll as f64) < rate
    }

    /// The factor for the difference between attack and defence attributes: at most 1.25
    /// and at least 0.75.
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

    /// `max(50, 500000 / attack speed)`, in milliseconds.
    pub fn time_between_attacks(attack_speed: i32) -> i32 {
        50.max((500_000.0 / attack_speed as f64) as i32)
    }

    /// `reuse delay * 333 / attack speed`, in milliseconds.
    pub fn reuse_time(reuse_delay: i32, p_atk_spd: i32) -> i32 {
        (reuse_delay * 333) / p_atk_spd
    }

    /// The bonus of an enchanted item. The first three levels give the normal bonus and
    /// every level above gives more.
    ///
    /// - Armour: 1 per level, and 4 per level above 3 (1 + 3).
    /// - Magic attack: S 4 and 8, C to A 3 and 6, others 2 and 4.
    /// - Physical attack, S: two-handed bow 10 and 20, two-handed 6 and 12, others 5 and
    ///   10.
    /// - Physical attack, A: 8 and 16, 5 and 10, 4 and 8.
    /// - Physical attack, B and C: 6 and 12, 4 and 8, 3 and 6.
    /// - Physical attack, others: bow 4 and 8, the rest 2 and 4.
    ///
    /// A pole does not count as two-handed.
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

    /// `grade` is 0 for none and D, 1 for C, 2 for B, 3 for A and 4 for S.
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

    /// `1 + roll / 100`, where `roll` is from `-random` to `random`.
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
                                for &trait_bonus in &[1.0, 0.4] {
                                    let ours = formulas::magic::calc_mana_dam(
                                        m_atk,
                                        m_def,
                                        mp,
                                        power,
                                        shots,
                                        failed,
                                        mcrit,
                                        trait_bonus,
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
                                        1.0,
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
                            for &crit in &[[1.0, 1.0, 1.0, 0.0], [1.3, 1.6, 1.0, 150.0]] {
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
                                                crit_dmg_add: crit[3],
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
        for &roll in ROLLS_1000 {
            let rate = formulas::physical::skill_crit_rate(skill.0, skill.1);
            assert_eq!(
                formulas::physical::calc_crit(rate, roll),
                java::crit(skill, 1.0, 0.0, roll),
                "calcCrit diverged"
            );
            cases += 1;
        }
    }
    assert!(
        cases >= 3 * ROLLS_1000.len(),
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

/// The shield block follows the official C4 server.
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

/// Rules of the official C4 server.
mod official {
    use super::formulas::physical::ShieldAttack;

    /// A shield blocks when a roll of 0 to 100 is under the rate. The rate is tripled for a
    /// bow, a critical hit and a fatal blow. The block is perfect when a second roll is at
    /// most `DEX bonus * 2`.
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
fn effect_land_rate_matches_java() {
    let mut cases = 0usize;
    for &magic_level in &[-1, 0, 20, 40, 66, 80] {
        // Rates above 99 are left out, because there the game follows the official server,
        // which still rolls.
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
                                    let theirs = java::effect_rate(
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
                    formulas::land_rate::effect_m_atk_mod(
                        m_atk,
                        if bss { 4.0 } else { 1.0 },
                        m_def
                    ),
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

    // S80 and S84 count as S.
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
