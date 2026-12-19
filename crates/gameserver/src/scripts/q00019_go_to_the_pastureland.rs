//! Go to the Pastureland! (19) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00019_GoToThePastureland/Q00019_GoToThePastureland.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const VLADIMIR: i32 = 31302;
const TUNATUN: i32 = 31537;
// Items
const YOUNG_WILD_BEAST_MEAT: i32 = 7547;

pub struct Q00019GoToThePastureland;

impl QuestScript for Q00019GoToThePastureland {
    fn id(&self) -> i32 {
        19
    }

    fn name(&self) -> &'static str {
        "Q00019_GoToThePastureland"
    }

    fn description(&self) -> &'static str {
        "Go to the Pastureland!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00019_GoToThePastureland"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VLADIMIR]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VLADIMIR, TUNATUN]
    }

    fn quest_items(&self) -> &[i32] {
        &[YOUNG_WILD_BEAST_MEAT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31302-01.htm" && ctx.is_created() && ctx.player_level() >= 63 {
            ctx.start_quest();
            ctx.give_items(YOUNG_WILD_BEAST_MEAT, 1);
        } else if event == "019_finish" && ctx.is_started() {
            if ctx.has_quest_items(&[YOUNG_WILD_BEAST_MEAT]) {
                htmltext = "31537-01.htm".into();
                ctx.take_items(YOUNG_WILD_BEAST_MEAT, -1);
                ctx.give_adena(30000, true);
                ctx.exit_quest(false, true);
            } else {
                htmltext = "31537-02.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 63 {
                    "31302-03.htm"
                } else {
                    "31302-00.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                VLADIMIR => htmltext = "31302-02.htm".into(),
                TUNATUN => htmltext = "31537-00.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
