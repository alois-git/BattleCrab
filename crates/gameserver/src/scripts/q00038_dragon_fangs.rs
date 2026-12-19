//! Dragon Fangs (38) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00038_DragonFangs/Q00038_DragonFangs.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00038DragonFangs;

impl QuestScript for Q00038DragonFangs {
    fn id(&self) -> i32 {
        38
    }

    fn name(&self) -> &'static str {
        "Q00038_DragonFangs"
    }

    fn description(&self) -> &'static str {
        "Dragon Fangs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00038_DragonFangs"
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
