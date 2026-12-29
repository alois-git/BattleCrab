//! Toma's chat window. [`crate::game_loop::npc::area`] spawns him and moves him every 30
//! minutes.

use crate::game_loop::npc::area::TOMA;
use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Toma;

impl QuestScript for Toma {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Toma"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/DwarvenVillage/Toma"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[TOMA]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("30556.htm".into())
    }
}
