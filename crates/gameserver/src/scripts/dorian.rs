//! Dorian AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/Dorian/Dorian.java`.
//!
//! Dorian (25332) in the Forest of the Dead breaks the Silver Cross of a
//! player on step 3 of Q024 Inhabitants of the Forest of the Dead.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const DORIAN: i32 = 25332;
const SILVER_CROSS: i32 = 7153;
const BROKEN_SILVER_CROSS: i32 = 7154;
const Q024: &str = "Q00024_InhabitantsOfTheForestOfTheDead";

pub struct Dorian;

impl QuestScript for Dorian {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Dorian"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Dorian"
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[DORIAN]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }
    fn on_creature_see(&self, ctx: &mut QuestCtx, _creature: i32) {
        if ctx.player == 0 {
            return;
        }
        if ctx.other_quest_cond(Q024) == 3 && ctx.has_quest_items(&[SILVER_CROSS]) {
            ctx.take_items(SILVER_CROSS, -1);
            ctx.give_items(BROKEN_SILVER_CROSS, 1);
            ctx.set_other_quest_cond(Q024, 4, true);
            ctx.npc_say_text("That sign!");
        }
    }
}
