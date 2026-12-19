//! Once More In The Arms Of The Mother Tree (46) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00046_OnceMoreInTheArmsOfTheMotherTree/Q00046_OnceMoreInTheArmsOfTheMotherTree.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const GALLADUCCI: i32 = 30097;
const GENTLER: i32 = 30094;
const SANDRA: i32 = 30090;
const DUSTIN: i32 = 30116;

// Items
const ORDER_DOCUMENT_1: i32 = 7563;
const ORDER_DOCUMENT_2: i32 = 7564;
const ORDER_DOCUMENT_3: i32 = 7565;
const MAGIC_SWORD_HILT: i32 = 7568;
const GEMSTONE_POWDER: i32 = 7567;
const PURIFIED_MAGIC_NECKLACE: i32 = 7566;
const MARK_OF_TRAVELER: i32 = 7570;
const SCROLL_OF_ESCAPE_SPECIAL: i32 = 7555;

/// `Race.ELF` (CT_0 `Race` ordinal).
const RACE: i32 = 1;

pub struct Q00046OnceMoreInTheArmsOfTheMotherTree;

impl QuestScript for Q00046OnceMoreInTheArmsOfTheMotherTree {
    fn id(&self) -> i32 {
        46
    }

    fn name(&self) -> &'static str {
        "Q00046_OnceMoreInTheArmsOfTheMotherTree"
    }

    fn description(&self) -> &'static str {
        "Once More In the Arms of the Mother Tree"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00046_OnceMoreInTheArmsOfTheMotherTree"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GALLADUCCI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GALLADUCCI, GENTLER, SANDRA, DUSTIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ORDER_DOCUMENT_1,
            ORDER_DOCUMENT_2,
            ORDER_DOCUMENT_3,
            MAGIC_SWORD_HILT,
            GEMSTONE_POWDER,
            PURIFIED_MAGIC_NECKLACE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30097-03.htm" => {
                if ctx.is_created() && ctx.player_race() == RACE && ctx.player_level() >= 3 {
                    ctx.start_quest();
                    ctx.give_items(ORDER_DOCUMENT_1, 1);
                }
            }
            "30094-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[ORDER_DOCUMENT_1]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(ORDER_DOCUMENT_1, -1);
                    ctx.give_items(MAGIC_SWORD_HILT, 1);
                }
            }
            "30097-06.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[MAGIC_SWORD_HILT]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(MAGIC_SWORD_HILT, -1);
                    ctx.give_items(ORDER_DOCUMENT_2, 1);
                }
            }
            "30090-02.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[ORDER_DOCUMENT_2]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(ORDER_DOCUMENT_2, -1);
                    ctx.give_items(GEMSTONE_POWDER, 1);
                }
            }
            "30097-09.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[GEMSTONE_POWDER]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(GEMSTONE_POWDER, -1);
                    ctx.give_items(ORDER_DOCUMENT_3, 1);
                }
            }
            "30116-02.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[ORDER_DOCUMENT_3]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(ORDER_DOCUMENT_3, -1);
                    ctx.give_items(PURIFIED_MAGIC_NECKLACE, 1);
                }
            }
            "30097-12.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[PURIFIED_MAGIC_NECKLACE]) {
                    ctx.take_items(MARK_OF_TRAVELER, -1);
                    ctx.take_items(PURIFIED_MAGIC_NECKLACE, -1);
                    ctx.reward_items(SCROLL_OF_ESCAPE_SPECIAL, 1);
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
                htmltext = if ctx.player_race() == RACE && ctx.player_level() >= 3 {
                    if ctx.has_quest_items(&[MARK_OF_TRAVELER]) {
                        "30097-02.htm"
                    } else {
                        "30097-01.htm"
                    }
                } else {
                    "30097-01a.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    GALLADUCCI => {
                        if cond == 1 {
                            htmltext = "30097-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "30097-05.htm".into();
                        } else if cond == 3 {
                            htmltext = "30097-07.htm".into();
                        } else if cond == 4 {
                            htmltext = "30097-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "30097-10.htm".into();
                        } else if cond == 6 {
                            htmltext = "30097-11.htm".into();
                        }
                    }
                    GENTLER => {
                        if cond == 1 {
                            htmltext = "30094-01.htm".into();
                        } else if cond > 1 {
                            htmltext = "30094-03.htm".into();
                        }
                    }
                    SANDRA => {
                        if cond == 3 {
                            htmltext = "30090-01.htm".into();
                        } else if cond > 3 {
                            htmltext = "30090-03.htm".into();
                        }
                    }
                    DUSTIN => {
                        if cond == 5 {
                            htmltext = "30116-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "30116-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }
}
