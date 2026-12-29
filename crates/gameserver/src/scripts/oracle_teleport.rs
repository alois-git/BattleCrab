//! Teleports between the towns, the Oracles and the Dimensional Rift.
//!
//! The town Priests of Dawn and Dusk send a player to their Oracle. The ziggurat
//! gatekeepers (for adena and a Dimensional Fragment) and the necropolis and catacomb
//! gatekeepers send players into the Dimensional Rift. The temple priests and rift posters
//! send them back to where they came from. For that, the script stores the teleporter's
//! index as `id`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;
use crate::network::server_packets::sm_ids;

const TOWN_DAWN: [i32; 11] = [
    31078, 31079, 31080, 31081, 31083, 31084, 31082, 31692, 31694, 31997, 31168,
];
const TOWN_DUSK: [i32; 11] = [
    31085, 31086, 31087, 31088, 31090, 31091, 31089, 31693, 31695, 31998, 31169,
];
const TEMPLE_PRIEST: [i32; 10] = [
    31127, 31128, 31129, 31130, 31131, 31137, 31138, 31139, 31140, 31141,
];
const RIFT_POSTERS: [i32; 6] = [31488, 31489, 31490, 31491, 31492, 31493];
const TELEPORTERS: [i32; 64] = [
    31078, 31079, 31080, 31081, 31082, 31083, 31084, 31692, 31694, 31997, 31168, 31085, 31086,
    31087, 31088, 31089, 31090, 31091, 31693, 31695, 31998, 31169, 31494, 31495, 31496, 31497,
    31498, 31499, 31500, 31501, 31502, 31503, 31504, 31505, 31506, 31507, 31095, 31096, 31097,
    31098, 31099, 31100, 31101, 31102, 31103, 31104, 31105, 31106, 31107, 31108, 31109, 31110,
    31114, 31115, 31116, 31117, 31118, 31119, 31120, 31121, 31122, 31123, 31124, 31125,
];
/// Where `Return` sends a player, by the teleporter index they left from.
const RETURN_LOCS: [(i32, i32, i32); 64] = [
    (-80555, 150337, -3040),
    (-13953, 121404, -2984),
    (16354, 142820, -2696),
    (83369, 149253, -3400),
    (111386, 220858, -3544),
    (83106, 53965, -1488),
    (146983, 26595, -2200),
    (148256, -55454, -2779),
    (45664, -50318, -800),
    (86795, -143078, -1341),
    (115136, 74717, -2608),
    (-82368, 151568, -3120),
    (-14748, 123995, -3112),
    (18482, 144576, -3056),
    (81623, 148556, -3464),
    (112486, 220123, -3592),
    (82819, 54607, -1520),
    (147570, 28877, -2264),
    (149888, -56574, -2979),
    (44528, -48370, -800),
    (85129, -142103, -1542),
    (116642, 77510, -2688),
    (-41572, 209731, -5087),
    (-52872, -250283, -7908),
    (45256, 123906, -5411),
    (46192, 170290, -4981),
    (111273, 174015, -5437),
    (-20604, -250789, -8165),
    (-21726, 77385, -5171),
    (140405, 79679, -5427),
    (-52366, 79097, -4741),
    (118311, 132797, -4829),
    (172185, -17602, -4901),
    (83000, 209213, -5439),
    (-19500, 13508, -4901),
    (12525, -248496, -9580),
    (-41561, 209225, -5087),
    (45242, 124466, -5413),
    (110711, 174010, -5439),
    (-22341, 77375, -5173),
    (-52889, 79098, -4741),
    (117760, 132794, -4831),
    (171792, -17609, -4901),
    (82564, 209207, -5439),
    (-41565, 210048, -5085),
    (45278, 123608, -5411),
    (111510, 174013, -5437),
    (-21489, 77372, -5171),
    (-52016, 79103, -4739),
    (118557, 132804, -4829),
    (172570, -17605, -4899),
    (83347, 209215, -5437),
    (42495, 143944, -5381),
    (45666, 170300, -4981),
    (77138, 78389, -5125),
    (139903, 79674, -5429),
    (-20021, 13499, -4901),
    (113418, 84535, -6541),
    (-52940, -250272, -7907),
    (46499, 170301, -4979),
    (-20280, -250785, -8163),
    (140673, 79680, -5437),
    (-19182, 13503, -4899),
    (12837, -248483, -9579),
];
const DIMENSIONAL_FRAGMENT: i32 = 7079;
const ADENA: i32 = 57;
const ORACLE_OF_DAWN: (i32, i32, i32) = (-80157, 111344, -4901);
const ORACLE_OF_DUSK: (i32, i32, i32) = (-81261, 86531, -5157);
const RIFT_ENTRANCE: (i32, i32, i32) = (-114755, -179466, -6752);
const MIN_LEVEL: i32 = 20;

/// The ziggurat fee by level band.
fn ziggurat_fee(level: i32) -> i64 {
    match level {
        20..=29 => 2000,
        30..=39 => 4500,
        40..=49 => 8000,
        50..=59 => 12500,
        60..=69 => 18000,
        70.. => 24500,
        _ => 0,
    }
}

/// The teleporter's index in `TELEPORTERS`, or its length for an unknown NPC.
fn teleporter_index(npc_id: i32) -> usize {
    TELEPORTERS
        .iter()
        .position(|&t| t == npc_id)
        .unwrap_or(TELEPORTERS.len())
}

fn is_ziggurat(npc_id: i32) -> bool {
    (31095..=31111).contains(&npc_id) || (31114..=31126).contains(&npc_id)
}

pub struct OracleTeleport {
    npcs: Vec<i32>,
}

impl OracleTeleport {
    pub fn new() -> Self {
        let mut npcs: Vec<i32> = RIFT_POSTERS
            .into_iter()
            .chain(TELEPORTERS)
            .chain(TEMPLE_PRIEST)
            .chain(TOWN_DAWN)
            .chain(TOWN_DUSK)
            .collect();
        npcs.sort_unstable();
        npcs.dedup();
        Self { npcs }
    }
}

impl Default for OracleTeleport {
    fn default() -> Self {
        Self::new()
    }
}

fn teleport(ctx: &mut QuestCtx, (x, y, z): (i32, i32, i32)) {
    ctx.teleport_to(x, y, z);
}

fn return_loc(ctx: &QuestCtx) -> (i32, i32, i32) {
    RETURN_LOCS
        .get(ctx.get_int("id") as usize)
        .copied()
        .unwrap_or(RETURN_LOCS[0])
}

impl QuestScript for OracleTeleport {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "OracleTeleport"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/OracleTeleport"
    }
    fn start_npcs(&self) -> &[i32] {
        &self.npcs
    }
    fn talk_npcs(&self) -> &[i32] {
        &self.npcs
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let mut htmltext = String::new();
        if event.eq_ignore_ascii_case("Return") {
            let started = ctx.is_started();
            if TEMPLE_PRIEST.contains(&npc_id) {
                crate::game_loop::seven_signs::festival::forget_festival(ctx.world, ctx.player);
            }
            if TEMPLE_PRIEST.contains(&npc_id) && started {
                let loc = return_loc(ctx);
                teleport(ctx, loc);
                ctx.set_in_seven_signs_dungeon(false);
                ctx.exit_quest(true, false);
            } else if RIFT_POSTERS.contains(&npc_id) && started {
                let loc = return_loc(ctx);
                teleport(ctx, loc);
                htmltext = "rift_back.htm".into();
                ctx.exit_quest(true, false);
            } else {
                let loc = RETURN_LOCS[ctx.roll(RETURN_LOCS.len() as i32) as usize];
                teleport(ctx, loc);
                htmltext = "rift_back_unknown.htm".into();
                ctx.set_in_seven_signs_dungeon(false);
                ctx.exit_quest(true, false);
            }
        } else if event.eq_ignore_ascii_case("Festival") {
            // This compares a stored index with NPC ids, so it never matches and the player
            // always gets `oracle1.htm`, as in the original script.
            let id = ctx.get_int("id");
            if TOWN_DAWN.contains(&id) {
                teleport(ctx, ORACLE_OF_DAWN);
                ctx.set_in_seven_signs_dungeon(true);
            } else if TOWN_DUSK.contains(&id) {
                teleport(ctx, ORACLE_OF_DUSK);
                ctx.set_in_seven_signs_dungeon(true);
            } else {
                htmltext = "oracle1.htm".into();
            }
        } else if event.eq_ignore_ascii_case("Dimensional") {
            htmltext = "oracle.htm".into();
            teleport(ctx, RIFT_ENTRANCE);
        } else if event.eq_ignore_ascii_case("5.htm") {
            if ctx.get_int("id") > -1 {
                htmltext = "5a.htm".into();
            }
            ctx.set_var("id", teleporter_index(npc_id).to_string());
            ctx.set_state(state::STARTED);
            teleport(ctx, RIFT_ENTRANCE);
        } else if event.eq_ignore_ascii_case("6.htm") {
            htmltext = "6.htm".into();
            ctx.exit_quest(true, false);
        } else if event.eq_ignore_ascii_case("zigurratDimensional") {
            let fee = ziggurat_fee(ctx.player_level());
            if fee > 0 {
                ctx.take_items(ADENA, fee);
            }
            ctx.set_var("id", teleporter_index(npc_id).to_string());
            ctx.set_state(state::STARTED);
            ctx.play_sound("ItemSound.quest_accept");
            htmltext = "ziggurat_rift.htm".into();
            teleport(ctx, RIFT_ENTRANCE);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let mut htmltext = String::new();
        if TOWN_DAWN.contains(&npc_id) {
            ctx.set_state(state::STARTED);
            ctx.set_var("id", teleporter_index(npc_id).to_string());
            ctx.play_sound("ItemSound.quest_accept");
            teleport(ctx, ORACLE_OF_DAWN);
            ctx.set_in_seven_signs_dungeon(true);
        }
        if TOWN_DUSK.contains(&npc_id) {
            ctx.set_state(state::STARTED);
            ctx.set_var("id", teleporter_index(npc_id).to_string());
            ctx.play_sound("ItemSound.quest_accept");
            teleport(ctx, ORACLE_OF_DUSK);
            ctx.set_in_seven_signs_dungeon(true);
        } else if (31494..=31507).contains(&npc_id) {
            if ctx.player_level() < MIN_LEVEL {
                htmltext = "1.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.active_quest_count() > 23 {
                htmltext = "1a.htm".into();
                ctx.exit_quest(true, false);
            } else if !ctx.has_quest_items(&[DIMENSIONAL_FRAGMENT]) {
                htmltext = "3.htm".into();
            } else {
                ctx.set_state(state::CREATED);
                htmltext = "4.htm".into();
            }
        } else if is_ziggurat(npc_id) {
            let level = ctx.player_level();
            if level < MIN_LEVEL {
                htmltext = "ziggurat_lowlevel.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.active_quest_count() > 40 {
                ctx.send_sm(sm_ids::YOU_CURRENTLY_HAVE_TOO_MANY_QUESTS_IN_PROGRESS);
                ctx.exit_quest(true, false);
            } else if !ctx.has_quest_items(&[DIMENSIONAL_FRAGMENT]) {
                htmltext = "ziggurat_nofrag.htm".into();
                ctx.exit_quest(true, false);
            } else if ctx.quest_items_count(ADENA) < ziggurat_fee(level) {
                htmltext = "ziggurat_noadena.htm".into();
                ctx.exit_quest(true, false);
            } else {
                htmltext = "ziggurat.htm".into();
            }
        }
        Some(htmltext)
    }
}
