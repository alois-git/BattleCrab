//! Fruit of the Mothertree (161) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00161_FruitOfTheMotherTree/Q00161_FruitOfTheMotherTree.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ANDELLIA: i32 = 30362;
const THALIA: i32 = 30371;
// Items
const ANDELLIA_LETTER: i32 = 1036;
const MOTHERTREE_FRUIT: i32 = 1037;
/// `Race.ELF`.
const ELF: i32 = 1;

pub struct Q00161FruitOfTheMotherTree;

impl QuestScript for Q00161FruitOfTheMotherTree {
    fn id(&self) -> i32 {
        161
    }
    fn name(&self) -> &'static str {
        "Q00161_FruitOfTheMotherTree"
    }
    fn description(&self) -> &'static str {
        "Fruit of the Mothertree"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00161_FruitOfTheMotherTree"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ANDELLIA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ANDELLIA, THALIA]
    }
    fn quest_items(&self) -> &[i32] {
        &[ANDELLIA_LETTER, MOTHERTREE_FRUIT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30362-04.htm"
            && ctx.is_created()
            && ctx.player_race() == ELF
            && ctx.player_level() >= 3
        {
            ctx.start_quest();
            ctx.give_items(ANDELLIA_LETTER, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ELF {
                    "30362-00.htm"
                } else if ctx.player_level() < 3 {
                    "30362-02.htm"
                } else {
                    "30362-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ANDELLIA => {
                        if cond == 1 {
                            htmltext = "30362-05.htm".into();
                        } else if cond == 2 {
                            htmltext = "30362-06.htm".into();
                            ctx.take_items(MOTHERTREE_FRUIT, -1);
                            ctx.give_adena(1000, true);
                            ctx.add_exp_and_sp(1000, 0);
                            ctx.exit_quest(false, true);
                        }
                    }
                    THALIA => {
                        if cond == 1 {
                            htmltext = "30371-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(ANDELLIA_LETTER, -1);
                            ctx.give_items(MOTHERTREE_FRUIT, 1);
                        } else if cond == 2 {
                            htmltext = "30371-02.htm".into();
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
