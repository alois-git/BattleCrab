//! The march of the attacking Nurka on the Fortress of Resistance.
//!
//! He waits half an hour where he appeared. Then he walks to the fortress, and half an hour
//! later into the hall. His court guards and healers stand around him and march along, each
//! at its own place. His soldier, sorcerers and archers stay behind. This is as in C4
//! (`ai_agit01_bloody_lord_nurka2`, `ai_agit01_2_stand`) and aCis.

use bevy_ecs::component::Component;

use super::fortress_of_resistance::ATTACKING_NURKA;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::{ai, minions, npc_id_of};
use crate::model::components::space::{Movement, Position};
use crate::model::hall_siege::FORTRESS_OF_RESISTANCE;
use crate::model::npc::{Npc, NpcAi, NpcIntention};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const HEALER: i32 = 35376;
const SWORD_GUARD: i32 = 35377;
const BOW_GUARD: i32 = 35378;

/// Where the followers stand, seen from Nurka.
const HEALER_PLACES: &[(i32, i32)] = &[(20, 0), (-20, 0)];
const SWORD_GUARD_PLACES: &[(i32, i32)] = &[
    (40, 0),
    (28, 28),
    (0, 28),
    (-28, 28),
    (-40, 0),
    (-28, -28),
    (0, -40),
    (28, -28),
];
const BOW_GUARD_PLACES: &[(i32, i32)] = &[(10, 17), (-10, 17), (-10, -17), (10, -17)];

const OUTSIDE_THE_FORTRESS: (i32, i32, i32) = (45802, 109981, -1970);
const INSIDE_THE_HALL: (i32, i32, i32) = (44525, 108867, -2020);
const FIRST_MARCH_MS: i64 = 30 * 60_000;
const SECOND_MARCH_MS: i64 = 60 * 60_000;

const CHECK_PERIOD_MS: i64 = 10_000;
const ARRIVED_WITHIN: f64 = 20.0;
/// Close enough for somebody who cannot get any nearer.
const STOPPED_WITHIN: f64 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Waiting,
    BeforeTheFortress,
    InTheHall,
}

/// The way of one marcher. A marcher who was stopped on the way is sent on until it arrives.
/// After that it is free to fight, until the next stage.
#[derive(Component, Debug, Clone, Copy)]
struct MarchOrder {
    /// The index in the list of places for its kind.
    place: usize,
    stage: Stage,
    has_arrived: bool,
}

pub(super) fn schedule_check(world: &mut World) {
    let siege = world.hall_sieges.get(&FORTRESS_OF_RESISTANCE);
    let generation = siege.map_or(0, |s| s.timer_generation);
    crate::game_loop::time::schedule_in_ms(
        world,
        CHECK_PERIOD_MS,
        ScheduledTask::NurkaMarch { generation },
    );
}

/// Sends Nurka and his guards to the places where they should be by now.
pub(crate) fn check(world: &mut World, generation: u64) {
    let Some(siege) = world
        .hall_sieges
        .get(&FORTRESS_OF_RESISTANCE)
        .filter(|s| s.is_in_siege() && s.timer_generation == generation)
    else {
        return;
    };
    let siege_age_ms = commons::util::now_millis() - siege.next_siege_ms;
    let Some(&nurka) = siege.boss_oids.first() else {
        return;
    };
    if is_dead(world, nurka) {
        return;
    }
    schedule_check(world);

    let stage = match siege_age_ms {
        SECOND_MARCH_MS.. => Stage::InTheHall,
        FIRST_MARCH_MS.. => Stage::BeforeTheFortress,
        _ => Stage::Waiting,
    };
    let center = match stage {
        Stage::Waiting => position(world, nurka),
        Stage::BeforeTheFortress => Some(OUTSIDE_THE_FORTRESS),
        Stage::InTheHall => Some(INSIDE_THE_HALL),
    };
    let Some(center) = center else {
        return;
    };
    let pack = minions::live_pack(world, nurka);
    give_places(world, &pack);
    for marcher in std::iter::once(nurka).chain(pack) {
        send(world, marcher, stage, center);
    }
}

fn places(npc_id: i32) -> &'static [(i32, i32)] {
    match npc_id {
        ATTACKING_NURKA => &[(0, 0)],
        HEALER => HEALER_PLACES,
        SWORD_GUARD => SWORD_GUARD_PLACES,
        BOW_GUARD => BOW_GUARD_PLACES,
        _ => &[],
    }
}

/// A follower who came back after its death takes the first free place of its kind.
fn give_places(world: &mut World, pack: &[i32]) {
    let mut taken: Vec<(i32, usize)> = Vec::new();
    let mut new_followers = Vec::new();
    for &follower in pack {
        let Some(npc_id) = npc_id_of(world, follower) else {
            continue;
        };
        match world.objects.get_component::<MarchOrder>(&follower) {
            Some(order) => taken.push((npc_id, order.place)),
            None => new_followers.push((follower, npc_id)),
        }
    }
    for (follower, npc_id) in new_followers {
        let free_place = (0..places(npc_id).len()).find(|&i| !taken.contains(&(npc_id, i)));
        if let Some(place) = free_place {
            taken.push((npc_id, place));
            let order = MarchOrder {
                place,
                stage: Stage::Waiting,
                has_arrived: false,
            };
            world.objects.add_components(&follower, order);
        }
    }
}

fn send(world: &mut World, marcher: i32, stage: Stage, center: (i32, i32, i32)) {
    let is_nurka = npc_id_of(world, marcher) == Some(ATTACKING_NURKA);
    let order = world.objects.get_component::<MarchOrder>(&marcher).copied();
    let mut order = match order {
        Some(order) => order,
        None if is_nurka => MarchOrder {
            place: 0,
            stage: Stage::Waiting,
            has_arrived: true,
        },
        None => return,
    };
    if order.stage != stage {
        order.stage = stage;
        order.has_arrived = false;
    }
    if !order.has_arrived {
        order.has_arrived = walk_on(world, marcher, order.place, center);
    }
    world.objects.add_components(&marcher, order);
}

/// Sends the marcher on. Returns true if it is already there.
fn walk_on(world: &mut World, marcher: i32, place: usize, center: (i32, i32, i32)) -> bool {
    let offset = npc_id_of(world, marcher).and_then(|id| places(id).get(place));
    let (Some(&(dx, dy)), Some((x, y, _))) = (offset, position(world, marcher)) else {
        return true;
    };
    let destination = (center.0 + dx, center.1 + dy, center.2);
    let distance = f64::from(x - destination.0).hypot(f64::from(y - destination.1));
    let was_sent = world
        .objects
        .get_component::<NpcAi>(&marcher)
        .is_some_and(|ai| ai.intention == NpcIntention::MoveTo);
    let has_stopped = was_sent && !world.objects.has_component::<Movement>(&marcher);
    if distance <= ARRIVED_WITHIN || has_stopped && distance <= STOPPED_WITHIN {
        if has_stopped {
            // While an NPC walks to a place, it does not fight.
            ai::set_active_intention(world, marcher);
        }
        return true;
    }
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&marcher) {
        npc.can_return_to_spawn_point = false;
    }
    let (x, y, z) = destination;
    ai::set_move_to_intention(world, marcher, x, y, z);
    false
}

fn position(world: &World, oid: i32) -> Option<(i32, i32, i32)> {
    let position = world.objects.get_component::<Position>(&oid)?;
    Some((position.x, position.y, position.z))
}
