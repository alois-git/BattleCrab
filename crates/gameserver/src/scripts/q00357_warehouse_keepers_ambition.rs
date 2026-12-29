//! Quest 357: Warehouse Keeper's Ambition.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const SILVA: i32 = 30686;
// Monsters
const FOREST_RUNNER: i32 = 20594;
const FLINE_ELDER: i32 = 20595;
const LIELE_ELDER: i32 = 20596;
const VALLEY_TREANT_ELDER: i32 = 20597;
// Item
const JADE_CRYSTAL: i32 = 5867;
const MIN_LEVEL: i32 = 47;
const DROP_DATA: [(i32, f64); 4] = [
    (FOREST_RUNNER, 0.4),
    (FLINE_ELDER, 0.41),
    (LIELE_ELDER, 0.44),
    (VALLEY_TREANT_ELDER, 0.65),
];

pub struct Q00357WarehouseKeepersAmbition;

impl QuestScript for Q00357WarehouseKeepersAmbition {
    fn id(&self) -> i32 {
        357
    }

    fn name(&self) -> &'static str {
        "Q00357_WarehouseKeepersAmbition"
    }

    fn description(&self) -> &'static str {
        "Warehouse Keeper's Ambition"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00357_WarehouseKeepersAmbition"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SILVA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SILVA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[FOREST_RUNNER, FLINE_ELDER, LIELE_ELDER, VALLEY_TREANT_ELDER]
    }

    fn quest_items(&self) -> &[i32] {
        &[JADE_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30686-2.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30686-7.htm" => {
                let count = ctx.quest_items_count(JADE_CRYSTAL);
                if count == 0 {
                    htmltext = "30686-4.htm".into();
                } else {
                    let mut reward = count * 425 + 3500;
                    if count >= 100 {
                        reward += 7400;
                    }
                    ctx.take_items(JADE_CRYSTAL, -1);
                    ctx.give_adena(reward, true);
                }
            }
            "30686-8.htm" => {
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
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30686-0a.htm"
                } else {
                    "30686-0.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[JADE_CRYSTAL]) {
                    "30686-6.htm"
                } else {
                    "30686-4.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let npc_id = ctx.npc_id;
        let chance = DROP_DATA
            .iter()
            .find(|d| d.0 == npc_id)
            .map_or(0.0, |d| d.1);
        ctx.retarget(member);
        ctx.give_item_randomly(JADE_CRYSTAL, 1, 0, chance, true);
    }
}
