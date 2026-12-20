//! For Sleepless Deadmen (359) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00359_ForASleeplessDeadman/Q00359_ForASleeplessDeadman.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ORVEN: i32 = 30857;
// Monsters
const DOOM_SERVANT: i32 = 21006;
const DOOM_GUARD: i32 = 21007;
const DOOM_ARCHER: i32 = 21008;
// Items
const REMAINS: i32 = 5869;
const MIN_LEVEL: i32 = 60;
/// Recipes, one at random (four of it).
const REWARD: [i32; 8] = [6341, 6342, 6343, 6344, 6345, 6346, 5494, 5495];
/// Of 1,000,000.
const CHANCES: [(i32, i32); 3] = [(DOOM_SERVANT, 320_000), (DOOM_GUARD, 340_000), (DOOM_ARCHER, 420_000)];

pub struct Q00359ForASleeplessDeadman;

impl QuestScript for Q00359ForASleeplessDeadman {
    fn id(&self) -> i32 {
        359
    }

    fn name(&self) -> &'static str {
        "Q00359_ForASleeplessDeadman"
    }

    fn description(&self) -> &'static str {
        "For Sleepless Deadmen"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00359_ForASleeplessDeadman"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ORVEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ORVEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[DOOM_SERVANT, DOOM_GUARD, DOOM_ARCHER]
    }

    fn quest_items(&self) -> &[i32] {
        &[REMAINS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30857-06.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30857-10.htm" && ctx.is_cond(3) {
            let reward = REWARD[ctx.roll(REWARD.len() as i32) as usize];
            ctx.give_items(reward, 4);
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30857-01.htm" } else { "30857-02.htm" }.into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "30857-07.htm".into(),
                2 => {
                    htmltext = "30857-08.htm".into();
                    ctx.set_cond(3, true);
                    ctx.take_items(REMAINS, -1);
                }
                3 => htmltext = "30857-09.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let npc_id = ctx.npc_id;
        let chance = CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1);
        if ctx.roll(1_000_000) < chance {
            ctx.give_items(REMAINS, 1);
            if ctx.quest_items_count(REMAINS) < 60 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
