//! `ai/areas/PrimevalIsle`: the dinosaurs, their eggs and the Sprigant plants.

use crate::game_loop::helpers::{hp_fraction, is_dead};
use crate::game_loop::npc::{self, ai, cast};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::position::maybe_position;
use crate::geo::distance;
use crate::model::npc::{AggroList, Npc};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const EGG: i32 = 18344;
const SPRIGANT_ANESTHESIA: i32 = 18345;
const SPRIGANT_POISON: i32 = 18346;
const ORNITHOMIMUS: i32 = 22202;
const DEINONYCHUS: i32 = 22205;
const TYRANNOSAURUS: [i32; 3] = [22215, 22216, 22217];
const DINOSAURS: [i32; 15] = [
    22196, 22198, 22200, 22202, 22203, 22205, 22208, 22210, 22211, 22213, 22223, 22224, 22225,
    22226, 22227,
];
/// What a Tyrannosaurus hunts.
const PREY: [i32; 8] = [22200, 22201, 22202, 22203, 22204, 22205, 22224, 22225];

const ATTACK_NPCS: [i32; 19] = [
    EGG, 22215, 22216, 22217, 22196, 22198, 22200, 22202, 22203, 22205, 22208, 22210, 22211, 22213,
    22223, 22224, 22225, 22226, 22227,
];
const SIGHT_NPCS: [i32; 18] = [
    22215, 22216, 22217, 22196, 22198, 22200, 22202, 22203, 22205, 22208, 22210, 22211, 22213,
    22223, 22224, 22225, 22226, 22227,
];
const SPAWN_NPCS: [i32; 5] = [SPRIGANT_ANESTHESIA, SPRIGANT_POISON, 22215, 22216, 22217];

/// Skill id and level.
type Skill = (i32, i32);
const ANESTHESIA: Skill = (5085, 1);
const DEADLY_POISON: Skill = (5086, 1);
const MIGHTY_HASTE: Skill = (5080, 1);
const SILENCE: Skill = (5081, 4);
const SPINNING_SLASH: Skill = (5082, 4);
const SHOCK: Skill = (5083, 4);
const CAPTURE_DISPLAY: Skill = (7037, 1);
/// Kabokula, Tapirawa and Shabonoba.
const CAPTURE_SKILLS: [i32; 3] = [3626, 3627, 3628];

const TRAP_TICKS: u64 = 15 * 10;
const TICKS_PER_MINUTE: u64 = 60 * 10;
const GHOST_RETRY_MINUTES: u64 = 30;
const EGG_ALARM_RANGE: f64 = 500.0;
const FLEE_DISTANCE: f64 = 3000.0;

pub struct PrimevalIsle;

impl QuestScript for PrimevalIsle {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "PrimevalIsle"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/PrimevalIsle"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &ATTACK_NPCS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &SPAWN_NPCS
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &SIGHT_NPCS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &TYRANNOSAURUS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        if !TYRANNOSAURUS.contains(&ctx.npc_id) {
            schedule_trap(ctx.world, npc);
        } else if template_param(ctx, "CollectGhost", 0) == 1 {
            let minutes = template_param(ctx, "CollectGhostDespawnTime", 30);
            schedule_ghost_despawn(ctx.world, npc, minutes as u64);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.npc_id == EGG {
            egg_attacked(ctx);
        } else if TYRANNOSAURUS.contains(&ctx.npc_id) {
            tyrannosaurus_attacked(ctx);
        } else {
            dinosaur_attacked(ctx);
        }
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        if DINOSAURS.contains(&ctx.npc_id) {
            let sees_player = ctx.player != 0;
            if sees_player {
                dinosaur_sees_player(ctx, creature);
            }
        } else if npc::npc_id_of(ctx.world, creature).is_some_and(|id| PREY.contains(&id)) {
            ai::set_running(ctx.world, ctx.npc);
            ai::seed_attack(ctx.world, ctx.npc, creature);
        }
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if ctx.skill_see_targeted()
            && CAPTURE_SKILLS.contains(&skill_id)
            && !is_captured(ctx)
            && ctx.roll(100) < 50
        {
            cast_on(ctx, ctx.npc, CAPTURE_DISPLAY);
        }
    }
}

fn is_captured(ctx: &QuestCtx) -> bool {
    ctx.is_affected_by_skill(ctx.npc, CAPTURE_DISPLAY.0)
}

fn cast_on(ctx: &mut QuestCtx, target: i32, (id, level): Skill) {
    cast::do_cast(ctx.world, ctx.npc, Some(target), id, level);
}

fn egg_attacked(ctx: &mut QuestCtx) {
    if ctx.roll(100) > 80 || ctx.npc_script_value() != 0 {
        return;
    }
    ctx.set_npc_script_value(1);
    let egg = ctx.npc;
    let mut npcs = Vec::new();
    ctx.world
        .objects
        .for_each_mut::<&Npc>(|npc| npcs.push(npc.object_id));
    npcs.retain(|&oid| {
        oid != egg
            && !is_dead(ctx.world, oid)
            && distance::within_3d(ctx.world, oid, egg, EGG_ALARM_RANGE)
            && npc::npc_template(ctx.world, oid).is_some_and(|t| t.is_attackable_class())
    });
    let attacker = ctx.killing_playable();
    for monster in npcs {
        if ctx.roll(2) == 0 {
            ai::set_running(ctx.world, monster);
            ai::seed_attack(ctx.world, monster, attacker);
        }
    }
}

fn tyrannosaurus_attacked(ctx: &mut QuestCtx) {
    if is_captured(ctx) {
        return;
    }
    let attacker = ctx.killing_playable();
    let chance = ctx.roll(100);
    if chance < 2 && !ctx.has_abnormal_type(attacker, "SILENCE_PHYSICAL") {
        cast_on(ctx, attacker, SILENCE);
    } else if chance < 4 && !ctx.has_abnormal_type(attacker, "STUN") {
        cast_on(ctx, attacker, SHOCK);
    } else if chance < 7 {
        cast_on(ctx, attacker, SPINNING_SLASH);
    } else if chance < 33 && !ctx.has_abnormal_type(ctx.npc, "PA_UP") {
        cast_on(ctx, ctx.npc, MIGHTY_HASTE);
    }
}

fn dinosaur_sees_player(ctx: &mut QuestCtx, player: i32) {
    let flees = match ctx.npc_id {
        DEINONYCHUS => ctx.roll(100) < 30,
        ORNITHOMIMUS => ctx.npc_script_value() == 0,
        _ => false,
    };
    if flees {
        flee_from(ctx, player);
        return;
    }
    if template_param(ctx, "ag_type", 0) != 1 {
        return;
    }
    if roll_special(ctx, "ProbPhysicalSpecial1") {
        cast_special(ctx, player, "PhysicalSpecial1");
    } else if roll_special(ctx, "ProbPhysicalSpecial2") {
        cast_special(ctx, player, "PhysicalSpecial2");
    }
}

fn flee_from(ctx: &mut QuestCtx, player: i32) {
    let dinosaur = ctx.npc;
    clear_hate(ctx);
    ctx.set_npc_script_value(1);
    ai::set_running(ctx.world, dinosaur);
    let (Some(from), Some(at)) = (
        maybe_position(ctx.world, player),
        maybe_position(ctx.world, dinosaur),
    ) else {
        return;
    };
    let away = f64::from(at.y - from.y).atan2(f64::from(at.x - from.x));
    let x = at.x + (away.cos() * FLEE_DISTANCE) as i32;
    let y = at.y + (away.sin() * FLEE_DISTANCE) as i32;
    ai::move_npc_to(ctx.world, dinosaur, x, y, at.z);
}

/// Once, at 30 % HP, a dinosaur buffs itself and may use its special skills.
fn dinosaur_attacked(ctx: &mut QuestCtx) {
    let hp = hp_fraction(ctx.world, ctx.npc).unwrap_or(1.0);
    ctx.set_npc_var_int("SKILL_MULTIPLIER", if hp <= 0.5 { 2 } else { 1 });
    if hp > 0.3 || ctx.npc_var_int("SELFBUFF_USED") != 0 {
        return;
    }
    let target = most_hated(ctx);
    clear_hate(ctx);
    ctx.set_npc_var_int("SELFBUFF_USED", 1);
    cast_special(ctx, ctx.npc, "SelfRangeBuff1");
    let Some(target) = target else {
        return;
    };
    ai::set_running(ctx.world, ctx.npc);
    ai::seed_attack(ctx.world, ctx.npc, target);
    if roll_special(ctx, "ProbPhysicalSpecial1") {
        cast_special(ctx, target, "PhysicalSpecial1");
    }
    if roll_special(ctx, "ProbPhysicalSpecial2") {
        cast_special(ctx, target, "PhysicalSpecial2");
    }
}

/// Twice as likely once the dinosaur has been hit at half HP or less.
fn roll_special(ctx: &mut QuestCtx, chance_param: &str) -> bool {
    let multiplier = ctx.npc_var_int("SKILL_MULTIPLIER").max(1);
    ctx.roll(100) <= template_param(ctx, chance_param, 0) * multiplier
}

fn cast_special(ctx: &mut QuestCtx, target: i32, skill_param: &str) {
    let skill = npc::npc_template(ctx.world, ctx.npc)
        .and_then(|t| t.ai_skill_params.get(skill_param).copied());
    if let Some(skill) = skill {
        cast_on(ctx, target, skill);
    }
}

fn template_param(ctx: &QuestCtx, name: &str, default: i32) -> i32 {
    npc::npc_template(ctx.world, ctx.npc)
        .and_then(|t| t.ai_params.get(name)?.parse().ok())
        .unwrap_or(default)
}

fn clear_hate(ctx: &mut QuestCtx) {
    if let Some(aggro) = ctx.world.objects.get_component_mut::<AggroList>(&ctx.npc) {
        aggro.0.clear();
    }
}

fn most_hated(ctx: &QuestCtx) -> Option<i32> {
    most_hated_by(ctx.world, ctx.npc)
}

fn most_hated_by(world: &World, npc: i32) -> Option<i32> {
    let aggro = world.objects.get_component::<AggroList>(&npc)?;
    aggro
        .0
        .iter()
        .max_by(|a, b| a.1.hate.total_cmp(&b.1.hate))
        .map(|(&oid, _)| oid)
}

fn schedule_trap(world: &mut World, npc_oid: i32) {
    world.scheduler.schedule(
        world.tick + TRAP_TICKS,
        ScheduledTask::SprigantTrap { npc_oid },
    );
}

/// The Anesthesia plant needs a target, so it only casts once it is in a fight.
pub(crate) fn handle_sprigant_trap(world: &mut World, npc_oid: i32) {
    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return;
    };
    if is_dead(world, npc_oid) {
        return;
    }
    let (skill, level) = if npc_id == SPRIGANT_ANESTHESIA {
        ANESTHESIA
    } else {
        DEADLY_POISON
    };
    let target = most_hated_by(world, npc_oid);
    cast::do_cast(world, npc_oid, target, skill, level);
    schedule_trap(world, npc_oid);
}

fn schedule_ghost_despawn(world: &mut World, npc_oid: i32, minutes: u64) {
    world.scheduler.schedule(
        world.tick + minutes * TICKS_PER_MINUTE,
        ScheduledTask::TyrannosaurusGhostDespawn { npc_oid },
    );
}

pub(crate) fn handle_ghost_despawn(world: &mut World, npc_oid: i32) {
    if npc::npc_id_of(world, npc_oid).is_none() || is_dead(world, npc_oid) {
        return;
    }
    if super::monster_ais::in_combat(world, npc_oid) {
        schedule_ghost_despawn(world, npc_oid, GHOST_RETRY_MINUTES);
    } else {
        npc::despawn_npc_by_oid(world, npc_oid);
    }
}
