//! Willie's Special Bait (52) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00052_WilliesSpecialBait/Q00052_WilliesSpecialBait.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const WILLIE: i32 = 31574;

// Monster
const TARLK_BASILISK: i32 = 20573;

// Item
const TARLK_EYE: i32 = 7623;

// Reward
const EARTH_FISHING_LURE: i32 = 7612;

const MIN_LEVEL: i32 = 48;

pub struct Q00052WilliesSpecialBait;

impl QuestScript for Q00052WilliesSpecialBait {
    fn id(&self) -> i32 {
        52
    }

    fn name(&self) -> &'static str {
        "Q00052_WilliesSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Willie's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00052_WilliesSpecialBait"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WILLIE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WILLIE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TARLK_BASILISK]
    }

    fn quest_items(&self) -> &[i32] {
        &[TARLK_EYE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31574-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31574-07.htm" && ctx.is_cond(2) && ctx.has_quest_items(&[TARLK_EYE]) {
            htmltext = "31574-06.htm".into();
            ctx.take_items(TARLK_EYE, -1);
            ctx.reward_items(EARTH_FISHING_LURE, 4);
            ctx.exit_quest(false, true);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31574-02.htm"
                } else {
                    "31574-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(TARLK_EYE) >= 100 {
                    "31574-04.htm"
                } else {
                    "31574-05.htm"
                }
                .into();
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // getRandomPartyMember(player, 1)
        let Some(party_member) = ctx.random_party_member_cond(1) else {
            return;
        };
        ctx.retarget(party_member);
        if ctx.quest_items_count(TARLK_EYE) < 100 && ctx.roll(100) < 33 {
            ctx.give_items(TARLK_EYE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.quest_items_count(TARLK_EYE) >= 100 {
            ctx.set_cond(2, true);
        }
    }
}
