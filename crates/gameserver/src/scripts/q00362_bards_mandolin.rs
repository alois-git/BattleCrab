//! Bard's Mandolin (362) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00362_BardsMandolin/Q00362_BardsMandolin.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SWAN: i32 = 30957;
const NANARIN: i32 = 30956;
const GALION: i32 = 30958;
const WOODROW: i32 = 30837;
// Items
const SWAN_FLUTE: i32 = 4316;
const SWAN_LETTER: i32 = 4317;
const THEME_OF_JOURNEY: i32 = 4410;
const MIN_LEVEL: i32 = 15;

pub struct Q00362BardsMandolin;

impl QuestScript for Q00362BardsMandolin {
    fn id(&self) -> i32 {
        362
    }

    fn name(&self) -> &'static str {
        "Q00362_BardsMandolin"
    }

    fn description(&self) -> &'static str {
        "Bard's Mandolin"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00362_BardsMandolin"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SWAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SWAN, NANARIN, GALION, WOODROW]
    }

    fn quest_items(&self) -> &[i32] {
        &[SWAN_FLUTE, SWAN_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        // CT_0 writes `a || b && c`, which checks cond 5 only for "-8" and
        // lets "30957-7.htm" pay in any state; fixed to need cond 5 for both.
        if event == "30957-3.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if (event == "30957-7.htm" || event == "30957-8.htm") && ctx.is_cond(5) {
            ctx.give_adena(10000, true);
            ctx.give_items(THEME_OF_JOURNEY, 1);
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30957-2.htm" } else { "30957-1.htm" }.into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SWAN => match cond {
                        1 | 2 => htmltext = "30957-4.htm".into(),
                        3 => {
                            htmltext = "30957-5.htm".into();
                            ctx.set_cond(4, true);
                            ctx.give_items(SWAN_LETTER, 1);
                        }
                        4 => htmltext = "30957-5a.htm".into(),
                        5 => htmltext = "30957-6.htm".into(),
                        _ => {}
                    },
                    WOODROW => match cond {
                        1 => {
                            htmltext = "30837-1.htm".into();
                            ctx.set_cond(2, true);
                        }
                        2 => htmltext = "30837-2.htm".into(),
                        3.. => htmltext = "30837-3.htm".into(),
                        _ => {}
                    },
                    GALION => {
                        if cond == 2 {
                            htmltext = "30958-1.htm".into();
                            ctx.set_cond(3, false);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.give_items(SWAN_FLUTE, 1);
                        } else if cond > 2 {
                            htmltext = "30958-2.htm".into();
                        }
                    }
                    NANARIN => {
                        if cond == 4 {
                            htmltext = "30956-1.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(SWAN_FLUTE, -1);
                            ctx.take_items(SWAN_LETTER, -1);
                        } else if cond == 5 {
                            htmltext = "30956-2.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }
}
