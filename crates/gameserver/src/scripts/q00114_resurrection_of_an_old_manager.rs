//! Resurrection of an Old Manager (114) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00114_ResurrectionOfAnOldManager/Q00114_ResurrectionOfAnOldManager.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00114ResurrectionOfAnOldManager;

impl QuestScript for Q00114ResurrectionOfAnOldManager {
    fn id(&self) -> i32 {
        114
    }

    fn name(&self) -> &'static str {
        "Q00114_ResurrectionOfAnOldManager"
    }

    fn description(&self) -> &'static str {
        "Resurrection of an Old Manager"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00114_ResurrectionOfAnOldManager"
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
