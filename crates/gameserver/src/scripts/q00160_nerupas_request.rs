//! Nerupa's Request (160) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00160_NerupasRequest/Q00160_NerupasRequest.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const NERUPA: i32 = 30370;
const UNOREN: i32 = 30147;
const CREAMEES: i32 = 30149;
const JULIA: i32 = 30152;
// Items
const SILVERY_SPIDERSILK: i32 = 1026;
const UNOREN_RECEIPT: i32 = 1027;
const CREAMEES_TICKET: i32 = 1028;
const NIGHTSHADE_LEAF: i32 = 1029;
// Reward
const LESSER_HEALING_POTION: i32 = 1060;
/// `Race.ELF`.
const ELF: i32 = 1;

pub struct Q00160NerupasRequest;

impl QuestScript for Q00160NerupasRequest {
    fn id(&self) -> i32 {
        160
    }
    fn name(&self) -> &'static str {
        "Q00160_NerupasRequest"
    }
    fn description(&self) -> &'static str {
        "Nerupa's Request"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00160_NerupasRequest"
    }
    fn start_npcs(&self) -> &[i32] {
        &[NERUPA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[NERUPA, UNOREN, CREAMEES, JULIA]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            SILVERY_SPIDERSILK,
            UNOREN_RECEIPT,
            CREAMEES_TICKET,
            NIGHTSHADE_LEAF,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30370-04.htm"
            && ctx.is_created()
            && ctx.player_race() == ELF
            && ctx.player_level() >= 3
        {
            ctx.start_quest();
            ctx.give_items(SILVERY_SPIDERSILK, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ELF {
                    "30370-00.htm"
                } else if ctx.player_level() < 3 {
                    "30370-02.htm"
                } else {
                    "30370-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    NERUPA => {
                        if cond < 4 {
                            htmltext = "30370-05.htm".into();
                        } else if cond == 4 {
                            htmltext = "30370-06.htm".into();
                            ctx.take_items(NIGHTSHADE_LEAF, -1);
                            ctx.reward_items(LESSER_HEALING_POTION, 5);
                            ctx.add_exp_and_sp(1000, 0);
                            ctx.exit_quest(false, true);
                        }
                    }
                    UNOREN => {
                        if cond == 1 {
                            htmltext = "30147-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(SILVERY_SPIDERSILK, -1);
                            ctx.give_items(UNOREN_RECEIPT, 1);
                        } else if cond == 2 {
                            htmltext = "30147-02.htm".into();
                        } else if cond == 4 {
                            htmltext = "30147-03.htm".into();
                        }
                    }
                    CREAMEES => {
                        if cond == 2 {
                            htmltext = "30149-01.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(UNOREN_RECEIPT, -1);
                            ctx.give_items(CREAMEES_TICKET, 1);
                        } else if cond == 3 {
                            htmltext = "30149-02.htm".into();
                        } else if cond == 4 {
                            htmltext = "30149-03.htm".into();
                        }
                    }
                    JULIA => {
                        if cond == 3 {
                            htmltext = "30152-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(CREAMEES_TICKET, -1);
                            ctx.give_items(NIGHTSHADE_LEAF, 1);
                        } else if cond == 4 {
                            htmltext = "30152-02.htm".into();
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
