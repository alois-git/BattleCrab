//! Effects that only change stats, including those for shields and reflected damage.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill;
use crate::model::stats::{Stat, StatModifierType};

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx {
        xml_name,
        params,
        level,
        modifier_mode,
        ..
    } = cx;
    let param = |key: &str| cx.param(key);
    let stat_mod = |stat: Stat, amount: f64| cx.stat_mod(stat, amount);

    Some(match xml_name.as_str() {
        // A bonus that only counts while the character moves in a certain way or stands
        // still, such as Vital Force (148) or Clear Mind (1297). The amount is always
        // added, never a percentage.
        "StatByMoveType" => {
            let stat = value_at(params, "stat", level).and_then(Stat::from_xml);
            let move_type =
                value_at(params, "type", level).and_then(crate::model::stats::MoveType::from_xml);
            match (stat, move_type, param("value")) {
                (Some(stat), Some(move_type), Some(amount)) => {
                    vec![cx.fixed_stat_mod(
                        stat,
                        StatModifierType::Diff,
                        amount,
                        Some(crate::model::stats::StatQualifier::MoveType(move_type)),
                    )]
                }
                _ => Vec::new(),
            }
        }
        "SkillTurning" => vec![skill::effects::SkillEffect::SkillTurning {
            chance: param("chance").unwrap_or(100.0) as i32,
            static_chance: value_at(params, "staticChance", level)
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
        }],
        // Raises the speed of running, walking and both ways of swimming. Flying uses the
        // running speed. A condition on the weapon stays on the effect.
        "Speed" => match param("amount") {
            Some(amount) => [
                Stat::RunSpeed,
                Stat::WalkSpeed,
                Stat::SwimRunSpeed,
                Stat::SwimWalkSpeed,
            ]
            .into_iter()
            .map(|stat| stat_mod(stat, amount))
            .collect(),
            None => Vec::new(),
        },
        // A bonus that only counts when attacking from one side: critical damage for Focus
        // Death (355) and Focus Power (357), the critical rate for Focus Chance (356).
        // Focus Chance changes the rate by -30 % from the front, +30 % from the side and
        // +60 % from behind.
        "CriticalRatePositionBonus" | "CriticalDamagePosition" => {
            let stat = if xml_name == "CriticalRatePositionBonus" {
                Stat::CriticalRate
            } else {
                Stat::CriticalDamage
            };
            let position = match value_at(params, "position", level) {
                Some("BACK") => crate::model::movement::Position::Back,
                Some("SIDE") => crate::model::movement::Position::Side,
                _ => crate::model::movement::Position::Front,
            };
            param("amount")
                .map(|amount| {
                    cx.fixed_stat_mod(
                        stat,
                        StatModifierType::Per,
                        amount,
                        Some(crate::model::stats::StatQualifier::Position(position)),
                    )
                })
                .into_iter()
                .collect()
        }
        // A bonus with a two-handed sword or blunt weapon, as with Rage (94) or Frenzy
        // (176). Only `pAtk` and `pAccuracy` are read, because no skill of the players sets
        // the others.
        "TwoHandedBluntBonus" | "TwoHandedSwordBonus" => {
            let weapon = if xml_name == "TwoHandedBluntBonus" {
                crate::data::item_data::kinds::WeaponType::Blunt.mask_bit()
            } else {
                crate::data::item_data::kinds::WeaponType::Sword.mask_bit()
            };
            let pair = |amount_key: &str, mode_key: &str, stat: Stat| {
                let amount =
                    value_at(params, amount_key, level).and_then(|v| v.parse::<f64>().ok())?;
                if amount == 0.0 {
                    return None;
                }
                let mode = if value_at(params, mode_key, level) == Some("PER") {
                    StatModifierType::Per
                } else {
                    StatModifierType::Diff
                };
                Some(skill::effects::SkillEffect::StatModifier(
                    skill::effects::StatModifierEffect {
                        stat,
                        mode,
                        amount,
                        weapon_condition: weapon,
                        two_handed: true,
                        hp_percent: 0,
                        ..Default::default()
                    },
                ))
            };
            [
                pair("pAtkAmount", "pAtkMode", Stat::PhysicalAttack),
                pair("pAccuracyAmount", "pAccuracyMode", Stat::AccuracyCombat),
            ]
            .into_iter()
            .flatten()
            .collect()
        }
        // A bonus that only counts at night. Shadow Sense (294) is the only skill that has
        // it, for accuracy. `game_loop::stats::night_stats` turns it on and off.
        "NightStatModify" => match value_at(params, "stat", level) {
            Some("ACCURACY_COMBAT") => {
                vec![skill::effects::SkillEffect::NightStatModify {
                    stat: Stat::AccuracyCombat,
                    amount: param("amount").unwrap_or(0.0),
                    mode: modifier_mode,
                }]
            }
            _ => Vec::new(),
        },
        // The MP that a toggle uses while it is on, such as Accuracy (256) or Guard Stance
        // (288).
        "MpConsumePerLevel" => {
            match (
                param("power"),
                value_at(params, "ticks", level).and_then(|v| v.parse::<i32>().ok()),
            ) {
                (Some(power), Some(ticks)) if ticks > 0 => {
                    vec![skill::effects::SkillEffect::MpConsumePerLevel { power, ticks }]
                }
                _ => Vec::new(),
            }
        }
        // Lucky (194) only has to be active. The code that needs it asks for the buff.
        "Lucky" => vec![skill::effects::SkillEffect::Lucky],
        // Blessing of Protection (5182). `pvp::protection_blessing_blocks` checks whether
        // the buff is there.
        "ProtectionBlessing" => {
            vec![skill::effects::SkillEffect::ProtectionBlessing]
        }
        // Noblesse Blessing (1323). It has no values of its own. The code for a player's
        // death checks whether the buff is there.
        "NoblesseBless" => vec![skill::effects::SkillEffect::NoblesseBless],
        // Reflects a share of the damage back to the attacker, as with Song of Vengeance
        // (305).
        "DamageShield" => vec![skill::effects::SkillEffect::DamageShield {
            amount: param("amount").unwrap_or(0.0),
        }],
        "PolearmSingleTarget" => {
            vec![skill::effects::SkillEffect::PolearmSingleTarget]
        }
        "Passive" => vec![skill::effects::SkillEffect::Passive],
        _ => return None,
    })
}
