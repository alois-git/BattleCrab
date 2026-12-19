//! Make a Pair of Dress Shoes (33) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00033_MakeAPairOfDressShoes/Q00033_MakeAPairOfDressShoes.java`.
//!
//! One of the four Formal Wear sub-quests: it only opens while
//! `Q00037_MakeFormalWear` is at cond 7.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const WOODLEY: i32 = 30838;
const IAN: i32 = 30164;
const LEIKAR: i32 = 31520;

// Items
const LEATHER: i32 = 1882;
const THREAD: i32 = 1868;
const ADENA: i32 = 57;

// Rewards
const DRESS_SHOES_BOX: i32 = 7113;

pub struct Q00033MakeAPairOfDressShoes;

impl QuestScript for Q00033MakeAPairOfDressShoes {
    fn id(&self) -> i32 {
        33
    }

    fn name(&self) -> &'static str {
        "Q00033_MakeAPairOfDressShoes"
    }

    fn description(&self) -> &'static str {
        "Make a Pair of Dress Shoes"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00033_MakeAPairOfDressShoes"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WOODLEY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WOODLEY, IAN, LEIKAR]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30838-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "31520-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30838-3.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "30838-5.htm" => {
                if ctx.is_cond(3) {
                    if ctx.quest_items_count(LEATHER) >= 200
                        && ctx.quest_items_count(THREAD) >= 600
                        && ctx.quest_items_count(ADENA) >= 200_000
                    {
                        ctx.set_cond(4, true);
                        ctx.take_items(ADENA, 200_000);
                        ctx.take_items(LEATHER, 200);
                        ctx.take_items(THREAD, 600);
                    } else {
                        htmltext = "30838-4a.htm".into();
                    }
                }
            }
            "30164-1.htm" => {
                if ctx.is_cond(4) {
                    if ctx.quest_items_count(ADENA) >= 300_000 {
                        ctx.set_cond(5, true);
                        ctx.take_items(ADENA, 300_000);
                    } else {
                        htmltext = "30164-1a.htm".into();
                    }
                }
            }
            "30838-7.htm" => {
                if ctx.is_cond(5) {
                    ctx.give_items(DRESS_SHOES_BOX, 1);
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
                htmltext = if ctx.player_level() >= 60 {
                    if ctx.other_quest_cond("Q00037_MakeFormalWear") == 7 {
                        "30838-0.htm"
                    } else {
                        "30838-0a.htm"
                    }
                } else {
                    "30838-0b.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    WOODLEY => {
                        if cond == 1 {
                            htmltext = "30838-1.htm".into();
                        } else if cond == 2 {
                            htmltext = "30838-2.htm".into();
                        } else if cond == 3 {
                            htmltext = if ctx.quest_items_count(LEATHER) >= 200
                                && ctx.quest_items_count(THREAD) >= 600
                                && ctx.quest_items_count(ADENA) >= 200_000
                            {
                                "30838-4.htm"
                            } else {
                                "30838-4a.htm"
                            }
                            .into();
                        } else if cond == 4 {
                            htmltext = "30838-5a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30838-6.htm".into();
                        }
                    }
                    LEIKAR => {
                        if cond == 1 {
                            htmltext = "31520-0.htm".into();
                        } else if cond > 1 {
                            htmltext = "31520-1a.htm".into();
                        }
                    }
                    IAN => {
                        if cond == 4 {
                            htmltext = "30164-0.htm".into();
                        } else if cond == 5 {
                            htmltext = "30164-2.htm".into();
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
