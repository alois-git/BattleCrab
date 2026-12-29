//! Help the Son! (44) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00044_HelpTheSon/Q00044_HelpTheSon.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const LUNDY: i32 = 30827;
const DRIKUS: i32 = 30505;

// Monsters
const MAILLE: i32 = 20919;
const MAILLE_SCOUT: i32 = 20920;
const MAILLE_GUARD: i32 = 20921;

// Items
const WORK_HAMMER: i32 = 168;
const GEMSTONE_FRAGMENT: i32 = 7552;
const GEMSTONE: i32 = 7553;
const PET_TICKET: i32 = 7585;

pub struct Q00044HelpTheSon;

impl QuestScript for Q00044HelpTheSon {
    fn id(&self) -> i32 {
        44
    }

    fn name(&self) -> &'static str {
        "Q00044_HelpTheSon"
    }

    fn description(&self) -> &'static str {
        "Help the Son!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00044_HelpTheSon"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LUNDY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LUNDY, DRIKUS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MAILLE, MAILLE_SCOUT, MAILLE_GUARD]
    }

    fn quest_items(&self) -> &[i32] {
        &[GEMSTONE_FRAGMENT, GEMSTONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30827-01.htm" => {
                if ctx.is_created() && ctx.player_level() >= 24 {
                    ctx.start_quest();
                }
            }
            "30827-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[WORK_HAMMER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(WORK_HAMMER, 1);
                }
            }
            "30827-05.htm" => {
                if ctx.is_cond(3) && ctx.quest_items_count(GEMSTONE_FRAGMENT) >= 30 {
                    ctx.set_cond(4, true);
                    ctx.take_items(GEMSTONE_FRAGMENT, 30);
                    ctx.give_items(GEMSTONE, 1);
                }
            }
            "30505-06.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[GEMSTONE]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(GEMSTONE, -1);
                }
            }
            "30827-07.htm" => {
                if ctx.is_cond(5) {
                    ctx.give_items(PET_TICKET, 1);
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
                htmltext = if ctx.player_level() < 24 {
                    "30827-00a.htm"
                } else {
                    "30827-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LUNDY => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[WORK_HAMMER]) {
                                "30827-01a.htm"
                            } else {
                                "30827-02.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30827-03a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30827-04.htm".into();
                        } else if cond == 4 {
                            htmltext = "30827-05a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30827-06.htm".into();
                        }
                    }
                    DRIKUS => {
                        if cond == 4 {
                            htmltext = "30505-05.htm".into();
                        } else if cond == 5 {
                            htmltext = "30505-06a.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(2) && ctx.in_party_range(ctx.player, true) {
            ctx.give_items(GEMSTONE_FRAGMENT, 1);
            if ctx.quest_items_count(GEMSTONE_FRAGMENT) >= 30 {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
