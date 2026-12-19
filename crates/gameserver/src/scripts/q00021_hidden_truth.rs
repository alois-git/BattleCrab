//! Hidden Truth (21) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00021_HiddenTruth/Q00021_HiddenTruth.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00021HiddenTruth;

impl QuestScript for Q00021HiddenTruth {
    fn id(&self) -> i32 {
        21
    }

    fn name(&self) -> &'static str {
        "Q00021_HiddenTruth"
    }

    fn description(&self) -> &'static str {
        "Hidden Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00021_HiddenTruth"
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
