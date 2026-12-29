//! Quest 356: Dig Up the Sea of Spores!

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

const SPORES_PER_POUCH: i64 = 50;

fn has_full_pouch(ctx: &QuestCtx, spore: i32) -> bool {
    ctx.quest_items_count(spore) >= SPORES_PER_POUCH
}

fn has_all_spores(ctx: &QuestCtx) -> bool {
    has_full_pouch(ctx, HERB_SPORE) && has_full_pouch(ctx, CARN_SPORE)
}

/// The journal step: 1, and one more for each full pouch.
fn update_cond(ctx: &mut QuestCtx) {
    let full_pouches = [HERB_SPORE, CARN_SPORE]
        .iter()
        .filter(|&&spore| has_full_pouch(ctx, spore))
        .count();
    ctx.set_cond(1 + full_pouches as i32, false);
}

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
                if ctx.is_started() && has_all_spores(ctx) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.take_items(CARN_SPORE, -1);
                    let adena = match ctx.roll(100) {
                        0..20 => 44000,
                        20..70 => 20950,
                        _ => 10400,
                    };
                    ctx.give_adena(adena, true);
                    ctx.exit_quest(true, true);
                }
            }
            "30717-14.htm" => {
                if ctx.is_started() && has_all_spores(ctx) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.take_items(CARN_SPORE, -1);
                    ctx.add_exp_and_sp(35000, 2600);
                    ctx.exit_quest(true, true);
                }
            }
            "30717-12.htm" => {
                if ctx.is_started() && has_full_pouch(ctx, HERB_SPORE) {
                    ctx.take_items(HERB_SPORE, -1);
                    ctx.add_exp_and_sp(24500, 0);
                    update_cond(ctx);
                }
            }
            "30717-13.htm" => {
                if ctx.is_started() && has_full_pouch(ctx, CARN_SPORE) {
                    ctx.take_items(CARN_SPORE, -1);
                    ctx.add_exp_and_sp(0, 1820);
                    update_cond(ctx);
                }
            }
            "30717-17.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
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
                    "30717-01.htm"
                } else {
                    "30717-02.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = match (
                    has_full_pouch(ctx, HERB_SPORE),
                    has_full_pouch(ctx, CARN_SPORE),
                ) {
                    (true, true) => "30717-10.htm",
                    (true, false) => "30717-08.htm",
                    (false, true) => "30717-09.htm",
                    (false, false) => "30717-07.htm",
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let (spore, chance) = if ctx.npc_id == ROTTING_TREE {
            (HERB_SPORE, 63)
        } else {
            (CARN_SPORE, 76)
        };
        if has_full_pouch(ctx, spore) || ctx.roll(100) >= chance {
            return;
        }
        ctx.give_items(spore, 1);
        if has_full_pouch(ctx, spore) {
            update_cond(ctx);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
