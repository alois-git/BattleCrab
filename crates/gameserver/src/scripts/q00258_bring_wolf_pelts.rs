//! Bring Wolf Pelts (258) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00258_BringWolfPelts/Q00258_BringWolfPelts.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Item
const WOLF_PELT: i32 = 702;
// Rewards
const COTTON_SHIRT: i32 = 390;
const LEATHER_PANTS: i32 = 29;
const LEATHER_SHIRT: i32 = 22;
const SHORT_LEATHER_GLOVES: i32 = 1119;
const TUNIC: i32 = 426;

const LECTOR: i32 = 30001;
const MONSTERS: [i32; 2] = [20120, 20442]; // Wolf, Elder Wolf

pub struct Q00258BringWolfPelts;

impl QuestScript for Q00258BringWolfPelts {
    fn id(&self) -> i32 {
        258
    }
    fn name(&self) -> &'static str {
        "Q00258_BringWolfPelts"
    }
    fn description(&self) -> &'static str {
        "Bring Wolf Pelts"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00258_BringWolfPelts"
    }
    fn start_npcs(&self) -> &[i32] {
        &[LECTOR]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[LECTOR]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[WOLF_PELT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30001-03.htm" && ctx.is_created() && ctx.player_level() >= 3 {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 3 { "30001-01.htm" } else { "30001-02.htm" }.into();
            }
            state::STARTED => {
                if ctx.quest_items_count(WOLF_PELT) < 40 {
                    htmltext = "30001-05.htm".into();
                } else {
                    ctx.take_items(WOLF_PELT, -1);
                    // Reward is based on a random number (1D16).
                    let random_number = ctx.roll(16);
                    let reward = match random_number {
                        0 => COTTON_SHIRT,
                        1..=5 => LEATHER_PANTS,
                        6..=8 => LEATHER_SHIRT,
                        9..=12 => SHORT_LEATHER_GLOVES,
                        _ => TUNIC,
                    };
                    ctx.give_items(reward, 1);
                    htmltext = "30001-06.htm".into();
                    ctx.play_sound(if random_number == 0 {
                        QuestSound::ITEMSOUND_QUEST_JACKPOT
                    } else {
                        QuestSound::ITEMSOUND_QUEST_FINISH
                    });
                    ctx.exit_quest(true, false);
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
        ctx.give_items(WOLF_PELT, 1);
        if ctx.quest_items_count(WOLF_PELT) >= 40 {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
