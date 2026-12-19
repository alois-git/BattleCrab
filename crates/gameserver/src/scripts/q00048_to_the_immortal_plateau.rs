//! To the Immortal Plateau (48) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00048_ToTheImmortalPlateau/Q00048_ToTheImmortalPlateau.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00048ToTheImmortalPlateau;

impl QuestScript for Q00048ToTheImmortalPlateau {
    fn id(&self) -> i32 {
        48
    }

    fn name(&self) -> &'static str {
        "Q00048_ToTheImmortalPlateau"
    }

    fn description(&self) -> &'static str {
        "To the Immortal Plateau"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00048_ToTheImmortalPlateau"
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
