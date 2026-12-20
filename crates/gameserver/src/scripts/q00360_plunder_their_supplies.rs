//! Plunder Their Supplies (360) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00360_PlunderTheirSupplies/Q00360_PlunderTheirSupplies.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const COLEMAN: i32 = 30873;
// Monsters
const TAIK_ORC_SEEKER: i32 = 20666;
const TAIK_ORC_SUPPLY_LEADER: i32 = 20669;
// Items
const SUPPLY_ITEM: i32 = 5872;
const SUSPICIOUS_DOCUMENT: i32 = 5871;
const RECIPE_OF_SUPPLY: i32 = 5870;
const MIN_LEVEL: i32 = 52;

pub struct Q00360PlunderTheirSupplies;

impl QuestScript for Q00360PlunderTheirSupplies {
    fn id(&self) -> i32 {
        360
    }

    fn name(&self) -> &'static str {
        "Q00360_PlunderTheirSupplies"
    }

    fn description(&self) -> &'static str {
        "Plunder Their Supplies"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00360_PlunderTheirSupplies"
    }

    fn start_npcs(&self) -> &[i32] {
        &[COLEMAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[COLEMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TAIK_ORC_SEEKER, TAIK_ORC_SUPPLY_LEADER]
    }

    fn quest_items(&self) -> &[i32] {
        &[RECIPE_OF_SUPPLY, SUPPLY_ITEM, SUSPICIOUS_DOCUMENT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30873-2.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30873-6.htm" && ctx.is_started() {
            ctx.take_items(SUPPLY_ITEM, -1);
            ctx.take_items(SUSPICIOUS_DOCUMENT, -1);
            ctx.take_items(RECIPE_OF_SUPPLY, -1);
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30873-0a.htm" } else { "30873-0.htm" }.into();
            }
            state::STARTED => {
                let supply_items = ctx.quest_items_count(SUPPLY_ITEM);
                if supply_items == 0 {
                    htmltext = "30873-3.htm".into();
                } else {
                    let reward = 6000 + supply_items * 100 + ctx.quest_items_count(RECIPE_OF_SUPPLY) * 6000;
                    htmltext = "30873-5.htm".into();
                    ctx.take_items(SUPPLY_ITEM, -1);
                    ctx.take_items(RECIPE_OF_SUPPLY, -1);
                    ctx.give_adena(reward, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // As in CT_0, any quest state counts, even a merely created one.
        if !ctx.has_qs() || !ctx.in_party_range(ctx.player, false) {
            return;
        }
        let chance = if ctx.npc_id == TAIK_ORC_SEEKER { 50 } else { 75 };
        if ctx.roll(100) < chance {
            ctx.give_items(SUPPLY_ITEM, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.roll(100) < 10 {
            if ctx.quest_items_count(SUSPICIOUS_DOCUMENT) < 4 {
                ctx.give_items(SUSPICIOUS_DOCUMENT, 1);
            } else {
                ctx.give_items(RECIPE_OF_SUPPLY, 1);
                ctx.take_items(SUSPICIOUS_DOCUMENT, -1);
            }
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
