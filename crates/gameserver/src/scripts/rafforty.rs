//! CT_0 `ai/areas/FrozenLabyrinth/Rafforty`: Rafforty's chat window and his
//! Gracia trade of a necklace and a bottle for a blessed necklace. On this
//! dist the trade items and its pages do not exist, so only the chat window
//! can be seen.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const RAFFORTY: i32 = 32020;
const NECKLACE: i32 = 16025;
const BLESSED_NECKLACE: i32 = 16026;
const BOTTLE: i32 = 16027;

pub struct Rafforty;

impl QuestScript for Rafforty {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Rafforty"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/FrozenLabyrinth/Rafforty"
    }
    fn start_npcs(&self) -> &[i32] {
        &[RAFFORTY]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[RAFFORTY]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[RAFFORTY]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{RAFFORTY}.html"))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let page = match event {
            "32020-01.html" if !ctx.has_quest_items(&[NECKLACE]) => "32020-02.html",
            "32020-04.html" if !ctx.has_quest_items(&[BOTTLE]) => "32020-05.html",
            "32020-07.html" if !ctx.has_quest_items(&[BOTTLE, NECKLACE]) => "32020-08.html",
            "32020-07.html" => {
                ctx.take_items(NECKLACE, 1);
                ctx.take_items(BOTTLE, 1);
                ctx.give_items(BLESSED_NECKLACE, 1);
                event
            }
            _ => event,
        };
        Some(page.into())
    }
}
