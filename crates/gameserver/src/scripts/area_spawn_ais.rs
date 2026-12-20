//! Two CT_0 area scripts that only act when their NPC spawns:
//!
//! - `CorpseOfDeadman` (`ai/areas/ForestOfTheDead`): the corpse falls dead as
//!   soon as it appears.
//! - `AltarGatekeeper` (`ai/areas/PaganTemple`): the gatekeeper announces the
//!   open door, at most once every 30 seconds whichever gatekeeper spawns.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::game_loop::quests::{QuestCtx, QuestScript};

const CORPSE_OF_DEADMAN: i32 = 18119;

pub struct CorpseOfDeadman;

impl QuestScript for CorpseOfDeadman {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CorpseOfDeadman"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/ForestOfTheDead"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[CORPSE_OF_DEADMAN]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// `npc.disableCoreAI(true); npc.doDie(null)`: a corpse has no AI to stop.
    fn on_spawn(&self, ctx: &mut QuestCtx) {
        crate::game_loop::npc::npc_do_die(ctx.world, ctx.npc, 0);
    }
}

const ALTAR_GATEKEEPER: i32 = 32051;
const SHOUT_COOLDOWN: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct AltarGatekeeper {
    last_shout: Mutex<Option<Instant>>,
}

impl QuestScript for AltarGatekeeper {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "AltarGatekeeper"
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
        &[ALTAR_GATEKEEPER]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let now = Instant::now();
        {
            let mut last = self.last_shout.lock().unwrap_or_else(|e| e.into_inner());
            if last.is_some_and(|at| now.duration_since(at) < SHOUT_COOLDOWN) {
                return;
            }
            *last = Some(now);
        }
        ctx.broadcast_npc_text(ctx.npc, "The door to the 3rd floor of the altar is now open.");
    }
}
