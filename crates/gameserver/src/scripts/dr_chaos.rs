//! `ai/bosses/DrChaos/DrChaos`: people who stay near Dr. Chaos or talk to him
//! make him paranoid, until he fights them in his Gigantic Chaos Golem.

use crate::game_loop::grand_boss;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc;
use crate::game_loop::npc::ai;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::time::{MILLIS_PER_HOUR, TICKS_PER_SECOND};
use crate::geo::distance::{distance_2d_xy, within_2d_xy};
use crate::model::components::stats::Vitals;
use crate::model::npc::Npc;
use crate::network::server_packets::{play_sound, social_action, special_camera};
use crate::world::World;
use commons::util::now_millis;

const DOCTOR_CHAOS: i32 = 32033;
pub(crate) const CHAOS_GOLEM: i32 = 25512;

/// The status of the golem in `grandboss_data`. The other grand bosses use
/// other numbers.
pub(crate) mod status {
    pub const NORMAL: i32 = 0;
    pub const CRAZY: i32 = 1;
    pub const DEAD: i32 = 2;
}

const DOCTOR_SPAWN: (i32, i32, i32, i32) = (96320, -110912, -3328, 8191);
const GOLEM_BOX: (i32, i32, i32) = (96323, -110914, -3328);
const BEHIND_THE_GOLEM: (i32, i32, i32) = (95928, -110671, -3340);
const GOLEM_SPAWN: (i32, i32, i32) = (96080, -110822, -3343);

const GOLEM_IDLE_CHECK_MS: u64 = 60_000;
const GOLEM_IDLE_TICKS: i32 = 30 * 60 * TICKS_PER_SECOND as i32;
const PARANOIA_CHECK_MS: u64 = 1000;
const DISTANCE_CHECK_MS: u64 = 10_000;
const PARANOIA_RANGE: f64 = 500.0;
const DOCTOR_MAX_WALK: f64 = 2000.0;
const MAX_DISTANCE_FROM_SPAWN: f64 = 10_000.0;

const PATIENCE: i32 = 30;
const PATIENCE_AT_WARNING: i32 = 15;

const RESPAWN_HOURS: i32 = 36;
const RESPAWN_SPREAD_HOURS: i32 = 24;

/// Variables of the NPCs: what is left of the doctor's patience, and the tick
/// the golem was last attacked at.
const PATIENCE_VAR: &str = "patience";
const LAST_ATTACK_VAR: &str = "lastAttack";

const TALK_CALM: &str = "<html><body>Doctor Chaos:<br>What?! Who are you? How did you come here?<br>You really look suspicious... Aren't those filthy members of Black Anvil guild send you? No? Mhhhhh... I don't trust you!</body></html>";
const TALK_NERVOUS: &str = "<html><body>Doctor Chaos:<br>Why are you standing here? Don't you see it's a private propertie? Don't look at him with those eyes... Did you smile?! Don't make fun of me! He will ... destroy ... you ... if you continue!</body></html>";
const TALK_FURIOUS: &str = "<html><body>Doctor Chaos:<br>I know why you are here, traitor! He discovered your plans! You are assassin ... sent by the Black Anvil guild! But you won't kill the Emperor of Evil!</body></html>";

/// The constructor of the script. It runs when the stored bosses are loaded.
pub(crate) fn resolve_at_boot(world: &mut World) {
    let Some(golem) = world.grand_bosses.get(&CHAOS_GOLEM).cloned() else {
        return;
    };
    let Some(mut ctx) = QuestCtx::without_actors(world, DrChaos.name()) else {
        return;
    };
    match golem.status {
        status::DEAD => {
            let ms_left = golem.respawn_time - now_millis();
            if ms_left > 0 {
                ctx.start_script_timer("reset_drchaos", ms_left as u64, 0, 0, false);
            } else {
                spawn_doctor(&mut ctx);
                grand_boss::set_status(ctx.world, CHAOS_GOLEM, status::NORMAL);
            }
        }
        status::CRAZY => {
            let place = (golem.loc_x, golem.loc_y, golem.loc_z, golem.heading);
            let Some(golem_oid) = spawn_golem(&mut ctx, place) else {
                return;
            };
            if golem.current_hp > 0.0
                && let Some(vitals) = ctx.world.objects.get_component_mut::<Vitals>(&golem_oid)
            {
                vitals.cur_hp = golem.current_hp.min(f64::from(vitals.max_hp));
                vitals.cur_mp = golem.current_mp.min(f64::from(vitals.max_mp));
            }
            ctx.npc_set_running(golem_oid);
        }
        _ => spawn_doctor(&mut ctx),
    }
}

fn spawn_doctor(ctx: &mut QuestCtx) {
    let (x, y, z, heading) = DOCTOR_SPAWN;
    ctx.add_spawn(DOCTOR_CHAOS, x, y, z, heading, false, 0);
}

fn spawn_golem(ctx: &mut QuestCtx, place: (i32, i32, i32, i32)) -> Option<i32> {
    let (x, y, z, heading) = place;
    let golem = ctx.add_spawn(CHAOS_GOLEM, x, y, z, heading, false, 0)?;
    remember_attack(ctx.world, golem);
    ctx.start_script_timer("golem_despawn", GOLEM_IDLE_CHECK_MS, golem, 0, true);
    Some(golem)
}

fn remember_attack(world: &mut World, golem: i32) {
    let now = world.tick as i32;
    if let Some(golem) = world.objects.get_component_mut::<Npc>(&golem) {
        golem.vars.insert(LAST_ATTACK_VAR.to_string(), now);
    }
}

fn is_doctor_calm(world: &World) -> bool {
    grand_boss::status(world, CHAOS_GOLEM) == Some(status::NORMAL)
}

fn lose_patience(ctx: &mut QuestCtx, amount: i32) -> i32 {
    let left = ctx.npc_var_int(PATIENCE_VAR) - amount;
    ctx.set_npc_var_int(PATIENCE_VAR, left);
    left
}

fn become_paranoid(ctx: &mut QuestCtx) {
    let doctor = ctx.npc;
    if is_doctor_calm(ctx.world) {
        for _ in 0..count_living_players_near(ctx.world, doctor) {
            let left = lose_patience(ctx, 1);
            if left == PATIENCE_AT_WARNING {
                ctx.npc_say_text("How dare you trespass into my territory! Have you no fear?");
            }
            if left <= 0 {
                become_angry(ctx);
            }
        }
    }
    let (home_x, home_y, home_z, _) = DOCTOR_SPAWN;
    let walked_away = ctx
        .object_pos(doctor)
        .is_some_and(|(x, y, _)| distance_2d_xy(x, y, home_x, home_y) > DOCTOR_MAX_WALK);
    if walked_away {
        ctx.npc_move_to(doctor, home_x, home_y, home_z);
    }
}

fn count_living_players_near(world: &World, doctor: i32) -> usize {
    let Some((x, y, _)) = crate::game_loop::space::position::pos_of(world, doctor) else {
        return 0;
    };
    world
        .in_game_player_oids()
        .filter(|player| {
            !crate::game_loop::helpers::is_dead(world, *player)
                && within_2d_xy(world, *player, x, y, PARANOIA_RANGE)
        })
        .count()
}

/// `crazyMidgetBecomesAngry`.
fn become_angry(ctx: &mut QuestCtx) {
    if !is_doctor_calm(ctx.world) {
        return;
    }
    let doctor = ctx.npc;
    grand_boss::set_status(ctx.world, CHAOS_GOLEM, status::CRAZY);
    ctx.cancel_script_timer("paranoia_activity", doctor, 0);
    let (x, y, z) = GOLEM_BOX;
    ctx.npc_move_to(doctor, x, y, z);
    ctx.npc_say_text("Fools! Why haven't you fled yet? Prepare to learn a lesson!");
    let scene = [
        ("1", 2000),
        ("2", 4000),
        ("3", 6500),
        ("4", 12_500),
        ("5", 17_000),
    ];
    for (step, delay_ms) in scene {
        ctx.start_script_timer(step, delay_ms, doctor, 0, false);
    }
}

fn golem_appears(ctx: &mut QuestCtx) {
    let doctor = ctx.npc;
    let (x, y, z) = GOLEM_SPAWN;
    if let Some(golem) = spawn_golem(ctx, (x, y, z, 0)) {
        ctx.start_script_timer("DISTANCE_CHECK", DISTANCE_CHECK_MS, golem, 0, true);
        let scene = [
            special_camera(doctor, 30, 200, 20, 6000, 700, 8000, 0, 0, 0, 0, 0),
            social_action(doctor, 1),
            play_sound("Rm03_A"),
        ];
        for packet in scene {
            broadcast::broadcast_from(ctx.world, golem, &packet);
        }
    }
    ctx.delete_npc_oid(doctor);
}

fn golem_leaves_when_idle(ctx: &mut QuestCtx) {
    let idle_ticks = ctx.world.tick as i32 - ctx.npc_var_int(LAST_ATTACK_VAR);
    if idle_ticks <= GOLEM_IDLE_TICKS {
        return;
    }
    let golem = ctx.npc;
    // CT_0 stops all distance checks after the doctor has spawned, so his own
    // stops as well. He only walks a few steps anyway.
    spawn_doctor(ctx);
    grand_boss::set_status(ctx.world, CHAOS_GOLEM, status::NORMAL);
    ctx.cancel_script_timers("DISTANCE_CHECK");
    ctx.delete_npc_oid(golem);
}

fn return_from_afar(ctx: &mut QuestCtx) {
    if ctx.npc_is_dead() {
        ctx.cancel_script_timers("DISTANCE_CHECK");
        return;
    }
    let npc_oid = ctx.npc;
    let Some((home_x, home_y, home_z)) = ctx
        .world
        .objects
        .get_component::<Npc>(&npc_oid)
        .map(|npc| npc.spawn_loc)
    else {
        return;
    };
    let is_far = ctx
        .object_pos(npc_oid)
        .is_some_and(|(x, y, _)| distance_2d_xy(x, y, home_x, home_y) > MAX_DISTANCE_FROM_SPAWN);
    if is_far {
        ai::clear_aggro(ctx.world, npc_oid);
        npc::relocate_npc(ctx.world, npc_oid, home_x, home_y, home_z, 0);
    }
}

pub struct DrChaos;

impl QuestScript for DrChaos {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "DrChaos"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/DrChaos"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[DOCTOR_CHAOS]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[DOCTOR_CHAOS]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[CHAOS_GOLEM]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[CHAOS_GOLEM]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if !is_doctor_calm(ctx.world) {
            return None;
        }
        let amount = 1 + ctx.roll(5);
        let page = match lose_patience(ctx, amount) {
            21.. => TALK_CALM,
            11..=20 => TALK_NERVOUS,
            1..=10 => TALK_FURIOUS,
            _ => {
                become_angry(ctx);
                return None;
            }
        };
        Some(page.to_string())
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let doctor = ctx.npc;
        ctx.set_npc_var_int(PATIENCE_VAR, PATIENCE);
        ctx.start_script_timer("paranoia_activity", PARANOIA_CHECK_MS, doctor, 0, true);
        ctx.start_script_timer("DISTANCE_CHECK", DISTANCE_CHECK_MS, doctor, 0, true);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc_oid = ctx.npc;
        let show = |ctx: &QuestCtx, packet: Vec<u8>| {
            broadcast::broadcast_from(ctx.world, npc_oid, &packet);
        };
        match name {
            "reset_drchaos" => {
                grand_boss::set_status(ctx.world, CHAOS_GOLEM, status::NORMAL);
                spawn_doctor(ctx);
            }
            "golem_despawn" => golem_leaves_when_idle(ctx),
            "1" => {
                show(ctx, social_action(npc_oid, 2));
                let camera = special_camera(npc_oid, 1, -200, 15, 5500, 1000, 13500, 0, 0, 0, 0, 0);
                show(ctx, camera);
            }
            "2" => show(ctx, social_action(npc_oid, 3)),
            "3" => show(ctx, social_action(npc_oid, 1)),
            "4" => {
                let camera = special_camera(npc_oid, 1, -150, 10, 3500, 1000, 5000, 0, 0, 0, 0, 0);
                show(ctx, camera);
                let (x, y, z) = BEHIND_THE_GOLEM;
                ctx.npc_move_to(npc_oid, x, y, z);
            }
            "5" => golem_appears(ctx),
            "paranoia_activity" => become_paranoid(ctx),
            "DISTANCE_CHECK" => return_from_afar(ctx),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let golem = ctx.npc;
        remember_attack(ctx.world, golem);
        match ctx.roll(300) {
            0 => ctx.npc_say_text(
                "Bwah-ha-ha! Your doom is at hand! Behold the Ultra Secret Super Weapon!",
            ),
            1 => ctx.npc_say_text("Foolish, insignificant creatures! How dare you challenge me!"),
            2 => ctx.npc_say_text("I see that none will challenge me now!"),
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let golem = ctx.npc;
        ctx.cancel_script_timer("golem_despawn", golem, 0);
        ctx.npc_say_text("Urggh! You will pay dearly for this insult.");
        let hours = RESPAWN_HOURS + ctx.roll_range(-RESPAWN_SPREAD_HOURS, RESPAWN_SPREAD_HOURS);
        let respawn_ms = i64::from(hours) * MILLIS_PER_HOUR;
        grand_boss::mark_dead(ctx.world, CHAOS_GOLEM, status::DEAD, respawn_ms);
        ctx.start_script_timer("reset_drchaos", respawn_ms as u64, 0, 0, false);
        ctx.cancel_script_timers("DISTANCE_CHECK");
    }
}
