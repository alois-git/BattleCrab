//! Whisper of Dreams, Part 2 (375) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00375_WhisperOfDreamsPart2/Q00375_WhisperOfDreamsPart2.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MANAKIA: i32 = 30515;
// Monsters
const KARIK: i32 = 20629;
const CAVE_HOWLER: i32 = 20624;
// Items
const MYSTERIOUS_STONE: i32 = 5887;
const KARIK_HORN: i32 = 5888;
const CAVE_HOWLER_SKULL: i32 = 5889;
const MIN_LEVEL: i32 = 60;
/// Recipes, one at random.
const REWARDS: [i32; 3] = [5348, 5350, 5352];

pub struct Q00375WhisperOfDreamsPart2;

impl QuestScript for Q00375WhisperOfDreamsPart2 {
    fn id(&self) -> i32 {
        375
    }

    fn name(&self) -> &'static str {
        "Q00375_WhisperOfDreamsPart2"
    }

    fn description(&self) -> &'static str {
        "Whisper of Dreams, Part 2"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00375_WhisperOfDreamsPart2"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MANAKIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MANAKIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[KARIK, CAVE_HOWLER]
    }

    fn quest_items(&self) -> &[i32] {
        &[KARIK_HORN, CAVE_HOWLER_SKULL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30515-03.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
            && ctx.has_quest_items(&[MYSTERIOUS_STONE])
        {
            ctx.start_quest();
        } else if event == "30515-07.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if !ctx.has_quest_items(&[MYSTERIOUS_STONE]) || ctx.player_level() < MIN_LEVEL {
                    "30515-01.htm"
                } else {
                    "30515-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.quest_items_count(KARIK_HORN) >= 100 && ctx.quest_items_count(CAVE_HOWLER_SKULL) >= 100 {
                    htmltext = "30515-05.htm".into();
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(KARIK_HORN, -1);
                    ctx.take_items(CAVE_HOWLER_SKULL, -1);
                    let reward = REWARDS[ctx.roll(REWARDS.len() as i32) as usize];
                    ctx.reward_items(reward, 1);
                } else {
                    htmltext = "30515-04.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_with_state(state::STARTED) else {
            return;
        };
        let (item, dropped) = if ctx.npc_id == KARIK {
            (KARIK_HORN, ctx.roll_bool())
        } else {
            (CAVE_HOWLER_SKULL, ctx.roll(10) < 9)
        };
        ctx.retarget(member);
        if dropped && ctx.quest_items_count(item) < 100 {
            ctx.give_items(item, 1);
            ctx.play_sound(if ctx.quest_items_count(item) >= 100 {
                QuestSound::ITEMSOUND_QUEST_MIDDLE
            } else {
                QuestSound::ITEMSOUND_QUEST_ITEMGET
            });
        }
    }
}
