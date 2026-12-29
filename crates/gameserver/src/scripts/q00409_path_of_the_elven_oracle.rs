//! Quest 409: Path to an Elven Oracle.

use std::sync::Mutex;

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::npc::FirstAttackerMark;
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

// Monsters
const LIZARDMAN_WARRIOR: i32 = 27032;
const LIZARDMAN_SCOUT: i32 = 27033;
const LIZARDMAN: i32 = 27034;
/// Perrin's bodyguard.
const TAMIL: i32 = 27035;

const LIZARDMAN_IDS: [i32; 3] = [LIZARDMAN_WARRIOR, LIZARDMAN_SCOUT, LIZARDMAN];

/// The three lizardmen who attack Allana, with their places.
const LIZARDMEN: [(i32, i32, i32, i32); 3] = [
    (LIZARDMAN_WARRIOR, -92319, 154235, -3284),
    (LIZARDMAN_SCOUT, -92361, 154190, -3284),
    (LIZARDMAN, -92375, 154278, -3278),
];

struct SummonedMonster {
    player: i32,
    npc_id: i32,
    object_id: i32,
}

/// Every player calls their own lizardmen and their own Tamil. When these are gone,
/// killed by others or lost in a server restart, the player can call them again.
#[derive(Default)]
pub struct Q00409PathOfTheElvenOracle {
    summoned_monsters: Mutex<Vec<SummonedMonster>>,
}

impl Q00409PathOfTheElvenOracle {
    fn has_living_monster(&self, ctx: &QuestCtx, npc_ids: &[i32]) -> bool {
        let mut summoned_monsters = self
            .summoned_monsters
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        summoned_monsters.retain(|monster| !ctx.is_oid_dead(monster.object_id));
        summoned_monsters
            .iter()
            .any(|monster| monster.player == ctx.player && npc_ids.contains(&monster.npc_id))
    }

    fn spawn_for_player(&self, ctx: &mut QuestCtx, npc_id: i32, x: i32, y: i32, z: i32) {
        let player = ctx.player;
        if let Some(object_id) = ctx.add_spawn(npc_id, x, y, z, 2000, false, 0) {
            let mut summoned_monsters = self
                .summoned_monsters
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            summoned_monsters.push(SummonedMonster {
                player,
                npc_id,
                object_id,
            });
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
        &[LIZARDMAN_WARRIOR, LIZARDMAN_SCOUT, LIZARDMAN, TAMIL]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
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
                let has_lizardmen = self.has_living_monster(ctx, &LIZARDMAN_IDS);
                if ctx.is_cond(1) || (ctx.is_cond(2) && !has_lizardmen) {
                    ctx.set_cond(2, true);
                    if !has_lizardmen {
                        for (npc_id, x, y, z) in LIZARDMEN {
                            self.spawn_for_player(ctx, npc_id, x, y, z);
                        }
                    }
                    return None;
                }
            }
            "30428-06.htm" => {
                if ctx.is_cond(4) && !self.has_living_monster(ctx, &[TAMIL]) {
                    self.spawn_for_player(ctx, TAMIL, -93194, 147587, -2672);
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
                        if cond == 1 || (cond == 2 && !self.has_living_monster(ctx, &LIZARDMAN_IDS))
                        {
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

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.mark_first_attacker() {
            return;
        }
        ctx.npc_say(match ctx.npc_id {
            LIZARDMAN_WARRIOR => 40909,
            LIZARDMAN_SCOUT => 40911,
            LIZARDMAN => 40912,
            _ => 40913,
        });
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }
        if ctx.npc_id == TAMIL {
            if ctx.is_cond(4) {
                ctx.set_cond(5, true);
                ctx.give_items(TAMIL_NECKLACE, 1);
            }
        } else if ctx.is_cond(2) {
            if ctx.npc_id == LIZARDMAN_WARRIOR {
                ctx.npc_say(40910);
            }
            ctx.set_cond(3, true);
            ctx.give_items(LIZARD_CAPTAIN_ORDER, 1);
        }
    }
}
