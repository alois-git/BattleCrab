//! Sweet Whispers (15) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00015_SweetWhispers/Q00015_SweetWhispers.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00015SweetWhispers;

impl QuestScript for Q00015SweetWhispers {
    fn id(&self) -> i32 {
        15
    }

    fn name(&self) -> &'static str {
        "Q00015_SweetWhispers"
    }

    fn description(&self) -> &'static str {
        "Sweet Whispers"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00015_SweetWhispers"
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
