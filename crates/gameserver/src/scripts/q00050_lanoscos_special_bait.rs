//! Lanosco's Special Bait (50) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00050_LanoscosSpecialBait/Q00050_LanoscosSpecialBait.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00050LanoscosSpecialBait;

impl QuestScript for Q00050LanoscosSpecialBait {
    fn id(&self) -> i32 {
        50
    }

    fn name(&self) -> &'static str {
        "Q00050_LanoscosSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Lanosco's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00050_LanoscosSpecialBait"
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
