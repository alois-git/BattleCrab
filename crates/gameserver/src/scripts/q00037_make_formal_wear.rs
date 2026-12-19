//! Make Formal Wear (37) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00037_MakeFormalWear/Q00037_MakeFormalWear.java`.
//!
//! Reference port for the item-craft shape (see
//! `docs/pure-interlude/quest_port_brief.md`): every step is an `onEvent` page
//! guarded by `cond` + `hasQuestItems`, the guard failing silently (the page
//! is still shown, nothing happens — Java's `break` out of the `switch`).
//! The three ingredients come from quests 33/34/35/36.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ALEXIS: i32 = 30842;
const LEIKAR: i32 = 31520;
const JEREMY: i32 = 31521;
const MIST: i32 = 31627;

// Items
const MYSTERIOUS_CLOTH: i32 = 7076;
const JEWEL_BOX: i32 = 7077;
const SEWING_KIT: i32 = 7078;
const DRESS_SHOES_BOX: i32 = 7113;
const SIGNET_RING: i32 = 7164;
const ICE_WINE: i32 = 7160;
const BOX_OF_COOKIES: i32 = 7159;

// Reward
const FORMAL_WEAR: i32 = 6408;

pub struct Q00037MakeFormalWear;

impl QuestScript for Q00037MakeFormalWear {
    fn id(&self) -> i32 {
        37
    }

    fn name(&self) -> &'static str {
        "Q00037_MakeFormalWear"
    }

    fn description(&self) -> &'static str {
        "Make Formal Wear"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00037_MakeFormalWear"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ALEXIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ALEXIS, LEIKAR, JEREMY, MIST]
    }

    fn quest_items(&self) -> &[i32] {
        &[SIGNET_RING, ICE_WINE, BOX_OF_COOKIES]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30842-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "31520-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(SIGNET_RING, 1);
                }
            }
            "31521-1.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[SIGNET_RING]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(SIGNET_RING, -1);
                    ctx.give_items(ICE_WINE, 1);
                }
            }
            "31627-1.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[ICE_WINE]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(ICE_WINE, -1);
                }
            }
            "31521-3.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                    ctx.give_items(BOX_OF_COOKIES, 1);
                }
            }
            "31520-3.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[BOX_OF_COOKIES]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(BOX_OF_COOKIES, -1);
                }
            }
            "31520-5.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[JEWEL_BOX, MYSTERIOUS_CLOTH, SEWING_KIT])
                {
                    ctx.set_cond(7, true);
                    ctx.take_items(JEWEL_BOX, 1);
                    ctx.take_items(MYSTERIOUS_CLOTH, 1);
                    ctx.take_items(SEWING_KIT, 1);
                }
            }
            "31520-7.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[DRESS_SHOES_BOX]) {
                    ctx.take_items(DRESS_SHOES_BOX, 1);
                    ctx.give_items(FORMAL_WEAR, 1);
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
                htmltext = if ctx.player_level() < 60 {
                    "30842-0a.htm"
                } else {
                    "30842-0.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ALEXIS => {
                        if cond == 1 {
                            htmltext = "30842-2.htm".into();
                        }
                    }
                    LEIKAR => {
                        if cond == 1 {
                            htmltext = "31520-0.htm".into();
                        } else if cond == 2 {
                            htmltext = "31520-1a.htm".into();
                        } else if cond == 5 || cond == 6 {
                            htmltext = if ctx.has_quest_items(&[MYSTERIOUS_CLOTH, JEWEL_BOX, SEWING_KIT])
                            {
                                "31520-4.htm"
                            } else if ctx.has_quest_items(&[BOX_OF_COOKIES]) {
                                "31520-2.htm"
                            } else {
                                "31520-3a.htm"
                            }
                            .into();
                        } else if cond == 7 {
                            htmltext = if ctx.has_quest_items(&[DRESS_SHOES_BOX]) {
                                "31520-6.htm"
                            } else {
                                "31520-5a.htm"
                            }
                            .into();
                        }
                    }
                    JEREMY => {
                        if ctx.has_quest_items(&[SIGNET_RING]) {
                            htmltext = "31521-0.htm".into();
                        } else if cond == 3 {
                            htmltext = "31521-1a.htm".into();
                        } else if cond == 4 {
                            htmltext = "31521-2.htm".into();
                        } else if cond > 4 {
                            htmltext = "31521-3a.htm".into();
                        }
                    }
                    MIST => {
                        if cond == 3 {
                            htmltext = "31627-0.htm".into();
                        } else if cond > 3 {
                            htmltext = "31627-2.htm".into();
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
