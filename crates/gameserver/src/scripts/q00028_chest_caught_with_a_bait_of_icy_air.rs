//! Chest Caught With A Bait Of Icy Air (28) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00028_ChestCaughtWithABaitOfIcyAir/Q00028_ChestCaughtWithABaitOfIcyAir.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const OFULLE: i32 = 31572;
const KIKI: i32 = 31442;

// Items
const BIG_YELLOW_TREASURE_CHEST: i32 = 6503;
const KIKI_LETTER: i32 = 7626;
const ELVEN_RING: i32 = 881;

pub struct Q00028ChestCaughtWithABaitOfIcyAir;

impl QuestScript for Q00028ChestCaughtWithABaitOfIcyAir {
    fn id(&self) -> i32 {
        28
    }

    fn name(&self) -> &'static str {
        "Q00028_ChestCaughtWithABaitOfIcyAir"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of icy air"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00028_ChestCaughtWithABaitOfIcyAir"
    }

    fn start_npcs(&self) -> &[i32] {
        &[OFULLE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[OFULLE, KIKI]
    }

    fn quest_items(&self) -> &[i32] {
        &[KIKI_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31572-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 36 {
                    ctx.start_quest();
                }
            }
            "31572-07.htm" => {
                if ctx.is_cond(1) {
                    if ctx.has_quest_items(&[BIG_YELLOW_TREASURE_CHEST]) {
                        ctx.set_cond(2, false);
                        ctx.take_items(BIG_YELLOW_TREASURE_CHEST, 1);
                        ctx.give_items(KIKI_LETTER, 1);
                    } else {
                        htmltext = "31572-08.htm".into();
                    }
                }
            }
            "31442-02.htm" => {
                if ctx.is_cond(2) {
                    if ctx.has_quest_items(&[KIKI_LETTER]) {
                        htmltext = "31442-02.htm".into();
                        ctx.take_items(KIKI_LETTER, -1);
                        ctx.give_items(ELVEN_RING, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "31442-03.htm".into();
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
                htmltext = if ctx.player_level() < 36 {
                    "31572-02.htm"
                } else if ctx.other_quest_completed("Q00051_OFullesSpecialBait") {
                    "31572-01.htm"
                } else {
                    "31572-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    OFULLE => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[BIG_YELLOW_TREASURE_CHEST]) {
                                "31572-06.htm"
                            } else {
                                "31572-05.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "31572-09.htm".into();
                        }
                    }
                    KIKI => {
                        if cond == 2 {
                            htmltext = "31442-01.htm".into();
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
