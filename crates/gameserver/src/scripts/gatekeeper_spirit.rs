//! CT_0 `ai/others/GatekeeperSpirit`: the spirit gatekeepers of the
//! Disciple's Necropolis. During the seal validation, the winners who hold
//! the Seal of Avarice go to their side's raid boss (Anakim for Dusk,
//! Lilith for Dawn); ten seconds after the boss falls, an exit gatekeeper
//! appears beside it for fifteen minutes.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::seven_signs::{Cabal, Seal};

const GATEKEEPER_SPIRIT_ENTER: i32 = 31111;
const GATEKEEPER_SPIRIT_EXIT: i32 = 31112;
const LILITH: i32 = 25283;
const ANAKIM: i32 = 25286;
const GATEKEEPERS: [i32; 2] = [GATEKEEPER_SPIRIT_ENTER, GATEKEEPER_SPIRIT_EXIT];

const SPAWN_LILITH_GATEKEEPER: (i32, i32, i32) = (184410, -10111, -5488);
const SPAWN_ANAKIM_GATEKEEPER: (i32, i32, i32) = (184410, -13102, -5488);
const TELEPORT_DUSK: (i32, i32, i32) = (184464, -13104, -5504);
const TELEPORT_DAWN: (i32, i32, i32) = (184448, -10112, -5504);
const EXIT: (i32, i32, i32) = (182960, -11904, -4897);
const EXIT_GATEKEEPER_DELAY_MS: u64 = 10_000;
const EXIT_GATEKEEPER_STAY_MS: u64 = 900_000;

pub struct GatekeeperSpirit;

impl QuestScript for GatekeeperSpirit {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "GatekeeperSpirit"
    }

    fn html_dir(&self) -> &'static str {
        "ai/others/GatekeeperSpirit"
    }

    fn start_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn talk_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn first_talk_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn kill_npcs(&self) -> &[i32] {
        &[LILITH, ANAKIM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "ENTER" => {
                let state = &ctx.world.seven_signs;
                let player_cabal = state.player_cabal(ctx.player);
                let avarice_owner = state.seal_owner(Seal::Avarice);
                let winner = state.leading_cabal();
                let welcome = state.is_seal_validation()
                    && winner != Cabal::None
                    && player_cabal == winner
                    && avarice_owner == winner;
                if !welcome {
                    return Some("31111-no.html".into());
                }
                let (x, y, z) = if winner == Cabal::Dusk {
                    TELEPORT_DUSK
                } else {
                    TELEPORT_DAWN
                };
                ctx.teleport_to(x, y, z);
                None
            }
            "EXIT" => {
                let (x, y, z) = EXIT;
                ctx.teleport_to_scattered(x, y, z);
                None
            }
            _ => None,
        }
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let (x, y, z) = match name {
            "ANAKIM" => SPAWN_ANAKIM_GATEKEEPER,
            "LILITH" => SPAWN_LILITH_GATEKEEPER,
            _ => return,
        };
        ctx.add_spawn(
            GATEKEEPER_SPIRIT_EXIT,
            x,
            y,
            z,
            0,
            false,
            EXIT_GATEKEEPER_STAY_MS,
        );
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let timer = match ctx.npc_id {
            ANAKIM => "ANAKIM",
            LILITH => "LILITH",
            _ => return,
        };
        let (npc, player) = (ctx.npc, ctx.player);
        ctx.start_script_timer(timer, EXIT_GATEKEEPER_DELAY_MS, npc, player, false);
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{}.html", ctx.npc_id))
    }
}
