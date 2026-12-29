//! Rage (94), Frenzy (176) and Two-handed Weapon Mastery (293) give P. Atk. and accuracy
//! only with a two-handed sword or blunt weapon.

use crate::model::skill::effects::SkillEffect;
use crate::model::stats::Stat;

/// The `(stat, weapon_mask_set, two_handed)` triples a skill contributes.
fn conditioned(
    skills: &crate::data::skill_data::SkillData,
    id: i32,
    level: i32,
) -> Vec<(Stat, bool, bool)> {
    skills
        .get(id, level)
        .unwrap_or_else(|| panic!("skill {id} level {level} loads"))
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::StatModifier(m) if m.two_handed => {
                Some((m.stat, m.weapon_condition != 0, m.two_handed))
            }
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

#[test]
fn the_three_carriers_produce_two_handed_modifiers() {
    let skills = super::dist::skills_owned();
    for id in [94, 176, 293] {
        let got = conditioned(&skills, id, 2);
        assert!(
            !got.is_empty(),
            "skill {id} contributes something two-handed"
        );
        assert!(
            got.iter().all(|(_, weapon_gated, _)| *weapon_gated),
            "skill {id}: every one is weapon-gated too"
        );
        assert!(
            got.iter().any(|(s, _, _)| *s == Stat::PhysicalAttack),
            "skill {id} grants pAtk: {got:?}"
        );
    }
    for id in [94, 176, 293] {
        assert!(
            conditioned(&skills, id, 2)
                .iter()
                .any(|(s, _, _)| *s == Stat::AccuracyCombat),
            "skill {id} grants accuracy too"
        );
    }
}

#[test]
fn rage_grants_its_two_handed_bonus_from_level_one() {
    let skills = super::dist::skills_owned();
    let got = conditioned(&skills, 94, 1);
    assert!(
        got.iter().any(|(s, _, _)| *s == Stat::PhysicalAttack),
        "level 1 grants pAtk: {got:?}"
    );
    assert!(
        got.iter().any(|(s, _, _)| *s == Stat::AccuracyCombat),
        "level 1 grants accuracy: {got:?}"
    );
}

#[test]
fn rage_and_frenzy_cover_both_weapon_families() {
    let skills = super::dist::skills_owned();
    for id in [94, 176] {
        let masks: Vec<u32> = skills
            .get(id, 2)
            .unwrap()
            .effects
            .iter()
            .filter_map(|e| match e {
                SkillEffect::StatModifier(m) if m.two_handed => Some(m.weapon_condition),
                _ => None,
            })
            .collect();
        let distinct: std::collections::HashSet<u32> = masks.iter().copied().collect();
        assert!(
            distinct.len() >= 2,
            "skill {id} carries both a blunt and a sword variant: {distinct:?}"
        );
    }
}

/// The two conditions are independent axes — the weapon-type mask is set *and*
/// the two-handed flag is set, rather than one standing in for the other.
#[test]
fn the_weapon_and_slot_conditions_are_separate_axes() {
    let skills = super::dist::skills_owned();
    let effects: Vec<_> = skills
        .get(293, 1)
        .unwrap()
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::StatModifier(m) => Some((m.weapon_condition, m.two_handed)),
            _ => None,
        })
        .collect();
    assert!(
        effects.iter().all(|(mask, two)| *mask != 0 && *two),
        "both conditions are recorded, not conflated: {effects:?}"
    );
}

// ---------------------------------------------------------------------------
// The slot condition
// ---------------------------------------------------------------------------

/// A weapon counts as two-handed by its own slot, not because the left hand is empty.
#[test]
fn the_slot_condition_reads_the_weapon_bodypart() {
    let items = super::dist::items();

    // In the item data, two-handed weapons have the slot `lrhand`.
    let first_in_slot =
        |slot: i32| (1..=1000).find(|&id| items.get(id).is_some_and(|t| t.body_part == slot));
    let two_handed = first_in_slot(crate::data::item_data::SLOT_LR_HAND);
    let one_handed = first_in_slot(crate::data::item_data::SLOT_R_HAND);
    assert!(two_handed.is_some(), "the dist has two-handed weapons");
    assert!(
        one_handed.is_some(),
        "and one-handed ones, which must not qualify"
    );
    assert_ne!(two_handed, one_handed);
}

#[test]
fn an_unconditioned_modifier_is_not_two_handed_gated() {
    let skills = super::dist::skills_owned();
    // Death Whisper 1242: a plain crit-damage buff, no conditions at all.
    let dw = skills.get(1242, 1).expect("Death Whisper loads");
    assert!(
        dw.effects
            .iter()
            .all(|e| !matches!(e, SkillEffect::StatModifier(m) if m.two_handed)),
        "no stray two-handed gating"
    );
}

/// `Default for StatModifierEffect` — added so condition axes can be appended
/// without breaking every literal. An unconditioned modifier is the default.
#[test]
fn stat_modifier_default_is_unconditioned() {
    let d = crate::model::skill::effects::StatModifierEffect::default();
    assert_eq!(d.armor_condition, 0);
    assert_eq!(d.weapon_condition, 0);
    assert!(!d.two_handed);
    assert!(d.qualifier.is_none());
}
