//! Dig Up the Sea of Spores! (356) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00356_DigUpTheSeaOfSpores/Q00356_DigUpTheSeaOfSpores.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const GAUEN: i32 = 30717;
// Monsters
const ROTTING_TREE: i32 = 20558;
const SPORE_ZOMBIE: i32 = 20562;
// Items
const HERB_SPORE: i32 = 5866;
const CARN_SPORE: i32 = 5865;
const MIN_LEVEL: i32 = 43;

pub struct Q00356DigUpTheSeaOfSpores;

impl QuestScript for Q00356DigUpTheSeaOfSpores {
    fn id(&self) -> i32 {
        356
    }

    fn name(&self) -> &'static str {
        "Q00356_DigUpTheSeaOfSpores"
    }

    fn description(&self) -> &'static str {
        "Dig Up the Sea of Spores!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00356_DigUpTheSeaOfSpores"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GAUEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GAUEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ROTTING_TREE, SPORE_ZOMBIE]
    }

    fn quest_items(&self) -> &[i32] {
        &[HERB_SPORE, CARN_SPORE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30717-06.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30717-16.htm" => {
                if ctx.is_cond(2) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.take_items(CARN_SPORE, -1);
                    ctx.give_adena(44000, true);
                    ctx.exit_quest(true, true);
                }
            }
            "30717-14.htm" => {
                if ctx.is_cond(2) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.take_items(CARN_SPORE, -1);
                    ctx.add_exp_and_sp(35000, 2600);
                    ctx.exit_quest(true, true);
                }
            }
            "30717-12.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[HERB_SPORE]) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.add_exp_and_sp(24500, 0);
                }
            }
            "30717-13.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[CARN_SPORE]) {
                    ctx.take_items(CARN_SPORE, -1);
                    ctx.add_exp_and_sp(0, 1820);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30717-01.htm" } else { "30717-02.htm" }.into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "30717-07.htm".into(),
                2 => {
                    htmltext = if ctx.quest_items_count(HERB_SPORE) >= 50 {
                        "30717-08.htm"
                    } else if ctx.quest_items_count(CARN_SPORE) >= 50 {
                        "30717-09.htm"
                    } else {
                        "30717-07.htm"
                    }
                    .into();
                }
                3 => htmltext = "30717-10.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let cond = ctx.cond();
        if cond >= 3 {
            return;
        }
        let (spore, chance) = if ctx.npc_id == ROTTING_TREE { (HERB_SPORE, 63) } else { (CARN_SPORE, 76) };
        if ctx.roll(100) < chance {
            ctx.give_items(spore, 1);
            if ctx.quest_items_count(spore) < 50 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(if cond == 2 { 3 } else { 2 }, true);
            }
        }
    }
}
