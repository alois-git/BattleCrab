//! Path to a Human Wizard (404) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00404_PathOfTheHumanWizard/Q00404_PathOfTheHumanWizard.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const PARINA: i32 = 30391;
const EARTH_SNAKE: i32 = 30409;
const WASTELAND_LIZARDMAN: i32 = 30410;
const FLAME_SALAMANDER: i32 = 30411;
const WIND_SYLPH: i32 = 30412;
const WATER_UNDINE: i32 = 30413;
// Items
const MAP_OF_LUSTER: i32 = 1280;
const KEY_OF_FLAME: i32 = 1281;
const FLAME_EARING: i32 = 1282;
const BROKEN_BRONZE_MIRROR: i32 = 1283;
const WIND_FEATHER: i32 = 1284;
const WIND_BANGEL: i32 = 1285;
const RAMA_DIARY: i32 = 1286;
const SPARKLE_PEBBLE: i32 = 1287;
const WATER_NECKLACE: i32 = 1288;
const RUST_GOLD_COIN: i32 = 1289;
const RED_SOIL: i32 = 1290;
const EARTH_RING: i32 = 1291;
const BEAD_OF_SEASON: i32 = 1292;

/// `PlayerClass.MAGE` / `PlayerClass.WIZARD`.
const MAGE: i32 = 10;
const WIZARD: i32 = 11;

pub struct Q00404PathOfTheHumanWizard;

impl QuestScript for Q00404PathOfTheHumanWizard {
    fn id(&self) -> i32 {
        404
    }

    fn name(&self) -> &'static str {
        "Q00404_PathOfTheHumanWizard"
    }

    fn description(&self) -> &'static str {
        "Path to a Human Wizard"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00404_PathOfTheHumanWizard"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PARINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            PARINA,
            EARTH_SNAKE,
            WASTELAND_LIZARDMAN,
            FLAME_SALAMANDER,
            WIND_SYLPH,
            WATER_UNDINE,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20021, 20359, 27030]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            MAP_OF_LUSTER,
            KEY_OF_FLAME,
            FLAME_EARING,
            BROKEN_BRONZE_MIRROR,
            WIND_FEATHER,
            WIND_BANGEL,
            RAMA_DIARY,
            SPARKLE_PEBBLE,
            WATER_NECKLACE,
            RUST_GOLD_COIN,
            RED_SOIL,
            EARTH_RING,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30391-08.htm"
            && ctx.is_created()
            && ctx.player_class_id() == MAGE
            && ctx.player_level() >= 19
        {
            ctx.start_quest();
        } else if event == "30410-03.htm"
            && ctx.is_cond(5)
            && ctx.has_quest_items(&[BROKEN_BRONZE_MIRROR])
        {
            ctx.set_cond(6, true);
            ctx.take_items(BROKEN_BRONZE_MIRROR, -1);
            ctx.give_items(WIND_FEATHER, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let cond = ctx.cond();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_class_id() != MAGE {
                    if ctx.player_class_id() == WIZARD {
                        "30391-02a.htm"
                    } else {
                        "30391-01.htm"
                    }
                } else if ctx.player_level() < 19 {
                    "30391-02.htm"
                } else if ctx.has_quest_items(&[BEAD_OF_SEASON]) {
                    "30391-03.htm"
                } else {
                    "30391-04.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                PARINA => {
                    if cond < 13 {
                        htmltext = "30391-05.htm".into();
                    } else if cond == 13 {
                        htmltext = "30391-06.htm".into();
                        ctx.take_items(EARTH_RING, -1);
                        ctx.take_items(FLAME_EARING, -1);
                        ctx.take_items(WATER_NECKLACE, -1);
                        ctx.take_items(WIND_BANGEL, -1);
                        ctx.give_items(BEAD_OF_SEASON, 1);
                        ctx.add_exp_and_sp(3200, 2020);
                        let player = ctx.player;
                        ctx.broadcast_social_action(player, 3);
                        ctx.exit_quest(true, true);
                    }
                }
                FLAME_SALAMANDER => {
                    if cond == 1 {
                        htmltext = "30411-01.htm".into();
                        ctx.set_cond(2, true);
                        ctx.give_items(MAP_OF_LUSTER, 1);
                    } else if cond == 2 {
                        htmltext = "30411-02.htm".into();
                    } else if cond == 3 {
                        htmltext = "30411-03.htm".into();
                        ctx.set_cond(4, true);
                        ctx.take_items(KEY_OF_FLAME, -1);
                        ctx.take_items(MAP_OF_LUSTER, -1);
                        ctx.give_items(FLAME_EARING, 1);
                    } else if cond > 3 {
                        htmltext = "30411-04.htm".into();
                    }
                }
                WIND_SYLPH => {
                    if cond == 4 {
                        htmltext = "30412-01.htm".into();
                        ctx.set_cond(5, true);
                        ctx.give_items(BROKEN_BRONZE_MIRROR, 1);
                    } else if cond == 5 {
                        htmltext = "30412-02.htm".into();
                    } else if cond == 6 {
                        htmltext = "30412-03.htm".into();
                        ctx.set_cond(7, true);
                        ctx.take_items(WIND_FEATHER, -1);
                        ctx.give_items(WIND_BANGEL, 1);
                    } else if cond > 6 {
                        htmltext = "30412-04.htm".into();
                    }
                }
                WASTELAND_LIZARDMAN => {
                    if cond == 5 {
                        htmltext = "30410-01.htm".into();
                    } else if cond > 5 {
                        htmltext = "30410-04.htm".into();
                    }
                }
                WATER_UNDINE => {
                    if cond == 7 {
                        htmltext = "30413-01.htm".into();
                        ctx.set_cond(8, true);
                        ctx.give_items(RAMA_DIARY, 1);
                    } else if cond == 8 {
                        htmltext = "30413-02.htm".into();
                    } else if cond == 9 {
                        htmltext = "30413-03.htm".into();
                        ctx.set_cond(10, true);
                        ctx.take_items(RAMA_DIARY, -1);
                        ctx.take_items(SPARKLE_PEBBLE, -1);
                        ctx.give_items(WATER_NECKLACE, 1);
                    } else if cond > 9 {
                        htmltext = "30413-04.htm".into();
                    }
                }
                EARTH_SNAKE => {
                    if cond == 10 {
                        htmltext = "30409-01.htm".into();
                        ctx.set_cond(11, true);
                        ctx.give_items(RUST_GOLD_COIN, 1);
                    } else if cond == 11 {
                        htmltext = "30409-02.htm".into();
                    } else if cond == 12 {
                        htmltext = "30409-03.htm".into();
                        ctx.set_cond(13, true);
                        ctx.take_items(RED_SOIL, -1);
                        ctx.take_items(RUST_GOLD_COIN, -1);
                        ctx.give_items(EARTH_RING, 1);
                    } else if cond > 12 {
                        htmltext = "30409-04.htm".into();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        ctx.mark_first_attacker();
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }

        match ctx.npc_id {
            // Ratman Warrior
            20359 => {
                if ctx.is_cond(2) && ctx.roll(10) < 8 {
                    ctx.give_items(KEY_OF_FLAME, 1);
                    ctx.set_cond(3, true);
                }
            }
            // Water Seer
            27030 => {
                if ctx.is_cond(8) && ctx.roll(10) < 8 && ctx.quest_items_count(SPARKLE_PEBBLE) < 2 {
                    ctx.give_items(SPARKLE_PEBBLE, 1);
                    if ctx.quest_items_count(SPARKLE_PEBBLE) >= 2 {
                        ctx.set_cond(9, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            // Red Bear
            20021 => {
                if ctx.is_cond(11) && ctx.roll(10) < 2 {
                    ctx.give_items(RED_SOIL, 1);
                    ctx.set_cond(12, true);
                }
            }
            _ => {}
        }
    }
}
