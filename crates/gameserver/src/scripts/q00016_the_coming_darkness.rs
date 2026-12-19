//! The Coming Darkness (16) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00016_TheComingDarkness/Q00016_TheComingDarkness.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00016TheComingDarkness;

impl QuestScript for Q00016TheComingDarkness {
    fn id(&self) -> i32 {
        16
    }

    fn name(&self) -> &'static str {
        "Q00016_TheComingDarkness"
    }

    fn description(&self) -> &'static str {
        "The Coming Darkness"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00016_TheComingDarkness"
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
