//! Lidia's Heart (23) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00023_LidiasHeart/Q00023_LidiasHeart.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00023LidiasHeart;

impl QuestScript for Q00023LidiasHeart {
    fn id(&self) -> i32 {
        23
    }

    fn name(&self) -> &'static str {
        "Q00023_LidiasHeart"
    }

    fn description(&self) -> &'static str {
        "Lidia's Heart"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00023_LidiasHeart"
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
