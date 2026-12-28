//! Formulas that scale a result by the level gap or the config multipliers
//! rather than by combat stats, plus `calcAtkBreak`.

/// CT_0 `Attackable.calculateExpAndSp`'s level-gap multiplier: full exp and
/// SP up to 5 levels above the mob, then ÷1.2 per further level (+6 → 0.83,
/// +10 → 0.40). The official C4 server uses the same curve
/// (`(5/6)^(diff − 5)`). No penalty when the mob is the higher one.
pub fn exp_sp_level_gap_multiplier(attacker_level: i32, npc_level: i32) -> f64 {
    let levels_above = attacker_level - npc_level;
    if levels_above > 5 {
        (5.0f64 / 6.0).powi(levels_above - 5)
    } else {
        1.0
    }
}

/// CT_0 `NpcTemplate.calculateDrops`' raid item-drop chance, in percent: a
/// raid or grand boss loses 15 % per level once the killer is 3 or more levels
/// above it, so nothing drops from 9 levels above. The official C4 server
/// uses the same rule. Ordinary monsters use the `DropItem*LevelDifference`
/// curve instead.
pub fn raid_item_drop_gap_chance(killer_level: i32, boss_level: i32) -> f64 {
    let levels_above = (killer_level - boss_level) as f64;
    (100.0 - 15.0 * (levels_above - 2.0)).clamp(0.0, 100.0)
}

/// `Util.map(value, min, max, targetMin, targetMax)` with the clamping Java's
/// `constrain` performs first — used by the drop level-gap chances.
pub fn map_range(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    let value = value.clamp(from_min.min(from_max), from_min.max(from_max));
    (value - from_min) * (to_max - to_min) / (from_max - from_min) + to_min
}

/// A hit taken by a creature that is casting a spell.
pub struct HitOnCaster {
    pub damage: f64,
    pub caster_max_hp: f64,
    pub caster_level: i32,
    pub caster_men: i32,
    pub attacker_level: i32,
    /// `Stat::AttackCancel`: Concentration level 6 takes 53 off the damage
    /// that counts here.
    pub cancel_damage_add: f64,
    pub cancel_damage_factor: f64,
}

/// The chance that a hit interrupts the spell, from the official C4 server
/// (`CSkillAction2::OnDamaged`, 0x6b0aa0). It is twice the share of the
/// caster's max HP that the hit takes, up to 98 %. A hit too small for the
/// caster's level and MEN has a flat 5 % chance instead.
///
/// For example, with equal levels and 40 MEN, a hit for 10 % of max HP
/// interrupts 20 % of the time, and a hit for 4 % interrupts 5 % of the time.
pub fn cast_interruption_chance_percent(hit: &HitOnCaster) -> i32 {
    let counted_damage =
        (hit.damage.trunc() * hit.cancel_damage_factor + hit.cancel_damage_add).trunc();
    let max_hp_share = counted_damage / hit.caster_max_hp.max(1.0);
    let resisted_max_hp_percent =
        f64::from(hit.caster_level) + f64::from(hit.caster_men) / 8.0
            - f64::from(hit.attacker_level);
    if resisted_max_hp_percent < max_hp_share * 100.0 {
        ((max_hp_share * 200.0) as i32).clamp(0, 98)
    } else {
        5
    }
}

/// `Formulas.calcAtkBreak`, the CT_0 rule. Only `CpDamPercent` still uses it.
/// Hits follow [`cast_interruption_chance_percent`]. `men_bonus` is the target's `BaseStat.MEN` bonus;
/// `roll` is `Rnd.get(100)`. `cancel_add`/`cancel_mul` are the target's
/// `Stat.ATTACK_CANCEL` modifiers (Java `getStat().getValue(ATTACK_CANCEL,
/// init)`), which buffs like Concentration lower. The raid/HP-blocked/
/// channeling guards still don't apply to players yet.
///
/// `applies` is Java's `init > 0` test — it starts at **0** and only reaches
/// 15 when a branch of `AltGameCancelByHit` matches what the target is doing
/// (`ALT_GAME_CANCEL_CAST` while casting abortably, `ALT_GAME_CANCEL_BOW`
/// while mid-shot with a bow). `init <= 0` returns `false` outright, so with
/// the key set to neither, damage interrupts nothing at all. The port used to
/// hardcode the 15, which meant a cast was always interruptible however the
/// key was set.
pub fn calc_atk_break(
    dmg: f64,
    men_bonus: f64,
    roll: i32,
    cancel_add: f64,
    cancel_mul: f64,
    applies: bool,
) -> bool {
    if !applies {
        return false;
    }
    let init = 15.0 + (13.0 * dmg).sqrt() - (men_bonus * 100.0 - 100.0);
    let rate = (init * cancel_mul + cancel_add).clamp(1.0, 99.0);
    (roll as f64) < rate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Full exp up to +5 levels above the mob, then ÷1.2 per level.
    #[test]
    fn exp_gap_multiplier() {
        assert_eq!(exp_sp_level_gap_multiplier(10, 20), 1.0);
        assert_eq!(exp_sp_level_gap_multiplier(15, 10), 1.0);
        assert!((exp_sp_level_gap_multiplier(16, 10) - 5.0 / 6.0).abs() < 1e-12);
        assert!((exp_sp_level_gap_multiplier(20, 10) - 0.401_877).abs() < 1e-6);
    }

    /// Raid bosses: full chance up to +2 levels, −15 % per level after, none
    /// from +9.
    #[test]
    fn raid_item_drop_gap_chance_falls_15_percent_a_level() {
        assert_eq!(raid_item_drop_gap_chance(30, 40), 100.0);
        assert_eq!(raid_item_drop_gap_chance(42, 40), 100.0);
        assert_eq!(raid_item_drop_gap_chance(43, 40), 85.0);
        assert_eq!(raid_item_drop_gap_chance(48, 40), 10.0);
        assert_eq!(raid_item_drop_gap_chance(49, 40), 0.0);
        assert_eq!(raid_item_drop_gap_chance(60, 40), 0.0);
    }

    fn interruption_percent(damage: f64, attacker_level: i32) -> i32 {
        cast_interruption_chance_percent(&HitOnCaster {
            damage,
            caster_max_hp: 1000.0,
            caster_level: 40,
            caster_men: 40,
            attacker_level,
            cancel_damage_add: 0.0,
            cancel_damage_factor: 1.0,
        })
    }

    #[test]
    fn cast_interruption_chance_follows_the_share_of_max_hp() {
        assert_eq!(interruption_percent(100.0, 40), 20);
        assert_eq!(interruption_percent(40.0, 40), 5);
        assert_eq!(interruption_percent(600.0, 40), 98);
        // MEN 40 resists hits up to 5 % of max HP between equal levels.
        assert_eq!(interruption_percent(50.0, 40), 5);
        assert_eq!(interruption_percent(51.0, 40), 10);
        // Ten levels below the caster, the limit is 15 %.
        assert_eq!(interruption_percent(150.0, 30), 5);
        assert_eq!(interruption_percent(160.0, 30), 32);
        // Far above the caster, even a tiny hit counts in full.
        assert_eq!(interruption_percent(10.0, 60), 2);
    }

    #[test]
    fn concentration_takes_damage_off_the_interruption_chance() {
        let chance = |cancel_damage_add, cancel_damage_factor| {
            cast_interruption_chance_percent(&HitOnCaster {
                damage: 200.0,
                caster_max_hp: 1000.0,
                caster_level: 40,
                caster_men: 40,
                attacker_level: 40,
                cancel_damage_add,
                cancel_damage_factor,
            })
        };
        assert_eq!(chance(0.0, 1.0), 40);
        assert_eq!(chance(-50.0, 1.0), 30);
        assert_eq!(chance(-300.0, 1.0), 5);
        assert_eq!(chance(0.0, 0.75), 30);
        assert_eq!(chance(0.0, 1.5), 60);
    }

    /// `Util.map` with constrain: the drop level-gap scaling from 100% at
    /// −min to the floor at −max, clamped outside.
    #[test]
    fn map_range_matches_util_map() {
        assert!((map_range(-8.0, -15.0, -8.0, 10.0, 100.0) - 100.0).abs() < 1e-9);
        assert!((map_range(-15.0, -15.0, -8.0, 10.0, 100.0) - 10.0).abs() < 1e-9);
        assert!(
            (map_range(-20.0, -15.0, -8.0, 10.0, 100.0) - 10.0).abs() < 1e-9,
            "clamped below"
        );
        assert!(
            (map_range(3.0, -15.0, -8.0, 10.0, 100.0) - 100.0).abs() < 1e-9,
            "clamped above"
        );
    }

    /// Neutral MEN (bonus 1.0): rate = 15 + √(13·dmg), clamped to [1, 99].
    #[test]
    fn atk_break_rate_and_clamps() {
        // dmg 100 → 15 + √1300 ≈ 51.06: roll 51 breaks, 52 doesn't.
        assert!(calc_atk_break(100.0, 1.0, 51, 0.0, 1.0, true));
        assert!(!calc_atk_break(100.0, 1.0, 52, 0.0, 1.0, true));
        // Huge MEN bonus can't push the rate below 1%.
        assert!(calc_atk_break(0.0, 2.0, 0, 0.0, 1.0, true));
        assert!(!calc_atk_break(0.0, 2.0, 1, 0.0, 1.0, true));
        // Massive damage caps at 99% — roll 99 still survives.
        assert!(!calc_atk_break(1e9, 1.0, 99, 0.0, 1.0, true));
    }

    /// `Stat.ATTACK_CANCEL`: Concentration's -18 DIFF lowers the interrupt rate
    /// (≈51.06 → ≈33.06), so a roll of 40 now survives where it broke before.
    #[test]
    fn atk_break_honors_cancel_stat() {
        assert!(
            calc_atk_break(100.0, 1.0, 40, 0.0, 1.0, true),
            "no buff: 40 < 51.06 breaks"
        );
        assert!(
            !calc_atk_break(100.0, 1.0, 40, -18.0, 1.0, true),
            "Concentration: 40 > 33.06 survives"
        );
    }
}
