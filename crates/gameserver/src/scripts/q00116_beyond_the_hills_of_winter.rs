//! Beyond the Hills of Winter (116) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00116_BeyondTheHillsOfWinter/Q00116_BeyondTheHillsOfWinter.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const FILAUR: i32 = 30535;
const OBI: i32 = 32052;
// Items
const BANDAGE: i32 = 1833;
const ENERGY_STONE: i32 = 5589;
const THIEF_KEY: i32 = 1661;
const GOODS: i32 = 8098;
// Reward
const SSD: i32 = 1463;
/// `Race.DWARF`.
const DWARF: i32 = 4;

fn has_all_materials(ctx: &QuestCtx) -> bool {
    ctx.quest_items_count(BANDAGE) >= 20
        && ctx.quest_items_count(ENERGY_STONE) >= 5
        && ctx.quest_items_count(THIEF_KEY) >= 10
}

pub struct Q00116BeyondTheHillsOfWinter;

impl QuestScript for Q00116BeyondTheHillsOfWinter {
    fn id(&self) -> i32 {
        116
    }
    fn name(&self) -> &'static str {
        "Q00116_BeyondTheHillsOfWinter"
    }
    fn description(&self) -> &'static str {
        "Beyond the Hills of Winter"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00116_BeyondTheHillsOfWinter"
    }
    fn start_npcs(&self) -> &[i32] {
        &[FILAUR]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[FILAUR, OBI]
    }
    fn quest_items(&self) -> &[i32] {
        &[GOODS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30535-02.htm" => {
                if ctx.is_created() && ctx.player_race() == DWARF && ctx.player_level() >= 30 {
                    ctx.start_quest();
                }
            }
            "30535-05.htm" => {
                if ctx.is_cond(1) {
                    if !has_all_materials(ctx) {
                        return Some("30535-04.htm".into());
                    }
                    ctx.take_items(BANDAGE, 20);
                    ctx.take_items(ENERGY_STONE, 5);
                    ctx.take_items(THIEF_KEY, 10);
                    ctx.set_cond(2, true);
                    ctx.give_items(GOODS, 1);
                }
            }
            "materials" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[GOODS]) {
                    htmltext = "32052-02.htm".into();
                    ctx.take_items(GOODS, -1);
                    ctx.reward_items(SSD, 1650);
                    ctx.exit_quest(false, true);
                }
            }
            "adena" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[GOODS]) {
                    htmltext = "32052-02.htm".into();
                    ctx.take_items(GOODS, -1);
                    ctx.give_adena(16500, true);
                    ctx.exit_quest(false, true);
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
                htmltext = if ctx.player_level() < 30 || ctx.player_race() != DWARF {
                    "30535-00.htm"
                } else {
                    "30535-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    FILAUR => {
                        if cond == 1 {
                            if has_all_materials(ctx) {
                                htmltext = "30535-03.htm".into();
                            } else {
                                htmltext = "30535-04.htm".into();
                            }
                        } else if cond == 2 {
                            htmltext = "30535-05.htm".into();
                        }
                    }
                    OBI => {
                        if cond == 2 {
                            htmltext = "32052-00.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
