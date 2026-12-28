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

/// The part of a player's swing after which his (last) blow lands, as on the
/// official C4 server.
pub fn player_hit_time_factor(weapon_type: WeaponType, two_handed: bool) -> f64 {
    match weapon_type {
        WeaponType::Bow => 44.0 / 45.0,
        _ if is_dual(weapon_type) => 0.6,
        _ if two_handed => 11.0 / 15.0,
        _ => ONE_HANDED_HIT_TIME_FACTOR,
    }
}

/// Used for one-handed weapons, and for a monster without its own `<hitTime>`.
pub const ONE_HANDED_HIT_TIME_FACTOR: f64 = 29.0 / 45.0;

/// A pair of weapons hits twice in one swing. When the last blow lands after
/// 600 ms, a player's first one lands after 273 ms.
pub const PLAYER_FIRST_DUAL_HIT_SHARE: f64 = 1.0 - 0.6 / 1.1;
pub const NPC_FIRST_DUAL_HIT_SHARE: f64 = 1.0 - 17.0 / 39.0;

/// Weapon types that strike twice in one swing.
pub fn is_dual(weapon_type: WeaponType) -> bool {
    matches!(
        weapon_type,
        WeaponType::Dual | WeaponType::DualBlunt | WeaponType::DualDagger | WeaponType::DualFist
    )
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
    fn the_blow_lands_at_the_official_c4_part_of_the_swing() {
        let hit_ms = |weapon_type, two_handed| {
            (1000.0 * player_hit_time_factor(weapon_type, two_handed)) as i32
        };
        assert_eq!(hit_ms(WeaponType::Sword, false), 644);
        assert_eq!(hit_ms(WeaponType::Sword, true), 733);
        assert_eq!(hit_ms(WeaponType::Bow, true), 977);
        assert_eq!(hit_ms(WeaponType::Dual, true), 600);
        assert_eq!((600.0 * PLAYER_FIRST_DUAL_HIT_SHARE) as i32, 272);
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
