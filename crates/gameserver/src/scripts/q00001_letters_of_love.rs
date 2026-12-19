//! Letters of Love (1) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00001_LettersOfLove/Q00001_LettersOfLove.java`.
//!
//! Reference port for the plain talk chain (see
//! `docs/pure-interlude/quest_port_brief.md`): Darin → Roxxy → Darin → Baulro
//! → Darin, one-time.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const DARIN: i32 = 30048;
const ROXXY: i32 = 30006;
const BAULRO: i32 = 30033;

// Items
const DARIN_LETTER: i32 = 687;
const ROXXY_KERCHIEF: i32 = 688;
const DARIN_RECEIPT: i32 = 1079;
const BAULRO_POTION: i32 = 1080;

// Reward
const NECKLACE: i32 = 906;

pub struct Q00001LettersOfLove;

impl QuestScript for Q00001LettersOfLove {
    fn id(&self) -> i32 {
        1
    }

    fn name(&self) -> &'static str {
        "Q00001_LettersOfLove"
    }

    fn description(&self) -> &'static str {
        "Letters of Love"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00001_LettersOfLove"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DARIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DARIN, ROXXY, BAULRO]
    }

    fn quest_items(&self) -> &[i32] {
        &[DARIN_LETTER, ROXXY_KERCHIEF, DARIN_RECEIPT, BAULRO_POTION]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30048-06.htm" && ctx.is_created() && ctx.player_level() >= 2 {
            ctx.start_quest();
            ctx.give_items(DARIN_LETTER, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 2 {
                    "30048-01.htm"
                } else {
                    "30048-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    DARIN => {
                        if cond == 1 {
                            htmltext = "30048-07.htm".into();
                        } else if cond == 2 {
                            htmltext = "30048-08.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(ROXXY_KERCHIEF, -1);
                            ctx.give_items(DARIN_RECEIPT, 1);
                        } else if cond == 3 {
                            htmltext = "30048-09.htm".into();
                        } else if cond == 4 {
                            htmltext = "30048-10.htm".into();
                            ctx.take_items(BAULRO_POTION, -1);
                            ctx.give_items(NECKLACE, 1);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ROXXY => {
                        if cond == 1 {
                            htmltext = "30006-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(DARIN_LETTER, -1);
                            ctx.give_items(ROXXY_KERCHIEF, 1);
                        } else if cond == 2 {
                            htmltext = "30006-02.htm".into();
                        } else if cond > 2 {
                            htmltext = "30006-03.htm".into();
                        }
                    }
                    BAULRO => {
                        if cond == 3 {
                            htmltext = "30033-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(DARIN_RECEIPT, -1);
                            ctx.give_items(BAULRO_POTION, 1);
                        } else if cond == 4 {
                            htmltext = "30033-02.htm".into();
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
}
