//! The Road Home (49) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00049_TheRoadHome/Q00049_TheRoadHome.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00049TheRoadHome;

impl QuestScript for Q00049TheRoadHome {
    fn id(&self) -> i32 {
        49
    }

    fn name(&self) -> &'static str {
        "Q00049_TheRoadHome"
    }

    fn description(&self) -> &'static str {
        "The Road Home"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00049_TheRoadHome"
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
