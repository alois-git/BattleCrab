//! `ai/bosses/Sailren`.
//!
//! A party leader with a Gazkh brings the party into Sailren's nest. Three
//! Velociraptors come a minute later, then a Pterosaur, a Tyrannosaurus and,
//! three minutes after it, Sailren.

use crate::game_loop::combat::death::teleport_player;
use crate::game_loop::npc::bosses::common::in_boss_zone_strict;
use crate::game_loop::npc::cast;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::{MILLIS_PER_HOUR, TICKS_PER_SECOND};
use crate::geo::distance::within_3d;
use crate::model::components::combat::Immobilized;
use crate::model::components::summons::{PetOf, ServitorOf};
use crate::network::server_packets::special_camera;
use crate::scripts::mob_behaviours::add_attack_desire;
use crate::world::World;

pub(crate) const SAILREN: i32 = 29065;
const STATUE: i32 = 32109;
const MOVIE_NPC: i32 = 32110;
const VELOCIRAPTOR: i32 = 22218;
const PTEROSAUR: i32 = 22199;
const TREX: i32 = 22215;
const TELEPORT_CUBE: i32 = 32107;
const GAZKH: i32 = 8784;
const SAILREN_PRODUCTION: i32 = 5090;

pub(crate) const NEST_ZONE: i32 = 70049;
const LAIR_CENTER: (i32, i32, i32) = (27549, -6638, -2008);
const DINOSAUR_PLACE: (i32, i32, i32) = (27313, -6766, -1975);
const VELOCIRAPTOR_SPREAD: i32 = 150;
const CUBE_PLACE: (i32, i32, i32) = (27644, -6638, -2008);
const EXITS: [(i32, i32, i32); 2] = [(23575, -7727, -1272), (23421, -8167, -1326)];
const EXIT_SPREAD: i32 = 100;
const ENTRY_RANGE: f64 = 1000.0;
const VELOCIRAPTORS_PER_WAVE: u32 = 3;

pub(crate) const RESPAWN_VAR: &str = "SailrenRespawn";
const FIGHT_TIME_LIMIT_MS: u64 = 3_200_000;
const TICKS_WITHOUT_ATTACK_LIMIT: u64 = 600 * TICKS_PER_SECOND;
const INACTIVITY_CHECK_MS: u64 = 120_000;
const FIRST_WAVE_DELAY_MS: u64 = 60_000;
const TREX_TO_SAILREN_MS: u64 = 180_000;
const CUBE_LIFETIME_MS: u64 = 900_000;
const INTRO_MS: u64 = 24_600;
const FIRST_CAMERA_DELAY_MS: u64 = 4_100;
const CAMERA_STEP_MS: u64 = 3_000;
const LAST_CAMERA_STEP_MS: u64 = 7_000;
const ANIMATION_MS: u64 = 2_000;
const MOVIE_NPC_LIFETIME_MS: u64 = 26_000;

/// The camera of each step of the scene, as CT_0's `SpecialCamera`: distance,
/// yaw, pitch, turn time, (unused) range, hold time, relative yaw, relative
/// pitch.
type CameraShot = (i32, i32, i32, i32, i32, i32, i32, i32);
const FIRST_SHOT: CameraShot = (60, 110, 30, 4000, 1500, 20000, 0, 65);
const CAMERA_STEPS: [(&str, CameraShot, Option<(&str, u64)>); 6] = [
    (
        "CAMERA_1",
        (100, 180, 30, 3000, 1500, 20000, 0, 50),
        Some(("CAMERA_2", CAMERA_STEP_MS)),
    ),
    (
        "CAMERA_2",
        (150, 270, 25, 3000, 1500, 20000, 0, 30),
        Some(("CAMERA_3", CAMERA_STEP_MS)),
    ),
    (
        "CAMERA_3",
        (160, 360, 20, 3000, 1500, 20000, 10, 15),
        Some(("CAMERA_4", CAMERA_STEP_MS)),
    ),
    (
        "CAMERA_4",
        (160, 450, 10, 3000, 1500, 20000, 0, 10),
        Some(("CAMERA_5", CAMERA_STEP_MS)),
    ),
    (
        "CAMERA_5",
        (160, 560, 0, 3000, 1500, 20000, 0, 10),
        Some(("CAMERA_6", LAST_CAMERA_STEP_MS)),
    ),
    ("CAMERA_6", (70, 560, 0, 500, 1500, 7000, -15, 20), None),
];

#[derive(Debug, Default)]
pub struct SailrenState {
    pub(crate) fighting: bool,
    killed_velociraptors: u32,
    last_attack_tick: u64,
}

pub(crate) fn is_dead(world: &World, now_ms: i64) -> bool {
    crate::game_loop::upkeep::global_vars::get_i64(world, RESPAWN_VAR, 0) > now_ms
}

fn after(ctx: &mut QuestCtx, timer: &str, delay_ms: u64, npc: i32) {
    ctx.start_script_timer(timer, delay_ms, npc, 0, false);
}

fn is_in_nest(world: &World, creature: i32) -> bool {
    in_boss_zone_strict(world, NEST_ZONE, creature)
}

fn show_camera(world: &World, target: i32, shot: CameraShot) {
    let (distance, yaw, pitch, turn_ms, range, hold_ms, rel_yaw, rel_pitch) = shot;
    let packet = special_camera(
        target, distance, yaw, pitch, turn_ms, range, hold_ms, rel_yaw, rel_pitch, 1, 0, 0,
    );
    broadcast_to_zone(world, NEST_ZONE, &packet);
}

fn spawn_at(ctx: &mut QuestCtx, npc_id: i32, (x, y, z): (i32, i32, i32), lifetime_ms: u64) -> i32 {
    ctx.add_spawn(npc_id, x, y, z, 0, false, lifetime_ms)
        .unwrap_or(0)
}

fn leave_nest(world: &mut World, player: i32) {
    let (x, y, z) = EXITS[world.roll(EXITS.len() as i32) as usize];
    let (x, y) = (x + world.roll(EXIT_SPREAD), y + world.roll(EXIT_SPREAD));
    teleport_player(world, player, x, y, z);
}

fn clear_nest_of_players(world: &mut World) {
    for player in players_in_zone(world, NEST_ZONE) {
        leave_nest(world, player);
    }
}

fn enter(ctx: &mut QuestCtx) -> Option<String> {
    let page = |name: &str| Some(name.to_string());
    let Some(members) = ctx.party_members_of(ctx.player) else {
        return page("32109-01.html");
    };
    if is_dead(ctx.world, ctx.wall_clock_ms()) {
        return page("32109-04.html");
    }
    if ctx.world.sailren.fighting {
        return page("32109-05.html");
    }
    if members.first() != Some(&ctx.player) {
        return page("32109-03.html");
    }
    if !ctx.has_quest_items(&[GAZKH]) {
        return page("32109-02.html");
    }
    ctx.take_items(GAZKH, 1);
    ctx.world.sailren = SailrenState {
        fighting: true,
        killed_velociraptors: 0,
        last_attack_tick: ctx.world.tick,
    };
    clear_nest_of_players(ctx.world);
    let statue = ctx.npc;
    let near = members
        .into_iter()
        .filter(|&member| within_3d(ctx.world, member, statue, ENTRY_RANGE));
    let (x, y, z) = LAIR_CENTER;
    for member in near.collect::<Vec<_>>() {
        teleport_player(ctx.world, member, x, y, z);
    }
    after(ctx, "SPAWN_VELOCIRAPTORS", FIRST_WAVE_DELAY_MS, 0);
    after(ctx, "TIME_OUT", FIGHT_TIME_LIMIT_MS, 0);
    after(ctx, "CHECK_ATTACK", INACTIVITY_CHECK_MS, 0);
    None
}

fn spawn_velociraptors(ctx: &mut QuestCtx) {
    let (x, y, z) = DINOSAUR_PLACE;
    for _ in 0..VELOCIRAPTORS_PER_WAVE {
        let dx = ctx.roll(VELOCIRAPTOR_SPREAD);
        let dy = ctx.roll(VELOCIRAPTOR_SPREAD);
        spawn_at(ctx, VELOCIRAPTOR, (x + dx, y + dy, z), 0);
    }
}

fn spawn_sailren(ctx: &mut QuestCtx) {
    let sailren = spawn_at(ctx, SAILREN, LAIR_CENTER, 0);
    if sailren == 0 {
        return;
    }
    let (x, y, z) = LAIR_CENTER;
    let movie_npc = spawn_at(ctx, MOVIE_NPC, (x, y, z + 30), MOVIE_NPC_LIFETIME_MS);
    if movie_npc == 0 {
        return;
    }
    crate::game_loop::helpers::update_admin_flags(ctx.world, sailren, |flags| flags.invul = true);
    ctx.world.objects.add_components(&sailren, Immobilized);
    show_camera(ctx.world, movie_npc, FIRST_SHOT);
    after(ctx, "ATTACK", INTRO_MS, sailren);
    after(ctx, "ANIMATION", ANIMATION_MS, movie_npc);
    after(ctx, "CAMERA_1", FIRST_CAMERA_DELAY_MS, movie_npc);
}

/// Everyone leaves the nest and every NPC there is deleted.
fn end_fight(ctx: &mut QuestCtx) {
    ctx.world.sailren.fighting = false;
    clear_nest_of_players(ctx.world);
    let npcs = ctx.world.npc_regions.values().flatten().copied();
    let in_nest: Vec<i32> = npcs.filter(|&oid| is_in_nest(ctx.world, oid)).collect();
    for npc in in_nest {
        let objects = &ctx.world.objects;
        let is_summon =
            objects.has_component::<ServitorOf>(&npc) || objects.has_component::<PetOf>(&npc);
        if !is_summon {
            ctx.delete_npc_oid(npc);
        }
    }
    ctx.world.sailren.killed_velociraptors = 0;
    ctx.world.sailren.last_attack_tick = 0;
}

fn check_inactivity(ctx: &mut QuestCtx) {
    if !ctx.world.sailren.fighting {
        return;
    }
    let idle_ticks = ctx
        .world
        .tick
        .saturating_sub(ctx.world.sailren.last_attack_tick);
    if idle_ticks > TICKS_WITHOUT_ATTACK_LIMIT {
        ctx.cancel_script_timers("TIME_OUT");
        ctx.cancel_script_timers("CHECK_ATTACK");
        end_fight(ctx);
    } else {
        after(ctx, "CHECK_ATTACK", INACTIVITY_CHECK_MS, 0);
    }
}

fn on_sailren_killed(ctx: &mut QuestCtx) {
    ctx.world.sailren.fighting = false;
    spawn_at(ctx, TELEPORT_CUBE, CUBE_PLACE, CUBE_LIFETIME_MS);
    let window = ctx.world.cfg.grand_boss.sailren;
    let spread_ms = window.random_hours * MILLIS_PER_HOUR as i32;
    let delay_ms = i64::from(window.interval_hours) * MILLIS_PER_HOUR
        + i64::from(ctx.roll_range(-spread_ms, spread_ms));
    let respawn_at_ms = ctx.wall_clock_ms() + delay_ms;
    ctx.set_global(RESPAWN_VAR, respawn_at_ms);
    ctx.cancel_script_timers("CHECK_ATTACK");
    ctx.cancel_script_timers("TIME_OUT");
    after(ctx, "TIME_OUT", CUBE_LIFETIME_MS, 0);
}

pub struct Sailren;

impl QuestScript for Sailren {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Sailren"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Sailren"
    }
    fn start_npcs(&self) -> &[i32] {
        &[STATUE, TELEPORT_CUBE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[STATUE, TELEPORT_CUBE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[STATUE]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[VELOCIRAPTOR, PTEROSAUR, TREX, SAILREN]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[VELOCIRAPTOR, PTEROSAUR, TREX, SAILREN]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{}.html", ctx.npc_id))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "32109-01.html" | "32109-01a.html" | "32109-02a.html" | "32109-03a.html" => {
                Some(event.to_string())
            }
            "ENTER" => enter(ctx),
            "EXIT" => {
                if ctx.player != 0 {
                    leave_nest(ctx.world, ctx.player);
                }
                None
            }
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        match name {
            "SPAWN_VELOCIRAPTORS" => spawn_velociraptors(ctx),
            "SPAWN_SAILREN" => spawn_sailren(ctx),
            "ANIMATION" if npc != 0 => {
                cast::do_cast(ctx.world, npc, Some(npc), SAILREN_PRODUCTION, 1);
                after(ctx, "ANIMATION", ANIMATION_MS, npc);
            }
            "ATTACK" if npc != 0 => {
                crate::game_loop::helpers::update_admin_flags(ctx.world, npc, |flags| {
                    flags.invul = false
                });
                ctx.world.objects.remove_component::<Immobilized>(&npc);
            }
            "TIME_OUT" => end_fight(ctx),
            "CHECK_ATTACK" => check_inactivity(ctx),
            camera if npc != 0 => {
                let Some(&(_, shot, next)) = CAMERA_STEPS.iter().find(|step| step.0 == camera)
                else {
                    return;
                };
                show_camera(ctx.world, npc, shot);
                if let Some((next, delay_ms)) = next {
                    after(ctx, next, delay_ms, npc);
                }
            }
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.player != 0 && is_in_nest(ctx.world, ctx.player) {
            ctx.world.sailren.last_attack_tick = ctx.world.tick;
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        if killer == 0 || !is_in_nest(ctx.world, killer) {
            return;
        }
        match ctx.npc_id {
            SAILREN => on_sailren_killed(ctx),
            VELOCIRAPTOR => {
                ctx.world.sailren.killed_velociraptors += 1;
                if ctx.world.sailren.killed_velociraptors == VELOCIRAPTORS_PER_WAVE {
                    let pterosaur = spawn_at(ctx, PTEROSAUR, DINOSAUR_PLACE, 0);
                    if pterosaur != 0 {
                        add_attack_desire(ctx, pterosaur, killer);
                    }
                    ctx.world.sailren.killed_velociraptors = 0;
                }
            }
            PTEROSAUR => {
                let trex = spawn_at(ctx, TREX, DINOSAUR_PLACE, 0);
                if trex != 0 {
                    add_attack_desire(ctx, trex, killer);
                }
            }
            TREX => after(ctx, "SPAWN_SAILREN", TREX_TO_SAILREN_MS, 0),
            _ => {}
        }
    }
}
