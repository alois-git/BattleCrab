//! Test of the Searcher (225) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00225_TestOfTheSearcher/Q00225_TestOfTheSearcher.java`.
//!
//! The Java's static `_strongWoodenChest` (one chest at a time, shared by all
//! players) is an [`AtomicI32`] object id, 0 for `null`. Where the Java
//! would throw on a `null` chest, nothing is deleted.

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const ALEX: i32 = 30291;
const TYRA: i32 = 30420;
const TREE: i32 = 30627;
const STRONG_WOODEN_CHEST: i32 = 30628;
const LUTHER: i32 = 30690;
const LEIRYNN: i32 = 30728;
const BORYS: i32 = 30729;
const JAX: i32 = 30730;
// Monsters
const HANGMAN_TREE: i32 = 20144;
const ROAD_SCAVENGER: i32 = 20551;
const GIANT_FUNGUS: i32 = 20555;
const DELU_LIZARDMAN_SHAMAN: i32 = 20781;
const DELU_CHIEF_KALKIS: i32 = 27093;
const NEER_BODYGUARD: i32 = 27092;
// Items
const LUTHER_LETTER: i32 = 2784;
const ALEX_WARRANT: i32 = 2785;
const LEIRYNN_ORDER_1: i32 = 2786;
const DELU_TOTEM: i32 = 2787;
const LEIRYNN_ORDER_2: i32 = 2788;
const CHIEF_KALKI_FANG: i32 = 2789;
const LEIRYNN_REPORT: i32 = 2790;
const STRANGE_MAP: i32 = 2791;
const LAMBERT_MAP: i32 = 2792;
const ALEX_LETTER: i32 = 2793;
const ALEX_ORDER: i32 = 2794;
const WINE_CATALOG: i32 = 2795;
const TYRA_CONTRACT: i32 = 2796;
const RED_SPORE_DUST: i32 = 2797;
const MALRUKIAN_WINE: i32 = 2798;
const OLD_ORDER: i32 = 2799;
const JAX_DIARY: i32 = 2800;
const TORN_MAP_PIECE_1: i32 = 2801;
const TORN_MAP_PIECE_2: i32 = 2802;
const SOLT_MAP: i32 = 2803;
const MAKEL_MAP: i32 = 2804;
const COMBINED_MAP: i32 = 2805;
const RUSTED_KEY: i32 = 2806;
const GOLD_BAR: i32 = 2807;
const ALEX_RECOMMEND: i32 = 2808;
// Rewards
const MARK_OF_SEARCHER: i32 = 2809;
// PlayerClass ordinals
const ROGUE: i32 = 7;
const ELVEN_SCOUT: i32 = 22;
const ASSASSIN: i32 = 35;
const SCAVENGER: i32 = 54;

pub struct Q00225TestOfTheSearcher {
    /// `_strongWoodenChest` — used to avoid to spawn multiple instances.
    strong_wooden_chest: AtomicI32,
}

impl Q00225TestOfTheSearcher {
    pub fn new() -> Self {
        Self { strong_wooden_chest: AtomicI32::new(0) }
    }

    /// `_strongWoodenChest.deleteMe(); _strongWoodenChest = null;`
    fn delete_chest(&self, ctx: &mut QuestCtx) {
        let chest = self.strong_wooden_chest.swap(0, Ordering::Relaxed);
        if chest != 0 {
            ctx.delete_npc_oid(chest);
        }
    }
}

impl Default for Q00225TestOfTheSearcher {
    fn default() -> Self {
        Self::new()
    }
}

/// A torn map piece (`getRandomBoolean`): the fourth makes `map`; with
/// `other_map` too → cond 15.
fn map_piece(ctx: &mut QuestCtx, piece: i32, map: i32, other_map: i32) {
    if ctx.is_cond(14) && !ctx.has_quest_items(&[map]) && ctx.roll_bool() {
        ctx.give_items(piece, 1);
        if ctx.quest_items_count(piece) >= 4 {
            ctx.take_items(piece, -1);
            ctx.give_items(map, 1);
            if ctx.has_quest_items(&[other_map]) {
                ctx.set_cond(15, true);
            }
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00225TestOfTheSearcher {
    fn id(&self) -> i32 {
        225
    }
    fn name(&self) -> &'static str {
        "Q00225_TestOfTheSearcher"
    }
    fn description(&self) -> &'static str {
        "Test of the Searcher"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00225_TestOfTheSearcher"
    }
    fn start_npcs(&self) -> &[i32] {
        &[LUTHER]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ALEX, TYRA, TREE, STRONG_WOODEN_CHEST, LUTHER, LEIRYNN, BORYS, JAX]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[DELU_LIZARDMAN_SHAMAN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            HANGMAN_TREE,
            ROAD_SCAVENGER,
            GIANT_FUNGUS,
            DELU_LIZARDMAN_SHAMAN,
            DELU_CHIEF_KALKIS,
            NEER_BODYGUARD,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            LUTHER_LETTER,
            ALEX_WARRANT,
            LEIRYNN_ORDER_1,
            DELU_TOTEM,
            LEIRYNN_ORDER_2,
            CHIEF_KALKI_FANG,
            LEIRYNN_REPORT,
            STRANGE_MAP,
            LAMBERT_MAP,
            ALEX_LETTER,
            ALEX_ORDER,
            WINE_CATALOG,
            TYRA_CONTRACT,
            RED_SPORE_DUST,
            MALRUKIAN_WINE,
            OLD_ORDER,
            JAX_DIARY,
            TORN_MAP_PIECE_1,
            TORN_MAP_PIECE_2,
            SOLT_MAP,
            MAKEL_MAP,
            COMBINED_MAP,
            RUSTED_KEY,
            GOLD_BAR,
            ALEX_RECOMMEND,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30690-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    ctx.give_items(LUTHER_LETTER, 1);
                }
            }
            "30291-07.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[LEIRYNN_REPORT, STRANGE_MAP]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(LEIRYNN_REPORT, -1);
                    ctx.take_items(STRANGE_MAP, -1);
                    ctx.give_items(ALEX_LETTER, 1);
                    ctx.give_items(ALEX_ORDER, 1);
                    ctx.give_items(LAMBERT_MAP, 1);
                }
            }
            "30420-01a.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[WINE_CATALOG]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(WINE_CATALOG, -1);
                    ctx.give_items(TYRA_CONTRACT, 1);
                }
            }
            "30730-01d.htm" => {
                if ctx.is_cond(13) && ctx.has_quest_items(&[OLD_ORDER]) {
                    ctx.set_cond(14, true);
                    ctx.take_items(OLD_ORDER, -1);
                    ctx.give_items(JAX_DIARY, 1);
                }
            }
            "30627-01a.htm" => {
                if self.strong_wooden_chest.load(Ordering::Relaxed) == 0 {
                    if ctx.is_cond(16) {
                        ctx.set_cond(17, true);
                        ctx.give_items(RUSTED_KEY, 1);
                    }
                    let chest = ctx
                        .add_spawn(STRONG_WOODEN_CHEST, 10098, 157287, -2406, 0, false, 0)
                        .unwrap_or(0);
                    self.strong_wooden_chest.store(chest, Ordering::Relaxed);
                    let player = ctx.player;
                    ctx.start_script_timer("chest_despawn", 300_000, 0, player, false);
                }
            }
            "30628-01a.htm" => {
                if !ctx.has_quest_items(&[RUSTED_KEY]) {
                    htmltext = "30628-02.htm".into();
                } else {
                    ctx.set_cond(18, true);
                    ctx.take_items(RUSTED_KEY, -1);
                    ctx.give_items(GOLD_BAR, 20);
                    self.delete_chest(ctx);
                    let player = ctx.player;
                    ctx.cancel_script_timer("chest_despawn", 0, player);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "chest_despawn" {
            self.delete_chest(ctx);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                let class_id = ctx.player_class_id();
                htmltext = if class_id != ROGUE
                    && class_id != ELVEN_SCOUT
                    && class_id != ASSASSIN
                    && class_id != SCAVENGER
                {
                    "30690-01.htm"
                } else if ctx.player_level() < 39 {
                    "30690-02.htm"
                } else if class_id == SCAVENGER {
                    "30690-04.htm"
                } else {
                    "30690-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LUTHER => {
                        if cond == 1 {
                            htmltext = "30690-06.htm".into();
                        } else if cond > 1 && cond < 19 {
                            htmltext = "30690-07.htm".into();
                        } else if cond == 19 {
                            htmltext = "30690-08.htm".into();
                            ctx.take_items(ALEX_RECOMMEND, -1);
                            ctx.give_items(MARK_OF_SEARCHER, 1);
                            ctx.add_exp_and_sp(37831, 18750);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ALEX => {
                        if cond == 1 {
                            htmltext = "30291-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(LUTHER_LETTER, -1);
                            ctx.give_items(ALEX_WARRANT, 1);
                        } else if cond == 2 {
                            htmltext = "30291-02.htm".into();
                        } else if cond > 2 && cond < 7 {
                            htmltext = "30291-03.htm".into();
                        } else if cond == 7 {
                            htmltext = "30291-04.htm".into();
                        } else if cond > 7 && cond < 13 {
                            htmltext = "30291-08.htm".into();
                        } else if cond > 12 && cond < 16 {
                            htmltext = "30291-09.htm".into();
                        } else if cond > 15 && cond < 18 {
                            htmltext = "30291-10.htm".into();
                        } else if cond == 18 {
                            htmltext = "30291-11.htm".into();
                            ctx.set_cond(19, true);
                            ctx.take_items(ALEX_ORDER, -1);
                            ctx.take_items(COMBINED_MAP, -1);
                            ctx.take_items(GOLD_BAR, -1);
                            ctx.give_items(ALEX_RECOMMEND, 1);
                        } else if cond == 19 {
                            htmltext = "30291-12.htm".into();
                        }
                    }
                    LEIRYNN => {
                        if cond == 2 {
                            htmltext = "30728-01.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(ALEX_WARRANT, -1);
                            ctx.give_items(LEIRYNN_ORDER_1, 1);
                        } else if cond == 3 {
                            htmltext = "30728-02.htm".into();
                        } else if cond == 4 {
                            htmltext = "30728-03.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(DELU_TOTEM, -1);
                            ctx.take_items(LEIRYNN_ORDER_1, -1);
                            ctx.give_items(LEIRYNN_ORDER_2, 1);
                        } else if cond == 5 {
                            htmltext = "30728-04.htm".into();
                        } else if cond == 6 {
                            htmltext = "30728-05.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(CHIEF_KALKI_FANG, -1);
                            ctx.take_items(LEIRYNN_ORDER_2, -1);
                            ctx.give_items(LEIRYNN_REPORT, 1);
                        } else if cond == 7 {
                            htmltext = "30728-06.htm".into();
                        } else if cond > 7 {
                            htmltext = "30728-07.htm".into();
                        }
                    }
                    BORYS => {
                        if cond == 8 {
                            htmltext = "30729-01.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(ALEX_LETTER, -1);
                            ctx.give_items(WINE_CATALOG, 1);
                        } else if cond > 8 && cond < 12 {
                            htmltext = "30729-02.htm".into();
                        } else if cond == 12 {
                            htmltext = "30729-03.htm".into();
                            ctx.set_cond(13, true);
                            ctx.take_items(MALRUKIAN_WINE, -1);
                            ctx.take_items(WINE_CATALOG, -1);
                            ctx.give_items(OLD_ORDER, 1);
                        } else if cond == 13 {
                            htmltext = "30729-04.htm".into();
                        } else if cond > 13 {
                            htmltext = "30729-05.htm".into();
                        }
                    }
                    TYRA => {
                        if cond == 9 {
                            htmltext = "30420-01.htm".into();
                        } else if cond == 10 {
                            htmltext = "30420-02.htm".into();
                        } else if cond == 11 {
                            htmltext = "30420-03.htm".into();
                            ctx.set_cond(12, true);
                            ctx.take_items(RED_SPORE_DUST, -1);
                            ctx.take_items(TYRA_CONTRACT, -1);
                            ctx.give_items(MALRUKIAN_WINE, 1);
                        } else if cond > 11 {
                            htmltext = "30420-04.htm".into();
                        }
                    }
                    JAX => {
                        if cond == 13 {
                            htmltext = "30730-01.htm".into();
                        } else if cond == 14 {
                            htmltext = "30730-02.htm".into();
                        } else if cond == 15 {
                            htmltext = "30730-03.htm".into();
                            ctx.set_cond(16, true);
                            ctx.take_items(LAMBERT_MAP, -1);
                            ctx.take_items(MAKEL_MAP, -1);
                            ctx.take_items(JAX_DIARY, -1);
                            ctx.take_items(SOLT_MAP, -1);
                            ctx.give_items(COMBINED_MAP, 1);
                        } else if cond > 15 {
                            htmltext = "30730-04.htm".into();
                        }
                    }
                    TREE => {
                        if cond == 16 || cond == 17 {
                            htmltext = "30627-01.htm".into();
                        }
                    }
                    STRONG_WOODEN_CHEST => {
                        if cond == 17 {
                            htmltext = "30628-01.htm".into();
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

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() {
            return;
        }
        if ctx.has_quest_items(&[LEIRYNN_ORDER_1]) && ctx.npc_script_value() != 1 {
            ctx.set_npc_script_value(1);
            let npc = ctx.npc;
            ctx.add_spawn_at_object(NEER_BODYGUARD, npc, false, 200_000);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        match ctx.npc_id {
            DELU_LIZARDMAN_SHAMAN => {
                if ctx.is_cond(3) {
                    ctx.give_items(DELU_TOTEM, 1);
                    if ctx.quest_items_count(DELU_TOTEM) >= 10 {
                        ctx.set_cond(4, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            DELU_CHIEF_KALKIS => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.give_items(CHIEF_KALKI_FANG, 1);
                    ctx.give_items(STRANGE_MAP, 1);
                }
            }
            GIANT_FUNGUS => {
                if ctx.is_cond(10) {
                    ctx.give_items(RED_SPORE_DUST, 1);
                    if ctx.quest_items_count(RED_SPORE_DUST) >= 10 {
                        ctx.set_cond(11, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            ROAD_SCAVENGER => map_piece(ctx, TORN_MAP_PIECE_1, SOLT_MAP, MAKEL_MAP),
            HANGMAN_TREE => map_piece(ctx, TORN_MAP_PIECE_2, MAKEL_MAP, SOLT_MAP),
            _ => {}
        }
    }
}
