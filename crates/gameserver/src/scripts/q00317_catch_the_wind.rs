//! Catch the Wind (317) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00317_CatchTheWind/Q00317_CatchTheWind.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const RIZRAELL: i32 = 30361;
// Monsters
const LIREIN: i32 = 20036;
const LIREIN_ELDER: i32 = 20044;
// Item
const WIND_SHARD: i32 = 1078;
const MIN_LEVEL: i32 = 18;

pub struct Q00317CatchTheWind;

impl QuestScript for Q00317CatchTheWind {
    fn id(&self) -> i32 {
        317
    }

    fn name(&self) -> &'static str {
        "Q00317_CatchTheWind"
    }

    fn description(&self) -> &'static str {
        "Catch the Wind"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00317_CatchTheWind"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RIZRAELL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RIZRAELL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[LIREIN, LIREIN_ELDER]
    }

    fn quest_items(&self) -> &[i32] {
        &[WIND_SHARD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30361-04.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "30361-08.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30361-02.htm" } else { "30361-03.htm" }.into();
            }
            state::STARTED => {
                let count = ctx.quest_items_count(WIND_SHARD);
                if count == 0 {
                    htmltext = "30361-05.htm".into();
                } else {
                    htmltext = "30361-07.htm".into();
                    ctx.take_items(WIND_SHARD, -1);
                    let mut reward = 40 * count;
                    if !ctx.alt_villages_rep_quest_reward() && count >= 10 {
                        reward += 2988;
                    }
                    ctx.give_adena(reward, true);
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
        if ctx.roll_bool() {
            ctx.give_items(WIND_SHARD, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
