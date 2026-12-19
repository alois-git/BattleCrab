//! Chest Caught With A Bait Of Fire (30) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00030_ChestCaughtWithABaitOfFire/Q00030_ChestCaughtWithABaitOfFire.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const LINNAEUS: i32 = 31577;
const RUKAL: i32 = 30629;

// Items
const RED_TREASURE_BOX: i32 = 6511;
const MUSICAL_SCORE: i32 = 7628;
const NECKLACE_OF_PROTECTION: i32 = 916;

pub struct Q00030ChestCaughtWithABaitOfFire;

impl QuestScript for Q00030ChestCaughtWithABaitOfFire {
    fn id(&self) -> i32 {
        30
    }

    fn name(&self) -> &'static str {
        "Q00030_ChestCaughtWithABaitOfFire"
    }

    fn description(&self) -> &'static str {
        "Chest caught with a bait of fire"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00030_ChestCaughtWithABaitOfFire"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LINNAEUS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LINNAEUS, RUKAL]
    }

    fn quest_items(&self) -> &[i32] {
        &[MUSICAL_SCORE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31577-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "31577-07.htm" => {
                if ctx.is_cond(1) {
                    if ctx.has_quest_items(&[RED_TREASURE_BOX]) {
                        ctx.set_cond(2, false);
                        ctx.take_items(RED_TREASURE_BOX, 1);
                        ctx.give_items(MUSICAL_SCORE, 1);
                    } else {
                        htmltext = "31577-08.htm".into();
                    }
                }
            }
            "30629-02.htm" => {
                if ctx.is_cond(2) {
                    if ctx.has_quest_items(&[MUSICAL_SCORE]) {
                        htmltext = "30629-02.htm".into();
                        ctx.take_items(MUSICAL_SCORE, -1);
                        ctx.give_items(NECKLACE_OF_PROTECTION, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "30629-03.htm".into();
                    }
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
                htmltext = if ctx.player_level() < 60 {
                    "31577-02.htm"
                } else if ctx.other_quest_completed("Q00053_LinnaeusSpecialBait") {
                    "31577-01.htm"
                } else {
                    "31577-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LINNAEUS => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[RED_TREASURE_BOX]) {
                                "31577-06.htm"
                            } else {
                                "31577-05.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "31577-09.htm".into();
                        }
                    }
                    RUKAL => {
                        if cond == 2 {
                            htmltext = "30629-01.htm".into();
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
