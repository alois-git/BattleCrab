//! Whereabouts of the Archaeologist (14) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00014_WhereaboutsOfTheArchaeologist/Q00014_WhereaboutsOfTheArchaeologist.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const LIESEL: i32 = 31263;
const GHOST_OF_ADVENTURER: i32 = 31538;
// Items
const LETTER: i32 = 7253;

pub struct Q00014WhereaboutsOfTheArchaeologist;

impl QuestScript for Q00014WhereaboutsOfTheArchaeologist {
    fn id(&self) -> i32 {
        14
    }

    fn name(&self) -> &'static str {
        "Q00014_WhereaboutsOfTheArchaeologist"
    }

    fn description(&self) -> &'static str {
        "Whereabouts of the Archaeologist"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00014_WhereaboutsOfTheArchaeologist"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LIESEL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LIESEL, GHOST_OF_ADVENTURER]
    }

    fn quest_items(&self) -> &[i32] {
        &[LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31263-2.htm" && ctx.is_created() && ctx.player_level() >= 74 {
            ctx.start_quest();
            ctx.give_items(LETTER, 1);
        } else if event == "31538-1.htm" && ctx.is_started() && ctx.has_quest_items(&[LETTER]) {
            ctx.take_items(LETTER, -1);
            ctx.give_adena(113228, true);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 74 {
                    "31263-1.htm"
                } else {
                    "31263-0.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                LIESEL => htmltext = "31263-2.htm".into(),
                GHOST_OF_ADVENTURER => htmltext = "31538-0.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
