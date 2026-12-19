//! Wrath of Ancestors (272) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00272_WrathOfAncestors/Q00272_WrathOfAncestors.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const LIVINA: i32 = 30572;
// Monsters
const GOBLIN_GRAVE_ROBBER: i32 = 20319;
const GOBLIN_TOMB_RAIDER_LEADER: i32 = 20320;
// Item
const GRAVE_ROBBERS_HEAD: i32 = 1474;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 5;

pub struct Q00272WrathOfAncestors;

impl QuestScript for Q00272WrathOfAncestors {
    fn id(&self) -> i32 {
        272
    }

    fn name(&self) -> &'static str {
        "Q00272_WrathOfAncestors"
    }

    fn description(&self) -> &'static str {
        "Wrath of Ancestors"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00272_WrathOfAncestors"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LIVINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LIVINA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GOBLIN_GRAVE_ROBBER, GOBLIN_TOMB_RAIDER_LEADER]
    }

    fn quest_items(&self) -> &[i32] {
        &[GRAVE_ROBBERS_HEAD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30572-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ORC
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30572-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30572-01.htm"
                } else {
                    "30572-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30572-04.htm".into();
                } else {
                    htmltext = "30572-05.htm".into();
                    ctx.take_items(GRAVE_ROBBERS_HEAD, -1);
                    ctx.give_adena(1500, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        ctx.give_items(GRAVE_ROBBERS_HEAD, 1);
        if ctx.quest_items_count(GRAVE_ROBBERS_HEAD) < 50 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
    }
}
