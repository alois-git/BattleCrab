//! Jumble, Tumble, Diamond Fuss (108) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00108_JumbleTumbleDiamondFuss/Q00108_JumbleTumbleDiamondFuss.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00108JumbleTumbleDiamondFuss;

impl QuestScript for Q00108JumbleTumbleDiamondFuss {
    fn id(&self) -> i32 {
        108
    }

    fn name(&self) -> &'static str {
        "Q00108_JumbleTumbleDiamondFuss"
    }

    fn description(&self) -> &'static str {
        "Jumble, Tumble, Diamond Fuss"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00108_JumbleTumbleDiamondFuss"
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
