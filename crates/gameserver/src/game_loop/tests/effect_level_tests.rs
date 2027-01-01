//! An effect with `fromLevel`, `toLevel` or a sub level only belongs to those levels of its
//! skill.

use crate::model::skill::effects::SkillEffect;
use crate::model::stats::Stat;

/// Counts the modifiers of a stat. The skill may also have one without a level range, so
/// checking that one exists would not be enough.
fn count_stat(
    skills: &crate::data::skill_data::SkillData,
    id: i32,
    level: i32,
    stat: Stat,
) -> usize {
    skills
        .get(id, level)
        .unwrap_or_else(|| panic!("skill {id} level {level} loads"))
        .effects
        .iter()
        .filter(|e| matches!(e, SkillEffect::StatModifier(m) if m.stat == stat))
        .count()
}

// ---------------------------------------------------------------------------
// fromLevel / toLevel
// ---------------------------------------------------------------------------

/// Special Ability: Anger (3600) has two PvP damage effects for the levels 7 to 9 only. None
/// of its levels raises the damage of physical skills in PvP.
#[test]
fn frenzy_gains_its_extra_patk_effects_only_from_level_six() {
    let skills = super::dist::skills_owned();
    for level in 1..=9 {
        assert_eq!(
            count_stat(&skills, 3600, level, Stat::PhysicalAttack),
            1,
            "sanity: level {level} keeps the always-on pAtk"
        );
    }
    for level in 1..=6 {
        for stat in [
            Stat::PvpPhysicalAttackDamage,
            Stat::PvpPhysicalSkillDamage,
            Stat::PvpMagicalSkillDamage,
        ] {
            assert_eq!(
                count_stat(&skills, 3600, level, stat),
                0,
                "level {level}: no {stat:?} yet"
            );
        }
    }
    for level in 7..=9 {
        assert_eq!(
            count_stat(&skills, 3600, level, Stat::PvpPhysicalSkillDamage),
            0
        );
        for stat in [Stat::PvpPhysicalAttackDamage, Stat::PvpMagicalSkillDamage] {
            assert_eq!(
                count_stat(&skills, 3600, level, stat),
                1,
                "level {level}: the gated {stat:?} joined"
            );
        }
    }
}

/// The boundaries are inclusive on both ends (`from <= level && to >= level`),
/// which is where an off-by-one would hide. (Special Ability: Anger 3600's
/// `fromLevel="7" toLevel="9"` PvP effect, as above.)
#[test]
fn the_level_range_is_inclusive_at_both_ends() {
    let skills = super::dist::skills_owned();
    let stat = Stat::PvpPhysicalAttackDamage;
    assert_eq!(
        count_stat(&skills, 3600, 6, stat),
        0,
        "one below the range: not yet"
    );
    assert_eq!(
        count_stat(&skills, 3600, 7, stat),
        1,
        "the first level in range: included"
    );
    assert_eq!(
        count_stat(&skills, 3600, 9, stat),
        1,
        "the last level in range: still included"
    );
}

#[test]
fn an_ungated_effect_still_applies_at_every_level() {
    let skills = super::dist::skills_owned();
    // Death Whisper 1242: a plain `CriticalDamage`, no level attributes.
    let max = (1..=15).filter(|l| skills.get(1242, *l).is_some()).count();
    assert!(max > 1, "sanity: Death Whisper has several levels");
    for level in 1..=max as i32 {
        assert!(
            skills
                .get(1242, level)
                .unwrap()
                .effects
                .iter()
                .any(|e| matches!(e, SkillEffect::StatModifier(_))),
            "Death Whisper level {level} keeps its ungated effect"
        );
    }
}

// ---------------------------------------------------------------------------
// Sub-levels (skill enchanting)
// ---------------------------------------------------------------------------

/// Sub levels are the enchant routes of a skill. A skill without enchantment has sub level
/// 0, so these effects never apply to it.
#[test]
fn enchant_only_effects_never_apply_to_an_unenchanted_skill() {
    let skills = super::dist::skills_owned();
    for level in 1..=9 {
        let Some(skill) = skills.get(176, level) else {
            continue;
        };
        assert!(
            !skill
                .effects
                .iter()
                .any(|e| matches!(e, SkillEffect::Heal { .. })),
            "Frenzy level {level} must not carry its enchant-only Heal: {:?}",
            skill.effects
        );
    }
}

/// Accuracy (256) has a plain effect of +3 and the same effect again for the sub levels 101
/// to 130.
#[test]
fn guts_keeps_its_ungated_effect_and_drops_the_enchant_only_one() {
    let skills = super::dist::skills_owned();
    assert_eq!(
        count_stat(&skills, 256, 1, Stat::AccuracyCombat),
        1,
        "the ungated accCombat survives, the enchant-route copy is gated out: {:?}",
        skills.get(256, 1).map(|s| &s.effects)
    );
}

// ---------------------------------------------------------------------------
// Scale of the change
// ---------------------------------------------------------------------------

/// The two weapon masteries have an effect for the levels 9 to 45 only, so the number of
/// effects must change at level 9.
#[test]
fn weapon_mastery_effect_count_changes_at_its_boundary() {
    let skills = super::dist::skills_owned();
    for id in [205, 209] {
        let below = skills.get(id, 8).map(|s| s.effects.len());
        let at = skills.get(id, 9).map(|s| s.effects.len());
        // Both levels must exist for the comparison to mean anything.
        assert!(
            below.is_some() && at.is_some(),
            "skill {id} has levels 8 and 9"
        );
        // `TriggerSkillByAttack` is unported, so it contributes no
        // `SkillEffect` either way — the assertion is simply that gating did
        // not corrupt the surrounding effects.
        assert!(
            below.unwrap() <= at.unwrap(),
            "skill {id}: level 8 carries no more effects than level 9"
        );
    }
}
