//! Bring Out the Flavor of Ingredients! (380) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00380_BringOutTheFlavorOfIngredients/Q00380_BringOutTheFlavorOfIngredients.java`.
//!
//! Fixed CT_0 exploit: the jelly recipe link `30069-12.htm` needs cond 6;
//! CT_0 checks only that the quest is started, so it could be sent at once.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ROLLANT: i32 = 30069;
// Monsters
const DIRE_WOLF: i32 = 20205;
const KADIF_WEREWOLF: i32 = 20206;
const GIANT_MIST_LEECH: i32 = 20225;
// Items
const RITRON_FRUIT: i32 = 5895;
const MOON_FACE_FLOWER: i32 = 5896;
const LEECH_FLUIDS: i32 = 5897;
const ANTIDOTE: i32 = 1831;
const RITRON_JELLY: i32 = 5960;
const JELLY_RECIPE: i32 = 5959;
const MIN_LEVEL: i32 = 24;
/// Ingredient, chance of 10, count needed.
const INGREDIENTS: [(i32, i32, i64); 3] = [(RITRON_FRUIT, 1, 4), (MOON_FACE_FLOWER, 5, 20), (LEECH_FLUIDS, 5, 10)];

const RECIPE_IS_WON: &str = "recipe_is_won";

fn give_recipe(ctx: &mut QuestCtx) {
    ctx.give_items(JELLY_RECIPE, 1);
    ctx.exit_quest(true, true);
}

pub struct Q00380BringOutTheFlavorOfIngredients;

impl QuestScript for Q00380BringOutTheFlavorOfIngredients {
    fn id(&self) -> i32 {
        380
    }

    fn name(&self) -> &'static str {
        "Q00380_BringOutTheFlavorOfIngredients"
    }

    fn description(&self) -> &'static str {
        "Bring Out the Flavor of Ingredients!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00380_BringOutTheFlavorOfIngredients"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROLLANT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROLLANT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[DIRE_WOLF, KADIF_WEREWOLF, GIANT_MIST_LEECH]
    }

    fn quest_items(&self) -> &[i32] {
        &[RITRON_FRUIT, MOON_FACE_FLOWER, LEECH_FLUIDS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30069-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30069-12.htm" && ctx.is_started() {
            if ctx.get_int(RECIPE_IS_WON) != 1 {
                return None;
            }
            give_recipe(ctx);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30069-00.htm" } else { "30069-01.htm" }.into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "30069-06.htm".into(),
                2 => {
                    if ctx.quest_items_count(ANTIDOTE) >= 2 {
                        htmltext = "30069-07.htm".into();
                        ctx.set_cond(3, true);
                        ctx.take_items(RITRON_FRUIT, -1);
                        ctx.take_items(MOON_FACE_FLOWER, -1);
                        ctx.take_items(LEECH_FLUIDS, -1);
                        ctx.take_items(ANTIDOTE, 2);
                    } else {
                        htmltext = "30069-06.htm".into();
                    }
                }
                3 => {
                    htmltext = "30069-08.htm".into();
                    ctx.set_cond(4, true);
                }
                4 => {
                    htmltext = "30069-09.htm".into();
                    ctx.set_cond(5, true);
                }
                5 => {
                    htmltext = "30069-10.htm".into();
                    ctx.set_cond(6, true);
                }
                // The page with the link to the recipe was closed.
                6 if ctx.get_int(RECIPE_IS_WON) == 1 => {
                    give_recipe(ctx);
                    htmltext = "30069-12.htm".into();
                }
                6 => {
                    ctx.give_items(RITRON_JELLY, 1);
                    if ctx.roll(100) < 56 {
                        ctx.set_var(RECIPE_IS_WON, "1");
                        htmltext = "30069-11.htm".into();
                    } else {
                        htmltext = "30069-13.htm".into();
                        ctx.exit_quest(true, true);
                    }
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
        let index = match ctx.npc_id {
            DIRE_WOLF => 0,
            KADIF_WEREWOLF => 1,
            _ => 2,
        };
        let (item, chance, needed) = INGREDIENTS[index];
        if ctx.roll(10) < chance && ctx.quest_items_count(item) < needed {
            ctx.give_items(item, 1);
            let all = INGREDIENTS.iter().all(|&(item, _, needed)| ctx.quest_items_count(item) >= needed);
            if all {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
