//! An Adventure Begins (8) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00008_AnAdventureBegins/Q00008_AnAdventureBegins.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const JASMINE: i32 = 30134;
const ROSELYN: i32 = 30355;
const HARNE: i32 = 30144;
// Items
const ROSELYN_NOTE: i32 = 7573;
// Rewards
const SOE_GIRAN: i32 = 7559;
const MARK_TRAVELER: i32 = 7570;
const DARK_ELF: i32 = 2; // Race.DARK_ELF

pub struct Q00008AnAdventureBegins;

impl QuestScript for Q00008AnAdventureBegins {
    fn id(&self) -> i32 {
        8
    }

    fn name(&self) -> &'static str {
        "Q00008_AnAdventureBegins"
    }

    fn description(&self) -> &'static str {
        "An Adventure Begins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00008_AnAdventureBegins"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JASMINE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JASMINE, ROSELYN, HARNE]
    }

    fn quest_items(&self) -> &[i32] {
        &[ROSELYN_NOTE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30134-03.htm" => {
                if ctx.is_created() && ctx.player_race() == DARK_ELF && ctx.player_level() >= 3 {
                    ctx.start_quest();
                }
            }
            "30355-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(ROSELYN_NOTE, 1);
                }
            }
            "30144-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[ROSELYN_NOTE]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(ROSELYN_NOTE, -1);
                }
            }
            "30134-06.htm" => {
                if ctx.is_cond(3) {
                    ctx.give_items(MARK_TRAVELER, 1);
                    ctx.reward_items(SOE_GIRAN, 1);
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
                htmltext = if ctx.player_level() >= 3 && ctx.player_race() == DARK_ELF {
                    "30134-02.htm"
                } else {
                    "30134-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    JASMINE => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30134-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30134-05.htm".into();
                        }
                    }
                    ROSELYN => {
                        if cond == 1 {
                            htmltext = "30355-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30355-03.htm".into();
                        }
                    }
                    HARNE => {
                        if cond == 2 {
                            htmltext = "30144-01.htm".into();
                        } else if cond == 3 {
                            // CT_0 ships no 30144-03.htm: the client gets no
                            // page, as in Java.
                            htmltext = "30144-03.htm".into();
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
