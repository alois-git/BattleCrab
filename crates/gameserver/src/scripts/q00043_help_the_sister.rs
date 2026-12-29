//! Help the Sister! (43) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00043_HelpTheSister/Q00043_HelpTheSister.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const COOPER: i32 = 30829;
const GALLADUCCI: i32 = 30097;

// Monsters
const SPECTER: i32 = 20171;
const SORROW_MAIDEN: i32 = 20197;

// Items
const CRAFTED_DAGGER: i32 = 220;
const MAP_PIECE: i32 = 7550;
const MAP: i32 = 7551;
const PET_TICKET: i32 = 7584;

pub struct Q00043HelpTheSister;

impl QuestScript for Q00043HelpTheSister {
    fn id(&self) -> i32 {
        43
    }

    fn name(&self) -> &'static str {
        "Q00043_HelpTheSister"
    }

    fn description(&self) -> &'static str {
        "Help the Sister!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00043_HelpTheSister"
    }

    fn start_npcs(&self) -> &[i32] {
        &[COOPER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[COOPER, GALLADUCCI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SPECTER, SORROW_MAIDEN]
    }

    fn quest_items(&self) -> &[i32] {
        &[MAP_PIECE, MAP]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30829-01.htm" => {
                if ctx.is_created() && ctx.player_level() >= 26 {
                    ctx.start_quest();
                }
            }
            "30829-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[CRAFTED_DAGGER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(CRAFTED_DAGGER, 1);
                }
            }
            "30829-05.htm" => {
                if ctx.is_cond(3) && ctx.quest_items_count(MAP_PIECE) >= 30 {
                    ctx.set_cond(4, true);
                    ctx.take_items(MAP_PIECE, 30);
                    ctx.give_items(MAP, 1);
                }
            }
            "30097-06.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[MAP]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(MAP, -1);
                }
            }
            "30829-07.htm" => {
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
                htmltext = if ctx.player_level() < 26 {
                    "30829-00a.htm"
                } else {
                    "30829-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    COOPER => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[CRAFTED_DAGGER]) {
                                "30829-01a.htm"
                            } else {
                                "30829-02.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30829-03a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30829-04.htm".into();
                        } else if cond == 4 {
                            htmltext = "30829-05a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30829-06.htm".into();
                        }
                    }
                    GALLADUCCI => {
                        if cond == 4 {
                            htmltext = "30097-05.htm".into();
                        } else if cond == 5 {
                            htmltext = "30097-06a.htm".into();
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
            ctx.give_items(MAP_PIECE, 1);
            if ctx.quest_items_count(MAP_PIECE) >= 30 {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
