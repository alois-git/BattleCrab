//! What Women Want (2) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00002_WhatWomenWant/Q00002_WhatWomenWant.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ARUJIEN: i32 = 30223;
const MIRABEL: i32 = 30146;
const HERBIEL: i32 = 30150;
const GREENIS: i32 = 30157;
// Items
const ARUJIEN_LETTER_1: i32 = 1092;
const ARUJIEN_LETTER_2: i32 = 1093;
const ARUJIEN_LETTER_3: i32 = 1094;
const POETRY_BOOK: i32 = 689;
const GREENIS_LETTER: i32 = 693;
// Rewards
const MYSTICS_EARRING: i32 = 113;
// Race (CT_0 `Race` ordinals)
const HUMAN: i32 = 0;
const ELF: i32 = 1;

pub struct Q00002WhatWomenWant;

impl QuestScript for Q00002WhatWomenWant {
    fn id(&self) -> i32 {
        2
    }

    fn name(&self) -> &'static str {
        "Q00002_WhatWomenWant"
    }

    fn description(&self) -> &'static str {
        "What Women Want"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00002_WhatWomenWant"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ARUJIEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ARUJIEN, MIRABEL, HERBIEL, GREENIS]
    }

    fn quest_items(&self) -> &[i32] {
        &[ARUJIEN_LETTER_1, ARUJIEN_LETTER_2, ARUJIEN_LETTER_3, POETRY_BOOK, GREENIS_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30223-04.htm" => {
                let race = ctx.player_race();
                if ctx.is_created() && (race == ELF || race == HUMAN) && ctx.player_level() >= 2 {
                    ctx.start_quest();
                    ctx.give_items(ARUJIEN_LETTER_1, 1);
                }
            }
            "30223-08.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ARUJIEN_LETTER_3]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(ARUJIEN_LETTER_3, -1);
                    ctx.give_items(POETRY_BOOK, 1);
                }
            }
            "30223-09.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ARUJIEN_LETTER_3]) {
                    ctx.take_items(ARUJIEN_LETTER_3, -1);
                    ctx.give_adena(450, true);
                    ctx.exit_quest(false, true);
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
                let race = ctx.player_race();
                htmltext = if race != ELF && race != HUMAN {
                    "30223-00.htm"
                } else if ctx.player_level() < 2 {
                    "30223-01.htm"
                } else {
                    "30223-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ARUJIEN => {
                        if ctx.has_quest_items(&[ARUJIEN_LETTER_1]) {
                            htmltext = "30223-05.htm".into();
                        } else if ctx.has_quest_items(&[ARUJIEN_LETTER_3]) {
                            htmltext = "30223-07.htm".into();
                        } else if ctx.has_quest_items(&[ARUJIEN_LETTER_2]) {
                            htmltext = "30223-06.htm".into();
                        } else if ctx.has_quest_items(&[POETRY_BOOK]) {
                            htmltext = "30223-11.htm".into();
                        } else if ctx.has_quest_items(&[GREENIS_LETTER]) {
                            htmltext = "30223-10.htm".into();
                            ctx.take_items(GREENIS_LETTER, -1);
                            ctx.give_items(MYSTICS_EARRING, 1);
                            ctx.exit_quest(false, true);
                        }
                    }
                    MIRABEL => {
                        if cond == 1 {
                            htmltext = "30146-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(ARUJIEN_LETTER_1, -1);
                            ctx.give_items(ARUJIEN_LETTER_2, 1);
                        } else if cond > 1 {
                            htmltext = "30146-02.htm".into();
                        }
                    }
                    HERBIEL => {
                        if cond == 2 {
                            htmltext = "30150-01.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(ARUJIEN_LETTER_2, -1);
                            ctx.give_items(ARUJIEN_LETTER_3, 1);
                        } else if cond > 2 {
                            htmltext = "30150-02.htm".into();
                        }
                    }
                    GREENIS => {
                        if cond < 4 {
                            htmltext = "30157-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30157-02.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(POETRY_BOOK, -1);
                            ctx.give_items(GREENIS_LETTER, 1);
                        } else if cond == 5 {
                            htmltext = "30157-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
