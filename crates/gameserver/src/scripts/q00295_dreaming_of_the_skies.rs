//! Quest 295: Dreaming of the Skies.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ARIN: i32 = 30536;
// Monster
const MAGICAL_WEAVER: i32 = 20153;
// Item
const FLOATING_STONE: i32 = 1492;
// Reward
const RING_OF_FIREFLY: i32 = 1509;
const MIN_LEVEL: i32 = 11;

pub struct Q00295DreamingOfTheSkies;

impl QuestScript for Q00295DreamingOfTheSkies {
    fn id(&self) -> i32 {
        295
    }

    fn name(&self) -> &'static str {
        "Q00295_DreamingOfTheSkies"
    }

    fn description(&self) -> &'static str {
        "Dreaming of the Skies"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00295_DreamingOfTheSkies"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ARIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ARIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MAGICAL_WEAVER]
    }

    fn quest_items(&self) -> &[i32] {
        &[FLOATING_STONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30536-03.htm"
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
                    "30536-01.htm"
                } else {
                    "30536-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30536-04.htm".into();
                } else {
                    ctx.take_items(FLOATING_STONE, -1);
                    if !ctx.has_quest_items(&[RING_OF_FIREFLY]) {
                        htmltext = "30536-05.htm".into();
                        ctx.give_items(RING_OF_FIREFLY, 1);
                    } else {
                        htmltext = "30536-06.htm".into();
                        ctx.give_adena(2400, true);
                    }
                    ctx.add_exp_and_sp(0, 500);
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
        let count = if ctx.roll(100) > 25 { 1 } else { 2 };
        ctx.give_items(FLOATING_STONE, count);
        if ctx.quest_items_count(FLOATING_STONE) < 50 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
    }
}
