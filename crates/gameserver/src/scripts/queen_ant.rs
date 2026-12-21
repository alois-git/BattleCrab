//! `ai/bosses/QueenAnt/QueenAnt`. When the queen comes and goes is handled in
//! [`crate::game_loop::grand_boss`].

use crate::game_loop::combat::death;
use crate::game_loop::npc::bosses::common::in_boss_zone;
use crate::game_loop::npc::bosses::raid_curse;
use crate::game_loop::npc::{self, ai, cast, minions};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::abnormal;
use crate::game_loop::space::zones::players_in_zone;
use crate::geo::distance::within_2d;
use crate::model::components::combat::Immobilized;
use crate::model::components::player::AdminFlags;
use crate::model::npc::Npc;
use crate::world::World;

pub(crate) const QUEEN_ANT: i32 = 29001;
const LARVA: i32 = 29002;
const NURSE_ANT: i32 = 29003;
const GUARD_ANT: i32 = 29004;
const ROYAL_GUARD_ANT: i32 = 29005;
const ANTS: [i32; 5] = [QUEEN_ANT, LARVA, NURSE_ANT, GUARD_ANT, ROYAL_GUARD_ANT];

const NEST_ZONE: i32 = 12012;
pub(crate) const NEST: (i32, i32, i32) = (-21610, 181594, -5734);
const OUTSIDE_NEST: [(i32, i32, i32); 3] = [
    (-19480, 187344, -5600),
    (-17928, 180912, -5520),
    (-23808, 182368, -5600),
];
const LARVA_SPAWN: (i32, i32, i32) = (-21600, 179482, -5846);

const HEAL_MS: u64 = 1000;
const ACTION_MS: u64 = 10_000;
const DISTANCE_CHECK_MS: u64 = 5000;
const GUARD_CHECK_MS: u64 = 10_000;
const ROYAL_GUARD_RESPAWN_MS: i32 = 360_000;
const NURSE_RESPAWN_MS: i32 = 10_000;

const NURSE_HEAL_1: i32 = 4020;
const NURSE_HEAL_2: i32 = 4024;
const NURSE_HEAL_RANGE: f64 = 600.0;

/// `spawnBoss`.
pub(crate) fn on_boss_spawned(world: &mut World, queen: i32) {
    let Some(mut ctx) = QuestCtx::for_npc(world, queen, QueenAnt.name()) else {
        return;
    };
    move_players_out_of_nest(&mut ctx);
    ctx.start_script_timer("action", ACTION_MS, queen, 0, true);
    ctx.start_script_timer("heal", HEAL_MS, queen, 0, true);
    let (x, y, z) = LARVA_SPAWN;
    let heading = ctx.roll(360);
    ctx.world.queen_ant_larva = ctx.add_spawn(LARVA, x, y, z, heading, false, 0);
}

/// CT_0 calls this too, but there it moves nobody: the zone of the nest is
/// disabled in the datapack, and a disabled zone knows no players.
fn move_players_out_of_nest(ctx: &mut QuestCtx) {
    let (x, y, z) = if ctx.roll(100) < 33 {
        OUTSIDE_NEST[0]
    } else if ctx.roll(100) < 50 {
        OUTSIDE_NEST[1]
    } else {
        OUTSIDE_NEST[2]
    };
    for player in players_in_zone(ctx.world, NEST_ZONE) {
        death::teleport_player(ctx.world, player, x, y, z);
    }
}

pub(crate) fn is_in_nest(world: &World, (x, y, z): (i32, i32, i32)) -> bool {
    world
        .data
        .zone_data
        .by_id(NEST_ZONE)
        .is_none_or(|zone| zone.contains(x, y, z))
}

fn is_wounded(ctx: &QuestCtx, npc_oid: i32) -> bool {
    ctx.npc_current_hp(npc_oid) < ctx.npc_max_hp(npc_oid)
}

/// The queen comes first. Her nurses only tend the larva while she is healthy.
fn send_nurses_to_heal(ctx: &mut QuestCtx) {
    let queen = ctx.npc;
    let wounded_larva = ctx
        .world
        .queen_ant_larva
        .filter(|&larva| is_wounded(ctx, larva));
    let is_queen_wounded = is_wounded(ctx, queen);
    for nurse in minions::live_pack(ctx.world, queen) {
        if npc::npc_id_of(ctx.world, nurse) != Some(NURSE_ANT) {
            continue;
        }
        if is_queen_wounded {
            heal(ctx, nurse, queen, NURSE_HEAL_1);
        } else if let Some(larva) = wounded_larva {
            let skill = if ctx.roll_bool() {
                NURSE_HEAL_1
            } else {
                NURSE_HEAL_2
            };
            heal(ctx, nurse, larva, skill);
        }
    }
}

/// `useMagic`: the nurse walks to the patient when they are too far away.
fn heal(ctx: &mut QuestCtx, nurse: i32, patient: i32, skill: i32) {
    if within_2d(ctx.world, nurse, patient, NURSE_HEAL_RANGE) {
        cast::do_cast(ctx.world, nurse, Some(patient), skill, 1);
    } else if let Some((x, y, z)) = ctx.object_pos(patient) {
        ctx.npc_move_to(nurse, x, y, z);
    }
}

pub struct QueenAnt;

impl QuestScript for QueenAnt {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "QueenAnt"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/QueenAnt"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &ANTS
    }
    fn kill_npcs(&self) -> &[i32] {
        &ANTS
    }
    fn aggro_enter_npcs(&self) -> &[i32] {
        &ANTS
    }
    fn faction_call_npcs(&self) -> &[i32] {
        &[NURSE_ANT]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let ant = ctx.npc;
        match ctx.npc_id {
            LARVA => {
                let mut undying = AdminFlags::default();
                undying.undying = true;
                ctx.world
                    .objects
                    .add_components(&ant, (Immobilized, undying));
                minions::make_raid_minion(ctx.world, ant);
            }
            NURSE_ANT => {
                if let Some(nurse) = ctx.world.objects.get_component_mut::<Npc>(&ant) {
                    nurse.core_ai_disabled = true;
                }
                minions::make_raid_minion(ctx.world, ant);
            }
            ROYAL_GUARD_ANT => minions::make_raid_minion(ctx.world, ant),
            GUARD_ANT => {
                minions::make_raid_minion(ctx.world, ant);
                ctx.start_script_timer("GUARD_CHECK", GUARD_CHECK_MS, ant, 0, true);
            }
            QUEEN_ANT => {
                ctx.start_script_timer("DISTANCE_CHECK", DISTANCE_CHECK_MS, ant, 0, true);
            }
            _ => {}
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let ant = ctx.npc;
        if ctx.npc_is_dead() {
            ctx.cancel_script_timer(name, ant, 0);
            return;
        }
        match name {
            "heal" => send_nurses_to_heal(ctx),
            "action" if ctx.roll(3) == 0 => {
                let action = if ctx.roll(2) == 0 { 3 } else { 4 };
                ctx.broadcast_social_action(ant, action);
            }
            "DISTANCE_CHECK" if !in_boss_zone(ctx.world, NEST_ZONE, ant) => {
                ai::clear_aggro(ctx.world, ant);
                let (x, y, z) = NEST;
                ctx.npc_move_to(ant, x, y, z);
            }
            "GUARD_CHECK" if !in_boss_zone(ctx.world, NEST_ZONE, ant) => {
                ai::clear_aggro(ctx.world, ant);
                let home = ctx
                    .world
                    .objects
                    .get_component::<Npc>(&ant)
                    .map(|n| n.spawn_loc);
                if let Some((x, y, z)) = home {
                    npc::relocate_npc(ctx.world, ant, x, y, z, 0);
                }
            }
            _ => {}
        }
    }

    fn on_faction_call(&self, ctx: &mut QuestCtx, caller: i32) {
        let caller_id = npc::npc_id_of(ctx.world, caller);
        let is_patient = matches!(caller_id, Some(QUEEN_ANT | LARVA));
        if is_patient && is_wounded(ctx, caller) {
            let nurse = ctx.npc;
            heal(ctx, nurse, caller, NURSE_HEAL_1);
        }
    }

    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        let (ant, player) = (ctx.npc, ctx.player);
        if !raid_curse::is_too_strong_for(ctx.world, ant, player) {
            return;
        }
        let (curse, has_curse) = if ctx.is_mage_class() {
            (
                raid_curse::RAID_CURSE,
                abnormal::is_muted(ctx.world, player),
            )
        } else {
            let is_paralyzed = abnormal::is_blocked_from_actions(ctx.world, player);
            (raid_curse::RAID_CURSE2, is_paralyzed)
        };
        if !has_curse && ctx.roll(4) == 0 {
            ctx.cast_visual_at(ant, player, curse, 1, 300);
            raid_curse::apply_curse(ctx.world, ant, player, curse);
        }
        ai::stop_hating(ctx.world, ant, player);
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let ant = ctx.npc;
        match ctx.npc_id {
            QUEEN_ANT => {
                for timer in ["action", "heal", "DISTANCE_CHECK"] {
                    ctx.cancel_script_timer(timer, ant, 0);
                }
                if let Some(larva) = ctx.world.queen_ant_larva.take() {
                    ctx.delete_npc_oid(larva);
                }
            }
            ROYAL_GUARD_ANT => {
                minions::respawn_minion_after(ctx.world, ant, ROYAL_GUARD_RESPAWN_MS);
            }
            NURSE_ANT => minions::respawn_minion_after(ctx.world, ant, NURSE_RESPAWN_MS),
            _ => {}
        }
    }
}
