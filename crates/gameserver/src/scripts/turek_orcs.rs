//! CT_0 `ai/others/TurekOrcs`: a hurt Turek orc may run to its flee point,
//! warn the orcs there and come back with them.
//!
//! The flee point is the NPC's `fleeX`/`fleeY`/`fleeZ` parameters. No
//! template or spawn of the CT_0 datapack sets them, so on this dist the orcs
//! never flee, exactly as in CT_0.
//!
//! The NPC variable `state` walks 0 → 1 (fleeing) → 2 (at the flee point,
//! warned the others) → 3 (going home, or a warned orc attacking) → removed.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::stats::Vitals;

const MOBS: [i32; 6] = [
    20494, // Turek War Hound
    20495, // Turek Orc Warlord
    20497, // Turek Orc Skirmisher
    20498, // Turek Orc Supplier
    20499, // Turek Orc Footman
    20500, // Turek Orc Sentinel
];

const MESSAGES: [&str; 21] = [
    "We shall see about that!",
    "I will definitely repay this humiliation!",
    "Retreat!",
    "Tactical retreat!",
    "Mass fleeing!",
    "It's stronger than expected!",
    "I'll kill you next time!",
    "I'll definitely kill you next time!",
    "Oh! How strong!",
    "Invader!",
    "There is no reason for you to kill me! I have nothing you need!",
    "Someday you will pay!",
    "I won't just stand still while you hit me.",
    "Stop hitting!",
    "It hurts to the bone!",
    "Am I the neighborhood drum for beating!",
    "Follow me if you want!",
    "Surrender!",
    "Oh, I'm dead!",
    "I'll be back!",
    "I'll give you ten million arena if you let me live!",
];

const STATE: &str = "state";
const IS_HIT: &str = "isHit";
const ATTACKER: &str = "attacker";
const FLEEING: i32 = 1;
const AT_FLEE_POINT: i32 = 2;
const GOING_HOME: i32 = 3;
const WARNING: &str = "WARNING";
const WARNING_RADIUS: i32 = 400;
const CHECK_STATE: &str = "checkState";
const CHECK_STATE_DELAY_MS: u64 = 15_000;
const WARNED_HATE: f64 = 99_999.0;

pub struct TurekOrcs;

impl QuestScript for TurekOrcs {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "TurekOrcs"
    }

    fn html_dir(&self) -> &'static str {
        ""
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn attack_npcs(&self) -> &[i32] {
        &MOBS
    }

    fn event_received_npcs(&self) -> &[i32] {
        &MOBS
    }

    fn move_finished_npcs(&self) -> &[i32] {
        &MOBS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if !name.eq_ignore_ascii_case(CHECK_STATE) || ctx.npc_is_dead() || ctx.npc_is_attacking(npc)
        {
            return;
        }
        if ctx.npc_current_hp(npc) > ctx.npc_max_hp(npc) * 0.7
            && ctx.npc_var_int(STATE) == AT_FLEE_POINT
        {
            ctx.set_npc_var_int(STATE, GOING_HOME);
            ctx.return_home(npc);
        } else {
            ctx.remove_npc_var(STATE);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let attacker = ctx.player;
        if !ctx.has_npc_var(IS_HIT) {
            ctx.set_npc_var_int(IS_HIT, 1);
            return;
        }
        let hp = ctx.npc_current_hp(npc);
        let max_hp = ctx.npc_max_hp(npc);
        let attacker_healthy = ctx
            .world
            .objects
            .get_component::<Vitals>(&attacker)
            .is_some_and(|v| v.cur_hp > f64::from(v.max_hp) * 0.25);
        if hp < max_hp * 0.5
            && hp > max_hp * 0.3
            && attacker_healthy
            && let Some((x, y, z)) = flee_point(ctx)
            && ctx.npc_var_int(STATE) == 0
            && ctx.roll(100) < 10
        {
            let message = MESSAGES[ctx.roll(MESSAGES.len() as i32) as usize];
            ctx.npc_say_text(message);
            ctx.disable_core_ai(npc, true);
            ctx.npc_set_running(npc);
            ctx.npc_move_to(npc, x, y, z);
            ctx.set_npc_var_int(STATE, FLEEING);
            ctx.set_npc_var_int(ATTACKER, attacker);
        }
    }

    fn on_event_received(&self, ctx: &mut QuestCtx, event: &str, _sender: i32, reference: i32) {
        let receiver = ctx.npc;
        if event != WARNING || ctx.npc_is_dead() || ctx.npc_is_attacking(receiver) || reference == 0
        {
            return;
        }
        let player_alive = ctx
            .world
            .objects
            .has_component::<crate::model::Player>(&reference)
            && !ctx.is_oid_dead(reference);
        if player_alive {
            ctx.set_npc_var_int(STATE, GOING_HOME);
            ctx.npc_set_running(receiver);
            ctx.add_damage_hate(receiver, reference, 0.0, WARNED_HATE);
            ctx.set_npc_attack_intention(receiver);
        }
    }

    fn on_move_finished(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let state = ctx.npc_var_int(STATE);
        if state == FLEEING {
            // Java reads the parameters with `getInt`, which throws when they
            // are missing; they are always set here, since only they start a
            // flight.
            let Some((x, y, z)) = flee_point(ctx) else {
                return;
            };
            let at_flee_point = ctx
                .npc_xyz(npc)
                .is_some_and(|(nx, ny, _)| nx == x && ny == y);
            if at_flee_point {
                ctx.disable_core_ai(npc, false);
                ctx.start_script_timer(CHECK_STATE, CHECK_STATE_DELAY_MS, npc, 0, false);
                ctx.set_npc_var_int(STATE, AT_FLEE_POINT);
                // `World.getPlayer(id)`: null once the attacker logged out.
                let attacker = ctx.npc_var_int(ATTACKER);
                let reference = if ctx.player_online(attacker) {
                    attacker
                } else {
                    0
                };
                ctx.broadcast_event(WARNING, WARNING_RADIUS, reference);
            } else {
                ctx.npc_move_to(npc, x, y, z);
            }
        } else if state == GOING_HOME && ctx.stays_in_spawn_loc(npc) {
            ctx.disable_core_ai(npc, false);
            ctx.remove_npc_var(STATE);
        }
    }
}

/// `fleeX`/`fleeY`/`fleeZ` of the NPC's parameters, when all three are set.
fn flee_point(ctx: &QuestCtx) -> Option<(i32, i32, i32)> {
    let has_all = ["fleeX", "fleeY", "fleeZ"]
        .iter()
        .all(|name| ctx.npc_has_param(name));
    has_all.then(|| {
        (
            ctx.npc_template_param_i32("fleeX", 0),
            ctx.npc_template_param_i32("fleeY", 0),
            ctx.npc_template_param_i32("fleeZ", 0),
        )
    })
}
