//! Scent of Death (319) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00319_ScentOfDeath/Q00319_ScentOfDeath.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MINALESS: i32 = 30138;
// Monsters
const MARSH_ZOMBIE: i32 = 20015;
const MARSH_ZOMBIE_LORD: i32 = 20020;
// Item
const ZOMBIE_SKIN: i32 = 1045;
// Reward
const LESSER_HEALING_POTION: i32 = 1060;
const MIN_LEVEL: i32 = 11;

pub struct Q00319ScentOfDeath;

impl QuestScript for Q00319ScentOfDeath {
    fn id(&self) -> i32 {
        319
    }

    fn name(&self) -> &'static str {
        "Q00319_ScentOfDeath"
    }

    fn description(&self) -> &'static str {
        "Scent of Death"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00319_ScentOfDeath"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MINALESS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MINALESS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MARSH_ZOMBIE, MARSH_ZOMBIE_LORD]
    }

    fn quest_items(&self) -> &[i32] {
        &[ZOMBIE_SKIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30138-04.htm"
            && ctx.is_created()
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30138-02.htm" } else { "30138-03.htm" }.into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30138-05.htm".into();
                } else {
                    htmltext = "30138-06.htm".into();
                    ctx.take_items(ZOMBIE_SKIN, -1);
                    ctx.give_adena(3350, true);
                    ctx.reward_items(LESSER_HEALING_POTION, 1);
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
        if ctx.roll(10) < 2 {
            ctx.give_items(ZOMBIE_SKIN, 1);
            if ctx.quest_items_count(ZOMBIE_SKIN) < 5 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
