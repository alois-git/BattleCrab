//! Walk of Fate (112) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00112_WalkOfFate/Q00112_WalkOfFate.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00112WalkOfFate;

impl QuestScript for Q00112WalkOfFate {
    fn id(&self) -> i32 {
        112
    }

    fn name(&self) -> &'static str {
        "Q00112_WalkOfFate"
    }

    fn description(&self) -> &'static str {
        "Walk of Fate"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00112_WalkOfFate"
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
