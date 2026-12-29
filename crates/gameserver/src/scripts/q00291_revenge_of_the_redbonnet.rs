//! Quest 291: Revenge of the Redbonnet.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MARYSE_REDBONNET: i32 = 30553;
// Monster
const BLACK_WOLF: i32 = 20317;
// Quest items
const BLACK_WOLF_PELT: i32 = 1482;
// Rewards
const SCROLL_OF_ESCAPE: i32 = 736;
const GRANDMA_PEARL: i32 = 1502;
const GRANDMA_MIRROR: i32 = 1503;
const GRANDMA_NECKLACE: i32 = 1504;
const GRANDMA_HAIRPIN: i32 = 1505;
const MIN_LEVEL: i32 = 4;

pub struct Q00291RevengeOfTheRedbonnet;

impl QuestScript for Q00291RevengeOfTheRedbonnet {
    fn id(&self) -> i32 {
        291
    }

    fn name(&self) -> &'static str {
        "Q00291_RevengeOfTheRedbonnet"
    }

    fn description(&self) -> &'static str {
        "Revenge of the Redbonnet"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00291_RevengeOfTheRedbonnet"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MARYSE_REDBONNET]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MARYSE_REDBONNET]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BLACK_WOLF]
    }

    fn quest_items(&self) -> &[i32] {
        &[BLACK_WOLF_PELT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30553-03.htm"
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
                    "30553-01.htm"
                } else {
                    "30553-02.htm"
                }
                .into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "30553-04.htm".into(),
                2 => {
                    htmltext = "30553-05.htm".into();
                    ctx.take_items(BLACK_WOLF_PELT, -1);
                    let random = ctx.roll(100);
                    if random < 3 {
                        ctx.reward_items(GRANDMA_PEARL, 1);
                    } else if random < 21 {
                        ctx.reward_items(GRANDMA_MIRROR, 1);
                    } else if random < 46 {
                        ctx.reward_items(GRANDMA_NECKLACE, 1);
                    } else {
                        ctx.reward_items(SCROLL_OF_ESCAPE, 1);
                        ctx.reward_items(GRANDMA_HAIRPIN, 1);
                    }
                    ctx.exit_quest(true, true);
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        ctx.give_items(BLACK_WOLF_PELT, 1);
        if ctx.quest_items_count(BLACK_WOLF_PELT) < 40 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
    }
}
