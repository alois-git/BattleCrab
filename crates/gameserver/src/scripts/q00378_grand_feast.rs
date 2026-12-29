//! Quest 378: Magnificent Feast.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const RANSPO: i32 = 30594;
// Items
const WINE_15: i32 = 5956;
const WINE_30: i32 = 5957;
const WINE_60: i32 = 5958;
const MUSICAL_SCORE: i32 = 4421;
const SALAD_RECIPE: i32 = 1455;
const SAUCE_RECIPE: i32 = 1456;
const STEAK_RECIPE: i32 = 1457;
const RITRON_DESSERT: i32 = 5959;
const MIN_LEVEL: i32 = 20;

/// The reward for a score (wine 1/2/4 plus recipe 8/16/32): item, count,
/// adena.
fn reward_for(score: &str) -> Option<(i32, i64, i64)> {
    Some(match score {
        "9" => (847, 1, 5700),
        "10" => (846, 2, 0),
        "12" => (909, 1, 25400),
        "17" => (846, 2, 1200),
        "18" => (879, 1, 6900),
        "20" => (890, 2, 8500),
        "33" => (879, 1, 8100),
        "34" => (910, 1, 0),
        "36" => (848, 1, 2200),
        _ => return None,
    })
}

pub struct Q00378GrandFeast;

impl QuestScript for Q00378GrandFeast {
    fn id(&self) -> i32 {
        378
    }

    fn name(&self) -> &'static str {
        "Q00378_GrandFeast"
    }

    fn description(&self) -> &'static str {
        "Magnificent Feast"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00378_GrandFeast"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RANSPO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RANSPO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let wine = match event {
            "30594-4a.htm" => Some((WINE_15, 1)),
            "30594-4b.htm" => Some((WINE_30, 2)),
            "30594-4c.htm" => Some((WINE_60, 4)),
            _ => None,
        };
        let recipe = match event {
            "30594-8a.htm" => Some((SALAD_RECIPE, 8)),
            "30594-8b.htm" => Some((SAUCE_RECIPE, 16)),
            "30594-8c.htm" => Some((STEAK_RECIPE, 32)),
            _ => None,
        };
        if event == "30594-2.htm" {
            if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                ctx.start_quest();
            }
        } else if let Some((wine, score)) = wine {
            if ctx.has_quest_items(&[wine]) {
                ctx.set_cond(2, true);
                ctx.set_var("score", score.to_string());
                ctx.take_items(wine, 1);
            } else {
                htmltext = "30594-4.htm".into();
            }
        } else if event == "30594-6.htm" {
            if ctx.has_quest_items(&[MUSICAL_SCORE]) {
                ctx.set_cond(3, true);
                ctx.take_items(MUSICAL_SCORE, 1);
            } else {
                htmltext = "30594-5.htm".into();
            }
        } else if let Some((recipe, points)) = recipe {
            if ctx.has_quest_items(&[recipe]) {
                ctx.set_cond(4, true);
                let score = ctx.get_int("score");
                ctx.set_var("score", (score + points).to_string());
                ctx.take_items(recipe, 1);
            } else {
                htmltext = "30594-8.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30594-0.htm"
                } else {
                    "30594-1.htm"
                }
                .into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "30594-3.htm".into(),
                2 => {
                    htmltext = if ctx.has_quest_items(&[MUSICAL_SCORE]) {
                        "30594-5a.htm"
                    } else {
                        "30594-5.htm"
                    }
                    .into();
                }
                3 => htmltext = "30594-7.htm".into(),
                4 => {
                    let reward = ctx.get_var("score").as_deref().and_then(reward_for);
                    if let Some((item, count, adena)) = reward
                        && ctx.has_quest_items(&[RITRON_DESSERT])
                    {
                        htmltext = "30594-10.htm".into();
                        ctx.take_items(RITRON_DESSERT, 1);
                        ctx.give_items(item, count);
                        if adena > 0 {
                            ctx.give_adena(adena, true);
                        }
                        ctx.exit_quest(true, true);
                    } else {
                        htmltext = "30594-9.htm".into();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}
