//! Runaway Youth (651) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00651_RunawayYouth/Q00651_RunawayYouth.java`.
//!
//! Ivan runs off on an escape scroll and reappears at another of 3
//! spots; Java's `_currentPosition` field (shared by all players) is a
//! static atomic here.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

use std::sync::atomic::{AtomicUsize, Ordering};

// NPCs
const IVAN: i32 = 32014;
const BATIDAE: i32 = 31989;
// Item
const SCROLL_OF_ESCAPE: i32 = 736;
const ESCAPE_SKILL: i32 = 2013;
const ESCAPE_HIT_TIME_MS: i32 = 3500;
const APPARITION_DELAY_MS: u64 = 4000;
const MIN_LEVEL: i32 = 26;
/// Where IVAN can reappear `(x, y, z, heading)`; the first is the
/// load-time spawn.
const SPAWNS: [(i32, i32, i32, i32); 3] = [
    (118600, -161235, -1119, 0),
    (108380, -150268, -2376, 0),
    (123254, -148126, -3425, 0),
];
/// Java `_currentPosition`.
static CURRENT_POSITION: AtomicUsize = AtomicUsize::new(0);

pub struct Q00651RunawayYouth;

impl QuestScript for Q00651RunawayYouth {
    fn id(&self) -> i32 {
        651
    }

    fn name(&self) -> &'static str {
        "Q00651_RunawayYouth"
    }

    fn description(&self) -> &'static str {
        "Runaway Youth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00651_RunawayYouth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[IVAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[IVAN, BATIDAE]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        let (x, y, z, heading) = SPAWNS[0];
        ctx.add_spawn(IVAN, x, y, z, heading, false, 0);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32014-04.htm" {
            if ctx.has_quest_items(&[SCROLL_OF_ESCAPE]) {
                ctx.start_quest();
                ctx.take_items(SCROLL_OF_ESCAPE, 1);
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.broadcast_npc_self_cast(npc, ESCAPE_SKILL, 1, ESCAPE_HIT_TIME_MS);
                ctx.start_script_timer("apparition_npc", APPARITION_DELAY_MS, npc, player, false);
                htmltext = "32014-03.htm".into();
            } else {
                
                ctx.exit_quest(true, false);
            }
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if event == "apparition_npc" {
            // Never the same spot twice in a row.
            let mut chance = ctx.roll(3) as usize;
            while chance == CURRENT_POSITION.load(Ordering::Relaxed) {
                chance = ctx.roll(3) as usize;
            }
            CURRENT_POSITION.store(chance, Ordering::Relaxed);
            ctx.delete_npc();
            let (x, y, z, heading) = SPAWNS[chance];
            ctx.add_spawn(IVAN, x, y, z, heading, false, 0);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "32014-01.htm" } else { "32014-02.htm" }.into(),
            state::STARTED => match ctx.npc_id {
                BATIDAE => {
                    htmltext = "31989-01.htm".into();
                    ctx.give_adena(2883, true);
                    ctx.exit_quest(true, true);
                }
                IVAN => htmltext = "32014-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}
