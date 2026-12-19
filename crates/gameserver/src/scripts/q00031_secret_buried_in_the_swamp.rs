//! Secret Buried in the Swamp (31) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00031_SecretBuriedInTheSwamp/Q00031_SecretBuriedInTheSwamp.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00031SecretBuriedInTheSwamp;

impl QuestScript for Q00031SecretBuriedInTheSwamp {
    fn id(&self) -> i32 {
        31
    }

    fn name(&self) -> &'static str {
        "Q00031_SecretBuriedInTheSwamp"
    }

    fn description(&self) -> &'static str {
        "Secret Buried in the Swamp"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00031_SecretBuriedInTheSwamp"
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
