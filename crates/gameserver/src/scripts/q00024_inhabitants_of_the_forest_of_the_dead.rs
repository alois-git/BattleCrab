//! Inhabitants of the Forest of the Dead (24) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00024_InhabitantsOfTheForestOfTheDead/Q00024_InhabitantsOfTheForestOfTheDead.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00024InhabitantsOfTheForestOfTheDead;

impl QuestScript for Q00024InhabitantsOfTheForestOfTheDead {
    fn id(&self) -> i32 {
        24
    }

    fn name(&self) -> &'static str {
        "Q00024_InhabitantsOfTheForestOfTheDead"
    }

    fn description(&self) -> &'static str {
        "Inhabitants of the Forest of the Dead"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00024_InhabitantsOfTheForestOfTheDead"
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
