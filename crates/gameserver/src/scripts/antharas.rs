//! `ai/bosses/Antharas`. When Antharas dies and comes back is handled in
//! [`crate::game_loop::grand_boss`].

use crate::game_loop::combat::death;
use crate::game_loop::grand_boss;
use crate::game_loop::helpers::is_gm;
use crate::game_loop::npc::bosses::combat::{ANTI_STRIDER, strider_needs_debuff};
use crate::game_loop::npc::bosses::common::{AdminOrder, in_boss_zone};
use crate::game_loop::npc::bosses::threats::{
    Threats, danger_of_sight, is_behind, is_in_combat, is_in_tail_reach, is_playable,
    lost_quarters, weighted_damage,
};
use crate::game_loop::npc::{self, ai, cast, minions};
use crate::game_loop::party::command_channel;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::abnormal::has_buff;
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::game_loop::upkeep::global_vars;
use crate::geo::distance::{distance_3d, within_3d};
use crate::model::Player;
use crate::model::components::combat::Casting;
use crate::model::components::summons::ServitorOf;
use crate::model::npc::Npc;
use crate::network::server_packets::{
    earthquake, ex_show_screen_message, play_sound, social_action, special_camera,
};
use crate::world::World;

/// Antharas between the fights. His record in `grandboss_data` has this id too.
pub(crate) const ANTHARAS: i32 = 29019;
const WEAK_ANTHARAS: i32 = 29066;
const NORMAL_ANTHARAS: i32 = 29067;
const STRONG_ANTHARAS: i32 = 29068;
const MIN_PLAYERS_FOR_NORMAL_ANTHARAS: usize = 300;
const MIN_PLAYERS_FOR_STRONG_ANTHARAS: usize = 400;
/// The global variable with the form he fights in, for a restart in the fight.
const FORM_VAR: &str = "AntharasForm";
const CHANNEL_MEMBERS_FOR_LOOT_RIGHTS: usize = 225;
const BEHEMOTH: i32 = 29069;
const HEART_OF_WARDING: i32 = 13001;
const TELEPORT_CUBE: i32 = 31859;
const PORTAL_STONE: i32 = 3865;

pub(crate) const NEST_ZONE: i32 = 70050;

pub(crate) mod status {
    pub(crate) const ALIVE: i32 = 0;
    pub(crate) const WAITING: i32 = 1;
    pub(crate) const IN_FIGHT: i32 = 2;
    pub(crate) const DEAD: i32 = 3;
}

const JUMP: (i32, i32) = (4106, 1);
const TAIL: (i32, i32) = (4107, 1);
const FEAR: (i32, i32) = (4108, 1);
const CURSE: (i32, i32) = (4109, 1);
const MOUTH: (i32, i32) = (4110, 1);
const BREATH: (i32, i32) = (4111, 1);
const NORMAL_ATTACK: (i32, i32) = (4112, 1);
const NORMAL_ATTACK_EX: (i32, i32) = (4113, 1);
const SHORT_FEAR: (i32, i32) = (5092, 1);
const METEOR: (i32, i32) = (5093, 1);
/// The weaker Antharas is, the stronger his regeneration.
const REGENERATION_BY_LOST_QUARTERS: [i32; 4] = [4125, 4239, 4240, 4241];

pub(crate) const RESTING_PLACE: (i32, i32, i32) = (185708, 114298, -8221);
const FIGHT_PLACE: (i32, i32, i32) = (181323, 114850, -7623);
const FIGHT_HEADING: i32 = 32542;
const FIRST_STEPS: (i32, i32, i32) = (179011, 114871, -7704);
const CUBE_PLACE: (i32, i32, i32) = (177615, 114941, -7709);
const CHEATER_EXIT: (i32, i32, i32) = (80464, 152294, -3534);

const MINUTE_MS: u64 = 60_000;
const WAIT_AFTER_RESTART_MS: u64 = 10 * MINUTE_MS;
const CUBE_LIFETIME_MS: u64 = 15 * MINUTE_MS;
const MAX_TICKS_WITHOUT_ATTACK: u64 = 15 * 60 * TICKS_PER_SECOND;
const TICKS_BETWEEN_BEHEMOTHS: u64 = 240 * 60 * TICKS_PER_SECOND;
const MAX_TARGET_DISTANCE: f64 = 9000.0;
const HERO_SIGHT_RANGE: f64 = 4000.0;

/// The fight timers. They stop when the raid gives up and when Antharas dies.
const FIGHT_TIMERS: [&str; 3] = ["CHECK_ATTACK", "SPAWN_MINION", "SET_REGEN"];

struct CameraShot {
    /// `SpecialCamera`: force, angle1, angle2, time, range, duration.
    view: [i32; 6],
    next_timer: &'static str,
    next_delay_ms: u64,
}

const CAMERA_SHOTS: [(&str, CameraShot); 5] = [
    (
        "CAMERA_1",
        CameraShot {
            view: [700, 13, -19, 0, 10000, 20000],
            next_timer: "CAMERA_2",
            next_delay_ms: 3000,
        },
    ),
    (
        "CAMERA_2",
        CameraShot {
            view: [700, 13, 0, 6000, 10000, 20000],
            next_timer: "CAMERA_3",
            next_delay_ms: 10_000,
        },
    ),
    (
        "CAMERA_3",
        CameraShot {
            view: [3700, 0, -3, 0, 10000, 10000],
            next_timer: "CAMERA_4",
            next_delay_ms: 200,
        },
    ),
    (
        "CAMERA_4",
        CameraShot {
            view: [1100, 0, -3, 22000, 10000, 30000],
            next_timer: "CAMERA_5",
            next_delay_ms: 10_800,
        },
    ),
    (
        "CAMERA_5",
        CameraShot {
            view: [1100, 0, -3, 300, 10000, 7000],
            next_timer: "START_MOVE",
            next_delay_ms: 1900,
        },
    ),
];
const DEATH_VIEW: [i32; 6] = [1200, 20, -10, 0, 10000, 13000];

/// Antharas picks his targets from the three most dangerous attackers.
#[derive(Debug, Default)]
pub struct AntharasState {
    last_attack_tick: u64,
    next_behemoth_tick: u64,
    threats: Threats,
}

#[derive(Debug, Clone, Copy)]
enum CastOn {
    Himself,
    Target,
}

fn status_of(world: &World) -> i32 {
    grand_boss::status(world, ANTHARAS).unwrap_or(status::DEAD)
}

pub(crate) fn is_antharas(npc_id: i32) -> bool {
    [ANTHARAS, WEAK_ANTHARAS, NORMAL_ANTHARAS, STRONG_ANTHARAS].contains(&npc_id)
}

/// The NPC he is now: he rests as one and fights as one of three others.
pub(crate) fn current_npc_id(world: &World) -> i32 {
    if !is_in_fight(world) {
        return ANTHARAS;
    }
    let form = global_vars::get_i64(world, FORM_VAR, i64::from(NORMAL_ANTHARAS)) as i32;
    if is_antharas(form) {
        form
    } else {
        NORMAL_ANTHARAS
    }
}

fn form_against(player_count: usize) -> i32 {
    if player_count >= MIN_PLAYERS_FOR_STRONG_ANTHARAS {
        STRONG_ANTHARAS
    } else if player_count >= MIN_PLAYERS_FOR_NORMAL_ANTHARAS {
        NORMAL_ANTHARAS
    } else {
        WEAK_ANTHARAS
    }
}

fn is_in_fight(world: &World) -> bool {
    status_of(world) == status::IN_FIGHT
}

/// `NoRestartZone.setEscapeLocked`: nobody leaves the nest during the fight.
pub(crate) fn is_locked_in_nest(world: &World, player: i32) -> bool {
    is_in_fight(world) && in_boss_zone(world, NEST_ZONE, player)
}

fn show_to_nest(world: &World, packet: &[u8]) {
    broadcast_to_zone(world, NEST_ZONE, packet);
}

fn show_camera(world: &World, antharas: i32, view: [i32; 6]) {
    let [force, angle1, angle2, time, range, duration] = view;
    let packet = special_camera(
        antharas, force, angle1, angle2, time, range, duration, 0, 0, 0, 0, 0,
    );
    show_to_nest(world, &packet);
}

fn exit_nest(world: &mut World, player: i32) {
    let (x, y) = (79800 + world.roll(600), 151200 + world.roll(1100));
    death::teleport_player(world, player, x, y, -3534);
}

fn npcs_in_nest(world: &World) -> Vec<i32> {
    let ids = world.npc_regions.values().flatten().copied();
    ids.filter(|&oid| {
        world.objects.has_component::<Npc>(&oid)
            && !world.objects.has_component::<ServitorOf>(&oid)
            && in_boss_zone(world, NEST_ZONE, oid)
    })
    .collect()
}

fn script_ctx(world: &mut World, npc: i32) -> Option<QuestCtx<'_>> {
    QuestCtx::for_npc(world, npc, Antharas.name())
}

pub(crate) fn on_boss_spawned(world: &mut World, antharas: i32) {
    world.antharas = AntharasState {
        last_attack_tick: world.tick,
        ..Default::default()
    };
    let status = status_of(world);
    let Some(mut ctx) = script_ctx(world, antharas) else {
        return;
    };
    ctx.set_npc_can_return_to_spawn_point(antharas, false);
    match status {
        status::WAITING => {
            ctx.start_script_timer("SPAWN_ANTHARAS", WAIT_AFTER_RESTART_MS, 0, 0, false);
        }
        status::IN_FIGHT => start_fight_checks(&mut ctx),
        _ => {}
    }
}

/// `clearStatus`, for the players.
pub(crate) fn announce_return(world: &World) {
    let (x, y, z) = RESTING_PLACE;
    world.broadcast_to_all_online(&earthquake(x, y, z, 20, 10));
}

fn start_fight_checks(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    ctx.start_script_timer("CHECK_ATTACK", MINUTE_MS, antharas, 0, false);
    ctx.start_script_timer("SPAWN_MINION", MINUTE_MS, antharas, 0, false);
    ctx.start_script_timer("SET_REGEN", MINUTE_MS, antharas, 0, false);
}

pub(crate) fn on_boss_killed(world: &mut World, antharas: i32) {
    let Some(mut ctx) = script_ctx(world, antharas) else {
        return;
    };
    despawn_behemoths(&mut ctx);
    show_camera(ctx.world, antharas, DEATH_VIEW);
    show_to_nest(ctx.world, &play_sound("BS01_D"));
    let (x, y, z) = CUBE_PLACE;
    ctx.add_spawn(TELEPORT_CUBE, x, y, z, 0, false, CUBE_LIFETIME_MS);
    for timer in FIGHT_TIMERS {
        ctx.cancel_script_timer(timer, antharas, 0);
    }
    ctx.start_script_timer("CLEAR_ZONE", CUBE_LIFETIME_MS, 0, 0, false);
    ctx.world.antharas = AntharasState::default();
}

fn despawn_behemoths(ctx: &mut QuestCtx) {
    for oid in npcs_in_nest(ctx.world) {
        if npc::npc_id_of(ctx.world, oid) == Some(BEHEMOTH) {
            ctx.delete_npc_oid(oid);
        }
    }
}

fn enter_nest(ctx: &mut QuestCtx) -> Option<String> {
    let status = status_of(ctx.world);
    let refusal = match status {
        status::DEAD => Some("13001-01.html"),
        status::IN_FIGHT => Some("13001-02.html"),
        _ if !ctx.has_quest_items(&[PORTAL_STONE]) => Some("13001-03.html"),
        _ => None,
    };
    if let Some(page) = refusal {
        return Some(page.to_string());
    }
    ctx.take_items(PORTAL_STONE, 1);
    let (x, y) = (179700 + ctx.roll(700), 113800 + ctx.roll(2100));
    death::teleport_player(ctx.world, ctx.player, x, y, -7709);
    if status != status::WAITING {
        grand_boss::set_status(ctx.world, ANTHARAS, status::WAITING);
        let wait_minutes = ctx.world.cfg.grand_boss.antharas_wait_minutes.max(0) as u64;
        ctx.start_script_timer("SPAWN_ANTHARAS", wait_minutes * MINUTE_MS, 0, 0, false);
    }
    None
}

/// He comes to the nest, as strong as the raid is large, and the camera shows
/// him.
fn start_fight(world: &mut World) {
    let Some(resting) = grand_boss::find_alive(world, ANTHARAS) else {
        return;
    };
    let players = players_in_zone(world, NEST_ZONE);
    let (x, y, z) = FIGHT_PLACE;
    let form = form_against(players.len());
    let Some(antharas) = npc::spawn_npc_at(world, form, x, y, z, FIGHT_HEADING) else {
        return;
    };
    set_core_ai_disabled(world, antharas, true);
    npc::introduce_npc(world, antharas);
    npc::despawn_npc_by_oid(world, resting);
    global_vars::set(world, FORM_VAR, form);
    grand_boss::set_status(world, ANTHARAS, status::IN_FIGHT);
    grand_boss::store_place_and_health(world, ANTHARAS);
    world.antharas.last_attack_tick = world.tick;
    command_channel::grant_loot_rights_in_lair(
        world,
        antharas,
        &players,
        CHANNEL_MEMBERS_FOR_LOOT_RIGHTS,
    );
    show_to_nest(world, &play_sound("BS02_A"));
    if let Some(mut ctx) = script_ctx(world, antharas) {
        ctx.set_npc_can_return_to_spawn_point(antharas, false);
        ctx.start_script_timer("CAMERA_1", 23, antharas, 0, false);
    }
}

fn set_core_ai_disabled(world: &mut World, antharas: i32, disabled: bool) {
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&antharas) {
        npc.core_ai_disabled = disabled;
    }
}

fn start_moving(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    set_core_ai_disabled(ctx.world, antharas, false);
    if ctx.world.cfg.grand_boss.antharas_recognizes_hero
        && let Some(name) = hero_in_sight(ctx.world, antharas)
    {
        let threat = format!("{name}!!!! You cannot hope to defeat me with your meager strength.");
        show_to_nest(ctx.world, &ex_show_screen_message(&threat, 2, 4000));
    }
    start_fight_checks(ctx);
    regenerate(ctx);
    let (x, y, z) = FIRST_STEPS;
    ctx.npc_move_to(antharas, x, y, z);
}

fn hero_in_sight(world: &World, antharas: i32) -> Option<String> {
    world.in_game_player_oids().find_map(|oid| {
        let player = world.objects.get_component::<Player>(&oid)?;
        let is_seen = player.is_hero && within_3d(world, antharas, oid, HERO_SIGHT_RANGE);
        is_seen.then(|| player.name.clone())
    })
}

fn regenerate(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    let skill_id = REGENERATION_BY_LOST_QUARTERS[lost_quarters(ctx)];
    if !has_buff(ctx.world, antharas, skill_id) {
        ai::stop_npc(ctx.world, antharas);
        cast::do_cast(ctx.world, antharas, Some(antharas), skill_id, 1);
    }
    ctx.start_script_timer("SET_REGEN", MINUTE_MS, antharas, 0, false);
}

fn check_attack(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    let ticks_without_attack = ctx.world.tick - ctx.world.antharas.last_attack_tick;
    if ticks_without_attack > MAX_TICKS_WITHOUT_ATTACK {
        give_up_fight(ctx, players_in_zone(ctx.world, NEST_ZONE));
        return;
    }
    for slot in 0..ctx.world.antharas.threats.0.len() {
        if ctx.world.antharas.threats.0[slot].hate > 10 {
            ctx.world.antharas.threats.0[slot].hate -= i64::from(ctx.roll(10));
        }
    }
    cast_next_skill(ctx);
    ctx.start_script_timer("CHECK_ATTACK", MINUTE_MS, antharas, 0, false);
}

fn give_up_fight(ctx: &mut QuestCtx, players_to_move: Vec<i32>) {
    let antharas = ctx.npc;
    for timer in FIGHT_TIMERS {
        ctx.cancel_script_timer(timer, antharas, 0);
    }
    for oid in npcs_in_nest(ctx.world) {
        if oid != antharas {
            ctx.delete_npc_oid(oid);
        }
    }
    // He can be out of the nest for a moment.
    ctx.delete_npc_oid(antharas);
    for player in players_to_move {
        exit_nest(ctx.world, player);
    }
    grand_boss::set_status(ctx.world, ANTHARAS, status::ALIVE);
    grand_boss::spawn_from_record(ctx.world, ANTHARAS);
}

fn spawn_behemoth(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    let is_below_half = ctx.npc_current_hp(antharas) < ctx.npc_max_hp(antharas) / 2.0;
    if is_below_half && ctx.world.tick >= ctx.world.antharas.next_behemoth_tick {
        ctx.add_spawn_at_object(BEHEMOTH, antharas, true, 0);
        ctx.world.antharas.next_behemoth_tick = ctx.world.tick + TICKS_BETWEEN_BEHEMOTHS;
    }
    ctx.start_script_timer("SPAWN_MINION", MINUTE_MS, antharas, 0, false);
}

fn clear_zone(ctx: &mut QuestCtx) {
    for oid in npcs_in_nest(ctx.world) {
        ctx.delete_npc_oid(oid);
    }
    for player in players_in_zone(ctx.world, NEST_ZONE) {
        exit_nest(ctx.world, player);
    }
}

fn remember_threat(ctx: &mut QuestCtx, creature: i32, danger: i64) {
    let hate = danger + i64::from(ctx.roll(3000));
    let threats = &mut ctx.world.antharas.threats;
    threats.remember(creature, hate, danger + 1000);
}

/// Somebody hit him before the fight: everyone in the nest has to leave.
fn throw_out(ctx: &mut QuestCtx, attacker: i32) {
    const SCATTER: i32 = 100;
    let mut players = players_in_zone(ctx.world, NEST_ZONE);
    if !players.contains(&attacker) {
        players.push(attacker);
    }
    for player in players {
        let (x, y, z) = CHEATER_EXIT;
        let x = x + ctx.roll_range(-SCATTER, SCATTER);
        let y = y + ctx.roll_range(-SCATTER, SCATTER);
        death::teleport_player(ctx.world, player, x, y, z);
    }
}

fn pick_target(ctx: &mut QuestCtx) -> Option<i32> {
    let mut threats = ctx.world.antharas.threats;
    let target = threats.next_target(ctx.world, ctx.npc, MAX_TARGET_DISTANCE);
    ctx.world.antharas.threats = threats;
    target
}

/// `manageSkills`.
pub(crate) fn cast_next_skill(ctx: &mut QuestCtx) {
    let antharas = ctx.npc;
    let has_core_ai = ctx
        .world
        .objects
        .get_component::<Npc>(&antharas)
        .is_some_and(|npc| !npc.core_ai_disabled);
    if !has_core_ai
        || ctx.world.objects.has_component::<Casting>(&antharas)
        || !is_in_combat(ctx.world, antharas, ctx.world.antharas.last_attack_tick)
    {
        return;
    }
    let Some(target) = pick_target(ctx) else {
        return;
    };
    let ((skill_id, level), cast_on) = pick_skill(ctx, target);
    match cast_on {
        CastOn::Himself => cast::do_cast(ctx.world, antharas, Some(antharas), skill_id, level),
        CastOn::Target => cast_at(ctx, target, (skill_id, level)),
    }
}

/// `addSkillCastDesire(…, 100)`.
fn cast_at(ctx: &mut QuestCtx, target: i32, (skill_id, level): (i32, i32)) {
    let antharas = ctx.npc;
    if ctx.world.objects.has_component::<Casting>(&antharas) {
        return;
    }
    minions::add_hate(ctx.world, antharas, target, 100.0);
    cast::do_cast(ctx.world, antharas, Some(target), skill_id, level);
}

fn pick_skill(ctx: &QuestCtx, target: i32) -> ((i32, i32), CastOn) {
    let antharas = ctx.npc;
    let lost_quarters = lost_quarters(ctx);
    let distance = distance_3d(ctx.world, antharas, target).unwrap_or(f64::MAX);
    let is_in_tail_reach = is_in_tail_reach(ctx.world, antharas, target);
    let is_in_curse_reach = (distance < 850.0 && is_behind(ctx.world, antharas, target, 30.0))
        || (distance < 425.0 && is_behind(ctx.world, antharas, target, 90.0));
    let meteor_percent = [3, 5, 7, 10][lost_quarters];

    if lost_quarters == 3 && ctx.roll(100) < 30 {
        (MOUTH, CastOn::Target)
    } else if ctx.roll(100) < 80 && is_in_tail_reach {
        (TAIL, CastOn::Himself)
    } else if lost_quarters >= 2 && ctx.roll(100) < 40 && is_in_curse_reach {
        (CURSE, CastOn::Himself)
    } else if lost_quarters >= 1 && ctx.roll(100) < 10 && distance < 1100.0 {
        (JUMP, CastOn::Himself)
    } else if ctx.roll(100) < meteor_percent {
        (METEOR, CastOn::Target)
    } else if ctx.roll(100) < 6 {
        (BREATH, CastOn::Target)
    } else if ctx.roll_bool() {
        (NORMAL_ATTACK, CastOn::Target)
    } else if ctx.roll(100) < 5 {
        let fear = if ctx.roll_bool() { FEAR } else { SHORT_FEAR };
        (fear, CastOn::Target)
    } else {
        (NORMAL_ATTACK_EX, CastOn::Target)
    }
}

/// The buttons of `//grandboss`. Returns what the GM is told.
pub(crate) fn obey_admin(world: &mut World, order: AdminOrder) -> &'static str {
    let status = status_of(world);
    let antharas = grand_boss::find_alive(world, current_npc_id(world)).unwrap_or(0);
    match order {
        AdminOrder::SkipWaiting if status == status::WAITING => {
            if let Some(mut ctx) = script_ctx(world, 0) {
                ctx.cancel_script_timer("SPAWN_ANTHARAS", 0, 0);
            }
            start_fight(world);
            "Antharas: Skipping waiting time ..."
        }
        AdminOrder::SkipWaiting => "Antharas: You can't skip waiting time right now!",
        AdminOrder::Respawn if status == status::DEAD => {
            grand_boss::handle_grand_boss_respawn(world, ANTHARAS);
            "Antharas: Antharas has been respawned."
        }
        AdminOrder::Respawn => "Antharas: You can't respawn antharas while antharas is alive!",
        AdminOrder::DespawnMinions if status == status::IN_FIGHT => {
            if let Some(mut ctx) = script_ctx(world, antharas) {
                despawn_behemoths(&mut ctx);
            }
            "Antharas: All minions have been deleted!"
        }
        AdminOrder::DespawnMinions => "Antharas: You can't despawn minions right now!",
        AdminOrder::AbortFight if status == status::IN_FIGHT => {
            let mut players = players_in_zone(world, NEST_ZONE);
            players.retain(|&player| !is_gm(world, player));
            if let Some(mut ctx) = script_ctx(world, antharas) {
                give_up_fight(&mut ctx, players);
            }
            "Antharas: Fight has been aborted!"
        }
        AdminOrder::AbortFight => "Antharas: You can't abort fight right now!",
    }
}

pub struct Antharas;

impl QuestScript for Antharas {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Antharas"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Antharas"
    }
    fn start_npcs(&self) -> &[i32] {
        &[HEART_OF_WARDING, TELEPORT_CUBE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[HEART_OF_WARDING, TELEPORT_CUBE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[HEART_OF_WARDING]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[ANTHARAS, WEAK_ANTHARAS, NORMAL_ANTHARAS, STRONG_ANTHARAS]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[WEAK_ANTHARAS, NORMAL_ANTHARAS, STRONG_ANTHARAS]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[WEAK_ANTHARAS, NORMAL_ANTHARAS, STRONG_ANTHARAS]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("13001.html".to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match (event, ctx.npc_id) {
            ("ENTER", HEART_OF_WARDING) => enter_nest(ctx),
            ("EXIT", TELEPORT_CUBE) => {
                exit_nest(ctx.world, ctx.player);
                None
            }
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let antharas = ctx.npc;
        match name {
            "SPAWN_ANTHARAS" => start_fight(ctx.world),
            "SOCIAL" => show_to_nest(ctx.world, &social_action(antharas, 2)),
            "START_MOVE" => start_moving(ctx),
            "SET_REGEN" => regenerate(ctx),
            "CHECK_ATTACK" => check_attack(ctx),
            "SPAWN_MINION" => spawn_behemoth(ctx),
            "CLEAR_ZONE" => clear_zone(ctx),
            "MANAGE_SKILL" => cast_next_skill(ctx),
            _ => {
                let Some((_, shot)) = CAMERA_SHOTS.iter().find(|(timer, _)| *timer == name) else {
                    return;
                };
                show_camera(ctx.world, antharas, shot.view);
                if name == "CAMERA_3" {
                    show_to_nest(ctx.world, &social_action(antharas, 1));
                    ctx.start_script_timer("SOCIAL", 5200, antharas, 0, false);
                }
                ctx.start_script_timer(shot.next_timer, shot.next_delay_ms, antharas, 0, false);
            }
        }
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        let antharas = ctx.npc;
        ctx.start_script_timer("MANAGE_SKILL", 1000, antharas, 0, false);
    }

    /// Whoever he sees can become his next target, above all a healer.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        if !is_in_fight(ctx.world) || !is_playable(ctx.world, creature) {
            return;
        }
        let danger = danger_of_sight(ctx);
        remember_threat(ctx, creature, danger);
        cast_next_skill(ctx);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let player = ctx.player;
        if !is_in_fight(ctx.world) {
            throw_out(ctx, player);
            return;
        }
        ctx.world.antharas.last_attack_tick = ctx.world.tick;
        if !in_boss_zone(ctx.world, NEST_ZONE, player) {
            let (x, y, z) = CHEATER_EXIT;
            death::teleport_player(ctx.world, player, x, y, z);
        }
        if strider_needs_debuff(ctx.world, player) {
            cast_at(ctx, player, (ANTI_STRIDER, 1));
        }
        let damage = weighted_damage(ctx);
        remember_threat(ctx, player, damage);
        cast_next_skill(ctx);
    }
}
