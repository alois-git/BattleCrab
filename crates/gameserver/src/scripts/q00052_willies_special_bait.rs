//! Willie's Special Bait (52) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00052_WilliesSpecialBait/Q00052_WilliesSpecialBait.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00052WilliesSpecialBait;

impl QuestScript for Q00052WilliesSpecialBait {
    fn id(&self) -> i32 {
        52
    }

    fn name(&self) -> &'static str {
        "Q00052_WilliesSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Willie's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00052_WilliesSpecialBait"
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
