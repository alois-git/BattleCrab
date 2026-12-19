//! Merciless Punishment (107) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00107_MercilessPunishment/Q00107_MercilessPunishment.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00107MercilessPunishment;

impl QuestScript for Q00107MercilessPunishment {
    fn id(&self) -> i32 {
        107
    }

    fn name(&self) -> &'static str {
        "Q00107_MercilessPunishment"
    }

    fn description(&self) -> &'static str {
        "Merciless Punishment"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00107_MercilessPunishment"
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
