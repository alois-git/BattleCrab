//! Bring Up With Love (20) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00020_BringUpWithLove/Q00020_BringUpWithLove.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00020BringUpWithLove;

impl QuestScript for Q00020BringUpWithLove {
    fn id(&self) -> i32 {
        20
    }

    fn name(&self) -> &'static str {
        "Q00020_BringUpWithLove"
    }

    fn description(&self) -> &'static str {
        "Bring Up With Love"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00020_BringUpWithLove"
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
