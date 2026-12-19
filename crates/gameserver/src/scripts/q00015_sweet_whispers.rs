//! Sweet Whispers (15) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00015_SweetWhispers/Q00015_SweetWhispers.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const VLADIMIR: i32 = 31302;
const HIERARCH: i32 = 31517;
const MYSTERIOUS_NECRO: i32 = 31518;

pub struct Q00015SweetWhispers;

impl QuestScript for Q00015SweetWhispers {
    fn id(&self) -> i32 {
        15
    }

    fn name(&self) -> &'static str {
        "Q00015_SweetWhispers"
    }

    fn description(&self) -> &'static str {
        "Sweet Whispers"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00015_SweetWhispers"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VLADIMIR]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VLADIMIR, HIERARCH, MYSTERIOUS_NECRO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31302-01.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "31518-01.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31517-01.htm" => {
                if ctx.is_cond(2) {
                    ctx.add_exp_and_sp(60217, 0);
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
                    "31302-00a.htm"
                } else {
                    "31302-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    VLADIMIR => htmltext = "31302-01a.htm".into(),
                    MYSTERIOUS_NECRO => {
                        if cond == 1 {
                            htmltext = "31518-00.htm".into();
                        } else if cond == 2 {
                            htmltext = "31518-01a.htm".into();
                        }
                    }
                    HIERARCH => {
                        if cond == 2 {
                            htmltext = "31517-00.htm".into();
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
