//! Gather Ingredients for Pie (299) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00299_GatherIngredientsForPie/Q00299_GatherIngredientsForPie.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const LARA: i32 = 30063;
const BRIGHT: i32 = 30466;
const EMILY: i32 = 30620;
// Monsters
const WASP_WORKER: i32 = 20934;
const WASP_LEADER: i32 = 20935;
// Items
const FRUIT_BASKET: i32 = 7136;
const AVELLAN_SPICE: i32 = 7137;
const HONEY_POUCH: i32 = 7138;
// Reward resources
/// Varnish, coal, iron ore and charcoal.
const MATERIALS: [i32; 4] = [1865, 1870, 1869, 1871];
const MIN_LEVEL: i32 = 34;

pub struct Q00299GatherIngredientsForPie;

impl QuestScript for Q00299GatherIngredientsForPie {
    fn id(&self) -> i32 {
        299
    }

    fn name(&self) -> &'static str {
        "Q00299_GatherIngredientsForPie"
    }

    fn description(&self) -> &'static str {
        "Gather Ingredients for Pie"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00299_GatherIngredientsForPie"
    }

    fn start_npcs(&self) -> &[i32] {
        &[EMILY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[EMILY, LARA, BRIGHT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[WASP_WORKER, WASP_LEADER]
    }

    fn quest_items(&self) -> &[i32] {
        &[FRUIT_BASKET, AVELLAN_SPICE, HONEY_POUCH]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30620-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30620-3.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                    ctx.take_items(HONEY_POUCH, -1);
                }
            }
            "30063-1.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    ctx.give_items(AVELLAN_SPICE, 1);
                }
            }
            "30620-5.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[AVELLAN_SPICE]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(AVELLAN_SPICE, -1);
                }
            }
            "30466-1.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.give_items(FRUIT_BASKET, 1);
                }
            }
            "30620-7a.htm" => {
                if ctx.has_quest_items(&[FRUIT_BASKET]) {
                    htmltext = "30620-7.htm".into();
                    ctx.take_items(FRUIT_BASKET, -1);
                    match ctx.roll(100) {
                        ..40 => ctx.give_adena(25000, true),
                        roll => ctx.give_items(MATERIALS[(roll as usize - 40) / 15], 50),
                    }
                    ctx.exit_quest(true, true);
                } else {
                    ctx.set_cond(5, false);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30620-0a.htm" } else { "30620-0.htm" }.into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let page = match ctx.npc_id {
                    EMILY => match cond {
                        1 => Some("30620-1a.htm"),
                        2 if ctx.quest_items_count(HONEY_POUCH) >= 100 => Some("30620-2.htm"),
                        2 => {
                            ctx.exit_quest(true, false);
                            Some("30620-2a.htm")
                        }
                        3 => Some("30620-3a.htm"),
                        4 if ctx.has_quest_items(&[AVELLAN_SPICE]) => Some("30620-4.htm"),
                        4 => {
                            ctx.exit_quest(true, false);
                            Some("30620-4a.htm")
                        }
                        5 => Some("30620-5a.htm"),
                        6 => Some("30620-6.htm"),
                        _ => None,
                    },
                    LARA => match cond {
                        3 => Some("30063-0.htm"),
                        4.. => Some("30063-1a.htm"),
                        _ => None,
                    },
                    BRIGHT => match cond {
                        5 => Some("30466-0.htm"),
                        6.. => Some("30466-1a.htm"),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page.into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_nearby_party_member(Some(1)) else {
            return;
        };
        let chance = if ctx.npc_id == WASP_WORKER { 571 } else { 625 };
        if ctx.roll(1000) < chance {
            ctx.retarget(member);
            ctx.give_items(HONEY_POUCH, 1);
            if ctx.quest_items_count(HONEY_POUCH) < 100 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
