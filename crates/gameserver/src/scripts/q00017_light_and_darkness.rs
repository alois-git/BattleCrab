//! Light and Darkness (17) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00017_LightAndDarkness/Q00017_LightAndDarkness.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const HIERARCH: i32 = 31517;
const SAINT_ALTAR_1: i32 = 31508;
const SAINT_ALTAR_2: i32 = 31509;
const SAINT_ALTAR_3: i32 = 31510;
const SAINT_ALTAR_4: i32 = 31511;
// Items
const BLOOD_OF_SAINT: i32 = 7168;

pub struct Q00017LightAndDarkness;

impl QuestScript for Q00017LightAndDarkness {
    fn id(&self) -> i32 {
        17
    }

    fn name(&self) -> &'static str {
        "Q00017_LightAndDarkness"
    }

    fn description(&self) -> &'static str {
        "Light and Darkness"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00017_LightAndDarkness"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HIERARCH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HIERARCH, SAINT_ALTAR_1, SAINT_ALTAR_2, SAINT_ALTAR_3, SAINT_ALTAR_4]
    }

    fn quest_items(&self) -> &[i32] {
        &[BLOOD_OF_SAINT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        // Altar n's button at cond n: cond n + 1 for one blood, else "-03".
        let altar = match event {
            "31508-02.htm" => Some((1, "31508-03.htm")),
            "31509-02.htm" => Some((2, "31509-03.htm")),
            "31510-02.htm" => Some((3, "31510-03.htm")),
            "31511-02.htm" => Some((4, "31511-03.htm")),
            _ => None,
        };
        if event == "31517-04.htm" {
            if ctx.is_created() && ctx.player_level() >= 61 {
                ctx.start_quest();
                ctx.give_items(BLOOD_OF_SAINT, 4);
            }
        } else if let Some((cond, no_blood)) = altar
            && ctx.is_cond(cond)
        {
            if ctx.has_quest_items(&[BLOOD_OF_SAINT]) {
                ctx.set_cond(cond + 1, true);
                ctx.take_items(BLOOD_OF_SAINT, 1);
            } else {
                htmltext = no_blood.into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 61 {
                    "31517-03.htm"
                } else {
                    "31517-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    HIERARCH => {
                        if cond == 5 {
                            htmltext = "31517-07.htm".into();
                            ctx.add_exp_and_sp(105527, 0);
                            ctx.exit_quest(false, true);
                        } else if ctx.has_quest_items(&[BLOOD_OF_SAINT]) {
                            htmltext = "31517-05.htm".into();
                        } else {
                            htmltext = "31517-06.htm".into();
                            ctx.exit_quest(true, false);
                        }
                    }
                    SAINT_ALTAR_1 => {
                        if cond == 1 {
                            htmltext = "31508-01.htm".into();
                        } else if cond > 1 {
                            htmltext = "31508-04.htm".into();
                        }
                    }
                    SAINT_ALTAR_2 => {
                        if cond == 2 {
                            htmltext = "31509-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "31509-04.htm".into();
                        }
                    }
                    SAINT_ALTAR_3 => {
                        if cond == 3 {
                            htmltext = "31510-01.htm".into();
                        } else if cond > 3 {
                            htmltext = "31510-04.htm".into();
                        }
                    }
                    SAINT_ALTAR_4 => {
                        if cond == 4 {
                            htmltext = "31511-01.htm".into();
                        } else if cond > 4 {
                            htmltext = "31511-04.htm".into();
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
