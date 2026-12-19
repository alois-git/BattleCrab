//! Millennium Love (156) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00156_MillenniumLove/Q00156_MillenniumLove.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const LILITH: i32 = 30368;
const BAENEDES: i32 = 30369;
// Items
const LILITH_LETTER: i32 = 1022;
const THEON_DIARY: i32 = 1023;

pub struct Q00156MillenniumLove;

impl QuestScript for Q00156MillenniumLove {
    fn id(&self) -> i32 {
        156
    }
    fn name(&self) -> &'static str {
        "Q00156_MillenniumLove"
    }
    fn description(&self) -> &'static str {
        "Millennium Love"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00156_MillenniumLove"
    }
    fn start_npcs(&self) -> &[i32] {
        &[LILITH]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[LILITH, BAENEDES]
    }
    fn quest_items(&self) -> &[i32] {
        &[LILITH_LETTER, THEON_DIARY]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30368-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 15 {
                    ctx.start_quest();
                    ctx.give_items(LILITH_LETTER, 1);
                }
            }
            "30369-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[LILITH_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(LILITH_LETTER, -1);
                    ctx.give_items(THEON_DIARY, 1);
                }
            }
            "30369-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[LILITH_LETTER]) {
                    ctx.take_items(LILITH_LETTER, -1);
                    ctx.add_exp_and_sp(3000, 0);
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
                    "30368-00.htm"
                } else {
                    "30368-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                LILITH => {
                    if ctx.has_quest_items(&[LILITH_LETTER]) {
                        htmltext = "30368-05.htm".into();
                    } else if ctx.has_quest_items(&[THEON_DIARY]) {
                        htmltext = "30368-06.htm".into();
                        ctx.take_items(THEON_DIARY, -1);
                        ctx.give_items(5250, 1);
                        ctx.add_exp_and_sp(3000, 0);
                        ctx.exit_quest(false, true);
                    }
                }
                BAENEDES => {
                    if ctx.has_quest_items(&[LILITH_LETTER]) {
                        htmltext = "30369-01.htm".into();
                    } else if ctx.has_quest_items(&[THEON_DIARY]) {
                        htmltext = "30369-04.htm".into();
                    }
                }
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
