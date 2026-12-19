//! Meeting with the Golden Ram (18) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00018_MeetingWithTheGoldenRam/Q00018_MeetingWithTheGoldenRam.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const DONAL: i32 = 31314;
const DAISY: i32 = 31315;
const ABERCROMBIE: i32 = 31555;
// Items
const SUPPLY_BOX: i32 = 7245;

pub struct Q00018MeetingWithTheGoldenRam;

impl QuestScript for Q00018MeetingWithTheGoldenRam {
    fn id(&self) -> i32 {
        18
    }

    fn name(&self) -> &'static str {
        "Q00018_MeetingWithTheGoldenRam"
    }

    fn description(&self) -> &'static str {
        "Meeting with the Golden Ram"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00018_MeetingWithTheGoldenRam"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DONAL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DONAL, DAISY, ABERCROMBIE]
    }

    fn quest_items(&self) -> &[i32] {
        &[SUPPLY_BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31314-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= 66 {
                    ctx.start_quest();
                }
            }
            "31315-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(SUPPLY_BOX, 1);
                }
            }
            "31555-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[SUPPLY_BOX]) {
                    ctx.take_items(SUPPLY_BOX, -1);
                    ctx.give_adena(15000, true);
                    ctx.add_exp_and_sp(50000, 0);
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
                htmltext = if ctx.player_level() < 66 {
                    "31314-02.htm"
                } else {
                    "31314-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    DONAL => htmltext = "31314-04.htm".into(),
                    DAISY => {
                        if cond == 1 {
                            htmltext = "31315-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "31315-03.htm".into();
                        }
                    }
                    ABERCROMBIE => {
                        if cond == 2 {
                            htmltext = "31555-01.htm".into();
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
