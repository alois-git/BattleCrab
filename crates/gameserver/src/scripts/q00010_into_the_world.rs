//! Into the World (10) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00010_IntoTheWorld/Q00010_IntoTheWorld.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// Items
const VERY_EXPENSIVE_NECKLACE: i32 = 7574;
// Rewards
const SOE_GIRAN: i32 = 7559;
const MARK_OF_TRAVELER: i32 = 7570;
// NPCs
const REED: i32 = 30520;
const BALANKI: i32 = 30533;
const GERALD: i32 = 30650;
const DWARF: i32 = 4; // Race.DWARF

pub struct Q00010IntoTheWorld;

impl QuestScript for Q00010IntoTheWorld {
    fn id(&self) -> i32 {
        10
    }

    fn name(&self) -> &'static str {
        "Q00010_IntoTheWorld"
    }

    fn description(&self) -> &'static str {
        "Into the World"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00010_IntoTheWorld"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BALANKI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BALANKI, REED, GERALD]
    }

    fn quest_items(&self) -> &[i32] {
        &[VERY_EXPENSIVE_NECKLACE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30533-02.htm" => {
                if ctx.is_created() && ctx.player_race() == DWARF && ctx.player_level() >= 3 {
                    ctx.start_quest();
                }
            }
            "30520-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(VERY_EXPENSIVE_NECKLACE, 1);
                }
            }
            "30650-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[VERY_EXPENSIVE_NECKLACE]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(VERY_EXPENSIVE_NECKLACE, -1);
                }
            }
            "30520-04.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "30533-05.htm" => {
                if ctx.is_cond(4) {
                    ctx.give_items(SOE_GIRAN, 1);
                    ctx.reward_items(MARK_OF_TRAVELER, 1);
                    ctx.exit_quest(false, true);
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
                htmltext = if ctx.player_level() >= 3 && ctx.player_race() == DWARF {
                    "30533-01.htm"
                } else {
                    "30533-01a.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BALANKI => {
                        if cond < 4 {
                            htmltext = "30533-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30533-04.htm".into();
                        }
                    }
                    REED => {
                        if cond == 1 {
                            htmltext = "30520-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30520-02a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30520-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30520-04a.htm".into();
                        }
                    }
                    GERALD => {
                        if cond == 2 {
                            htmltext = "30650-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "30650-04.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
