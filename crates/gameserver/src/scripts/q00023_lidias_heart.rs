//! Lidia's Heart (23) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00023_LidiasHeart/Q00023_LidiasHeart.java`.
//!
//! Java's `private Npc _ghost` field (one ghost for the whole server) is the
//! [`GHOST`] static: an object id, 0 for `null`.

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const INNOCENTIN: i32 = 31328;
const BROKEN_BOOKSHELF: i32 = 31526;
const GHOST_OF_VON_HELLMANN: i32 = 31524;
const TOMBSTONE: i32 = 31523;
const VIOLET: i32 = 31386;
const BOX: i32 = 31530;

// Items
const MAP_FOREST_OF_THE_DEAD: i32 = 7063;
const SILVER_KEY: i32 = 7149;
const LIDIA_HAIRPIN: i32 = 7148;
const LIDIA_DIARY: i32 = 7064;
const SILVER_SPEAR: i32 = 7150;

/// Java `_ghost` (object id, 0 = null).
static GHOST: AtomicI32 = AtomicI32::new(0);

/// `_ghost`, read as `null` (and cleared) once its NPC is no longer in this
/// world: the static outlives a world, so a stale id must not block the next
/// spawn.
fn ghost(ctx: &QuestCtx) -> i32 {
    let oid = GHOST.load(Ordering::Relaxed);
    if oid != 0 && ctx.object_pos(oid).is_none() {
        GHOST.store(0, Ordering::Relaxed);
        return 0;
    }
    oid
}

pub struct Q00023LidiasHeart;

impl QuestScript for Q00023LidiasHeart {
    fn id(&self) -> i32 {
        23
    }

    fn name(&self) -> &'static str {
        "Q00023_LidiasHeart"
    }

    fn description(&self) -> &'static str {
        "Lidia's Heart"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00023_LidiasHeart"
    }

    fn start_npcs(&self) -> &[i32] {
        &[INNOCENTIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            INNOCENTIN,
            BROKEN_BOOKSHELF,
            GHOST_OF_VON_HELLMANN,
            VIOLET,
            BOX,
            TOMBSTONE,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[SILVER_KEY, LIDIA_DIARY, SILVER_SPEAR]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31328-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 64 {
                    ctx.start_quest();
                    ctx.give_items(MAP_FOREST_OF_THE_DEAD, 1);
                    ctx.give_items(SILVER_KEY, 1);
                }
            }
            "31328-06.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31526-05.htm" => {
                if !ctx.has_quest_items(&[LIDIA_HAIRPIN]) {
                    ctx.give_items(LIDIA_HAIRPIN, 1);
                    if ctx.has_quest_items(&[LIDIA_DIARY]) {
                        ctx.set_cond(4, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            "31526-11.htm" => {
                if !ctx.has_quest_items(&[LIDIA_DIARY]) {
                    ctx.give_items(LIDIA_DIARY, 1);
                    if ctx.has_quest_items(&[LIDIA_HAIRPIN]) {
                        ctx.set_cond(4, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            "31328-11.htm" => {
                if ctx.cond() < 5 {
                    ctx.set_cond(5, true);
                }
            }
            "31328-19.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "31524-04.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[LIDIA_DIARY]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(LIDIA_DIARY, 1);
                }
            }
            "31523-02.htm" => {
                if ghost(ctx) == 0
                    && let Some(g) = ctx.add_spawn(31524, 51432, -54570, -3136, 0, false, 60000)
                {
                    GHOST.store(g, Ordering::Relaxed);
                    ctx.broadcast_npc_text(g, "Who awoke me?");
                    let player = ctx.player;
                    ctx.start_script_timer("ghost_cleanup", 58000, 0, player, false);
                }
            }
            "31523-05.htm" => {
                // Don't launch twice the same task...
                let player = ctx.player;
                if !ctx.has_script_timer("tomb_digger", 0, player) {
                    ctx.start_script_timer("tomb_digger", 10000, 0, player, false);
                }
            }
            "31530-02.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[SILVER_KEY]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(SILVER_KEY, -1);
                    ctx.give_items(SILVER_SPEAR, 1);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if !ctx.has_qs() {
            return;
        }

        match event {
            "tomb_digger" => {
                if ctx.is_cond(7) {
                    ctx.set_cond(8, true);
                    ctx.give_items(SILVER_KEY, 1);
                    ctx.show_result("31523-06.htm");
                }
            }
            "ghost_cleanup" => GHOST.store(0, Ordering::Relaxed),
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                if ctx.npc_id == INNOCENTIN {
                    htmltext = if ctx.other_quest_completed("Q00022_TragedyInVonHellmannForest") {
                        if ctx.player_level() >= 64 {
                            "31328-01.htm"
                        } else {
                            "31328-00a.htm"
                        }
                    } else {
                        "31328-00.htm"
                    }
                    .into();
                }
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    INNOCENTIN => {
                        if cond == 1 {
                            htmltext = "31328-03.htm".into();
                        } else if cond == 2 {
                            htmltext = "31328-07.htm".into();
                        } else if cond == 4 {
                            htmltext = "31328-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "31328-10.htm".into();
                        } else if cond > 5 {
                            htmltext = "31328-21.htm".into();
                        }
                    }
                    BROKEN_BOOKSHELF => {
                        if cond == 2 {
                            htmltext = "31526-00.htm".into();
                            ctx.set_cond(3, true);
                        } else if cond == 3 {
                            if !ctx.has_quest_items(&[LIDIA_DIARY]) {
                                htmltext = if !ctx.has_quest_items(&[LIDIA_HAIRPIN]) {
                                    "31526-02.htm"
                                } else {
                                    "31526-06.htm"
                                }
                                .into();
                            } else if !ctx.has_quest_items(&[LIDIA_HAIRPIN]) {
                                htmltext = "31526-12.htm".into();
                            }
                        } else if cond > 3 {
                            htmltext = "31526-13.htm".into();
                        }
                    }
                    GHOST_OF_VON_HELLMANN => {
                        if cond == 6 {
                            htmltext = "31524-01.htm".into();
                        } else if cond > 6 {
                            htmltext = "31524-05.htm".into();
                        }
                    }
                    TOMBSTONE => {
                        if cond == 6 {
                            htmltext = if ghost(ctx) == 0 {
                                "31523-01.htm"
                            } else {
                                "31523-03.htm"
                            }
                            .into();
                        } else if cond == 7 {
                            htmltext = "31523-04.htm".into();
                        } else if cond > 7 {
                            htmltext = "31523-06.htm".into();
                        }
                    }
                    VIOLET => {
                        if cond == 8 {
                            htmltext = "31386-01.htm".into();
                            ctx.set_cond(9, true);
                        } else if cond == 9 {
                            htmltext = "31386-02.htm".into();
                        } else if cond == 10 {
                            if ctx.has_quest_items(&[SILVER_SPEAR]) {
                                htmltext = "31386-03.htm".into();
                                ctx.take_items(SILVER_SPEAR, -1);
                                ctx.give_adena(100000, true);
                                ctx.exit_quest(false, true);
                            } else {
                                htmltext = "31386-02.htm".into();
                                ctx.set_cond(9, false);
                            }
                        }
                    }
                    BOX => {
                        if cond == 9 {
                            htmltext = "31530-01.htm".into();
                        } else if cond == 10 {
                            htmltext = "31530-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = if ctx.npc_id == VIOLET {
                    "31386-04.htm".into()
                } else {
                    ctx.already_completed_html()
                };
            }
            _ => {}
        }

        Some(htmltext)
    }
}
