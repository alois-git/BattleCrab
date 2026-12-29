//! An Aged Ex-Adventurer (652) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00652_AnAgedExAdventurer/Q00652_AnAgedExAdventurer.java`.
//!
//! Whoever helps Tantan sees him walk off (see [`runaway`](super::runaway)).

use super::runaway::Runaway;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const TANTAN: i32 = 32012;
const SARA: i32 = 30180;

// Item
const SOULSHOT_C: i32 = 1464;

// Reward
const ENCHANT_ARMOR_D: i32 = 956;

const RUNAWAY: Runaway = Runaway {
    npc_id: TANTAN,
    escape_ms: 6000,
    away_spread_minutes: 15,
    places: &[
        (89856, -7248, -3034),
        (79232, -5904, -2864),
        (77584, -1120, -3626),
        (96640, -1296, -3648),
        (94416, -10256, -3245),
    ],
};

pub struct Q00652AnAgedExAdventurer;

impl QuestScript for Q00652AnAgedExAdventurer {
    fn id(&self) -> i32 {
        652
    }

    fn name(&self) -> &'static str {
        "Q00652_AnAgedExAdventurer"
    }

    fn description(&self) -> &'static str {
        "An Aged Ex-Adventurer"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00652_AnAgedExAdventurer"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TANTAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TANTAN, SARA]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        RUNAWAY.appear(ctx);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "32012-02.htm" {
            if RUNAWAY.is_leaving(ctx) {
                htmltext = "32012-06.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.quest_items_count(SOULSHOT_C) >= 100 {
                ctx.start_quest();
                ctx.take_items(SOULSHOT_C, 100);
                let npc = ctx.npc;
                ctx.npc_move_to(npc, 85326, 7869, -3620);
                RUNAWAY.leave(ctx);
            } else {
                htmltext = "32012-02a.htm".into();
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
                htmltext = if ctx.player_level() < 46 {
                    "32012-00.htm"
                } else {
                    "32012-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                SARA => {
                    if ctx.roll(100) < 50 {
                        htmltext = "30180-01.htm".into();
                        ctx.give_adena(5026, true);
                        ctx.give_items(ENCHANT_ARMOR_D, 1);
                    } else {
                        htmltext = "30180-02.htm".into();
                        ctx.give_adena(10000, true);
                    }
                    ctx.exit_quest(true, true);
                }
                TANTAN => htmltext = "32012-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }

        Some(htmltext)
    }
}
