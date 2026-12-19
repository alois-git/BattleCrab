//! Chest caught with a bait of earth (29) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00029_ChestCaughtWithABaitOfEarth/Q00029_ChestCaughtWithABaitOfEarth.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00029ChestCaughtWithABaitOfEarth;

impl QuestScript for Q00029ChestCaughtWithABaitOfEarth {
    fn id(&self) -> i32 {
        29
    }

    fn name(&self) -> &'static str {
        "Q00029_ChestCaughtWithABaitOfEarth"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of earth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00029_ChestCaughtWithABaitOfEarth"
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
