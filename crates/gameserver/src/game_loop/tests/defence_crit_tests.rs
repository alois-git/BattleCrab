//! `DefenceCriticalRate` — the defender's side of the autoattack crit roll
//! (G19).
//!
//! The mirror of the crit-*damage* slice: Light Armor Mastery 233 (`-15% PER`)
//! and Pa'agrio's Eye 1364 (`-30%`) make their wearer harder to crit. The port
//! computed the crit chance as a bare `crit_stat / 10`, so both were inert.

use super::*;

use crate::model::stats::Stat;

const DIST: &str = crate::data::DIST_GAME;

/// Both carriers parse to the `PER` stat with their real negative amounts.
#[test]
#[ignore = "pure-interlude: no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above"]
fn real_dist_carriers_parse() {
    assert_eq!(
        stat_value_of(233, 1, Stat::DefenceCriticalRate),
        Some(-15.0),
        "Light Armor Mastery is -15%"
    );
    assert_eq!(
        stat_value_of(1364, 1, Stat::DefenceCriticalRate),
        Some(-30.0),
        "Pa'agrio's Eye is -30%"
    );
}

/// Light Armor Mastery is **armor-conditioned** — Java gates it on
/// `<armorType>LIGHT</armorType>`, and this port folds conditioned passives
/// only when the gear matches. So a naked character correctly gets *nothing*,
/// and the modifier has to be checked at the parsed-effect level instead.
///
/// (My first version of this test expected it to fold with no armour equipped
/// and failed — the gate is right, the expectation was not.)
#[test]
#[ignore = "pure-interlude: no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above"]
fn light_armor_mastery_is_armor_conditioned() {
    let skills = dist::skills_owned();
    let effect = skills
        .get(233, 1)
        .expect("Light Armor Mastery loads")
        .stat_modifier_effects()
        .into_iter()
        .find(|m| m.stat == Stat::DefenceCriticalRate)
        .expect("it carries the defence-crit modifier");

    assert_eq!(effect.amount, -15.0);
    assert_ne!(effect.armor_condition, 0, "gated on wearing light armour");

    // A naked character gets no modifier at all — the gate doing its job.
    let (link_tx, _link_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_tx, _db_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut data = GameData::for_test();
    data.player_templates = dist::player_templates_owned();
    data.stat_bonus = crate::data::stat_bonus::StatBonus::load_from(DIST);
    data.item_data = dist::items_owned();
    data.skill_data = dist::skills_owned();
    let world = World::new(link_tx, 7, 3, 0, data, db_tx);

    let mut chr = dummy_char(9702, "Light");
    chr.skills = vec![(233, 1, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    assert_eq!(
        bundle.stat_modifiers.mul.get(&Stat::DefenceCriticalRate),
        None,
        "no light armour equipped, so the passive contributes nothing"
    );
}

/// Pa'agrio's Eye 1364 is **not** armor-conditioned, so it folds
/// unconditionally — the contrast that shows the gate above is the skill's
/// own property and not a limitation of the plumbing.
#[test]
#[ignore = "pure-interlude: no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above"]
fn paagrios_eye_folds_unconditionally() {
    let skills = dist::skills_owned();
    let effect = skills
        .get(1364, 1)
        .expect("Pa'agrio's Eye loads")
        .stat_modifier_effects()
        .into_iter()
        .find(|m| m.stat == Stat::DefenceCriticalRate)
        .expect("it carries the defence-crit modifier");
    assert_eq!(effect.amount, -30.0);
    assert_eq!(effect.armor_condition, 0, "no armour gate");
}
