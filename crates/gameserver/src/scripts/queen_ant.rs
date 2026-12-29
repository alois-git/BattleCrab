//! `ai/bosses/QueenAnt/QueenAnt`. When the queen comes and goes is handled in
//! [`crate::game_loop::grand_boss`].

use crate::game_loop::combat::death;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::bosses::common::in_boss_zone;
use crate::game_loop::npc::bosses::raid_curse;
use crate::game_loop::npc::{self, ai, cast, minions};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::{abnormal, skill_by_id};
use crate::game_loop::space::zones::players_in_zone;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::{distance_2d, within_2d};
use crate::model::components::combat::Immobilized;
use crate::model::components::player::AdminFlags;
use crate::model::npc::Npc;
use crate::model::stats::Element;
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
const NURSE_RESPAWN_MS: i32 = 10_000;

const NURSE_HEAL_1: i32 = 4020;
const NURSE_HEAL_2: i32 = 4024;
const NURSE_HEAL_RANGE: f64 = 600.0;

/// Hits everyone around the queen.
const BRANDISH: i32 = 4017;
/// Strikes one enemy and slows them.
const STRIKE: i32 = 4018;
/// Slows and poisons the enemies around the target.
const SPRINKLE: i32 = 4019;
const STRIKE_RANGE: f64 = 500.0;
const STRIKE_CHASE_STEP_MS: u64 = 500;
const STRIKE_CHASE_TIMEOUT_TICKS: u64 = 10 * TICKS_PER_SECOND;
const STRIKE_CHASE_TIMER: &str = "strike_chase";
/// From how far the queen hears the guard ants, as on the official C4 server.
const CLAN_HELP_RANGE: f64 = 1000.0;

/// How often the queen answers a hit with a skill, in percent.
struct AnswerChances {
    far: i32,
    middle: i32,
    close: i32,
}

const QUEEN_WAS_HIT: AnswerChances = AnswerChances {
    far: 10,
    middle: 10,
    close: 5,
};
const ESCORT_WAS_HIT: AnswerChances = AnswerChances {
    far: 5,
    middle: 5,
    close: 2,
};
const GUARD_ANT_WAS_HIT: AnswerChances = AnswerChances {
    far: 3,
    middle: 3,
    close: 2,
};

/// The player the queen runs to, until she is close enough to strike them.
#[derive(bevy_ecs::component::Component)]
struct StrikeTarget {
    object_id: i32,
    timeout_tick: u64,
}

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

/// Returns whether the queen answers the hit with one of her skills.
fn answer_hit(ctx: &mut QuestCtx, queen: i32, attacker: i32, chances: &AnswerChances) -> bool {
    let Some(distance) = distance_2d(ctx.world, queen, attacker) else {
        return false;
    };
    if distance > 500.0 && ctx.roll(100) < chances.far {
        cast::stop_and_cast(ctx.world, queen, attacker, STRIKE, 1);
    } else if distance > 150.0 && ctx.roll(100) < chances.middle {
        let skill = if ctx.roll(100) < 80 { STRIKE } else { SPRINKLE };
        cast::stop_and_cast(ctx.world, queen, attacker, skill, 1);
    } else if distance < 250.0 && ctx.roll(100) < chances.close {
        cast::stop_and_cast(ctx.world, queen, queen, BRANDISH, 1);
    } else {
        return false;
    }
    true
}

fn is_fire_skill(world: &World, skill_id: i32) -> bool {
    skill_by_id(world, skill_id, 1)
        .is_some_and(|skill| skill.attribute_type == Some(Element::Fire))
}

/// The queen strikes at once, or runs to the target until she is close enough.
fn chase_and_strike(ctx: &mut QuestCtx, queen: i32, target: i32) {
    if within_2d(ctx.world, queen, target, STRIKE_RANGE) {
        cast::stop_and_cast(ctx.world, queen, target, STRIKE, 1);
        return;
    }
    let chase = StrikeTarget {
        object_id: target,
        timeout_tick: ctx.world.tick + STRIKE_CHASE_TIMEOUT_TICKS,
    };
    ctx.world.objects.add_components(&queen, chase);
    ctx.start_script_timer(STRIKE_CHASE_TIMER, STRIKE_CHASE_STEP_MS, queen, 0, true);
}

fn continue_strike_chase(ctx: &mut QuestCtx) {
    let queen = ctx.npc;
    let chase = ctx.world.objects.get_component::<StrikeTarget>(&queen);
    let target = chase
        .filter(|chase| ctx.world.tick < chase.timeout_tick)
        .map(|chase| chase.object_id)
        .filter(|&target| !is_dead(ctx.world, target));
    let target_place = target
        .and_then(|target| ctx.object_pos(target))
        .filter(|&place| is_in_nest(ctx.world, place));
    let (Some(target), Some((x, y, z))) = (target, target_place) else {
        ctx.cancel_script_timer(STRIKE_CHASE_TIMER, queen, 0);
        return;
    };
    if within_2d(ctx.world, queen, target, STRIKE_RANGE) {
        ctx.cancel_script_timer(STRIKE_CHASE_TIMER, queen, 0);
        cast::stop_and_cast(ctx.world, queen, target, STRIKE, 1);
    } else {
        ai::move_npc_to(ctx.world, queen, x, y, z);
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
    fn attack_npcs(&self) -> &[i32] {
        &ANTS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &[QUEEN_ANT]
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
            STRIKE_CHASE_TIMER => continue_strike_chase(ctx),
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

    /// The skills of the queen, from the C4 script `ai_boss01_queen_ant`.
    fn on_attack(&self, ctx: &mut QuestCtx) {
        let attacker = ctx.killing_playable();
        let Some(queen) = crate::game_loop::grand_boss::find_alive(ctx.world, QUEEN_ANT) else {
            return;
        };
        match ctx.npc_id {
            QUEEN_ANT => {
                let is_hit_by_fire = ctx
                    .attack_skill_id()
                    .is_some_and(|skill_id| is_fire_skill(ctx.world, skill_id));
                let is_attacker_in_nest = ctx
                    .object_pos(attacker)
                    .is_some_and(|place| is_in_nest(ctx.world, place));
                if is_hit_by_fire && is_attacker_in_nest && ctx.roll(100) < 70 {
                    chase_and_strike(ctx, queen, attacker);
                } else if !answer_hit(ctx, queen, attacker, &QUEEN_WAS_HIT) && ctx.roll(100) == 0 {
                    ctx.broadcast_social_action(queen, 1);
                }
            }
            GUARD_ANT => {
                if within_2d(ctx.world, queen, ctx.npc, CLAN_HELP_RANGE) {
                    answer_hit(ctx, queen, attacker, &GUARD_ANT_WAS_HIT);
                }
            }
            _ => {
                answer_hit(ctx, queen, attacker, &ESCORT_WAS_HIT);
            }
        }
    }

    /// The queen strikes a player who helps the others, for example a healer.
    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let is_good = skill_by_id(ctx.world, skill_id, 1).is_some_and(|s| s.effect_point > 0);
        if is_good && !ctx.npc_is_dead() && ctx.roll(100) < 15 {
            let caster = ctx.killing_playable();
            cast::stop_and_cast(ctx.world, ctx.npc, caster, STRIKE, 1);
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
                let delay_ms = minions::guard_of_grand_boss_delay_ms();
                minions::respawn_minion_after(ctx.world, ant, delay_ms);
            }
            NURSE_ANT => minions::respawn_minion_after(ctx.world, ant, NURSE_RESPAWN_MS),
            _ => {}
        }
    }
}
