//! Into the City of Humans (9) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00009_IntoTheCityOfHumans/Q00009_IntoTheCityOfHumans.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const PETUKAI: i32 = 30583;
const TANAPI: i32 = 30571;
const TAMIL: i32 = 30576;
// Rewards
const MARK_OF_TRAVELER: i32 = 7570;
const SOE_GIRAN: i32 = 7126;
const ORC: i32 = 3; // Race.ORC

pub struct Q00009IntoTheCityOfHumans;

impl QuestScript for Q00009IntoTheCityOfHumans {
    fn id(&self) -> i32 {
        9
    }

    fn name(&self) -> &'static str {
        "Q00009_IntoTheCityOfHumans"
    }

    fn description(&self) -> &'static str {
        "Into the City of Humans"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00009_IntoTheCityOfHumans"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PETUKAI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PETUKAI, TANAPI, TAMIL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30583-01.htm" => {
                if ctx.is_created() && ctx.player_race() == ORC && ctx.player_level() >= 3 {
                    ctx.start_quest();
                }
            }
            "30571-01.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30576-01.htm" => {
                if ctx.is_cond(2) {
                    ctx.give_items(MARK_OF_TRAVELER, 1);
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
                htmltext = if ctx.player_level() >= 3 && ctx.player_race() == ORC {
                    "30583-00.htm"
                } else {
                    "30583-00a.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    PETUKAI => {
                        if cond == 1 {
                            htmltext = "30583-01a.htm".into();
                        }
                    }
                    TANAPI => {
                        if cond == 1 {
                            htmltext = "30571-00.htm".into();
                        } else if cond == 2 {
                            htmltext = "30571-01a.htm".into();
                        }
                    }
                    TAMIL => {
                        if cond == 2 {
                            htmltext = "30576-00.htm".into();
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
