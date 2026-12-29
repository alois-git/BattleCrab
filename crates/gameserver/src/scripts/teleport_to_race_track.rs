//! The teleports to the Monster Race Track and back. Twelve gatekeepers send players there
//! for free, and the Race Track Manager (30995) sends them back to where they came from.
//!
//! The character variable `MONSTER_RETURN` remembers the gatekeeper's NPC id. The buttons
//! call this script by name, so it never shows in the quest window.

use crate::game_loop::quests::{QuestCtx, QuestScript};

/// The Race Track Manager at the arena, who sends players back.
const RACE_MANAGER: i32 = 30995;
/// Where every gatekeeper drops the player off.
const RACE_TRACK_TELEPORT: (i32, i32, i32) = (12661, 181687, -3540);
const MONSTER_RETURN: &str = "MONSTER_RETURN";
/// Trisha in Dion, used when it is not known where the player came from.
const DEFAULT_RETURN: i32 = 30059;

/// Where the player returns to, by the NPC id of the gatekeeper. These are the towns, not
/// the positions of the gatekeepers.
const TELEPORTER_LOCATIONS: &[(i32, (i32, i32, i32))] = &[
    (30320, (-80826, 149775, -3043)), // Richlin
    (30256, (-12672, 122776, -3116)), // Bella
    (30059, (15670, 142983, -2705)),  // Trisha
    (30080, (83400, 147943, -3404)),  // Clarissa
    (30899, (111409, 219364, -3545)), // Flauen
    (30177, (82956, 53162, -1495)),   // Valentina
    (30848, (146331, 25762, -2018)),  // Elisa
    (30233, (116819, 76994, -2714)),  // Esmeralda
    (31320, (43835, -47749, -792)),   // Ilyana
    (31275, (147930, -55281, -2728)), // Tatiana
    (31964, (87386, -143246, -1293)), // Bilia
    (31210, (12882, 181053, -3560)),  // Race Track Gatekeeper
];

/// The talk/start npc list: every gatekeeper plus the manager.
const TALK_NPCS: &[i32] = &[
    RACE_MANAGER,
    30320,
    30256,
    30059,
    30080,
    30899,
    30177,
    30848,
    30233,
    31320,
    31275,
    31964,
    31210,
];

fn return_location(npc_id: i32) -> Option<(i32, i32, i32)> {
    TELEPORTER_LOCATIONS
        .iter()
        .find(|(id, _)| *id == npc_id)
        .map(|(_, loc)| *loc)
}

pub struct TeleportToRaceTrack;

impl QuestScript for TeleportToRaceTrack {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "TeleportToRaceTrack"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/TeleportToRaceTrack"
    }
    fn start_npcs(&self) -> &[i32] {
        TALK_NPCS
    }
    fn talk_npcs(&self) -> &[i32] {
        TALK_NPCS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// The gatekeepers' `TELEPORT` link: to the track, remembering who
    /// sent the player; the race manager sends them back (Dion by default).
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !event.eq_ignore_ascii_case("TELEPORT") {
            return None;
        }
        if ctx.npc_id == RACE_MANAGER {
            // A stored value of 30000 or less is not an NPC id. The player then goes to
            // Dion.
            let return_id = ctx.player_var_int(MONSTER_RETURN, -1);
            if return_id > 30000 {
                // An unknown gatekeeper also leads to Dion.
                let loc = return_location(return_id).unwrap_or_else(|| {
                    return_location(DEFAULT_RETURN).expect("Trisha is in TELEPORTER_LOCATIONS")
                });
                ctx.teleport_to(loc.0, loc.1, loc.2);
                ctx.unset_player_var(MONSTER_RETURN);
            } else if let Some(loc) = return_location(DEFAULT_RETURN) {
                ctx.teleport_to(loc.0, loc.1, loc.2);
            }
        } else {
            ctx.teleport_to(
                RACE_TRACK_TELEPORT.0,
                RACE_TRACK_TELEPORT.1,
                RACE_TRACK_TELEPORT.2,
            );
            ctx.set_player_var_int(MONSTER_RETURN, ctx.npc_id);
        }
        // The teleport closes the window, so there is no page.
        None
    }
}
