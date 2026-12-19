//! Chest Caught With A Bait Of Earth (29) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00029_ChestCaughtWithABaitOfEarth/Q00029_ChestCaughtWithABaitOfEarth.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const WILLIE: i32 = 31574;
const ANABEL: i32 = 30909;

// Items
const SMALL_PURPLE_TREASURE_CHEST: i32 = 6507;
const SMALL_GLASS_BOX: i32 = 7627;
const PLATED_LEATHER_GLOVES: i32 = 2455;

pub struct Q00029ChestCaughtWithABaitOfEarth;

impl QuestScript for Q00029ChestCaughtWithABaitOfEarth {
    fn id(&self) -> i32 {
        29
    }

    fn name(&self) -> &'static str {
        "Q00029_ChestCaughtWithABaitOfEarth"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of earth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00029_ChestCaughtWithABaitOfEarth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WILLIE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WILLIE, ANABEL]
    }

    fn quest_items(&self) -> &[i32] {
        &[SMALL_GLASS_BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31574-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 48 {
                    ctx.start_quest();
                }
            }
            "31574-07.htm" => {
                if ctx.is_cond(1) {
                    if ctx.has_quest_items(&[SMALL_PURPLE_TREASURE_CHEST]) {
                        ctx.set_cond(2, false);
                        ctx.take_items(SMALL_PURPLE_TREASURE_CHEST, 1);
                        ctx.give_items(SMALL_GLASS_BOX, 1);
                    } else {
                        htmltext = "31574-08.htm".into();
                    }
                }
            }
            "30909-02.htm" => {
                if ctx.is_cond(2) {
                    if ctx.has_quest_items(&[SMALL_GLASS_BOX]) {
                        htmltext = "30909-02.htm".into();
                        ctx.take_items(SMALL_GLASS_BOX, -1);
                        ctx.give_items(PLATED_LEATHER_GLOVES, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "30909-03.htm".into();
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
                htmltext = if ctx.player_level() < 48 {
                    "31574-02.htm"
                } else if ctx.other_quest_completed("Q00052_WilliesSpecialBait") {
                    "31574-01.htm"
                } else {
                    "31574-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    WILLIE => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[SMALL_PURPLE_TREASURE_CHEST]) {
                                "31574-06.htm"
                            } else {
                                "31574-05.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "31574-09.htm".into();
                        }
                    }
                    ANABEL => {
                        if cond == 2 {
                            htmltext = "30909-01.htm".into();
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
