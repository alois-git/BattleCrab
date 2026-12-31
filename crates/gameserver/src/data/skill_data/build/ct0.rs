//! The effects that this server's skill files name differently from the other modules here,
//! mapped to the [`skill::effects::SkillEffect`] that does the same. An unknown one falls
//! through and is reported as a gap.
//!
//! - Damage effects such as `PhysicalDamage` and `MagicalDamage` take their power from the
//!   skill's own `<power>` and not from the effect. They read it from `values`.
//! - `StatModify` changes the stat named in `<stat>`. In `DIFF` mode it adds the amount,
//!   and in `PER` mode it multiplies by `amount / 100 + 1`.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::{Stat, StatModifierType};

/// What the name in `<stat>` changes.
enum Target {
    /// A plain stat; `amount`/`mode` as written.
    One(Stat),
    /// Several stats at once: `runSpd` stands for every movement speed.
    Stats(&'static [Stat]),
    /// The reuse time or MP cost of one kind of skill: 0 physical, 1 magic, 3 dance. Only
    /// in `PER` mode.
    Reuse(i32),
    MpCost(i32),
    /// The chance to evade physical skills (`pSkillEvas`).
    SkillEvasion,
    /// Above 0, all debuffs or all buffs are refused.
    DebuffBlock,
    BuffBlock,
    /// Skill Mastery (330 and 331). The value is not an amount: 1 means that the chance
    /// depends on STR, and 4 on INT. Any other value gives no chance.
    SkillMastery,
    /// A known stat that has no effect in the game.
    Inert,
}

/// The target for a name in `<stat>`. Returns `None` if the server does not know it, which
/// is reported as a gap.
fn ct0_stat(name: &str) -> Option<Target> {
    use Target::{
        BuffBlock, DebuffBlock, Inert, MpCost, One, Reuse, SkillEvasion, SkillMastery, Stats,
    };
    const MOVE: &[Stat] = &[
        Stat::RunSpeed,
        Stat::WalkSpeed,
        Stat::SwimRunSpeed,
        Stat::SwimWalkSpeed,
    ];
    Some(match name {
        "maxBuffCount" => One(Stat::MaxBuffSlots),
        "pAtk" => One(Stat::PhysicalAttack),
        "pDef" => One(Stat::PhysicalDefence),
        "mAtk" => One(Stat::MagicalAttack),
        "mDef" => One(Stat::MagicalDefence),
        "pAtkSpd" => One(Stat::PhysicalAttackSpeed),
        "mAtkSpd" => One(Stat::MagicAttackSpeed),
        "critRate" => One(Stat::CriticalRate),
        "mCritRate" => One(Stat::MagicCriticalRate),
        "critDmg" => One(Stat::CriticalDamage),
        "critDmgAdd" => One(Stat::CriticalDamageAdd),
        "mCritPower" => One(Stat::MagicCriticalDamage),
        "rEvas" => One(Stat::EvasionRate),
        "accCombat" => One(Stat::AccuracyCombat),
        "maxHp" => One(Stat::MaxHp),
        "maxMp" => One(Stat::MaxMp),
        "maxCp" => One(Stat::MaxCp),
        "regHp" => One(Stat::RegenerateHpRate),
        "regMp" => One(Stat::RegenerateMpRate),
        "regCp" => One(Stat::RegenerateCpRate),
        // One name for all movement speeds.
        "runSpd" => Stats(MOVE),
        "fishingExpertise" => One(Stat::FishingExpertise),
        "cancel" => One(Stat::AttackCancel),
        "rShld" => One(Stat::ShieldDefenceRate),
        "sDef" => One(Stat::ShieldDefence),
        "atkCountMax" => One(Stat::AttackCountMax),
        "pAtkRange" => One(Stat::PhysicalAttackRange),
        "blowRate" => One(Stat::BlowRate),
        "healEffect" => One(Stat::HealEffect),
        "absorbDam" => One(Stat::AbsorbDamagePercent),
        "reflectDam" => One(Stat::ReflectDamagePercent),
        "reflectSkillPhysic" => One(Stat::ReflectSkillPhysic),
        "reflectSkillMagic" => One(Stat::ReflectSkillMagic),
        "vengeancePdam" => One(Stat::VengeanceSkillPhysicalDamage),
        "transDam" => One(Stat::TransferDamageSummonPercent),
        "manaCharge" => One(Stat::ManaCharge),
        "damageZoneVuln" => One(Stat::DamageZoneVuln),
        "breath" => One(Stat::Breath),
        "fall" => One(Stat::Fall),
        "weightLimit" => One(Stat::WeightLimit),
        "weightPenalty" => One(Stat::WeightPenalty),
        "inventoryLimit" => One(Stat::InventoryNormal),
        "whLimit" => One(Stat::StoragePrivate),
        "privateSellLimit" => One(Stat::TradeSell),
        "privateBuyLimit" => One(Stat::TradeBuy),
        "dwarfRecipeLimit" => One(Stat::RecipeDwarven),
        "commonRecipeLimit" => One(Stat::RecipeCommon),
        "reduceExpLostByPvp" => One(Stat::ReduceExpLostByPvp),
        "reduceExpLostByMob" => One(Stat::ReduceExpLostByMob),
        "pvpPhysDmg" => One(Stat::PvpPhysicalAttackDamage),
        "pvpPhysSkillsDmg" => One(Stat::PvpPhysicalSkillDamage),
        "pvpMagicalDmg" => One(Stat::PvpMagicalSkillDamage),
        "firePower" => One(Stat::FirePower),
        "waterPower" => One(Stat::WaterPower),
        "windPower" => One(Stat::WindPower),
        "earthPower" => One(Stat::EarthPower),
        "holyPower" => One(Stat::HolyPower),
        "darkPower" => One(Stat::DarkPower),
        "fireRes" => One(Stat::FireRes),
        "waterRes" => One(Stat::WaterRes),
        "windRes" => One(Stat::WindRes),
        "earthRes" => One(Stat::EarthRes),
        "holyRes" => One(Stat::HolyRes),
        "darkRes" => One(Stat::DarkRes),
        "debuffVuln" => One(Stat::ResistAbnormalDebuff),
        "cancelVuln" => One(Stat::ResistDispelBuff),
        "pReuse" => Reuse(0),
        "mReuse" => Reuse(1),
        "dReuse" => Reuse(3),
        "physicalMpConsumeRate" => MpCost(0),
        "magicalMpConsumeRate" => MpCost(1),
        "danceMpConsumeRate" => MpCost(3),
        "pSkillEvas" => SkillEvasion,
        "debuffImmunity" => DebuffBlock,
        "buffImmunity" => BuffBlock,
        // The angle in which the shield blocks is this value + 120. From 360 on it blocks
        // from all sides, as with Aegis (316 and 318).
        "shieldDefAngle" => One(Stat::ShieldDefenceAngle),
        "skillCritical" => SkillMastery,
        // Multiplies the chance of Skill Mastery. Focus Skill Mastery (334) makes it 11
        // times as high.
        "skillCriticalProbability" => One(Stat::SkillMasteryRate),
        // The chance of the Death Penalty is multiplied by one of these stats, depending on
        // who killed the player: a raid boss, a monster, or another player.
        "reduceDeathPenaltyByRaid" => One(Stat::ReduceDeathPenaltyByRaid),
        "reduceDeathPenaltyByMob" => One(Stat::ReduceDeathPenaltyByMob),
        "reduceDeathPenaltyByPvp" => One(Stat::ReduceDeathPenaltyByPvp),
        // Nothing reads this limit, so the freight part of Expand Storage (1371) has no
        // effect. The freight always has `MaximumFreightSlots`.
        "freightLimit" => Inert,
        _ => return None,
    })
}

/// The skill's own `<power>`, or 0 if it has none.
fn skill_power(cx: &Cx<'_>) -> f64 {
    value_at(cx.values, "power", cx.level)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// The skill's own `<baseCritRate>` in percent, or 0 if it has none. The STR bonus is
/// multiplied onto it.
fn base_crit_rate(cx: &Cx<'_>) -> f64 {
    value_at(cx.values, "baseCritRate", cx.level)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// Whether a shield cannot block the skill (`<ignoreShld>`).
fn ignore_shield(cx: &Cx<'_>) -> bool {
    value_at(cx.values, "ignoreShld", cx.level).is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<SkillEffect>> {
    let param = |key: &str| cx.param(key);
    Some(match cx.xml_name.as_str() {
        // Conditions on the weapon or armor type were already read by the parser.
        "StatModify" => {
            let target = value_at(cx.params, "stat", cx.level).and_then(ct0_stat)?;
            let amount = param("amount").unwrap_or(0.0);
            let per = cx.modifier_mode == StatModifierType::Per;
            match target {
                Target::One(stat) => vec![cx.stat_mod(stat, amount)],
                Target::Stats(stats) => stats.iter().map(|&s| cx.stat_mod(s, amount)).collect(),
                Target::Reuse(magic_type) if per => {
                    vec![SkillEffect::Reuse { magic_type, amount }]
                }
                Target::MpCost(magic_type) if per => {
                    vec![SkillEffect::MagicMpCost { magic_type, amount }]
                }
                Target::SkillEvasion if !per => vec![SkillEffect::SkillEvasion {
                    magic_type: 0,
                    amount,
                }],
                Target::DebuffBlock if amount > 0.0 => vec![SkillEffect::DebuffBlock],
                Target::BuffBlock if amount > 0.0 => vec![SkillEffect::BuffBlock],
                Target::SkillMastery if !per => {
                    let base = match amount as i32 {
                        1 => Some(crate::model::stats::BaseStat::Str),
                        4 => Some(crate::model::stats::BaseStat::Int),
                        _ => None,
                    };
                    base.map(|b| {
                        cx.fixed_stat_mod(
                            Stat::SkillMastery,
                            StatModifierType::Diff,
                            b.ordinal() as f64,
                            None,
                        )
                    })
                    .into_iter()
                    .collect()
                }
                Target::Inert => Vec::new(),
                // A mode the target has no equivalent for: a gap.
                _ => return None,
            }
        }
        // Adds one seed of the element to the target.
        "ElementSeed" => vec![SkillEffect::ElementSeed {
            element: value_at(cx.params, "element", cx.level)
                .and_then(crate::model::stats::Element::from_xml)?,
        }],
        // Takes a percentage of the current CP.
        "CpDamPercent" => vec![SkillEffect::CpDamPercent {
            power: param("power").unwrap_or(0.0),
        }],
        // How many cubics the player can have. The stat already counts one.
        "CubicMastery" => vec![cx.fixed_stat_mod(
            Stat::MaxCubic,
            StatModifierType::Diff,
            f64::from(cx.int_param("cubicCount", 1)),
            None,
        )],
        // Hides the player from monsters. If the skill has a `power`, as Silent Move (221)
        // does, it also uses MP on every tick, and the skill ends when there is not enough.
        "SilentMove" => {
            let mut out = vec![SkillEffect::SilentMove];
            let power = param("power").unwrap_or(0.0);
            let ticks = cx.int_param("ticks", 0);
            if power > 0.0 && ticks > 0 {
                out.push(SkillEffect::ManaDamOverTime { power, ticks });
            }
            out
        }
        "ChangeFishingMastery" => vec![SkillEffect::ChangeFishingMastery],
        "Debuff" => vec![SkillEffect::Debuff],
        "ClanGate" => vec![SkillEffect::ClanGate],
        "StaticDamage" => vec![SkillEffect::StaticDamage {
            power: param("power").unwrap_or(0.0),
        }],
        "Distrust" => vec![SkillEffect::Distrust {
            chance: param("power").unwrap_or(0.0) as i32,
            seconds: param("time").unwrap_or(0.0) as i32,
        }],
        // Restores MP to the caster.
        "MpByLevel" => vec![SkillEffect::MpByLevel {
            power: param("power").unwrap_or(0.0),
        }],
        "RunAway" => vec![SkillEffect::RunAway {
            chance: param("power").unwrap_or(0.0) as i32,
            seconds: param("time").unwrap_or(0.0) as i32,
        }],
        // This effect does nothing. Every skill that has it also has a `StatModify` that
        // does the work.
        "Buff" => Vec::new(),
        // In the skill files, `PhysicalAttack` raises P. Atk., and the damage effect is
        // called `PhysicalDamage`. It must be matched here, before the damage effects, or
        // Final Frenzy (290) and Zealot (292) would hit instead.
        "PhysicalAttack" => vec![cx.stat_mod(Stat::PhysicalAttack, param("amount").unwrap_or(0.0))],
        // Both take no params: the power, the critical chance and the chance of
        // the blow come from the skill.
        "FatalBlow" | "Backstab" => vec![SkillEffect::Blow {
            power: param("power").unwrap_or_else(|| skill_power(cx)),
            // The `chanceBonus` of the official data is 10 times `blowChance`.
            chance_bonus: 10.0
                * value_at(cx.values, "blowChance", cx.level)
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(0.0),
            critical_chance: Some(base_crit_rate(cx)),
            backstab: cx.xml_name == "Backstab",
        }],
        // Physical damage that a shield can block unless the skill ignores shields.
        "PhysicalDamage" => vec![SkillEffect::PhysicalAttack {
            power: skill_power(cx),
            p_atk_mod: 1.0,
            p_def_mod: 1.0,
            critical_chance: base_crit_rate(cx),
            ignore_shield_defence: ignore_shield(cx),
        }],
        "FlyAway" => vec![SkillEffect::FlyAway {
            radius: param("radius")? as i32,
        }],
        "FlySelf" => vec![SkillEffect::FlySelf {
            radius: param("radius")? as i32,
        }],
        "PhysicalDamageHpLink" => vec![SkillEffect::PhysicalAttackHpLink {
            power: skill_power(cx),
            p_atk_mod: 1.0,
            p_def_mod: 1.0,
            critical_chance: base_crit_rate(cx),
            ignore_shield_defence: ignore_shield(cx),
        }],
        "MagicalDamage" => vec![SkillEffect::MagicalAttack {
            power: skill_power(cx),
        }],
        "MagicalDamageByDistance" => vec![SkillEffect::MagicalAttackByDistance {
            power: skill_power(cx),
        }],
        // The damage uses the power of the skill. The `<power>` of the effect is the share
        // of the damage that heals the caster (0.4 = 40 %).
        "HpDrain" => vec![SkillEffect::HpDrain {
            power: skill_power(cx),
            percentage: param("power").unwrap_or(0.0) * 100.0,
        }],
        // The damage uses the power of the skill.
        "DeathLink" => vec![SkillEffect::DeathLink {
            power: skill_power(cx),
        }],
        // Damage to MP. A magic critical hit triples it without a limit.
        "MagicalDamageMp" => vec![SkillEffect::MagicalAttackMp {
            power: skill_power(cx),
            critical: true,
            critical_limit: f64::MAX,
        }],
        "EnergyDamage" => vec![SkillEffect::EnergyAttack {
            power: param("power").unwrap_or(0.0),
            critical_chance: param("criticalChance").unwrap_or(0.0),
            p_def_mod: 1.0,
            ignore_shield_defence: value_at(cx.params, "ignoreShieldDefence", cx.level)
                == Some("true"),
        }],
        // All three stop the target from acting. The abnormal type of the skill tells them
        // apart.
        "Stun" | "Sleep" | "Paralyze" => {
            vec![SkillEffect::BlockActions { conditional: false }]
        }
        // The target can neither act nor take damage.
        "Petrification" => vec![
            SkillEffect::BlockActions { conditional: false },
            SkillEffect::DamageBlock {
                block_hp: true,
                block_mp: false,
            },
            SkillEffect::DamageBlock {
                block_hp: false,
                block_mp: true,
            },
        ],
        "Invincible" => vec![
            SkillEffect::DamageBlock {
                block_hp: true,
                block_mp: false,
            },
            SkillEffect::DamageBlock {
                block_hp: false,
                block_mp: true,
            },
        ],
        // The player cannot move while the buff lasts.
        "ImmobileBuff" => vec![SkillEffect::BlockMove],
        // Restores a fixed amount of CP, up to the maximum that can be restored.
        "CpHeal" => vec![SkillEffect::Cp {
            amount: param("power").unwrap_or(0.0),
            percent: false,
        }],
        // Adds one charge, up to `charge`.
        "FocusEnergy" => vec![SkillEffect::FocusMomentum {
            amount: 1,
            max_charges: cx.int_param("charge", 0),
        }],
        // `minAttackerLevel` and `maxAttackerLevel` are ignored. The skill files always
        // write 1 and 100.
        "TriggerSkillByDamageReceived" => vec![SkillEffect::TriggerSkillByDamage {
            min_damage: param("minDamage").unwrap_or(1.0) as i32,
            chance: param("chance").unwrap_or(100.0) as i32,
            skill_id: param("skillId").unwrap_or(0.0) as i32,
            skill_level: param("skillLevel").unwrap_or(1.0) as i32,
            hp_percent: param("hpPercent").unwrap_or(100.0) as i32,
            attacker_playable_only: value_at(cx.params, "attackerType", cx.level)
                == Some("Playable"),
            on_attacker: value_at(cx.params, "targetType", cx.level) == Some("TARGET"),
        }],
        _ => return None,
    })
}

/// The gap key for a `StatModify` this module could not represent: the stat
/// name, plus the mode when the stat is known but the mode has no equivalent.
pub(super) fn stat_modify_gap(cx: &Cx<'_>) -> String {
    let stat = value_at(cx.params, "stat", cx.level).unwrap_or("?");
    if ct0_stat(stat).is_some() {
        format!("StatModify/{stat}/{}", cx.mode)
    } else {
        format!("StatModify/{stat}")
    }
}
