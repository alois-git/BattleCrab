//! Path to an Elven Oracle (409) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00409_PathOfTheElvenOracle/Q00409_PathOfTheElvenOracle.java`.

use std::sync::Mutex;

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const MANUEL: i32 = 30293;
const ALLANA: i32 = 30424;
const PERRIN: i32 = 30428;
// Items
const CRYSTAL_MEDALLION: i32 = 1231;
const SWINDLER_MONEY: i32 = 1232;
const ALLANA_DIARY: i32 = 1233;
const LIZARD_CAPTAIN_ORDER: i32 = 1234;
const LEAF_OF_ORACLE: i32 = 1235;
const HALF_OF_DIARY: i32 = 1236;
const TAMIL_NECKLACE: i32 = 1275;

/// `PlayerClass.ELVEN_MAGE` / `PlayerClass.ORACLE`.
const ELVEN_MAGE: i32 = 25;
const ORACLE: i32 = 29;

/// The three lizardmen who attack Allana, with their places.
const LIZARDMEN: [(i32, i32, i32, i32); 3] =
    [(27032, -92319, 154235, -3284), (27033, -92361, 154190, -3284), (27034, -92375, 154278, -3278)];

#[derive(Default)]
pub struct Q00409PathOfTheElvenOracle {
    spawned_lizardmen: Mutex<Vec<i32>>,
}

impl Q00409PathOfTheElvenOracle {
    /// Whether none of the lizardmen is left to kill. This happens after a server
    /// restart, or when other players killed them.
    fn lizardmen_are_gone(&self, ctx: &QuestCtx) -> bool {
        let spawned_lizardmen = self.spawned_lizardmen.lock().unwrap_or_else(|e| e.into_inner());
        spawned_lizardmen.iter().all(|&lizardman| ctx.is_oid_dead(lizardman))
    }

    fn spawn_lizardmen(&self, ctx: &mut QuestCtx) {
        let mut spawned_lizardmen = self.spawned_lizardmen.lock().unwrap_or_else(|e| e.into_inner());
        spawned_lizardmen.retain(|&lizardman| !ctx.is_oid_dead(lizardman));
        for (npc_id, x, y, z) in LIZARDMEN {
            spawned_lizardmen.extend(ctx.add_spawn(npc_id, x, y, z, 2000, false, 0));
        }
    }
}

impl QuestScript for Q00409PathOfTheElvenOracle {
    fn id(&self) -> i32 {
        409
    }

    fn name(&self) -> &'static str {
        "Q00409_PathOfTheElvenOracle"
    }

    fn description(&self) -> &'static str {
        "Path to an Elven Oracle"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00409_PathOfTheElvenOracle"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MANUEL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MANUEL, ALLANA, PERRIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[27032, 27033, 27034, 27035]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            CRYSTAL_MEDALLION,
            SWINDLER_MONEY,
            ALLANA_DIARY,
            LIZARD_CAPTAIN_ORDER,
            HALF_OF_DIARY,
            TAMIL_NECKLACE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30293-05.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == ELVEN_MAGE
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(CRYSTAL_MEDALLION, 1);
                }
            }
            "spawn_lizards" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    self.spawn_lizardmen(ctx);
                    return None;
                }
                if ctx.is_cond(2) && self.lizardmen_are_gone(ctx) {
                    self.spawn_lizardmen(ctx);
                    return None;
                }
            }
            "30428-06.htm" => {
                ctx.add_spawn(27035, -93194, 147587, -2672, 2000, false, 0);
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
                htmltext = if ctx.player_class_id() != ELVEN_MAGE {
                    if ctx.player_class_id() == ORACLE {
                        "30293-02a.htm"
                    } else {
                        "30293-02.htm"
                    }
                } else if ctx.player_level() < 19 {
                    "30293-03.htm"
                } else if ctx.has_quest_items(&[LEAF_OF_ORACLE]) {
                    "30293-04.htm"
                } else {
                    "30293-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MANUEL => {
                        if cond == 1 {
                            htmltext = "30293-06.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30293-09.htm".into();
                        } else if cond > 3 && cond < 7 {
                            htmltext = "30293-07.htm".into();
                        } else if cond == 7 {
                            htmltext = "30293-08.htm".into();
                            ctx.take_items(ALLANA_DIARY, -1);
                            ctx.take_items(CRYSTAL_MEDALLION, -1);
                            ctx.take_items(LIZARD_CAPTAIN_ORDER, -1);
                            ctx.take_items(SWINDLER_MONEY, -1);
                            ctx.give_items(LEAF_OF_ORACLE, 1);
                            ctx.add_exp_and_sp(3200, 1130);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    ALLANA => {
                        if cond == 1 || (cond == 2 && self.lizardmen_are_gone(ctx)) {
                            htmltext = "30424-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30424-02.htm".into();
                            ctx.set_cond(4, true);
                            ctx.give_items(HALF_OF_DIARY, 1);
                        } else if cond == 4 {
                            htmltext = "30424-03.htm".into();
                        } else if cond == 5 {
                            htmltext = "30424-06.htm".into();
                        } else if cond == 6 {
                            htmltext = "30424-04.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(HALF_OF_DIARY, -1);
                            ctx.give_items(ALLANA_DIARY, 1);
                        } else if cond == 7 {
                            htmltext = "30424-05.htm".into();
                        }
                    }
                    PERRIN => {
                        if cond == 4 {
                            htmltext = "30428-01.htm".into();
                        } else if cond == 5 {
                            htmltext = "30428-04.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(TAMIL_NECKLACE, -1);
                            ctx.give_items(SWINDLER_MONEY, 1);
                        } else if cond > 5 {
                            htmltext = "30428-05.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        if ctx.npc_id == 27035 {
            if ctx.is_cond(4) {
                ctx.set_cond(5, true);
                ctx.give_items(TAMIL_NECKLACE, 1);
            }
        } else if ctx.is_cond(2) {
            ctx.set_cond(3, true);
            ctx.give_items(LIZARD_CAPTAIN_ORDER, 1);
        }
    }
}
