//! NPC skill casting — the "Cast skills" block of `AttackableAI.thinkAttack`
//! plus an NPC-side `SkillCaster.startCasting`.
//!
//! Until this slice a monster could only swing: 4831 of this dist's NPCs carry
//! at least one castable skill and none of them ever used it. The AI walks the
//! [`AiSkillScope`] buckets built at load
//! ([`crate::data::npc_ai_skills`]) in Java's priority order — heal, buff,
//! immobilize a fleeing target, mute a casting one, then short/long range, then
//! anything — casting the first skill that passes its conditions.
//!
//! What once sat here as narrowings has closed: `skillTargetReconsider`
//! re-picks heal/buff targets across the caster's faction
//! ([`skill_target_reconsider`], with one argued deviation at its doc), the
//! `ARCHER` kite and raid target-chaos live in `npc_ai`, and the `SUICIDE`
//! bucket is wired (`isSuicideAttack` parses; bombers detonate below 30 %
//! HP). Still inert by data, not by gap: `RES` — a Resurrection effect *is*
//! ported, but no NPC on this dist carries a resurrect skill in its
//! `<skillList>`.

use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::zones::in_zone;
use crate::game_loop::{helpers, npc, skills};

use commons::util::rnd;

use crate::data::npc_ai_skills::AiSkillScope;
use crate::data::npc_data::AiType;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::net::broadcast;
use crate::game_loop::{abnormal, combat};
use crate::geo::distance::{distance_2d, distance_2d_xy, distance_3d, position_of};
use crate::model::components::combat::Casting;
use crate::model::components::space::{MeteorPlaces, Position};
use crate::model::components::stats::Vitals;
use crate::model::npc::AggroList;
use crate::model::skill::Skill;
use crate::model::skill::target::AffectScope;
use crate::network::server_packets;
use crate::world::World;

use crate::game_loop::skills::affect::choose_meteor_places;
use crate::game_loop::skills::cast::set_skill_reuse;
use crate::game_loop::space::position;

/// Java's literal cut between the SHORT_RANGE and LONG_RANGE buckets.
const SHORT_RANGE: f64 = 150.0;

/// The cast block of `thinkAttack`. Returns `true` if a cast started, in which
/// case the caller skips the move/swing tail for this think.
pub(crate) fn try_cast(world: &mut World, npc_oid: i32, target_oid: i32) -> bool {
    // Already casting — one cast at a time.
    if world.objects.has_component::<Casting>(&npc_oid) {
        return false;
    }

    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return false;
    };
    let Some(template) = world.data.npc_data.get(npc_id) else {
        return false;
    };
    let (ai_type, min_chance, max_chance) = (
        template.ai_type,
        template.min_skill_chance,
        template.max_skill_chance,
    );

    let Some(mut ai_skills) = world.data.npc_ai_skills.get(npc_id).cloned() else {
        return false;
    };
    ai_skills.remove(&super::ai::spells::scripted_skills(world, npc_oid));

    // The SUICIDE block runs *before* the moving/mage gate (Java places it
    // right after `isCoreAIDisabled`, with its own `hasSkillChance()` roll):
    // below 30 % HP a bomber detonates on whoever it is fighting.
    if !ai_skills.get(AiSkillScope::Suicide).is_empty()
        && (hp_percent(world, npc_oid) as i32) < 30
        && has_skill_chance(min_chance, max_chance)
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Suicide, npc_oid)
        && check_skill_target(world, npc_oid, target_oid, &skill)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // `(!npc.isMoving() && npc.hasSkillChance()) || (npc.getAiType() == AIType.MAGE)`
    // — a mage casts on every think, regardless of movement or the roll. 402
    // NPCs on this dist are MAGE.
    let moving = world
        .objects
        .has_component::<crate::model::components::space::Movement>(&npc_oid);
    let mage = ai_type == AiType::Mage;
    if !mage && (moving || !has_skill_chance(min_chance, max_chance)) {
        return false;
    }

    // --- Java's priority ladder, in order. ---

    // 1. Heal — the most important skill, and Java reconsiders the target for
    //    it: the pack's healer looks for whoever is worst off, not just itself.
    //    The chance scales off *that* target's HP so it's certain below 33 %:
    //    `(100 - hpPercent) * 1.5`.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Heal, npc_oid)
        && let Some(heal_target) = skill_target_reconsider(world, npc_oid, &skill, false)
    {
        let hp_pct = hp_percent(world, heal_target);
        let heal_chance = (100.0 - hp_pct) * 1.5;
        if rnd::chance(heal_chance) && cast_at(world, npc_oid, heal_target, &skill) {
            return true;
        }
    }

    // 2. Buff — same reconsider, so a support mob buffs its pack rather than
    //    only itself. Java passes `insideCastRange = true` here.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Buff, npc_oid)
        && let Some(buff_target) = skill_target_reconsider(world, npc_oid, &skill, true)
        && cast_at(world, npc_oid, buff_target, &skill)
    {
        return true;
    }

    // 3. Immobilize a target that's running (kiting or fleeing).
    let target_moving = world
        .objects
        .has_component::<crate::model::components::space::Movement>(&target_oid);
    if target_moving
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Immobilize, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // 4. Mute a target that's mid-cast (Java's COT bucket).
    if world.objects.has_component::<Casting>(&target_oid)
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Cot, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // 5/6. Range-matched attack skills.
    let dist = distance_2d(world, npc_oid, target_oid).unwrap_or(f64::MAX);
    if dist <= SHORT_RANGE
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::ShortRange, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::LongRange, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // 7. Anything at all.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::General, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    false
}

/// CT_0 `AttackableAI.thinkActive`: an idle monster now and then renews a buff
/// on itself or on a friend. Returns whether it casts.
pub(super) fn renew_idle_buff(world: &mut World, npc_oid: i32) -> bool {
    let is_casting = world.objects.has_component::<Casting>(&npc_oid);
    let Some(ai_skills) = npc::npc_id_of(world, npc_oid)
        .filter(|_| !is_casting)
        .and_then(|npc_id| world.data.npc_ai_skills.get(npc_id))
        .cloned()
    else {
        return false;
    };
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Buff, npc_oid)
        && let Some(target) = skill_target_reconsider(world, npc_oid, &skill, true)
    {
        return cast_at(world, npc_oid, target, &skill);
    }
    false
}

/// One rung of the ladder: Java's `checkSkillTarget(skill, selected)` gate
/// followed by `npc.doCast(skill)`.
///
/// The two steps do **not** aim at the same object, and that is the whole point
/// of this helper. The AI checks the skill against the creature it is *thinking
/// about* — the most hated player, or the faction-mate `skillTargetReconsider`
/// picked — but `doCast` goes through `SkillCaster.castSkill`, which re-runs
/// `Skill.getTarget` and casts at whatever the **target-type handler** returns.
/// For a `SELF` skill that is the caster itself, no matter who the AI was
/// looking at.
///
/// Collapsing the two was a live parity bug: Catherok (21035) carries Stun
/// (4072), which is `targetType=SELF` / `affectScope=POINT_BLANK` /
/// `affectRange=150` — a self-centred shockwave. Casting it *at the player*
/// made the player the primary affected target, so the stun landed at any
/// distance; retail (and Java) sweep 150 units around the mob and hit nobody
/// when the player is out of that ring. 1332 of this dist's NPC skill entries
/// are `SELF`+`POINT_BLANK`, so this was every point-blank mob skill in the
/// game, not one monster.
pub(super) fn cast_at(world: &mut World, npc_oid: i32, selected_oid: i32, skill: &Skill) -> bool {
    if !check_skill_target(world, npc_oid, selected_oid, skill) {
        return false;
    }
    let Some(cast_target) = resolve_npc_cast_target(world, npc_oid, selected_oid, skill) else {
        return false;
    };
    start_cast(world, npc_oid, cast_target, skill);
    true
}

/// `Summon.useMagic` — a summon's owner-ordered cast: `skill.checkCondition(
/// this, target)`, then the cast.
///
/// Java evaluates a skill's `<conditions>` in exactly two places,
/// `Player.useMagic` and here. A monster's AI cast (`AttackableAI` →
/// `doCast`) and a script's `doCast` never do, so those keep going through
/// [`cast_checked`] unconditioned. What this gates is the siege machines — the
/// Siege Golem's hammer and the cannons fire only inside a running siege
/// (`OpSiegeHammer`, `CanUseSwoopCannon`) — and a pet's rush, which wants its
/// minimum run-up (`OpCheckCastRange`).
///
/// Returns whether the cast started; a refusal is silent beyond Java's bare
/// `ActionFailed`, which a summon has no client to receive.
pub(crate) fn cast_ordered_by_owner(
    world: &mut World,
    summon_oid: i32,
    target_oid: i32,
    skill: &Skill,
    is_ctrl_pressed: bool,
) -> bool {
    if crate::game_loop::skills::conditions::check_cast(world, summon_oid, skill, target_oid)
        .is_err()
        || !check_use_conditions(world, summon_oid, skill)
    {
        return false;
    }
    start_ordered_cast(world, summon_oid, target_oid, skill, is_ctrl_pressed);
    true
}

/// `Npc.hasSkillChance()` — `Rnd.get(100) < Rnd.get(min, max)`.
fn has_skill_chance(min: i32, max: i32) -> bool {
    let ceiling = rnd::get_range(min, max);
    rnd::chance(ceiling as f64)
}

/// Pick a random skill from a bucket (Java `Rnd.get(list.size())`) and resolve
/// it, dropping any that fail `SkillCaster.checkUseConditions` (dead, already
/// casting, on reuse, not enough MP).
fn pick(
    world: &World,
    ai_skills: &crate::data::npc_ai_skills::NpcAiSkills,
    scope: AiSkillScope,
    npc_oid: i32,
) -> Option<Skill> {
    let bucket = ai_skills.get(scope);
    if bucket.is_empty() {
        return None;
    }
    let (id, level) = bucket[rnd::get(bucket.len() as i32) as usize];
    let skill = world.data.skill_data.get(id, level)?;
    check_use_conditions(world, npc_oid, skill).then(|| skill.clone())
}

/// `npc.setTarget(target); npc.doCast(skill)` for a skill the caller already
/// holds — the use-condition gate (MP, mutes, cooldown) plus the cast it must
/// always precede, said once.
///
/// Exporting the gate on its own is what let thirteen call sites each re-spell
/// this; the pairing is the invariant, so this is the only way out. The
/// owner-ordered [`ServitorSkillUse`] path comes through here too, so a
/// commanded skill obeys the same rules as an AI-chosen one.
///
/// Returns whether the cast started. Java's `doCast` runs its own checks and
/// quietly does nothing on failure, so a caller that ignores the result matches
/// it.
///
/// [`ServitorSkillUse`]: servitor::use_servitor_skill
pub(crate) fn cast_checked(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> bool {
    if !check_use_conditions(world, npc_oid, skill) {
        return false;
    }
    start_cast(world, npc_oid, target_oid, skill);
    true
}

/// [`cast_checked`] with the datapack lookup in front — the shape almost every
/// script and boss AI wants, since they name a skill by id rather than carrying
/// one.
///
/// `false` when the id is absent from this dist as well as when the conditions
/// refuse; the two are indistinguishable to Java's scripts, which call
/// `SkillData.getSkill(...)` straight into `doCast`.
pub(crate) fn cast_skill(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill_id: i32,
    level: i32,
) -> bool {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return false;
    };
    cast_checked(world, npc_oid, target_oid, &skill)
}

/// `Creature.doCast`: unlike [`cast_skill`], this refuses while the NPC is
/// casting, and when the skill finds no target or the target is out of range.
pub(crate) fn do_cast(
    world: &mut World,
    npc_oid: i32,
    selected: Option<i32>,
    skill_id: i32,
    level: i32,
) {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&npc_oid)
    {
        return;
    }
    let target = resolve_npc_cast_target(world, npc_oid, selected.unwrap_or(0), &skill)
        .filter(|&oid| position_of(world, oid).is_some());
    let Some(target) = target else {
        return;
    };
    let reach = skill.cast_range as f64
        + collision_radius(world, npc_oid)
        + collision_radius(world, target);
    let in_range = distance_2d(world, npc_oid, target).is_some_and(|d| d <= reach);
    if skill.cast_range > 0 && !in_range {
        return;
    }
    cast_checked(world, npc_oid, target, &skill);
}

/// [`do_cast`] for a boss that may be chasing its target: it stops first, since
/// an NPC cannot cast while it moves.
pub(crate) fn stop_and_cast(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill_id: i32,
    level: i32,
) {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    let is_in_range = skill.cast_range <= 0
        || distance_2d(world, npc_oid, target_oid).is_some_and(|d| d <= skill.cast_range as f64);
    if !is_in_range || !check_use_conditions(world, npc_oid, &skill) {
        return;
    }
    super::ai::stop_npc(world, npc_oid);
    do_cast(world, npc_oid, Some(target_oid), skill_id, level);
}

/// Test hook.
#[cfg(test)]
pub(crate) fn check_use_conditions_for_test(world: &World, npc_oid: i32, skill: &Skill) -> bool {
    check_use_conditions(world, npc_oid, skill)
}

/// `SkillCaster.checkUseConditions`, narrowed to what an NPC can trip: MP and
/// the reuse timer. (No shield/weapon conditions — those are item-gated player
/// checks — and no `isSkillDisabled` silence handling beyond the abnormal
/// flags below.)
pub(super) fn check_use_conditions(world: &World, npc_oid: i32, skill: &Skill) -> bool {
    let Some(vitals) = world.objects.get_component::<Vitals>(&npc_oid) else {
        return false;
    };
    if vitals.dead || vitals.cur_mp < skill.mp_consume as f64 {
        return false;
    }
    // A muted NPC can't cast — the same abnormal gate players go through.
    if skill.magic_type == 1 {
        if abnormal::is_muted(world, npc_oid) {
            return false;
        }
    } else if abnormal::is_physical_muted(world, npc_oid) {
        return false;
    }
    if abnormal::is_blocked_from_actions(world, npc_oid) {
        return false;
    }
    // `skill.isFlyType() && caster.isMovementDisabled()` — a rooted NPC, or
    // one whose template cannot move at all, does not rush.
    if skill.fly.is_some() && super::ai::tactics::movement_disabled(world, npc_oid) {
        return false;
    }
    if let Some(reuses) = world
        .objects
        .get_component::<crate::model::components::skills::Reuses>(&npc_oid)
        && let Some(r) = reuses.0.get(&skill.reuse_key())
        && r.until_tick > world.tick
    {
        return false;
    }
    true
}

/// `AttackableAI.checkSkillTarget` — the target-side conditions.
fn check_skill_target(world: &World, npc_oid: i32, target_oid: i32, skill: &Skill) -> bool {
    let Some(vitals) = world.objects.get_component::<Vitals>(&target_oid) else {
        return false;
    };
    if vitals.dead {
        return false;
    }

    // Java's *first* line: `if (skill.getTarget(npc, target, false,
    // npc.isMovementDisabled(), false) == null) return false`. Routing through
    // the target-type handlers is what puts an NPC's casts under the same
    // geodata rules as a player's — every non-self handler ends in
    // `GeoEngine.canSeeTarget`, so a mob can no more nuke through a wall than
    // you can. It also refuses the target types that simply don't resolve for
    // an NPC (GROUND), and the friend/foe mismatches.
    if resolve_npc_cast_target(world, npc_oid, target_oid, skill).is_none() {
        return false;
    }

    // Cast range — `AttackableAI.checkSkillTarget`'s
    // `Util.checkIfInRange(skill.getCastRange(), npc, target, true)`. Collision
    // radii included, and the `true` is `includeZAxis`: unlike the player's
    // `SkillCaster.castSkill` gate (2D), a mob measures in **3D**, so it won't
    // start a spell at something far above or below it on a cliff or a tower.
    if skill.cast_range > 0 {
        let reach = skill.cast_range as f64
            + collision_radius(world, npc_oid)
            + collision_radius(world, target_oid);
        if distance_3d(world, npc_oid, target_oid).is_none_or(|d| d > reach) {
            return false;
        }
    }

    if skill.is_continuous {
        // Don't re-apply an abnormal the target already has at >= this level.
        if has_abnormal_at_least(
            world,
            target_oid,
            &skill.abnormal_type,
            skill.abnormal_level,
        ) {
            return false;
        }
        // Java: "there are cases where bad skills (negative effect points) are
        // actually buffs and NPCs cast them on players, but they shouldn't."
        // The test is `target.isAutoAttackable(caster)` — refuse a *good*
        // continuous skill on an **enemy**. This read `target_oid != npc_oid`
        // while heal/buff were self-only (slice 1), which silently blocked
        // buffing a faction-mate once reconsider landed.
        if !(skill.is_debuff || skill.is_bad()) && is_auto_attackable_by_npc(world, target_oid) {
            return false;
        }
    }

    // A heal on an undamaged target is wasted.
    let heals = skill
        .effects
        .iter()
        .any(|e| matches!(e, crate::model::skill::effects::SkillEffect::Heal { .. }));
    !(heals && vitals.cur_hp >= vitals.max_hp as f64)
}

/// `Skill.getTarget(npc, selected, forceUse = false, dontMove =
/// npc.isMovementDisabled(), sendMessage = false)` — the
/// `handlers/targethandlers/*.java` scripts from an NPC caster's side.
///
/// The player path lives in [`skills::cast::resolve_cast_target`] and takes a
/// `&Player`; NPC casts never reached it, so until now an NPC cast simply used
/// whatever creature the AI was thinking about. That skipped the handlers'
/// closing `GeoEngine.canSeeTarget` — the "mobs follow the same geodata rules
/// as players" half of this — and the `SELF` remap that decides where a
/// point-blank AoE is actually centred.
///
/// `sendMessage` is false for every AI cast, so no arm has a message to send.
///
/// [`skills::cast::resolve_cast_target`]: cast::resolve_cast_target
pub(crate) fn resolve_npc_cast_target(
    world: &World,
    npc_oid: i32,
    selected_oid: i32,
    skill: &Skill,
) -> Option<i32> {
    use crate::game_loop::combat::target;
    use crate::game_loop::{abnormal, servitor};
    use crate::model::skill::target::TargetType;

    // Java passes `getActiveChar().isMovementDisabled()` as `dontMove`, which
    // turns the TARGET/ENEMY handlers' "walk into cast range" into a refusal —
    // a rooted mob can't close, so an out-of-range skill is dropped instead of
    // being cast from where it stands.
    let dont_move = abnormal::is_movement_disabled(world, npc_oid);

    let resolved = match skill.target_type {
        // `None.java`: the caster outright, with no peace-zone gate.
        TargetType::None_ => return Some(npc_oid),
        // `MyParty.java`: a party mate of the caster, else the caster — and an
        // NPC has no party.
        TargetType::MyParty => return Some(npc_oid),
        // `Self.java`: the caster; a *bad* self skill is refused in a peace
        // zone. This is the arm that fixes point-blank mob AoEs — the cast
        // lands on the mob, and `affectScope` sweeps outward from there.
        TargetType::Self_ => {
            if skill.is_bad() && in_zone(world, npc_oid, ZoneKind::Peace) {
                return None;
            }
            return Some(npc_oid);
        }
        // `Ground.java` is gated on `creature.isPlayable()`; an NPC caster
        // falls through to null there, so NPC GROUND skills are inert in Java
        // too.
        TargetType::Ground => return None,
        // `Others.java`: the NPC's own selection, never itself. No NPC on this
        // dist casts an `OTHERS` skill, so this is inert in practice.
        TargetType::Others => {
            if selected_oid == npc_oid {
                return None;
            }
            selected_oid
        }
        // `DoorTreasure.java` reads `creature.getTarget()` and accepts only a
        // door or a chest. No NPC on this dist casts Unlock, and an NPC has no
        // reason to pick a lock, so this is inert on both sides.
        TargetType::DoorTreasure => return None,
        // `Summon.java`: the caster's own servitor.
        TargetType::Summon => servitor::servitor_of(world, npc_oid)?,
        // `Target.java`: any creature, self included (self returns early and
        // skips every gate — "you can always target yourself").
        TargetType::Target => {
            if selected_oid == npc_oid {
                return Some(npc_oid);
            }
            if dont_move && !within_cast_range(world, npc_oid, selected_oid, skill) {
                return None;
            }
            selected_oid
        }
        // `Enemy.java` / `EnemyOnly.java`: never self, never a corpse, and the
        // target must be auto-attackable (`forceUse` is false for an AI cast,
        // so there is no override). A monster attacker makes every player
        // auto-attackable, which is what lets a mob nuke you at all.
        TargetType::Enemy | TargetType::EnemyOnly => {
            if selected_oid == npc_oid {
                return None;
            }
            if helpers::is_dead(world, selected_oid) && !skill.stay_after_death {
                return None;
            }
            if !target::is_auto_attackable(world, npc_oid, selected_oid) {
                return None;
            }
            if dont_move && !within_cast_range(world, npc_oid, selected_oid, skill) {
                return None;
            }
            selected_oid
        }
        // `EnemyNot.java`: the inverse gate — a hostile target is refused, self
        // is always allowed, and the dead are not excluded (a heal may land on
        // a fresh corpse ahead of a resurrection).
        TargetType::EnemyNot => {
            if selected_oid == npc_oid {
                return Some(npc_oid);
            }
            if target::is_auto_attackable(world, npc_oid, selected_oid) {
                return None;
            }
            selected_oid
        }
        // `NpcBody.java` / `PcBody.java`: a corpse of the matching kind.
        TargetType::NpcBody => {
            if !helpers::is_dead(world, selected_oid)
                || !world
                    .objects
                    .has_component::<crate::model::npc::Npc>(&selected_oid)
            {
                return None;
            }
            selected_oid
        }
        TargetType::PcBody => {
            if !helpers::is_dead(world, selected_oid)
                || !world
                    .objects
                    .has_component::<crate::model::Player>(&selected_oid)
            {
                return None;
            }
            selected_oid
        }
        // `targethandlers/OwnerPet.java` — `creature.getActingPlayer()`, and
        // `getActingPlayer()` on a summon is its **owner**. So a servitor
        // casting one of these aims at the player who owns it, never at
        // whatever the caster happens to have selected.
        //
        // A tamed beast (5186-5201) aims at its owner too. In CT_0 it finds
        // nobody, so it never helps its owner.
        // Read straight off `ServitorOf` rather than through `acting_player`,
        // whose "not a servitor → itself" fallback would let a plain monster
        // self-target. Java has no such fallback: `getActingPlayer()` is null
        // for a bare `Npc`, so the cast finds no target and dies.
        TargetType::OwnerPet => crate::game_loop::servitor::owner_of(world, npc_oid)
            .or_else(|| servitor::tamed_beast::owner_of(world, npc_oid))?,
        // A name with no Java handler; nothing on this dist reads as this.
        TargetType::Other => selected_oid,
        // The four selection-testing handlers, as on the player path. The one
        // that matters is `ARTILLERY`: the Swoop Cannon's shots land on a
        // besieged gate and on nothing else.
        TargetType::HolyThing
        | TargetType::Artillery
        | TargetType::AdvanceBase
        | TargetType::FortressFlagpole => {
            return crate::game_loop::skills::cast::selection_fits(
                world,
                npc_oid,
                selected_oid,
                skill.target_type,
            )
            .then_some(selected_oid);
        }
        // `Item.java` needs an item selection, `MyMentor.java` a player
        // caster, and `WyvernTarget.java` is `return null`.
        TargetType::Item | TargetType::MyMentor | TargetType::WyvernTarget => return None,
    };

    // The closing LOS + peace-zone gates, shared with the player resolver.
    // The peace-zone half is a playable-on-playable rule, so it never fires
    // for a monster caster — kept for shape and for the servitor casts that
    // do reach this path.
    crate::game_loop::skills::cast::finalize_target(world, npc_oid, resolved, skill).ok()
}

/// `Util.checkIfInRange(skill.getCastRange(), npc, target, false)` as the
/// `dontMove` handlers use it — 2D centre distance, no collision radii (Java
/// compares `calculateDistance2D(target) > skill.getCastRange()` directly).
fn within_cast_range(world: &World, npc_oid: i32, target_oid: i32, skill: &Skill) -> bool {
    distance_2d(world, npc_oid, target_oid).is_some_and(|d| d <= skill.cast_range as f64)
}

/// NPC-side `SkillCaster.startCasting`. Much shorter than the player path:
/// no shots, no queued action, no cast bar or `YOU_USE_S1` (nobody to send
/// them to), no MP-initial-consume message — just face, broadcast, schedule.
pub(crate) fn start_cast(world: &mut World, npc_oid: i32, target_oid: i32, skill: &Skill) {
    start_ordered_cast(world, npc_oid, target_oid, skill, false);
}

/// [`start_cast`] with the Ctrl key of the owner who gave the order.
fn start_ordered_cast(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill: &Skill,
    is_ctrl_pressed: bool,
) {
    // `Creature.doCast`'s first statement: "Attackables cannot cast while
    // moving." — `if (isAttackable() && isMoving()) return;`. Every entry into
    // an NPC cast funnels through `doCast` in Java, boss and quest scripts
    // included, so the refusal is here rather than in `try_cast`.
    //
    // This is the gate that matters for `AiType::Mage`. `thinkAttack`'s own
    // ladder guard is `(!npc.isMoving() && npc.hasSkillChance()) || (aiType ==
    // MAGE)` — the mage arm deliberately bypasses the `isMoving()` test (it is
    // there to skip the skill-chance roll), and `doCast` is the only thing that
    // then stops a running mage from casting. Without it all 402 MAGE templates
    // on this dist cast mid-sprint.
    //
    // Java's `thinkAttack` `return`s whether or not `doCast` actually cast, so
    // `cast_at` reporting `true` on a refusal is correct: the think ends, the
    // move already in flight carries the mob on, and the next think — by which
    // time it has arrived and dropped `Movement` — casts for real.
    if world
        .objects
        .has_component::<crate::model::components::space::Movement>(&npc_oid)
        && npc::npc_template(world, npc_oid).is_some_and(|t| t.is_attackable_class())
    {
        return;
    }

    // CT_0 `Summon.doCast`: the owner's `checkPvpSkill` guards every summon
    // cast (unless the owner may attack in peace), refused with SM 109 to the
    // owner. Java checks the summon's selected target (`getTarget()`, and a
    // summon with none can cast nothing); the port checks the cast's target.
    if let Some(owner) = crate::game_loop::servitor::owner_of(world, npc_oid)
        && !crate::game_loop::combat::pvp::check_pvp_skill(
            world,
            owner,
            target_oid,
            skill,
            is_ctrl_pressed,
        )
        && !crate::game_loop::combat::pvp::allows_peace_attack(world, owner)
    {
        if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, owner) {
            crate::game_loop::helpers::send_sm_and_action_failed(
                world,
                client_id,
                crate::network::server_packets::sm_ids::THAT_IS_THE_INCORRECT_TARGET,
                &[],
            );
        }
        return;
    }

    // `SkillCaster.startCasting`: "Stop movement when casting. Except instant
    // cast." → `caster.getAI().clientStopMoving(null)`, which drops the move
    // data and broadcasts `StopMove` so every observer pins the caster in
    // place. Attackables never reach this with move data (the `doCast` refusal
    // above already sent them away), but a servitor or pet does — `Summon` is
    // `Playable`, not `Attackable`, so only this half applies to it.
    //
    // SKIP(unreachable): Java skips the stop for an instant cast
    // (`SIMULTANEOUS` casting type, `abnormalInstant`, or `withoutAction`).
    // Censused against the whole datapack: 57 skills carry one of those
    // markers and **none** of them appears in any NPC's `<skillList>` (2159
    // distinct ids) or in any datapack script's `getSkill(...)`. So the
    // unconditional stop is not merely exact for today's callers — there is no
    // data on this dist that can reach the other branch.
    super::ai::stop_npc(world, npc_oid);

    // Java `SkillCaster`: a summon charges the shot its skill uses before
    // casting. No-op for a plain monster.
    crate::game_loop::skills::shots::recharge_skill_shots(world, npc_oid, skill);
    let Some((tx, ty, tz)) = position_of(world, target_oid) else {
        return;
    };
    let Some((cx, cy, cz)) = position_of(world, npc_oid) else {
        return;
    };

    // Cast timing from the NPC's own finalized speeds — CT_0
    // `SkillCaster.calcSkillTiming`, shared with players. NPCs carry no
    // cancel window of their own here: the whole cast is the hit phase.
    let Some(combat) = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&npc_oid)
    else {
        return;
    };
    let (hit, cancel, cool_ms) =
        crate::model::formulas::timing::calc_cast_times(combat, skill, false);
    let hit_ms = hit + cancel;

    // Face the target.
    let heading = crate::model::movement::calculate_heading((tx - cx) as f64, (ty - cy) as f64);
    if let Some(pos) = world.objects.get_component_mut::<Position>(&npc_oid) {
        pos.heading = heading;
    }

    // Only the *initial* consume happens here. The cast then rides the shared
    // `handle_skill_launch` -> `handle_skill_finish` path, which charges
    // `mp_consume` at landing exactly as it does for a player — charging it
    // here too would bill the NPC twice for one spell.
    if skill.mp_initial_consume > 0 {
        crate::game_loop::helpers::spend_mp(world, npc_oid, skill.mp_initial_consume as f64);
    }

    set_skill_reuse(world, npc_oid, skill);

    let meteor_places = if skill.affect_scope == AffectScope::Balakas {
        choose_meteor_places(world, npc_oid)
    } else {
        Vec::new()
    };
    if !meteor_places.is_empty() {
        world
            .objects
            .add_components(&npc_oid, MeteorPlaces(meteor_places.clone()));
    }

    if let Some(region) = position::region_cell_of(world, npc_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::magic_skill_use_on_ground(
                (npc_oid, cx, cy, cz),
                (target_oid, tx, ty, tz),
                skill.id,
                skill.level,
                hit_ms,
                &meteor_places,
            ),
        );
    }

    let seq = {
        let ai = world
            .objects
            .get_component_mut::<crate::model::npc::NpcAi>(&npc_oid);
        match ai {
            Some(ai) => {
                ai.cast_seq += 1;
                ai.cast_seq
            }
            None => return,
        }
    };
    // Through the shared `begin_cast`, with `cancel_ms = 0`: NPCs have no
    // interrupt window of their own to model yet — the whole cast is the hit
    // phase, and the launch task lands the effects immediately after.
    crate::game_loop::skills::cast::begin_cast(
        world, npc_oid, target_oid, skill, seq, hit_ms, 0, cool_ms,
    );
    crate::game_loop::raid_curse::on_skill_cast_near_raid(world, npc_oid, skill.is_bad());
}

pub(super) fn collision_radius(world: &World, oid: i32) -> f64 {
    combat::combatant(world, oid)
        .map(|c| c.collision_radius)
        .unwrap_or(0.0)
}

/// `100.0` when the answer is unavailable — a departed target or one whose
/// stats have not been computed yet reads as *healthy*, so the heal and
/// self-buff gates below it decline rather than fire blind.
fn hp_percent(world: &World, oid: i32) -> f64 {
    crate::game_loop::helpers::hp_fraction(world, oid).map_or(100.0, |f| f * 100.0)
}

/// `EffectList.hasAbnormalType(type, i -> i.getSkill().getAbnormalLevel() >= level)`
/// — don't overwrite an abnormal the target already carries at this level or
/// better. Untyped skills ("NONE") never match, matching the stacking rule in
/// [`crate::model`].
pub(super) fn has_abnormal_at_least(
    world: &World,
    oid: i32,
    abnormal_type: &str,
    level: i32,
) -> bool {
    if abnormal_type.is_empty() || abnormal_type == "NONE" {
        return false;
    }
    world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&oid)
        .is_some_and(|b| {
            b.0.iter()
                .any(|e| e.abnormal_type == abnormal_type && e.abnormal_level >= level)
        })
}

/// Java `AttackableAI.skillTargetReconsider` — who should this skill actually
/// land on? Until now heal and buff resolved to the caster itself, because the
/// port had no faction data; slice 2 added it, so a pack's healer can now look
/// after the pack. **1040 NPCs on this dist carry a buff-bucket skill and 305 a
/// heal-bucket one**, so this is the difference between a support mob being
/// decorative and being a real problem to fight.
///
/// - **Bad skill** → the caster's own aggro list (whoever is fighting it).
/// - **Good skill** → nearby faction-mates plus itself; a *heal* picks the
///   lowest HP percentage, anything else picks at random.
///
/// **Deviation from Java, deliberate.** Java's good-skill candidate set is
/// `getVisibleObjectsInRange(npc, Creature.class, range)` — *every* creature
/// nearby. Its `checkSkillTarget` only rejects auto-attackable targets **inside
/// the `isContinuous()` branch**, and a heal is not continuous, so as written a
/// healer mob would happily heal a wounded **player** fighting it. That is
/// almost certainly unintended and would read as a port bug in-game, so the
/// candidate set here is scoped to the caster's faction (`shares_clan_with`)
/// plus itself. The scoping makes the AI do *less* than Java, never more.
/// Revisit only if a retail capture ever shows mobs healing players.
fn skill_target_reconsider(
    world: &World,
    npc_oid: i32,
    skill: &Skill,
    inside_cast_range: bool,
) -> Option<i32> {
    // `isBad`: for a continuous skill the debuff flag decides, otherwise the
    // effect points do.
    let is_bad = if skill.is_continuous {
        skill.is_debuff
    } else {
        skill.is_bad()
    };

    if is_bad {
        // Anything already fighting this NPC is fair game.
        let candidates: Vec<i32> = world
            .objects
            .get_component::<AggroList>(&npc_oid)
            .map(|a| a.0.keys().copied().collect())
            .unwrap_or_default();
        let valid: Vec<i32> = candidates
            .into_iter()
            .filter(|&oid| check_skill_target(world, npc_oid, oid, skill))
            .collect();
        return pick_random(world, &valid);
    }

    // `insideCastRange ? castRange + collisionRadius : 2000` (Java's own
    // constant, which Java's own comment flags as needing a real forget range).
    let range = if inside_cast_range {
        skill.cast_range as f64 + collision_radius(world, npc_oid)
    } else {
        2000.0
    };

    let mut valid: Vec<i32> = faction_mates_in_range(world, npc_oid, range)
        .into_iter()
        .filter(|&oid| check_skill_target(world, npc_oid, oid, skill))
        .collect();
    // Java adds self explicitly — `getVisibleObjects` never returns you.
    if check_skill_target(world, npc_oid, npc_oid, skill) {
        valid.push(npc_oid);
    }
    if valid.is_empty() {
        return None;
    }

    // A heal goes to whoever is worst off, not to a random member.
    if skill
        .effects
        .iter()
        .any(|e| matches!(e, crate::model::skill::effects::SkillEffect::Heal { .. }))
    {
        return valid
            .into_iter()
            .min_by(|&a, &b| hp_percent(world, a).total_cmp(&hp_percent(world, b)));
    }
    pick_random(world, &valid)
}

fn pick_random(_world: &World, candidates: &[i32]) -> Option<i32> {
    match candidates.len() {
        0 => None,
        n => Some(candidates[rnd::get(n as i32) as usize]),
    }
}

/// Living NPCs within `range` that share a faction with this one (the same
/// `shares_clan_with` test the help-call uses), excluding the caller.
fn faction_mates_in_range(world: &World, npc_oid: i32, range: f64) -> Vec<i32> {
    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return Vec::new();
    };
    let (Some(mine), Some(pos), Some(region)) = (
        world.data.npc_data.get(npc_id),
        maybe_position(world, npc_oid),
        position::region_cell_of(world, npc_oid),
    ) else {
        return Vec::new();
    };
    if mine.clans.is_empty() {
        return Vec::new();
    }

    world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != npc_oid)
        .filter(|&other| {
            world
                .objects
                .get_component::<Vitals>(&other)
                .is_some_and(|v| !v.dead)
                && world
                    .objects
                    .get_component::<Position>(&other)
                    .is_some_and(|p| {
                        let d = distance_2d_xy(p.x, p.y, pos.x, pos.y);
                        d <= range
                    })
                && world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&other)
                    .and_then(|n| world.data.npc_data.get(n.npc_id))
                    .is_some_and(|theirs| mine.shares_clan_with(theirs))
        })
        .collect()
}

/// `target.isAutoAttackable(npc)` from a monster's point of view: players are,
/// other NPCs are not. That's what keeps a support mob from "buffing" the
/// player it's fighting while still letting it buff its pack.
fn is_auto_attackable_by_npc(world: &World, target_oid: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
}
