//! Spirit of Mirrors (104) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00104_SpiritOfMirrors/Q00104_SpiritOfMirrors.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00104SpiritOfMirrors;

impl QuestScript for Q00104SpiritOfMirrors {
    fn id(&self) -> i32 {
        104
    }

    fn name(&self) -> &'static str {
        "Q00104_SpiritOfMirrors"
    }

    fn description(&self) -> &'static str {
        "Spirit of Mirrors"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00104_SpiritOfMirrors"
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
