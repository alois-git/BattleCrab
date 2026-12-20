//! Town Pets AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/TownPets/TownPets.java`.
//!
//! The town pets (Maximus, Katz, Ruby, …) run around their spawn point: every
//! 5 seconds a pet with players nearby picks a spot within 50 of its spawn
//! and runs there; with nobody around it waits three times as long.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const PETS: [i32; 18] = [
    31202, // Maximus
    31203, // Moon Dancer
    31204, // Georgio
    31205, // Katz
    31206, // Ten Ten
    31207, // Sardinia
    31208, // La Grange
    31209, // Misty Rain
    31266, // Kaiser
    31593, // Dorothy
    31606, // Alice de Catrina
    31609, // Aurora the Unicorn
    31625, // Yeti
    31630, // Kaleidos the Unicorn
    31703, // Saint's Follower_a
    31704, // Saint's Follower_b
    31758, // Rafi
    31955, // Ruby
];
const MOVE_INTERVAL_MS: u64 = 5000;
const WANDER_RADIUS: i32 = 50;
const MIN_MOVE_DISTANCE: f64 = 20.0;

pub struct TownPets;

impl QuestScript for TownPets {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "TownPets"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/TownPets"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &PETS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.npc_set_running(npc);
        ctx.start_script_timer("move", MOVE_INTERVAL_MS, npc, 0, false);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if name != "move" || npc == 0 {
            return;
        }
        let Some((x, y, z)) = ctx.object_pos(npc) else {
            return;
        };
        if !crate::game_loop::npc::ai::region_active(ctx.world, npc) {
            ctx.start_script_timer("move", MOVE_INTERVAL_MS * 3, npc, 0, false);
            return;
        }
        let Some((spawn_x, spawn_y, _)) = ctx
            .world
            .objects
            .get_component::<crate::model::npc::Npc>(&npc)
            .map(|n| n.spawn_loc)
        else {
            return;
        };
        let loc_x = spawn_x + ctx.roll_range(-WANDER_RADIUS, WANDER_RADIUS);
        let loc_y = spawn_y + ctx.roll_range(-WANDER_RADIUS, WANDER_RADIUS);
        let (mx, my, mz) = ctx.world.geo.get_valid_location(x, y, z, loc_x, loc_y, z);
        let distance = f64::from(mx - x).hypot(f64::from(my - y)).hypot(f64::from(mz - z));
        if distance > MIN_MOVE_DISTANCE {
            ctx.npc_move_to(npc, mx, my, mz);
        }
        ctx.start_script_timer("move", MOVE_INTERVAL_MS, npc, 0, false);
    }
}
