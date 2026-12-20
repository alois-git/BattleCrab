//! Kier AI — CT_0 port of `dist/game/data/scripts/ai/others/Kier/Kier.java`.
//!
//! Kier (32022) talks about Q115 The Other Side of Truth until it is done;
//! after that he has no window.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const KIER: i32 = 32022;
const Q115: &str = "Q00115_TheOtherSideOfTruth";

pub struct Kier;

impl QuestScript for Kier {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Kier"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Kier"
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[KIER]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if !ctx.has_other_quest_state(Q115) {
            Some("32022-02.html".into())
        } else if !ctx.other_quest_completed(Q115) {
            Some("32022-01.html".into())
        } else {
            None
        }
    }
}
