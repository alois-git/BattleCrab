//! Walk of Fate (112) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00112_WalkOfFate/Q00112_WalkOfFate.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const LIVINA: i32 = 30572;
const KARUDA: i32 = 32017;
// Rewards
const ENCHANT_D: i32 = 956;

pub struct Q00112WalkOfFate;

impl QuestScript for Q00112WalkOfFate {
    fn id(&self) -> i32 {
        112
    }

    fn name(&self) -> &'static str {
        "Q00112_WalkOfFate"
    }

    fn description(&self) -> &'static str {
        "Walk of Fate"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00112_WalkOfFate"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LIVINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LIVINA, KARUDA]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30572-02.htm" && ctx.is_created() && ctx.player_level() >= 20 {
            ctx.start_quest();
        } else if event == "32017-02.htm" {
            if !ctx.is_cond(1) {
                return Some(htmltext);
            }
            ctx.give_items(ENCHANT_D, 1);
            ctx.give_adena(4665, true);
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
                    "30572-00.htm"
                } else {
                    "30572-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                LIVINA => htmltext = "30572-03.htm".into(),
                KARUDA => htmltext = "32017-01.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }

        Some(htmltext)
    }
}
