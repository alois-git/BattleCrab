//! Cruma Tower entrance — CT_0 port of
//! `dist/game/data/scripts/ai/areas/CrumaTower/CrumaTower.java`.
//!
//! Mozella lets players of level 55 or lower into the tower.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const MOZELLA: i32 = 30483;
const TELEPORT_LOC1: (i32, i32, i32) = (17776, 113968, -11671);
const TELEPORT_LOC2: (i32, i32, i32) = (17680, 113968, -11671);
const MAX_LEVEL: i32 = 55;

pub struct CrumaTower;

impl QuestScript for CrumaTower {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CrumaTower"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/CrumaTower"
    }
    fn start_npcs(&self) -> &[i32] {
        &[MOZELLA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[MOZELLA]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[MOZELLA]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{MOZELLA}.html"))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event != "ENTER" {
            return None;
        }
        if ctx.player_level() > MAX_LEVEL {
            // Characters who are level 56 and above cannot enter.
            return Some("30483-1.html".to_string());
        }
        let (x, y, z) = if ctx.roll_bool() { TELEPORT_LOC1 } else { TELEPORT_LOC2 };
        ctx.teleport_to(x, y, z);
        None
    }
}
