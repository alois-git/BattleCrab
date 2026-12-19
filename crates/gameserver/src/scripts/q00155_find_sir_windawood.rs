//! Find Sir Windawood (155) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00155_FindSirWindawood/Q00155_FindSirWindawood.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ABELLOS: i32 = 30042;
const WINDAWOOD: i32 = 30311;
// Items
const OFFICIAL_LETTER: i32 = 1019;
const HASTE_POTION: i32 = 734;

pub struct Q00155FindSirWindawood;

impl QuestScript for Q00155FindSirWindawood {
    fn id(&self) -> i32 {
        155
    }
    fn name(&self) -> &'static str {
        "Q00155_FindSirWindawood"
    }
    fn description(&self) -> &'static str {
        "Find Sir Windawood"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00155_FindSirWindawood"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ABELLOS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[WINDAWOOD, ABELLOS]
    }
    fn quest_items(&self) -> &[i32] {
        &[OFFICIAL_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30042-02.htm" && ctx.is_created() && ctx.player_level() >= 3 {
            ctx.start_quest();
            ctx.give_items(OFFICIAL_LETTER, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 3 {
                    "30042-01a.htm"
                } else {
                    "30042-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                ABELLOS => htmltext = "30042-03.htm".into(),
                WINDAWOOD => {
                    if ctx.has_quest_items(&[OFFICIAL_LETTER]) {
                        htmltext = "30311-01.htm".into();
                        ctx.take_items(OFFICIAL_LETTER, -1);
                        ctx.reward_items(HASTE_POTION, 1);
                        ctx.exit_quest(false, true);
                    }
                }
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
