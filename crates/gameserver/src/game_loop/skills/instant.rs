//! The instant (one-shot) skill effects — Java's `AbstractEffect.instant()`
//! implementations, one function per [`crate::model::skill::effects::SkillEffect`] variant.
//!
//! These were the fat arms of [`super::effects::apply_skill_effects`]'s match.
//! They are pure extractions: each body is its original arm verbatim, with the
//! loop's `continue` (skip to the next effect) rewritten as `return`, which is
//! equivalent because the match was the last statement in the effect loop.

use super::effects;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::is_chest;
use crate::game_loop::space::position;
use crate::game_loop::{helpers, npc};
use crate::model::components::skills::Buffs;
use crate::model::components::stats::{CombatStats, Vitals};
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::world::World;

use crate::network::server_packets::{SmParam, sm_ids};

/// The per-cast state the instant effects share, computed once by
/// `apply_skill_effects` before it walks the effect list.
#[derive(Clone, Copy)]
pub(super) struct CastCtx {
    pub caster_oid: i32,
    pub target_oid: i32,
    /// Magic crit for this cast — Java rolls once per `instant()`; skills carry
    /// a single instant effect, so one roll covers them all.
    pub mcrit: bool,
    /// Soulshot charged (physical/thrown skills).
    pub ss: bool,
    /// Spiritshot / blessed spiritshot charged (magic skills).
    pub sps: bool,
    pub bss: bool,
    /// The spiritshot damage multiplier those two flags resolve to: 1, 2 or 4.
    pub magic_shots_bonus: f64,
    /// Which of `Heal.instant`'s three caster arms the effector answers to —
    /// `isPlayer() && isMageClass()`, `isSummon()` or `isNpc()`.
    pub heal_caster: formulas::heal::HealCaster,
}

/// CT_0 `calcShldUse(skill)` + `Formulas.calcMagicDam` against world state —
/// what `MagicalDamage`, `HpDrain`, `DeathLink` and `MagicalDamageByAbnormal`
/// all run:
///
/// - a perfect shield block is a flat 1, a normal one adds sDef to mDef;
/// - mDef × the PvP defence stat (`PVP_MAGICAL_DEF`, or
///   `PVP_PHYS_SKILL_DEF` for a non-magic skill) when both sides are
///   playable;
/// - `91·√(mAtk·shots)/mDef·power`, the `MagicFailures` half/1 (player
///   casters only) or the ×4·`MAGIC_CRIT_DMG` crit, the random spread, the
///   PvP damage stat, the attribute bonus and `PVE_MAGICAL_DMG`.
///
/// `is_drain` only picks the wording of the failure messages (Java checks
/// `skill.hasEffectType(HP_DRAIN)`).
fn magic_damage(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    is_drain: bool,
) -> f64 {
    use crate::game_loop::combat;
    use crate::model::stats::Stat;
    let CastCtx {
        caster_oid,
        target_oid,
        mcrit,
        magic_shots_bonus,
        ..
    } = *ctx;
    let shield = combat::roll_shield(world, caster_oid, target_oid, skill.ignore_shield, false);
    if shield == formulas::physical::SHIELD_PERFECT {
        return 1.0;
    }
    let mut m_def = effects::target_m_def(world, target_oid);
    if shield == formulas::physical::SHIELD_SUCCEED {
        m_def += combat::shield_stats(world, target_oid).0;
    }
    let magic = skill.magic_type == 1;
    m_def *= combat::pvp_def(
        world,
        caster_oid,
        target_oid,
        if magic {
            Stat::PvpMagicalSkillDefence
        } else {
            Stat::PvpPhysicalSkillDefence
        },
    );
    let m_atk = effects::caster_m_atk(world, caster_oid);
    let failure = effects::roll_magic_failure(world, caster_oid, target_oid, skill, is_drain);
    let random_mul = effects::random_damage_multiplier_of(world, caster_oid);
    formulas::magic::calc_magic_dam(&formulas::magic::MagicDam {
        m_atk,
        m_def,
        power,
        shots_mul: magic_shots_bonus,
        failure,
        mcrit,
        mcrit_dmg: helpers::stat_value(world, caster_oid, Stat::MagicCriticalDamage, 1.0),
        random_mul,
        pvp_dmg: combat::pvp_dmg(
            world,
            caster_oid,
            target_oid,
            if magic {
                Stat::PvpMagicalSkillDamage
            } else {
                Stat::PvpPhysicalSkillDamage
            },
        ),
        attribute: effects::attribute_mod(world, caster_oid, target_oid, skill),
        pve_dmg: combat::pve_dmg(world, caster_oid, target_oid, Stat::PveMagicalSkillDamage),
    })
    // `(int) calcMagicDam(…)`.
    .trunc()
}

/// The `apply_skill_damage` tail all four [`magic_damage`] callers share: a
/// magic hit crediting the cast's single magic-crit roll and carrying the
/// skill's over-hit flag and id.
fn apply_magic_hit(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    damage: f64,
    caster_name: &str,
) {
    effects::apply_skill_damage(
        world,
        ctx.caster_oid,
        ctx.target_oid,
        effects::SkillHit {
            damage,
            crit: ctx.mcrit,
            is_magic: true,
            caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

pub(super) fn magical_attack(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let caster_name = effects::caster_display_name(world, ctx.caster_oid);
    let damage = magic_damage(world, ctx, skill, power, false);
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

/// Classic `MagicalAttackRange` — CT_0 has no such handler; its shield term
/// is `calcMagicDam`'s own, so it runs as a plain [`magical_attack`].
pub(super) fn magical_attack_range(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    _shield_def_percent: f64,
) {
    magical_attack(world, ctx, skill, power);
}

/// CT_0 `MagicalDamageMp`: `calcSuccess` (`isInvul` / `calcMagicAffected`),
/// then `calcShldUse(skill)` and `calcManaDam`, the drained MP capped at the
/// target's current MP.
pub(super) fn magical_attack_mp(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    critical: bool,
    _critical_limit: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        mcrit,
        magic_shots_bonus,
        ..
    } = *ctx;
    if crate::game_loop::abnormal::is_mp_blocked(world, target_oid) {
        return;
    }
    let m_atk = effects::caster_m_atk(world, caster_oid);
    let m_def = effects::target_m_def(world, target_oid);
    // `calcMagicAffected`: `defence` is the target's mDef only for an
    // active bad skill; the attack is `2·mAtk·generalTrait(…, false)`, and a
    // debuff on a `DEBUFF_IMMUNITY` target never lands.
    let defence = if skill.is_bad() { m_def } else { 0.0 };
    let trait_bonus =
        effects::calc_general_trait_bonus(world, caster_oid, target_oid, skill.trait_type, false);
    let gaussian = world.roll_gaussian();
    let immune =
        skill.is_debuff && crate::game_loop::abnormal::is_debuff_blocked(world, target_oid);
    if immune || !formulas::magic::calc_magic_affected(m_atk, defence, trait_bonus, gaussian) {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::YOUR_ATTACK_HAS_FAILED);
        let msg = format!(
            "{} resisted {}'s magic.",
            effects::creature_name(world, target_oid),
            effects::caster_display_name(world, caster_oid)
        );
        helpers::send_message_to_player(world, target_oid, &msg);
        return;
    }

    let shield = crate::game_loop::combat::roll_shield(
        world,
        caster_oid,
        target_oid,
        skill.ignore_shield,
        false,
    );
    let drain_crit = critical && mcrit;
    let target_max_mp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_mp as f64)
        .unwrap_or(0.0);
    let damage = if shield == formulas::physical::SHIELD_PERFECT {
        1.0
    } else {
        let m_def = m_def
            + if shield == formulas::physical::SHIELD_SUCCEED {
                crate::game_loop::combat::shield_stats(world, target_oid).0
            } else {
                0.0
            };
        // `calcManaDam`'s failure block: a player caster's drain is halved
        // (no second roll, no level gate) with a plain-text notice.
        let failed = world.cfg.character.magic_failures
            && !effects::roll_magic_success(world, caster_oid, target_oid, skill);
        let caster_is_player = world
            .objects
            .has_component::<crate::model::Player>(&caster_oid);
        if failed {
            let caster_name = effects::caster_display_name(world, caster_oid);
            let target_name = effects::creature_name(world, target_oid);
            if caster_is_player {
                helpers::send_message_to_player(
                    world,
                    caster_oid,
                    &format!(
                        "Damage is decreased because {target_name} resisted {caster_name}'s magic."
                    ),
                );
            }
            helpers::send_message_to_player(
                world,
                target_oid,
                &format!("{target_name} weakly resisted {caster_name}'s magic."),
            );
        }
        formulas::magic::calc_mana_dam(
            m_atk,
            m_def,
            target_max_mp,
            power,
            magic_shots_bonus,
            failed && caster_is_player,
            drain_crit,
            trait_bonus,
            crate::game_loop::combat::pve_dmg(
                world,
                caster_oid,
                target_oid,
                crate::model::stats::Stat::PveMagicalSkillDamage,
            ),
        )
    };

    // `mp = Math.min(effected.getCurrentMp(), damage)` — you cannot
    // drain more than is there, and the *reported* figure is the
    // clamped one.
    let drained = {
        let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let drained = v.cur_mp.min(damage.max(0.0));
        if damage > 0.0 {
            v.cur_mp -= drained;
        }
        drained
    };
    if drain_crit {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::MAGIC_CRITICAL_HIT);
    }
    helpers::send_sm_to_player(
        world,
        target_oid,
        sm_ids::S2_S_MP_HAS_BEEN_DRAINED_BY_S1,
        &[
            SmParam::Text(effects::caster_display_name(world, caster_oid)),
            SmParam::Int(drained as i32),
        ],
    );
    helpers::send_sm_to_player(
        world,
        caster_oid,
        sm_ids::YOUR_OPPONENT_S_MP_WAS_REDUCED_BY_S1,
        &[SmParam::Int(drained as i32)],
    );
    effects::broadcast_vitals(world, target_oid);
}

/// CT_0 `FatalBlow` / `Backstab` (`SoulBlow` rides the FatalBlow shape with
/// no crit roll):
///
/// - `calcSuccess`: Backstab refuses from the front (`!isInFrontOf`), then
///   `calcBlowSuccess` — `Rnd.get(100) < getValue(BLOW_RATE, blowChance ×
///   DEX bonus × side)`, side 1 front / 1.5 flank / 2 behind. (The
///   physical-skill evasion roll runs before, in `apply_skill_effects`.)
/// - `instant`: `calcShldUse(skill)` (perfect block → 1), then
///   `calcBlowDamage` / `calcBackstabDamage`, doubled on `calcCrit(skill)`;
///   always shown as a critical hit.
pub(super) fn blow(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    blow_chance: f64,
    critical_chance: Option<f64>,
    backstab: bool,
) {
    use crate::game_loop::combat;
    use crate::model::stats::Stat;
    let CastCtx {
        caster_oid,
        target_oid,
        ss,
        ..
    } = *ctx;
    let position = combat::position_of(world, caster_oid, target_oid);
    if backstab && position == crate::model::movement::Position::Front {
        return;
    }
    let landed = formulas::physical::calc_blow_success(
        blow_chance,
        effects::base_stat_bonus(world, caster_oid, crate::model::stats::BaseStat::Dex),
        position,
        (
            helpers::stat_mul(world, caster_oid, Stat::BlowRate),
            helpers::stat_add(world, caster_oid, Stat::BlowRate),
        ),
        world.roll(100),
    );
    if !landed {
        return;
    }
    let caster_name = effects::caster_display_name(world, caster_oid);
    let shield = combat::roll_shield(world, caster_oid, target_oid, skill.ignore_shield, false);
    let mut damage = if shield == formulas::physical::SHIELD_PERFECT {
        1.0
    } else {
        let p_atk = world
            .objects
            .get_component::<CombatStats>(&caster_oid)
            .map(|c| c.p_atk)
            .unwrap_or(0.0);
        // `calcBackstabDamage`'s PvP test is `target.isPlayer()`, not
        // `isPlayable()`.
        let pvp = if backstab {
            crate::game_loop::helpers::is_playable(world, caster_oid)
                && world
                    .objects
                    .has_component::<crate::model::Player>(&target_oid)
        } else {
            combat::is_pvp(world, caster_oid, target_oid)
        };
        let mut defence = effects::target_p_def(world, target_oid);
        if shield == formulas::physical::SHIELD_SUCCEED {
            defence += combat::shield_stats(world, target_oid).0;
        }
        let mut pvp_bonus = 1.0;
        if pvp {
            pvp_bonus = helpers::stat_value(world, caster_oid, Stat::PvpPhysicalSkillDamage, 1.0);
            defence *= helpers::stat_value(world, target_oid, Stat::PvpPhysicalSkillDefence, 1.0);
        }
        let random_mul = effects::random_damage_multiplier_of(world, caster_oid);
        formulas::physical::calc_blow_damage(&formulas::physical::BlowDam {
            p_atk,
            power,
            defence,
            ss,
            position,
            cd: combat::crit_damage(world, caster_oid, target_oid, position),
            pvp_bonus,
            weapon_trait: effects::calc_weapon_trait_bonus(world, caster_oid, target_oid),
            general_trait: effects::calc_general_trait_bonus(
                world,
                caster_oid,
                target_oid,
                skill.trait_type,
                false,
            ),
            attribute: effects::attribute_mod(world, caster_oid, target_oid, skill),
            random_mul,
            backstab,
        })
    };
    if let Some(cc) = critical_chance
        && combat::roll_crit(world, caster_oid, target_oid, Some(cc))
    {
        damage *= 2.0;
    }
    effects::apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        effects::SkillHit {
            damage,
            crit: true,
            caster_name: &caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

pub(super) fn lethal(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    full_lethal: f64,
    half_lethal: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // `skill.getMagicLevel() < effected.getLevel() - 6`: silently
    // refused against a target too far above the skill's level.
    let target_level = effects::creature_level(world, target_oid);
    if skill.magic_level < target_level - 6 {
        return;
    }
    // `isLethalable()` is false for four things in Java, and all four are
    // covered here: `Door` and `RaidBoss` and `GrandBoss` set it in their
    // constructors, and the `NonLethalableNpcs` script sets it on the siege
    // Headquarters. `is_raid()` matches the `GrandBoss` type name as well as
    // `RaidBoss`, so the grand bosses need no separate test.
    let is_raid = npc::is_raid_npc(world, target_oid);
    if is_raid
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || world
            .objects
            .has_component::<crate::model::components::combat::NotLethalable>(&target_oid)
    {
        return;
    }
    // `isHpBlocked()` (Celestial Shield, …): a landed `DamageBlock`
    // refuses this too, now that it's modeled.
    if crate::game_loop::abnormal::is_hp_blocked(world, target_oid) {
        return;
    }
    // Java rolls a resist first — `Rnd.get(100) < getValue(INSTANT_KILL_RESIST, 0)`
    // — and on a hit sends "has evaded"/"went astray" instead of executing.
    // **19 skills declare `InstantKillResist`, and every one is off-chronicle**:
    // the lowest id is 11395, the set is R-grade talismans, the eleven "Instant
    // Kill Attack Resistance" entries (14814-14823) and four Ertheia
    // accessories, and none is learnable or otherwise reachable here. So the
    // stat is a fixed 0, the roll can only lose, and it is not rolled at all —
    // which also keeps two `SystemMessage`s off a path that can never send them.
    // None of the four outcome messages below take parameters
    // (`"Lethal Strike!"`, `"Half-Kill!"`, …).
    //
    // Java's other two gates are narrowed the same way: `canGiveDamage()` is a
    // GM access-level permission, and the `DUELIST_FURY` exemption has exactly
    // one carrier (Duelist's Fury 10319), also post-Interlude.
    let caster_client = helpers::client_for_player(world, caster_oid);
    let is_player_target = world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
        .is_some();
    // CT_0 `Lethal.instant`: one roll in [0, 100) at 1/10000 resolution
    // against stacked thresholds — `full` for the lethal strike, `full +
    // half` (capped at 100) for the half-kill — both scaled by
    // `max(0, attributeBonus · generalTrait(…, false))`.
    let mult = (effects::attribute_mod(world, caster_oid, target_oid, skill)
        * effects::calc_general_trait_bonus(
            world,
            caster_oid,
            target_oid,
            skill.trait_type,
            false,
        ))
    .max(0.0);
    let full_chance = (full_lethal * mult).clamp(0.0, 100.0);
    let half_chance = (half_lethal * mult).clamp(0.0, 100.0);
    let roll = world.roll(1_000_000) as f64 / 10_000.0;
    // `isMonster() || isSummon()` — an NPC that is neither (a guard, a
    // townsfolk) loses nothing.
    let monster_or_summon = crate::game_loop::combat::is_npc_oid(target_oid)
        && (crate::game_loop::combat::is_attackable(world, target_oid)
            || world
                .objects
                .has_component::<crate::model::components::summons::ServitorOf>(&target_oid));
    if roll < full_chance {
        if is_player_target {
            if let Some(v) = world
                .objects
                .get_component_mut::<crate::model::components::stats::PlayerVitals>(&target_oid)
            {
                v.cur_cp = 1.0;
            }
            if let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid) {
                v.cur_hp = 1.0;
            }
            helpers::send_sm_bare_to_player(world, target_oid, sm_ids::LETHAL_STRIKE);
        } else if monster_or_summon
            && let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid)
        {
            v.cur_hp = 1.0;
        }
        effects::broadcast_vitals(world, target_oid);
        if let Some(client_id) = caster_client {
            helpers::send_sm_bare_to_client(
                world,
                client_id,
                sm_ids::YOUR_LETHAL_STRIKE_WAS_SUCCESSFUL,
            );
        }
    } else if roll < (full_chance + half_chance).clamp(0.0, 100.0) {
        if is_player_target {
            if let Some(v) = world
                .objects
                .get_component_mut::<crate::model::components::stats::PlayerVitals>(&target_oid)
            {
                v.cur_cp = 1.0;
            }
            helpers::send_message_to_player(world, target_oid, "Half-Kill!");
            helpers::send_message_to_player(
                world,
                target_oid,
                "Your CP was drained because you were hit with a Half-Kill skill.",
            );
        } else if monster_or_summon
            && let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid)
        {
            v.cur_hp *= 0.5;
        }
        effects::broadcast_vitals(world, target_oid);
        if let Some(client_id) = caster_client {
            helpers::send_message(world, client_id, "Half-Kill!");
        }
    }
    // "No matter if lethal succeeded or not, its reflected." — Java's own
    // comment. The counter sits *outside* the if/else chain, so a lethal that
    // rolled nothing still bounces off a Vengeance.
    //
    // This is Java's **second** counter roll for the same cast, not a
    // duplicate: `reduceCurrentHp` already ran one for the skill's damage
    // effect, and `Lethal.instant` adds another. Java has exactly those two
    // call sites, so every reachable lethal carrier on this dist — all of them
    // pair Lethal with FatalBlow/Backstab/PhysicalAttack — counters twice
    // there as well. Suppressing the second would be the deviation.
    crate::game_loop::skills::effects::damage::calc_counter_attack(
        world, caster_oid, target_oid, skill.id, false,
    );
}

pub(super) fn hp_drain(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    percentage: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let caster_name = effects::caster_display_name(world, caster_oid);
    let damage = magic_damage(world, ctx, skill, power, true);

    // `HpDrain.instant()`: the drained HP is what's actually removed
    // — CP absorbs first (player targets only; NPCs have no CP),
    // then it's clamped to the target's remaining HP. Java reads both
    // as truncated ints, pre-damage.
    let cur_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.cur_hp.floor())
        .unwrap_or(0.0);
    let cur_cp = world
        .objects
        .get_component::<crate::model::components::stats::PlayerVitals>(&target_oid)
        .map(|v| v.cur_cp.floor())
        .unwrap_or(0.0);
    let drain = if cur_cp > 0.0 {
        if damage < cur_cp {
            0.0
        } else {
            damage - cur_cp
        }
    } else if damage > cur_hp {
        cur_hp
    } else {
        damage
    };
    // Heal the caster by `percentage`% of the drain, overheal-clamped.
    let heal = (percentage / 100.0) * drain;
    if heal > 0.0 {
        helpers::absorb_into_hp(world, caster_oid, heal);
        if let Some(client_id) = helpers::client_for_player(world, caster_oid) {
            let cur = world
                .objects
                .get_component::<Vitals>(&caster_oid)
                .map(|v| v.cur_hp as i32)
                .unwrap_or(0);
            helpers::send_to_client(
                world,
                client_id,
                server_packets::status_update(
                    caster_oid,
                    &[(server_packets::status_update_type::CUR_HP, cur)],
                ),
            );
            crate::game_loop::party::notify_party_vitals(world, caster_oid);
        }
    }
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

pub(super) fn open_door(
    world: &mut World,
    ctx: &CastCtx,
    _skill: &Skill,
    chance: i32,
    is_item: bool,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let Some(door_id) = world
        .objects
        .get_component::<crate::model::door::Door>(&target_oid)
        .map(|d| d.door_id)
    else {
        return;
    };
    if crate::game_loop::helpers::instance_of(world, caster_oid)
        != crate::game_loop::helpers::instance_of(world, target_oid)
    {
        return;
    }
    let openable_by_skill = world
        .data
        .door_data
        .get(door_id)
        .is_some_and(|t| t.open_method == crate::data::door_data::DoorOpenMethod::BySkill);
    // Java also refuses when `door.getFort() != null`. This port
    // has no fort system, so that half cannot be evaluated — and
    // for the *skill* path it is vacuous on this dist anyway: none
    // of the 34 `BY_SKILL` doors is a fort door (they are Cruma,
    // Devil's Isle, the Water Garden, Rune ToH and the Four
    // Sepulchers). It is **not** vacuous for an item-cast unlock,
    // which skips the `BY_SKILL` gate entirely.
    // SKIP(off-chronicle): the fort half of Java's gate. Fort sieges are an
    // explicit scope-out for this build (docs/SCOPE.md), so "once forts
    // exist" is not a milestone that can arrive — and the argument above
    // already shows the skill path is vacuous here regardless: none of the 34
    // `BY_SKILL` doors belongs to a fort.
    if !openable_by_skill && !is_item {
        effects::send_sm(world, caster_oid, sm_ids::THIS_DOOR_CANNOT_BE_UNLOCKED);
        return;
    }
    let already_open = world.geo.doors.is_open(door_id);
    if world.roll(100) < chance && !already_open {
        crate::game_loop::npc::doors::open_door(world, target_oid);
    } else {
        effects::send_sm(
            world,
            caster_oid,
            sm_ids::YOU_HAVE_FAILED_TO_UNLOCK_THE_DOOR,
        );
    }
}

pub(super) fn open_chest(world: &mut World, ctx: &CastCtx) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let dead = helpers::is_dead(world, target_oid);
    if !is_chest(world, target_oid)
        || dead
        || crate::game_loop::helpers::instance_of(world, caster_oid)
            != crate::game_loop::helpers::instance_of(world, target_oid)
    {
        return;
    }
    let player_level = effects::creature_level(world, caster_oid);
    let chest_level = effects::creature_level(world, target_oid);
    let band = if player_level <= 77 { 6 } else { 5 };
    if (chest_level - player_level).abs() <= band {
        effects::broadcast_social_action(world, caster_oid, 3);
        if let Some(n) = world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&target_oid)
        {
            n.special_drop = true;
            n.must_reward_exp_sp = false;
        }
        let max_hp = world
            .objects
            .get_component::<Vitals>(&target_oid)
            .map(|v| v.max_hp as f64)
            .unwrap_or(0.0);
        crate::game_loop::combat::npc_receive_damage(world, target_oid, caster_oid, max_hp, false);
    } else {
        // Out of band the box is a mimic: Java gives it a single
        // point of hate and points its AI at the caster.
        effects::broadcast_social_action(world, caster_oid, 13);
        crate::game_loop::npc::minions::add_hate(world, target_oid, caster_oid, 1.0);
    }
}

pub(super) fn unsummon(world: &mut World, ctx: &CastCtx, skill: &Skill, chance: i32) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // `canStart`: the *effected* must be a summon. The port keys
    // ownership the other way (owner → `SummonRef`), so find the
    // owner by asking the target's own back-reference.
    let Some(owner) = crate::game_loop::servitor::owner_of(world, target_oid) else {
        // Not a servitor — Java's `canStart` refuses outright.
        return;
    };
    // `calcSuccess`: a negative chance always lands; otherwise the
    // magic-level gate `(effected.getLevel() - 9) <= magicLevel`
    // has to pass first.
    if chance >= 0 {
        let target_level = effects::creature_level(world, target_oid);
        if skill.magic_level > 0 && (target_level - 9) > skill.magic_level {
            return;
        }
        let rate = chance as f64
            * effects::attribute_mod(world, caster_oid, target_oid, skill)
            * effects::calc_general_trait_bonus(
                world,
                caster_oid,
                target_oid,
                skill.trait_type,
                false,
            );
        if rate < 100.0 && rate <= world.roll(100) as f64 {
            return;
        }
    }
    // Capture a pet's state first (Java `unSummon` → `storeMe`); no-op for a
    // servitor.
    crate::game_loop::servitor::sync_pet_row(world, owner);
    crate::game_loop::servitor::unsummon_servitor(world, owner);
}

pub(super) fn death_link(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx { caster_oid, .. } = *ctx;
    let Some(v) = world.objects.get_component::<Vitals>(&caster_oid).copied() else {
        return;
    };
    if v.dead {
        return;
    }
    let scaled = power * (-((v.cur_hp * 2.0) / v.max_hp as f64) + 2.0);
    let caster_name = effects::caster_display_name(world, caster_oid);
    let damage = magic_damage(world, ctx, skill, scaled, false);
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

pub(super) fn cp_heal_percent(world: &mut World, ctx: &CastCtx, power: f64) {
    let CastCtx { target_oid, .. } = *ctx;
    use crate::model::components::stats::PlayerVitals;
    if helpers::is_dead(world, target_oid)
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || crate::game_loop::abnormal::is_hp_blocked(world, target_oid)
    {
        return;
    }
    let Some(cp) = world
        .objects
        .get_component::<PlayerVitals>(&target_oid)
        .copied()
    else {
        // NPCs have no CP pool at all.
        return;
    };
    let max_cp = cp.max_cp as f64;
    let amount = if power == 100.0 {
        max_cp
    } else {
        max_cp * power / 100.0
    };
    let ceiling = effects::max_recoverable(
        world,
        target_oid,
        crate::model::stats::Stat::MaxRecoverableCp,
        max_cp,
    );
    let amount = amount.min((ceiling - cp.cur_cp).max(0.0));
    if amount > 0.0 {
        if let Some(v) = world.objects.get_component_mut::<PlayerVitals>(&target_oid) {
            v.cur_cp += amount;
        }
        effects::broadcast_vitals(world, target_oid);
    }
}

/// Heal an NPC: clamp against its own max, then refresh the HP bar for
/// everyone watching (Java `broadcastStatusUpdate`). Without the broadcast the
/// server-side heal is invisible — the bar never moves.
///
/// No system messages: there is nobody to send them to. A dead or already-gone
/// target is a no-op, which is why every caller returns straight after.
fn heal_npc(world: &mut World, target_oid: i32, amount: f64) {
    let hp = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        if vitals.dead {
            return;
        }
        vitals.cur_hp = (vitals.cur_hp + amount).min(vitals.max_hp as f64);
        (vitals.cur_hp as i32, vitals.max_hp)
    };
    let Some(region) = position::region_cell_of(world, target_oid) else {
        return;
    };
    broadcast::broadcast_near_region(
        world,
        region,
        &server_packets::status_update(
            target_oid,
            &[
                (server_packets::status_update_type::MAX_HP, hp.1),
                (server_packets::status_update_type::CUR_HP, hp.0),
            ],
        ),
    );
}

/// Java `Heal`'s message tail: tell the healed player how much landed and who
/// did it, refresh their HP bar, and push the new vitals to their party.
///
/// A self-heal reports the shorter `S1_HP_HAS_BEEN_RESTORED`. Offline targets
/// fall through silently.
fn notify_heal(world: &mut World, caster_oid: i32, target_oid: i32, healed: f64) {
    // A heal can lift the target back **out** of an HP-conditioned passive's
    // band (Final Frenzy / Final Fortress), which Java notices through
    // `ON_CREATURE_HP_CHANGE`. Both heal writes funnel through here.
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, target_oid);
    let caster_name = effects::caster_display_name(world, caster_oid);
    let Some(client_id) = helpers::client_for_player(world, target_oid) else {
        return;
    };
    if target_oid != caster_oid {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S2_HP_HAS_BEEN_RESTORED_BY_S1,
            &[
                SmParam::PlayerName(caster_name),
                SmParam::Int(healed as i32),
            ],
        );
    } else {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_HP_HAS_BEEN_RESTORED,
            &[SmParam::Int(healed as i32)],
        );
    }
    let cur_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.cur_hp as i32)
        .unwrap_or(0);
    helpers::send_to_client(
        world,
        client_id,
        server_packets::status_update(
            target_oid,
            &[(server_packets::status_update_type::CUR_HP, cur_hp)],
        ),
    );
    crate::game_loop::party::notify_party_vitals(world, target_oid);
}

pub(super) fn heal(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx {
        caster_oid,
        target_oid,
        sps,
        bss,
        heal_caster,
        ..
    } = *ctx;
    let m_atk = effects::caster_m_atk(world, caster_oid);
    let mut amount = formulas::heal::calc_heal(
        power,
        m_atk,
        sps,
        bss,
        skill.mp_consume,
        heal_caster,
        skill.magic_type == 2,
    );
    // CT_0 `Heal`: `amount = effected.getStat().getValue(HEAL_EFFECT, amount)`
    // — the *recipient's* stat, and only for a non-static skill.
    if skill.magic_type != 2 {
        amount = helpers::stat_value(
            world,
            target_oid,
            crate::model::stats::Stat::HealEffect,
            amount,
        );
    }
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        heal_npc(world, target_oid, amount);
        return;
    }
    // `Heal.java`: `min(amount, max(0, getMaxRecoverableHp() -
    // getCurrentHp()))` — the ceiling is the *recoverable* cap, not
    // the pool, which is what Noblesse Harmony/Symphony lower.
    let ceiling = {
        let base = world
            .objects
            .get_component::<Vitals>(&target_oid)
            .map(|v| v.max_hp as f64)
            .unwrap_or(0.0);
        effects::max_recoverable(
            world,
            target_oid,
            crate::model::stats::Stat::MaxRecoverableHp,
            base,
        )
    };
    let healed = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let amount = amount.min((ceiling - vitals.cur_hp).max(0.0));
        vitals.cur_hp += amount;
        amount
    };
    notify_heal(world, caster_oid, target_oid, healed);
}

pub(super) fn heal_percent(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let Some(max_hp) = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_hp as f64)
    else {
        return;
    };
    // Java `full = power == 100.0`, else `maxHp * power / 100`. No
    // `HealEffect`/`HealEffectAdd` recipient scaling (unlike `Heal`).
    let amount = if power == 100.0 {
        max_hp
    } else {
        max_hp * power / 100.0
    };
    if amount < 0.0 {
        // A negative-power instance (none learnable today) is
        // damage, not healing — Java's `reduceCurrentHp` +
        // `sendDamageMessage`, reusing the shared damage path.
        let caster_name = effects::caster_display_name(world, caster_oid);
        effects::apply_skill_damage(
            world,
            caster_oid,
            target_oid,
            effects::SkillHit {
                damage: -amount,
                is_magic: skill.magic_type == 1,
                caster_name: &caster_name,
                skill_id: skill.id,
                ..Default::default()
            },
        );
        return;
    }
    // `isHpBlocked()`: a landed `DamageBlock` refuses a positive
    // heal too (the damage branch above already gets this for
    // free through `apply_skill_damage`).
    if crate::game_loop::abnormal::is_hp_blocked(world, target_oid) {
        return;
    }
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        heal_npc(world, target_oid, amount);
        return;
    }
    let healed = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let amount = amount.min((vitals.max_hp as f64 - vitals.cur_hp).max(0.0));
        vitals.cur_hp += amount;
        amount
    };
    notify_heal(world, caster_oid, target_oid, healed);
}

/// CT_0 `EnergyDamage.instant` — a player-only charge skill. The charges
/// are spent here (`min(chargeConsume, charges)`), and the boost counts the
/// charges held **before** the spend: `((charges + consumed) − 1)·0.2 + 1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn energy_attack(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    critical_chance: f64,
    _p_def_mod: f64,
    charge_consume: i32,
    ignore_shield_defence: bool,
) {
    use crate::game_loop::combat;
    use crate::model::stats::Stat;
    let CastCtx {
        caster_oid,
        target_oid,
        ss,
        ..
    } = *ctx;
    let Some(before) = world
        .objects
        .get_component::<crate::model::Player>(&caster_oid)
        .map(|p| p.charges)
    else {
        return;
    };
    let charge = charge_consume.min(before);
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&caster_oid)
    {
        p.charges -= charge;
    }
    if let Some(client_id) = helpers::client_for_player(world, caster_oid) {
        crate::game_loop::helpers::send_etc_status_update(world, client_id, caster_oid);
    }
    let caster_name = effects::caster_display_name(world, caster_oid);
    let shield = if ignore_shield_defence {
        formulas::physical::SHIELD_NONE
    } else {
        combat::roll_shield(world, caster_oid, target_oid, false, false)
    };
    let mut crit = false;
    let damage = if shield == formulas::physical::SHIELD_PERFECT {
        1.0
    } else {
        let p_atk = world
            .objects
            .get_component::<CombatStats>(&caster_oid)
            .map(|c| c.p_atk)
            .unwrap_or(0.0);
        let mut defence = effects::target_p_def(world, target_oid);
        if shield == formulas::physical::SHIELD_SUCCEED {
            defence += combat::shield_stats(world, target_oid).0;
        }
        let target_is_player = world
            .objects
            .has_component::<crate::model::Player>(&target_oid);
        if target_is_player {
            defence *= helpers::stat_value(world, target_oid, Stat::PvpPhysicalSkillDefence, 1.0);
        }
        let damage_multiplier = effects::calc_weapon_trait_bonus(world, caster_oid, target_oid)
            * effects::attribute_mod(world, caster_oid, target_oid, skill)
            * effects::calc_general_trait_bonus(
                world,
                caster_oid,
                target_oid,
                skill.trait_type,
                true,
            );
        let player_target = target_is_player.then(|| {
            (
                helpers::stat_value(world, caster_oid, Stat::PvpPhysicalSkillDamage, 1.0),
                (
                    helpers::stat_mul(world, caster_oid, Stat::PhysicalSkillPower),
                    helpers::stat_add(world, caster_oid, Stat::PhysicalSkillPower),
                ),
            )
        });
        // `STR bonus · criticalChance > Rnd.nextDouble() · 100`.
        crit = effects::caster_str_bonus(world, caster_oid) * critical_chance
            > world.roll(1_000_000) as f64 / 10_000.0;
        formulas::physical::calc_energy_dam(&formulas::physical::EnergyDam {
            p_atk,
            power,
            defence,
            ss,
            charges_boost: ((before - 1) as f64 * 0.2) + 1.0,
            bow: combat::ranged::equipped_weapon_type(world, caster_oid)
                == Some(crate::data::item_data::kinds::WeaponType::Bow),
            damage_multiplier,
            player_target,
            crit,
        })
    };
    effects::apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        effects::SkillHit {
            damage,
            crit,
            caster_name: &caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

pub(super) fn hp(world: &mut World, ctx: &CastCtx, amount: f64, percent: bool) {
    let CastCtx { target_oid, .. } = *ctx;
    let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
        return;
    };
    let is_raid = npc::is_raid_npc(world, target_oid);
    if v.dead
        || is_raid
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || crate::game_loop::abnormal::is_hp_blocked(world, target_oid)
    {
        return;
    }
    let basic = if percent {
        v.max_hp as f64 * amount / 100.0
    } else {
        amount
    };
    let ceiling = effects::max_recoverable(
        world,
        target_oid,
        crate::model::stats::Stat::MaxRecoverableHp,
        v.max_hp as f64,
    );
    let gain = basic.min((ceiling - v.cur_hp).max(0.0));
    if gain > 0.0 {
        helpers::absorb_into_hp(world, target_oid, gain);
        effects::broadcast_vitals(world, target_oid);
    }
}

/// The `(skill_id, skill_level)` of every buff currently up on a target.
///
/// Snapshotted into a Vec because both dispel paths re-enter `world.data` to
/// decide what to strip, which they cannot do while the `Buffs` borrow is live.
fn buffs_on(world: &World, target_oid: i32) -> Vec<(i32, i32)> {
    crate::game_loop::skills::effects::buffs_snapshot(world, target_oid, |b| {
        Some((b.skill_id, b.skill_level))
    })
}

pub(super) fn dispel_by_slot(
    world: &mut World,
    ctx: &CastCtx,
    _skill: &Skill,
    dispel: &[(String, i32)],
) {
    let CastCtx { target_oid, .. } = *ctx;
    // Java `DispelBySlot.instant`: stop each active effect whose
    // originating skill's `<abnormalType>` is in the dispel set and
    // whose `abnormalLevel` is at or below the listed level (a
    // negative level dispels every level). We look each active buff's
    // source skill back up in `skill_data` for its type/level, then
    // route removals through `handle_buff_expire` — which drops the
    // buff, reverts its stats, and rebroadcasts the abnormal icons
    // for both player and NPC targets; the DoT tick chain (e.g.
    // Poison) self-terminates once its buff is gone. Buff snapshot is
    // collected first to avoid overlapping borrows of `world`.
    let candidates = buffs_on(world, target_oid);
    let to_dispel: Vec<i32> = candidates
        .into_iter()
        .filter(|&(sid, slvl)| {
            world.data.skill_data.get(sid, slvl).is_some_and(|bs| {
                dispel.iter().any(|(ty, lvl)| {
                    bs.abnormal_type == *ty && (*lvl < 0 || *lvl >= bs.abnormal_level)
                })
            })
        })
        .map(|(sid, _)| sid)
        .collect();
    for skill_id in to_dispel {
        effects::handle_buff_expire(world, target_oid, skill_id);
    }
    // Java `DispelBySlot.instant` also dispels a *non-buff*
    // transformation ("Dispel transformations (buff and by GM)"):
    // a TRANSFORM entry matching the current transform id (or the
    // catch-all negative level, e.g. Dismount 839's `TRANSFORM,-1`)
    // calls `stopTransformation(true)`. That's the only revert path
    // for `//transform`/`//ride_bike`, which set the transform
    // directly with no backing buff. Buff-backed transforms are
    // already reverted by the `handle_buff_expire` sweep above, so
    // only act if still transformed. (Java guards the whole method
    // with `hasAbnormalType(...)`, which would make this branch
    // unreachable for GM transforms — an upstream quirk we don't
    // reproduce; the dist skill data's intent is that Dismount
    // always ends the ride.)
    let transform_id = world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
        .map_or(0, |p| p.transform_id);
    if transform_id != 0
        && dispel
            .iter()
            .any(|(ty, lvl)| ty == "TRANSFORM" && (*lvl < 0 || *lvl == transform_id))
    {
        crate::game_loop::admin::transforms::remove_transform(world, target_oid);
    }
}

pub(super) fn dispel_by_slot_probability(
    world: &mut World,
    ctx: &CastCtx,
    _skill: &Skill,
    dispel: &[String],
    rate: i32,
) {
    let CastCtx { target_oid, .. } = *ctx;
    // Java `DispelBySlotProbability.instant`: the same cleanse as
    // `DispelBySlot`, except the `rate`% roll is evaluated **per
    // buff** inside the predicate — so a 40% Mass Warrior Bane
    // strips roughly two of five matching buffs rather than all or
    // nothing. The spec carries no per-type level, so every level
    // of a listed abnormal type is a candidate.
    //
    // Java also skips `isIrreplacableBuff()` effects. Not modelled
    // and not a gap: the tag appears only in the 22800+/23200+/
    // 27800+ skill files, all off-chronicle for Interlude.
    //
    // Note this path deliberately does *not* consult the target's
    // `ResistDispelBuff`: Java reads that stat only in
    // `Formulas.calcCancelSuccess`, which `dispel_by_category` runs for the
    // `DispelByCategory` family — never in the Bane handler.
    let candidates = buffs_on(world, target_oid);
    let mut to_dispel: Vec<i32> = Vec::new();
    for (sid, slvl) in candidates {
        let matches = world
            .data
            .skill_data
            .get(sid, slvl)
            .is_some_and(|bs| dispel.contains(&bs.abnormal_type));
        // Roll per candidate, and only for candidates that match —
        // keeping the roll count (and so the RNG stream) tied to the
        // buffs actually at risk, as in Java's predicate.
        if matches && world.roll(100) < rate {
            to_dispel.push(sid);
        }
    }
    for skill_id in to_dispel {
        effects::handle_buff_expire(world, target_oid, skill_id);
    }
}

pub(super) fn target_cancel(world: &mut World, ctx: &CastCtx, skill: &Skill, chance: i32) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // `calcSuccess`: an invincible target is never shaken off its
    // mark. Java names the three abnormal types directly rather
    // than going through an effect flag, so this reads the live
    // buffs' `abnormalType` the same way.
    const INVINCIBLE: [&str; 3] = [
        "ABNORMAL_INVINCIBILITY",
        "INVINCIBILITY_SPECIAL",
        "INVINCIBILITY",
    ];
    if world
        .objects
        .get_component::<Buffs>(&target_oid)
        .is_some_and(|b| {
            b.0.iter()
                .any(|x| INVINCIBLE.contains(&x.abnormal_type.as_str()))
        })
    {
        return;
    }
    // Java gates this on `Formulas.calcProbability`, not on the raw
    // percentage — so the victim's **level** counts, and Shield
    // Bash slides off a target well above the skill's magic level.
    if !effects::confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    // `setTarget(null)` — the Player override broadcasts
    // `TargetUnselected` with includeSelf, which is what clears the
    // client's selection ring.
    if let Some(client_id) = helpers::client_for_player(world, target_oid) {
        crate::game_loop::combat::target::set_target(world, client_id, target_oid, None);
    } else {
        // NPC: no client to notify.
        crate::game_loop::combat::target::set_ref(world, target_oid, None);
    }
    // `abortAttack()` / `abortCast()`.
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&target_oid);
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&target_oid)
    {
        crate::game_loop::skills::cast::stop_casting(world, target_oid);
    }
}
