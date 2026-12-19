//! Miner's Favor (5) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00005_MinersFavor/Q00005_MinersFavor.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00005MinersFavor;

impl QuestScript for Q00005MinersFavor {
    fn id(&self) -> i32 {
        5
    }

    fn name(&self) -> &'static str {
        "Q00005_MinersFavor"
    }

    fn description(&self) -> &'static str {
        "Miner's Favor"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00005_MinersFavor"
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(ctx.no_quest_html())
    }
}
