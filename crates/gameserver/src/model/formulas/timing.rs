//! Cast times (official C4) and the swing/hit intervals of an attack (CT_0).

use crate::data::item_data::kinds::WeaponType;
use crate::model::components::stats::CombatStats;
use crate::model::skill::Skill;

/// Attack and casting speed at which a skill takes exactly its nominal time.
const REFERENCE_SPEED: f64 = 333.0;

/// A charged spiritshot makes a magic skill 40 % faster.
const SPIRITSHOT_SPEED_FACTOR: f64 = 1.4;

/// The last part of every cast, after the skill has been launched: it can no
/// longer be interrupted, and its effect lands at the end.
const SHORTEST_CANCEL_WINDOW_MS: i32 = 500;

/// How long a skill takes, as official C4 computes it (`CSkillAction2`):
/// `(launch_ms, cancel_ms, cool_ms)`. The effect lands after
/// `launch_ms + cancel_ms`, which is also the time shown to the client.
///
/// Magic skills use casting speed, faster by 40 % with a spiritshot, and the
/// others attack speed; static skills keep their time. Example: a 4 s nuke at
/// casting speed 333 takes 4 s, or 2.86 s with a spiritshot.
///
/// Differs from CT_0, which measures physical skills against 300, cuts only
/// the hit time to 60 % for a spiritshot and has a window of 400 ms. A skill
/// without hit and cool time stays instant, and a channeled skill keeps its
/// time because its ticks have their own clock.
pub fn calc_cast_times(
    combat: &CombatStats,
    skill: &Skill,
    spiritshot_charged: bool,
) -> (i32, i32, i32) {
    if skill.hit_time <= 0 && skill.cool_time <= 0 {
        return (0, 0, 0);
    }
    let speed_factor = match skill.magic_type {
        1 => {
            let shot_factor = if spiritshot_charged {
                SPIRITSHOT_SPEED_FACTOR
            } else {
                1.0
            };
            f64::from(combat.m_atk_spd.max(1)) / REFERENCE_SPEED * shot_factor
        }
        2 => 1.0,
        _ => f64::from(combat.p_atk_spd.max(1)) / REFERENCE_SPEED,
    };
    let scaled_ms = |nominal_ms: i32| (f64::from(nominal_ms) / speed_factor).round() as i32;

    let is_channeled = skill.operate_type == crate::model::skill::target::OperateType::Channeling
        && skill.channeling_skill_id != 0;
    let total_ms = if is_channeled {
        skill.hit_time
    } else {
        scaled_ms(skill.hit_time)
    };
    let cancel_ms =
        scaled_ms((skill.hit_cancel_time * 1000.0) as i32).max(SHORTEST_CANCEL_WINDOW_MS);
    let launch_ms = (total_ms - cancel_ms).max(0);
    (launch_ms, cancel_ms, scaled_ms(skill.cool_time))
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
            p_atk_spd: 333,
            ..Default::default()
        };
        let mut skill = Skill {
            magic_type: 1,
            hit_time: 4000,
            cool_time: 0,
            ..Default::default()
        };
        assert_eq!(calc_cast_times(&combat, &skill, false), (3500, 500, 0));
        assert_eq!(calc_cast_times(&combat, &skill, true), (2357, 500, 0));
        // The effect never lands before the 500 ms of the cancel window.
        let fast = CombatStats {
            m_atk_spd: 3330,
            ..combat
        };
        assert_eq!(calc_cast_times(&fast, &skill, false), (0, 500, 0));
        // Static skills keep their time.
        skill.magic_type = 2;
        assert_eq!(calc_cast_times(&fast, &skill, false), (3500, 500, 0));
        // Physical skills, their cool time included, follow the attack speed.
        skill.magic_type = 0;
        skill.cool_time = 1000;
        let twice_as_fast = CombatStats {
            p_atk_spd: 666,
            ..combat
        };
        assert_eq!(
            calc_cast_times(&twice_as_fast, &skill, true),
            (1500, 500, 500)
        );
        // Nothing to wait for.
        skill.hit_time = 0;
        skill.cool_time = 0;
        assert_eq!(calc_cast_times(&combat, &skill, false), (0, 0, 0));
    }
}
