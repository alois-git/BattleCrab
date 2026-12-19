//! Sword of Solidarity (101) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00101_SwordOfSolidarity/Q00101_SwordOfSolidarity.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00101SwordOfSolidarity;

impl QuestScript for Q00101SwordOfSolidarity {
    fn id(&self) -> i32 {
        101
    }

    fn name(&self) -> &'static str {
        "Q00101_SwordOfSolidarity"
    }

    fn description(&self) -> &'static str {
        "Sword of Solidarity"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00101_SwordOfSolidarity"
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
