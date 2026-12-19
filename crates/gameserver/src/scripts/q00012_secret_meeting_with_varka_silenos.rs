//! Secret Meeting With Varka Silenos (12) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00012_SecretMeetingWithVarkaSilenos/Q00012_SecretMeetingWithVarkaSilenos.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const CADMON: i32 = 31296;
const HELMUT: i32 = 31258;
const NARAN_ASHANUK: i32 = 31378;
// Items
const MUNITIONS_BOX: i32 = 7232;

pub struct Q00012SecretMeetingWithVarkaSilenos;

impl QuestScript for Q00012SecretMeetingWithVarkaSilenos {
    fn id(&self) -> i32 {
        12
    }

    fn name(&self) -> &'static str {
        "Q00012_SecretMeetingWithVarkaSilenos"
    }

    fn description(&self) -> &'static str {
        "Secret Meeting With Varka Silenos"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00012_SecretMeetingWithVarkaSilenos"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CADMON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CADMON, HELMUT, NARAN_ASHANUK]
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
            "31258-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.give_items(MUNITIONS_BOX, 1);
                    ctx.set_cond(2, true);
                }
            }
            "31378-02.htm" => {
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
                    HELMUT => {
                        if cond == 1 {
                            htmltext = "31258-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "31258-03.htm".into();
                        }
                    }
                    NARAN_ASHANUK => {
                        if cond == 2 {
                            htmltext = "31378-01.htm".into();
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
