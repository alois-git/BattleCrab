//! Into the World (10) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00010_IntoTheWorld/Q00010_IntoTheWorld.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00010IntoTheWorld;

impl QuestScript for Q00010IntoTheWorld {
    fn id(&self) -> i32 {
        10
    }

    fn name(&self) -> &'static str {
        "Q00010_IntoTheWorld"
    }

    fn description(&self) -> &'static str {
        "Into the World"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00010_IntoTheWorld"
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
