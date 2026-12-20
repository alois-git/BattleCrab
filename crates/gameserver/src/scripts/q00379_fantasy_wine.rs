//! Fantasy Wine (379) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00379_FantasyWine/Q00379_FantasyWine.java`.
//!
//! Fixed CT_0 bug: Harlan makes the wine at cond 2 (CT_0 checks cond 1,
//! which the kills have already left, so the quest could not be finished).

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const HARLAN: i32 = 30074;
// Monsters
const ENKU_CHAMPION: i32 = 20291;
const ENKU_SHAMAN: i32 = 20292;
// Items
const LEAF: i32 = 5893;
const STONE: i32 = 5894;
const WINE_15: i32 = 5956;
const WINE_30: i32 = 5957;
const WINE_60: i32 = 5958;
const MIN_LEVEL: i32 = 20;
const LEAVES_NEEDED: i64 = 80;
const STONES_NEEDED: i64 = 100;

pub struct Q00379FantasyWine;

impl QuestScript for Q00379FantasyWine {
    fn id(&self) -> i32 {
        379
    }

    fn name(&self) -> &'static str {
        "Q00379_FantasyWine"
    }

    fn description(&self) -> &'static str {
        "Fantasy Wine"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00379_FantasyWine"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HARLAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HARLAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ENKU_CHAMPION, ENKU_SHAMAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[LEAF, STONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30074-3.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30074-6.htm" => {
                // CT_0 checks cond 1 here, but the last leaf or stone sets
                // cond 2, so the wine never came: fixed to cond 2.
                if ctx.is_cond(2)
                    && ctx.quest_items_count(LEAF) >= LEAVES_NEEDED
                    && ctx.quest_items_count(STONE) >= STONES_NEEDED
                {
                    ctx.take_items(LEAF, LEAVES_NEEDED);
                    ctx.take_items(STONE, STONES_NEEDED);
                    let rand = ctx.roll(10);
                    let (page, wine) = if rand < 3 {
                        ("30074-6.htm", WINE_15)
                    } else if rand < 9 {
                        ("30074-7.htm", WINE_30)
                    } else {
                        ("30074-8.htm", WINE_60)
                    };
                    htmltext = page.into();
                    ctx.give_items(wine, 1);
                    ctx.exit_quest(true, true);
                }
            }
            "30074-2a.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, false);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30074-0a.htm" } else { "30074-0.htm" }.into();
            }
            state::STARTED => {
                let leaves = ctx.quest_items_count(LEAF) >= LEAVES_NEEDED;
                let stones = ctx.quest_items_count(STONE) >= STONES_NEEDED;
                htmltext = match (leaves, stones) {
                    (true, true) => "30074-5.htm",
                    (true, false) => "30074-4a.htm",
                    (false, true) => "30074-4b.htm",
                    (false, false) => "30074-4.htm",
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let (item, needed, other, other_needed) = if ctx.npc_id == ENKU_CHAMPION {
            (LEAF, LEAVES_NEEDED, STONE, STONES_NEEDED)
        } else {
            (STONE, STONES_NEEDED, LEAF, LEAVES_NEEDED)
        };
        if ctx.quest_items_count(item) < needed {
            ctx.give_items(item, 1);
            if ctx.quest_items_count(item) >= needed && ctx.quest_items_count(other) >= other_needed {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
