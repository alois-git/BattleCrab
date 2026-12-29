//! Stat-modifier effects — the `<effect>` names that reduce to one or more
//! `StatModifier`s, plus the shield/reflect stats built the same way.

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
        // Vital Force (148), Esprit (171), Acrobatic Move (225),
        // Clear Mind (1297): a flat stat bonus that only counts
        // while the creature is in the named locomotion state.
        // Java names its own `<stat>`/`<type>`/`<value>` rather
        // than using the generic `amount`/`mode` pair, and merges
        // into `_moveTypeStats` — always additive, never percent —
        // so `modifier_mode` is deliberately not consulted.
        //
        // Before this arm the effect fell through to
        // `EFFECT_REGISTRY`, wasn't found, and was dropped: Vital
        // Force and Clear Mind carry *only* `StatByMoveType`, so
        // both were passives that did precisely nothing.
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
        // `Speed` pumps four move-speed stats at once (Java
        // `Speed.pump`); the 1-name→1-stat `EFFECT_REGISTRY` can't
        // express that, so expand it here. Without this, movement
        // buffs (Wind Walk, Agility) loaded with an empty effect
        // list and did nothing — server or client.
        // `Speed.pump` merges the amount onto **six** speed
        // stats: RUN/WALK, SWIM_RUN/SWIM_WALK and
        // FLY_RUN/FLY_WALK. The two fly stats are dropped here
        // and the drop is inert: nothing on this port reads
        // `FLY_RUN_SPEED`, because `UserInfo` derives a rider's
        // flight speed from the *run* speed
        // (`isFlying() ? runSpd : 0`, Java's own shape) — so a
        // Speed buff already reaches a wyvern rider through the
        // stat that is modelled.
        //
        // The handler's `weaponType` gate (`ConditionUsingItemType`)
        // is not dropped: it rides `weapon_condition` on the
        // effect, which `stat_mod` copies and
        // `conditioned_passive_buffs` filters on.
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
        // Focus Death (355), Focus Power (357): a crit-damage
        // multiplier that applies only from a given attack
        // position. Java merges `(amount/100)+1` multiplicatively
        // into `_positionTypeStats` — a different map, merge and
        // identity from the move-type one, so the qualifier routes
        // it accordingly. Read only by the *autoattack* branch of
        // `calcCritDamage`, matching Java.
        // `CriticalRatePositionBonus` (Focus Chance 356) — the
        // crit-*rate* twin of `CriticalDamagePosition`, and the
        // only skill on this dist that declares all three
        // positions at once (−30 front, +30 side, +60 back).
        "CriticalRatePositionBonus" | "CriticalDamagePosition" => {
            let stat = if xml_name == "CriticalRatePositionBonus" {
                Stat::CriticalRate
            } else {
                Stat::CriticalDamage
            };
            let position = match value_at(params, "position", level) {
                // Java `params.getEnum("position", Position.class, Position.FRONT)`.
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
        // Rage 94, Frenzy 176, Two-handed Weapon Mastery 293.
        // Java's handler carries eleven stat/mode pairs; the only
        // ones any reachable skill sets are `pAtk` and
        // `pAccuracy`, so those two are read and the rest keep
        // their zero default (the same
        // scope-to-what-the-dist-reaches call `TriggerSkillByAttack`
        // made).
        //
        // Two conditions, both from Java's static fields:
        // `ConditionUsingItemType(BLUNT|SWORD)` — expressed through
        // the existing `weapon_condition` mask — and
        // `ConditionUsingSlotType(SLOT_LR_HAND)`, the new
        // `two_handed` axis.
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
        // Unlike every other stat effect, this one names its
        // target with Java's **`Stat` enum name** in a `<stat>`
        // child rather than through the effect name, so it
        // needs its own lookup. `ACCURACY_COMBAT` is the only
        // one on this dist (Shadow Sense 294); an unknown name
        // yields no effect and is recorded as a gap.
        //
        // The grant is night-gated and lands through
        // `game_loop::stats::night_stats`, not the ordinary stat
        // pipeline — see the variant's docs.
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
        // Fighter-class toggle upkeep (Accuracy 256, Guard Stance
        // 288, War Frenzy 424, Super Haste 7029, …): without this
        // arm the effect fell through to `EFFECT_REGISTRY`, wasn't
        // found, and the toggle's *stat* half (parsed separately,
        // below) landed as a free buff with no MP cost at all.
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
        // `Lucky` (194) is an **empty effect** in Java — its
        // handler has only a `canStart` guard. The mechanic
        // lives in `Player.isLucky()`, which asks whether the
        // *buff* is present, so all this has to do is land.
        "Lucky" => vec![skill::effects::SkillEffect::Lucky],
        // Blessing of Protection (5182): PK-damage immunity
        // (`pvp::protection_blessing_blocks`). No stat
        // modifier, so it would otherwise fall through to an empty
        // effect list and never land as a buff — carry a marker so
        // `apply_skill_effects` still creates the icon-only timed buff.
        "ProtectionBlessing" => {
            vec![skill::effects::SkillEffect::ProtectionBlessing]
        }
        // Noblesse Blessing (1323): no params, no stat modifier —
        // the whole mechanic is the `NOBLESS_BLESSING` flag the
        // death path reads. Without this arm the effect fell through
        // to `EFFECT_REGISTRY`, wasn't found, and the buff was
        // dropped whole (the skill cast but nothing landed).
        "NoblesseBless" => vec![skill::effects::SkillEffect::NoblesseBless],
        // Song of Vengeance (305): the combat damage-reflect
        // path isn't modeled, so carry an icon-only marker
        // (like `VampiricAttack`) rather than dropping the buff
        // whole at the empty-effects guard — it must still show
        // and expire.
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
