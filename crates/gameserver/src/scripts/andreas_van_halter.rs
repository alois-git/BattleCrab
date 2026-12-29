//! CT_0 `ai/areas/PaganTemple/AndreasVanHalter`: High Priestess van Halter
//! waits behind the altar doors of the Pagan Temple. Once 16 of the royal
//! guards on the balcony fall, the balcony doors close, the altar doors open
//! and she sacrifices the Ritual Offering in a short cinematic before the
//! fight. Left alone for five hours she resets.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::space::Position;
use crate::network::server_packets;
use std::sync::Mutex;

const BOSS: i32 = 29062;
const RITUAL_OFFERING: i32 = 32038;
const ALTAR_GATEKEEPER: i32 = 32051;
const CAMERA_DUMMY: i32 = 13014;
const CAPTAIN_ROYAL_GUARD_A: i32 = 22175;
const CAPTAIN_ROYAL_GUARD_B: i32 = 22188;
const ROYAL_GUARD_BALCONY: i32 = 22176;
const ROYAL_GUARD_AID: i32 = 22189;
const BOSS_AND_BALCONY_GUARDS: [i32; 5] = [
    BOSS,
    CAPTAIN_ROYAL_GUARD_A,
    CAPTAIN_ROYAL_GUARD_B,
    ROYAL_GUARD_BALCONY,
    ROYAL_GUARD_AID,
];

const BALCONY_DOOR_1: i32 = 19160014;
const BALCONY_DOOR_2: i32 = 19160015;
const ALTAR_DOOR_1: i32 = 19160016;
const ALTAR_DOOR_2: i32 = 19160017;

const RITUAL_VICTIM_SPAWN: (i32, i32, i32, i32) = (-16384, -53197, -10439, 15992);
const CAMERA_SPAWN: (i32, i32, i32) = (-16362, -53754, -10439);
const ALTAR_PLACES: [(i32, i32, i32); 3] = [
    (-16393, -53433, -10439),
    (-17150, -54064, -10439),
    (-15690, -54030, -10439),
];
const GUARD_PLACES: [(i32, i32, i32); 3] = [
    (-16385, -53268, -10439),
    (-17150, -54046, -10439),
    (-15690, -54030, -10439),
];
const GUARDS_AT_EACH_PLACE: [i32; 3] = [22191, 22192, 22193];
const GUARD_HEADING: i32 = 15992;

/// Below this part of her health she moves to another place at the altar.
struct Retreat {
    health_ratio: f64,
    places: &'static [(i32, i32, i32)],
    calls_guards: bool,
}
const RETREATS: [Retreat; 3] = [
    Retreat {
        health_ratio: 0.6,
        places: ALTAR_PLACES.split_at(1).1,
        calls_guards: true,
    },
    Retreat {
        health_ratio: 0.3,
        places: &ALTAR_PLACES,
        calls_guards: true,
    },
    Retreat {
        health_ratio: 0.1,
        places: ALTAR_PLACES.split_at(1).0,
        calls_guards: false,
    },
];
const REST_AFTER_RETREAT_MS: u64 = 10_000;

const ALTAR_GATEKEEPER_SPAWNS: [(i32, i32, i32, i32); 4] = [
    (-17248, -54832, -10424, 16384),
    (-15547, -54835, -10424, 16384),
    (-18116, -54831, -10579, 16384),
    (-14645, -54836, -10577, 16384),
];

const RITUAL_SKILL: i32 = 1168;
const RITUAL_SKILL_LEVEL: i32 = 7;
const BALCONY_KILLS_THRESHOLD: u32 = 16;
const FIGHT_RESET_DELAY_TICKS: u64 = 30 * 60 * TICKS_PER_SECOND;
/// When only the balcony was attacked.
const BALCONY_RESET_DELAY_TICKS: u64 = 5 * 60 * 60 * TICKS_PER_SECOND;
const RESET_CHECK_PERIOD_MS: u64 = 60_000;
const CAMERA_LIFETIME_MS: u64 = 30_000;
const RITUAL_HEADING: i32 = 16384;
/// Below the altar floor (-10439): she was dragged toward the balcony floor.
const ANTI_GLITCH_Z: i32 = -10500;
const ANTI_GLITCH_DOOR_RANGE: f64 = 200.0;

#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Status {
    #[default]
    Dormant,
    Cinematic,
    Fight,
}

#[derive(Default)]
struct AltarState {
    status: Status,
    balcony_kills: u32,
    last_attack_tick: u64,
    boss: i32,
    camera: i32,
    ritual_victim: i32,
    retreats: usize,
    last_attacker: i32,
    /// The gatekeepers, the offering, the camera and the guards she called,
    /// removed on a reset.
    spawned: Vec<i32>,
}

#[derive(Default)]
pub struct AndreasVanHalter {
    state: Mutex<AltarState>,
}

impl AndreasVanHalter {
    fn state(&self) -> std::sync::MutexGuard<'_, AltarState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl QuestScript for AndreasVanHalter {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "AndreasVanHalter"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/PaganTemple"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[BOSS]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[BOSS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &BOSS_AND_BALCONY_GUARDS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let (boss, camera, victim) = {
            let state = self.state();
            (state.boss, state.camera, state.ritual_victim)
        };
        match name {
            "CINEMATIC_1" => {
                if !is_alive(ctx, boss) || victim == 0 {
                    return;
                }
                if let Some(pos) = ctx.world.objects.get_component_mut::<Position>(&boss) {
                    pos.heading = RITUAL_HEADING;
                }
                let (x, y, z) = CAMERA_SPAWN;
                let camera = ctx
                    .add_spawn(CAMERA_DUMMY, x, y, z, 0, false, CAMERA_LIFETIME_MS)
                    .unwrap_or(0);
                if camera != 0 {
                    let mut state = self.state();
                    state.camera = camera;
                    state.spawned.push(camera);
                }
                ctx.npc_cast(boss, victim, RITUAL_SKILL, RITUAL_SKILL_LEVEL);
                ctx.world
                    .objects
                    .add_components(&boss, crate::model::components::combat::Immobilized);
                if let Some((bx, by, bz)) = position_of(ctx, boss) {
                    broadcast_from(
                        ctx,
                        boss,
                        &server_packets::play_sound_of_type_at(0, "BS04_A", boss, bx, by, bz),
                    );
                }
                self.show_camera(ctx, 1500, 88, 89, 0, 5000);
                ctx.start_script_timer("CINEMATIC_2", 300, boss, 0, false);
            }
            "CINEMATIC_2" => {
                if is_alive(ctx, victim) {
                    ctx.broadcast_social_action(victim, 1);
                    if let Some(vitals) = ctx
                        .world
                        .objects
                        .get_component_mut::<crate::model::components::stats::Vitals>(&victim)
                    {
                        vitals.cur_hp = 0.0;
                    }
                }
                self.show_camera(ctx, 1500, 88, 89, 0, 5000);
                ctx.start_script_timer("CINEMATIC_3", 300, boss, 0, false);
            }
            "CINEMATIC_3" => {
                if is_alive(ctx, victim) {
                    ctx.delete_npc_oid(victim);
                }
                self.state().ritual_victim = 0;
                self.show_camera(ctx, 450, 88, 3, 5500, 5000);
                ctx.start_script_timer("CINEMATIC_4", 9400, boss, 0, false);
            }
            "CINEMATIC_4" => {
                self.show_camera(ctx, 500, 88, 4, 5000, 5000);
                ctx.start_script_timer("CINEMATIC_5", 5000, boss, 0, false);
            }
            "CINEMATIC_5" => {
                self.show_camera(ctx, 3000, 88, 4, 6000, 5000);
                ctx.start_script_timer("CINEMATIC_END", 6000, boss, 0, false);
            }
            "CINEMATIC_END" => {
                // Her acolytes come from her template's minions.
                if boss != 0 {
                    ctx.world
                        .objects
                        .remove_component::<crate::model::components::combat::Immobilized>(&boss);
                }
                if camera != 0 {
                    ctx.delete_npc_oid(camera);
                }
                let mut state = self.state();
                state.camera = 0;
                state.status = Status::Fight;
            }
            "RESET_CHECK" => {
                let attacking_now = ctx
                    .world
                    .objects
                    .get_component::<crate::model::components::combat::AttackState>(&boss)
                    .is_some_and(|state| state.attack_end_tick > ctx.world.tick);
                let quiet_ticks = ctx.world.tick - self.state().last_attack_tick;
                let reset_delay_ticks = if self.state().status == Status::Dormant {
                    BALCONY_RESET_DELAY_TICKS
                } else {
                    FIGHT_RESET_DELAY_TICKS
                };
                if is_alive(ctx, boss) && !attacking_now && quiet_ticks >= reset_delay_ticks {
                    self.reset_raid(ctx);
                }
            }
            "END_REST" => self.end_rest(ctx),
            _ => {}
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let now = ctx.world.tick;
        {
            let mut state = self.state();
            state.boss = ctx.npc;
            state.status = Status::Dormant;
            state.balcony_kills = 0;
            state.last_attack_tick = now;
            state.retreats = 0;
        }
        set_doors_for_the_balcony(ctx);
        ctx.start_script_timer("RESET_CHECK", RESET_CHECK_PERIOD_MS, ctx.npc, 0, true);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.player == 0 {
            return;
        }
        {
            let mut state = self.state();
            state.last_attack_tick = ctx.world.tick;
            state.last_attacker = ctx.player;
        }
        let boss = ctx.npc;
        if self.retreat(ctx) {
            return;
        }
        let Some((x, y, z)) = position_of(ctx, boss) else {
            return;
        };
        let fallback = if z <= ANTI_GLITCH_Z {
            Some(ALTAR_PLACES[0])
        } else if door_within(ctx, ALTAR_DOOR_1, x, y) {
            Some(ALTAR_PLACES[2])
        } else if door_within(ctx, ALTAR_DOOR_2, x, y) {
            Some(ALTAR_PLACES[1])
        } else {
            None
        };
        if let Some((fx, fy, fz)) = fallback {
            ctx.npc_teleport(boss, fx, fy, fz);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.npc_id == BOSS {
            self.cleanup_raid(ctx);
            return;
        }
        let ritual_due = {
            let mut state = self.state();
            if state.status != Status::Dormant {
                return;
            }
            state.balcony_kills += 1;
            state.balcony_kills == BALCONY_KILLS_THRESHOLD
        };
        if ritual_due {
            self.trigger_ritual(ctx);
        }
    }
}

impl AndreasVanHalter {
    fn trigger_ritual(&self, ctx: &mut QuestCtx) {
        let boss = self.state().boss;
        if !is_alive(ctx, boss) {
            return;
        }
        {
            let mut state = self.state();
            state.status = Status::Cinematic;
            state.last_attack_tick = ctx.world.tick;
        }
        for (door, open) in [
            (BALCONY_DOOR_1, false),
            (BALCONY_DOOR_2, false),
            (ALTAR_DOOR_1, true),
            (ALTAR_DOOR_2, true),
        ] {
            crate::game_loop::npc::doors::set_door_by_id(ctx.world, door, open);
        }
        let mut spawned = Vec::new();
        for (x, y, z, heading) in ALTAR_GATEKEEPER_SPAWNS {
            spawned.extend(ctx.add_spawn(ALTAR_GATEKEEPER, x, y, z, heading, false, 0));
        }
        let (x, y, z, heading) = RITUAL_VICTIM_SPAWN;
        let victim = ctx
            .add_spawn(RITUAL_OFFERING, x, y, z, heading, false, 0)
            .unwrap_or(0);
        if victim != 0 {
            spawned.push(victim);
        }
        {
            let mut state = self.state();
            state.ritual_victim = victim;
            state.spawned.extend(spawned);
        }
        ctx.start_script_timer("CINEMATIC_1", 3000, boss, 0, false);
    }

    /// She moves to another place at the altar, calls her guards and rests.
    fn retreat(&self, ctx: &mut QuestCtx) -> bool {
        let boss = ctx.npc;
        let Some(retreat) = RETREATS.get(self.state().retreats) else {
            return false;
        };
        if ctx.npc_current_hp(boss) >= ctx.npc_max_hp(boss) * retreat.health_ratio {
            return false;
        }
        self.state().retreats += 1;
        let (x, y, z) = retreat.places[ctx.roll(retreat.places.len() as i32) as usize];
        crate::game_loop::npc::ai::clear_aggro(ctx.world, boss);
        ctx.npc_teleport(boss, x, y, z);
        set_core_ai_disabled(ctx, boss, true);
        ctx.start_script_timer("END_REST", REST_AFTER_RETREAT_MS, boss, 0, false);
        if retreat.calls_guards {
            for (x, y, z) in GUARD_PLACES {
                for guard in GUARDS_AT_EACH_PLACE {
                    let guard = ctx.add_spawn(guard, x, y, z, GUARD_HEADING, false, 0);
                    self.state().spawned.extend(guard);
                }
            }
        }
        true
    }

    fn end_rest(&self, ctx: &mut QuestCtx) {
        let (boss, attacker, status) = {
            let state = self.state();
            (state.boss, state.last_attacker, state.status)
        };
        if !is_alive(ctx, boss) {
            return;
        }
        ctx.cancel_script_timer("END_REST", boss, 0);
        set_core_ai_disabled(ctx, boss, false);
        if status != Status::Dormant && is_alive(ctx, attacker) {
            crate::scripts::mob_behaviours::add_attack_desire(ctx, boss, attacker);
        }
    }

    fn reset_raid(&self, ctx: &mut QuestCtx) {
        let now = ctx.world.tick;
        let boss = {
            let mut state = self.state();
            state.status = Status::Dormant;
            state.balcony_kills = 0;
            state.last_attack_tick = now;
            state.retreats = 0;
            state.boss
        };
        self.end_rest(ctx);
        crate::game_loop::npc::ai::clear_aggro(ctx.world, boss);
        // After a failed raid she returns to her spot.
        let spawn_loc = ctx
            .world
            .objects
            .get_component::<crate::model::npc::Npc>(&boss)
            .map(|npc| npc.spawn_loc);
        if let Some((x, y, z)) = spawn_loc {
            ctx.npc_teleport(boss, x, y, z);
        }
        self.despawn_ephemeral(ctx);
        set_doors_for_the_balcony(ctx);
    }

    fn cleanup_raid(&self, ctx: &mut QuestCtx) {
        let boss = {
            let mut state = self.state();
            state.status = Status::Dormant;
            state.balcony_kills = 0;
            state.boss
        };
        self.despawn_ephemeral(ctx);
        set_doors_for_the_balcony(ctx);
        ctx.cancel_script_timer("RESET_CHECK", boss, 0);
        self.state().boss = 0;
    }

    fn despawn_ephemeral(&self, ctx: &mut QuestCtx) {
        let spawned = {
            let mut state = self.state();
            state.camera = 0;
            state.ritual_victim = 0;
            std::mem::take(&mut state.spawned)
        };
        for npc in spawned {
            if is_alive(ctx, npc) {
                ctx.delete_npc_oid(npc);
            }
        }
    }

    /// CT_0's 11-argument `SpecialCamera`, which writes its `range` argument
    /// as the duration.
    fn show_camera(
        &self,
        ctx: &QuestCtx,
        distance: i32,
        yaw: i32,
        pitch: i32,
        turn_ms: i32,
        hold_ms: i32,
    ) {
        let (boss, camera) = {
            let state = self.state();
            (state.boss, state.camera)
        };
        if camera == 0 || boss == 0 {
            return;
        }
        let packet = server_packets::special_camera(
            camera, distance, yaw, pitch, turn_ms, 0, hold_ms, 0, 1, 0, 0, 0,
        );
        broadcast_from(ctx, boss, &packet);
    }
}

fn set_doors_for_the_balcony(ctx: &mut QuestCtx) {
    for (door, open) in [
        (BALCONY_DOOR_1, true),
        (BALCONY_DOOR_2, true),
        (ALTAR_DOOR_1, false),
        (ALTAR_DOOR_2, false),
    ] {
        crate::game_loop::npc::doors::set_door_by_id(ctx.world, door, open);
    }
}

fn set_core_ai_disabled(ctx: &mut QuestCtx, npc: i32, disabled: bool) {
    let npc = ctx
        .world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&npc);
    if let Some(npc) = npc {
        npc.core_ai_disabled = disabled;
    }
}

fn door_within(ctx: &QuestCtx, door_id: i32, x: i32, y: i32) -> bool {
    crate::game_loop::npc::doors::find_shared_door(ctx.world, door_id)
        .and_then(|door| position_of(ctx, door))
        .is_some_and(|(dx, dy, _)| {
            f64::from(dx - x).hypot(f64::from(dy - y)) <= ANTI_GLITCH_DOOR_RANGE
        })
}

fn is_alive(ctx: &QuestCtx, npc: i32) -> bool {
    npc != 0
        && ctx.world.objects.contains_id(&npc)
        && !crate::game_loop::helpers::is_dead(ctx.world, npc)
}

fn position_of(ctx: &QuestCtx, oid: i32) -> Option<(i32, i32, i32)> {
    ctx.world
        .objects
        .get_component::<Position>(&oid)
        .map(|pos| (pos.x, pos.y, pos.z))
}

fn broadcast_from(ctx: &QuestCtx, oid: i32, packet: &[u8]) {
    crate::game_loop::net::broadcast::broadcast_from(ctx.world, oid, packet);
}
