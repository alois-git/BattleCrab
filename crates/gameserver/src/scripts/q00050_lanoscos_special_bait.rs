//! Lanosco's Special Bait (50) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00050_LanoscosSpecialBait/Q00050_LanoscosSpecialBait.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const LANOSCO: i32 = 31570;

// Monster
const SINGING_WIND: i32 = 21026;

// Item
const ESSENCE_OF_WIND: i32 = 7621;

// Reward
const WIND_FISHING_LURE: i32 = 7610;

const MIN_LEVEL: i32 = 27;

pub struct Q00050LanoscosSpecialBait;

impl QuestScript for Q00050LanoscosSpecialBait {
    fn id(&self) -> i32 {
        50
    }

    fn name(&self) -> &'static str {
        "Q00050_LanoscosSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Lanosco's Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00050_LanoscosSpecialBait"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LANOSCO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LANOSCO]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SINGING_WIND]
    }

    fn quest_items(&self) -> &[i32] {
        &[ESSENCE_OF_WIND]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31570-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31570-07.htm"
            && ctx.is_cond(2)
            && ctx.has_quest_items(&[ESSENCE_OF_WIND])
        {
            htmltext = "31570-06.htm".into();
            ctx.take_items(ESSENCE_OF_WIND, -1);
            ctx.reward_items(WIND_FISHING_LURE, 4);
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
                    "31570-02.htm"
                } else {
                    "31570-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(ESSENCE_OF_WIND) >= 100 {
                    "31570-04.htm"
                } else {
                    "31570-05.htm"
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
        if ctx.quest_items_count(ESSENCE_OF_WIND) < 100 && ctx.roll(100) < 33 {
            ctx.give_items(ESSENCE_OF_WIND, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.quest_items_count(ESSENCE_OF_WIND) >= 100 {
            ctx.set_cond(2, true);
        }
    }
}
