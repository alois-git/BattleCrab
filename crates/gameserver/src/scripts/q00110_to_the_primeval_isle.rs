//! To the Primeval Isle (110) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00110_ToThePrimevalIsle/Q00110_ToThePrimevalIsle.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ANTON: i32 = 31338;
const MARQUEZ: i32 = 32113;
// Item
const ANCIENT_BOOK: i32 = 8777;

pub struct Q00110ToThePrimevalIsle;

impl QuestScript for Q00110ToThePrimevalIsle {
    fn id(&self) -> i32 {
        110
    }

    fn name(&self) -> &'static str {
        "Q00110_ToThePrimevalIsle"
    }

    fn description(&self) -> &'static str {
        "To the Primeval Isle"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00110_ToThePrimevalIsle"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ANTON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ANTON, MARQUEZ]
    }

    fn quest_items(&self) -> &[i32] {
        &[ANCIENT_BOOK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31338-02.htm" && ctx.is_created() && ctx.player_level() >= 75 {
            ctx.start_quest();
            ctx.give_items(ANCIENT_BOOK, 1);
        } else if event == "32113-03.htm"
            && ctx.has_quest_items(&[ANCIENT_BOOK])
            && ctx.is_started()
        {
            ctx.take_items(ANCIENT_BOOK, -1);
            ctx.give_adena(169380, true);
            ctx.exit_quest(false, true);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 75 {
                    "31338-00.htm"
                } else {
                    "31338-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                ANTON => htmltext = "31338-01c.htm".into(),
                MARQUEZ => htmltext = "32113-01.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }

        Some(htmltext)
    }
}
