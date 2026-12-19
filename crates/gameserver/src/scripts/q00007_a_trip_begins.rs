//! A Trip Begins (7) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00007_ATripBegins/Q00007_ATripBegins.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const MIRABEL: i32 = 30146;
const ARIEL: i32 = 30148;
const ASTERIOS: i32 = 30154;
// Items
const ARIEL_RECO: i32 = 7572;
// Rewards
const MARK_TRAVELER: i32 = 7570;
const SOE_GIRAN: i32 = 7559;
const ELF: i32 = 1; // Race.ELF

pub struct Q00007ATripBegins;

impl QuestScript for Q00007ATripBegins {
    fn id(&self) -> i32 {
        7
    }

    fn name(&self) -> &'static str {
        "Q00007_ATripBegins"
    }

    fn description(&self) -> &'static str {
        "A Trip Begins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00007_ATripBegins"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MIRABEL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MIRABEL, ARIEL, ASTERIOS]
    }

    fn quest_items(&self) -> &[i32] {
        &[ARIEL_RECO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30146-03.htm" => {
                if ctx.is_created() && ctx.player_race() == ELF && ctx.player_level() >= 3 {
                    ctx.start_quest();
                }
            }
            "30148-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(ARIEL_RECO, 1);
                }
            }
            "30154-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[ARIEL_RECO]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(ARIEL_RECO, -1);
                }
            }
            "30146-06.htm" => {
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
                htmltext = if ctx.player_race() != ELF {
                    "30146-01.htm"
                } else if ctx.player_level() < 3 {
                    "30146-01a.htm"
                } else {
                    "30146-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MIRABEL => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30146-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30146-05.htm".into();
                        }
                    }
                    ARIEL => {
                        if cond == 1 {
                            htmltext = "30148-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30148-03.htm".into();
                        }
                    }
                    ASTERIOS => {
                        if cond == 2 {
                            htmltext = "30154-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30154-03.htm".into();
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
