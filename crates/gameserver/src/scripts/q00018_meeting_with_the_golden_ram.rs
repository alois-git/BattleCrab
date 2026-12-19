//! Meeting with the Golden Ram (18) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00018_MeetingWithTheGoldenRam/Q00018_MeetingWithTheGoldenRam.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00018MeetingWithTheGoldenRam;

impl QuestScript for Q00018MeetingWithTheGoldenRam {
    fn id(&self) -> i32 {
        18
    }

    fn name(&self) -> &'static str {
        "Q00018_MeetingWithTheGoldenRam"
    }

    fn description(&self) -> &'static str {
        "Meeting with the Golden Ram"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00018_MeetingWithTheGoldenRam"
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
