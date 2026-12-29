//! Quest 303: Collect Arrowheads.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MINIA: i32 = 30029;
// Monster
const TUNATH_ORC_MARKSMAN: i32 = 20361;
// Item
const ORCISH_ARROWHEAD: i32 = 963;
const MIN_LEVEL: i32 = 10;

pub struct Q00303CollectArrowheads;

impl QuestScript for Q00303CollectArrowheads {
    fn id(&self) -> i32 {
        303
    }

    fn name(&self) -> &'static str {
        "Q00303_CollectArrowheads"
    }

    fn description(&self) -> &'static str {
        "Collect Arrowheads"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00303_CollectArrowheads"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MINIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MINIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TUNATH_ORC_MARKSMAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[ORCISH_ARROWHEAD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30029-03.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30029-01.htm"
                } else {
                    "30029-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30029-04.htm".into();
                } else {
                    htmltext = "30029-05.htm".into();
                    ctx.take_items(ORCISH_ARROWHEAD, -1);
                    ctx.give_adena(1000, true);
                    ctx.add_exp_and_sp(2000, 0);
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
        if ctx.roll(10) < 4 {
            ctx.give_items(ORCISH_ARROWHEAD, 1);
            if ctx.quest_items_count(ORCISH_ARROWHEAD) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
