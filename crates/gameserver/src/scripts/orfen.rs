//! `ai/bosses/Orfen/Orfen`. When Orfen comes and goes is handled in
//! [`crate::game_loop::grand_boss`].

use std::collections::HashMap;

use crate::game_loop::combat::death;
use crate::game_loop::npc::bosses::common::in_boss_zone;
use crate::game_loop::npc::{self, ai, cast, minions};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::skill_by_id;
use crate::geo::distance::within_2d;
use crate::model::npc::Npc;
use crate::world::World;

pub(crate) const ORFEN: i32 = 29014;
const RAIKEL_LEOS: i32 = 29016;
const RIBA_IREN: i32 = 29018;

const ORFEN_ZONE: i32 = 12013;
const NEST: (i32, i32, i32) = (43728, 17220, -4342);
const LAIRS: [(i32, i32, i32); 3] = [
    (55024, 17368, -5412),
    (53504, 21248, -5486),
    (53248, 24576, -5262),
];

const PARALYSIS: i32 = 4063;
const AREA_PARALYSIS: i32 = 4064;
const BLOW: i32 = 4067;
const BLOW_LEVEL: i32 = 4;
const ORFEN_HEAL: i32 = 4516;

const POSITION_CHECK_MS: u64 = 10_000;
const MINION_CHECK_MS: u64 = 10_000;
const MINION_DESPAWN_DELAY_MS: u64 = 20_000;
const MINION_RESPAWN_DELAY_MS: u64 = 360_000;
const MINION_RESPAWN_TIMER: &str = "spawn_minion:";

const MINION_MAX_DISTANCE: f64 = 3000.0;
const PULL_MAX_RANGE: f64 = 1000.0;
const PULL_MIN_RANGE: f64 = 300.0;
const AREA_PARALYSIS_CHANCE_PERCENT: i32 = 20;

#[derive(Debug, Default)]
pub struct OrfenState {
    /// Orfen fled to her nest, where she stays until she is healed.
    is_in_nest: bool,
    minions: Vec<i32>,
    /// Where each killed minion fell.
    dead_minions: HashMap<i32, (i32, i32, i32)>,
}

pub(crate) fn random_lair(world: &World) -> (i32, i32, i32) {
    match world.roll(10) {
        0..=3 => LAIRS[0],
        4..=6 => LAIRS[1],
        _ => LAIRS[2],
    }
}

/// `spawnBoss`.
pub(crate) fn on_boss_spawned(world: &mut World, orfen: i32) {
    let Some(mut ctx) = QuestCtx::for_npc(world, orfen, Orfen.name()) else {
        return;
    };
    ctx.start_script_timer("check_orfen_pos", POSITION_CHECK_MS, orfen, 0, true);
    let Some((x, y, z)) = ctx.object_pos(orfen) else {
        return;
    };
    for (dx, dy) in [(100, 100), (100, -100), (-100, 100), (-100, -100)] {
        spawn_minion(&mut ctx, x + dx, y + dy, z);
    }
    ctx.start_script_timer("check_minion_loc", MINION_CHECK_MS, orfen, 0, true);
}

fn spawn_minion(ctx: &mut QuestCtx, x: i32, y: i32, z: i32) {
    if let Some(minion) = ctx.add_spawn(RAIKEL_LEOS, x, y, z, 0, false, 0) {
        minions::make_raid_minion(ctx.world, minion);
        ctx.world.orfen.minions.push(minion);
    }
}

/// `setSpawnPoint`.
fn move_orfen(world: &mut World, orfen: i32, place: (i32, i32, i32)) {
    ai::clear_aggro(world, orfen);
    ai::set_active_intention(world, orfen);
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&orfen) {
        npc.spawn_loc = place;
    }
    let (x, y, z) = place;
    npc::relocate_npc(world, orfen, x, y, z, 0);
}

fn check_position(ctx: &mut QuestCtx) {
    let orfen = ctx.npc;
    let is_in_zone = in_boss_zone(ctx.world, ORFEN_ZONE, orfen);
    let is_healed = ctx.npc_current_hp(orfen) > ctx.npc_max_hp(orfen) * 0.95;
    match ctx.world.orfen.is_in_nest {
        true if is_healed => leave_for_a_lair(ctx),
        true if !is_in_zone => move_orfen(ctx.world, orfen, NEST),
        false if !is_in_zone => leave_for_a_lair(ctx),
        _ => {}
    }
}

fn leave_for_a_lair(ctx: &mut QuestCtx) {
    let lair = LAIRS[ctx.roll(3) as usize];
    let orfen = ctx.npc;
    move_orfen(ctx.world, orfen, lair);
    ctx.world.orfen.is_in_nest = false;
}

fn return_minions(ctx: &mut QuestCtx) {
    let orfen = ctx.npc;
    let Some((x, y, z)) = ctx.object_pos(orfen) else {
        return;
    };
    for minion in ctx.world.orfen.minions.clone() {
        if !within_2d(ctx.world, orfen, minion, MINION_MAX_DISTANCE) {
            npc::relocate_npc(ctx.world, minion, x, y, z, 0);
            ai::clear_aggro(ctx.world, minion);
        }
    }
}

/// Pulls the player, or their summon, to Orfen and paralyzes them.
fn pull(ctx: &mut QuestCtx, victim: i32, message_count: i32) {
    let name = ctx.player_name();
    let message = match ctx.roll(message_count) {
        0 => format!("{name}. Stop kidding yourself about your own powerlessness!"),
        1 => format!("{name}. I'll make you feel what true fear is!"),
        2 => format!("You're really stupid to have challenged me. {name}! Get ready!"),
        _ => format!("{name}. Do you think that's going to work?!"),
    };
    ctx.npc_say_text(&message);
    let orfen = ctx.npc;
    if victim == ctx.player {
        death::teleport_to_object(ctx.world, victim, orfen);
    } else if let Some((x, y, z)) = ctx.object_pos(orfen) {
        npc::relocate_npc(ctx.world, victim, x, y, z, 0);
    }
    cast::do_cast(ctx.world, orfen, Some(victim), PARALYSIS, 1);
}

pub struct Orfen;

impl QuestScript for Orfen {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Orfen"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Orfen"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &[ORFEN]
    }
    fn faction_call_npcs(&self) -> &[i32] {
        &[ORFEN, RAIKEL_LEOS, RIBA_IREN]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[ORFEN, RIBA_IREN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[ORFEN, RAIKEL_LEOS]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "check_orfen_pos" => check_position(ctx),
            "check_minion_loc" => return_minions(ctx),
            "despawn_minions" => {
                for minion in std::mem::take(&mut ctx.world.orfen.minions) {
                    ctx.delete_npc_oid(minion);
                }
            }
            _ => {
                let fell_at = name
                    .strip_prefix(MINION_RESPAWN_TIMER)
                    .and_then(|oid| oid.parse().ok())
                    .and_then(|oid: i32| ctx.world.orfen.dead_minions.remove(&oid));
                if let Some((x, y, z)) = fell_at {
                    spawn_minion(ctx, x, y, z);
                }
            }
        }
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let is_good = skill_by_id(ctx.world, skill_id, 1).is_some_and(|s| s.effect_point > 0);
        if ctx.npc_is_dead() || !is_good || ctx.roll(5) != 0 {
            return;
        }
        let caster = ctx.killing_playable();
        if within_2d(ctx.world, ctx.npc, caster, PULL_MAX_RANGE) {
            pull(ctx, caster, 4);
        }
    }

    fn on_faction_call(&self, ctx: &mut QuestCtx, caller: i32) {
        let npc_oid = ctx.npc;
        match ctx.npc_id {
            RAIKEL_LEOS if ctx.roll(20) == 0 => {
                let attacker = ctx.player;
                cast::do_cast(ctx.world, npc_oid, Some(attacker), BLOW, BLOW_LEVEL);
            }
            RIBA_IREN => {
                let caller_id = npc::npc_id_of(ctx.world, caller);
                let chance = if caller_id == Some(ORFEN) { 9 } else { 1 };
                let is_wounded = ctx.npc_current_hp(caller) < ctx.npc_max_hp(caller) / 2.0;
                if caller_id != Some(RIBA_IREN) && is_wounded && ctx.roll(10) < chance {
                    ai::set_active_intention(ctx.world, npc_oid);
                    cast::do_cast(ctx.world, npc_oid, Some(caller), ORFEN_HEAL, 1);
                }
            }
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.npc_is_dead() {
            return;
        }
        if ctx.npc_id == RIBA_IREN {
            let riba_iren = ctx.npc;
            if ctx.npc_current_hp(riba_iren) < ctx.npc_max_hp(riba_iren) / 2.0 {
                ai::stop_npc(ctx.world, riba_iren);
                cast::do_cast(ctx.world, riba_iren, Some(riba_iren), ORFEN_HEAL, 1);
            }
            return;
        }
        let (orfen, player) = (ctx.npc, ctx.player);
        let hp = ctx.npc_current_hp(orfen);
        if !ctx.world.orfen.is_in_nest && hp < ctx.npc_max_hp(orfen) * 0.5 {
            ctx.world.orfen.is_in_nest = true;
            move_orfen(ctx.world, orfen, NEST);
        } else if within_2d(ctx.world, orfen, player, PULL_MAX_RANGE)
            && !within_2d(ctx.world, orfen, player, PULL_MIN_RANGE)
            && ctx.roll(10) == 0
        {
            pull(ctx, player, 3);
        } else if ctx.roll(100) < AREA_PARALYSIS_CHANCE_PERCENT {
            cast::stop_and_cast(ctx.world, orfen, orfen, AREA_PARALYSIS, 1);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_oid = ctx.npc;
        if ctx.npc_id == ORFEN {
            ctx.cancel_script_timer("check_minion_loc", npc_oid, 0);
            ctx.cancel_script_timer("check_orfen_pos", npc_oid, 0);
            ctx.start_script_timer("despawn_minions", MINION_DESPAWN_DELAY_MS, 0, 0, false);
            ctx.world.orfen.dead_minions.clear();
        } else if crate::game_loop::grand_boss::is_alive(ctx.world, ORFEN) {
            ctx.world.orfen.minions.retain(|&minion| minion != npc_oid);
            let orfen = ctx.world.npcs_with_id(ORFEN).first().copied();
            let (Some(orfen), Some(fell_at)) = (orfen, ctx.object_pos(npc_oid)) else {
                return;
            };
            ctx.world.orfen.dead_minions.insert(npc_oid, fell_at);
            // CT_0 gives this timer to the dead minion, so it stops with the
            // corpse and the minion never returns. Here it belongs to Orfen.
            let timer = format!("{MINION_RESPAWN_TIMER}{npc_oid}");
            ctx.start_script_timer(&timer, MINION_RESPAWN_DELAY_MS, orfen, 0, false);
        }
    }
}
