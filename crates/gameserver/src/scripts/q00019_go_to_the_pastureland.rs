//! Go to the Pastureland! (19) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00019_GoToThePastureland/Q00019_GoToThePastureland.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00019GoToThePastureland;

impl QuestScript for Q00019GoToThePastureland {
    fn id(&self) -> i32 {
        19
    }

    fn name(&self) -> &'static str {
        "Q00019_GoToThePastureland"
    }

    fn description(&self) -> &'static str {
        "Go to the Pastureland!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00019_GoToThePastureland"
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
