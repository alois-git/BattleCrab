//! To Talking Island (45) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00045_ToTalkingIsland/Q00045_ToTalkingIsland.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00045ToTalkingIsland;

impl QuestScript for Q00045ToTalkingIsland {
    fn id(&self) -> i32 {
        45
    }

    fn name(&self) -> &'static str {
        "Q00045_ToTalkingIsland"
    }

    fn description(&self) -> &'static str {
        "To Talking Island"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00045_ToTalkingIsland"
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
