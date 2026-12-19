//! Blood Offering (505) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00505_BloodOffering/Q00505_BloodOffering.java`.
//!
//! The Seven Signs teleport service: the festival guides send the player to
//! the Dimensional Rift entrance (and into Q635), the festival witches to
//! their oracle rooms, and the rift posts back to the player's cabal's
//! oracle.

use crate::game_loop::quests::{QuestCtx, QuestScript};

// NPCs
const TOWN_DAWN: [i32; 11] = [31078, 31079, 31080, 31081, 31083, 31084, 31082, 31692, 31694, 31997, 31168];
const TOWN_DUSK: [i32; 11] = [31085, 31086, 31087, 31088, 31090, 31091, 31089, 31693, 31695, 31998, 31169];
const DIM_GK: [i32; 14] = [
    31494, 31495, 31496, 31497, 31498, 31499, 31500, 31501, 31502, 31503, 31504, 31505, 31506, 31507,
];
const GK_ZIGGURAT: [i32; 28] = [
    31095, 31096, 31097, 31098, 31099, 31100, 31101, 31102, 31103, 31104, 31105, 31106, 31107, 31108, 31109,
    31110, 31114, 31115, 31116, 31117, 31118, 31119, 31120, 31121, 31122, 31123, 31124, 31125,
];
const FESTIVALGUIDE: [i32; 10] = [31127, 31128, 31129, 31130, 31131, 31137, 31138, 31139, 31140, 31141];
const FESTIVALWITCH: [i32; 10] = [31132, 31133, 31134, 31135, 31136, 31142, 31143, 31144, 31145, 31146];
const RIFTPOST: [i32; 6] = [31488, 31489, 31490, 31491, 31492, 31493];

/// Every NPC Java registers with `addStartNpc` / `addTalkId`.
const ALL_NPCS: [i32; 90] = {
    let mut all = [0; 90];
    let mut n = 0;
    let groups: [&[i32]; 7] = [&TOWN_DAWN, &TOWN_DUSK, &DIM_GK, &GK_ZIGGURAT, &FESTIVALGUIDE, &FESTIVALWITCH, &RIFTPOST];
    let mut g = 0;
    while g < groups.len() {
        let mut i = 0;
        while i < groups[g].len() {
            all[n] = groups[g][i];
            n += 1;
            i += 1;
        }
        g += 1;
    }
    all
};

const Q635: &str = "Q00635_IntoTheDimensionalRift";

/// Each festival witch's oracle room.
const WITCH_ROOMS: [(i32, (i32, i32, i32)); 10] = [
    (31132, (-80204, 87056, -5154)),
    (31133, (-77198, 87678, -5182)),
    (31134, (-76183, 87135, -5179)),
    (31135, (-76945, 86602, 5153)),
    (31136, (-79970, 85997, -5154)),
    (31142, (-79182, 111893, -4898)),
    (31143, (-76176, 112505, -4899)),
    (31144, (-75198, 111969, -4898)),
    (31145, (-75920, 111435, -4900)),
    (31146, (-78928, 110825, -4926)),
];

/// The player's Seven Signs side.
#[allow(dead_code, reason = "Dawn and Dusk come once the Seven Signs exist")]
enum Cabal {
    Null,
    Dawn,
    Dusk,
}

/// What the quest reads from the Seven Signs.
/// TODO(seven-signs): CT_0 `SevenSigns.isSealValidationPeriod()` and
/// `getPlayerCabal(objectId)`. Until the Seven Signs exist nobody has a
/// cabal, so the rift posts always answer `riftpost-2.htm`.
mod seven_signs {
    pub fn is_seal_validation_period() -> bool {
        false
    }

    pub fn player_cabal(_player: i32) -> super::Cabal {
        super::Cabal::Null
    }
}

pub struct Q00505BloodOffering;

impl QuestScript for Q00505BloodOffering {
    fn id(&self) -> i32 {
        505
    }

    fn name(&self) -> &'static str {
        "Q00505_BloodOffering"
    }

    fn description(&self) -> &'static str {
        "Blood Offering"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00505_BloodOffering"
    }

    fn start_npcs(&self) -> &[i32] {
        &ALL_NPCS
    }

    fn talk_npcs(&self) -> &[i32] {
        &ALL_NPCS
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;

        if FESTIVALGUIDE.contains(&npc_id) {
            ctx.teleport_to(-114796, -179334, -6752);
            ctx.start_other_quest_at_cond(Q635, 1);
            ctx.exit_quest(true, true);
            return Some("guide.htm".into());
        }
        if let Some(&(_, (x, y, z))) = WITCH_ROOMS.iter().find(|(witch, _)| *witch == npc_id) {
            ctx.teleport_to(x, y, z);
            return Some("witch.htm".into());
        }
        if RIFTPOST.contains(&npc_id) {
            if seven_signs::is_seal_validation_period() {
                return Some("riftpost-2.htm".into());
            }
            let oracle = match seven_signs::player_cabal(ctx.player) {
                Cabal::Dawn => (-80157, 111344, -4901),
                Cabal::Dusk => (-81261, 86531, -5157),
                Cabal::Null => return Some("riftpost-2.htm".into()),
            };
            ctx.set_state(crate::model::quest::state::STARTED);
            ctx.set_cond(1, false);
            ctx.teleport_to(oracle.0, oracle.1, oracle.2);
            ctx.unset_other_quest_var(Q635, "cond");
            return Some("riftpost-1.htm".into());
        }
        Some(htmltext)
    }
}
