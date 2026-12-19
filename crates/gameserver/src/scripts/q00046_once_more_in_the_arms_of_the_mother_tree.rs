//! Once More In the Arms of the Mother Tree (46) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00046_OnceMoreInTheArmsOfTheMotherTree/Q00046_OnceMoreInTheArmsOfTheMotherTree.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00046OnceMoreInTheArmsOfTheMotherTree;

impl QuestScript for Q00046OnceMoreInTheArmsOfTheMotherTree {
    fn id(&self) -> i32 {
        46
    }

    fn name(&self) -> &'static str {
        "Q00046_OnceMoreInTheArmsOfTheMotherTree"
    }

    fn description(&self) -> &'static str {
        "Once More In the Arms of the Mother Tree"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00046_OnceMoreInTheArmsOfTheMotherTree"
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
