//! Sacrifice to the Sea (154) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00154_SacrificeToTheSea/Q00154_SacrificeToTheSea.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ROCKSWELL: i32 = 30312;
const CRISTEL: i32 = 30051;
const ROLFE: i32 = 30055;
// Items
const FOX_FUR: i32 = 1032;
const FOX_FUR_YARN: i32 = 1033;
const MAIDEN_DOLL: i32 = 1034;
// Reward
const EARING: i32 = 113;

pub struct Q00154SacrificeToTheSea;

impl QuestScript for Q00154SacrificeToTheSea {
    fn id(&self) -> i32 {
        154
    }
    fn name(&self) -> &'static str {
        "Q00154_SacrificeToTheSea"
    }
    fn description(&self) -> &'static str {
        "Sacrifice to the Sea"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00154_SacrificeToTheSea"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ROCKSWELL]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ROCKSWELL, CRISTEL, ROLFE]
    }
    fn kill_npcs(&self) -> &[i32] {
        // Following Keltirs can be found near Talking Island.
        &[20481, 20544, 20545]
    }
    fn quest_items(&self) -> &[i32] {
        &[FOX_FUR, FOX_FUR_YARN, MAIDEN_DOLL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30312-04.htm" && ctx.is_created() && ctx.player_level() >= 2 {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 2 {
                    "30312-02.htm"
                } else {
                    "30312-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ROCKSWELL => {
                        if cond == 1 {
                            htmltext = "30312-05.htm".into();
                        } else if cond == 2 {
                            htmltext = "30312-08.htm".into();
                        } else if cond == 3 {
                            htmltext = "30312-06.htm".into();
                        } else if cond == 4 {
                            htmltext = "30312-07.htm".into();
                            ctx.take_items(MAIDEN_DOLL, -1);
                            ctx.give_items(EARING, 1);
                            ctx.add_exp_and_sp(100, 0);
                            ctx.exit_quest(false, true);
                        }
                    }
                    CRISTEL => {
                        if cond == 1 {
                            htmltext = if ctx.has_quest_items(&[FOX_FUR]) {
                                "30051-01.htm"
                            } else {
                                "30051-01a.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30051-02.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(FOX_FUR, -1);
                            ctx.give_items(FOX_FUR_YARN, 1);
                        } else if cond == 3 {
                            htmltext = "30051-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30051-04.htm".into();
                        }
                    }
                    ROLFE => {
                        if cond < 3 {
                            htmltext = "30055-03.htm".into();
                        } else if cond == 3 {
                            htmltext = "30055-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(FOX_FUR_YARN, -1);
                            ctx.give_items(MAIDEN_DOLL, 1);
                        } else if cond == 4 {
                            htmltext = "30055-02.htm".into();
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

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 3) else {
            return;
        };
        ctx.retarget(member);
        if ctx.give_item_randomly(FOX_FUR, 1, 10, 0.4, true) {
            ctx.set_cond(2, false);
        }
    }
}
