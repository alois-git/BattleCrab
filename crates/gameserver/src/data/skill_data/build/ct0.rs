//! CT_0 Interlude's effect handler names, represented on the engine effects
//! this port already runs.
//!
//! CT_0's datapack (`dist/game/data/stats/skills`) names its handlers after
//! the Interlude-era L2J effects (`handlers/skill/effects/*.java` in CT_0's
//! `dist/game/data/scripts`), not the Classic ones the rest of this builder
//! was ported from. Each arm below reads the CT_0 handler's constructor and
//! maps it onto the Classic-shaped [`skill::effects::SkillEffect`] that does
//! the same thing; an effect with no equivalent engine effect is left to fall
//! through and is recorded as a gap (see `docs/PURE_INTERLUDE.md`).
//!
//! Two shape differences recur:
//!
//! * the damage handlers (`PhysicalDamage`, `MagicalDamage`, …) take their
//!   power from the **skill's** `<power>` (`Skill.getPower()`), not from an
//!   effect `<power>` param — so they read `values`, the skill-level table;
//! * `StatModify` is one generic handler over Java's `Stat` enum, keyed by the
//!   stat's XML name in `<stat>` (CT_0 `mechanics/stats/Stat.java`), pumping
//!   `mergeAdd(amount)` in `DIFF` mode and `mergeMul(amount/100 + 1)` in `PER`
//!   mode — exactly what [`Cx::stat_mod`] produces for a Classic stat effect.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::{Stat, StatModifierType};

/// What one CT_0 `<stat>` name pumps on this engine.
enum Target {
    /// A plain stat; `amount`/`mode` as written.
    One(Stat),
    /// Several stats at once (CT_0's single `runSpd` = every move speed).
    Stats(&'static [Stat]),
    /// CT_0 adds this to a base-0 *vulnerability* that its formula reads as
    /// `1 + v/100`; the Classic stat is the multiplier itself, so a `DIFF`
    /// amount becomes a `PER` one. A `PER` amount has no equivalent.
    VulnAsMultiplier(Stat),
    /// `pReuse`/`mReuse`/`dReuse` and the three MP-consume rates: CT_0 keys
    /// them per skill kind, as the engine's `Reuse`/`MagicMpCost` do by
    /// `magicType` (0 physical, 1 magic, 3 dance). `PER` only.
    Reuse(i32),
    MpCost(i32),
    /// `pSkillEvas` — physical-skill evasion, the engine's `SkillEvasion`
    /// bucket 0. `DIFF` only.
    SkillEvasion,
    /// `debuffImmunity` / `buffImmunity` — CT_0 refuses the effect while the
    /// stat is above 0: the engine's `DebuffBlock` / `BuffBlock` flags.
    DebuffBlock,
    BuffBlock,
    /// `skillCritical` (Skill Mastery 330/331) — `Formulas.calcSkillMastery`
    /// reads it as a *selector*, not a magnitude: `(int) value` 1 picks STR's
    /// bonus, 4 picks INT's, anything else gives a 0 % chance. The engine's
    /// `SkillMastery` stat stores the chosen `BaseStat`'s ordinal instead.
    SkillMastery,
    /// A stat CT_0 declares and its Java never reads on a live path: the
    /// effect is real but does nothing, so it maps to nothing.
    Inert,
}

/// CT_0 `Stat` XML name → engine target. `None`: no engine stat reads it
/// (listed in the gap report).
fn ct0_stat(name: &str) -> Option<Target> {
    use Target::{
        BuffBlock, DebuffBlock, Inert, MpCost, One, Reuse, SkillEvasion, SkillMastery, Stats,
        VulnAsMultiplier,
    };
    const MOVE: &[Stat] = &[
        Stat::RunSpeed,
        Stat::WalkSpeed,
        Stat::SwimRunSpeed,
        Stat::SwimWalkSpeed,
    ];
    Some(match name {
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
        // CT_0 has one move-speed stat (`MOVE_SPEED("runSpd")`); the Classic
        // `Speed` handler pumps the same four the engine keeps.
        "runSpd" => Stats(MOVE),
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
        "debuffVuln" => VulnAsMultiplier(Stat::ResistAbnormalDebuff),
        "cancelVuln" => VulnAsMultiplier(Stat::ResistDispelBuff),
        "pReuse" => Reuse(0),
        "mReuse" => Reuse(1),
        "dReuse" => Reuse(3),
        "physicalMpConsumeRate" => MpCost(0),
        "magicalMpConsumeRate" => MpCost(1),
        "danceMpConsumeRate" => MpCost(3),
        "pSkillEvas" => SkillEvasion,
        "debuffImmunity" => DebuffBlock,
        "buffImmunity" => BuffBlock,
        // `Formulas.calcShldUse`: `degreeside = getValue(SHIELD_DEFENCE_ANGLE,
        // 0) + 120`, every angle once it reaches 360 (Aegis 316/318 add 360).
        "shieldDefAngle" => One(Stat::ShieldDefenceAngle),
        "skillCritical" => SkillMastery,
        // `calcSkillMastery`'s `chance *= getValue(SKILL_CRITICAL_PROBABILITY,
        // 1)` — Focus Skill Mastery 334 (`PER 1000`, ×11).
        "skillCriticalProbability" => One(Stat::SkillMasteryRate),
        // `DeathPenalty.calculate`: the death-penalty chance × the stat
        // matching the killer (raid / monster / playable), identity 1.
        "reduceDeathPenaltyByRaid" => One(Stat::ReduceDeathPenaltyByRaid),
        "reduceDeathPenaltyByMob" => One(Stat::ReduceDeathPenaltyByMob),
        "reduceDeathPenaltyByPvp" => One(Stat::ReduceDeathPenaltyByPvp),
        // `FREIGHT_LIM` is read only by `PlayerFreight.validateCapacity` on a
        // freight that has an *owner*, and no CT_0 path asks that freight:
        // `RequestPackageSend` checks the recipient's freight built as
        // `new PlayerFreight(objectId)` (owner `null`, plain
        // `MaximumFreightSlots`), and withdrawing checks nothing. Expand
        // Storage's (1371) freight half is inert in CT_0.
        "freightLimit" => Inert,
        _ => return None,
    })
}

/// The skill-level `<power>` (CT_0 `Skill.getPower()`), 0 when absent.
fn skill_power(cx: &Cx<'_>) -> f64 {
    value_at(cx.values, "power", cx.level)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// The skill-level `<baseCritRate>` (CT_0 `Skill.getBaseCritRate()`), 0 when
/// absent. CT_0 rolls `baseCritRate × 10 × STR bonus` per mille — the same
/// percentage the engine's `critical_chance × STR bonus` rolls — and skips the
/// roll at 0; the engine's Classic formula floors the chance at 5 % instead
/// (recorded in `docs/PURE_INTERLUDE.md`).
fn base_crit_rate(cx: &Cx<'_>) -> f64 {
    value_at(cx.values, "baseCritRate", cx.level)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// The skill-level `<ignoreShld>` (CT_0 `Skill.ignoreShield()`, read by
/// `Formulas.calcShldUse` for every skill hit): 15 skills set it.
fn ignore_shield(cx: &Cx<'_>) -> bool {
    value_at(cx.values, "ignoreShld", cx.level).is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<SkillEffect>> {
    let param = |key: &str| cx.param(key);
    Some(match cx.xml_name.as_str() {
        // `StatModify.java`: `stat`, `amount` (default 0), `mode` (default
        // DIFF), plus the `weaponType`/`armorType` gate the parser already
        // folds into the effect's condition masks.
        "StatModify" => {
            let target = value_at(cx.params, "stat", cx.level).and_then(ct0_stat)?;
            let amount = param("amount").unwrap_or(0.0);
            let per = cx.modifier_mode == StatModifierType::Per;
            match target {
                Target::One(stat) => vec![cx.stat_mod(stat, amount)],
                Target::Stats(stats) => stats.iter().map(|&s| cx.stat_mod(s, amount)).collect(),
                Target::VulnAsMultiplier(stat) if !per => {
                    vec![cx.fixed_stat_mod(stat, StatModifierType::Per, amount, None)]
                }
                // `calcEffectSuccess` reads `1 + getValue(DEBUFF_VULN, 1)/100`
                // with a **base of 1**, so a `PER` amount scales that 1, not
                // the multiplier: Prophecy of Water's `-10` moves the
                // multiplier from 1.01 to 1.009 — a 0.1 % change, ported as
                // the `amount / 100` percent it is.
                Target::VulnAsMultiplier(stat) => {
                    vec![cx.fixed_stat_mod(stat, StatModifierType::Per, amount / 100.0, None)]
                }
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
                        // CT_0's datapack writes `2` on both 330 (STR) and 331
                        // (INT), which its own `calcSkillMastery` switch maps to
                        // a 0 % chance: Skill Mastery never procs in CT_0.
                        _ => None,
                    };
                    base.map(|b| {
                        cx.fixed_stat_mod(Stat::SkillMastery, StatModifierType::Diff, b.ordinal() as f64, None)
                    })
                    .into_iter()
                    .collect()
                }
                Target::Inert => Vec::new(),
                // A mode the target has no equivalent for: a gap.
                _ => return None,
            }
        }
        // `ElementSeed.java`: one seed of `<element>` on the effected player.
        "ElementSeed" => vec![SkillEffect::ElementSeed {
            element: value_at(cx.params, "element", cx.level)
                .and_then(crate::model::stats::Element::from_xml)?,
        }],
        // `CpDamPercent.java`: `power` (default 0) % of current CP.
        "CpDamPercent" => vec![SkillEffect::CpDamPercent {
            power: param("power").unwrap_or(0.0),
        }],
        // `CubicMastery.java`: `cubicCount` (default 1) becomes the player's
        // cubic allowance (`setMaxCubicCount`), reset to 1 on exit — the
        // engine's additive `MaxCubic`, which the buff's removal undoes.
        // (Classic read an `amount` here and so parsed to nothing.)
        "CubicMastery" => vec![cx.fixed_stat_mod(
            Stat::MaxCubic,
            StatModifierType::Diff,
            f64::from(cx.int_param("cubicCount", 1)),
            None,
        )],
        // CT_0 `SilentMove.java` is the `SILENT_MOVE` flag **plus** an MP
        // upkeep (`power × ticksMultiplier` per tick, the toggle dropped with
        // `YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP` when short) — exactly
        // `ManaDamOverTime`'s tick. Silent Move 221 writes `power 5 / ticks 5`;
        // the flag-only carriers (Stealth 411, Dance of Shadows 366) write
        // none. Its `chance` param is read by nothing.
        "SilentMove" => {
            let mut out = vec![SkillEffect::SilentMove];
            let power = param("power").unwrap_or(0.0);
            let ticks = cx.int_param("ticks", 0);
            if power > 0.0 && ticks > 0 {
                out.push(SkillEffect::ManaDamOverTime { power, ticks });
            }
            out
        }
        // `Distrust.java`: no parameters.
        "Distrust" => vec![SkillEffect::Distrust],
        // `MpByLevel.java`: `power` (default 0), restored to the effector.
        "MpByLevel" => vec![SkillEffect::MpByLevel {
            power: param("power").unwrap_or(0.0),
        }],
        // `RunAway.java`: `power` only (default 0); the `time`/`chance` the
        // datapack also writes are not read.
        "RunAway" => vec![SkillEffect::RunAway {
            power: param("power").unwrap_or(0.0) as i32,
        }],
        // `Buff.java`: no parameters, no pump — it only types the effect
        // `BUFF` and keeps a passive/toggle ticking. Every CT_0 carrier pairs
        // it with a `StatModify` that does the work.
        "Buff" => Vec::new(),
        // `PhysicalAttack.java` in CT_0 is an `AbstractConditionalHpEffect`
        // over `Stat.POWER_ATTACK` (`amount`/`mode`, `hpPercent` gate) —
        // Classic's `PAtk`. Classic's `PhysicalAttack` was the damage effect
        // CT_0 calls `PhysicalDamage`; matching the name before the damage
        // arm keeps Final Frenzy (290) / Zealot (292) a pump, not a hit.
        "PhysicalAttack" => vec![cx.stat_mod(Stat::PhysicalAttack, param("amount").unwrap_or(0.0))],
        // `FatalBlow`/`Backstab.java` take no params: `calcBlowDamage` reads
        // the skill-level `<power>`, the crit roll is the skill's
        // `<baseCritRate>`. (The land roll is CT_0's
        // `blowChance × DEX × side`, which the engine's Classic
        // `calc_blow_success` does not reproduce — `docs/PURE_INTERLUDE.md`.)
        "FatalBlow" | "Backstab" => vec![SkillEffect::Blow {
            power: param("power").unwrap_or_else(|| skill_power(cx)),
            chance_boost: 0.0,
            critical_chance: Some(base_crit_rate(cx)),
            backstab: cx.xml_name == "Backstab",
        }],
        // `PhysicalDamage.java` → `Formulas.calcPhysDam(skill)`: the classic
        // `PhysicalAttack` core with no pAtk/pDef mods and no shield bypass.
        "PhysicalDamage" => vec![SkillEffect::PhysicalAttack {
            power: skill_power(cx),
            p_atk_mod: 1.0,
            p_def_mod: 1.0,
            critical_chance: base_crit_rate(cx),
            ignore_shield_defence: ignore_shield(cx),
        }],
        "PhysicalDamageHpLink" => vec![SkillEffect::PhysicalAttackHpLink {
            power: skill_power(cx),
            p_atk_mod: 1.0,
            p_def_mod: 1.0,
            critical_chance: base_crit_rate(cx),
            ignore_shield_defence: ignore_shield(cx),
        }],
        // `MagicalDamage.java` → `Formulas.calcMagicDam(skill)`.
        "MagicalDamage" => vec![SkillEffect::MagicalAttack {
            power: skill_power(cx),
        }],
        // `MagicalDamageMp.java` → `calcManaDam`, ×3 on a magic crit with no
        // cap (Classic's `criticalLimit`).
        "MagicalDamageMp" => vec![SkillEffect::MagicalAttackMp {
            power: skill_power(cx),
            critical: true,
            critical_limit: f64::MAX,
        }],
        // `EnergyDamage.java`: `power`, `criticalChance` (default 0),
        // `ignoreShieldDefence`; the charge spend is the skill's own
        // `<chargeConsume>`.
        "EnergyDamage" => vec![SkillEffect::EnergyAttack {
            power: param("power").unwrap_or(0.0),
            critical_chance: param("criticalChance").unwrap_or(0.0),
            p_def_mod: 1.0,
            charge_consume: value_at(cx.values, "chargeConsume", cx.level)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            ignore_shield_defence: value_at(cx.params, "ignoreShieldDefence", cx.level)
                == Some("true"),
        }],
        // `Stun`/`Sleep`/`Paralyze.java`: each sets its own `EffectFlag`
        // (STUNNED / SLEEP / PARALYZED) that CT_0 folds into "cannot act";
        // the Classic datapack wrote all three as `BlockActions` with the
        // abnormal type telling them apart, which is what the engine runs.
        "Stun" | "Sleep" | "Paralyze" => {
            vec![SkillEffect::BlockActions { conditional: false }]
        }
        // `Petrification.java`: PARALYZED | INVUL — the Classic Stone (367)
        // wrote it as `BlockActions` + HP/MP `DamageBlock`.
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
        // `Invincible.java`: the INVUL flag (no HP or MP damage).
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
        // `ImmobileBuff.java`: `setImmobilized(true)` while it lasts — the
        // engine's `BlockMove` (what Classic's Ultimate Defense carried).
        "ImmobileBuff" => vec![SkillEffect::BlockMove],
        // `CpHeal.java`: a flat `power` of CP, capped at max recoverable.
        "CpHeal" => vec![SkillEffect::Cp {
            amount: param("power").unwrap_or(0.0),
            percent: false,
        }],
        // `FocusEnergy.java`: one charge, up to `charge`.
        "FocusEnergy" => vec![SkillEffect::FocusMomentum {
            amount: 1,
            max_charges: cx.int_param("charge", 0),
        }],
        // `TriggerSkillByDamageReceived.java` — Classic's
        // `TriggerSkillByDamage` under its CT_0 name, same parameters (the
        // attacker level window is not modelled on either).
        "TriggerSkillByDamageReceived" => vec![SkillEffect::TriggerSkillByDamage {
            min_damage: param("minDamage").unwrap_or(1.0) as i32,
            chance: param("chance").unwrap_or(100.0) as i32,
            skill_id: param("skillId").unwrap_or(0.0) as i32,
            skill_level: param("skillLevel").unwrap_or(1.0) as i32,
            hp_percent: param("hpPercent").unwrap_or(100.0) as i32,
            attacker_playable_only: value_at(cx.params, "attackerType", cx.level)
                == Some("Playable"),
            on_attacker: value_at(cx.params, "targetType", cx.level) == Some("ENEMY"),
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
