//! CT_0 `ai/areas/ForgeOfTheGods/Rooney`: Rooney, the Blacksmith of Wind
//! (quest 617), appears at one of 39 places in the Forge of the Gods. Once he
//! has seen a player he grumbles every minute and after four minutes moves
//! on to another place.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const ROONEY: i32 = 32049;
const TELEPORT_TIMER: &str = "TELEPORT";
const TELEPORT_DELAY_MS: u64 = 60_000;

const LOCATIONS: [(i32, i32, i32); 39] = [
    (175937, -112167, -5550),
    (178896, -112425, -5860),
    (180628, -115992, -6135),
    (183010, -114753, -6135),
    (184496, -116773, -6135),
    (181857, -109491, -5865),
    (178917, -107633, -5853),
    (178804, -110080, -5853),
    (182221, -106806, -6025),
    (186488, -109715, -5915),
    (183847, -119231, -3113),
    (185193, -120342, -3113),
    (188047, -120867, -3113),
    (189734, -120471, -3113),
    (188754, -118940, -3313),
    (190022, -116803, -3313),
    (188443, -115814, -3313),
    (186421, -114614, -3313),
    (185188, -113307, -3313),
    (187378, -112946, -3313),
    (189815, -113425, -3313),
    (189301, -111327, -3313),
    (190289, -109176, -3313),
    (187783, -110478, -3313),
    (185889, -109990, -3313),
    (181881, -109060, -3695),
    (183570, -111344, -3675),
    (182077, -112567, -3695),
    (180127, -112776, -3698),
    (179155, -108629, -3695),
    (176282, -109510, -3698),
    (176071, -113163, -3515),
    (179376, -117056, -3640),
    (179760, -115385, -3640),
    (177950, -119691, -4140),
    (177037, -120820, -4340),
    (181125, -120148, -3702),
    (182212, -117969, -3352),
    (186074, -118154, -3312),
];

/// What he says at each minute before he moves.
const GRUMBLES: [&str; 4] = [
    "Hurry hurry",
    "I am not that type of person who stays in one place for a long time",
    "It's hard for me to keep standing like this",
    "Why don't I go that way this time",
];

pub struct Rooney;

impl QuestScript for Rooney {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Rooney"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/ForgeOfTheGods"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[ROONEY]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        let (x, y, z) = random_location(ctx);
        ctx.add_spawn(ROONEY, x, y, z, 0, false, 0);
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, _creature: i32) {
        if ctx.player != 0 && ctx.npc_script_value() == 0 {
            ctx.npc_say_text("Welcome!");
            ctx.start_script_timer(TELEPORT_TIMER, TELEPORT_DELAY_MS, ctx.npc, 0, false);
            ctx.set_npc_script_value(1);
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name != TELEPORT_TIMER || ctx.npc_xyz(ctx.npc).is_none() {
            return;
        }
        let minutes_waited = ctx.npc_script_value();
        let grumble = usize::try_from(minutes_waited - 1)
            .ok()
            .and_then(|i| GRUMBLES.get(i));
        match grumble {
            Some(text) => {
                ctx.npc_say_text(text);
                ctx.set_npc_script_value(minutes_waited + 1);
                ctx.start_script_timer(TELEPORT_TIMER, TELEPORT_DELAY_MS, ctx.npc, 0, false);
            }
            None => {
                let (x, y, z) = random_location(ctx);
                ctx.npc_teleport(ctx.npc, x, y, z);
                ctx.set_npc_script_value(0);
            }
        }
    }
}

fn random_location(ctx: &QuestCtx) -> (i32, i32, i32) {
    LOCATIONS[ctx.roll(LOCATIONS.len() as i32) as usize]
}
