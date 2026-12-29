//! The effects that do damage directly: attacks, magic, drains, blows and lethal hits.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill;

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx {
        xml_name,
        params,
        level,
        ..
    } = cx;
    let param = |key: &str| cx.param(key);

    Some(match xml_name.as_str() {
        // Dagger blows. FatalBlow and Backstab can also double their damage, with the
        // chance `criticalChance`. SoulBlow cannot.
        "FatalBlow" => vec![skill::effects::SkillEffect::Blow {
            power: param("power").unwrap_or(0.0),
            chance_bonus: param("chanceBoost").unwrap_or(0.0),
            critical_chance: Some(param("criticalChance").unwrap_or(0.0)),
            backstab: false,
        }],
        "Backstab" => vec![skill::effects::SkillEffect::Blow {
            power: param("power").unwrap_or(0.0),
            chance_bonus: param("chanceBoost").unwrap_or(0.0),
            critical_chance: Some(param("criticalChance").unwrap_or(0.0)),
            backstab: true,
        }],
        // The chance to kill at once or to halve the target's HP, as with Backstab (30) or
        // Lethal Shot (343).
        "Lethal" => vec![skill::effects::SkillEffect::Lethal {
            full_lethal: param("fullLethal").unwrap_or(0.0),
            half_lethal: param("halfLethal").unwrap_or(0.0),
        }],
        "PhysicalAttack" => {
            vec![skill::effects::SkillEffect::PhysicalAttack {
                power: param("power").unwrap_or(0.0),
                p_atk_mod: param("pAtkMod").unwrap_or(1.0),
                p_def_mod: param("pDefMod").unwrap_or(1.0),
                critical_chance: param("criticalChance").unwrap_or(10.0),
                ignore_shield_defence: value_at(params, "ignoreShieldDefence", level)
                    == Some("true"),
            }]
        }
        _ => return None,
    })
}
