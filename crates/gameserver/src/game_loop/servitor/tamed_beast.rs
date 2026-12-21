//! `TamedBeast`: the companion won at the beast farm. It follows its owner for
//! six minutes, and leaves when the owner teleports or logs out.
//!
//! CT_0 bugs, kept. The beast was meant to stay for up to 20 minutes while its
//! owner carries spice, and to buff, heal and recharge the owner:
//! - `FeedableBeasts` gives it the item id of its spice where the skill id is
//!   expected, so it never finds food.
//! - Its skills use the target type `OWNER_PET`, which finds the owner of a
//!   pet or servitor only, so they never have a target.

use crate::game_loop::helpers::{is_dead, player_name};
use crate::game_loop::npc::{despawn_npc_by_oid, introduce_npc, spawn_npc_at};
use crate::game_loop::space::position::maybe_position;
use crate::model::components::space::Position;
use crate::model::components::summons::TamedBeastOf;
use crate::model::npc::Npc;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const STAY_TICKS: u64 = 6 * 60 * 10;
const FOLLOW_CHECK_TICKS: u64 = 10;
const FOLLOW_DISTANCE: f64 = 100.0;

/// Any beast the owner already has leaves.
pub(crate) fn spawn(world: &mut World, npc_id: i32, owner: i32, place: Position) -> Option<i32> {
    dismiss_beasts_of(world, owner);
    let beast = spawn_npc_at(world, npc_id, place.x, place.y, place.z, 0)?;
    let title = player_name(world, owner);
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&beast) {
        npc.title_override = title;
    }
    world.objects.add_components(&beast, TamedBeastOf { owner });
    introduce_npc(world, beast);
    crate::game_loop::ai::set_running(world, beast);
    world.scheduler.schedule(
        world.tick + STAY_TICKS,
        ScheduledTask::TamedBeastLeaves { beast_oid: beast },
    );
    world.scheduler.schedule(
        world.tick + FOLLOW_CHECK_TICKS,
        ScheduledTask::TamedBeastFollow { beast_oid: beast },
    );
    Some(beast)
}

pub(crate) fn dismiss_beasts_of(world: &mut World, owner: i32) {
    let mut beasts = Vec::new();
    world
        .objects
        .for_each_mut::<(&Npc, &TamedBeastOf)>(|(npc, tamed)| {
            if tamed.owner == owner {
                beasts.push(npc.object_id);
            }
        });
    for beast in beasts {
        if !is_dead(world, beast) {
            despawn_npc_by_oid(world, beast);
        }
    }
}

pub(crate) fn handle_leave(world: &mut World, beast: i32) {
    if world.objects.has_component::<TamedBeastOf>(&beast) && !is_dead(world, beast) {
        despawn_npc_by_oid(world, beast);
    }
}

pub(crate) fn handle_follow(world: &mut World, beast: i32) {
    let Some(&TamedBeastOf { owner }) = world.objects.get_component::<TamedBeastOf>(&beast) else {
        return;
    };
    if is_dead(world, beast) {
        return;
    }
    let (Some(owner_place), Some(place)) =
        (maybe_position(world, owner), maybe_position(world, beast))
    else {
        despawn_npc_by_oid(world, beast);
        return;
    };
    if place.distance_2d(&owner_place) > FOLLOW_DISTANCE {
        crate::game_loop::ai::move_npc_to(
            world,
            beast,
            owner_place.x,
            owner_place.y,
            owner_place.z,
        );
    }
    world.scheduler.schedule(
        world.tick + FOLLOW_CHECK_TICKS,
        ScheduledTask::TamedBeastFollow { beast_oid: beast },
    );
}
