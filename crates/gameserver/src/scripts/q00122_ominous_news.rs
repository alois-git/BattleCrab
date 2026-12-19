//! Ominous News (122) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00122_OminousNews/Q00122_OminousNews.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const MOIRA: i32 = 31979;
const KARUDA: i32 = 32017;

pub struct Q00122OminousNews;

impl QuestScript for Q00122OminousNews {
    fn id(&self) -> i32 {
        122
    }
    fn name(&self) -> &'static str {
        "Q00122_OminousNews"
    }
    fn description(&self) -> &'static str {
        "Ominous News"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00122_OminousNews"
    }
    fn start_npcs(&self) -> &[i32] {
        &[MOIRA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[MOIRA, KARUDA]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31979-03.htm" && ctx.is_created() && ctx.player_level() >= 20 {
            ctx.start_quest();
        } else if event == "32017-02.htm" && ctx.is_cond(1) {
            ctx.give_adena(1695, true);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 20 {
                    "31979-01.htm"
                } else {
                    "31979-02.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                MOIRA => htmltext = "31979-03.htm".into(),
                KARUDA => htmltext = "32017-01.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
