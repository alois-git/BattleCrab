//! Cast and attack timing (CT_0): `SkillCaster.calcSkillTiming`,
//! `Formulas.calcAtkSpd`, and the swing/hit intervals.

use crate::data::item_data::kinds::WeaponType;
use crate::model::components::stats::CombatStats;
use crate::model::skill::Skill;

/// CT_0 `Formulas.calcAtkSpd` — a time scaled by the caster's speed: magic
/// by `getMAtkSpd()` against 333, everything else by `getPAtkSpd()` against
/// 300.
pub fn calc_atk_spd(combat: &CombatStats, skill: &Skill, skill_time: f64) -> i32 {
    if skill.magic_type == 1 {
        ((skill_time / combat.m_atk_spd.max(1) as f64) * 333.0) as i32
    } else {
        ((skill_time / combat.p_atk_spd.max(1) as f64) * 300.0) as i32
    }
}

/// CT_0 `SkillCaster.calcSkillTiming` → `(hit_ms, cancel_ms, cool_ms)`:
///
/// ```java
/// int skillTime = skill.getHitTime();
/// if (!skill.isChanneling() || (skill.getChannelingSkillId() == 0)) {
///     if (!skill.isStatic()) skillTime = Formulas.calcAtkSpd(creature, skill, skillTime);
///     if (skill.isMagic() && (spiritshot || blessed spiritshot charged)) skillTime = (int) (0.6 * skillTime);
/// }
/// if (skill.isMagic() && ((hitTime + coolTime) > 550) && (skillTime < 550)) skillTime = 550;
/// else if (!skill.isStatic() && ((hitTime + coolTime) >= 500) && (skillTime < 500)) skillTime = 500;
/// _hitTime = Math.max(skillTime - 400, 0);
/// _cancelTime = Math.min(skillTime, 400);
/// _coolTime = Formulas.calcAtkSpd(creature, skill, skill.getCoolTime());
/// ```
///
/// The client is shown `hit + cancel` — the whole cast. Shared by players
/// and NPCs: both read their finalized speeds.
pub fn calc_cast_times(
    combat: &CombatStats,
    skill: &Skill,
    spiritshot_charged: bool,
) -> (i32, i32, i32) {
    let is_magic = skill.magic_type == 1;
    let is_static = skill.magic_type == 2;
    let channeling = skill.operate_type == crate::model::skill::target::OperateType::Channeling
        && skill.channeling_skill_id != 0;
    let mut skill_time = skill.hit_time;
    if !channeling {
        if !is_static {
            skill_time = calc_atk_spd(combat, skill, skill_time as f64);
        }
        if is_magic && spiritshot_charged {
            skill_time = (0.6 * skill_time as f64) as i32;
        }
    }
    let base_total = skill.hit_time + skill.cool_time;
    if is_magic && base_total > 550 && skill_time < 550 {
        skill_time = 550;
    } else if !is_static && base_total >= 500 && skill_time < 500 {
        skill_time = 500;
    }
    let hit = (skill_time - 400).max(0);
    let cancel = skill_time.min(400);
    let cool = calc_atk_spd(combat, skill, skill.cool_time as f64);
    (hit, cancel, cool)
}

/// `Formulas.calculateTimeBetweenAttacks`: full swing period in ms.
pub fn calculate_time_between_attacks(p_atk_spd: i32) -> i32 {
    (500_000 / p_atk_spd.max(1)).max(50)
}

/// CT_0 `Formulas.calculateTimeToHit` — when the damage lands within the
/// swing: a bow at 0.95, a dual weapon's first hit at 0.2726 and its second
/// at 0.6, other two-handers at 0.735 and one-handers at 0.644.
pub fn calculate_time_to_hit(
    total_attack_time: i32,
    weapon_type: WeaponType,
    two_handed: bool,
    second_hit: bool,
) -> i32 {
    let t = total_attack_time as f64;
    let f = match weapon_type {
        WeaponType::Bow => 0.95,
        WeaponType::Dual | WeaponType::DualFist | WeaponType::DualDagger => {
            if second_hit {
                0.6
            } else {
                0.2726
            }
        }
        _ => {
            if two_handed {
                0.735
            } else {
                0.644
            }
        }
    };
    (t * f) as i32
}

/// CT_0 `Formulas.calculateReuseTime` — a bow's reload after a shot:
/// `weapon.getReuseDelay() · 333 / getPAtkSpd()`.
pub fn calculate_reuse_time(reuse_delay: i32, p_atk_spd: i32) -> i32 {
    (reuse_delay * 333) / p_atk_spd.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_between_attacks_matches_java() {
        assert_eq!(calculate_time_between_attacks(300), 1666);
        assert_eq!(calculate_time_between_attacks(1_000_000), 50);
    }

    #[test]
    fn time_to_hit_fractions() {
        assert_eq!(
            calculate_time_to_hit(1666, WeaponType::Sword, false, false),
            1072
        );
        assert_eq!(
            calculate_time_to_hit(1666, WeaponType::Sword, true, false),
            1224
        );
        assert_eq!(
            calculate_time_to_hit(1000, WeaponType::Bow, true, false),
            950
        );
        assert_eq!(
            calculate_time_to_hit(1000, WeaponType::Dual, true, false),
            272
        );
        assert_eq!(
            calculate_time_to_hit(1000, WeaponType::Dual, true, true),
            600
        );
    }

    #[test]
    fn cast_times_scale_by_speed_and_floor() {
        let combat = CombatStats {
            m_atk_spd: 333,
            p_atk_spd: 300,
            ..Default::default()
        };
        let mut skill = Skill {
            magic_type: 1,
            hit_time: 4000,
            cool_time: 0,
            ..Default::default()
        };
        // Base speed: `(4000 / 333) · 333` is 3999.99…, truncated to 3999.
        assert_eq!(calc_cast_times(&combat, &skill, false), (3599, 400, 0));
        // Spiritshot: ×0.6 → 2399.
        assert_eq!(calc_cast_times(&combat, &skill, true), (1999, 400, 0));
        // Fast cast floors at 550 for a magic skill.
        let fast = CombatStats {
            m_atk_spd: 3330,
            ..combat
        };
        assert_eq!(calc_cast_times(&fast, &skill, false), (150, 400, 0));
        // Static skills keep their time.
        skill.magic_type = 2;
        assert_eq!(calc_cast_times(&fast, &skill, false), (3600, 400, 0));
    }
}
