//! Quest 358: Illegitimate Child of A Goddess.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const OLTLIN: i32 = 30862;
// Monsters
const TRIVES: i32 = 20672;
const FALIBATI: i32 = 20673;
// Items
const SCALE: i32 = 5868;
const MIN_LEVEL: i32 = 63;
/// Recipes, one at random.
const REWARD: [i32; 8] = [6329, 6331, 6333, 6335, 6337, 6339, 5364, 5366];

pub struct Q00358IllegitimateChildOfTheGoddess;

impl QuestScript for Q00358IllegitimateChildOfTheGoddess {
    fn id(&self) -> i32 {
        358
    }

    fn name(&self) -> &'static str {
        "Q00358_IllegitimateChildOfTheGoddess"
    }

    fn description(&self) -> &'static str {
        "Illegitimate Child of A Goddess"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00358_IllegitimateChildOfTheGoddess"
    }

    fn start_npcs(&self) -> &[i32] {
        &[OLTLIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[OLTLIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TRIVES, FALIBATI]
    }

    fn quest_items(&self) -> &[i32] {
        &[SCALE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30862-05.htm"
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
                    "30862-01.htm"
                } else {
                    "30862-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30862-06.htm".into();
                } else {
                    htmltext = "30862-07.htm".into();
                    ctx.take_items(SCALE, -1);
                    let reward = REWARD[ctx.roll(REWARD.len() as i32) as usize];
                    ctx.give_items(reward, 1);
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
        if ctx.roll(100) < if ctx.npc_id == TRIVES { 68 } else { 66 } {
            ctx.give_items(SCALE, 1);
            if ctx.quest_items_count(SCALE) < 108 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
