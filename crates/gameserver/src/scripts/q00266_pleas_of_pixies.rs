//! Pleas of Pixies (266) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00266_PleasOfPixies/Q00266_PleasOfPixies.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MURIKA: i32 = 31852;
// Monsters
const DAMSEL_OF_DARKNESS: i32 = 20525;
const ARACHNID_TRACKER: i32 = 20530;
const RED_BEAR: i32 = 20534;
const ELDER_RED_BEAR: i32 = 20537;
// Items
const PREDATOR_FANG: i32 = 1334;
// Rewards
const GLASS_SHARD: i32 = 1336;
const EMERALD: i32 = 1337;
const BLUE_ONYX: i32 = 1338;
const ONYX: i32 = 1339;
const RECIPE_SPIRITSHOT_D: i32 = 3032;
const RECIPE_LEATHER_BOOTS: i32 = 2176;
const HEALING_POTION: i32 = 1061;
const LESSER_HEALING_POTION: i32 = 1060;
const RACE_ELF: i32 = 1;
const MIN_LEVEL: i32 = 3;

pub struct Q00266PleasOfPixies;

/// `count` fangs, then the item-get sound or cond 2 at 100.
fn give_fangs(ctx: &mut QuestCtx, count: i64) {
    ctx.give_items(PREDATOR_FANG, count);
    if ctx.quest_items_count(PREDATOR_FANG) < 100 {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    } else {
        ctx.set_cond(2, true);
    }
}

impl QuestScript for Q00266PleasOfPixies {
    fn id(&self) -> i32 {
        266
    }

    fn name(&self) -> &'static str {
        "Q00266_PleasOfPixies"
    }

    fn description(&self) -> &'static str {
        "Pleas of Pixies"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00266_PleasOfPixies"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MURIKA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MURIKA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[DAMSEL_OF_DARKNESS, ARACHNID_TRACKER, RED_BEAR, ELDER_RED_BEAR]
    }

    fn quest_items(&self) -> &[i32] {
        &[PREDATOR_FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "31852-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ELF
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
                htmltext = if ctx.player_race() != RACE_ELF {
                    "31852-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "31852-01.htm"
                } else {
                    "31852-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.quest_items_count(PREDATOR_FANG) < 100 {
                    htmltext = "31852-04.htm".into();
                } else {
                    htmltext = "31852-05.htm".into();
                    ctx.take_items(PREDATOR_FANG, -1);
                    let n = ctx.roll(100);
                    if n < 2 {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_JACKPOT);
                        ctx.reward_items(EMERALD, 1);
                        ctx.reward_items(RECIPE_SPIRITSHOT_D, 1);
                    } else if n < 20 {
                        ctx.reward_items(BLUE_ONYX, 1);
                        ctx.reward_items(RECIPE_LEATHER_BOOTS, 1);
                    } else if n < 45 {
                        ctx.reward_items(ONYX, 1);
                        ctx.reward_items(HEALING_POTION, 1);
                    } else {
                        ctx.reward_items(GLASS_SHARD, 1);
                        ctx.reward_items(LESSER_HEALING_POTION, 1);
                    }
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
        match ctx.npc_id {
            DAMSEL_OF_DARKNESS => {
                let count = ctx.roll_range(2, 3);
                give_fangs(ctx, i64::from(count));
            }
            ARACHNID_TRACKER => {
                if ctx.roll(10) < 8 {
                    give_fangs(ctx, 1);
                }
            }
            RED_BEAR => {
                if ctx.roll(10) < 6 {
                    give_fangs(ctx, 1);
                }
            }
            ELDER_RED_BEAR => give_fangs(ctx, 2),
            _ => {}
        }
    }
}
