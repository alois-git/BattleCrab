//! Linnaeus' Special Bait (53) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00053_LinnaeusSpecialBait/Q00053_LinnaeusSpecialBait.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00053LinnaeusSpecialBait;

impl QuestScript for Q00053LinnaeusSpecialBait {
    fn id(&self) -> i32 {
        53
    }

    fn name(&self) -> &'static str {
        "Q00053_LinnaeusSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Linnaeus' Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00053_LinnaeusSpecialBait"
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
