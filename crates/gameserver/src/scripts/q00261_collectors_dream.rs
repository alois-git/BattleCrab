//! Collector's Dream (261) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00261_CollectorsDream/Q00261_CollectorsDream.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Items
const GIANT_SPIDER_LEG: i32 = 1087;

const ALSHUPES: i32 = 30222;
const MONSTERS: [i32; 3] = [20308, 20460, 20466];

pub struct Q00261CollectorsDream;

impl QuestScript for Q00261CollectorsDream {
    fn id(&self) -> i32 {
        261
    }
    fn name(&self) -> &'static str {
        "Q00261_CollectorsDream"
    }
    fn description(&self) -> &'static str {
        "Collector's Dream"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00261_CollectorsDream"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ALSHUPES]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ALSHUPES]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[GIANT_SPIDER_LEG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30222-03.htm" && ctx.is_created() && ctx.player_level() >= 15 {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 15 { "30222-01.htm" } else { "30222-02.htm" }.into();
            }
            state::STARTED => {
                if ctx.is_cond(2) {
                    htmltext = "30222-05.htm".into();
                    ctx.take_items(GIANT_SPIDER_LEG, -1);
                    ctx.give_adena(1000, true);
                    ctx.add_exp_and_sp(2000, 0);
                    ctx.exit_quest(true, true);
                } else {
                    htmltext = "30222-04.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        ctx.give_items(GIANT_SPIDER_LEG, 1);
        if ctx.quest_items_count(GIANT_SPIDER_LEG) >= 8 {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
