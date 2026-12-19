//! O'Fulle's Special Bait (51) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00051_OFullesSpecialBait/Q00051_OFullesSpecialBait.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00051OFullesSpecialBait;

impl QuestScript for Q00051OFullesSpecialBait {
    fn id(&self) -> i32 {
        51
    }

    fn name(&self) -> &'static str {
        "Q00051_OFullesSpecialBait"
    }

    fn description(&self) -> &'static str {
        "O'Fulle's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00051_OFullesSpecialBait"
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
