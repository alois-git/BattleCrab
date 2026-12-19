//! Chest caught with a bait of wind (27) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00027_ChestCaughtWithABaitOfWind/Q00027_ChestCaughtWithABaitOfWind.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00027ChestCaughtWithABaitOfWind;

impl QuestScript for Q00027ChestCaughtWithABaitOfWind {
    fn id(&self) -> i32 {
        27
    }

    fn name(&self) -> &'static str {
        "Q00027_ChestCaughtWithABaitOfWind"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of wind"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00027_ChestCaughtWithABaitOfWind"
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
