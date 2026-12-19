//! Whereabouts of the Archaeologist (14) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00014_WhereaboutsOfTheArchaeologist/Q00014_WhereaboutsOfTheArchaeologist.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00014WhereaboutsOfTheArchaeologist;

impl QuestScript for Q00014WhereaboutsOfTheArchaeologist {
    fn id(&self) -> i32 {
        14
    }

    fn name(&self) -> &'static str {
        "Q00014_WhereaboutsOfTheArchaeologist"
    }

    fn description(&self) -> &'static str {
        "Whereabouts of the Archaeologist"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00014_WhereaboutsOfTheArchaeologist"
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
