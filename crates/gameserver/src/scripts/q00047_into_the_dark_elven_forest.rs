//! Into the Dark Forest (47) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00047_IntoTheDarkElvenForest/Q00047_IntoTheDarkElvenForest.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00047IntoTheDarkElvenForest;

impl QuestScript for Q00047IntoTheDarkElvenForest {
    fn id(&self) -> i32 {
        47
    }

    fn name(&self) -> &'static str {
        "Q00047_IntoTheDarkElvenForest"
    }

    fn description(&self) -> &'static str {
        "Into the Dark Forest"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00047_IntoTheDarkElvenForest"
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
