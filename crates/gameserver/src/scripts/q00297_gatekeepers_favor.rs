//! Quest 297: Gatekeeper's Favor.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const WIRPHY: i32 = 30540;
// Monster
const WHINSTONE_GOLEM: i32 = 20521;
// Item
const STARSTONE: i32 = 1573;
// Reward
const GATEKEEPER_TOKEN: i32 = 1659;
const MIN_LEVEL: i32 = 15;

pub struct Q00297GatekeepersFavor;

impl QuestScript for Q00297GatekeepersFavor {
    fn id(&self) -> i32 {
        297
    }

    fn name(&self) -> &'static str {
        "Q00297_GatekeepersFavor"
    }

    fn description(&self) -> &'static str {
        "Gatekeeper's Favor"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00297_GatekeepersFavor"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WIRPHY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WIRPHY]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[WHINSTONE_GOLEM]
    }

    fn quest_items(&self) -> &[i32] {
        &[STARSTONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30540-03.htm"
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
                    "30540-01.htm"
                } else {
                    "30540-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30540-04.htm".into();
                } else {
                    htmltext = "30540-05.htm".into();
                    ctx.take_items(STARSTONE, -1);
                    ctx.reward_items(GATEKEEPER_TOKEN, 2);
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
        if ctx.roll_bool() {
            ctx.give_items(STARSTONE, 1);
            if ctx.quest_items_count(STARSTONE) < 20 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
