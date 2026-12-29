mod aggro;
mod control;
mod ct0;
mod damage;
mod dispel;
mod effect;
mod gathering;
mod stats;
mod summoning;
mod support;
mod ticks;
mod traits;
mod utility;

use super::CondScope;
use super::EffectScope;
use super::LeveledValues;
use super::ParsedCondition;
use super::ParsedEffect;
use super::SkillGaps;
use super::build_condition;
use super::record_unported_condition;
use super::value_at;
use crate::model::skill;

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
    {
        // Values of enchanted skills can have a fraction, such as 10.5. It is cut off.
        let get_i = |field: &str, default: i32| {
            value_at(values, field, level)
                .and_then(|v| {
                    v.parse::<i32>()
                        .ok()
                        .or_else(|| v.parse::<f64>().ok().map(|f| f as i32))
                })
                .unwrap_or(default)
        };
        let get_f = |field: &str, default: f64| {
            value_at(values, field, level)
                .and_then(|v| v.parse().ok())
                .unwrap_or(default)
        };
        let self_continuous = value_at(values, "operateType", level) == Some("A3");
        let operate_type = match value_at(values, "operateType", level) {
            // All skills that a player or NPC casts. The types A2 to A6 stay active for
            // some time, which `is_continuous` below holds. The DA types also move the
            // caster, which `fly` holds.
            //
            // An unknown type becomes `Other`, and such a skill cannot be cast.
            Some(
                "A1" | "A2" | "A3" | "A4" | "A5" | "A6" | "DA1" | "DA2" | "DA3" | "DA4" | "DA5",
            ) => skill::target::OperateType::Active,
            Some("P") => skill::target::OperateType::Passive,
            Some("T" | "TG" | "AU") => skill::target::OperateType::Toggle,
            Some("CA1" | "CA2" | "CA5") => skill::target::OperateType::Channeling,
            other => {
                if let Some(raw) = other {
                    SkillGaps::record(&mut gaps.borrow_mut().operate_types, raw, id);
                }
                skill::target::OperateType::Other
            }
        };
        // Only for these two kinds of toggles. `Skill::not_broadcastable` explains why `T`
        // is not one of them.
        let not_broadcastable = matches!(value_at(values, "operateType", level), Some("TG" | "AU"));
        // Skills that move the caster, by where they move it.
        let fly = match value_at(values, "operateType", level) {
            Some("DA1" | "DA2") => Some(skill::target::SkillFly::ToTarget),
            Some("DA3") => Some(skill::target::SkillFly::Back),
            Some("DA4") => Some(skill::target::SkillFly::TargetLeft),
            Some("DA5") => Some(skill::target::SkillFly::TargetRight),
            _ => None,
        };
        // Whether the effect stays for some time. The monster AI needs this to tell a buff
        // or debuff from an attack.
        let is_continuous = matches!(
            value_at(values, "operateType", level),
            Some("A2" | "A3" | "A4" | "A5" | "A6" | "DA2" | "DA4" | "DA5")
        );
        let target_type = match value_at(values, "targetType", level) {
            Some("SELF") => skill::target::TargetType::Self_,
            Some("MY_PARTY") => skill::target::TargetType::MyParty,
            Some("TARGET") => skill::target::TargetType::Target,
            Some("ENEMY") => skill::target::TargetType::Enemy,
            Some("ENEMY_ONLY") => skill::target::TargetType::EnemyOnly,
            Some("ENEMY_NOT") => skill::target::TargetType::EnemyNot,
            Some("NPC_BODY") => skill::target::TargetType::NpcBody,
            Some("DOOR_TREASURE") => skill::target::TargetType::DoorTreasure,
            Some("OTHERS") => skill::target::TargetType::Others,
            Some("SUMMON") => skill::target::TargetType::Summon,
            Some("OWNER_PET") => skill::target::TargetType::OwnerPet,
            Some("HOLYTHING") => skill::target::TargetType::HolyThing,
            Some("ARTILLERY") => skill::target::TargetType::Artillery,
            Some("ADVANCE_BASE") => skill::target::TargetType::AdvanceBase,
            Some("FORTRESS_FLAGPOLE") => skill::target::TargetType::FortressFlagpole,
            Some("ITEM") => skill::target::TargetType::Item,
            Some("MY_MENTOR") => skill::target::TargetType::MyMentor,
            Some("WYVERN_TARGET") => skill::target::TargetType::WyvernTarget,
            Some("PC_BODY") => skill::target::TargetType::PcBody,
            Some("GROUND") => skill::target::TargetType::Ground,
            Some("NONE") => skill::target::TargetType::None_,
            other => {
                if let Some(raw) = other {
                    SkillGaps::record(&mut gaps.borrow_mut().target_types, raw, id);
                }
                skill::target::TargetType::Other
            }
        };
        // `<abnormalVisualEffect>` is a `;`-separated list of enum names.
        let abnormal_visuals: Vec<i16> = value_at(values, "abnormalVisualEffect", level)
            .unwrap_or("")
            .split(';')
            .filter_map(|n| crate::model::skill::abnormal::abnormal_visual_index(n.trim()))
            .collect();
        // Whether the skill can over-hit. `<overHit>` belongs to the skill, but it is also
        // accepted on one of its effects.
        let is_true = |v: &str| v.trim().eq_ignore_ascii_case("true");
        let over_hit = value_at(values, "overHit", level).is_some_and(is_true)
            || effects
                .iter()
                .filter(|e| e.applies_at(level, sub))
                .any(|e| value_at(&e.params, "overHit", level).is_some_and(is_true));
        let toggle_group_id = get_i("toggleGroupId", 0);
        // The trait of the debuff. The target's resistance to it lowers the chance.
        let trait_type = value_at(values, "trait", level)
            .map(crate::model::skill::traits::TraitType::from_xml)
            .unwrap_or_default();
        // Without `affectScope` the skill affects one target.
        let affect_scope = match value_at(values, "affectScope", level) {
            Some("RANGE") => skill::target::AffectScope::Range,
            Some("POINT_BLANK") => skill::target::AffectScope::PointBlank,
            Some("PARTY") => skill::target::AffectScope::Party,
            Some("PLEDGE") => skill::target::AffectScope::Pledge,
            Some("DEAD_PLEDGE") => skill::target::AffectScope::DeadPledge,
            Some("DEAD_PARTY") => skill::target::AffectScope::DeadParty,
            Some("DEAD_UNION") => skill::target::AffectScope::DeadUnion,
            Some("FAN") => skill::target::AffectScope::Fan,
            Some("FAN_PB") => skill::target::AffectScope::FanPointBlank,
            Some("SQUARE") => skill::target::AffectScope::Square,
            Some("SQUARE_PB") => skill::target::AffectScope::SquarePointBlank,
            Some("RING_RANGE") => skill::target::AffectScope::RingRange,
            Some("PARTY_PLEDGE") => skill::target::AffectScope::PartyPledge,
            Some("PARTY_PLEDGE_ALLY") => skill::target::AffectScope::PartyPledgeAlly,
            Some("DEAD_PARTY_PLEDGE") => skill::target::AffectScope::DeadPartyPledge,
            Some("RANGE_SORT_BY_HP") => skill::target::AffectScope::RangeSortByHp,
            Some("SUMMON_EXCEPT_MASTER") => skill::target::AffectScope::SummonExceptMaster,
            Some("STATIC_OBJECT_SCOPE") => skill::target::AffectScope::StaticObject,
            Some("BALAKAS_SCOPE") => skill::target::AffectScope::Balakas,
            Some("WYVERN_SCOPE") => skill::target::AffectScope::Wyvern,
            Some("SINGLE") | Some("NONE") | None => skill::target::AffectScope::Single,
            other => {
                if let Some(raw) = other {
                    SkillGaps::record(&mut gaps.borrow_mut().affect_scopes, raw, id);
                }
                skill::target::AffectScope::Other
            }
        };
        // Without `affectObject` the skill affects everyone. The `_PC` names should only
        // affect players, but are treated like the names without it.
        let affect_object = match value_at(values, "affectObject", level) {
            Some("NOT_FRIEND") | Some("NOT_FRIEND_PC") => skill::target::AffectObject::NotFriend,
            Some("FRIEND") | Some("FRIEND_PC") => skill::target::AffectObject::Friend,
            Some("CLAN") => skill::target::AffectObject::Clan,
            Some("UNDEAD_REAL_ENEMY") => skill::target::AffectObject::UndeadRealEnemy,
            Some("INVISIBLE") => skill::target::AffectObject::Invisible,
            Some("OBJECT_DEAD_NPC_BODY") => skill::target::AffectObject::DeadNpcBody,
            Some("HIDDEN_PLACE") => skill::target::AffectObject::HiddenPlace,
            Some("WYVERN_OBJECT") => skill::target::AffectObject::WyvernObject,
            Some("ALL") | None => skill::target::AffectObject::All,
            other => {
                if let Some(raw) = other {
                    SkillGaps::record(&mut gaps.borrow_mut().affect_objects, raw, id);
                }
                skill::target::AffectObject::Other
            }
        };
        let affect_range = get_i("affectRange", 0);
        // `<affectLimit>min-max</affectLimit>`; a bare value sets min only.
        let affect_limit = value_at(values, "affectLimit", level)
            .map(|v| {
                let mut parts = v.split('-').map(|p| p.trim().parse::<i32>().unwrap_or(0));
                (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
            })
            .unwrap_or((0, 0));
        // `<fanRange>` has four numbers:
        // `unknown;startDegree;fanAffectRange;fanAffectAngle`.
        let fan_range = value_at(values, "fanRange", level)
            .map(|v| {
                let mut out = [0i32; 4];
                for (slot, part) in out.iter_mut().zip(v.split(';')) {
                    *slot = part.trim().parse().unwrap_or(0);
                }
                out
            })
            .unwrap_or([0; 4]);

        // The conditions of one block. An unknown one is left out (see `build_condition`).
        let cond_scope = |want: CondScope| -> Vec<skill::condition::SkillCondition> {
            conditions
                .iter()
                .filter(|c| c.scope == want)
                .filter_map(|c| {
                    let built = build_condition(c, level, sub);
                    if built.is_none() {
                        record_unported_condition(&mut gaps.borrow_mut(), c, id);
                    }
                    built
                })
                .collect()
        };
        let build_scope = |want: EffectScope| {
            effects
                .iter()
                // Only the effects for this level.
                .filter(|e| e.applies_at(level, sub) && e.scope == want)
                .flat_map(|e| effect::of(e, values, level, id, gaps))
                .collect::<Vec<_>>()
        };
        // The effects of one block. Those in an unknown block are left out.
        let mut skill_effects = build_scope(EffectScope::General);
        // An enchant route that improves `RunAway` lists it a second time. Only
        // the improved one counts: it must not roll twice.
        let is_run_away = |e: &skill::effects::SkillEffect| {
            matches!(e, skill::effects::SkillEffect::RunAway { .. })
        };
        if let Some(last) = skill_effects.iter().rposition(is_run_away) {
            let mut index = 0;
            skill_effects.retain(|e| {
                let is_kept = index == last || !is_run_away(e);
                index += 1;
                is_kept
            });
        }
        // The food value (`<feed>`) is one number, used for a pet and for the animal a
        // player rides. A pet's share is multiplied by the `PetFoodRate` setting.
        if let Some(feed) =
            value_at(values, "feed", level).and_then(|v| v.trim().parse::<i32>().ok())
            && feed > 0
            && !skill_effects
                .iter()
                .any(|e| matches!(e, skill::effects::SkillEffect::Feed { .. }))
        {
            skill_effects.push(skill::effects::SkillEffect::Feed {
                normal: feed,
                ride: feed,
                wyvern: feed,
            });
        }
        let self_effects = build_scope(EffectScope::SelfScope);
        let pve_effects = build_scope(EffectScope::Pve);
        let pvp_effects = build_scope(EffectScope::Pvp);
        let channeling_effects = build_scope(EffectScope::Channeling);
        let end_effects = build_scope(EffectScope::End);
        let start_effects = build_scope(EffectScope::Start);

        // Unknown effects are left out and reported as gaps.
        skill::Skill {
            id,
            level,
            sub_level: sub,
            name: name.to_string(),
            icon: value_at(values, "icon", level)
                .unwrap_or("icon.skill0000")
                .to_string(),
            operate_type,
            is_continuous,
            target_type,
            over_hit,
            abnormal_visuals,
            toggle_group_id,
            affect_scope,
            trait_type,
            affect_object,
            affect_range,
            affect_limit,
            fan_range,
            magic_type: get_i("isMagic", 0),
            static_reuse: value_at(values, "staticReuse", level) == Some("true"),
            magic_level: get_i("magicLevel", 0),
            activate_rate: get_i("activateRate", -1),
            lvl_bonus_rate: get_i("lvlBonusRate", 0),
            effect_point: get_i("effectPoint", 0),
            cast_range: get_i("castRange", 0),
            effect_range: get_i("effectRange", 0),
            hit_time: get_i("hitTime", 0),
            next_action: match value_at(values, "nextAction", level) {
                Some("ATTACK") => crate::model::skill::NextAction::Attack,
                Some("CAST") => crate::model::skill::NextAction::Cast,
                _ if value_at(values, "nextActionAttack", level).is_some_and(is_true) => {
                    crate::model::skill::NextAction::Attack
                }
                _ => crate::model::skill::NextAction::None,
            },
            // Names with `;` between them. They are compared as text, as `abnormal_type`
            // is.
            abnormal_resists: value_at(values, "abnormalResists", level)
                .map(|v| {
                    v.split(';')
                        .map(str::trim)
                        .filter(|t| !t.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            hit_cancel_time: get_f("hitCancelTime", 0.0),
            cool_time: get_i("coolTime", 0),
            reuse_delay: get_i("reuseDelay", 0),
            reuse_delay_group: get_i("reuseDelayGroup", -1),
            mp_consume: get_i("mpConsume", 0),
            mp_initial_consume: get_i("mpInitialConsume", 0),
            hp_consume: get_i("hpConsume", 0),
            charge_consume: get_i("chargeConsume", 0),
            without_action: value_at(values, "withoutAction", level) == Some("true"),
            damage_directly_to_hp: value_at(values, "dmgDirectlyToHp", level) == Some("true"),
            is_suicide_attack: value_at(values, "isSuicideAttack", level) == Some("true"),
            item_consume_id: get_i("itemConsumeId", 0),
            item_consume_count: get_i("itemConsumeCount", 0),
            abnormal_time: get_i("abnormalTime", 0),
            abnormal_level: get_i("abnormalLevel", 0),
            abnormal_instant: value_at(values, "abnormalInstant", level) == Some("true"),
            abnormal_type: value_at(values, "abnormalType", level)
                .unwrap_or("NONE")
                .to_string(),
            can_be_dispelled: value_at(values, "canBeDispelled", level).is_none_or(|v| v == "true"),
            is_debuff: value_at(values, "isDebuff", level) == Some("true"),
            is_pvp_only: value_at(values, "isPvPOnly", level) == Some("true"),
            excluded_from_check: value_at(values, "excludedFromCheck", level)
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            // True unless the file says otherwise.
            shared_with_summon: value_at(values, "isSharedWithSummon", level)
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
            .any(|tag| {
                value_at(values, tag, level).is_some_and(|v| v.eq_ignore_ascii_case("true"))
            }),
            // The files write both `true` and `True`.
            removed_on_damage: value_at(values, "removedOnDamage", level)
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            effects: skill_effects,
            self_continuous,
            not_broadcastable,
            necessary_toggle: value_at(values, "isNecessaryToggle", level)
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            fly,
            self_effects,
            pve_effects,
            pvp_effects,
            channeling_effects,
            end_effects,
            start_effects,
            basic_property: value_at(values, "basicProperty", level)
                .map(skill::BasicProperty::from_xml)
                .unwrap_or_default(),
            ignore_shield: value_at(values, "ignoreShld", level)
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            conditions: cond_scope(CondScope::General),
            target_conditions: cond_scope(CondScope::Target),
            passive_conditions: cond_scope(CondScope::Passive),
            // Without its own value, this is the skill's MP cost.
            mp_per_channeling: get_i("mpPerChanneling", get_i("mpConsume", 0)),
            channeling_skill_id: get_i("channelingSkillId", 0),
            // The files have seconds.
            channeling_tick_ms: (get_f("channelingTickInterval", 0.0) * 1000.0) as i32,
            channeling_start_ms: (get_f("channelingStart", 0.0) * 1000.0) as i32,
            // The skill's element and its strength. `NONE` and unknown names mean no
            // element.
            attribute_type: value_at(values, "attributeType", level)
                .and_then(crate::model::stats::Element::from_xml),
            attribute_value: get_i("attributeValue", 0),
        }
    }
}
