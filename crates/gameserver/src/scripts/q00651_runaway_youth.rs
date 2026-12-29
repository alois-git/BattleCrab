//! Quest 651: Runaway Youth.
//!
//! Ivan runs away with an escape scroll (see [`runaway`](super::runaway)).

use super::runaway::Runaway;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const IVAN: i32 = 32014;
const BATIDAE: i32 = 31989;
// Item
const SCROLL_OF_ESCAPE: i32 = 736;
const ESCAPE_SKILL: i32 = 2013;
const ESCAPE_HIT_TIME_MS: i32 = 3500;
const MIN_LEVEL: i32 = 26;
const RUNAWAY: Runaway = Runaway {
    npc_id: IVAN,
    escape_ms: 4000,
    away_spread_minutes: 10,
    places: &[
        (104000, -156496, -1968),
        (108912, -150000, -2416),
        (107888, -144688, -3660),
        (123248, -147680, -3520),
        (118176, -161008, -1072),
        (120880, -156720, -1673),
        (117024, -150304, -2320),
    ],
};

pub struct Q00651RunawayYouth;

impl QuestScript for Q00651RunawayYouth {
    fn id(&self) -> i32 {
        651
    }

    fn name(&self) -> &'static str {
        "Q00651_RunawayYouth"
    }

    fn description(&self) -> &'static str {
        "Runaway Youth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00651_RunawayYouth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[IVAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[IVAN, BATIDAE]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        RUNAWAY.appear(ctx);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32014-04.htm" {
            if RUNAWAY.is_leaving(ctx) {
                htmltext = "32014-06.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.has_quest_items(&[SCROLL_OF_ESCAPE]) {
                ctx.start_quest();
                ctx.take_items(SCROLL_OF_ESCAPE, 1);
                let npc = ctx.npc;
                ctx.broadcast_npc_self_cast(npc, ESCAPE_SKILL, 1, ESCAPE_HIT_TIME_MS);
                RUNAWAY.leave(ctx);
                htmltext = "32014-03.htm".into();
            } else {
                ctx.exit_quest(true, false);
            }
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        RUNAWAY.on_timer(ctx, name);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "32014-01.htm"
                } else {
                    "32014-02.htm"
                }
                .into()
            }
            state::STARTED => match ctx.npc_id {
                BATIDAE => {
                    htmltext = "31989-01.htm".into();
                    ctx.give_adena(2883, true);
                    ctx.exit_quest(true, true);
                }
                IVAN => htmltext = "32014-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}
