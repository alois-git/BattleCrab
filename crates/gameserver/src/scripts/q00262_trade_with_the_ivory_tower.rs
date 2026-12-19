//! Trade with the Ivory Tower (262) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00262_TradeWithTheIvoryTower/Q00262_TradeWithTheIvoryTower.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Item
const FUNGUS_SAC: i32 = 707;

const VOLLODOS: i32 = 30137;
const MONSTERS: [i32; 2] = [20400, 20007];

pub struct Q00262TradeWithTheIvoryTower;

impl QuestScript for Q00262TradeWithTheIvoryTower {
    fn id(&self) -> i32 {
        262
    }
    fn name(&self) -> &'static str {
        "Q00262_TradeWithTheIvoryTower"
    }
    fn description(&self) -> &'static str {
        "Trade with the Ivory Tower"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00262_TradeWithTheIvoryTower"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VOLLODOS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VOLLODOS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[FUNGUS_SAC]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30137-03.htm" && ctx.is_created() && ctx.player_level() >= 8 {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 8 { "30137-01.htm" } else { "30137-02.htm" }.into();
            }
            state::STARTED => {
                if ctx.quest_items_count(FUNGUS_SAC) < 10 {
                    htmltext = "30137-04.htm".into();
                } else {
                    htmltext = "30137-05.htm".into();
                    ctx.take_items(FUNGUS_SAC, -1);
                    ctx.give_adena(3000, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let chance = if ctx.npc_id == 20400 { 4 } else { 3 };
        if ctx.roll(10) < chance {
            ctx.give_items(FUNGUS_SAC, 1);
            if ctx.quest_items_count(FUNGUS_SAC) >= 10 {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
