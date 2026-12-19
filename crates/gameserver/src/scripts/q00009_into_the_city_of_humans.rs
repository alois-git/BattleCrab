//! Into the City of Humans (9) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00009_IntoTheCityOfHumans/Q00009_IntoTheCityOfHumans.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00009IntoTheCityOfHumans;

impl QuestScript for Q00009IntoTheCityOfHumans {
    fn id(&self) -> i32 {
        9
    }

    fn name(&self) -> &'static str {
        "Q00009_IntoTheCityOfHumans"
    }

    fn description(&self) -> &'static str {
        "Into the City of Humans"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00009_IntoTheCityOfHumans"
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
