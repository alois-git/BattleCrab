//! Forgotten Truth (106) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00106_ForgottenTruth/Q00106_ForgottenTruth.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00106ForgottenTruth;

impl QuestScript for Q00106ForgottenTruth {
    fn id(&self) -> i32 {
        106
    }

    fn name(&self) -> &'static str {
        "Q00106_ForgottenTruth"
    }

    fn description(&self) -> &'static str {
        "Forgotten Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00106_ForgottenTruth"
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
