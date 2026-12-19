//! Chest Caught With A Bait Of Wind (27) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00027_ChestCaughtWithABaitOfWind/Q00027_ChestCaughtWithABaitOfWind.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const LANOSCO: i32 = 31570;
const SHALING: i32 = 31434;

// Items
const LARGE_BLUE_TREASURE_CHEST: i32 = 6500;
const STRANGE_BLUEPRINT: i32 = 7625;
const BLACK_PEARL_RING: i32 = 880;

pub struct Q00027ChestCaughtWithABaitOfWind;

impl QuestScript for Q00027ChestCaughtWithABaitOfWind {
    fn id(&self) -> i32 {
        27
    }

    fn name(&self) -> &'static str {
        "Q00027_ChestCaughtWithABaitOfWind"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of wind"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00027_ChestCaughtWithABaitOfWind"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LANOSCO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LANOSCO, SHALING]
    }

    fn quest_items(&self) -> &[i32] {
        &[STRANGE_BLUEPRINT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31570-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 27 {
                    ctx.start_quest();
                }
            }
            "31570-07.htm" => {
                if ctx.is_cond(1) {
                    if ctx.has_quest_items(&[LARGE_BLUE_TREASURE_CHEST]) {
                        ctx.set_cond(2, false);
                        ctx.take_items(LARGE_BLUE_TREASURE_CHEST, 1);
                        ctx.give_items(STRANGE_BLUEPRINT, 1);
                    } else {
                        htmltext = "31570-08.htm".into();
                    }
                }
            }
            "31434-02.htm" => {
                if ctx.is_cond(2) {
                    if ctx.has_quest_items(&[STRANGE_BLUEPRINT]) {
                        htmltext = "31434-02.htm".into();
                        ctx.take_items(STRANGE_BLUEPRINT, -1);
                        ctx.give_items(BLACK_PEARL_RING, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "31434-03.htm".into();
                    }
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
                htmltext = if ctx.player_level() < 27 {
                    "31570-02.htm"
                } else if ctx.other_quest_completed("Q00050_LanoscosSpecialBait") {
                    "31570-01.htm"
                } else {
                    "31570-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LANOSCO => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[LARGE_BLUE_TREASURE_CHEST]) {
                                "31570-06.htm"
                            } else {
                                "31570-05.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "31570-09.htm".into();
                        }
                    }
                    SHALING => {
                        if cond == 2 {
                            htmltext = "31434-01.htm".into();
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
