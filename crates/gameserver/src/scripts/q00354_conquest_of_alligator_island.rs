//! Conquest of Alligator Island (354) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00354_ConquestOfAlligatorIsland/Q00354_ConquestOfAlligatorIsland.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KLUCK: i32 = 30895;
// Monsters
const CROKIAN_LAD: i32 = 20804;
const DAILAON_LAD: i32 = 20805;
const CROKIAN_LAD_WARRIOR: i32 = 20806;
const FARHITE_LAD: i32 = 20807;
const NOS_LAD: i32 = 20808;
const SWAMP_TRIBE: i32 = 20991;
// Items
const ALLIGATOR_TOOTH: i32 = 5863;
const TORN_MAP_FRAGMENT: i32 = 5864;
const PIRATE_TREASURE_MAP: i32 = 5915;
const MIN_LEVEL: i32 = 38;
/// Tooth chance of the lads.
const MOB1: [(i32, f64); 4] = [(CROKIAN_LAD, 0.84), (DAILAON_LAD, 0.91), (CROKIAN_LAD_WARRIOR, 0.88), (FARHITE_LAD, 0.92)];
/// Chance of 100 that these drop two teeth instead of one.
const MOB2: [(i32, i32); 2] = [(NOS_LAD, 14), (SWAMP_TRIBE, 69)];

pub struct Q00354ConquestOfAlligatorIsland;

impl QuestScript for Q00354ConquestOfAlligatorIsland {
    fn id(&self) -> i32 {
        354
    }

    fn name(&self) -> &'static str {
        "Q00354_ConquestOfAlligatorIsland"
    }

    fn description(&self) -> &'static str {
        "Conquest of Alligator Island"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00354_ConquestOfAlligatorIsland"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KLUCK]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KLUCK]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CROKIAN_LAD, DAILAON_LAD, CROKIAN_LAD_WARRIOR, FARHITE_LAD, NOS_LAD, SWAMP_TRIBE]
    }

    fn quest_items(&self) -> &[i32] {
        &[ALLIGATOR_TOOTH, TORN_MAP_FRAGMENT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30895-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30895-03.htm" => {
                if ctx.has_quest_items(&[TORN_MAP_FRAGMENT]) {
                    htmltext = "30895-03a.htm".into();
                }
            }
            "30895-05.htm" => {
                let amount = ctx.quest_items_count(ALLIGATOR_TOOTH);
                if amount > 0 {
                    let mut reward = amount * 220 + 3100;
                    if amount >= 100 {
                        reward += 7600;
                        htmltext = "30895-05b.htm".into();
                    } else {
                        htmltext = "30895-05a.htm".into();
                    }
                    ctx.take_items(ALLIGATOR_TOOTH, -1);
                    ctx.give_adena(reward, true);
                }
            }
            "30895-07.htm" => {
                if ctx.quest_items_count(TORN_MAP_FRAGMENT) >= 10 {
                    htmltext = "30895-08.htm".into();
                    ctx.take_items(TORN_MAP_FRAGMENT, 10);
                    ctx.give_items(PIRATE_TREASURE_MAP, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            "30895-09.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30895-00.htm" } else { "30895-01.htm" }.into();
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[TORN_MAP_FRAGMENT]) { "30895-03a.htm" } else { "30895-03.htm" }.into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // Kept CT_0 bug: a started party member is picked, but the teeth go
        // to the killer, quest or not.
        if ctx.random_party_member_state(-1, 3).is_none() {
            return;
        }
        let npc_id = ctx.npc_id;
        if let Some(&(_, chance)) = MOB1.iter().find(|m| m.0 == npc_id) {
            ctx.give_item_randomly(ALLIGATOR_TOOTH, 1, 0, chance, true);
        } else {
            let two = MOB2.iter().find(|m| m.0 == npc_id).is_some_and(|m| ctx.roll(100) < m.1);
            ctx.give_item_randomly(ALLIGATOR_TOOTH, if two { 2 } else { 1 }, 0, 1.0, true);
        }
        ctx.give_item_randomly(TORN_MAP_FRAGMENT, 1, 0, 0.1, false);
    }
}
