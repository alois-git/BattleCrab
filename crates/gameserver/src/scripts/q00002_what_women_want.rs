//! What Women Want (2) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00002_WhatWomenWant/Q00002_WhatWomenWant.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00002WhatWomenWant;

impl QuestScript for Q00002WhatWomenWant {
    fn id(&self) -> i32 {
        2
    }

    fn name(&self) -> &'static str {
        "Q00002_WhatWomenWant"
    }

    fn description(&self) -> &'static str {
        "What Women Want"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00002_WhatWomenWant"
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
