//! `ResistDDMagic` → `Stat::MAGIC_SUCCESS_RES` (G19).
//!
//! Anti Magic 146 and M. Def. 147 are mage-defence passives that make incoming
//! spells more likely to be resisted. The port fixed Java's `resModifier` at
//! 1.0 on the grounds that the only *items* touching `magicSuccRes` declare it
//! additively — which overlooked that **skills** grant it multiplicatively,
//! which is exactly what `getMul` reads.

use super::*;

use crate::model::formulas::magic::calc_magic_success_rate;
use crate::model::stats::Stat;

const DIST: &str = crate::data::DIST_GAME;

/// CT_0 `calcMagicSuccess`: `100 − round(1.3^(tLvl − lvl) · resModifier)`.
/// At an even level the failure term is the modifier itself.
#[test]
fn an_identity_res_modifier_fails_one_percent_at_even_levels() {
    assert_eq!(calc_magic_success_rate(40, 40, 1.0), 99);
}

/// The modifier scales the **failure** term, so raising it *lowers* the
/// attacker's success rate.
#[test]
fn a_higher_res_modifier_lowers_the_success_rate() {
    // 1.3^10 = 13.79 → ×1.5 = 20.68 → 21.
    assert_eq!(calc_magic_success_rate(50, 40, 1.0), 100 - 14);
    assert_eq!(calc_magic_success_rate(50, 40, 1.5), 100 - 21);
}

/// A modifier below 1 makes the caster more likely to land; the rate is
/// unclamped, so a huge level gap drives it negative.
#[test]
fn a_lower_res_modifier_raises_the_success_rate() {
    assert_eq!(calc_magic_success_rate(50, 40, 0.5), 100 - 7);
    assert!(calc_magic_success_rate(60, 40, 1.0) < 0);
}

/// Both carriers parse to the `PER` stat. Their level-1 amounts are 0 — like
/// Rage and Resurrection, these skills only start doing something at a higher
/// level, so a level-1 assertion would prove nothing.
#[test]
#[ignore = "pure-interlude: no CT_0 skill carries a magic-success-resist stat (CT_0 Anti Magic 146 and Magic Resistance 147 are plain mDef StatModify, stats/skills/00100-00199.xml)"]
fn real_dist_carriers_parse() {
    assert_eq!(
        stat_value_of(146, 1, Stat::MagicSuccessRes),
        Some(0.0),
        "Anti Magic does nothing at level 1"
    );
    assert_eq!(
        stat_value_of(146, 3, Stat::MagicSuccessRes),
        Some(5.0),
        "and 5% from level 3"
    );
    assert!(
        stat_value_of(147, 1, Stat::MagicSuccessRes).is_some(),
        "M. Def. carries the stat too"
    );
}

/// Learned as a passive, Anti Magic folds a `>1.0` multiplier — which is what
/// `calc_magic_success` reads off the *defender*.
#[test]
#[ignore = "pure-interlude: no CT_0 skill carries a magic-success-resist stat (CT_0 Anti Magic 146 and Magic Resistance 147 are plain mDef StatModify, stats/skills/00100-00199.xml)"]
fn anti_magic_folds_a_raising_multiplier() {
    let (link_tx, _link_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_tx, _db_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut data = GameData::for_test();
    data.player_templates = dist::player_templates_owned();
    data.stat_bonus = crate::data::stat_bonus::StatBonus::load_from(DIST);
    data.item_data = dist::items_owned();
    data.skill_data = dist::skills_owned();
    let world = World::new(link_tx, 7, 3, 0, data, db_tx);

    let bare = Player::from_char(&world.data, &dummy_char(9801, "Bare"));
    assert_eq!(
        bare.stat_modifiers.mul.get(&Stat::MagicSuccessRes),
        None,
        "no skill, no modifier"
    );

    let mut chr = dummy_char(9802, "Warded");
    chr.skills = vec![(146, 3, 0)]; // level 3 — the first with a non-zero amount
    let bundle = Player::from_char(&world.data, &chr);
    let mul = bundle
        .stat_modifiers
        .mul
        .get(&Stat::MagicSuccessRes)
        .copied()
        .unwrap_or(1.0);
    assert!(
        (mul - 1.05).abs() < 1e-9,
        "+5% PER folds to x1.05, got {mul}"
    );
    assert!(mul > 1.0, "and it raises the failure term, i.e. defends");
}
