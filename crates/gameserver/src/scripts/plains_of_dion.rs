//! The Delu Lizardmen near Floran challenge players of about their level on sight. If a
//! player hits one that is already fighting someone else, every idle monster within 600
//! attacks that player for 20 seconds.

use super::mob_behaviours::add_attack_desire;
use super::monster_ais::{creatures_in_range, is_dead};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::npc::{AggroList, NpcAi, NpcIntention};
use crate::world::World;

const DELU_LIZARDMEN: [i32; 3] = [
    21104, // Delu Lizardman Supplier
    21105, // Delu Lizardman Special Agent
    21107, // Delu Lizardman Commander
];

const DUEL_OVER_TIMER: &str = "DUEL_OVER";
const DUEL_MS: u64 = 20_000;
const ASSIST_RANGE: f64 = 600.0;
/// A player this many levels away (or more) is not challenged.
const CHALLENGE_LEVEL_GAP: i32 = 2;

const CHALLENGE_MSG: [&str; 5] = [
    "$s1! Come on, I'll take you on!",
    "$s1! I'll deal with you myself!",
    "$s1! This is personal!",
    "$s1! Leave us alone! This is between us!",
    "$s1! Killing you will be a pleasure!",
];

const MONSTERS_MSG: [&str; 5] = [
    "$s1! How dare you interrupt our fight! Hey guys, help!",
    "$s1! Hey! We're having a duel here!",
    "The duel is over! Attack!",
    "Foul! Kill the coward!",
    "How dare you interrupt a sacred duel! You must be taught a lesson!",
];

const MONSTERS_ASSIST_MSG: [&str; 3] = [
    "Die, you coward!",
    "What are you looking at?",
    "Kill the coward!",
];

pub struct PlainsOfDion;

fn player_name(world: &World, oid: i32) -> Option<String> {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .map(|p| p.name.clone())
}

fn player_level(world: &World, oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .map(|p| p.level)
}

fn is_attacking_or_casting(world: &World, oid: i32) -> bool {
    is_attacking(world, oid)
        || world
            .objects
            .has_component::<crate::model::components::combat::Casting>(&oid)
}

fn is_attacking(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&oid)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack)
}

/// An NPC targets the creature it hates most.
fn npc_target(world: &World, oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<AggroList>(&oid)
        .and_then(|a| a.most_hated())
}

impl QuestScript for PlainsOfDion {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "PlainsOfDion"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/PlainsOfDion"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &DELU_LIZARDMEN
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &DELU_LIZARDMEN
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == DUEL_OVER_TIMER && ctx.npc != 0 {
            ctx.set_npc_script_value(0);
        }
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let npc = ctx.npc;
        let Some(level) = player_level(ctx.world, creature) else {
            return;
        };
        if is_dead(ctx.world, npc) || (level - ctx.npc_level()).abs() >= CHALLENGE_LEVEL_GAP {
            return;
        }
        if is_attacking_or_casting(ctx.world, npc) {
            return;
        }
        let name = player_name(ctx.world, creature).unwrap_or_default();
        let line =
            CHALLENGE_MSG[ctx.roll(CHALLENGE_MSG.len() as i32) as usize].replace("$s1", &name);
        ctx.broadcast_npc_text(npc, &line);
        add_attack_desire(ctx, npc, creature);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let attacker = ctx.player;
        let opponent = npc_target(ctx.world, npc);
        if ctx.attack_is_summon()
            || opponent.is_none()
            || opponent == Some(attacker)
            || ctx.npc_script_value() != 0
        {
            return;
        }
        let i = ctx.roll(MONSTERS_MSG.len() as i32) as usize;
        let line = if i < 2 {
            MONSTERS_MSG[i].replace("$s1", &player_name(ctx.world, attacker).unwrap_or_default())
        } else {
            MONSTERS_MSG[i].to_string()
        };
        ctx.broadcast_npc_text(npc, &line);
        ctx.set_npc_script_value(attacker);
        ctx.start_script_timer(DUEL_OVER_TIMER, DUEL_MS, npc, 0, false);

        for monster in creatures_in_range(ctx.world, npc, ASSIST_RANGE) {
            let Some(template) = ctx
                .world
                .objects
                .get_component::<crate::model::npc::Npc>(&monster)
                .and_then(|n| ctx.world.data.npc_data.get(n.npc_id))
            else {
                continue;
            };
            if !template.is_monster()
                || template.is_raid()
                || is_dead(ctx.world, monster)
                || is_attacking(ctx.world, monster)
            {
                continue;
            }
            let line = MONSTERS_ASSIST_MSG[ctx.roll(MONSTERS_ASSIST_MSG.len() as i32) as usize];
            ctx.broadcast_npc_text(monster, line);
            add_attack_desire(ctx, monster, attacker);
        }
    }
}
