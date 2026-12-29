//! Quest 347: Go Get the Calculator.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const BRUNON: i32 = 30526;
const SILVERA: i32 = 30527;
const SPIRON: i32 = 30532;
const BALANKI: i32 = 30533;
// Monster
const GEMSTONE_BEAST: i32 = 20540;
// Items
const GEMSTONE_BEAST_CRYSTAL: i32 = 4286;
const CALCULATOR_QUEST: i32 = 4285;
const CALCULATOR_REAL: i32 = 4393;
const ADENA: i32 = 57;
const MIN_LEVEL: i32 = 12;

pub struct Q00347GoGetTheCalculator;

impl QuestScript for Q00347GoGetTheCalculator {
    fn id(&self) -> i32 {
        347
    }

    fn name(&self) -> &'static str {
        "Q00347_GoGetTheCalculator"
    }

    fn description(&self) -> &'static str {
        "Go Get the Calculator"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00347_GoGetTheCalculator"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BRUNON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BRUNON, SILVERA, SPIRON, BALANKI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GEMSTONE_BEAST]
    }

    fn quest_items(&self) -> &[i32] {
        &[GEMSTONE_BEAST_CRYSTAL, CALCULATOR_QUEST]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30526-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30533-03.htm" => {
                if ctx.quest_items_count(ADENA) >= 100 {
                    htmltext = "30533-02.htm".into();
                    ctx.take_items(ADENA, 100);
                    ctx.set_cond(if ctx.is_cond(3) { 4 } else { 2 }, true);
                }
            }
            "30532-02.htm" => {
                ctx.set_cond(if ctx.is_cond(2) { 4 } else { 3 }, true);
            }
            // Silvera hands over the calculator at condition 6. The original script checks
            // condition 4, which would make the quest impossible to finish.
            "30526-08.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[CALCULATOR_QUEST]) {
                    ctx.take_items(CALCULATOR_QUEST, -1);
                    ctx.give_items(CALCULATOR_REAL, 1);
                    ctx.exit_quest(true, true);
                }
            }
            "30526-09.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[CALCULATOR_QUEST]) {
                    ctx.take_items(CALCULATOR_QUEST, -1);
                    ctx.give_adena(1000, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30526-00.htm"
                } else {
                    "30526-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BRUNON => {
                        htmltext = if ctx.has_quest_items(&[CALCULATOR_QUEST]) {
                            "30526-07.htm"
                        } else {
                            "30526-06.htm"
                        }
                        .into();
                    }
                    SPIRON => {
                        htmltext = if cond < 4 {
                            "30532-01.htm"
                        } else {
                            "30532-05.htm"
                        }
                        .into()
                    }
                    BALANKI => {
                        htmltext = if cond < 4 {
                            "30533-01.htm"
                        } else {
                            "30533-04.htm"
                        }
                        .into()
                    }
                    SILVERA => match cond {
                        ..4 => htmltext = "30527-00.htm".into(),
                        4 => {
                            htmltext = "30527-01.htm".into();
                            ctx.set_cond(5, true);
                        }
                        5 => {
                            if ctx.quest_items_count(GEMSTONE_BEAST_CRYSTAL) < 10 {
                                htmltext = "30527-02.htm".into();
                            } else {
                                htmltext = "30527-03.htm".into();
                                ctx.set_cond(6, true);
                                ctx.take_items(GEMSTONE_BEAST_CRYSTAL, -1);
                                ctx.give_items(CALCULATOR_QUEST, 1);
                            }
                        }
                        6 => htmltext = "30527-04.htm".into(),
                        _ => {}
                    },
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(5) {
            return;
        }
        if ctx.roll_bool() && ctx.quest_items_count(GEMSTONE_BEAST_CRYSTAL) < 10 {
            ctx.give_items(GEMSTONE_BEAST_CRYSTAL, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
