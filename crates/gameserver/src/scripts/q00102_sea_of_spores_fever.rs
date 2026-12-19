//! Sea of Spores Fever (102) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00102_SeaOfSporesFever/Q00102_SeaOfSporesFever.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00102SeaOfSporesFever;

impl QuestScript for Q00102SeaOfSporesFever {
    fn id(&self) -> i32 {
        102
    }

    fn name(&self) -> &'static str {
        "Q00102_SeaOfSporesFever"
    }

    fn description(&self) -> &'static str {
        "Sea of Spores Fever"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00102_SeaOfSporesFever"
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
