//! Chest caught with a bait of fire (30) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00030_ChestCaughtWithABaitOfFire/Q00030_ChestCaughtWithABaitOfFire.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00030ChestCaughtWithABaitOfFire;

impl QuestScript for Q00030ChestCaughtWithABaitOfFire {
    fn id(&self) -> i32 {
        30
    }

    fn name(&self) -> &'static str {
        "Q00030_ChestCaughtWithABaitOfFire"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of fire"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00030_ChestCaughtWithABaitOfFire"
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
