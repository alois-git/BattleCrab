//! Spirit of Craftsman (103) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00103_SpiritOfCraftsman/Q00103_SpiritOfCraftsman.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00103SpiritOfCraftsman;

impl QuestScript for Q00103SpiritOfCraftsman {
    fn id(&self) -> i32 {
        103
    }

    fn name(&self) -> &'static str {
        "Q00103_SpiritOfCraftsman"
    }

    fn description(&self) -> &'static str {
        "Spirit of Craftsman"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00103_SpiritOfCraftsman"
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
