//! Dwarven Kinship (167) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00167_DwarvenKinship/Q00167_DwarvenKinship.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const CARLON: i32 = 30350;
const NORMAN: i32 = 30210;
const HAPROCK: i32 = 30255;
// Items
const CARLON_LETTER: i32 = 1076;
const NORMAN_LETTER: i32 = 1106;

pub struct Q00167DwarvenKinship;

impl QuestScript for Q00167DwarvenKinship {
    fn id(&self) -> i32 {
        167
    }
    fn name(&self) -> &'static str {
        "Q00167_DwarvenKinship"
    }
    fn description(&self) -> &'static str {
        "Dwarven Kinship"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00167_DwarvenKinship"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CARLON]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[CARLON, HAPROCK, NORMAN]
    }
    fn quest_items(&self) -> &[i32] {
        &[CARLON_LETTER, NORMAN_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30350-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 15 {
                    ctx.start_quest();
                    ctx.give_items(CARLON_LETTER, 1);
                }
            }
            "30255-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[CARLON_LETTER]) {
                    ctx.set_cond(2, false);
                    ctx.take_items(CARLON_LETTER, -1);
                    ctx.give_items(NORMAN_LETTER, 1);
                    ctx.give_adena(2000, true);
                }
            }
            "30255-04.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[CARLON_LETTER]) {
                    ctx.take_items(CARLON_LETTER, -1);
                    ctx.give_adena(15_000, true);
                    ctx.exit_quest(false, true);
                }
            }
            "30210-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[NORMAN_LETTER]) {
                    ctx.take_items(NORMAN_LETTER, -1);
                    ctx.give_adena(20000, true);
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
                htmltext = if ctx.player_level() < 15 {
                    "30350-02.htm"
                } else {
                    "30350-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    CARLON => {
                        if cond == 1 {
                            htmltext = "30350-05.htm".into();
                        }
                    }
                    HAPROCK => {
                        if cond == 1 {
                            htmltext = "30255-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30255-05.htm".into();
                        }
                    }
                    NORMAN => {
                        if cond == 2 {
                            htmltext = "30210-01.htm".into();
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
