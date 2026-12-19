//! Secret Meeting With Ketra Orcs (11) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00011_SecretMeetingWithKetraOrcs/Q00011_SecretMeetingWithKetraOrcs.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00011SecretMeetingWithKetraOrcs;

impl QuestScript for Q00011SecretMeetingWithKetraOrcs {
    fn id(&self) -> i32 {
        11
    }

    fn name(&self) -> &'static str {
        "Q00011_SecretMeetingWithKetraOrcs"
    }

    fn description(&self) -> &'static str {
        "Secret Meeting With Ketra Orcs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00011_SecretMeetingWithKetraOrcs"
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
