//! The Coming Darkness (16) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00016_TheComingDarkness/Q00016_TheComingDarkness.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const HIERARCH: i32 = 31517;
const EVIL_ALTAR_1: i32 = 31512;
const EVIL_ALTAR_2: i32 = 31513;
const EVIL_ALTAR_3: i32 = 31514;
const EVIL_ALTAR_4: i32 = 31515;
const EVIL_ALTAR_5: i32 = 31516;
// Item
const CRYSTAL_OF_SEAL: i32 = 7167;

pub struct Q00016TheComingDarkness;

impl QuestScript for Q00016TheComingDarkness {
    fn id(&self) -> i32 {
        16
    }

    fn name(&self) -> &'static str {
        "Q00016_TheComingDarkness"
    }

    fn description(&self) -> &'static str {
        "The Coming Darkness"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00016_TheComingDarkness"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HIERARCH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HIERARCH, EVIL_ALTAR_1, EVIL_ALTAR_2, EVIL_ALTAR_3, EVIL_ALTAR_4, EVIL_ALTAR_5]
    }

    fn quest_items(&self) -> &[i32] {
        &[CRYSTAL_OF_SEAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        // Altar n's button: "3151(1+n)-1.htm" at cond n → cond n + 1.
        let altar_step = match event {
            "31512-1.htm" => Some(1),
            "31513-1.htm" => Some(2),
            "31514-1.htm" => Some(3),
            "31515-1.htm" => Some(4),
            "31516-1.htm" => Some(5),
            _ => None,
        };
        if event == "31517-2.htm" {
            if ctx.is_created() && ctx.player_level() >= 62 {
                ctx.start_quest();
                ctx.give_items(CRYSTAL_OF_SEAL, 5);
            }
        } else if let Some(cond) = altar_step
            && ctx.is_cond(cond)
            && ctx.has_quest_items(&[CRYSTAL_OF_SEAL])
        {
            ctx.set_cond(cond + 1, true);
            ctx.take_items(CRYSTAL_OF_SEAL, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 62 {
                    "31517-0a.htm"
                } else {
                    "31517-0.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let npc_id = ctx.npc_id;
                match npc_id {
                    HIERARCH => {
                        if cond == 6 {
                            htmltext = "31517-4.htm".into();
                            ctx.add_exp_and_sp(221958, 0);
                            ctx.exit_quest(false, true);
                        } else if ctx.has_quest_items(&[CRYSTAL_OF_SEAL]) {
                            htmltext = "31517-3.htm".into();
                        } else {
                            htmltext = "31517-3a.htm".into();
                            ctx.exit_quest(true, false);
                        }
                    }
                    EVIL_ALTAR_1 | EVIL_ALTAR_2 | EVIL_ALTAR_3 | EVIL_ALTAR_4 | EVIL_ALTAR_5 => {
                        let cond_altar = npc_id - 31511;
                        if cond == cond_altar {
                            htmltext = if ctx.has_quest_items(&[CRYSTAL_OF_SEAL]) {
                                format!("{npc_id}-0.htm")
                            } else {
                                "altar_nocrystal.htm".into()
                            };
                        } else if cond > cond_altar {
                            htmltext = format!("{npc_id}-2.htm");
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
