//! Quest 643: Rise and Fall of the Elroki Tribe.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SINGSING: i32 = 32106;
const KARAKAWEI: i32 = 32117;
// Item
const BONES: i32 = 8776;
const MIN_LEVEL: i32 = 75;
// Monsters
const KILL_NPCS: [i32; 8] = [22208, 22209, 22210, 22211, 22212, 22213, 22221, 22222];

pub struct Q00643RiseAndFallOfTheElrokiTribe;

impl QuestScript for Q00643RiseAndFallOfTheElrokiTribe {
    fn id(&self) -> i32 {
        643
    }

    fn name(&self) -> &'static str {
        "Q00643_RiseAndFallOfTheElrokiTribe"
    }

    fn description(&self) -> &'static str {
        "Rise and Fall of the Elroki Tribe"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00643_RiseAndFallOfTheElrokiTribe"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SINGSING]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SINGSING, KARAKAWEI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[BONES]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32106-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "32106-07.htm" => {
                let count = ctx.quest_items_count(BONES);
                ctx.take_items(BONES, count);
                ctx.give_adena(count * 1374, true);
            }
            "32106-09.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "32117-03.htm" => {
                if ctx.quest_items_count(BONES) >= 300 {
                    ctx.take_items(BONES, 300);
                    let chance = ctx.roll(120);
                    // A recipe of 8712..=8722: 8712 below 20, then one per 10.
                    let recipe = if chance < 20 {
                        8712
                    } else {
                        8712 + (chance - 10) / 10
                    };
                    ctx.reward_items(recipe, 5);
                } else {
                    htmltext = "32117-04.htm".into();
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
                    "32106-00.htm"
                } else {
                    "32106-01.htm"
                }
                .into()
            }
            state::STARTED => match ctx.npc_id {
                SINGSING => {
                    htmltext = if ctx.has_quest_items(&[BONES]) {
                        "32106-06.htm"
                    } else {
                        "32106-05.htm"
                    }
                    .into()
                }
                KARAKAWEI => htmltext = "32117-01.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_where(QuestCtx::is_started) else {
            return;
        };
        ctx.retarget(member);
        if ctx.roll(100) < 75 {
            ctx.give_items(BONES, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
