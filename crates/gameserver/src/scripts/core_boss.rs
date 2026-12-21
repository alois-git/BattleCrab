//! `ai/bosses/Core/Core`. When Core comes and goes is handled in
//! [`crate::game_loop::grand_boss`]; its minions come from the NPC template.

use crate::game_loop::npc::ai;
use crate::game_loop::npc::{self, minions};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::upkeep::global_vars;
use crate::model::components::combat::Immobilized;

pub(crate) const CORE: i32 = 29006;
pub(crate) const CORE_SPAWN: (i32, i32, i32) = (17726, 108915, -6480);
const TELEPORT_CUBE: i32 = 899099;

const CRUMA_TOWER_ENTRANCE: (i32, i32, i32) = (17253, 114232, -3440);
const CRUMA_TOWER_3RD_FLOOR: (i32, i32, i32) = (17719, 115590, -6584);
const TELEPORT_CUBE_SPAWNS: [(i32, i32, i32); 2] = [(16502, 110165, -6394), (18948, 110166, -6397)];
const TELEPORT_CUBE_LIFETIME_MS: u64 = 15 * 60 * 1000;

const MINION_CHECK_MS: u64 = 10_000;
const ROOM_CORNERS: [(i32, i32); 6] = [
    (17066, 108039),
    (18357, 108039),
    (19223, 108832),
    (19232, 110389),
    (16203, 110401),
    (16203, 108861),
];
const ROOM_MIN_Z: i32 = -6688;
const ROOM_MAX_Z: i32 = -6188;

/// The stored variable that tells whether Core was attacked since it spawned.
const CORE_ATTACKED: &str = "Core_Attacked";

fn is_in_room(x: i32, y: i32, z: i32) -> bool {
    let (xs, ys) = ROOM_CORNERS.iter().copied().unzip();
    let room = crate::data::spawn_data::Territory {
        form: crate::data::spawn_data::ZoneForm::NPoly { xs, ys },
        min_z: ROOM_MIN_Z,
        max_z: ROOM_MAX_Z,
    };
    room.contains_2d(x, y) && (ROOM_MIN_Z..=ROOM_MAX_Z).contains(&z)
}

/// Brings back the minions that left the room and makes them forget their
/// targets.
fn return_minions(ctx: &mut QuestCtx) {
    let Some(core) = maybe_position(ctx.world, ctx.npc) else {
        return;
    };
    for minion in minions::live_pack(ctx.world, ctx.npc) {
        let Some((x, y, z)) = ctx.object_pos(minion) else {
            continue;
        };
        if is_in_room(x, y, z) {
            continue;
        }
        ai::clear_aggro(ctx.world, minion);
        let x = core.x + ctx.roll_range(-100, 100);
        let y = core.y + ctx.roll_range(-100, 100);
        npc::relocate_npc(ctx.world, minion, x, y, core.z, core.heading);
    }
}

pub struct Core;

impl QuestScript for Core {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Core"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Core"
    }
    fn start_npcs(&self) -> &[i32] {
        &[TELEPORT_CUBE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[TELEPORT_CUBE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[TELEPORT_CUBE]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[CORE]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[CORE]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[CORE]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{TELEPORT_CUBE}.html"))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        // The client can send this link from any NPC.
        if ctx.npc_id != TELEPORT_CUBE {
            return None;
        }
        let (x, y, z) = match event {
            "TELEPORT floor3" => CRUMA_TOWER_3RD_FLOOR,
            "TELEPORT ground" => CRUMA_TOWER_ENTRANCE,
            _ => return None,
        };
        ctx.teleport_to(x, y, z);
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let core = ctx.npc;
        ctx.world.objects.add_components(&core, Immobilized);
        ctx.start_script_timer("MINION_CHECK", MINION_CHECK_MS, core, 0, true);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name != "MINION_CHECK" {
            return;
        }
        if ctx.npc_is_dead() {
            let core = ctx.npc;
            ctx.cancel_script_timer("MINION_CHECK", core, 0);
        } else {
            return_minions(ctx);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if global_vars::get_bool(ctx.world, CORE_ATTACKED, false) {
            if ctx.roll(100) == 0 {
                ctx.npc_say_text("Removing intruders.");
            }
            return;
        }
        global_vars::set(ctx.world, CORE_ATTACKED, true);
        ctx.npc_say_text("A non-permitted target has been discovered.");
        ctx.npc_say_text("Intruder removal system initiated.");
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        ctx.npc_say_text("A fatal error has occurred.");
        ctx.npc_say_text("System is being shut down...");
        ctx.npc_say_text("......");
        global_vars::set(ctx.world, CORE_ATTACKED, false);
        for (x, y, z) in TELEPORT_CUBE_SPAWNS {
            ctx.add_spawn(TELEPORT_CUBE, x, y, z, 0, false, TELEPORT_CUBE_LIFETIME_MS);
        }
    }
}
