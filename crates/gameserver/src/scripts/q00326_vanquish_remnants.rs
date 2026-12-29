//! Quest 326: Vanquish Remnants.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const LEOPOLD: i32 = 30435;
// Items
const RED_CROSS_BADGE: i32 = 1359;
const BLUE_CROSS_BADGE: i32 = 1360;
const BLACK_CROSS_BADGE: i32 = 1361;
// Reward
const BLACK_LION_MARK: i32 = 1369;
const MIN_LEVEL: i32 = 21;

pub struct Q00326VanquishRemnants;

impl QuestScript for Q00326VanquishRemnants {
    fn id(&self) -> i32 {
        326
    }

    fn name(&self) -> &'static str {
        "Q00326_VanquishRemnants"
    }

    fn description(&self) -> &'static str {
        "Vanquish Remnants"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00326_VanquishRemnants"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LEOPOLD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LEOPOLD]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20053, 20437, 20058, 20436, 20061, 20439, 20063, 20066, 20438,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[RED_CROSS_BADGE, BLUE_CROSS_BADGE, BLACK_CROSS_BADGE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30435-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30435-07.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30435-01.htm"
                } else {
                    "30435-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let red_badges = ctx.quest_items_count(RED_CROSS_BADGE);
                let blue_badges = ctx.quest_items_count(BLUE_CROSS_BADGE);
                let black_badges = ctx.quest_items_count(BLACK_CROSS_BADGE);
                let badges_sum = red_badges + blue_badges + black_badges;
                if badges_sum > 0 {
                    ctx.take_items(RED_CROSS_BADGE, -1);
                    ctx.take_items(BLUE_CROSS_BADGE, -1);
                    ctx.take_items(BLACK_CROSS_BADGE, -1);
                    let bonus = if badges_sum >= 10 { 4320 } else { 0 };
                    ctx.give_adena(
                        red_badges * 46 + blue_badges * 52 + black_badges * 58 + bonus,
                        true,
                    );
                    if badges_sum >= 100 {
                        if !ctx.has_quest_items(&[BLACK_LION_MARK]) {
                            htmltext = "30435-06.htm".into();
                            ctx.give_items(BLACK_LION_MARK, 1);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        } else {
                            htmltext = "30435-09.htm".into();
                        }
                    } else {
                        htmltext = "30435-05.htm".into();
                    }
                } else {
                    htmltext = "30435-04.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let (badge, chance) = match ctx.npc_id {
            20053 | 20058 => (RED_CROSS_BADGE, 50),
            20437 => (RED_CROSS_BADGE, 47),
            20063 | 20439 => (BLUE_CROSS_BADGE, 50),
            20061 => (BLUE_CROSS_BADGE, 46),
            20436 => (BLUE_CROSS_BADGE, 44),
            20438 => (BLACK_CROSS_BADGE, 50),
            20066 => (BLACK_CROSS_BADGE, 48),
            _ => return,
        };
        if ctx.roll(100) < chance {
            ctx.give_items(badge, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
