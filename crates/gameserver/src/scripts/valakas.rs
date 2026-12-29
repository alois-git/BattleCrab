//! `ai/bosses/Valakas`. Players reach his lair through
//! [`crate::scripts::valakas_teleporters`]; when he dies and comes back is
//! handled in [`crate::game_loop::grand_boss`].
//!
//! Between fights he waits, invulnerable, in a hidden place. The first player
//! to enter starts the wait; then he flies into the lair and the fight begins.

use crate::game_loop::combat::death;
use crate::game_loop::grand_boss;
use crate::game_loop::helpers::{self, is_dead};
use crate::game_loop::npc::bosses::combat::{ANTI_STRIDER, strider_needs_debuff};
use crate::game_loop::npc::bosses::common::in_boss_zone_strict;
use crate::game_loop::npc::bosses::threats::{
    Threats, danger_of_sight, degrees_from_front, is_behind, is_in_tail_reach, is_playable,
    lost_quarters, weighted_damage,
};
use crate::game_loop::npc::{self, ai, cast};
use crate::game_loop::party::command_channel;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::game_loop::upkeep::global_vars;
use crate::model::Player;
use crate::model::components::combat::Casting;
use crate::model::components::player::AdminFlags;
use crate::model::components::skills::Buffs;
use crate::network::server_packets::{
    ex_show_screen_message, play_music, social_action, special_camera,
};
use crate::scripts::mob_behaviours::add_attack_desire;
use crate::world::World;

pub(crate) const VALAKAS: i32 = 29028;
const TELEPORT_CUBE: i32 = 31759;
const REGENERATION: i32 = 4691;
const LAVA_SKIN: i32 = 4680;
const LEFT_CLAW: i32 = 4681;
const RIGHT_CLAW: i32 = 4682;
const BREATH: i32 = 4683;
const BREATH_UPWARDS: i32 = 4684;
const REAR_STRIKE: i32 = 4685;
const GET_READY_FOR_REAR_STRIKE: i32 = 4687;
const REAR_SHOCK: i32 = 4688;
const FEAR: i32 = 4689;
const METEORS: i32 = 4690;

/// Chances of his skills in percent. He rolls for one after another.
struct SkillChances {
    meteors: i32,
    fear: i32,
    rear_strike: i32,
    rear_shock: i32,
    breath: i32,
    /// Against somebody who stands above him.
    meteors_upwards: i32,
    fear_upwards: i32,
}
const CHANCES_BY_LOST_QUARTERS: [SkillChances; 4] = [
    SkillChances {
        meteors: 0,
        fear: 10,
        rear_strike: 5,
        rear_shock: 10,
        breath: 15,
        meteors_upwards: 0,
        fear_upwards: 10,
    },
    SkillChances {
        meteors: 0,
        fear: 5,
        rear_strike: 5,
        rear_shock: 10,
        breath: 15,
        meteors_upwards: 0,
        fear_upwards: 5,
    },
    SkillChances {
        meteors: 5,
        fear: 10,
        rear_strike: 10,
        rear_shock: 10,
        breath: 20,
        meteors_upwards: 5,
        fear_upwards: 10,
    },
    SkillChances {
        meteors: 20,
        fear: 15,
        rear_strike: 15,
        rear_shock: 10,
        breath: 35,
        meteors_upwards: 20,
        fear_upwards: 15,
    },
];

const MAX_TARGET_DISTANCE: f64 = 5000.0;
/// So much higher, somebody stands above him.
const HEIGHT_OF_VALAKAS: i32 = 200;
const RANGE_OF_SKILLS_AROUND_HIM: i32 = 600;
const WANDER_RANGE: i32 = 1400;
const FLIGHT_TICKS: u64 = 20 * TICKS_PER_SECOND;
const FLIGHT_REACH: f64 = 100.0;
const CHANNEL_MEMBERS_FOR_LOOT_RIGHTS: usize = 99;

const LAVASAURUS: i32 = 29029;
const MAGMA_ATTACK: i32 = 4607;
const LAVASAURUS_IDLE_CHECK_MS: u64 = 60_000;

/// The global variable with [`players_entered`], for a restart during the wait.
const PLAYERS_ENTERED_VAR: &str = "ValakasPlayersEntered";

pub(crate) mod status {
    pub(crate) const DORMANT: i32 = 0;
    pub(crate) const WAITING: i32 = 1;
    pub(crate) const FIGHTING: i32 = 2;
    pub(crate) const DEAD: i32 = 3;
}

pub(crate) const LAIR_ZONE: i32 = 12010;
const GROUND_ZONE: i32 = 13010;

const CUBE_PLACES: [(i32, i32, i32); 15] = [
    (214880, -116144, -1644),
    (213696, -116592, -1644),
    (212112, -116688, -1644),
    (211184, -115472, -1664),
    (210336, -114592, -1644),
    (211360, -113904, -1644),
    (213152, -112352, -1644),
    (214032, -113232, -1644),
    (214752, -114592, -1644),
    (209824, -115568, -1421),
    (210528, -112192, -1403),
    (213120, -111136, -1408),
    (215184, -111504, -1392),
    (215456, -117328, -1392),
    (213200, -118160, -1424),
];
/// On the ledge around the lair.
const INNER_LAVASAURUS_PLACES: [(i32, i32, i32); 86] = [
    (211936, -117568, -1264),
    (212224, -117696, -1264),
    (212484, -117860, -1264),
    (212800, -118080, -1199),
    (213124, -118088, -1280),
    (213424, -118160, -1264),
    (213732, -118192, -1248),
    (214656, -117792, -1183),
    (214916, -117552, -1264),
    (215104, -117344, -1280),
    (215364, -117248, -1264),
    (215440, -117072, -1248),
    (215512, -116868, -1264),
    (215560, -116736, -1264),
    (215684, -116616, -1232),
    (215824, -116464, -1199),
    (215956, -116304, -1199),
    (216048, -116128, -1240),
    (216112, -115904, -1228),
    (214000, -118240, -1251),
    (214160, -118240, -1248),
    (216208, -115680, -1252),
    (216288, -115440, -1232),
    (216288, -115120, -1244),
    (216352, -114816, -1199),
    (216328, -114472, -1199),
    (216288, -114128, -1199),
    (216248, -113760, -1256),
    (216172, -113476, -1244),
    (216144, -113232, -1254),
    (215904, -113088, -1228),
    (215840, -112688, -1248),
    (215728, -112384, -1199),
    (215480, -112288, -1248),
    (215260, -112192, -1264),
    (215184, -111920, -1261),
    (214896, -111712, -1264),
    (214640, -111520, -1199),
    (214400, -111472, -1392),
    (214176, -111408, -1264),
    (213944, -111360, -1248),
    (213728, -111216, -1264),
    (213464, -111160, -1264),
    (213288, -111328, -1248),
    (213132, -111504, -1264),
    (212928, -111608, -1280),
    (212680, -111632, -1264),
    (212492, -111392, -1199),
    (212240, -111264, -1258),
    (211996, -111308, -1251),
    (211744, -111412, -1248),
    (211472, -111392, -1248),
    (211272, -111512, -1232),
    (211268, -111768, -1199),
    (211296, -112048, -1280),
    (211120, -112072, -1264),
    (210868, -112184, -1276),
    (210608, -112292, -1248),
    (210200, -112576, -1280),
    (210055, -112568, -1264),
    (209880, -112924, -1312),
    (209744, -113216, -1309),
    (209528, -113404, -1312),
    (209616, -113712, -1323),
    (209656, -114044, -1328),
    (209760, -114240, -1328),
    (209880, -114472, -1312),
    (209792, -114752, -1296),
    (209728, -115008, -1296),
    (209824, -115232, -1296),
    (209948, -115504, -1280),
    (210128, -115760, -1280),
    (210228, -116064, -1248),
    (210448, -116272, -1248),
    (210660, -116416, -1248),
    (210800, -116624, -1199),
    (210588, -116772, -1199),
    (210720, -117072, -1232),
    (210912, -117248, -1216),
    (211104, -117408, -1223),
    (211252, -117552, -1227),
    (211488, -117632, -1199),
    (214256, -118240, -1248),
    (214432, -118176, -1242),
    (214640, -118064, -1183),
    (214704, -117976, -1244),
];
/// Behind the ledge.
const OUTER_LAVASAURUS_PLACES: [(i32, i32, i32); 64] = [
    (212256, -118096, -1280),
    (212576, -118272, -1280),
    (212896, -118384, -1289),
    (213200, -118400, -1296),
    (213584, -118496, -1276),
    (213872, -118448, -1264),
    (214224, -118416, -1285),
    (214480, -118416, -1270),
    (214704, -118304, -1274),
    (214960, -118048, -1264),
    (215424, -117984, -1255),
    (215264, -117568, -1264),
    (215824, -117504, -1248),
    (215600, -117648, -1255),
    (215728, -117056, -1258),
    (216000, -116752, -1248),
    (216160, -116320, -1264),
    (216384, -116000, -1264),
    (216368, -115696, -1288),
    (216512, -115312, -1284),
    (216496, -114976, -1289),
    (216496, -114560, -1242),
    (216592, -114224, -1277),
    (216464, -113984, -1289),
    (216416, -113616, -1285),
    (216352, -113216, -1280),
    (216192, -112944, -1259),
    (216112, -112560, -1280),
    (215904, -112288, -1264),
    (215680, -111936, -1248),
    (215408, -111888, -1271),
    (215440, -111488, -1258),
    (214976, -111440, -1264),
    (214672, -111136, -1280),
    (214304, -111248, -1280),
    (214032, -110848, -1264),
    (213440, -110768, -1260),
    (213760, -110640, -1240),
    (213056, -111104, -1273),
    (212672, -111008, -1264),
    (212256, -111088, -1280),
    (211920, -111168, -1287),
    (211504, -111200, -1283),
    (210912, -111536, -1264),
    (211008, -111888, -1280),
    (210528, -111728, -1275),
    (210320, -112160, -1272),
    (209888, -112048, -1291),
    (209904, -112528, -1296),
    (209536, -112880, -1328),
    (209280, -113280, -1328),
    (209296, -113696, -1344),
    (209280, -114016, -1344),
    (209360, -114272, -1338),
    (209376, -114512, -1322),
    (209376, -114752, -1306),
    (209456, -115104, -1296),
    (209296, -115520, -1264),
    (209600, -115680, -1273),
    (209600, -116048, -1264),
    (209856, -116128, -1272),
    (209648, -116352, -1264),
    (209952, -116336, -1264),
    (210112, -116416, -1264),
];
/// Where he flies to when he is hurt.
const FLIGHT_PLACES: [(i32, i32, i32); 11] = [
    (212496, -114480, -1636),
    (213360, -114144, -1636),
    (213424, -114816, -1636),
    (212560, -115264, -1636),
    (212896, -114592, -1636),
    (215488, -115216, -1648),
    (215424, -113984, -1636),
    (211792, -112112, -1636),
    (210608, -112816, -1636),
    (211520, -116816, -1636),
    (212608, -117280, -1636),
];
const HIDING_PLACE: (i32, i32, i32) = (220963, -104895, -1620);
const LAIR_EXIT: (i32, i32, i32) = (150037, -57255, -2976);
const LAIR_CENTER: (i32, i32, i32) = (212852, -114842, -1632);
/// Where he waits after a fight nobody finished.
const RESTING_PLACE: (i32, i32, i32) = (-105200, -253104, -15264);

const LAIR_EXIT_SPREAD: i32 = 150;

const MINUTE_MS: u64 = 60_000;
const WAIT_AFTER_RESTART_MS: u64 = 10 * MINUTE_MS;
const MAX_TICKS_WITHOUT_ATTACK: u64 = 15 * 60 * TICKS_PER_SECOND;
const REGEN_TICK_MS: u64 = MINUTE_MS;
const SKILL_TICK_MS: u64 = 2000;
const CUBE_LIFETIME_MS: u64 = 15 * MINUTE_MS;

/// CT_0's `SpecialCamera`: distance, yaw, pitch, turn time, (unused) range,
/// hold time, relative yaw, relative pitch, wide screen, relative angle.
type CameraShot = [i32; 10];
struct SceneStep {
    timer: &'static str,
    delay_ms: u64,
    shot: Option<CameraShot>,
}
const fn step(timer: &'static str, delay_ms: u64, shot: CameraShot) -> SceneStep {
    SceneStep {
        timer,
        delay_ms,
        shot: Some(shot),
    }
}
const ARRIVAL: [SceneStep; 10] = [
    step(
        "VALAKAS_SPAWN_1",
        1700,
        [1800, 180, -1, 1500, 15000, 10000, 0, 0, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_2",
        3200,
        [1300, 180, -5, 3000, 15000, 10000, 0, -5, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_3",
        6500,
        [500, 180, -8, 600, 15000, 10000, 0, 60, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_4",
        9400,
        [800, 180, -8, 2700, 15000, 10000, 0, 30, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_5",
        12100,
        [200, 250, 70, 0, 15000, 10000, 30, 80, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_6",
        12430,
        [1100, 250, 70, 2500, 15000, 10000, 30, 80, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_7",
        15430,
        [700, 150, 30, 0, 15000, 10000, -10, 60, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_8",
        16830,
        [1200, 150, 20, 2900, 15000, 10000, -10, 30, 1, 0],
    ),
    step(
        "VALAKAS_SPAWN_9",
        23530,
        [750, 170, -10, 3400, 15000, 4000, 10, -15, 1, 0],
    ),
    SceneStep {
        timer: "VALAKAS_SPAWN_10",
        delay_ms: 26000,
        shot: None,
    },
];
const DEATH_SHOT: CameraShot = [1200, 20, -10, 0, 10000, 13000, 0, 0, 0, 0];
const DEATH: [SceneStep; 8] = [
    step(
        "VALAKAS_DIE_1",
        300,
        [2000, 130, -1, 0, 15000, 10000, 0, 0, 1, 1],
    ),
    step(
        "VALAKAS_DIE_2",
        600,
        [1100, 210, -5, 3000, 15000, 10000, -13, 0, 1, 1],
    ),
    step(
        "VALAKAS_DIE_3",
        3800,
        [1300, 200, -8, 3000, 15000, 10000, 0, 15, 1, 1],
    ),
    step(
        "VALAKAS_DIE_4",
        8200,
        [1000, 190, 0, 500, 15000, 10000, 0, 10, 1, 1],
    ),
    step(
        "VALAKAS_DIE_5",
        8700,
        [1700, 120, 0, 2500, 15000, 10000, 12, 40, 1, 1],
    ),
    step(
        "VALAKAS_DIE_6",
        13300,
        [1700, 20, 0, 700, 15000, 10000, 10, 10, 1, 1],
    ),
    step(
        "VALAKAS_DIE_7",
        14000,
        [1700, 10, 0, 1000, 15000, 10000, 20, 70, 1, 1],
    ),
    step(
        "VALAKAS_DIE_8",
        16500,
        [1700, 10, 0, 300, 15000, 250, 20, -20, 1, 1],
    ),
];

#[derive(Debug, Default)]
pub struct ValakasState {
    last_attack_tick: u64,
    threats: Threats,
    /// The skill he uses next, and on whom. He may have to walk to them first.
    next_skill: Option<(i32, i32)>,
    flight: Option<Flight>,
    damage_from_above: f64,
    damage_from_below: f64,
    /// Until he is ready to strike back at those behind him.
    damage_from_all_sides: f64,
    damage_from_behind: f64,
    is_ready_for_rear_strike: bool,
}

#[derive(Debug, Clone, Copy)]
struct Flight {
    place: (i32, i32, i32),
    end_tick: u64,
}

/// Players let into the lair for this fight.
pub(crate) fn players_entered(world: &World) -> u32 {
    global_vars::get_i64(world, PLAYERS_ENTERED_VAR, 0).max(0) as u32
}

pub(crate) fn set_players_entered(world: &mut World, count: u32) {
    if players_entered(world) != count {
        global_vars::set(world, PLAYERS_ENTERED_VAR, count);
    }
}

fn status_of(world: &World) -> i32 {
    grand_boss::status(world, VALAKAS).unwrap_or(status::DEAD)
}

fn after(ctx: &mut QuestCtx, timer: &str, delay_ms: u64, npc: i32) {
    ctx.start_script_timer(timer, delay_ms, npc, 0, false);
}

fn every(ctx: &mut QuestCtx, timer: &str, period_ms: u64, npc: i32) {
    ctx.start_script_timer(timer, period_ms, npc, 0, true);
}

fn show_to_lair(world: &World, packet: &[u8]) {
    broadcast_to_zone(world, LAIR_ZONE, packet);
}

fn show_camera(world: &World, valakas: i32, shot: CameraShot) {
    let [
        distance,
        yaw,
        pitch,
        turn_ms,
        range,
        hold_ms,
        rel_yaw,
        rel_pitch,
        wide,
        rel_angle,
    ] = shot;
    let packet = special_camera(
        valakas, distance, yaw, pitch, turn_ms, range, hold_ms, rel_yaw, rel_pitch, wide,
        rel_angle, 0,
    );
    show_to_lair(world, &packet);
}

fn set_invul(world: &mut World, oid: i32, invul: bool) {
    helpers::update_admin_flags(world, oid, |flags| flags.invul = invul);
}

fn is_invul(world: &World, oid: i32) -> bool {
    let flags = world.objects.get_component::<AdminFlags>(&oid);
    flags.is_some_and(|flags| flags.invul)
}

fn set_idle(world: &mut World, oid: i32) {
    ai::stop_npc(world, oid);
    ai::set_active_intention(world, oid);
}

fn script_ctx(world: &mut World, npc: i32) -> Option<QuestCtx<'_>> {
    QuestCtx::for_npc(world, npc, Valakas.name())
}

fn throw_out(world: &mut World, player: i32) {
    let (x, y, z) = LAIR_EXIT;
    let (x, y) = (
        x + world.roll(LAIR_EXIT_SPREAD),
        y + world.roll(LAIR_EXIT_SPREAD),
    );
    death::teleport_player(world, player, x, y, z);
}

fn oust_all_players(world: &mut World) {
    for player in players_in_zone(world, LAIR_ZONE) {
        throw_out(world, player);
    }
}

/// He came back or the server started. CT_0's constructor and `onSpawn`.
pub(crate) fn on_boss_spawned(world: &mut World, valakas: i32) {
    let status = status_of(world);
    world.valakas = ValakasState::default();
    if status == status::DORMANT {
        set_players_entered(world, 0);
    }
    let Some(mut ctx) = script_ctx(world, valakas) else {
        return;
    };
    ctx.set_npc_can_return_to_spawn_point(valakas, false);
    npc::spawn_scripts::disable_random_walk(ctx.world, valakas);
    ctx.npc_set_running(valakas);
    if status == status::FIGHTING {
        ctx.world.valakas.last_attack_tick = ctx.world.tick;
        every(&mut ctx, "VALAKAS_REGEN_TICK", REGEN_TICK_MS, valakas);
        every(&mut ctx, "VALAKAS_SKILL_TICK", SKILL_TICK_MS, valakas);
        return;
    }
    let (x, y, z) = HIDING_PLACE;
    npc::relocate_npc(ctx.world, valakas, x, y, z, 0);
    set_invul(ctx.world, valakas, true);
    set_idle(ctx.world, valakas);
    if status == status::WAITING {
        after(
            &mut ctx,
            "VALAKAS_START_ENCOUNTER",
            WAIT_AFTER_RESTART_MS,
            valakas,
        );
    }
}

/// The first player entered the lair.
pub(crate) fn start_waiting(world: &mut World) {
    let wait_ms = world.cfg.grand_boss.valakas_wait_minutes.max(0) as u64 * MINUTE_MS;
    let valakas = grand_boss::find_spawned(world, VALAKAS).unwrap_or(0);
    if let Some(mut ctx) = script_ctx(world, valakas) {
        after(&mut ctx, "VALAKAS_START_ENCOUNTER", wait_ms, valakas);
    }
    grand_boss::set_status(world, VALAKAS, status::WAITING);
}

pub(crate) fn is_lair_open(world: &World) -> bool {
    matches!(status_of(world), status::DORMANT | status::WAITING)
}

pub(crate) fn is_waiting(world: &World) -> bool {
    status_of(world) == status::WAITING
}

pub(crate) fn is_fighting(world: &World) -> bool {
    status_of(world) == status::FIGHTING
}

fn start_encounter(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    ctx.world.valakas.last_attack_tick = ctx.world.tick;
    let (x, y, z) = LAIR_CENTER;
    npc::relocate_npc(ctx.world, valakas, x, y, z, 0);
    after(ctx, "VALAKAS_BROADCAST_SPAWN", 100, valakas);
    for step in &ARRIVAL {
        after(ctx, step.timer, step.delay_ms, valakas);
    }
}

fn start_fight(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    grand_boss::set_status(ctx.world, VALAKAS, status::FIGHTING);
    grand_boss::store_place_and_health(ctx.world, VALAKAS);
    set_invul(ctx.world, valakas, false);
    ctx.world.valakas.last_attack_tick = ctx.world.tick;
    let players = players_in_zone(ctx.world, LAIR_ZONE);
    command_channel::grant_loot_rights_in_lair(
        ctx.world,
        valakas,
        &players,
        CHANNEL_MEMBERS_FOR_LOOT_RIGHTS,
    );
    every(ctx, "VALAKAS_REGEN_TICK", REGEN_TICK_MS, valakas);
    every(ctx, "VALAKAS_SKILL_TICK", SKILL_TICK_MS, valakas);
    if !ctx.world.cfg.grand_boss.valakas_recognizes_hero {
        return;
    }
    let hero = players.into_iter().find_map(|oid| {
        let player = ctx.world.objects.get_component::<Player>(&oid)?;
        player.is_hero.then(|| player.name.clone())
    });
    if let Some(name) = hero {
        let threat = format!("{name}!!!! You cannot hope to defeat me with your meager strength.");
        show_to_lair(ctx.world, &ex_show_screen_message(&threat, 2, 4000));
    }
}

fn regen_level(world: &World, valakas: i32) -> i32 {
    let buffs = world.objects.get_component::<Buffs>(&valakas);
    let buff = buffs.and_then(|buffs| buffs.0.iter().find(|b| b.skill_id == REGENERATION));
    buff.map_or(0, |buff| buff.skill_level)
}

fn regenerate(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    let idle_ticks = ctx
        .world
        .tick
        .saturating_sub(ctx.world.valakas.last_attack_tick);
    if status_of(ctx.world) == status::FIGHTING && idle_ticks > MAX_TICKS_WITHOUT_ATTACK {
        give_up_fight(ctx);
        return;
    }
    let current = regen_level(ctx.world, valakas);
    let wanted = lost_quarters(ctx) as i32 + 1;
    if current != wanted {
        ai::stop_npc(ctx.world, valakas);
        cast::do_cast(ctx.world, valakas, Some(valakas), REGENERATION, wanted);
    }
}

/// Fifteen minutes without an attack. He keeps his wounds.
fn give_up_fight(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    set_idle(ctx.world, valakas);
    let (x, y, z) = RESTING_PLACE;
    npc::relocate_npc(ctx.world, valakas, x, y, z, 0);
    grand_boss::set_status(ctx.world, VALAKAS, status::DORMANT);
    grand_boss::store_place_and_health(ctx.world, VALAKAS);
    oust_all_players(ctx.world);
    ctx.cancel_script_timer("VALAKAS_REGEN_TICK", valakas, 0);
    ctx.cancel_script_timer("VALAKAS_SKILL_TICK", valakas, 0);
    set_players_entered(ctx.world, 0);
    ctx.world.valakas = ValakasState::default();
}

fn remember_threat(ctx: &mut QuestCtx, creature: i32, danger: i64) {
    let hate = danger + i64::from(ctx.roll(3000));
    let threats = &mut ctx.world.valakas.threats;
    threats.remember(creature, hate, danger + 1000);
}

fn pick_target(ctx: &mut QuestCtx) -> Option<i32> {
    let mut threats = ctx.world.valakas.threats;
    let target = threats.next_target(ctx.world, ctx.npc, MAX_TARGET_DISTANCE);
    ctx.world.valakas.threats = threats;
    target
}

fn is_above(ctx: &QuestCtx, target: i32) -> bool {
    let height = |oid| ctx.object_pos(oid).map_or(0, |(_, _, z)| z);
    height(target) >= height(ctx.npc) + HEIGHT_OF_VALAKAS
}

fn pick_skill(ctx: &QuestCtx, target: i32) -> i32 {
    let valakas = ctx.npc;
    let chances = &CHANCES_BY_LOST_QUARTERS[lost_quarters(ctx)];
    if is_above(ctx, target) {
        return if ctx.roll(100) < chances.meteors_upwards {
            METEORS
        } else if ctx.roll(100) < chances.fear_upwards {
            FEAR
        } else {
            BREATH_UPWARDS
        };
    }
    let is_in_tail_reach = is_in_tail_reach(ctx.world, valakas, target);
    let can_strike_back = is_in_tail_reach && ctx.world.valakas.is_ready_for_rear_strike;
    let direction = degrees_from_front(ctx.world, valakas, target);
    if ctx.roll(100) < chances.meteors {
        METEORS
    } else if ctx.roll(100) < chances.fear {
        FEAR
    } else if ctx.roll(100) < chances.rear_strike && can_strike_back {
        REAR_STRIKE
    } else if ctx.roll(100) < chances.rear_shock && is_in_tail_reach {
        REAR_SHOCK
    } else if ctx.roll(100) < chances.breath {
        BREATH
    } else if direction > 0.0 && direction <= 180.0 {
        RIGHT_CLAW
    } else {
        LEFT_CLAW
    }
}

fn act(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    if status_of(ctx.world) != status::FIGHTING
        || is_dead(ctx.world, valakas)
        || is_invul(ctx.world, valakas)
        || ctx.world.objects.has_component::<Casting>(&valakas)
        || is_in_flight(ctx)
    {
        return;
    }
    let planned = ctx.world.valakas.next_skill.take();
    let still_possible = planned.filter(|&(_, target)| {
        !is_dead(ctx.world, target)
            && crate::geo::distance::within_3d(ctx.world, valakas, target, MAX_TARGET_DISTANCE)
    });
    let next = still_possible.or_else(|| {
        let target = pick_target(ctx)?;
        Some((pick_skill(ctx, target), target))
    });
    match next {
        Some((skill_id, target)) => cast_or_come_nearer(ctx, skill_id, target),
        None => wander(ctx),
    }
}

fn wander(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    if ctx.roll(10) == 0
        && let Some((x, y, z)) = ctx.object_pos(valakas)
    {
        let dx = ctx.roll_range(-WANDER_RANGE, WANDER_RANGE);
        let dy = ctx.roll_range(-WANDER_RANGE, WANDER_RANGE);
        ctx.npc_move_to(valakas, x + dx, y + dy, z);
    }
}

fn cast_or_come_nearer(ctx: &mut QuestCtx, skill_id: i32, target: i32) {
    let valakas = ctx.npc;
    let skill_range = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, 1)
        .map(|skill| skill.cast_range)
        .filter(|&range| range > 0)
        .unwrap_or(RANGE_OF_SKILLS_AROUND_HIM);
    let in_range = crate::geo::distance::within_3d_collision(
        ctx.world,
        valakas,
        target,
        f64::from(skill_range),
    );
    if in_range {
        set_idle(ctx.world, valakas);
        cast::do_cast(ctx.world, valakas, Some(target), skill_id, 1);
    } else if let Some((x, y, z)) = ctx.object_pos(target) {
        ctx.world.valakas.next_skill = Some((skill_id, target));
        ctx.npc_move_to(valakas, x, y, z);
    }
}

/// Goes on with the flight. When it is over he makes his skin harder.
fn is_in_flight(ctx: &mut QuestCtx) -> bool {
    let valakas = ctx.npc;
    let Some(Flight { place, end_tick }) = ctx.world.valakas.flight else {
        return false;
    };
    let (x, y, z) = place;
    let has_arrived = ctx.object_pos(valakas).is_some_and(|(at_x, at_y, _)| {
        f64::from(at_x - x).hypot(f64::from(at_y - y)) <= FLIGHT_REACH
    });
    if has_arrived || ctx.world.tick >= end_tick {
        ctx.world.valakas.flight = None;
        set_idle(ctx.world, valakas);
        cast::do_cast(ctx.world, valakas, Some(valakas), LAVA_SKIN, 1);
    } else {
        ctx.npc_move_to(valakas, x, y, z);
    }
    true
}

fn squared_distance((x, y, z): (i32, i32, i32), (to_x, to_y, to_z): (i32, i32, i32)) -> i64 {
    [to_x - x, to_y - y, to_z - z]
        .map(|difference| i64::from(difference).pow(2))
        .iter()
        .sum()
}

fn nearest_places<const N: usize>(
    places: &[(i32, i32, i32)],
    from: (i32, i32, i32),
) -> [(i32, i32, i32); N] {
    let mut sorted = places.to_vec();
    sorted.sort_by_key(|&place| squared_distance(place, from));
    std::array::from_fn(|index| sorted[index])
}

/// After losing three to five percent of his health he flies to another place,
/// sooner when most of the damage comes from above.
fn count_damage_until_flight(ctx: &mut QuestCtx, from_above: bool, damage: f64) {
    let valakas = ctx.npc;
    if ctx.world.valakas.flight.is_some() {
        return;
    }
    let state = &mut ctx.world.valakas;
    if from_above {
        state.damage_from_above += damage;
    } else {
        state.damage_from_below += damage;
    }
    let (above, below) = (state.damage_from_above, state.damage_from_below);
    let lost_percent = ((above + below) * 100.0 / ctx.npc_max_hp(valakas)).floor();
    let is_time = lost_percent > 5.0 || (lost_percent > 3.0 && above > below * 2.0);
    let Some(place) = ctx.object_pos(valakas).filter(|_| is_time) else {
        return;
    };
    let nearest: [_; 3] = nearest_places(&FLIGHT_PLACES, place);
    let mut choice = ctx.roll(3);
    if choice == 2 {
        choice = ctx.roll(3);
    }
    let state = &mut ctx.world.valakas;
    (state.damage_from_above, state.damage_from_below) = (0.0, 0.0);
    state.next_skill = None;
    state.flight = Some(Flight {
        place: nearest[choice as usize],
        end_tick: ctx.world.tick + FLIGHT_TICKS,
    });
    ai::clear_aggro(ctx.world, valakas);
}

/// When most of the damage comes from behind he gets ready to strike back.
fn count_damage_from_behind(ctx: &mut QuestCtx, attacker: i32, damage: f64) {
    let valakas = ctx.npc;
    if ctx.world.valakas.is_ready_for_rear_strike {
        return;
    }
    let is_behind = is_behind(ctx.world, valakas, attacker, 30.0);
    let state = &mut ctx.world.valakas;
    state.damage_from_all_sides += damage;
    if is_behind {
        state.damage_from_behind += damage;
    }
    let (all, behind) = (state.damage_from_all_sides, state.damage_from_behind);
    let lost_percent = (all * 100.0 / ctx.npc_max_hp(valakas)).floor();
    if lost_percent > 1.0 && behind > all - behind {
        let state = &mut ctx.world.valakas;
        state.is_ready_for_rear_strike = true;
        state.next_skill = Some((GET_READY_FOR_REAR_STRIKE, valakas));
    }
}

/// Two in a hundred hits from above bring one or two Lavasauruses on the ledge
/// and as many behind it, next to the attacker.
fn call_lavasauruses(ctx: &mut QuestCtx, attacker: i32) {
    if ctx.roll(100) >= 2 {
        return;
    }
    let Some(attacker_place) = ctx.object_pos(attacker) else {
        return;
    };
    let places: [&[(i32, i32, i32)]; 2] = [&INNER_LAVASAURUS_PLACES, &OUTER_LAVASAURUS_PLACES];
    for places in places {
        let [nearest, second] = nearest_places(places, attacker_place);
        spawn_lavasaurus(ctx, nearest, attacker);
        if ctx.roll(100) < 50 {
            spawn_lavasaurus(ctx, second, attacker);
        }
    }
}

fn spawn_lavasaurus(ctx: &mut QuestCtx, (x, y, z): (i32, i32, i32), attacker: i32) {
    if let Some(lavasaurus) = ctx.add_spawn(LAVASAURUS, x, y, z, 0, false, 0) {
        add_attack_desire(ctx, lavasaurus, attacker);
        cast::do_cast(ctx.world, lavasaurus, Some(attacker), MAGMA_ATTACK, 1);
        after(ctx, "LAVASAURUS_IDLE", LAVASAURUS_IDLE_CHECK_MS, lavasaurus);
    }
}

fn remove_idle_lavasaurus(ctx: &mut QuestCtx) {
    let lavasaurus = ctx.npc;
    if ctx.npc_is_attacking(lavasaurus) {
        after(ctx, "LAVASAURUS_IDLE", LAVASAURUS_IDLE_CHECK_MS, lavasaurus);
    } else {
        ctx.delete_npc_oid(lavasaurus);
    }
}

fn on_killed(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    ctx.cancel_script_timer("VALAKAS_REGEN_TICK", valakas, 0);
    ctx.cancel_script_timer("VALAKAS_SKILL_TICK", valakas, 0);
    show_to_lair(ctx.world, &play_music("B03_D"));
    show_camera(ctx.world, valakas, DEATH_SHOT);
    for step in &DEATH {
        after(ctx, step.timer, step.delay_ms, valakas);
    }
    // The status and the time he comes back: `grand_boss::on_grand_boss_killed`.
}

fn leave_scene(ctx: &mut QuestCtx) {
    for &(x, y, z) in &CUBE_PLACES {
        ctx.add_spawn(TELEPORT_CUBE, x, y, z, 0, false, CUBE_LIFETIME_MS);
    }
    after(ctx, "VALAKAS_REMOVE_PLAYERS", CUBE_LIFETIME_MS, 0);
}

pub struct Valakas;

impl QuestScript for Valakas {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Valakas"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Valakas"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[VALAKAS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[VALAKAS]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[VALAKAS]
    }

    fn creature_see_npcs(&self) -> &[i32] {
        &[VALAKAS]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let valakas = ctx.npc;
        if valakas == 0 {
            if name == "VALAKAS_REMOVE_PLAYERS" {
                oust_all_players(ctx.world);
            }
            return;
        }
        match name {
            "VALAKAS_START_ENCOUNTER" => start_encounter(ctx),
            "VALAKAS_REGEN_TICK" => regenerate(ctx),
            "VALAKAS_SKILL_TICK" | "VALAKAS_NEXT_SKILL" => act(ctx),
            "LAVASAURUS_IDLE" => remove_idle_lavasaurus(ctx),
            "VALAKAS_BROADCAST_SPAWN" => {
                show_to_lair(ctx.world, &play_music("BS03_A"));
                show_to_lair(ctx.world, &social_action(valakas, 3));
            }
            "VALAKAS_SPAWN_10" => start_fight(ctx),
            _ => {
                let steps = ARRIVAL.iter().chain(&DEATH);
                let Some(step) = steps.into_iter().find(|step| step.timer == name) else {
                    return;
                };
                if let Some(shot) = step.shot {
                    show_camera(ctx.world, valakas, shot);
                }
                if name == "VALAKAS_DIE_8" {
                    leave_scene(ctx);
                }
            }
        }
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        let valakas = ctx.npc;
        after(ctx, "VALAKAS_NEXT_SKILL", 1000, valakas);
        if !in_boss_zone_strict(ctx.world, GROUND_ZONE, valakas) {
            let (x, y, z) = LAIR_CENTER;
            npc::relocate_npc(ctx.world, valakas, x, y, z, 0);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let (valakas, attacker) = (ctx.npc, ctx.player);
        if attacker == 0 {
            return;
        }
        if !in_boss_zone_strict(ctx.world, LAIR_ZONE, attacker) {
            throw_out(ctx.world, attacker);
            return;
        }
        if is_invul(ctx.world, valakas) {
            return;
        }
        if status_of(ctx.world) != status::FIGHTING {
            throw_out(ctx.world, attacker);
            return;
        }
        if strider_needs_debuff(ctx.world, attacker) {
            cast::do_cast(ctx.world, valakas, Some(attacker), ANTI_STRIDER, 1);
        }
        ctx.world.valakas.last_attack_tick = ctx.world.tick;
        let damage = f64::from(ctx.attack_damage());
        let from_above = is_above(ctx, attacker);
        if from_above {
            call_lavasauruses(ctx, attacker);
        }
        count_damage_until_flight(ctx, from_above, damage);
        if !from_above {
            count_damage_from_behind(ctx, attacker, damage);
        }
        let danger = weighted_damage(ctx);
        remember_threat(ctx, attacker, danger);
        act(ctx);
    }

    /// Whoever he sees can become his next target, above all a healer. He also
    /// remembers those he sees while he arrives.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        if is_playable(ctx.world, creature) && status_of(ctx.world) != status::DORMANT {
            let danger = danger_of_sight(ctx);
            remember_threat(ctx, creature, danger);
            act(ctx);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        on_killed(ctx);
    }
}
