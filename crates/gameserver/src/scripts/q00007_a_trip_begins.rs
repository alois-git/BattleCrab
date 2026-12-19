//! A Trip Begins (7) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00007_ATripBegins/Q00007_ATripBegins.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00007ATripBegins;

impl QuestScript for Q00007ATripBegins {
    fn id(&self) -> i32 {
        7
    }

    fn name(&self) -> &'static str {
        "Q00007_ATripBegins"
    }

    fn description(&self) -> &'static str {
        "A Trip Begins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00007_ATripBegins"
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
