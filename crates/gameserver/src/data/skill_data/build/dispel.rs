//! The `DispelBy*` family.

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
        // The Bane skills: `<dispel>` lists abnormal types without a level, separated by
        // `;`, and `<rate>` is the chance.
        "DispelBySlotProbability" => {
            let dispel: Vec<String> = value_at(params, "dispel", level)
                .unwrap_or("")
                .split(';')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
            if dispel.is_empty() {
                return Some(Vec::new());
            }
            let rate = cx.int_param("rate", 100);
            vec![skill::effects::SkillEffect::DispelBySlotProbability { dispel, rate }]
        }
        "DispelBySlot" => match value_at(params, "dispel", level) {
            Some(spec) if !spec.is_empty() => {
                let dispel = spec
                    .split(';')
                    .filter_map(|pair| {
                        let mut it = pair.split(',');
                        let ty = it.next()?.trim().to_string();
                        let lvl = it.next()?.trim().parse::<i32>().ok()?;
                        Some((ty, lvl))
                    })
                    .collect::<Vec<_>>();

                if dispel.is_empty() {
                    Vec::new()
                } else {
                    vec![skill::effects::SkillEffect::DispelBySlot { dispel }]
                }
            }
            _ => Vec::new(),
        },
        // Skills that remove several effects at once: buffs, as with Cancellation (1056),
        // or debuffs, as with Cleanse (1409). Without `slot` they remove buffs.
        "DispelByCategory" => {
            let slot = match value_at(params, "slot", level) {
                Some("DEBUFF") => skill::effects::DispelSlot::Debuff,
                Some("ALL") => skill::effects::DispelSlot::All,
                _ => skill::effects::DispelSlot::Buff,
            };
            let rate = cx.int_param("rate", 0);
            let max = cx.int_param("max", 0);
            vec![skill::effects::SkillEffect::DispelByCategory { slot, rate, max }]
        }
        "DispelAll" => vec![skill::effects::SkillEffect::DispelAll],
        _ => return None,
    })
}
