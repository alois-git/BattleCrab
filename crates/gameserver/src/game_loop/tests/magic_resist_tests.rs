//! `Stat::MAGIC_SUCCESS_RES` makes incoming spells fail more often. No skill in our data
//! has it, but the werewolf of Q227 gets it from its script.

use crate::model::formulas::magic::calc_magic_success_rate;

/// The success rate is `100 − round(1.3^(target level − level) · resistance)`.
#[test]
fn an_identity_res_modifier_fails_one_percent_at_even_levels() {
    assert_eq!(calc_magic_success_rate(40, 40, 1.0), 99);
}

/// The modifier multiplies the failure part, so a higher one lowers the success rate.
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
