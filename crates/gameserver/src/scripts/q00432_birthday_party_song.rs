//! Quest 432: Birthday Party Song.
//!
//! Octavia pays at condition 2, which the 50th crystal sets.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const OCTAVIA: i32 = 31043;
// Monster
const ROUGHLY_HEWN_ROCK_GOLEM: i32 = 21103;
// Items
const RED_CRYSTAL: i32 = 7541;
const ECHO_CRYSTAL_BIRTHDAY: i32 = 7061;
const MIN_LEVEL: i32 = 31;
const CRYSTALS_NEEDED: i64 = 50;

pub struct Q00432BirthdayPartySong;

impl QuestScript for Q00432BirthdayPartySong {
    fn id(&self) -> i32 {
        432
    }

    fn name(&self) -> &'static str {
        "Q00432_BirthdayPartySong"
    }

    fn description(&self) -> &'static str {
        "Birthday Party Song"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00432_BirthdayPartySong"
    }

    fn start_npcs(&self) -> &[i32] {
        &[OCTAVIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[OCTAVIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ROUGHLY_HEWN_ROCK_GOLEM]
    }

    fn quest_items(&self) -> &[i32] {
        &[RED_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31043-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31043-06.htm"
            && ctx.quest_items_count(RED_CRYSTAL) >= CRYSTALS_NEEDED
            && ctx.is_cond(2)
        {
            htmltext = "31043-05.htm".into();
            ctx.take_items(RED_CRYSTAL, -1);
            ctx.reward_items(ECHO_CRYSTAL_BIRTHDAY, 25);
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31043-00.htm"
                } else {
                    "31043-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(RED_CRYSTAL) < CRYSTALS_NEEDED {
                    "31043-03.htm"
                } else {
                    "31043-04.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 1) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(RED_CRYSTAL, 1);
            if ctx.quest_items_count(RED_CRYSTAL) < CRYSTALS_NEEDED {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
