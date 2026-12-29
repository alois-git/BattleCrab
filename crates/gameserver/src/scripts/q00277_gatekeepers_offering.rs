//! Quest 277: Gatekeeper's Offering.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TAMIL: i32 = 30576;
// Monster
const GRAYSTONE_GOLEM: i32 = 20333;
// Not registered as a quest item
const STARSTONE: i32 = 1572;
// Reward
const GATEKEEPER_CHARM: i32 = 1658;
const MIN_LEVEL: i32 = 15;

pub struct Q00277GatekeepersOffering;

impl QuestScript for Q00277GatekeepersOffering {
    fn id(&self) -> i32 {
        277
    }

    fn name(&self) -> &'static str {
        "Q00277_GatekeepersOffering"
    }

    fn description(&self) -> &'static str {
        "Gatekeeper's Offering"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00277_GatekeepersOffering"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TAMIL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TAMIL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GRAYSTONE_GOLEM]
    }

    fn quest_items(&self) -> &[i32] {
        &[]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30576-03.htm"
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
                    "30576-01.htm"
                } else {
                    "30576-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30576-04.htm".into();
                } else {
                    htmltext = "30576-05.htm".into();
                    ctx.take_items(STARSTONE, -1);
                    ctx.reward_items(GATEKEEPER_CHARM, 2);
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
