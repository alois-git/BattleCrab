//! Possessor of a Precious Soul - 2 (242) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00242_PossessorOfAPreciousSoul2/Q00242_PossessorOfAPreciousSoul2.java`.
//!
//! The Java's static `_unicorn` is an [`AtomicBool`] on the script, shared by
//! every player as in CT_0. Its `getSpawn().stopRespawn()` /
//! `startRespawn()` around the unicorn swap have no counterpart: a deleted
//! NPC is never respawned here, so delete and spawn do the whole job.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const VIRGIL: i32 = 31742;
const KASSANDRA: i32 = 31743;
const OGMAR: i32 = 31744;
const MYSTERIOUS_KNIGHT: i32 = 31751;
const ANGEL_CORPSE: i32 = 31752;
const KALIS: i32 = 30759;
const MATILD: i32 = 30738;
const CORNERSTONE: i32 = 31748;
const FALLEN_UNICORN: i32 = 31746;
const PURE_UNICORN: i32 = 31747;
// Monsters
const RESTRAINER_OF_GLORY: i32 = 27317;
// Items
const VIRGIL_LETTER: i32 = 7677;
const GOLDEN_HAIR: i32 = 7590;
const SORCERY_INGREDIENT: i32 = 7596;
const ORB_OF_BINDING: i32 = 7595;
const CARADINE_LETTER: i32 = 7678;

pub struct Q00242PossessorOfAPreciousSoul2 {
    unicorn: AtomicBool,
}

impl Q00242PossessorOfAPreciousSoul2 {
    pub fn new() -> Self {
        Self { unicorn: AtomicBool::new(false) }
    }
}

impl Default for Q00242PossessorOfAPreciousSoul2 {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestScript for Q00242PossessorOfAPreciousSoul2 {
    fn id(&self) -> i32 {
        242
    }
    fn name(&self) -> &'static str {
        "Q00242_PossessorOfAPreciousSoul2"
    }
    fn description(&self) -> &'static str {
        "Possessor of a Precious Soul - 2"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00242_PossessorOfAPreciousSoul2"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VIRGIL]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VIRGIL, KASSANDRA, OGMAR, MYSTERIOUS_KNIGHT, ANGEL_CORPSE, KALIS, MATILD, CORNERSTONE, FALLEN_UNICORN, PURE_UNICORN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[RESTRAINER_OF_GLORY]
    }
    fn quest_items(&self) -> &[i32] {
        &[GOLDEN_HAIR, SORCERY_INGREDIENT, ORB_OF_BINDING]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31743-05.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31744-02.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "31751-02.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    ctx.set_var("angel", "0");
                }
            }
            "30759-02.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "30759-05.htm" => {
                if ctx.has_quest_items(&[SORCERY_INGREDIENT]) {
                    ctx.set_var("cornerstone", "0");
                    ctx.set_cond(9, true);
                    ctx.take_items(GOLDEN_HAIR, -1);
                    ctx.take_items(SORCERY_INGREDIENT, -1);
                } else {
                    ctx.set_cond(7, false);
                    htmltext = "30759-02.htm".into();
                }
            }
            "30738-02.htm" => {
                if ctx.is_cond(7) && !ctx.has_quest_items(&[SORCERY_INGREDIENT]) {
                    ctx.set_cond(8, true);
                    ctx.give_items(SORCERY_INGREDIENT, 1);
                }
            }
            "31748-03.htm" => {
                if !ctx.has_quest_items(&[ORB_OF_BINDING]) {
                    return None;
                }
                let npc = ctx.npc;
                ctx.npc_do_die_self(npc);
                let cornerstones = ctx.get_int("cornerstone") + 1;
                if cornerstones == 4 {
                    // The last one takes whatever is left, which is how retail clears a surplus.
                    ctx.take_items(ORB_OF_BINDING, -1);
                    ctx.unset("cornerstone");
                    ctx.set_cond(10, true);
                } else {
                    ctx.take_items(ORB_OF_BINDING, 1);
                    ctx.set_var("cornerstone", cornerstones.to_string());
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "spu" => {
                ctx.add_spawn(PURE_UNICORN, 85884, -76588, -3470, 0, false, 0);
            }
            "dspu" => {
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.delete_npc_oid(npc);
                ctx.start_script_timer("sfu", 2000, 0, player, false);
            }
            "sfu" => {
                ctx.add_spawn(FALLEN_UNICORN, 85884, -76588, -3470, 0, false, 0);
            }
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                if ctx.has_quest_items(&[VIRGIL_LETTER]) {
                    if !ctx.is_subclass_active() || ctx.player_level() < 60 {
                        htmltext = "31742-02.htm".into();
                    } else {
                        ctx.start_quest();
                        ctx.take_items(VIRGIL_LETTER, 1);
                        htmltext = "31742-03.htm".into();
                    }
                }
            }
            state::STARTED => {
                if !ctx.is_subclass_active() {
                    return Some(htmltext);
                }
                let cond = ctx.cond();
                match ctx.npc_id {
                    VIRGIL => {
                        if cond == 1 {
                            htmltext = "31742-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "31742-05.htm".into();
                        }
                    }
                    KASSANDRA => {
                        if cond == 1 {
                            htmltext = "31743-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "31743-06.htm".into();
                        } else if cond == 11 {
                            htmltext = "31743-07.htm".into();
                            ctx.give_items(CARADINE_LETTER, 1);
                            ctx.add_exp_and_sp(455764, 0);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    OGMAR => {
                        if cond == 2 {
                            htmltext = "31744-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "31744-03.htm".into();
                        }
                    }
                    MYSTERIOUS_KNIGHT => {
                        if cond == 3 {
                            htmltext = "31751-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "31751-03.htm".into();
                        } else if cond == 5 {
                            if ctx.has_quest_items(&[GOLDEN_HAIR]) {
                                htmltext = "31751-04.htm".into();
                                ctx.set_cond(6, true);
                            } else {
                                htmltext = "31751-03.htm".into();
                                ctx.set_cond(4, false);
                            }
                        } else if cond == 6 {
                            htmltext = "31751-05.htm".into();
                        }
                    }
                    ANGEL_CORPSE => {
                        if cond == 4 {
                            let npc = ctx.npc;
                            ctx.npc_do_die_self(npc);
                            let hair = ctx.get_int("angel") + 1;
                            if hair == 4 {
                                htmltext = "31752-02.htm".into();
                                ctx.unset("angel");
                                ctx.set_cond(5, true);
                                ctx.give_items(GOLDEN_HAIR, 1);
                            } else {
                                ctx.set_var("angel", hair.to_string());
                                htmltext = "31752-01.htm".into();
                            }
                        } else if cond == 5 {
                            htmltext = "31752-01.htm".into();
                        }
                    }
                    KALIS => {
                        if cond == 6 {
                            htmltext = "30759-01.htm".into();
                        } else if cond == 7 {
                            htmltext = "30759-03.htm".into();
                        } else if cond == 8 {
                            if ctx.has_quest_items(&[SORCERY_INGREDIENT]) {
                                htmltext = "30759-04.htm".into();
                            } else {
                                htmltext = "30759-03.htm".into();
                                ctx.set_cond(7, false);
                            }
                        } else if cond == 9 {
                            htmltext = "30759-06.htm".into();
                        }
                    }
                    MATILD => {
                        if cond == 7 {
                            htmltext = "30738-01.htm".into();
                        } else if cond == 8 {
                            htmltext = "30738-03.htm".into();
                        }
                    }
                    CORNERSTONE => {
                        if cond == 9 {
                            htmltext = if ctx.has_quest_items(&[ORB_OF_BINDING]) {
                                "31748-02.htm"
                            } else {
                                "31748-01.htm"
                            }
                            .into();
                        }
                    }
                    FALLEN_UNICORN => {
                        if cond == 9 {
                            htmltext = "31746-01.htm".into();
                        } else if cond == 10 {
                            // Global variable check to prevent multiple spawns
                            if !self.unicorn.swap(true, Ordering::Relaxed) {
                                let (npc, player) = (ctx.npc, ctx.player);
                                ctx.delete_npc_oid(npc); // Despawn fallen unicorn
                                // CT_0 binds the timer to the unicorn it has just
                                // deleted, and it fires anyway; here a timer whose
                                // NPC is gone is dropped, so it is left unbound
                                // ("spu" does not use the NPC).
                                ctx.start_script_timer("spu", 3000, 0, player, false);
                            }
                            htmltext = "31746-02.htm".into();
                        }
                    }
                    PURE_UNICORN => {
                        if cond == 10 {
                            ctx.set_cond(11, true);
                            // Global variable check to prevent multiple spawns
                            if self.unicorn.swap(false, Ordering::Relaxed) {
                                let (npc, player) = (ctx.npc, ctx.player);
                                ctx.start_script_timer("dspu", 3000, npc, player, false);
                            }
                            htmltext = "31747-01.htm".into();
                        } else if cond == 11 {
                            htmltext = "31747-02.htm".into();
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

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // One orb every kill with no limit, given to a nearby party member at random rather than to the killer.
        let Some(member) = ctx.random_party_member_cond(9) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_subclass_active() {
            return;
        }
        ctx.give_items(ORB_OF_BINDING, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}
