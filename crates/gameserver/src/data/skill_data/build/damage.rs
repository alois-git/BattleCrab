//! The direct-damage effects — magical and physical attacks, drains,
//! blows, lethal and the damage-linked variants.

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
        // Dagger blows. FatalBlow/Backstab roll `criticalChance` (default 0) to
        // double; SoulBlow doesn't (its charged-soul boost is unmodeled → ×1).
        // Their `Lethal` sibling effect is a separate `<effect>` block, parsed
        // in its own arm below.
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
        // Backstab (30), Lethal Blow (344), Deadly Blow (263),
        // Critical Blow (409), Lethal Shot (343), Turn/Banish
        // Undead/Seraph (1400/405/450): without this arm the
        // effect fell through to `EFFECT_REGISTRY`, wasn't found,
        // and the bonus instant-kill/half-kill chance never
        // rolled — only these skills' other (already-ported)
        // effect landed.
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
