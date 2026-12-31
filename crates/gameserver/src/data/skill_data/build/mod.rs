mod aggro;
mod control;
mod ct0;
mod damage;
mod dispel;
mod effect;
mod fields;
mod gathering;
mod stats;
mod summoning;
mod support;
mod ticks;
mod traits;
mod utility;

use super::CondScope;
use super::EffectScope;
use super::GapMap;
use super::LeveledValues;
use super::ParsedCondition;
use super::ParsedEffect;
use super::SkillGaps;
use super::build_condition;
use super::record_unported_condition;
use super::value_at;
use crate::model::skill;
use crate::model::skill::effects::SkillEffect;
use fields::{SkillFields, is_true_trimmed};

use std::cell::RefCell;

pub(crate) fn build_skill(
    id: i32,
    name: &str,
    level: i32,
    sub: i32,
    values: &LeveledValues,
    effects: &[ParsedEffect],
    conditions: &[ParsedCondition],
    gaps: &RefCell<SkillGaps>,
) -> skill::Skill {
    let fields = SkillFields { values, level };
    let source = SkillSource {
        id,
        sub,
        fields,
        effects,
        conditions,
        gaps,
    };
    let operate_type_name = fields.text("operateType");
    skill::Skill {
        id,
        level,
        sub_level: sub,
        name: name.to_string(),
        icon: fields.text("icon").unwrap_or("icon.skill0000").to_string(),
        operate_type: fields.operate_type(&source),
        // Whether the effect stays for some time. The monster AI needs this to tell a buff
        // or debuff from an attack.
        is_continuous: matches!(operate_type_name, Some("A2" | "A3")),
        target_type: fields.target_type(&source),
        over_hit: source.can_over_hit(),
        abnormal_visuals: fields.abnormal_visuals(),
        affect_scope: fields.affect_scope(&source),
        // The trait of the debuff. The target's resistance to it lowers the chance.
        trait_type: fields
            .text("trait")
            .map(skill::traits::TraitType::from_xml)
            .unwrap_or_default(),
        affect_object: fields.affect_object(&source),
        affect_range: fields.int("affectRange", 0),
        usable_on_mounts: fields.usable_on_mounts(),
        affect_limit: fields.affect_limit(),
        fan_range: fields.fan_range(),
        magic_type: fields.int("isMagic", 0),
        static_reuse: fields.text("staticReuse") == Some("true"),
        magic_level: fields.int("magicLevel", 0),
        activate_rate: fields.int("activateRate", -1),
        lvl_bonus_rate: fields.int("lvlBonusRate", 0),
        effect_point: fields.int("effectPoint", 0),
        cast_range: fields.int("castRange", 0),
        effect_range: fields.int("effectRange", 0),
        hit_time: fields.int("hitTime", 0),
        next_action: fields.next_action(),
        abnormal_resists: fields.abnormal_resists(),
        hit_cancel_time: fields.float("hitCancelTime", 0.0),
        cool_time: fields.int("coolTime", 0),
        reuse_delay: fields.int("reuseDelay", 0),
        reuse_delay_group: fields.int("reuseDelayGroup", -1),
        mp_consume: fields.int("mpConsume", 0),
        mp_initial_consume: fields.int("mpInitialConsume", 0),
        hp_consume: fields.int("hpConsume", 0),
        charge_consume: fields.int("chargeConsume", 0),
        without_action: fields.text("withoutAction") == Some("true"),
        damage_directly_to_hp: fields.text("dmgDirectlyToHp") == Some("true"),
        is_suicide_attack: fields.text("isSuicideAttack") == Some("true"),
        item_consume_id: fields.int("itemConsumeId", 0),
        item_consume_count: fields.int("itemConsumeCount", 0),
        abnormal_time: fields.int("abnormalTime", 0),
        abnormal_level: fields.int("abnormalLevel", 0),
        abnormal_instant: fields.text("abnormalInstant") == Some("true"),
        abnormal_type: fields.text("abnormalType").unwrap_or("NONE").to_string(),
        can_be_dispelled: fields.text("canBeDispelled").is_none_or(|v| v == "true"),
        is_debuff: fields.text("isDebuff") == Some("true"),
        is_pvp_only: fields.text("isPvPOnly") == Some("true"),
        excluded_from_check: fields.is_true("excludedFromCheck"),
        // True unless the file says otherwise.
        shared_with_summon: fields
            .text("isSharedWithSummon")
            .is_none_or(|v| v.eq_ignore_ascii_case("true")),
        // The files write both `true` and `True`. A buff that cannot be replaced or a
        // necessary toggle also stays after death, so three tags count here.
        // `irreplaceableBuff` is accepted with and without its second "e".
        stay_after_death: [
            "stayAfterDeath",
            "irreplacableBuff",
            "irreplaceableBuff",
            "isNecessaryToggle",
        ]
        .iter()
        .any(|tag| fields.is_true(tag)),
        // The files write both `true` and `True`.
        removed_on_damage: fields.is_true("removedOnDamage"),
        effects: source.general_effects(),
        self_continuous: operate_type_name == Some("A3"),
        self_effects: source.effects_in(EffectScope::SelfScope),
        pve_effects: source.effects_in(EffectScope::Pve),
        pvp_effects: source.effects_in(EffectScope::Pvp),
        channeling_effects: source.effects_in(EffectScope::Channeling),
        end_effects: source.effects_in(EffectScope::End),
        start_effects: source.effects_in(EffectScope::Start),
        basic_property: fields
            .text("basicProperty")
            .map(skill::BasicProperty::from_xml)
            .unwrap_or_default(),
        ignore_shield: fields.is_true("ignoreShld"),
        conditions: source.conditions_in(CondScope::General),
        target_conditions: source.conditions_in(CondScope::Target),
        passive_conditions: source.conditions_in(CondScope::Passive),
        // Without its own value, this is the skill's MP cost.
        mp_per_channeling: fields.int("mpPerChanneling", fields.int("mpConsume", 0)),
        channeling_skill_id: fields.int("channelingSkillId", 0),
        // The files have seconds.
        channeling_tick_ms: (fields.float("channelingTickInterval", 0.0) * 1000.0) as i32,
        channeling_start_ms: (fields.float("channelingStart", 0.0) * 1000.0) as i32,
        // The skill's element and its strength. `NONE` and unknown names mean no
        // element.
        attribute_type: fields
            .text("attributeType")
            .and_then(crate::model::stats::Element::from_xml),
        attribute_value: fields.int("attributeValue", 0),
    }
}

/// One level of a skill as it was read from the files.
struct SkillSource<'a> {
    id: i32,
    sub: i32,
    fields: SkillFields<'a>,
    effects: &'a [ParsedEffect],
    conditions: &'a [ParsedCondition],
    /// Collects the names that the server does not know.
    gaps: &'a RefCell<SkillGaps>,
}

impl SkillSource<'_> {
    fn record_gap(&self, name: &str, map: impl FnOnce(&mut SkillGaps) -> &mut GapMap) {
        SkillGaps::record(map(&mut self.gaps.borrow_mut()), name, self.id);
    }

    fn effects_at_this_level(&self) -> impl Iterator<Item = &ParsedEffect> {
        self.effects
            .iter()
            .filter(|e| e.applies_at(self.fields.level, self.sub))
    }

    /// The effects of one block. Unknown ones are left out and reported as gaps.
    fn effects_in(&self, scope: EffectScope) -> Vec<SkillEffect> {
        let SkillFields { values, level } = self.fields;
        self.effects_at_this_level()
            .filter(|e| e.scope == scope)
            .flat_map(|e| effect::of(e, values, level, self.id, self.gaps))
            .collect()
    }

    /// The effects of the main block, and the food value of the skill as one more effect.
    fn general_effects(&self) -> Vec<SkillEffect> {
        let mut effects = self.effects_in(EffectScope::General);
        keep_only_last_run_away(&mut effects);
        // The food value (`<feed>`) is one number, used for a pet and for the animal a
        // player rides. A pet's share is multiplied by the `PetFoodRate` setting.
        let feed = self
            .fields
            .text("feed")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(0);
        let has_feed_effect = effects
            .iter()
            .any(|e| matches!(e, SkillEffect::Feed { .. }));
        if feed > 0 && !has_feed_effect {
            effects.push(SkillEffect::Feed {
                normal: feed,
                ride: feed,
                wyvern: feed,
            });
        }
        effects
    }

    /// The conditions of one block. Unknown ones are left out and reported as gaps.
    fn conditions_in(&self, scope: CondScope) -> Vec<skill::condition::SkillCondition> {
        self.conditions
            .iter()
            .filter(|c| c.scope == scope)
            .filter_map(|c| {
                let built = build_condition(c, self.fields.level, self.sub);
                if built.is_none() {
                    record_unported_condition(&mut self.gaps.borrow_mut(), c, self.id);
                }
                built
            })
            .collect()
    }

    /// `<overHit>` belongs to the skill, but it is also accepted on one of its effects.
    fn can_over_hit(&self) -> bool {
        let is_over_hit = |values: &LeveledValues| {
            value_at(values, "overHit", self.fields.level).is_some_and(is_true_trimmed)
        };
        is_over_hit(self.fields.values)
            || self.effects_at_this_level().any(|e| is_over_hit(&e.params))
    }
}

/// An enchant route that improves `RunAway` lists it a second time. Only the improved one
/// counts: it must not roll twice.
fn keep_only_last_run_away(effects: &mut Vec<SkillEffect>) {
    let is_run_away = |e: &SkillEffect| matches!(e, SkillEffect::RunAway { .. });
    let Some(last) = effects.iter().rposition(is_run_away) else {
        return;
    };
    let mut index = 0;
    effects.retain(|e| {
        let is_kept = index == last || !is_run_away(e);
        index += 1;
        is_kept
    });
}
