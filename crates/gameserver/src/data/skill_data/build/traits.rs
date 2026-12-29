//! The effects `AttackTrait` and `DefenceTrait`.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill;
use crate::model::stats::Stat;

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx {
        xml_name,
        params,
        mode,
        groups,
        armor_condition,
        weapon_condition,
        values,
        level,
        modifier_mode,
        hp_percent,
    } = cx;
    let _ = (
        mode,
        groups,
        armor_condition,
        weapon_condition,
        values,
        modifier_mode,
        hp_percent,
    );
    let _param = |key: &str| cx.param(key);
    let _stat_mod = |stat: Stat, amount: f64| cx.stat_mod(stat, amount);

    Some(match xml_name.as_str() {
        // `DefenceTrait` raises the resistance to certain effects, as with Mental Shield
        // (1035). `AttackTrait` raises the damage against certain kinds of monsters, as
        // with the "Detect … Weakness" skills. Each parameter is the name of a trait and
        // not `amount`.
        "DefenceTrait" | "AttackTrait" => {
            // The files have percent. A resistance of 1.0 or more means that the effect
            // never works on the target.
            let traits: Vec<(crate::model::skill::traits::TraitType, f64)> = params
                .keys()
                .filter_map(|key| {
                    let raw = value_at(params, key, level)?;
                    let pct: f64 = raw.parse().ok()?;
                    Some((
                        crate::model::skill::traits::TraitType::from_xml(key),
                        pct / 100.0,
                    ))
                })
                .collect();
            vec![if xml_name == "DefenceTrait" {
                skill::effects::SkillEffect::DefenceTrait { traits }
            } else {
                skill::effects::SkillEffect::AttackTrait { traits }
            }]
        }
        _ => return None,
    })
}
