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
