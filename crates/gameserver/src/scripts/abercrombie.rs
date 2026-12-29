//! Abercrombie (31555), captain of the Golden Ram mercenaries, greets players by the badge
//! they carry: a soldier's, a recruit's or none.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const ABERCROMBIE: i32 = 31555;
const GOLDEN_RAM_BADGE_RECRUIT: i32 = 7246;
const GOLDEN_RAM_BADGE_SOLDIER: i32 = 7247;

pub struct Abercrombie;

impl QuestScript for Abercrombie {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Abercrombie"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Abercrombie"
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[ABERCROMBIE]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(
            if ctx.has_quest_items(&[GOLDEN_RAM_BADGE_SOLDIER]) {
                "31555-07.html"
            } else if ctx.has_quest_items(&[GOLDEN_RAM_BADGE_RECRUIT]) {
                "31555-01.html"
            } else {
                "31555-09.html"
            }
            .into(),
        )
    }
}
