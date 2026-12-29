//! Quest 353: Power of Darkness.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const GALMAN: i32 = 31044;
// Monsters
const MALRUK_SUCCUBUS: i32 = 20244;
const MALRUK_SUCCUBUS_TUREN: i32 = 20245;
const MALRUK_SUCCUBUS_2: i32 = 20283;
const MALRUK_SUCCUBUS_TUREN_2: i32 = 20284;
// Item
const STONE: i32 = 5862;
const MIN_LEVEL: i32 = 55;

pub struct Q00353PowerOfDarkness;

impl QuestScript for Q00353PowerOfDarkness {
    fn id(&self) -> i32 {
        353
    }

    fn name(&self) -> &'static str {
        "Q00353_PowerOfDarkness"
    }

    fn description(&self) -> &'static str {
        "Power of Darkness"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00353_PowerOfDarkness"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GALMAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GALMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            MALRUK_SUCCUBUS,
            MALRUK_SUCCUBUS_TUREN,
            MALRUK_SUCCUBUS_2,
            MALRUK_SUCCUBUS_TUREN_2,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[STONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31044-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31044-08.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31044-01.htm"
                } else {
                    "31044-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let stones = ctx.quest_items_count(STONE);
                if stones == 0 {
                    htmltext = "31044-05.htm".into();
                } else {
                    htmltext = "31044-06.htm".into();
                    ctx.take_items(STONE, -1);
                    ctx.give_adena(2500 + 230 * stones, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let chance = if matches!(ctx.npc_id, MALRUK_SUCCUBUS | MALRUK_SUCCUBUS_2) {
            48
        } else {
            50
        };
        if ctx.roll(100) < chance {
            ctx.give_items(STONE, 1);
        }
    }
}
