//! Quest 271: Proof of Valor.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const RUKAIN: i32 = 30577;
// Monster
const KASHA_WOLF: i32 = 20475;
// Item
const KASHA_WOLF_FANG: i32 = 1473;
// Rewards
const NECKLACE_OF_VALOR: i32 = 1507;
const NECKLACE_OF_COURAGE: i32 = 1506;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 4;

pub struct Q00271ProofOfValor;

impl QuestScript for Q00271ProofOfValor {
    fn id(&self) -> i32 {
        271
    }

    fn name(&self) -> &'static str {
        "Q00271_ProofOfValor"
    }

    fn description(&self) -> &'static str {
        "Proof of Valor"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00271_ProofOfValor"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RUKAIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RUKAIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[KASHA_WOLF]
    }

    fn quest_items(&self) -> &[i32] {
        &[KASHA_WOLF_FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if ctx.has_qs() && event == "30577-03.htm" {
            ctx.start_quest();
            if ctx.has_at_least_one_quest_item(&[NECKLACE_OF_COURAGE, NECKLACE_OF_VALOR]) {
                htmltext = "30577-07.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let has_necklace =
            ctx.has_at_least_one_quest_item(&[NECKLACE_OF_COURAGE, NECKLACE_OF_VALOR]);
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30577-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30577-01.htm"
                } else if has_necklace {
                    "30577-06.htm"
                } else {
                    "30577-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = if has_necklace {
                        "30577-07.htm"
                    } else {
                        "30577-04.htm"
                    }
                    .into();
                } else {
                    htmltext = "30577-05.htm".into();
                    ctx.take_items(KASHA_WOLF_FANG, -1);
                    let necklace = if ctx.roll(100) < 10 {
                        NECKLACE_OF_VALOR
                    } else {
                        NECKLACE_OF_COURAGE
                    };
                    ctx.give_items(necklace, 1);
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
        let count = if ctx.roll(4) == 0 { 2 } else { 1 };
        ctx.give_items(KASHA_WOLF_FANG, count);
        if ctx.quest_items_count(KASHA_WOLF_FANG) < 50 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
    }
}
