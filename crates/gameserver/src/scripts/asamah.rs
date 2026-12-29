//! Asamah (32115), the Elroki trader, only deals with players who finished quest 111,
//! Elrokian Hunter's Proof.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const ASAMAH: i32 = 32115;

pub struct Asamah;

impl QuestScript for Asamah {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Asamah"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Asamah"
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[ASAMAH]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }
    fn on_event(&self, _ctx: &mut QuestCtx, event: &str) -> Option<String> {
        matches!(event, "32115-03.htm" | "32115-04.htm").then(|| event.to_string())
    }
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(
            if ctx.other_quest_completed("Q00111_ElrokianHuntersProof") {
                "32115-01.htm"
            } else {
                "32115-02.htm"
            }
            .into(),
        )
    }
}
