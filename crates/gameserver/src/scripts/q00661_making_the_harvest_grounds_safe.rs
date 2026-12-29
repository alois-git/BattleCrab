//! Quest 661: Making the Harvest Grounds Safe.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const NORMAN: i32 = 30210;
// Monsters
const GIANT_POISON_BEE: i32 = 21095;
const CLOUDY_BEAST: i32 = 21096;
const YOUNG_ARANEID: i32 = 21097;
// Items
const STING_OF_GIANT_POISON_BEE: i32 = 8283;
const CLOUDY_GEM: i32 = 8284;
const TALON_OF_YOUNG_ARANEID: i32 = 8285;
const ADENA: i32 = 57;
const MIN_LEVEL: i32 = 21;

pub struct Q00661MakingTheHarvestGroundsSafe;

impl QuestScript for Q00661MakingTheHarvestGroundsSafe {
    fn id(&self) -> i32 {
        661
    }

    fn name(&self) -> &'static str {
        "Q00661_MakingTheHarvestGroundsSafe"
    }

    fn description(&self) -> &'static str {
        "Making the Harvest Grounds Safe"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00661_MakingTheHarvestGroundsSafe"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NORMAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[NORMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GIANT_POISON_BEE, CLOUDY_BEAST, YOUNG_ARANEID]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            STING_OF_GIANT_POISON_BEE,
            CLOUDY_GEM,
            TALON_OF_YOUNG_ARANEID,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30210-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30210-04.htm" => {
                let stings = ctx.quest_items_count(STING_OF_GIANT_POISON_BEE);
                let gems = ctx.quest_items_count(CLOUDY_GEM);
                let talons = ctx.quest_items_count(TALON_OF_YOUNG_ARANEID);
                let mut sum = stings * 57 + gems * 56 + talons * 60;
                if stings + gems + talons >= 10 {
                    sum += 5773;
                }
                ctx.take_items(STING_OF_GIANT_POISON_BEE, stings);
                ctx.take_items(CLOUDY_GEM, gems);
                ctx.take_items(TALON_OF_YOUNG_ARANEID, talons);
                ctx.reward_items(ADENA, sum);
            }
            "30210-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, false);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30210-01a.htm"
                } else {
                    "30210-01.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.has_at_least_one_quest_item(&[
                    STING_OF_GIANT_POISON_BEE,
                    CLOUDY_GEM,
                    TALON_OF_YOUNG_ARANEID,
                ]) {
                    "30210-03.htm"
                } else {
                    "30210-05.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        let (item, chance) = match ctx.npc_id {
            GIANT_POISON_BEE => (STING_OF_GIANT_POISON_BEE, 508),
            CLOUDY_BEAST => (CLOUDY_GEM, 500),
            _ => (TALON_OF_YOUNG_ARANEID, 516),
        };
        if ctx.roll(1000) < chance {
            ctx.retarget(member);
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
