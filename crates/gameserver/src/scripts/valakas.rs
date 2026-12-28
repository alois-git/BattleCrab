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
use crate::game_loop::npc::{self, ai, cast};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::visible_creatures;
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::Player;
use crate::model::components::combat::Casting;
use crate::model::components::player::AdminFlags;
use crate::model::components::skills::Buffs;
use crate::model::components::summons::ServitorOf;
use crate::network::server_packets::{
    ex_show_screen_message, play_music, social_action, special_camera,
};
use crate::world::World;

pub(crate) const VALAKAS: i32 = 29028;
const TELEPORT_CUBE: i32 = 31759;
const REGENERATION: i32 = 4691;
const LAVA_SKIN: i32 = 4680;

const REGULAR_SKILLS: [i32; 4] = [4681, 4682, 4683, 4689];
const LOW_HP_SKILLS: [i32; 5] = [4681, 4682, 4683, 4689, 4690];
const CROWD_SKILLS: [i32; 7] = [4683, 4684, 4685, 4686, 4688, 4689, 4690];
const CROWD_RANGE: f64 = 1200.0;
const CROWD_SIZE: usize = 20;
const MIN_SKILL_RANGE: i32 = 600;
const WANDER_RANGE: i32 = 1400;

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
const HIDING_PLACE: (i32, i32, i32) = (220963, -104895, -1620);
const EJECTED_ATTACKER_PLACE: (i32, i32, i32) = (150037, -57255, -2976);
const LAIR_CENTER: (i32, i32, i32) = (212852, -114842, -1632);
/// Where he waits after a fight nobody finished.
const RESTING_PLACE: (i32, i32, i32) = (-105200, -253104, -15264);

const MINUTE_MS: u64 = 60_000;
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
    target: i32,
    /// Players let into the lair. CT_0's teleporter keeps this count.
    pub(crate) players_entered: u32,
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

fn oust_all_players(world: &mut World) {
    for player in players_in_zone(world, LAIR_ZONE) {
        crate::game_loop::npc::bosses::common::send_to_town(world, player);
    }
}

/// He came back or the server started. CT_0's constructor and `onSpawn`.
pub(crate) fn on_boss_spawned(world: &mut World, valakas: i32) {
    let status = status_of(world);
    let wait_ms = world.cfg.grand_boss.valakas_wait_minutes.max(0) as u64 * MINUTE_MS;
    if status == status::DORMANT {
        world.valakas.players_entered = 0;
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
        after(&mut ctx, "VALAKAS_START_ENCOUNTER", wait_ms, valakas);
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
    every(ctx, "VALAKAS_REGEN_TICK", REGEN_TICK_MS, valakas);
    every(ctx, "VALAKAS_SKILL_TICK", SKILL_TICK_MS, valakas);
    if !ctx.world.cfg.grand_boss.valakas_recognizes_hero {
        return;
    }
    let players = players_in_zone(ctx.world, LAIR_ZONE);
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
    let (hp, max_hp) = helpers::hp_pair(ctx.world, valakas).unwrap_or((1.0, 1.0));
    let current = regen_level(ctx.world, valakas);
    let wanted = if hp < max_hp / 4.0 {
        4
    } else if hp < max_hp * 2.0 / 4.0 {
        3
    } else if hp < max_hp * 3.0 / 4.0 {
        2
    } else {
        1
    };
    if current != wanted {
        cast::do_cast(ctx.world, valakas, Some(valakas), REGENERATION, wanted);
    }
}

/// Fifteen minutes without an attack.
fn give_up_fight(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    set_idle(ctx.world, valakas);
    let (x, y, z) = RESTING_PLACE;
    npc::relocate_npc(ctx.world, valakas, x, y, z, 0);
    grand_boss::set_status(ctx.world, VALAKAS, status::DORMANT);
    helpers::restore_hp_mp(ctx.world, valakas);
    grand_boss::store_place_and_health(ctx.world, VALAKAS);
    oust_all_players(ctx.world);
    ctx.cancel_script_timer("VALAKAS_REGEN_TICK", valakas, 0);
    ctx.cancel_script_timer("VALAKAS_SKILL_TICK", valakas, 0);
    ctx.world.valakas.players_entered = 0;
}

fn is_valid_target(world: &World, valakas: i32, oid: i32) -> bool {
    let objects = &world.objects;
    let is_playable =
        objects.has_component::<Player>(&oid) || objects.has_component::<ServitorOf>(&oid);
    let is_hidden = objects
        .get_component::<AdminFlags>(&oid)
        .is_some_and(|flags| flags.hidden);
    let near = match (
        crate::game_loop::space::position::region_cell_of(world, valakas),
        crate::game_loop::space::position::region_cell_of(world, oid),
    ) {
        (Some(a), Some(b)) => crate::world::regions_adjacent(a, b),
        _ => false,
    };
    is_playable && !is_hidden && !is_dead(world, oid) && near
}

fn random_target(ctx: &mut QuestCtx) -> i32 {
    let valakas = ctx.npc;
    let candidates: Vec<i32> = visible_creatures(ctx.world, valakas)
        .into_iter()
        .filter(|&oid| is_valid_target(ctx.world, valakas, oid))
        .collect();
    if candidates.is_empty() {
        return 0;
    }
    candidates[ctx.roll(candidates.len() as i32) as usize]
}

fn pick<const N: usize>(ctx: &QuestCtx, skills: [i32; N]) -> i32 {
    skills[ctx.roll(N as i32) as usize]
}

fn pick_skill(ctx: &mut QuestCtx) -> i32 {
    let valakas = ctx.npc;
    let (hp, max_hp) = helpers::hp_pair(ctx.world, valakas).unwrap_or((1.0, 1.0));
    let hp_percent = (hp / max_hp * 100.0) as i32;
    let has_lava_skin = crate::game_loop::abnormal::has_buff(ctx.world, valakas, LAVA_SKIN);
    if hp_percent < 75 && ctx.roll(150) == 0 && !has_lava_skin {
        return LAVA_SKIN;
    }
    let near = ctx.world.in_game_player_oids().filter(|&oid| {
        oid != valakas && crate::geo::distance::within_3d(ctx.world, valakas, oid, CROWD_RANGE)
    });
    if near.count() >= CROWD_SIZE {
        return pick(ctx, CROWD_SKILLS);
    }
    if hp_percent > 50 {
        pick(ctx, REGULAR_SKILLS)
    } else {
        pick(ctx, LOW_HP_SKILLS)
    }
}

/// `callSkillAI`.
fn use_skill(ctx: &mut QuestCtx) {
    let valakas = ctx.npc;
    if is_invul(ctx.world, valakas) || ctx.world.objects.has_component::<Casting>(&valakas) {
        return;
    }
    let target = ctx.world.valakas.target;
    if target == 0 || !is_valid_target(ctx.world, valakas, target) || ctx.roll(10) == 0 {
        ctx.world.valakas.target = random_target(ctx);
    }
    let target = ctx.world.valakas.target;
    if target == 0 {
        if ctx.roll(10) == 0
            && let Some((x, y, z)) = ctx.object_pos(valakas)
        {
            let dx = ctx.roll_range(-WANDER_RANGE, WANDER_RANGE);
            let dy = ctx.roll_range(-WANDER_RANGE, WANDER_RANGE);
            ctx.npc_move_to(valakas, x + dx, y + dy, z);
        }
        return;
    }
    let skill_id = pick_skill(ctx);
    let skill_range = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, 1)
        .map_or(0, |skill| skill.cast_range)
        .max(MIN_SKILL_RANGE);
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
        ctx.npc_move_to(valakas, x, y, z);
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
            "VALAKAS_SKILL_TICK" => use_skill(ctx),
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
        // Like Antharas's, CT_0's script hears nothing of the skills he casts
        // on himself.
        if ctx.player == 0 {
            return;
        }
        let valakas = ctx.npc;
        after(ctx, "VALAKAS_SKILL_TICK", 1000, valakas);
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
            death::player_do_die(ctx.world, attacker, attacker);
            return;
        }
        if is_invul(ctx.world, valakas) {
            return;
        }
        if status_of(ctx.world) != status::FIGHTING {
            let (x, y, z) = EJECTED_ATTACKER_PLACE;
            death::teleport_player(ctx.world, attacker, x, y, z);
            return;
        }
        if strider_needs_debuff(ctx.world, attacker) {
            cast::do_cast(ctx.world, valakas, Some(attacker), ANTI_STRIDER, 1);
        }
        ctx.world.valakas.last_attack_tick = ctx.world.tick;
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        on_killed(ctx);
    }
}
