//! Light and Darkness (17) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00017_LightAndDarkness/Q00017_LightAndDarkness.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00017LightAndDarkness;

impl QuestScript for Q00017LightAndDarkness {
    fn id(&self) -> i32 {
        17
    }

    fn name(&self) -> &'static str {
        "Q00017_LightAndDarkness"
    }

    fn description(&self) -> &'static str {
        "Light and Darkness"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00017_LightAndDarkness"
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
