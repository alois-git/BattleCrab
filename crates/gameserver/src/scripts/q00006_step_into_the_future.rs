//! Step into the Future (6) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00006_StepIntoTheFuture/Q00006_StepIntoTheFuture.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00006StepIntoTheFuture;

impl QuestScript for Q00006StepIntoTheFuture {
    fn id(&self) -> i32 {
        6
    }

    fn name(&self) -> &'static str {
        "Q00006_StepIntoTheFuture"
    }

    fn description(&self) -> &'static str {
        "Step into the Future"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00006_StepIntoTheFuture"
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
