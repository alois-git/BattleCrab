//! Cure for Fever Disease (151) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00151_CureForFever/Q00151_CureForFever.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ELIAS: i32 = 30050;
const YOHANES: i32 = 30032;
// Items
const POISON_SAC: i32 = 703;
const FEVER_MEDICINE: i32 = 704;

pub struct Q00151CureForFever;

impl QuestScript for Q00151CureForFever {
    fn id(&self) -> i32 {
        151
    }
    fn name(&self) -> &'static str {
        "Q00151_CureForFever"
    }
    fn description(&self) -> &'static str {
        "Cure for Fever Disease"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00151_CureForFever"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ELIAS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ELIAS, YOHANES]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20103, 20106, 20108]
    }
    fn quest_items(&self) -> &[i32] {
        &[FEVER_MEDICINE, POISON_SAC]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30050-03.htm" && ctx.is_created() && ctx.player_level() >= 15 {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 15 {
                    "30050-01.htm"
                } else {
                    "30050-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ELIAS => {
                        if cond == 1 {
                            htmltext = "30050-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "30050-05.htm".into();
                        } else if cond == 3 {
                            htmltext = "30050-06.htm".into();
                            ctx.take_items(FEVER_MEDICINE, -1);
                            ctx.give_items(102, 1);
                            ctx.exit_quest(false, true);
                        }
                    }
                    YOHANES => {
                        if cond == 2 {
                            htmltext = "30032-01.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(POISON_SAC, -1);
                            ctx.give_items(FEVER_MEDICINE, 1);
                        } else if cond == 3 {
                            htmltext = "30032-02.htm".into();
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

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(1) && ctx.roll(10) < 2 {
            ctx.give_items(POISON_SAC, 1);
            ctx.set_cond(2, true);
        }
    }
}
