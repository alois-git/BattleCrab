//! Meeting the Elroki (124) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00124_MeetingTheElroki/Q00124_MeetingTheElroki.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const MARQUEZ: i32 = 32113;
const MUSHIKA: i32 = 32114;
const ASAMAH: i32 = 32115;
const KARAKAWEI: i32 = 32117;
const MANTARASA: i32 = 32118;
/// Egg.
const EGG: i32 = 8778;

pub struct Q00124MeetingTheElroki;

impl QuestScript for Q00124MeetingTheElroki {
    fn id(&self) -> i32 {
        124
    }
    fn name(&self) -> &'static str {
        "Q00124_MeetingTheElroki"
    }
    fn description(&self) -> &'static str {
        "Meeting the Elroki"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00124_MeetingTheElroki"
    }
    fn start_npcs(&self) -> &[i32] {
        &[MARQUEZ]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[MARQUEZ, MUSHIKA, ASAMAH, KARAKAWEI, MANTARASA]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32113-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= 75 {
                    ctx.start_quest();
                }
            }
            "32113-04.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "32114-02.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "32115-04.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "32117-02.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_var("progress", "1");
                }
            }
            "32117-03.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "32118-02.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.give_items(EGG, 1);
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
                htmltext = if ctx.player_level() < 75 {
                    "32113-01a.htm"
                } else {
                    "32113-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MARQUEZ => {
                        if cond == 1 {
                            htmltext = "32113-03.htm".into();
                        } else if cond > 1 {
                            htmltext = "32113-04a.htm".into();
                        }
                    }
                    MUSHIKA => {
                        if cond == 2 {
                            htmltext = "32114-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "32114-03.htm".into();
                        }
                    }
                    ASAMAH => {
                        if cond == 3 {
                            htmltext = "32115-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "32115-05.htm".into();
                            ctx.take_items(EGG, -1);
                            ctx.give_adena(71318, true);
                            ctx.exit_quest(false, true);
                        }
                    }
                    KARAKAWEI => {
                        if cond == 4 {
                            htmltext = "32117-01.htm".into();
                            if ctx.get_int("progress") == 1 {
                                htmltext = "32117-02.htm".into();
                            }
                        } else if cond > 4 {
                            htmltext = "32117-04.htm".into();
                        }
                    }
                    MANTARASA => {
                        if cond == 5 {
                            htmltext = "32118-01.htm".into();
                        } else if cond > 5 {
                            htmltext = "32118-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = if ctx.npc_id == ASAMAH {
                    "32115-06.htm".into()
                } else {
                    ctx.already_completed_html()
                };
            }
            _ => {}
        }
        Some(htmltext)
    }
}
