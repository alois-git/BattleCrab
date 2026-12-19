//! Secret Buried in the Swamp (31) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00031_SecretBuriedInTheSwamp/Q00031_SecretBuriedInTheSwamp.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ABERCROMBIE: i32 = 31555;
const FORGOTTEN_MONUMENT_1: i32 = 31661;
const FORGOTTEN_MONUMENT_2: i32 = 31662;
const FORGOTTEN_MONUMENT_3: i32 = 31663;
const FORGOTTEN_MONUMENT_4: i32 = 31664;
const CORPSE_OF_DWARF: i32 = 31665;

// Item
const KRORIN_JOURNAL: i32 = 7252;

pub struct Q00031SecretBuriedInTheSwamp;

impl QuestScript for Q00031SecretBuriedInTheSwamp {
    fn id(&self) -> i32 {
        31
    }

    fn name(&self) -> &'static str {
        "Q00031_SecretBuriedInTheSwamp"
    }

    fn description(&self) -> &'static str {
        "Secret Buried in the Swamp"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00031_SecretBuriedInTheSwamp"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ABERCROMBIE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            ABERCROMBIE,
            CORPSE_OF_DWARF,
            FORGOTTEN_MONUMENT_1,
            FORGOTTEN_MONUMENT_2,
            FORGOTTEN_MONUMENT_3,
            FORGOTTEN_MONUMENT_4,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[KRORIN_JOURNAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31555-01.htm" => {
                if ctx.is_created() && ctx.player_level() >= 66 {
                    ctx.start_quest();
                }
            }
            "31665-01.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(KRORIN_JOURNAL, 1);
                }
            }
            "31555-04.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[KRORIN_JOURNAL]) {
                    ctx.set_cond(3, true);
                }
            }
            "31661-01.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "31662-01.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "31663-01.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "31664-01.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "31555-07.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[KRORIN_JOURNAL]) {
                    ctx.take_items(KRORIN_JOURNAL, -1);
                    ctx.give_adena(40000, true);
                    ctx.add_exp_and_sp(130000, 0);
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
                    "31555-00a.htm"
                } else {
                    "31555-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ABERCROMBIE => {
                        if cond == 1 {
                            htmltext = "31555-02.htm".into();
                        } else if cond == 2 {
                            htmltext = "31555-03.htm".into();
                        } else if cond > 2 && cond < 7 {
                            htmltext = "31555-05.htm".into();
                        } else if cond == 7 {
                            htmltext = "31555-06.htm".into();
                        }
                    }
                    CORPSE_OF_DWARF => {
                        if cond == 1 {
                            htmltext = "31665-00.htm".into();
                        } else if cond > 1 {
                            htmltext = "31665-02.htm".into();
                        }
                    }
                    FORGOTTEN_MONUMENT_1 => {
                        if cond == 3 {
                            htmltext = "31661-00.htm".into();
                        } else if cond > 3 {
                            htmltext = "31661-02.htm".into();
                        }
                    }
                    FORGOTTEN_MONUMENT_2 => {
                        if cond == 4 {
                            htmltext = "31662-00.htm".into();
                        } else if cond > 4 {
                            htmltext = "31662-02.htm".into();
                        }
                    }
                    FORGOTTEN_MONUMENT_3 => {
                        if cond == 5 {
                            htmltext = "31663-00.htm".into();
                        } else if cond > 5 {
                            htmltext = "31663-02.htm".into();
                        }
                    }
                    FORGOTTEN_MONUMENT_4 => {
                        if cond == 6 {
                            htmltext = "31664-00.htm".into();
                        } else if cond > 6 {
                            htmltext = "31664-02.htm".into();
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
