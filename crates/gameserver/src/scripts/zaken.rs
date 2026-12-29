//! `ai/bosses/Zaken/Zaken`. When Zaken comes and goes is handled in
//! [`crate::game_loop::grand_boss`].

use std::collections::HashMap;

use crate::game_loop::combat::death;
use crate::game_loop::grand_boss;
use crate::game_loop::npc::bosses::common::in_boss_zone;
use crate::game_loop::npc::{self, ai, cast, doors, minions};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::abnormal::has_buff;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::upkeep::game_time::game_time_minutes;
use crate::geo::distance::{distance_2d_xy, distance_3d, within_2d};
use crate::model::Player;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::world::World;

pub(crate) const ZAKEN: i32 = 29022;
const DOLL_BLADER: i32 = 29023;
const VALE_MASTER: i32 = 29024;
const ZOMBIE_CAPTAIN: i32 = 29026;
const ZOMBIE: i32 = 29027;

pub(crate) const ZAKEN_SPAWN: (i32, i32, i32) = (55312, 219168, -3223);
const ZAKEN_ZONE: i32 = 12016;
const ZAKEN_DOOR: i32 = 21240006;

const SCATTER_ENEMY: i32 = 4216;
const SCATTER_ENEMIES: i32 = 4217;
const ABSORB_HP_MP: i32 = 4218;
const HOLD: i32 = 4219;
const DUAL_SWORD_ATTACK: i32 = 4220;
const DUAL_SWORD_RANGE_ATTACK: i32 = 4221;
const INSTANT_MOVE: i32 = 4222;
const FACE_OF_DAY: i32 = 4223;
const FACE_OF_NIGHT: i32 = 4224;
const NIGHT_REGENERATION: i32 = 4227;
const CANCEL_REGENERATION: i32 = 4242;
const HINDER_STRIDER: i32 = 4258;

const FIRST_DAY_HOUR: i32 = 5;
const FIRST_CHECK_MS: u64 = 1000;
const CHECK_MS: u64 = 30_000;
const MINION_WAVE_MS: u64 = 1700;
const MAX_CHECKS_ON_ONE_TARGET: i32 = 5;
const FAR_AWAY: f64 = 1500.0;
const SCATTER_RANGE: f64 = 250.0;
const SAME_DECK_HEIGHT: i32 = 100;
/// At night Zaken comes to a member of his crew who is hurt less than this, in
/// one of so many hits.
const LIGHT_DAMAGE: f64 = 10.0;
const HITS_PER_VISIT: i32 = 450;
const MAX_NEARBY_PLAYERS: usize = 5;
const ROOM_SIZE: i32 = 650;
const FULL_TURN: i32 = 65536;

const ROOMS: [(i32, i32, i32); 15] = [
    (53950, 219860, -3488),
    (55980, 219820, -3488),
    (54950, 218790, -3488),
    (55970, 217770, -3488),
    (53930, 217760, -3488),
    (55970, 217770, -3216),
    (55980, 219920, -3216),
    (54960, 218790, -3216),
    (53950, 219860, -3216),
    (53930, 217760, -3216),
    (55970, 217770, -2944),
    (55980, 219920, -2944),
    (54960, 218790, -2944),
    (53950, 219860, -2944),
    (53930, 217760, -2944),
];

/// The crew comes in seven waves. The first four appear in random rooms.
const RANDOM_WAVES: [(i32, usize); 4] = [
    (ZOMBIE_CAPTAIN, 1),
    (DOLL_BLADER, 1),
    (VALE_MASTER, 2),
    (ZOMBIE, 5),
];
const LOWER_DECK: [(i32, i32, i32, i32); 28] = [
    (DOLL_BLADER, 52675, 219371, -3290),
    (DOLL_BLADER, 52687, 219596, -3368),
    (DOLL_BLADER, 52672, 219740, -3418),
    (ZOMBIE, 52857, 219992, -3488),
    (ZOMBIE_CAPTAIN, 52959, 219997, -3488),
    (VALE_MASTER, 53381, 220151, -3488),
    (ZOMBIE_CAPTAIN, 54236, 220948, -3488),
    (ZOMBIE, 54885, 220144, -3488),
    (ZOMBIE, 55264, 219860, -3488),
    (ZOMBIE_CAPTAIN, 55399, 220263, -3488),
    (ZOMBIE, 55679, 220129, -3488),
    (VALE_MASTER, 56276, 220783, -3488),
    (VALE_MASTER, 57173, 220234, -3488),
    (ZOMBIE, 56267, 218826, -3488),
    (DOLL_BLADER, 56294, 219482, -3488),
    (ZOMBIE_CAPTAIN, 56094, 219113, -3488),
    (DOLL_BLADER, 56364, 218967, -3488),
    (ZOMBIE, 57113, 218079, -3488),
    (DOLL_BLADER, 56186, 217153, -3488),
    (ZOMBIE, 55440, 218081, -3488),
    (ZOMBIE_CAPTAIN, 55202, 217940, -3488),
    (ZOMBIE, 55225, 218236, -3488),
    (ZOMBIE, 54973, 218075, -3488),
    (ZOMBIE_CAPTAIN, 53412, 218077, -3488),
    (VALE_MASTER, 54226, 218797, -3488),
    (VALE_MASTER, 54394, 219067, -3488),
    (ZOMBIE, 54139, 219253, -3488),
    (DOLL_BLADER, 54262, 219480, -3488),
];
const MIDDLE_DECK: [(i32, i32, i32, i32); 28] = [
    (ZOMBIE, 53412, 218077, -3488),
    (VALE_MASTER, 54413, 217132, -3488),
    (DOLL_BLADER, 54841, 217132, -3488),
    (DOLL_BLADER, 55372, 217128, -3343),
    (DOLL_BLADER, 55893, 217122, -3488),
    (ZOMBIE_CAPTAIN, 56282, 217237, -3216),
    (VALE_MASTER, 56963, 218080, -3216),
    (ZOMBIE, 56267, 218826, -3216),
    (DOLL_BLADER, 56294, 219482, -3216),
    (ZOMBIE_CAPTAIN, 56094, 219113, -3216),
    (DOLL_BLADER, 56364, 218967, -3216),
    (VALE_MASTER, 56276, 220783, -3216),
    (VALE_MASTER, 57173, 220234, -3216),
    (ZOMBIE, 54885, 220144, -3216),
    (ZOMBIE, 55264, 219860, -3216),
    (ZOMBIE_CAPTAIN, 55399, 220263, -3216),
    (ZOMBIE, 55679, 220129, -3216),
    (ZOMBIE_CAPTAIN, 54236, 220948, -3216),
    (ZOMBIE_CAPTAIN, 54464, 219095, -3216),
    (VALE_MASTER, 54226, 218797, -3216),
    (VALE_MASTER, 54394, 219067, -3216),
    (ZOMBIE, 54139, 219253, -3216),
    (DOLL_BLADER, 54262, 219480, -3216),
    (ZOMBIE_CAPTAIN, 53412, 218077, -3216),
    (ZOMBIE, 55440, 218081, -3216),
    (ZOMBIE_CAPTAIN, 55202, 217940, -3216),
    (ZOMBIE, 55225, 218236, -3216),
    (ZOMBIE, 54973, 218075, -3216),
];
const UPPER_DECK: [(i32, i32, i32, i32); 29] = [
    (ZOMBIE, 54228, 217504, -3216),
    (VALE_MASTER, 54181, 217168, -3216),
    (DOLL_BLADER, 54714, 217123, -3168),
    (DOLL_BLADER, 55298, 217127, -3073),
    (DOLL_BLADER, 55787, 217130, -2993),
    (ZOMBIE_CAPTAIN, 56284, 217216, -2944),
    (VALE_MASTER, 56963, 218080, -2944),
    (ZOMBIE, 56267, 218826, -2944),
    (DOLL_BLADER, 56294, 219482, -2944),
    (ZOMBIE_CAPTAIN, 56094, 219113, -2944),
    (DOLL_BLADER, 56364, 218967, -2944),
    (VALE_MASTER, 56276, 220783, -2944),
    (VALE_MASTER, 57173, 220234, -2944),
    (ZOMBIE, 54885, 220144, -2944),
    (ZOMBIE, 55264, 219860, -2944),
    (ZOMBIE_CAPTAIN, 55399, 220263, -2944),
    (ZOMBIE, 55679, 220129, -2944),
    (ZOMBIE_CAPTAIN, 54236, 220948, -2944),
    (ZOMBIE_CAPTAIN, 54464, 219095, -2944),
    (VALE_MASTER, 54226, 218797, -2944),
    (VALE_MASTER, 54394, 219067, -2944),
    (ZOMBIE, 54139, 219253, -2944),
    (DOLL_BLADER, 54262, 219480, -2944),
    (ZOMBIE_CAPTAIN, 53412, 218077, -2944),
    (ZOMBIE_CAPTAIN, 54280, 217200, -2944),
    (ZOMBIE, 55440, 218081, -2944),
    (ZOMBIE_CAPTAIN, 55202, 217940, -2944),
    (ZOMBIE, 55225, 218236, -2944),
    (ZOMBIE, 54973, 218075, -2944),
];
const DECK_WAVES: [&[(i32, i32, i32, i32)]; 3] = [&LOWER_DECK, &MIDDLE_DECK, &UPPER_DECK];

#[derive(Debug, Clone, Copy)]
struct DeadMinion {
    npc_id: i32,
    place: (i32, i32, i32),
    heading: i32,
}

#[derive(Debug, Default)]
pub struct ZakenState {
    zaken: Option<i32>,
    next_wave: usize,
    crew: Vec<i32>,
    dead_minions: HashMap<i32, DeadMinion>,
    /// Where Zaken moves to, or where he was at the last check.
    destination: (i32, i32, i32),
    nearby_players: Vec<i32>,
    target: Option<i32>,
    checks_on_target: i32,
    /// By day, Zaken moves away at 3/4, 2/4 and 1/4 of his health.
    quarters_left: i32,
}

/// `spawnBoss`.
pub(crate) fn on_boss_spawned(world: &mut World, zaken: i32) {
    world.zaken = ZakenState {
        zaken: Some(zaken),
        destination: pos_of(world, zaken).unwrap_or(ZAKEN_SPAWN),
        quarters_left: 3,
        ..Default::default()
    };
    let is_aboard = in_boss_zone(world, ZAKEN_ZONE, zaken);
    let Some(mut ctx) = QuestCtx::for_npc(world, zaken, Zaken.name()) else {
        return;
    };
    if is_aboard {
        ctx.start_script_timer("minion_waves", MINION_WAVE_MS, zaken, 0, true);
    }
    ctx.start_script_timer("check", FIRST_CHECK_MS, zaken, 0, false);
}

pub(crate) fn on_day_night_change(world: &mut World, is_night: bool) {
    if is_night {
        doors::open_door_by_id(world, ZAKEN_DOOR);
    }
}

fn is_night(hour: i32) -> bool {
    hour < FIRST_DAY_HOUR
}

fn random_place(ctx: &QuestCtx) -> (i32, i32, i32) {
    let (x, y, z) = ROOMS[ctx.roll(ROOMS.len() as i32) as usize];
    (x + ctx.roll(ROOM_SIZE), y + ctx.roll(ROOM_SIZE), z)
}

fn spawn_crew_member(ctx: &mut QuestCtx, npc_id: i32, (x, y, z): (i32, i32, i32), heading: i32) {
    if let Some(member) = ctx.add_spawn(npc_id, x, y, z, heading, false, 0) {
        ctx.world.zaken.crew.push(member);
    }
}

fn spawn_next_wave(ctx: &mut QuestCtx) {
    let wave = ctx.world.zaken.next_wave;
    ctx.world.zaken.next_wave += 1;
    if let Some(&(npc_id, count)) = RANDOM_WAVES.get(wave) {
        for _ in 0..count {
            let place = random_place(ctx);
            let heading = ctx.roll(FULL_TURN);
            spawn_crew_member(ctx, npc_id, place, heading);
        }
    } else if let Some(deck) = DECK_WAVES.get(wave - RANDOM_WAVES.len()) {
        for &(npc_id, x, y, z) in deck.iter() {
            let heading = ctx.roll(FULL_TURN);
            spawn_crew_member(ctx, npc_id, (x, y, z), heading);
        }
    } else {
        let zaken = ctx.npc;
        ctx.cancel_script_timer("minion_waves", zaken, 0);
    }
}

fn most_hated(ctx: &QuestCtx) -> Option<i32> {
    ctx.world
        .objects
        .get_component::<AggroList>(&ctx.npc)
        .and_then(AggroList::most_hated)
}

fn is_attacking(ctx: &QuestCtx) -> bool {
    has_attack_intention(ctx.world, ctx.npc)
}

fn has_attack_intention(world: &World, npc: i32) -> bool {
    let ai = world.objects.get_component::<NpcAi>(&npc);
    ai.is_some_and(|ai| ai.intention == NpcIntention::Attack)
}

fn attack_most_hated(ctx: &mut QuestCtx) {
    if most_hated(ctx).is_some() {
        ai::set_attack_intention(ctx.world, ctx.npc);
    }
}

fn cast_at(ctx: &mut QuestCtx, target: i32, skill_id: i32) {
    cast::do_cast(ctx.world, ctx.npc, Some(target), skill_id, 1);
}

fn cast_on_self(ctx: &mut QuestCtx, skill_id: i32) {
    cast_at(ctx, ctx.npc, skill_id);
}

fn stay_here(ctx: &mut QuestCtx) {
    if let Some(place) = ctx.object_pos(ctx.npc) {
        ctx.world.zaken.destination = place;
    }
}

fn move_to_random_place(ctx: &mut QuestCtx) {
    ctx.world.zaken.destination = random_place(ctx);
    cast_on_self(ctx, INSTANT_MOVE);
}

fn arrive_at_destination(ctx: &mut QuestCtx) {
    let zaken = ctx.npc;
    let (x, y, z) = ctx.world.zaken.destination;
    let z = ctx.world.geo.get_height(x, y, z);
    // Or he walks back to where he was as soon as he has no enemy.
    if let Some(npc) = ctx.world.objects.get_component_mut::<Npc>(&zaken) {
        npc.spawn_loc = (x, y, z);
    }
    npc::relocate_npc(ctx.world, zaken, x, y, z, 0);
    ai::set_active_intention(ctx.world, zaken);
}

/// `TIMER_MAIN`.
pub(crate) fn check(ctx: &mut QuestCtx, hour: i32) {
    let zaken = ctx.npc;
    let has_day_face = has_buff(ctx.world, zaken, FACE_OF_DAY);
    let has_night_regeneration = has_buff(ctx.world, zaken, NIGHT_REGENERATION);
    if is_night(hour) {
        if has_day_face {
            cast_on_self(ctx, FACE_OF_NIGHT);
            stay_here(ctx);
        }
        if !has_night_regeneration {
            cast_on_self(ctx, NIGHT_REGENERATION);
        }
        if is_attacking(ctx) && has_lost_everyone(ctx) {
            ctx.world.zaken.nearby_players.clear();
            move_to_random_place(ctx);
        }
        if ctx.roll(20) == 0 {
            stay_here(ctx);
        }
        change_target_after_a_while(ctx);
    } else {
        if !has_day_face {
            cast_on_self(ctx, FACE_OF_DAY);
            ctx.world.zaken.quarters_left = 3;
        }
        if has_night_regeneration {
            cast_on_self(ctx, CANCEL_REGENERATION);
        }
    }
    if ctx.roll(40) == 0 {
        move_to_random_place(ctx);
    }
    ctx.start_script_timer("check", CHECK_MS, zaken, 0, false);
}

fn has_lost_everyone(ctx: &QuestCtx) -> bool {
    let Some(target) = most_hated(ctx) else {
        return false;
    };
    let state = &ctx.world.zaken;
    let (from_x, from_y, _) = state.destination;
    state.nearby_players.iter().chain([&target]).all(|&oid| {
        ctx.object_pos(oid)
            .is_some_and(|(x, y, _)| distance_2d_xy(x, y, from_x, from_y) > FAR_AWAY)
    })
}

fn change_target_after_a_while(ctx: &mut QuestCtx) {
    let target = most_hated(ctx);
    let is_attacking = is_attacking(ctx);
    let state = &mut ctx.world.zaken;
    if !is_attacking {
        state.target = None;
        state.checks_on_target = 0;
    } else if target.is_some() {
        if state.target != target {
            state.target = target;
            state.checks_on_target = 0;
        }
        state.checks_on_target += 1;
    }
    if state.checks_on_target > MAX_CHECKS_ON_ONE_TARGET {
        state.checks_on_target = 0;
        if let Some(target) = state.target.take() {
            ai::stop_hating(ctx.world, ctx.npc, target);
        }
        attack_most_hated(ctx);
    }
}

/// The skills Zaken uses on somebody who attacks him, comes near or casts a
/// spell near him.
fn cast_random_skill(ctx: &mut QuestCtx) {
    let (zaken, player) = (ctx.npc, ctx.player);
    let is_target = most_hated(ctx) == Some(player);
    match ctx.roll(225) {
        0 => cast_at(ctx, player, SCATTER_ENEMY),
        1 => cast_at(ctx, player, SCATTER_ENEMIES),
        2..=3 => cast_at(ctx, player, HOLD),
        4..=7 => cast_at(ctx, player, ABSORB_HP_MP),
        8..=14 if !is_target => {
            if distance_3d(ctx.world, zaken, player).is_some_and(|d| d <= 100.0) {
                cast_on_self(ctx, DUAL_SWORD_RANGE_ATTACK);
            }
        }
        _ => {}
    }
    if ctx.roll_bool() && is_target {
        cast_at(ctx, player, DUAL_SWORD_ATTACK);
    }
}

fn scatter(ctx: &mut QuestCtx, player: i32) {
    let (x, y, z) = random_place(ctx);
    death::teleport_player(ctx.world, player, x, y, z);
    ai::stop_hating(ctx.world, ctx.npc, player);
}

/// CT_0 bug, kept: the others are compared with where the first player went, so
/// they are hardly ever moved.
fn scatter_nearby_players(ctx: &mut QuestCtx) {
    let player = ctx.player;
    for other in ctx.world.zaken.nearby_players.clone() {
        let (Some((_, _, z)), Some((_, _, other_z))) =
            (ctx.object_pos(player), ctx.object_pos(other))
        else {
            continue;
        };
        if other != player
            && (other_z - z).abs() < SAME_DECK_HEIGHT
            && within_2d(ctx.world, player, other, SCATTER_RANGE)
        {
            scatter(ctx, other);
        }
    }
}

pub struct Zaken;

impl QuestScript for Zaken {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Zaken"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Zaken"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[ZAKEN, DOLL_BLADER, VALE_MASTER, ZOMBIE_CAPTAIN, ZOMBIE]
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &[ZAKEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[ZAKEN, DOLL_BLADER, VALE_MASTER, ZOMBIE_CAPTAIN, ZOMBIE]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[ZAKEN]
    }
    fn aggro_enter_npcs(&self) -> &[i32] {
        &[ZAKEN]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "check" => check(ctx, game_time_minutes() / 60),
            "minion_waves" => spawn_next_wave(ctx),
            _ => {
                let dead_minion = name
                    .strip_prefix("RESPAWN_MINION:")
                    .and_then(|oid| oid.parse().ok())
                    .and_then(|oid: i32| ctx.world.zaken.dead_minions.remove(&oid));
                if let Some(minion) = dead_minion {
                    spawn_crew_member(ctx, minion.npc_id, minion.place, minion.heading);
                }
            }
        }
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        // CT_0's script hears nothing of the skills Zaken casts on himself, so
        // there he never moves.
        if skill_id == INSTANT_MOVE {
            arrive_at_destination(ctx);
            return;
        }
        let player = ctx.player;
        if player == 0 {
            return;
        }
        match skill_id {
            SCATTER_ENEMY => scatter(ctx, player),
            SCATTER_ENEMIES => {
                scatter(ctx, player);
                scatter_nearby_players(ctx);
            }
            _ => return,
        }
        attack_most_hated(ctx);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let hour = game_time_minutes() / 60;
        if ctx.npc_id == ZAKEN {
            on_attack_at(ctx, hour);
        } else {
            on_crew_attacked_at(ctx, hour, ctx.attack_damage());
        }
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let (zaken, caster) = (ctx.npc, ctx.killing_playable());
        let effect_point = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, 1)
            .map_or(0, |skill| skill.effect_point);
        if effect_point > 0 {
            let hate = f64::from(effect_point) / ctx.npc_max_hp(zaken) * 1500.0;
            minions::add_hate(ctx.world, zaken, caster, hate);
        }
        if ctx.roll(12) == 0 {
            cast_random_skill(ctx);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_oid = ctx.npc;
        if ctx.npc_id == ZAKEN {
            ctx.cancel_script_timer("check", npc_oid, 0);
            ctx.cancel_script_timer("minion_waves", npc_oid, 0);
            let state = std::mem::take(&mut ctx.world.zaken);
            for minion in state.dead_minions.keys() {
                ctx.cancel_script_timer(&format!("RESPAWN_MINION:{minion}"), npc_oid, 0);
            }
            // CT_0 leaves the crew aboard, and the next Zaken brings a new one.
            for member in state.crew {
                ctx.delete_npc_oid(member);
            }
            return;
        }
        let (Some(zaken), Some((x, y, z, heading))) =
            (ctx.world.zaken.zaken, ctx.npc_location(npc_oid))
        else {
            return;
        };
        let minion = DeadMinion {
            npc_id: ctx.npc_id,
            place: (x, y, z),
            heading,
        };
        ctx.world.zaken.crew.retain(|&member| member != npc_oid);
        ctx.world.zaken.dead_minions.insert(npc_oid, minion);
        let delay_ms = (30 + ctx.roll(60)) as u64 * 1000;
        ctx.start_script_timer(
            &format!("RESPAWN_MINION:{npc_oid}"),
            delay_ms,
            zaken,
            0,
            false,
        );
    }

    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        let (zaken, player) = (ctx.npc, ctx.player);
        if in_boss_zone(ctx.world, ZAKEN_ZONE, zaken) {
            minions::add_hate(ctx.world, zaken, player, 200.0);
        }
        let (Some((_, _, zaken_z)), Some((_, _, z))) =
            (ctx.object_pos(zaken), ctx.object_pos(player))
        else {
            return;
        };
        if (z - zaken_z).abs() >= SAME_DECK_HEIGHT {
            return;
        }
        if ctx.world.zaken.nearby_players.len() < MAX_NEARBY_PLAYERS && ctx.roll(3) == 0 {
            ctx.world.zaken.nearby_players.push(player);
        }
        if ctx.roll(15) == 0 {
            cast_random_skill(ctx);
        }
    }
}

pub(crate) fn on_crew_attacked_at(ctx: &mut QuestCtx, hour: i32, damage: f64) {
    let Some(zaken) = ctx.world.zaken.zaken else {
        return;
    };
    let has_time = is_night(hour)
        && grand_boss::is_alive(ctx.world, ZAKEN)
        && !has_attack_intention(ctx.world, zaken);
    if !has_time || damage >= LIGHT_DAMAGE || ctx.roll(HITS_PER_VISIT) != 0 {
        return;
    }
    if let Some(place) = ctx.object_pos(ctx.npc) {
        ctx.world.zaken.destination = place;
        ai::stop_npc(ctx.world, zaken);
        cast::do_cast(ctx.world, zaken, Some(zaken), INSTANT_MOVE, 1);
    }
}

pub(crate) fn on_attack_at(ctx: &mut QuestCtx, hour: i32) {
    let (zaken, player) = (ctx.npc, ctx.player);
    let is_mounted = ctx
        .world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(Player::is_mounted);
    if is_mounted && !has_buff(ctx.world, player, HINDER_STRIDER) {
        cast_at(ctx, player, HINDER_STRIDER);
    }
    let max_hp = ctx.npc_max_hp(zaken);
    let hate = (ctx.attack_damage() / max_hp / 0.05 * 20_000.0).trunc();
    let attacker = ctx.killing_playable();
    minions::add_hate(ctx.world, zaken, attacker, hate);
    if ctx.roll(10) == 0 {
        cast_random_skill(ctx);
    }
    let quarters_left = ctx.world.zaken.quarters_left;
    if !is_night(hour) && ctx.npc_current_hp(zaken) < max_hp * f64::from(quarters_left) / 4.0 {
        ctx.world.zaken.quarters_left -= 1;
        move_to_random_place(ctx);
    }
}
