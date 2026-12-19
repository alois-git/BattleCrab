//! Secret Meeting With Ketra Orcs (11) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00011_SecretMeetingWithKetraOrcs/Q00011_SecretMeetingWithKetraOrcs.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const CADMON: i32 = 31296;
const LEON: i32 = 31256;
const WAHKAN: i32 = 31371;
// Items
const MUNITIONS_BOX: i32 = 7231;

pub struct Q00011SecretMeetingWithKetraOrcs;

impl QuestScript for Q00011SecretMeetingWithKetraOrcs {
    fn id(&self) -> i32 {
        11
    }

    fn name(&self) -> &'static str {
        "Q00011_SecretMeetingWithKetraOrcs"
    }

    fn description(&self) -> &'static str {
        "Secret Meeting With Ketra Orcs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00011_SecretMeetingWithKetraOrcs"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CADMON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CADMON, LEON, WAHKAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[MUNITIONS_BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31296-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= 74 {
                    ctx.start_quest();
                }
            }
            "31256-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.give_items(MUNITIONS_BOX, 1);
                    ctx.set_cond(2, true);
                }
            }
            "31371-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[MUNITIONS_BOX]) {
                    ctx.take_items(MUNITIONS_BOX, -1);
                    ctx.add_exp_and_sp(79761, 0);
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
                htmltext = if ctx.player_level() < 74 {
                    "31296-02.htm"
                } else {
                    "31296-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    CADMON => {
                        if cond == 1 {
                            htmltext = "31296-04.htm".into();
                        }
                    }
                    LEON => {
                        if cond == 1 {
                            htmltext = "31256-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "31256-03.htm".into();
                        }
                    }
                    WAHKAN => {
                        if cond == 2 {
                            htmltext = "31371-01.htm".into();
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
