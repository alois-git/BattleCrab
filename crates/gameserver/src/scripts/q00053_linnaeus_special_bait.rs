//! Linnaeus' Special Bait (53) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00053_LinnaeusSpecialBait/Q00053_LinnaeusSpecialBait.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const LINNAEUS: i32 = 31577;

// Monster
const CRIMSON_DRAKE: i32 = 20670;

// Item
const CRIMSON_DRAKE_HEART: i32 = 7624;

// Reward
const FLAMING_FISHING_LURE: i32 = 7613;

const MIN_LEVEL: i32 = 60;

pub struct Q00053LinnaeusSpecialBait;

impl QuestScript for Q00053LinnaeusSpecialBait {
    fn id(&self) -> i32 {
        53
    }

    fn name(&self) -> &'static str {
        "Q00053_LinnaeusSpecialBait"
    }

    fn description(&self) -> &'static str {
        "Linnaeus' Special Bait"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00053_LinnaeusSpecialBait"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LINNAEUS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LINNAEUS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CRIMSON_DRAKE]
    }

    fn quest_items(&self) -> &[i32] {
        &[CRIMSON_DRAKE_HEART]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31577-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31577-07.htm"
            && ctx.is_cond(2)
            && ctx.has_quest_items(&[CRIMSON_DRAKE_HEART])
        {
            htmltext = "31577-06.htm".into();
            ctx.take_items(CRIMSON_DRAKE_HEART, -1);
            ctx.reward_items(FLAMING_FISHING_LURE, 4);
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
                    "31577-02.htm"
                } else {
                    "31577-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(CRIMSON_DRAKE_HEART) >= 100 {
                    "31577-04.htm"
                } else {
                    "31577-05.htm"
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
        if ctx.quest_items_count(CRIMSON_DRAKE_HEART) < 100 && ctx.roll(100) < 33 {
            ctx.give_items(CRIMSON_DRAKE_HEART, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.quest_items_count(CRIMSON_DRAKE_HEART) >= 100 {
            ctx.set_cond(2, true);
        }
    }
}
