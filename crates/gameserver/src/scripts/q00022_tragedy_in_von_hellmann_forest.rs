//! Tragedy in von Hellmann Forest (22) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00022_TragedyInVonHellmannForest/Q00022_TragedyInVonHellmannForest.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00022TragedyInVonHellmannForest;

impl QuestScript for Q00022TragedyInVonHellmannForest {
    fn id(&self) -> i32 {
        22
    }

    fn name(&self) -> &'static str {
        "Q00022_TragedyInVonHellmannForest"
    }

    fn description(&self) -> &'static str {
        "Tragedy in von Hellmann Forest"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00022_TragedyInVonHellmannForest"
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
