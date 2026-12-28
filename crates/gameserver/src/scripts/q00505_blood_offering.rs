//! Blood Offering (505) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00505_BloodOffering/Q00505_BloodOffering.java`.
//!
//! The Seven Signs teleport service: the festival guides send the player to
//! the Dimensional Rift entrance (and into Q635), and the rift posts back to
//! the player's cabal's oracle. CT_0's witches also send players to the
//! oracle of the other side, which C4 witches do not.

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
const RIFTPOST: [i32; 6] = [31488, 31489, 31490, 31491, 31492, 31493];

/// Every NPC Java registers with `addStartNpc` / `addTalkId`.
const ALL_NPCS: [i32; 80] = {
    let mut all = [0; 80];
    let mut n = 0;
    let groups: [&[i32]; 6] = [&TOWN_DAWN, &TOWN_DUSK, &DIM_GK, &GK_ZIGGURAT, &FESTIVALGUIDE, &RIFTPOST];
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
        if RIFTPOST.contains(&npc_id) {
            use crate::model::seven_signs::Cabal;
            if ctx.world.seven_signs.is_seal_validation() {
                return Some("riftpost-2.htm".into());
            }
            let oracle = match ctx.world.seven_signs.player_cabal(ctx.player) {
                Cabal::Dawn => (-80157, 111344, -4901),
                Cabal::Dusk => (-81261, 86531, -5157),
                Cabal::None => return Some("riftpost-2.htm".into()),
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
