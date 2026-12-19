//! Chest caught with a bait of icy air (28) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00028_ChestCaughtWithABaitOfIcyAir/Q00028_ChestCaughtWithABaitOfIcyAir.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00028ChestCaughtWithABaitOfIcyAir;

impl QuestScript for Q00028ChestCaughtWithABaitOfIcyAir {
    fn id(&self) -> i32 {
        28
    }

    fn name(&self) -> &'static str {
        "Q00028_ChestCaughtWithABaitOfIcyAir"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of icy air"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00028_ChestCaughtWithABaitOfIcyAir"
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
