//! Wrath of Verdure (267) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00267_WrathOfVerdure/Q00267_WrathOfVerdure.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const BREMEC: i32 = 31853;
// Monster
const GOBLIN: i32 = 20325;
// Items
const GOBLIN_CLUB: i32 = 1335;
// Reward
const SILVERY_LEAF: i32 = 1340;
const RACE_ELF: i32 = 1;
const MIN_LEVEL: i32 = 4;

pub struct Q00267WrathOfVerdure;

impl QuestScript for Q00267WrathOfVerdure {
    fn id(&self) -> i32 {
        267
    }

    fn name(&self) -> &'static str {
        "Q00267_WrathOfVerdure"
    }

    fn description(&self) -> &'static str {
        "Wrath of Verdure"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00267_WrathOfVerdure"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BREMEC]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BREMEC]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GOBLIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[GOBLIN_CLUB]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31853-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ELF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "31853-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ELF {
                    "31853-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "31853-01.htm"
                } else {
                    "31853-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let count = ctx.quest_items_count(GOBLIN_CLUB);
                if count > 0 {
                    htmltext = "31853-05.htm".into();
                    ctx.take_items(GOBLIN_CLUB, -1);
                    ctx.reward_items(SILVERY_LEAF, count);
                    if !ctx.alt_villages_rep_quest_reward() && count >= 10 {
                        ctx.give_adena(600, true);
                    }
                } else {
                    htmltext = "31853-04.htm".into();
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
        if ctx.roll_bool() {
            ctx.give_items(GOBLIN_CLUB, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
