//! Long live the Pa'agrio Lord! (4) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00004_LongLiveThePaagrioLord/Q00004_LongLiveThePaagrioLord.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00004LongLiveThePaagrioLord;

impl QuestScript for Q00004LongLiveThePaagrioLord {
    fn id(&self) -> i32 {
        4
    }

    fn name(&self) -> &'static str {
        "Q00004_LongLiveThePaagrioLord"
    }

    fn description(&self) -> &'static str {
        "Long live the Pa'agrio Lord!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00004_LongLiveThePaagrioLord"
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
