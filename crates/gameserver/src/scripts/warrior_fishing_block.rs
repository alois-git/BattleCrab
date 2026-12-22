//! `ai/others/WarriorFishingBlock` — CT_0 port. The monsters a won fishing
//! fight sometimes pulls out of the water: two seconds after the spawn they
//! taunt and attack the fisher, and they leave after 50 seconds.

use crate::game_loop::activities::fishing::combat::CaughtBy;
use crate::game_loop::quests::{QuestCtx, QuestScript};

const MONSTERS: [i32; 8] = [
    18319, // Caught Frog
    18320, // Caught Undine
    18321, // Caught Rakul
    18322, // Caught Sea Giant
    18323, // Caught Sea Horse Soldier
    18324, // Caught Homunculus
    18325, // Caught Flava
    18326, // Caught Gigantic Eye
];

/// Java replaces `"$s1!"`, so only the third line gets the name (and loses
/// its "!"); the other two keep a literal "$s1" (kept).
const NPC_STRINGS_ON_SPAWN: [&str; 3] = [
    "Croak, Croak! Food like $s1 in this place?!",
    "$s1, How lucky I am!",
    "Pray that you caught a wrong fish $s1!",
];
const NPC_STRINGS_ON_ATTACK: [&str; 3] = [
    "Do you know what a frog tastes like?",
    "I will show you the power of a frog!",
    "I will swallow at a mouthful!",
];
const NPC_STRINGS_ON_KILL: [&str; 3] = [
    "Ugh, no chance. How could this elder pass away like this!",
    "Croak! Croak! A frog is dying!",
    "A frog tastes bad! Yuck!",
];

const SPAWN_TIMER: &str = "SPAWN";
const DESPAWN_TIMER: &str = "DESPAWN";
const SPAWN_DELAY_MS: u64 = 2000;
const DESPAWN_DELAY_MS: u64 = 50_000;
const CHANCE_TO_SHOUT_ON_ATTACK: i32 = 33;
const TAUNT_HATE: f64 = 2000.0;

pub struct WarriorFishingBlock;

impl QuestScript for WarriorFishingBlock {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "WarriorFishingBlock"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/WarriorFishingBlock"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.cancel_script_timer(SPAWN_TIMER, npc, 0);
        ctx.cancel_script_timer(DESPAWN_TIMER, npc, 0);
        ctx.start_script_timer(SPAWN_TIMER, SPAWN_DELAY_MS, npc, 0, false);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        match name {
            SPAWN_TIMER => {
                // `npc.getTarget()`: the fisher the monster was set on.
                let fisher = ctx
                    .world
                    .objects
                    .get_component::<CaughtBy>(&npc)
                    .map(|c| c.0)
                    .filter(|&p| ctx.world.objects.has_component::<crate::model::Player>(&p));
                let Some(fisher) = fisher else {
                    ctx.delete_npc();
                    return;
                };
                let fisher_name =
                    crate::game_loop::helpers::player_name_or_empty(ctx.world, fisher);
                let line = NPC_STRINGS_ON_SPAWN
                    [ctx.roll(NPC_STRINGS_ON_SPAWN.len() as i32) as usize]
                    .replace("$s1!", &fisher_name);
                ctx.broadcast_npc_text(npc, &line);
                ctx.add_damage_hate(npc, fisher, 0.0, TAUNT_HATE);
                ctx.set_npc_attack_intention(npc);
                ctx.start_script_timer(DESPAWN_TIMER, DESPAWN_DELAY_MS, npc, fisher, false);
            }
            DESPAWN_TIMER => ctx.delete_npc(),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.roll(100) < CHANCE_TO_SHOUT_ON_ATTACK {
            let line = NPC_STRINGS_ON_ATTACK[ctx.roll(NPC_STRINGS_ON_ATTACK.len() as i32) as usize];
            ctx.broadcast_npc_text(ctx.npc, line);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let line = NPC_STRINGS_ON_KILL[ctx.roll(NPC_STRINGS_ON_KILL.len() as i32) as usize];
        ctx.broadcast_npc_text(ctx.npc, line);
        // Keyed on the killer: a monster killed by someone other than its
        // fisher keeps its despawn timer (as in Java).
        let (npc, killer) = (ctx.npc, ctx.player);
        ctx.cancel_script_timer(DESPAWN_TIMER, npc, killer);
    }
}
