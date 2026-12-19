//! O'Fulle's Special Bait (51) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00051_OFullesSpecialBait/Q00051_OFullesSpecialBait.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const OFULLE: i32 = 31572;

// Monster
const FETTERED_SOUL: i32 = 20552;

// Item
const LOST_BAIT: i32 = 7622;

// Reward
const ICY_AIR_LURE: i32 = 7611;

const MIN_LEVEL: i32 = 36;

pub struct Q00051OFullesSpecialBait;

impl QuestScript for Q00051OFullesSpecialBait {
    fn id(&self) -> i32 {
        51
    }

    fn name(&self) -> &'static str {
        "Q00051_OFullesSpecialBait"
    }

    fn description(&self) -> &'static str {
        "O'Fulle's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00051_OFullesSpecialBait"
    }

    fn start_npcs(&self) -> &[i32] {
        &[OFULLE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[OFULLE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[FETTERED_SOUL]
    }

    fn quest_items(&self) -> &[i32] {
        &[LOST_BAIT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31572-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31572-07.htm" && ctx.is_cond(2) && ctx.has_quest_items(&[LOST_BAIT]) {
            htmltext = "31572-06.htm".into();
            ctx.take_items(LOST_BAIT, -1);
            ctx.reward_items(ICY_AIR_LURE, 4);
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
                    "31572-02.htm"
                } else {
                    "31572-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(LOST_BAIT) >= 100 {
                    "31572-04.htm"
                } else {
                    "31572-05.htm"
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
        if ctx.quest_items_count(LOST_BAIT) < 100 && ctx.roll(100) < 33 {
            ctx.give_items(LOST_BAIT, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.quest_items_count(LOST_BAIT) >= 100 {
            ctx.set_cond(2, true);
        }
    }
}
