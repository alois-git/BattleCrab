//! Keen Claws (264) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00264_KeenClaws/Q00264_KeenClaws.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const PAYNE: i32 = 30136;
// Monsters
const GOBLIN: i32 = 20003;
const WOLF: i32 = 20456;
// Item
const WOLF_CLAW: i32 = 1367;
// Rewards
const LEATHER_SANDALS: i32 = 36;
const WOODEN_HELMET: i32 = 43;
const STOCKINGS: i32 = 462;
const HEALING_POTION: i32 = 1061;
const SHORT_GLOVES: i32 = 48;
const CLOTH_SHOES: i32 = 35;
const MIN_LEVEL: i32 = 3;

pub struct Q00264KeenClaws;

impl QuestScript for Q00264KeenClaws {
    fn id(&self) -> i32 {
        264
    }

    fn name(&self) -> &'static str {
        "Q00264_KeenClaws"
    }

    fn description(&self) -> &'static str {
        "Keen Claws"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00264_KeenClaws"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PAYNE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PAYNE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GOBLIN, WOLF]
    }

    fn quest_items(&self) -> &[i32] {
        &[WOLF_CLAW]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30136-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30136-01.htm" } else { "30136-02.htm" }.into();
            }
            state::STARTED => {
                if ctx.quest_items_count(WOLF_CLAW) < 50 {
                    htmltext = "30136-04.htm".into();
                } else {
                    htmltext = "30136-05.htm".into();
                    ctx.take_items(WOLF_CLAW, -1);
                    let n = ctx.roll(17);
                    if n == 0 {
                        ctx.give_items(WOODEN_HELMET, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_JACKPOT);
                    } else if n < 2 {
                        ctx.give_adena(1000, true);
                    } else if n < 5 {
                        ctx.give_items(LEATHER_SANDALS, 1);
                    } else if n < 8 {
                        ctx.give_items(STOCKINGS, 1);
                        ctx.give_adena(50, true);
                    } else if n < 11 {
                        ctx.give_items(HEALING_POTION, 1);
                    } else if n < 14 {
                        ctx.give_items(SHORT_GLOVES, 1);
                    } else {
                        ctx.give_items(CLOTH_SHOES, 1);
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
        let per_roll = if ctx.roll_bool() { 1 } else { 2 };
        let count = per_roll * if ctx.npc_id == GOBLIN { 2 } else { 1 };
        ctx.give_items(WOLF_CLAW, count);
        if ctx.quest_items_count(WOLF_CLAW) >= 50 {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
