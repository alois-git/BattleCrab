//! Will the Seal be Broken? (3) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00003_WillTheSealBeBroken/Q00003_WillTheSealBeBroken.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00003WillTheSealBeBroken;

impl QuestScript for Q00003WillTheSealBeBroken {
    fn id(&self) -> i32 {
        3
    }

    fn name(&self) -> &'static str {
        "Q00003_WillTheSealBeBroken"
    }

    fn description(&self) -> &'static str {
        "Will the Seal be Broken?"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00003_WillTheSealBeBroken"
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
