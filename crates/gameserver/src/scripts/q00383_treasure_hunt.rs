//! Quest 383: Searching for Treasure.
//!
//! The pirate chest, `31148-02.htm`, opens only at condition 2. Otherwise a player with the
//! thief key could get the loot without handing over the map.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ESPEN: i32 = 30890;
const PIRATE_CHEST: i32 = 31148;
// Items
const PIRATE_TREASURE_MAP: i32 = 5915;
const THIEF_KEY: i32 = 1661;
const MIN_LEVEL: i32 = 42;

/// One table of the chest's loot: below each cut (of `of`), `count` of
/// `item`; past the last cut, `adena` instead.
struct LootTable {
    of: i32,
    rows: &'static [(i32, i32, i64)],
    adena: i64,
}

/// Cut, item, count.
const CHEST_LOOT: [LootTable; 4] = [
    LootTable {
        of: 100,
        rows: &[(5, 2450, 1), (6, 2451, 1), (18, 956, 1), (28, 952, 1)],
        adena: 500,
    },
    LootTable {
        of: 1000,
        rows: &[
            (25, 4481, 1),
            (50, 4482, 1),
            (75, 4483, 1),
            (100, 4484, 1),
            (125, 4485, 1),
            (150, 4486, 1),
            (175, 4487, 1),
            (200, 4488, 1),
            (225, 4489, 1),
            (250, 4490, 1),
            (275, 4491, 1),
            (300, 4492, 1),
        ],
        adena: 300,
    },
    LootTable {
        of: 100,
        rows: &[
            (4, 1337, 1),
            (8, 1338, 2),
            (12, 1339, 2),
            (16, 3447, 2),
            (20, 3450, 1),
            (25, 3453, 1),
            (27, 3456, 1),
        ],
        adena: 500,
    },
    LootTable {
        of: 100,
        rows: &[(20, 4408, 1), (40, 4409, 1), (60, 4418, 1), (80, 4419, 1)],
        adena: 500,
    },
];

pub struct Q00383TreasureHunt;

impl QuestScript for Q00383TreasureHunt {
    fn id(&self) -> i32 {
        383
    }

    fn name(&self) -> &'static str {
        "Q00383_TreasureHunt"
    }

    fn description(&self) -> &'static str {
        "Searching for Treasure"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00383_TreasureHunt"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ESPEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ESPEN, PIRATE_CHEST]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let has_map = ctx.has_quest_items(&[PIRATE_TREASURE_MAP]);
        match event {
            "30890-04.htm" => {
                if has_map {
                    ctx.take_items(PIRATE_TREASURE_MAP, 1);
                    ctx.give_adena(1000, true);
                } else {
                    htmltext = "30890-06.htm".into();
                }
            }
            "30890-07.htm" => {
                if has_map {
                    ctx.start_quest();
                } else {
                    htmltext = "30890-06.htm".into();
                }
            }
            "30890-11.htm" => {
                if has_map {
                    ctx.set_cond(2, true);
                    ctx.take_items(PIRATE_TREASURE_MAP, 1);
                } else {
                    htmltext = "30890-06.htm".into();
                }
            }
            "31148-02.htm" => {
                if !ctx.is_cond(2) {
                    return None;
                }
                if ctx.has_quest_items(&[THIEF_KEY]) {
                    ctx.take_items(THIEF_KEY, 1);
                    let mut adena = 0;
                    for table in &CHEST_LOOT {
                        let roll = ctx.roll(table.of);
                        match table.rows.iter().find(|row| roll < row.0) {
                            Some(&(_, item, count)) => ctx.give_items(item, count),
                            None => adena += table.adena,
                        }
                    }
                    ctx.give_adena(adena, true);
                    ctx.exit_quest(true, true);
                } else {
                    htmltext = "31148-03.htm".into();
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
                htmltext = if ctx.player_level() < MIN_LEVEL
                    || !ctx.has_quest_items(&[PIRATE_TREASURE_MAP])
                {
                    "30890-01.htm"
                } else {
                    "30890-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ESPEN => {
                        htmltext = if cond == 1 {
                            "30890-07a.htm"
                        } else {
                            "30890-12.htm"
                        }
                        .into()
                    }
                    PIRATE_CHEST => {
                        if cond == 2 {
                            htmltext = "31148-01.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }
}
