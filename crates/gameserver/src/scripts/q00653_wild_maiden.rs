//! Quest 653: Wild Maiden.
//!
//! Suki runs away with an escape scroll (see [`runaway`](super::runaway)).

use super::runaway::Runaway;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const SUKI: i32 = 32013;
const GALIBREDO: i32 = 30181;
// Item
const SCROLL_OF_ESCAPE: i32 = 736;
const ESCAPE_SKILL: i32 = 2013;
const ESCAPE_HIT_TIME_MS: i32 = 3500;
const MIN_LEVEL: i32 = 36;
const RUNAWAY: Runaway = Runaway {
    npc_id: SUKI,
    escape_ms: 4000,
    away_spread_minutes: 15,
    places: &[
        (69152, 88816, -3408),
        (75392, 87600, -3344),
        (67920, 77888, -3616),
        (76544, 73616, -3709),
        (66768, 72016, -3677),
        (71520, 67936, -3564),
    ],
};

pub struct Q00653WildMaiden;

impl QuestScript for Q00653WildMaiden {
    fn id(&self) -> i32 {
        653
    }

    fn name(&self) -> &'static str {
        "Q00653_WildMaiden"
    }

    fn description(&self) -> &'static str {
        "Wild Maiden"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00653_WildMaiden"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SUKI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SUKI, GALIBREDO]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        RUNAWAY.appear(ctx);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32013-03.htm" {
            if RUNAWAY.is_leaving(ctx) {
                htmltext = "32013-06.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.has_quest_items(&[SCROLL_OF_ESCAPE]) {
                ctx.start_quest();
                ctx.take_items(SCROLL_OF_ESCAPE, 1);
                let npc = ctx.npc;
                ctx.broadcast_npc_self_cast(npc, ESCAPE_SKILL, 1, ESCAPE_HIT_TIME_MS);
                RUNAWAY.leave(ctx);
            } else {
                htmltext = "32013-03a.htm".into();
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
                    "32013-01.htm"
                } else {
                    "32013-02.htm"
                }
                .into()
            }
            state::STARTED => match ctx.npc_id {
                GALIBREDO => {
                    htmltext = "30181-01.htm".into();
                    ctx.give_adena(2553, true);
                    ctx.exit_quest(true, true);
                }
                SUKI => htmltext = "32013-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}
