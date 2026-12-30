//! The town priests' list of hunting grounds, for the members of their side. During the seal
//! validation only the winners get a list, and it is cheaper.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::seven_signs::Cabal;

const PRIESTS: [i32; 22] = [
    31078, 31079, 31080, 31081, 31082, 31083, 31084, 31085, 31086, 31087, 31088, 31089, 31090,
    31091, 31168, 31169, 31692, 31693, 31694, 31695, 31997, 31998,
];
const DAWN_PRIESTS: [i32; 11] = [
    31078, 31079, 31080, 31081, 31082, 31083, 31084, 31168, 31692, 31694, 31997,
];

pub struct HuntingGroundsTeleport;

impl QuestScript for HuntingGroundsTeleport {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "HuntingGroundsTeleport"
    }

    fn html_dir(&self) -> &'static str {
        "ai/others/HuntingGroundsTeleport"
    }

    fn start_npcs(&self) -> &[i32] {
        &PRIESTS
    }

    fn talk_npcs(&self) -> &[i32] {
        &PRIESTS
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let state = &ctx.world.seven_signs;
        let player_cabal = state.player_cabal(ctx.player);
        let is_dawn_priest = DAWN_PRIESTS.contains(&ctx.npc_id);
        let is_seal_validation = state.is_seal_validation();
        let welcome_side = if is_seal_validation {
            state.leading_cabal()
        } else if is_dawn_priest {
            Cabal::Dawn
        } else {
            Cabal::Dusk
        };
        if player_cabal == Cabal::None || player_cabal != welcome_side {
            let refusal = if is_dawn_priest {
                "dawn_tele-no.htm"
            } else {
                "dusk_tele-no.htm"
            };
            return Some(refusal.into());
        }
        let town = match ctx.npc_id {
            31078 | 31085 => "gludin",
            31079 | 31086 => "gludio",
            31080 | 31087 => "dion",
            31081 | 31088 => "giran",
            31082 | 31089 => "heine",
            31083 | 31090 => "oren",
            31084 | 31091 => "aden",
            31168 | 31169 => "hw",
            31692 | 31693 => "goddard",
            31694 | 31695 => "rune",
            31997 | 31998 => "schuttgart",
            _ => return Some(String::new()),
        };
        let list = if is_seal_validation { "low" } else { "hg" };
        Some(format!("{list}_{town}.htm"))
    }
}
