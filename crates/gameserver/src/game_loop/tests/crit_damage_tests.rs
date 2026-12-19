//! Critical-damage stats (G19).
//!
//! `CriticalDamage`/`CriticalDamageAdd` were parsed into `StatModifiers` and
//! then read by **nobody** — all three damage formulas hard-coded a ×2 crit.
//! So Death Whisper 1242, Focus Attack 317, Vicious Stance 312, Frenzy 176,
//! Dance of Fire 274 and 13 other learnable skills were completely inert.
//! Found by scanning for `Stat` variants with no consumer, the check the
//! previous slice's post-mortem called for.

use super::*;

use crate::model::components::stats::StatModifiers;
use crate::model::movement::Position;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::{Stat, StatQualifier};

const DIST: &str = crate::data::DIST_GAME;

/// The `(stat, amount)` pairs a skill contributes with no qualifier.
fn plain_mods(
    skills: &crate::data::skill_data::SkillData,
    id: i32,
    level: i32,
) -> Vec<(Stat, f64)> {
    skills
        .get(id, level)
        .unwrap_or_else(|| panic!("skill {id} loads"))
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::StatModifier(m) if m.qualifier.is_none() => Some((m.stat, m.amount)),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Stat plumbing
// ---------------------------------------------------------------------------

/// `CriticalDamagePosition` is **multiplicative with identity 1.0**, unlike the
/// additive move-type map — mixing the two up would make an unqualified stat
/// read as a ×0 (or a missing one as +1).
#[test]
fn position_qualified_stats_multiply_from_one() {
    let mut mods = StatModifiers::default();
    assert_eq!(
        mods.position_value(Stat::CriticalDamage, Position::Back),
        1.0,
        "absent reads as 1.0, not 0.0"
    );

    model::stat_finalize::apply_modifier(
        &mut mods,
        &model::skill::effects::StatModifierEffect {
            stat: Stat::CriticalDamage,
            mode: model::stats::StatModifierType::Per,
            amount: 30.0,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: Some(StatQualifier::Position(Position::Back)),
            two_handed: false,
            hp_percent: 0,
        },
    );
    assert!(
        mods.mul.is_empty(),
        "a position-qualified effect must not leak into the plain mul map"
    );
    assert!(
        (mods.position_value(Stat::CriticalDamage, Position::Back) - 1.3).abs() < 1e-9,
        "+30% → ×1.3"
    );
    assert_eq!(
        mods.position_value(Stat::CriticalDamage, Position::Front),
        1.0,
        "and only from behind"
    );
}

// ---------------------------------------------------------------------------
// Real dist data
// ---------------------------------------------------------------------------

/// Death Whisper 1242 — the buff this whole slice is really about — parses to a
/// `PER` `CriticalDamage` modifier. Before the consumers landed it pumped this
/// stat and nothing read it.
#[test]
fn death_whisper_grants_a_critical_damage_multiplier() {
    let skills = dist::skills_owned();
    let mods = plain_mods(&skills, 1242, 1);
    let crit = mods
        .iter()
        .find(|(s, _)| *s == Stat::CriticalDamage)
        .expect("Death Whisper pumps CriticalDamage");
    assert!(crit.1 > 0.0, "and by a positive amount, got {}", crit.1);
}

/// A representative spread of the 18 learnable `CriticalDamage` skills all
/// reach `Stat::CriticalDamage` (PER) or `CriticalDamageAdd` (DIFF).
#[test]
fn learnable_critical_damage_skills_all_reach_a_crit_stat() {
    let skills = dist::skills_owned();
    // CT_0 (`stats/skills/*.xml`): Frenzy 176 and Prophecy of Fire 1356 carry
    // no crit-damage stat on CT_0, so the Bear/Hawk Spirit Totems (76, 425 —
    // `critDmg` +20/+30 PER) take their places.
    for id in [76, 193, 274, 312, 317, 401, 414, 420, 425, 1242, 1253, 1363] {
        let mods = plain_mods(&skills, id, 1);
        assert!(
            mods.iter()
                .any(|(s, _)| matches!(s, Stat::CriticalDamage | Stat::CriticalDamageAdd)),
            "skill {id} contributes a crit-damage stat, got {mods:?}"
        );
    }
}

/// Focus Death 355 carries **two** position-qualified entries with opposite
/// signs — front `-30%` and back `+90%` — so the skill makes you worse at
/// crit-damage head-on and far better from behind. That asymmetry is the
/// whole point of the effect, and it only survives because the position map is
/// multiplicative: `-30` becomes ×0.7, not a subtraction.
#[test]
fn focus_death_penalises_frontal_crits_and_rewards_backstabs() {
    let skills = dist::skills_owned();
    let qualified: Vec<_> = skills
        .get(355, 1)
        .expect("Focus Death loads")
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::StatModifier(m) => match m.qualifier {
                Some(StatQualifier::Position(p)) => Some((m.stat, p, m.amount)),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(
        qualified,
        vec![
            (Stat::CriticalDamage, Position::Front, -30.0),
            (Stat::CriticalDamage, Position::Back, 90.0),
        ],
        "both halves of the effect parse, with their real signs"
    );

    // And they fold to the multipliers the formula reads.
    let mut mods = StatModifiers::default();
    for e in &skills.get(355, 1).unwrap().effects {
        if let SkillEffect::StatModifier(m) = e {
            model::stat_finalize::apply_modifier(&mut mods, m);
        }
    }
    assert!(
        (mods.position_value(Stat::CriticalDamage, Position::Front) - 0.7).abs() < 1e-9,
        "front -30% → ×0.7"
    );
    assert!(
        (mods.position_value(Stat::CriticalDamage, Position::Back) - 1.9).abs() < 1e-9,
        "back +90% → ×1.9"
    );
    assert_eq!(
        mods.position_value(Stat::CriticalDamage, Position::Side),
        1.0,
        "side is untouched"
    );
}

/// Prophecy of Wind grants the magic-crit multiplier. On CT_0 the learnable
/// Prophecy of Wind 1357 has no `mCritPower`; the datapack's only carrier is
/// Master's Blessing - Prophecy of Wind 7063 (`mCritPower +20 PER`,
/// `stats/skills/07000-07099.xml`).
#[test]
fn prophecy_of_wind_grants_magic_critical_damage() {
    let skills = dist::skills_owned();
    let mods = plain_mods(&skills, 7063, 1);
    assert!(
        mods.iter()
            .any(|(s, a)| *s == Stat::MagicCriticalDamage && *a == 20.0),
        "Master's Blessing - Prophecy of Wind pumps MagicCriticalDamage +20, got {mods:?}"
    );
}

/// End to end through the passive path: a player who has learned a
/// `CriticalDamage` skill carries the multiplier in `StatModifiers.mul`, which
/// is exactly what `crit_damage_auto` reads.
#[test]
fn learned_crit_damage_passive_folds_into_stat_modifiers() {
    let (link_tx, _link_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_tx, _db_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut data = GameData::for_test();
    data.player_templates = dist::player_templates_owned();
    data.stat_bonus = crate::data::stat_bonus::StatBonus::load_from(DIST);
    data.item_data = dist::items_owned();
    data.skill_data = dist::skills_owned();
    let world = World::new(link_tx, 7, 3, 0, data, db_tx);

    let bare = Player::from_char(&world.data, &dummy_char(4301, "Bare"));
    assert_eq!(
        bare.stat_modifiers.add.get(&Stat::CriticalDamageAdd),
        None,
        "no skill: no modifier at all"
    );

    // Skill 193 "Critical Damage" — a genuine `operateType=P` passive, and a
    // `mode=DIFF` one, so it feeds the *flat* `CriticalDamageAdd` rather than
    // the multiplier. (Most of the headline crit skills — Vicious Stance 312,
    // Focus Attack 317 — are *toggles*, which land through the buff path and
    // so are correctly absent from a freshly built `Player`.)
    let mut chr = dummy_char(4302, "Crit");
    chr.skills = vec![(193, 1, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    let add = bundle
        .stat_modifiers
        .add
        .get(&Stat::CriticalDamageAdd)
        .copied()
        .unwrap_or(0.0);
    assert!(
        (add - 32.0).abs() < 1e-9,
        "Critical Damage lvl 1 is a flat +32 cAtkAdd, got {add}"
    );
    // Which, per the bracketing test above, is worth 32·77/pDef on a crit —
    // far more than its face value suggests.
    assert_eq!(
        bundle.stat_modifiers.mul.get(&Stat::CriticalDamage),
        None,
        "a DIFF effect never touches the multiplier"
    );
}

// ---------------------------------------------------------------------------
// The blow formula's own crit block (formula-parity pass)
// ---------------------------------------------------------------------------
