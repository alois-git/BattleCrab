//! `ai/others/ValakasTeleporters`: the way to Valakas and back. Klein sells the
//! entry to the Hall of Flames, three gatekeepers open the doors on the path,
//! the Heart of Volcano lets players into the lair, and a cubic lets them out.

use crate::game_loop::npc::doors::open_door_by_id;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::scripts::valakas;

const KLEIN: i32 = 31540;
const HEART_OF_VOLCANO: i32 = 31385;
const TELEPORT_CUBIC: i32 = 31759;
const GATEKEEPER_1: i32 = 31384;
const GATEKEEPER_2: i32 = 31686;
const GATEKEEPER_3: i32 = 31687;
const NPCS: &[i32] = &[
    GATEKEEPER_1,
    HEART_OF_VOLCANO,
    KLEIN,
    GATEKEEPER_2,
    GATEKEEPER_3,
    TELEPORT_CUBIC,
];

const VACUALITE_FLOATING_STONE: i32 = 7267;
const HALL_OF_FLAMES: (i32, i32, i32) = (183_813, -115_157, -3_303);
/// Players land up to 600 from here in x and y.
const LAIR_ENTRY: (i32, i32, i32) = (204_328, -111_874, 70);
/// Players land up to 500 from here in x and y.
const LAIR_EXIT: (i32, i32, i32) = (150_037, -57_720, -2_976);
/// Players who may enter the lair before Valakas dies or gives up the fight.
const MAX_PLAYERS: u32 = 200;
/// Set by Klein, used up by the Heart of Volcano.
const ALLOW_ENTER: &str = "allowEnter";

pub struct ValakasTeleporters;

impl QuestScript for ValakasTeleporters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "ValakasTeleporters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/ValakasTeleporters"
    }
    fn start_npcs(&self) -> &[i32] {
        NPCS
    }
    fn talk_npcs(&self) -> &[i32] {
        NPCS
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if ctx.npc_id != KLEIN {
            return Some(format!("{}.htm", ctx.npc_id));
        }
        let page = match ctx.world.valakas.players_entered {
            0..50 => "31540-01.htm",
            50..100 => "31540-02.htm",
            100..150 => "31540-03.htm",
            150..MAX_PLAYERS => "31540-04.htm",
            _ => "31540-05.htm",
        };
        Some(page.to_string())
    }

    /// Each NPC answers only the link on its own page. CT_0 does not check this
    /// here, because it accepts only links it has sent.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let page = match (ctx.npc_id, event) {
            (KLEIN, "ENTER") => enter_hall_of_flames(ctx),
            (HEART_OF_VOLCANO, "ENTER_LAIR") => enter_lair(ctx),
            (GATEKEEPER_1, "OPEN_DOOR_1") => open_door(ctx, 24210004),
            (GATEKEEPER_2, "OPEN_DOOR_2") => open_door(ctx, 24210005),
            (GATEKEEPER_3, "OPEN_DOOR_3") => open_door(ctx, 24210006),
            (TELEPORT_CUBIC, "EXIT") => {
                teleport_near(ctx, LAIR_EXIT, 500);
                None
            }
            _ => None,
        };
        page.map(str::to_string)
    }
}

fn open_door(ctx: &mut QuestCtx, door_id: i32) -> Option<&'static str> {
    open_door_by_id(ctx.world, door_id);
    None
}

fn enter_hall_of_flames(ctx: &mut QuestCtx) -> Option<&'static str> {
    if ctx.quest_items_count(VACUALITE_FLOATING_STONE) == 0 {
        return Some("31540-06.htm");
    }
    ctx.take_items(VACUALITE_FLOATING_STONE, 1);
    let (x, y, z) = HALL_OF_FLAMES;
    ctx.teleport_to(x, y, z);
    ctx.set_var(ALLOW_ENTER, "1");
    None
}

fn enter_lair(ctx: &mut QuestCtx) -> Option<&'static str> {
    if !valakas::is_lair_open(ctx.world) || ctx.get_int(ALLOW_ENTER) != 1 {
        return Some(if valakas::is_fighting(ctx.world) {
            "31385-02.htm"
        } else {
            "31385-04.htm"
        });
    }
    if ctx.world.valakas.players_entered >= MAX_PLAYERS {
        return Some("31385-03.htm");
    }
    ctx.unset(ALLOW_ENTER);
    teleport_near(ctx, LAIR_ENTRY, 600);
    ctx.world.valakas.players_entered += 1;
    if !valakas::is_fighting(ctx.world) && !valakas::is_waiting(ctx.world) {
        valakas::start_waiting(ctx.world);
    }
    None
}

fn teleport_near(ctx: &mut QuestCtx, (x, y, z): (i32, i32, i32), spread: i32) {
    let (dx, dy) = (ctx.roll(spread), ctx.roll(spread));
    ctx.teleport_to(x + dx, y + dy, z);
}
