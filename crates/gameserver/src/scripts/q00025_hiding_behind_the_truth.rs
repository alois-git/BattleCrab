//! Hiding Behind the Truth (25) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00025_HidingBehindTheTruth/Q00025_HidingBehindTheTruth.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00025HidingBehindTheTruth;

impl QuestScript for Q00025HidingBehindTheTruth {
    fn id(&self) -> i32 {
        25
    }

    fn name(&self) -> &'static str {
        "Q00025_HidingBehindTheTruth"
    }

    fn description(&self) -> &'static str {
        "Hiding Behind the Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00025_HidingBehindTheTruth"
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
