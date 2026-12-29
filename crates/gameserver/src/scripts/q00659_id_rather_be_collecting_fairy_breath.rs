//! Quest 659: I'd Rather Be Collecting Fairy Breath.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const GALATEA: i32 = 30634;
// Item
const FAIRY_BREATH: i32 = 8286;
const MIN_LEVEL: i32 = 26;
/// The winds and their breath chance of 100.
const MOBS: [(i32, i32); 5] = [
    (20078, 98),
    (21023, 82),
    (21024, 86),
    (21025, 90),
    (21026, 96),
];
const KILL_NPCS: [i32; 5] = [20078, 21023, 21024, 21025, 21026];

pub struct Q00659IdRatherBeCollectingFairyBreath;

impl QuestScript for Q00659IdRatherBeCollectingFairyBreath {
    fn id(&self) -> i32 {
        659
    }

    fn name(&self) -> &'static str {
        "Q00659_IdRatherBeCollectingFairyBreath"
    }

    fn description(&self) -> &'static str {
        "I'd Rather Be Collecting Fairy Breath"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00659_IdRatherBeCollectingFairyBreath"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GALATEA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GALATEA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[FAIRY_BREATH]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30634-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30634-06.htm" => {
                let count = ctx.quest_items_count(FAIRY_BREATH);
                if count > 0 {
                    ctx.take_items(FAIRY_BREATH, count);
                    let bonus = if count < 10 { 0 } else { 5365 };
                    ctx.give_adena(count * 50 + bonus, true);
                }
            }
            "30634-08.htm" => {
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
                    "30634-01.htm"
                } else {
                    "30634-02.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[FAIRY_BREATH]) {
                    "30634-05.htm"
                } else {
                    "30634-04.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        let chance = MOBS.iter().find(|m| m.0 == ctx.npc_id).map_or(0, |m| m.1);
        if ctx.roll(100) < chance {
            ctx.retarget(member);
            ctx.give_items(FAIRY_BREATH, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
