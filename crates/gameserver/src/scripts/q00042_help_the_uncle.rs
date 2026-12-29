//! Help the Uncle! (42) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00042_HelpTheUncle/Q00042_HelpTheUncle.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const WATERS: i32 = 30828;
const SOPHYA: i32 = 30735;

// Monsters
const MONSTER_EYE_DESTROYER: i32 = 20068;
const MONSTER_EYE_GAZER: i32 = 20266;

// Items
const TRIDENT: i32 = 291;
const MAP_PIECE: i32 = 7548;
const MAP: i32 = 7549;
const PET_TICKET: i32 = 7583;

pub struct Q00042HelpTheUncle;

impl QuestScript for Q00042HelpTheUncle {
    fn id(&self) -> i32 {
        42
    }

    fn name(&self) -> &'static str {
        "Q00042_HelpTheUncle"
    }

    fn description(&self) -> &'static str {
        "Help the Uncle!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00042_HelpTheUncle"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WATERS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WATERS, SOPHYA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MONSTER_EYE_DESTROYER, MONSTER_EYE_GAZER]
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
            "30828-01.htm" => {
                if ctx.is_created() && ctx.player_level() >= 25 {
                    ctx.start_quest();
                }
            }
            "30828-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[TRIDENT]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(TRIDENT, 1);
                }
            }
            "30828-05.htm" => {
                if ctx.is_cond(3) && ctx.quest_items_count(MAP_PIECE) >= 30 {
                    ctx.set_cond(4, true);
                    ctx.take_items(MAP_PIECE, 30);
                    ctx.give_items(MAP, 1);
                }
            }
            "30735-06.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[MAP]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(MAP, -1);
                }
            }
            "30828-07.htm" => {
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
                htmltext = if ctx.player_level() < 25 {
                    "30828-00a.htm"
                } else {
                    "30828-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    WATERS => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[TRIDENT]) {
                                "30828-01a.htm"
                            } else {
                                "30828-02.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30828-03a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30828-04.htm".into();
                        } else if cond == 4 {
                            htmltext = "30828-05a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30828-06.htm".into();
                        }
                    }
                    SOPHYA => {
                        if cond == 4 {
                            htmltext = "30735-05.htm".into();
                        } else if cond == 5 {
                            htmltext = "30735-06a.htm".into();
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
