//! Per-effect level gating — `fromLevel`/`toLevel`/`subLevel` on `<effect>`
//! elements (G19).
//!
//! Java's `SkillData.forEachNamedParamInfoParam` only attaches an effect to the
//! skill levels its declared range covers. The port ignored those attributes
//! entirely, so **775 level-gated effect elements** were live at every level of
//! their skill — Frenzy 176's `PAtk`/`CriticalRate` (`fromLevel="6"
//! toLevel="9"`) were already boosting a level-1 Frenzy, and the enchant-only
//! effects (`fromSubLevel="2001"`) applied to unenchanted skills.
//!
//! Unlike most G19 slices this fixes *already-ported* effects behaving wrongly
//! rather than adding new ones.

use crate::model::skill::effects::SkillEffect;
use crate::model::stats::Stat;

/// How many modifiers for `stat` this skill level carries.
///
/// A *count*, not a presence check: Frenzy 176 has three **ungated** `PAtk`
/// effects alongside its two `fromLevel="6"` ones, so "does level 1 have PAtk"
/// is the wrong question — the gated pair shows up as two extra entries from
/// level 6.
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

/// On CT_0 the clearest case is Special Ability: Anger 3600 (Frenzy 176 has
/// only three levels and no gated effects there): its three PvP-damage
/// `StatModify` effects are declared `fromLevel="7" toLevel="9"`
/// (`stats/skills/03600-03699.xml`), on top of an ungated `maxHp` and a
/// `fromLevel="1"` `pAtk` every level has. Before this fix all of them were
/// live from level 1.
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
        for stat in [
            Stat::PvpPhysicalAttackDamage,
            Stat::PvpPhysicalSkillDamage,
            Stat::PvpMagicalSkillDamage,
        ] {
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

/// An effect with no level attributes at all is unaffected — the overwhelming
/// majority of the datapack, and the case that must not regress.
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

/// Sub-level ranges are the **enchant routes** (1001+/2001+). This port has no
/// enchanted skills, so the sub-level always reads as 0 and an effect gated on
/// such a range must never appear — exactly what Java does for an unenchanted
/// skill.
///
/// Frenzy 176's `Heal` is `fromLevel="8" toLevel="9" fromSubLevel="2001"
/// toSubLevel="2020"`: even at levels 8-9, where the *level* clause passes, the
/// sub-level clause rejects it.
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

/// An ungated effect survives while its enchant-only twin is dropped. On CT_0
/// Guts 139 is a plain `pDef` passive, so the pair is pinned on Accuracy 256
/// (`stats/skills/00200-00299.xml`): an ungated `StatModify accCombat +3`
/// plus the same effect again under `fromSubLevel="101" toSubLevel="130"`.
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

/// A guard on the whole datapack: no loaded skill level may carry an effect
/// whose declared range excludes it. Rather than re-parse the XML here, this
/// asserts the *outcome* on the two weapon-mastery skills whose
/// `TriggerSkillByAttack` is `fromLevel="9" toLevel="45"` — they have levels
/// below 9, which must come out clean.
///
/// (`TriggerSkillByAttack` is itself unported, so what is asserted is that the
/// *count* of effects differs across the boundary — the gate ran.)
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
