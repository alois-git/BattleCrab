//! Turns one `<effect>` of the files into the `SkillEffect`s it stands for.
//!
//! Each module below knows some of the names and returns `None` for the others. A name that
//! none of them knows is looked up in `EFFECT_REGISTRY`, and if it is not there either, it
//! is reported as a gap.

use std::cell::RefCell;

use super::super::{EFFECT_REGISTRY, LeveledValues, ParsedEffect, SkillGaps, value_at};
use crate::model::skill;
use crate::model::stats::{Stat, StatModifierType, StatQualifier};

/// Everything that building an effect needs: its own parameters, the two values calculated
/// from them, and the values of the skill.
pub(super) struct Cx<'a> {
    pub xml_name: &'a String,
    pub params: &'a LeveledValues,
    pub mode: &'a String,
    pub groups: &'a Vec<skill::effects::RestorationGroup>,
    pub armor_condition: &'a u8,
    pub weapon_condition: &'a u32,
    pub values: &'a LeveledValues,
    pub level: i32,
    pub modifier_mode: StatModifierType,
    pub hp_percent: i32,
}

impl Cx<'_> {
    pub(super) fn param(&self, key: &str) -> Option<f64> {
        value_at(self.params, key, self.level).and_then(|v| v.parse().ok())
    }

    /// An integer `<key>`, or `default` when absent or unparseable.
    pub(super) fn int_param(&self, key: &str, default: i32) -> i32 {
        value_at(self.params, key, self.level)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    pub(super) fn stat_mod(&self, stat: Stat, amount: f64) -> skill::effects::SkillEffect {
        skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect {
            stat,
            mode: self.modifier_mode,
            amount,
            armor_condition: *self.armor_condition,
            weapon_condition: *self.weapon_condition,
            qualifier: None,
            two_handed: false,
            hp_percent: self.hp_percent,
        })
    }

    /// A change to a stat whose mode is fixed instead of read from `<mode>`. It keeps the
    /// conditions on armor and weapon but ignores `<hpPercent>`.
    pub(super) fn fixed_stat_mod(
        &self,
        stat: Stat,
        mode: StatModifierType,
        amount: f64,
        qualifier: Option<StatQualifier>,
    ) -> skill::effects::SkillEffect {
        skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect {
            stat,
            mode,
            amount,
            armor_condition: *self.armor_condition,
            weapon_condition: *self.weapon_condition,
            qualifier,
            ..Default::default()
        })
    }
}

/// The effects of one `<effect>` tag at this level.
pub(super) fn of(
    e: &ParsedEffect,
    values: &LeveledValues,
    level: i32,
    id: i32,
    gaps: &RefCell<SkillGaps>,
) -> Vec<skill::effects::SkillEffect> {
    let (xml_name, params, mode, groups, armor_condition, weapon_condition) = (
        &e.name,
        &e.params,
        &e.mode,
        &e.groups,
        &e.armor_condition,
        &e.weapon_condition,
    );
    let modifier_mode = if mode == "PER" {
        StatModifierType::Per
    } else {
        StatModifierType::Diff
    };
    // `<hpPercent>`: the effect only counts below this share of HP. 0 means always.
    let cx = Cx {
        xml_name,
        params,
        mode,
        groups,
        armor_condition,
        weapon_condition,
        values,
        level,
        modifier_mode,
        hp_percent: 0,
    };
    let hp_percent = cx.param("hpPercent").unwrap_or(0.0) as i32;
    let cx = Cx { hp_percent, ..cx };
    let param = |key: &str| cx.param(key);
    let stat_mod = |stat: Stat, amount: f64| cx.stat_mod(stat, amount);

    if let Some(v) = super::ct0::build(&cx) {
        return v;
    }
    if xml_name == "StatModify" {
        // A stat, or a stat with this mode, that the server does not know.
        SkillGaps::record(
            &mut gaps.borrow_mut().effects,
            &super::ct0::stat_modify_gap(&cx),
            id,
        );
        return Vec::new();
    }
    if let Some(v) = super::aggro::build(&cx) {
        return v;
    }
    if let Some(v) = super::control::build(&cx) {
        return v;
    }
    if let Some(v) = super::damage::build(&cx) {
        return v;
    }
    if let Some(v) = super::dispel::build(&cx) {
        return v;
    }
    if let Some(v) = super::gathering::build(&cx) {
        return v;
    }
    if let Some(v) = super::stats::build(&cx) {
        return v;
    }
    if let Some(v) = super::summoning::build(&cx) {
        return v;
    }
    if let Some(v) = super::support::build(&cx) {
        return v;
    }
    if let Some(v) = super::ticks::build(&cx) {
        return v;
    }
    if let Some(v) = super::traits::build(&cx) {
        return v;
    }
    if let Some(v) = super::utility::build(&cx) {
        return v;
    }

    match EFFECT_REGISTRY
        .iter()
        .find(|(n, _)| n == xml_name)
        .map(|(_, s)| *s)
    {
        Some(stat) => param("amount")
            .map(|amount| stat_mod(stat, amount))
            .into_iter()
            .collect(),
        // Nothing recognised this name: the effect is
        // dropped and, if it was the skill's only one, so
        // is the whole buff. Recorded, not silent.
        None => {
            SkillGaps::record(&mut gaps.borrow_mut().effects, xml_name, id);
            Vec::new()
        }
    }
}
