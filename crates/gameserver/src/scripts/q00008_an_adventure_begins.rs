//! An Adventure Begins (8) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00008_AnAdventureBegins/Q00008_AnAdventureBegins.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00008AnAdventureBegins;

impl QuestScript for Q00008AnAdventureBegins {
    fn id(&self) -> i32 {
        8
    }

    fn name(&self) -> &'static str {
        "Q00008_AnAdventureBegins"
    }

    fn description(&self) -> &'static str {
        "An Adventure Begins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00008_AnAdventureBegins"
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
