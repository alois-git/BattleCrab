//! Red-Eyed Invaders (39) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00039_RedEyedInvaders/Q00039_RedEyedInvaders.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00039RedEyedInvaders;

impl QuestScript for Q00039RedEyedInvaders {
    fn id(&self) -> i32 {
        39
    }

    fn name(&self) -> &'static str {
        "Q00039_RedEyedInvaders"
    }

    fn description(&self) -> &'static str {
        "Red-Eyed Invaders"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00039_RedEyedInvaders"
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
