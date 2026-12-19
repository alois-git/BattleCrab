//! In Search of the Nest (109) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00109_InSearchOfTheNest/Q00109_InSearchOfTheNest.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const PIERCE: i32 = 31553;
const KAHMAN: i32 = 31554;
const SCOUT_CORPSE: i32 = 32015;
// Items
const SCOUT_MEMO: i32 = 8083;
const RECRUIT_BADGE: i32 = 7246;
const SOLDIER_BADGE: i32 = 7247;

pub struct Q00109InSearchOfTheNest;

impl QuestScript for Q00109InSearchOfTheNest {
    fn id(&self) -> i32 {
        109
    }

    fn name(&self) -> &'static str {
        "Q00109_InSearchOfTheNest"
    }

    fn description(&self) -> &'static str {
        "In Search of the Nest"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00109_InSearchOfTheNest"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PIERCE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PIERCE, SCOUT_CORPSE, KAHMAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[SCOUT_MEMO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31553-01.htm" => {
                if ctx.is_created()
                    && ctx.player_level() >= 66
                    && ctx.has_at_least_one_quest_item(&[RECRUIT_BADGE, SOLDIER_BADGE])
                {
                    ctx.start_quest();
                }
            }
            "32015-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(SCOUT_MEMO, 1);
                }
            }
            "31553-03.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[SCOUT_MEMO]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(SCOUT_MEMO, -1);
                }
            }
            "31554-02.htm" => {
                if ctx.is_cond(3) {
                    ctx.give_adena(5168, true);
                    ctx.exit_quest(false, true);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                // Must worn one or other Golden Ram Badge in order to be accepted.
                htmltext = if ctx.player_level() >= 66
                    && ctx.has_at_least_one_quest_item(&[RECRUIT_BADGE, SOLDIER_BADGE])
                {
                    "31553-00.htm"
                } else {
                    "31553-00a.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    PIERCE => {
                        if cond == 1 {
                            htmltext = "31553-01a.htm".into();
                        } else if cond == 2 {
                            htmltext = "31553-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "31553-03.htm".into();
                        }
                    }
                    SCOUT_CORPSE => {
                        if cond == 1 {
                            htmltext = "32015-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "32015-02.htm".into();
                        }
                    }
                    KAHMAN => {
                        if cond == 3 {
                            htmltext = "31554-01.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }

        Some(htmltext)
    }
}
