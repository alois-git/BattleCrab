//! `calcHeal` — the healed amount.

/// The amount of a heal before the target's own heal bonus, as on the official
/// C4 server (`CSkillEffect_i_heal::Instant`, 0x7a7f70).
///
/// A spiritshot doubles the magic attack under the root (a blessed one
/// multiplies it by four) and adds a bonus that grows with the magic level of
/// the skill, 2.4 times as large with a blessed shot. CT_0 adds the MP cost of
/// the skill instead, and not for a fighter.
///
/// A static skill heals its bare power.
pub fn calc_heal(
    power: f64,
    m_atk: f64,
    sps: bool,
    bss: bool,
    skill_magic_level: i32,
    is_static: bool,
) -> f64 {
    if is_static {
        return power;
    }
    let (m_atk_factor, shot_bonus_factor) = if bss {
        (4.0, 2.4)
    } else if sps {
        (2.0, 1.0)
    } else {
        (1.0, 0.0)
    };
    power
        + (m_atk * m_atk_factor).sqrt()
        + spiritshot_heal_bonus(skill_magic_level, m_atk) * shot_bonus_factor
}

/// The bonus of a normal spiritshot. A caster whose magic attack is lower than
/// expected at the magic level of the skill gets less.
fn spiritshot_heal_bonus(skill_magic_level: i32, m_atk: f64) -> f64 {
    let level = f64::from(skill_magic_level);
    let bonus = 0.0116 * level.powi(2) + 0.6371 * level + 6.4512;
    let expected_m_atk = 0.007 * level.powi(3) - 0.00004 * level.powi(4) - 0.1923 * level.powi(2)
        + 3.6064 * level
        - 1.0966;
    let missing_m_atk = (expected_m_atk - m_atk).max(0.0);
    (bonus - missing_m_atk / 5.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_heals(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-3, "{actual} is not {expected}");
    }

    /// At magic level 74 a spiritshot is worth 117 HP and a blessed one 281 HP
    /// on top of the magic attack.
    #[test]
    fn a_spiritshot_adds_a_bonus_by_the_level_of_the_skill() {
        const BONUS: f64 = 117.1182;
        assert_heals(calc_heal(716.0, 2500.0, false, false, 74, false), 766.0);
        assert_heals(
            calc_heal(716.0, 2500.0, true, false, 74, false),
            716.0 + 5000.0_f64.sqrt() + BONUS,
        );
        assert_heals(
            calc_heal(716.0, 2500.0, false, true, 74, false),
            816.0 + BONUS * 2.4,
        );
    }

    #[test]
    fn a_weak_caster_gets_less_of_the_bonus() {
        let bonus_at = |m_atk: f64| {
            calc_heal(0.0, m_atk, true, false, 74, false) - (m_atk * 2.0).sqrt()
        };
        assert!(bonus_at(700.0) < bonus_at(2500.0));
        assert!(bonus_at(700.0) > 0.0);
        assert_heals(bonus_at(1.0), 0.0);
    }

    #[test]
    fn a_static_skill_heals_its_bare_power() {
        assert_eq!(calc_heal(83.0, 50.0, true, true, 40, true), 83.0);
    }
}
