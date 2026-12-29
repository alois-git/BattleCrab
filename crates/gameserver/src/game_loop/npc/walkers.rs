//! NPCs that walk a fixed route through a town, such as Gordon. The routes are in the data
//! files, and each NPC remembers where it is on its route.
//!
//! Once per second each of them is checked. An NPC that has arrived at a point waits there
//! for the time given in the route and then walks to the next one.

use crate::data::route_data::RepeatStyle;
use crate::game_loop::helpers::is_dead;
use crate::model::components::space::Movement;
use crate::world::World;
use commons::util::rnd;

/// The sweep runs once a second, like the AI think.
pub(crate) const WALKER_PERIOD: u64 = 10;

/// Where an NPC is on its route.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct WalkState {
    pub route_idx: usize,
    /// The node where the NPC waits or to which it walks.
    pub node: usize,
    /// The direction. Only used by routes that go back.
    pub forward: bool,
    /// Whether the NPC is walking.
    pub travelling: bool,
    /// The wait at the node ends at this tick.
    pub resume_at: u64,
}

/// Puts a new NPC on its route if it has one.
pub(crate) fn on_npc_spawn(world: &mut World, npc_oid: i32, npc_id: i32) {
    let Some((route_idx, route)) = world.data.routes.route_for_npc(npc_id) else {
        return;
    };
    if route.nodes.is_empty() {
        return;
    }
    world.objects.add_components(
        &npc_oid,
        WalkState {
            route_idx,
            node: 0,
            forward: true,
            travelling: false,
            resume_at: 0,
        },
    );
}

pub(crate) fn walker_tick(world: &mut World) {
    let mut walkers: Vec<(i32, WalkState)> = Vec::new();
    world
        .objects
        .for_each_mut::<(&crate::model::npc::Npc, &WalkState)>(|(npc, w)| {
            walkers.push((npc.object_id, *w));
        });

    for (oid, mut state) in walkers {
        // A dead NPC does not go on with its route.
        if is_dead(world, oid) {
            world.objects.remove_component::<WalkState>(&oid);
            continue;
        }
        if world.objects.has_component::<Movement>(&oid) {
            continue;
        }

        if world.data.routes.get(state.route_idx).is_none() {
            world.objects.remove_component::<WalkState>(&oid);
            continue;
        }

        if state.travelling {
            // The NPC has arrived and now waits.
            let delay_ticks = world
                .data
                .routes
                .get(state.route_idx)
                .and_then(|r| r.nodes.get(state.node))
                .map_or(0, |n| n.delay.max(0) as u64 * 10);
            state.travelling = false;
            state.resume_at = world.tick + delay_ticks;
            world.objects.add_components(&oid, state);
            continue;
        }

        if world.tick < state.resume_at {
            continue;
        }

        // The wait is over.
        let next = world
            .data
            .routes
            .get(state.route_idx)
            .and_then(|route| advance(route, state.node, &mut state.forward));
        let Some(next) = next else {
            // A non-repeating route ends at its last node.
            world.objects.remove_component::<WalkState>(&oid);
            continue;
        };
        state.node = next;
        state.travelling = true;
        world.objects.add_components(&oid, state);

        let dest = world
            .data
            .routes
            .get(state.route_idx)
            .and_then(|r| r.nodes.get(next))
            .map(|n| (n.x, n.y, n.z));
        if let Some((x, y, z)) = dest {
            super::ai::move_npc_to(world, oid, x, y, z);
        }
    }
}

/// The next point of the route, or `None` at the end of a route that does not repeat.
///
/// At the end of a route that goes back, `current` is already one too far, so it goes back
/// by two.
fn advance(
    route: &crate::data::route_data::WalkRoute,
    current: usize,
    forward: &mut bool,
) -> Option<usize> {
    let count = route.nodes.len();
    if count == 0 {
        return None;
    }

    if route.repeat_style == RepeatStyle::Random {
        if count == 1 {
            return Some(0);
        }
        let mut next = current;
        while next == current {
            next = rnd::get(count as i32) as usize;
        }
        return Some(next);
    }

    let mut node = current as i64 + if *forward { 1 } else { -1 };

    if node == count as i64 {
        if !route.repeat {
            return None;
        }
        match route.repeat_style {
            RepeatStyle::GoBack => {
                *forward = false;
                node -= 2;
            }
            // `TeleportFirst` should teleport to the start instead of walking. No route
            // uses it.
            RepeatStyle::GoFirst | RepeatStyle::TeleportFirst => node = 0,
            _ => return None,
        }
    } else if node < 0 {
        // Back at the start, so it turns around again.
        node = 1;
        *forward = true;
    }

    let node = node.clamp(0, count as i64 - 1) as usize;
    Some(node)
}
