//! Pavel the Giant (121) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00121_PavelTheGiant/Q00121_PavelTheGiant.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const NEWYEAR: i32 = 31961;
const YUMI: i32 = 32041;

pub struct Q00121PavelTheGiant;

impl QuestScript for Q00121PavelTheGiant {
    fn id(&self) -> i32 {
        121
    }
    fn name(&self) -> &'static str {
        "Q00121_PavelTheGiant"
    }
    fn description(&self) -> &'static str {
        "Pavel the Giant"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00121_PavelTheGiant"
    }
    fn start_npcs(&self) -> &[i32] {
        &[NEWYEAR]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[NEWYEAR, YUMI]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31961-2.htm" && ctx.is_created() && ctx.player_level() >= 46 {
            ctx.start_quest();
        } else if event == "32041-2.htm" && ctx.is_cond(1) {
            ctx.add_exp_and_sp(76960, 5793);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 46 {
                    "31961-1a.htm"
                } else {
                    "31961-1.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                NEWYEAR => htmltext = "31961-2a.htm".into(),
                YUMI => htmltext = "32041-1.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
