//! Curiosity of a Dwarf (329) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00329_CuriosityOfADwarf/Q00329_CuriosityOfADwarf.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ROLENTO: i32 = 30437;
// Monsters
const GRANITE_GOLEM: i32 = 20083;
const PUNCHER: i32 = 20085;
// Items. CT_0 does not register them as quest items, so they stay when the
// quest is abandoned.
const GOLEM_HEARTSTONE: i32 = 1346;
const BROKEN_HEARTSTONE: i32 = 1365;
const MIN_LEVEL: i32 = 33;

pub struct Q00329CuriosityOfADwarf;

impl QuestScript for Q00329CuriosityOfADwarf {
    fn id(&self) -> i32 {
        329
    }

    fn name(&self) -> &'static str {
        "Q00329_CuriosityOfADwarf"
    }

    fn description(&self) -> &'static str {
        "Curiosity of a Dwarf"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00329_CuriosityOfADwarf"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROLENTO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROLENTO]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GRANITE_GOLEM, PUNCHER]
    }

    fn quest_items(&self) -> &[i32] {
        &[]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30437-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30437-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30437-01.htm" } else { "30437-02.htm" }.into();
            }
            state::STARTED => {
                let golem = ctx.quest_items_count(GOLEM_HEARTSTONE);
                let broken = ctx.quest_items_count(BROKEN_HEARTSTONE);
                if golem + broken == 0 {
                    htmltext = "30437-04.htm".into();
                } else {
                    htmltext = "30437-05.htm".into();
                    ctx.take_items(GOLEM_HEARTSTONE, -1);
                    ctx.take_items(BROKEN_HEARTSTONE, -1);
                    let bonus = if golem + broken > 10 { 1183 } else { 0 };
                    ctx.give_adena(broken * 50 + golem * 1000 + bonus, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let chance = ctx.roll(100);
        if chance < 2 {
            ctx.give_items(GOLEM_HEARTSTONE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if chance < if ctx.npc_id == GRANITE_GOLEM { 44 } else { 50 } {
            ctx.give_items(BROKEN_HEARTSTONE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
