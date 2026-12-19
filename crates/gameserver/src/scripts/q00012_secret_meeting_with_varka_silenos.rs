//! Secret Meeting With Varka Silenos (12) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00012_SecretMeetingWithVarkaSilenos/Q00012_SecretMeetingWithVarkaSilenos.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00012SecretMeetingWithVarkaSilenos;

impl QuestScript for Q00012SecretMeetingWithVarkaSilenos {
    fn id(&self) -> i32 {
        12
    }

    fn name(&self) -> &'static str {
        "Q00012_SecretMeetingWithVarkaSilenos"
    }

    fn description(&self) -> &'static str {
        "Secret Meeting With Varka Silenos"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00012_SecretMeetingWithVarkaSilenos"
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
