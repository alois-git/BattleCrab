//! Skirmish with the Orcs (105) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00105_SkirmishWithOrcs/Q00105_SkirmishWithOrcs.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00105SkirmishWithOrcs;

impl QuestScript for Q00105SkirmishWithOrcs {
    fn id(&self) -> i32 {
        105
    }

    fn name(&self) -> &'static str {
        "Q00105_SkirmishWithOrcs"
    }

    fn description(&self) -> &'static str {
        "Skirmish with the Orcs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00105_SkirmishWithOrcs"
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
