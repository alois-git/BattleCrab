//! Step into the Future (6) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00006_StepIntoTheFuture/Q00006_StepIntoTheFuture.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ROXXY: i32 = 30006;
const BAULRO: i32 = 30033;
const SIR_COLLIN: i32 = 30311;
// Items
const BAULRO_LETTER: i32 = 7571;
// Rewards
const MARK_TRAVELER: i32 = 7570;
const SOE_GIRAN: i32 = 7559;
const HUMAN: i32 = 0; // Race.HUMAN

pub struct Q00006StepIntoTheFuture;

impl QuestScript for Q00006StepIntoTheFuture {
    fn id(&self) -> i32 {
        6
    }

    fn name(&self) -> &'static str {
        "Q00006_StepIntoTheFuture"
    }

    fn description(&self) -> &'static str {
        "Step into the Future"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00006_StepIntoTheFuture"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROXXY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROXXY, BAULRO, SIR_COLLIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[BAULRO_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30006-03.htm" => {
                if ctx.is_created() && ctx.player_race() == HUMAN && ctx.player_level() >= 3 {
                    ctx.start_quest();
                }
            }
            "30033-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(BAULRO_LETTER, 1);
                }
            }
            "30311-02.htm" => {
                if ctx.has_quest_items(&[BAULRO_LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(BAULRO_LETTER, -1);
                } else {
                    htmltext = "30311-03.htm".into();
                }
            }
            "30006-06.htm" => {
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
                htmltext = if ctx.player_race() != HUMAN || ctx.player_level() < 3 {
                    "30006-01.htm"
                } else {
                    "30006-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ROXXY => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30006-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30006-05.htm".into();
                        }
                    }
                    BAULRO => {
                        htmltext = if cond == 1 {
                            "30033-01.htm"
                        } else if cond == 2 {
                            "30033-03.htm"
                        } else {
                            "30033-04.htm"
                        }
                        .into();
                    }
                    SIR_COLLIN => {
                        if cond == 2 {
                            htmltext = "30311-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30311-03a.htm".into();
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
