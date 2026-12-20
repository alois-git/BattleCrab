//! In the Dimensional Rift (635) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00635_IntoTheDimensionalRift/Q00635_IntoTheDimensionalRift.java`.
//!
//! The gatekeepers send a player holding Dimension Fragments to the rift's
//! waiting room; the rift guides send them back to the necropolis they came
//! from.
//!
//! Kept CT_0 quirks:
//! - The way back reads `COORD[id]` with `id` = gatekeeper id − 31493 (1–15)
//!   over a 14-row table: each player returns to the necropolis *after* theirs,
//!   and the last two gatekeepers' players are not sent back at all (Java
//!   throws there; the port does nothing, like the aborted call).
//! - Java answers `TELEPORT` by sending the word "TELEPORT" as a chat message;
//!   the port sends nothing.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// Item
const DIMENSION_FRAGMENT: i32 = 7079;
const MIN_LEVEL: i32 = 20;
/// More started quests than this and the gatekeeper refuses.
const MAX_QUEST: usize = 23;
const WAITING_ROOM: (i32, i32, i32) = (-114790, -180576, -6781);
/// The necropolises and catacombs, in Java's order.
const COORD: [(i32, i32, i32); 14] = [
    (-41572, 209731, -5087),  // Necropolis of Sacrifice
    (-52872, -250283, -7908), // Catacomb of the Heretic
    (45256, 123906, -5411),   // Pilgrim's Necropolis
    (46192, 170290, -4981),   // Catacomb of the Branded
    (111273, 174015, -5437),  // Necropolis of Worship
    (-20604, -250789, -8165), // Catacomb of Apostate
    (-21726, 77385, -5171),   // Patriot's Necropolis
    (140405, 79679, -5427),   // Catacomb of the Witch
    (-52366, 79097, -4741),   // Necropolis of Devotion
    (118311, 132797, -4829),  // Necropolis of Martyrdom
    (172185, -17602, -4901),  // Disciple's Necropolis
    (83000, 209213, -5439),   // Saint's Necropolis
    (-19500, 13508, -4901),   // Catacomb of Dark Omens
    (113865, 84543, -6541),   // Catacomb of the Forbidden Path
];
const fn id_range<const N: usize>(first: i32) -> [i32; N] {
    let mut ids = [0; N];
    let mut i = 0;
    while i < N {
        ids[i] = first + i as i32;
        i += 1;
    }
    ids
}
/// The gatekeepers 31494–31508.
const GATEKEEPERS: [i32; 15] = id_range(31494);
/// The gatekeepers and the rift guides 31488–31494.
const TALK_NPCS: [i32; 22] = {
    let mut ids = [0; 22];
    let mut i = 0;
    while i < 15 {
        ids[i] = GATEKEEPERS[i];
        i += 1;
    }
    while i < 22 {
        ids[i] = 31488 + (i as i32 - 15);
        i += 1;
    }
    ids
};

pub struct Q00635IntoTheDimensionalRift;

impl QuestScript for Q00635IntoTheDimensionalRift {
    fn id(&self) -> i32 {
        635
    }

    fn name(&self) -> &'static str {
        "Q00635_IntoTheDimensionalRift"
    }

    fn description(&self) -> &'static str {
        "In the Dimensional Rift"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00635_IntoTheDimensionalRift"
    }

    fn start_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn talk_npcs(&self) -> &[i32] {
        &TALK_NPCS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = Some(event.to_string());
        if !ctx.has_qs() {
            return htmltext;
        }
        let id = ctx.get_int("id");
        let count = ctx.get_int("count");
        if event == "TELEPORT" {
            if id > 0 {
                htmltext = if count > 0 { Some("5a.htm".into()) } else { None };
                ctx.set_var("count", (count + 1).to_string());
                ctx.set_state(state::STARTED);
                ctx.set_cond(1, false);
                let (x, y, z) = WAITING_ROOM;
                ctx.teleport_to(x, y, z);
            } else {
                htmltext = Some("What are you trying to do?".into());
                ctx.exit_quest(true, false);
            }
        } else if event == "6.htm" && ctx.is_started() {
            ctx.exit_quest(true, false);
        }
        htmltext
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let id = ctx.get_int("id");
        if GATEKEEPERS.contains(&npc_id) {
            if ctx.player_level() < MIN_LEVEL {
                ctx.exit_quest(true, false);
                htmltext = "1.htm".into();
            } else if ctx.active_quest_count() > MAX_QUEST {
                ctx.exit_quest(true, false);
                htmltext = "1a.htm".into();
            } else if ctx.quest_items_count(DIMENSION_FRAGMENT) <= 0 {
                htmltext = "3.htm".into();
            } else {
                ctx.set_state(state::CREATED);
                ctx.set_var("id", (npc_id - 31493).to_string());
                htmltext = "4.htm".into();
            }
        } else if ctx.is_started() {
            if id > 0 {
                let &(x, y, z) = COORD.get(id as usize)?;
                ctx.teleport_to(x, y, z);
                ctx.unset("cond");
                ctx.set_state(state::CREATED);
                htmltext = "7.htm".into();
            } else {
                htmltext = "Where?".into();
                ctx.exit_quest(true, false);
            }
        }
        Some(htmltext)
    }
}
