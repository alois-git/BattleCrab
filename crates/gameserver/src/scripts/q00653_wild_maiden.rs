//! Wild Maiden (653) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00653_WildMaiden/Q00653_WildMaiden.java`.
//!
//! Suki runs off on an escape scroll and reappears at another of 4
//! spots; Java's `_currentPosition` field (shared by all players) is a
//! static atomic here.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

use std::sync::atomic::{AtomicUsize, Ordering};

// NPCs
const SUKI: i32 = 32013;
const GALIBREDO: i32 = 30181;
// Item
const SCROLL_OF_ESCAPE: i32 = 736;
const ESCAPE_SKILL: i32 = 2013;
const ESCAPE_HIT_TIME_MS: i32 = 3500;
const APPARITION_DELAY_MS: u64 = 4000;
const MIN_LEVEL: i32 = 36;
/// Where SUKI can reappear `(x, y, z, heading)`; the first is the
/// load-time spawn.
const SPAWNS: [(i32, i32, i32, i32); 4] = [
    (66578, 72351, -3731, 0),
    (77189, 73610, -3708, 2555),
    (71809, 67377, -3675, 29130),
    (69166, 88825, -3447, 43886),
];
/// Java `_currentPosition`.
static CURRENT_POSITION: AtomicUsize = AtomicUsize::new(0);

pub struct Q00653WildMaiden;

impl QuestScript for Q00653WildMaiden {
    fn id(&self) -> i32 {
        653
    }

    fn name(&self) -> &'static str {
        "Q00653_WildMaiden"
    }

    fn description(&self) -> &'static str {
        "Wild Maiden"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00653_WildMaiden"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SUKI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SUKI, GALIBREDO]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        let (x, y, z, heading) = SPAWNS[0];
        ctx.add_spawn(SUKI, x, y, z, heading, false, 0);
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32013-03.htm" {
            if ctx.has_quest_items(&[SCROLL_OF_ESCAPE]) {
                ctx.start_quest();
                ctx.take_items(SCROLL_OF_ESCAPE, 1);
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.broadcast_npc_self_cast(npc, ESCAPE_SKILL, 1, ESCAPE_HIT_TIME_MS);
                ctx.start_script_timer("apparition_npc", APPARITION_DELAY_MS, npc, player, false);
                
            } else {
                htmltext = "32013-03a.htm".into();
                ctx.exit_quest(true, false);
            }
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if event == "apparition_npc" {
            // Never the same spot twice in a row.
            let mut chance = ctx.roll(4) as usize;
            while chance == CURRENT_POSITION.load(Ordering::Relaxed) {
                chance = ctx.roll(4) as usize;
            }
            CURRENT_POSITION.store(chance, Ordering::Relaxed);
            ctx.delete_npc();
            let (x, y, z, heading) = SPAWNS[chance];
            ctx.add_spawn(SUKI, x, y, z, heading, false, 0);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "32013-01.htm" } else { "32013-02.htm" }.into(),
            state::STARTED => match ctx.npc_id {
                GALIBREDO => {
                    htmltext = "30181-01.htm".into();
                    ctx.give_adena(2553, true);
                    ctx.exit_quest(true, true);
                }
                SUKI => htmltext = "32013-04a.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}
