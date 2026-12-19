//! An Aged Ex-Adventurer (652) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00652_AnAgedExAdventurer/Q00652_AnAgedExAdventurer.java`.
//!
//! Reference port for script timers, script-owned spawns and script-level
//! state (see `docs/pure-interlude/quest_port_brief.md`):
//!
//! - the constructor's `addSpawn(TANTAN, …)` is [`QuestScript::on_load`]
//!   (Tantan has no entry in the spawn data);
//! - accepting walks Tantan off (`setIntentionMoveTo`) and arms
//!   `startScriptTimer("apparition_npc", 6000, npc, player)`, whose
//!   `onTimerEvent` deletes him and respawns him at another of five spots;
//! - Java's `private int _currentPosition` field (shared by all players) is
//!   an `AtomicUsize` on the script struct — scripts are `Send + Sync`
//!   singletons, so any mutable script field becomes an atomic / `Mutex`.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const TANTAN: i32 = 32012;
const SARA: i32 = 30180;

// Item
const SOULSHOT_C: i32 = 1464;

// Reward
const ENCHANT_ARMOR_D: i32 = 956;

/// Table of possible spawns `(x, y, z, heading)`.
const SPAWNS: [(i32, i32, i32, i32); 5] = [
    (78355, -1325, -3659, 0),
    (79890, -6132, -2922, 0),
    (90012, -7217, -3085, 0),
    (94500, -10129, -3290, 0),
    (96534, -1237, -3677, 0),
];

pub struct Q00652AnAgedExAdventurer {
    /// Java `_currentPosition`.
    current_position: AtomicUsize,
}

impl Q00652AnAgedExAdventurer {
    pub fn new() -> Self {
        Self {
            current_position: AtomicUsize::new(0),
        }
    }
}

impl Default for Q00652AnAgedExAdventurer {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestScript for Q00652AnAgedExAdventurer {
    fn id(&self) -> i32 {
        652
    }

    fn name(&self) -> &'static str {
        "Q00652_AnAgedExAdventurer"
    }

    fn description(&self) -> &'static str {
        "An Aged Ex-Adventurer"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00652_AnAgedExAdventurer"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TANTAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TANTAN, SARA]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        ctx.add_spawn(TANTAN, 78355, -1325, -3659, 0, false, 0);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "32012-02.htm" {
            if ctx.quest_items_count(SOULSHOT_C) >= 100 {
                ctx.start_quest();
                ctx.take_items(SOULSHOT_C, 100);
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.npc_move_to(npc, 85326, 7869, -3620);
                ctx.start_script_timer("apparition_npc", 6000, npc, player, false);
            } else {
                htmltext = "32012-02a.htm".into();
                ctx.exit_quest(true, false);
            }
        }

        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if event == "apparition_npc" {
            // Loop to avoid spawning at the same place.
            let mut chance = ctx.roll(5) as usize;
            while chance == self.current_position.load(Ordering::Relaxed) {
                chance = ctx.roll(5) as usize;
            }

            // Register new position.
            self.current_position.store(chance, Ordering::Relaxed);

            ctx.delete_npc();
            let (x, y, z, heading) = SPAWNS[chance];
            ctx.add_spawn(TANTAN, x, y, z, heading, false, 0);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 46 {
                    "32012-00.htm"
                } else {
                    "32012-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                SARA => {
                    if ctx.roll(100) < 50 {
                        htmltext = "30180-01.htm".into();
                        ctx.give_adena(5026, true);
                        ctx.give_items(ENCHANT_ARMOR_D, 1);
                    } else {
                        htmltext = "30180-02.htm".into();
                        ctx.give_adena(10000, true);
                    }
                    ctx.exit_quest(true, true);
                }
                TANTAN => htmltext = "32012-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }

        Some(htmltext)
    }
}
