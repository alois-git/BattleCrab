//! Heal, mana, CP and the restore/resurrect effects.

use super::effect::Cx;
use crate::model::skill;
use crate::model::stats::StatModifierType;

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
        params,
        level,
        mode,
        groups,
        armor_condition,
        weapon_condition,
        values,
        modifier_mode,
        hp_percent,
    );
    let param = |key: &str| cx.param(key);

    Some(match xml_name.as_str() {
        "Heal" => vec![skill::effects::SkillEffect::Heal {
            power: param("power").unwrap_or(0.0),
        }],
        // Heals a percentage of the HP, such as Benediction (1271) or Restore Life (1258).
        "HealPercent" => vec![skill::effects::SkillEffect::HealPercent {
            power: param("power").unwrap_or(0.0),
        }],
        // Instant CP change (Braveheart, Wrath, Touch of Death).
        "Cp" => param("amount")
            .map(|amount| skill::effects::SkillEffect::Cp {
                amount,
                percent: modifier_mode == StatModifierType::Per,
            })
            .into_iter()
            .collect(),
        // Heals the caster and not the target. Life Scavenge (46) and Corpse Life Drain
        // (1151) take the HP from a corpse.
        "HpByLevel" => param("power")
            .map(|power| vec![skill::effects::SkillEffect::HpByLevel { power }])
            .unwrap_or_default(),
        // Changes HP directly. Unlike a heal, no healing bonus counts. `DIFF` is a fixed
        // amount and `PER` a percentage of the maximum HP.
        "Hp" => vec![skill::effects::SkillEffect::Hp {
            amount: param("amount").unwrap_or(0.0),
            percent: mode == "PER",
        }],
        "Mp" => vec![skill::effects::SkillEffect::MpRestore {
            amount: param("amount").unwrap_or(0.0),
            percent: modifier_mode == StatModifierType::Per,
        }],
        // The MP-restore family. All four are instant effects that
        // differ only in how the amount is computed; the shared
        // apply path lives in `restore_mp`.
        "ManaHeal" => vec![skill::effects::SkillEffect::ManaHeal {
            power: param("power").unwrap_or(0.0),
        }],
        "ManaHealByLevel" => vec![skill::effects::SkillEffect::ManaHealByLevel {
            power: param("power").unwrap_or(0.0),
        }],
        "ManaHealPercent" => vec![skill::effects::SkillEffect::ManaHealPercent {
            power: param("power").unwrap_or(0.0),
        }],
        "RebalanceHP" => vec![skill::effects::SkillEffect::RebalanceHp],
        // Lowers the Death Penalty by one level.
        "Recovery" => vec![skill::effects::SkillEffect::Recovery],
        // Pet food, such as Wolf Food (2048).
        "Feed" => vec![skill::effects::SkillEffect::Feed {
            normal: param("normal").unwrap_or(0.0) as i32,
            ride: param("ride").unwrap_or(0.0) as i32,
            wyvern: param("wyvern").unwrap_or(0.0) as i32,
        }],
        "Resurrection" => {
            vec![skill::effects::SkillEffect::Resurrection {
                power: cx.int_param("power", 0),
                hp_percent: cx.int_param("hpPercent", 0),
                mp_percent: cx.int_param("mpPercent", 0),
                cp_percent: cx.int_param("cpPercent", 0),
            }]
        }
        "ResurrectionSpecial" => {
            vec![skill::effects::SkillEffect::ResurrectionSpecial {
                power: param("power").unwrap_or(0.0) as i32,
                hp_percent: param("hpPercent").unwrap_or(0.0) as i32,
                mp_percent: param("mpPercent").unwrap_or(0.0) as i32,
                cp_percent: param("cpPercent").unwrap_or(0.0) as i32,
            }]
        }
        "Restoration" => match (param("itemId"), param("itemCount")) {
            (Some(item_id), Some(item_count)) => {
                vec![skill::effects::SkillEffect::GiveItem {
                    item_id: item_id as i32,
                    item_count: item_count as i64,
                    item_enchant_level: param("itemEnchantmentLevel").unwrap_or(0.0) as i32,
                }]
            }
            _ => Vec::new(),
        },
        "RestorationRandom" => vec![skill::effects::SkillEffect::GiveItemRandom {
            groups: groups.clone(),
        }],
        _ => return None,
    })
}
