//! How NPCs lose their hate and stop fighting.

use super::perception::fools_monsters;
use super::set_active;
use super::target_choice::follows_c4_target_rules;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::model::components::space::Movement;
use crate::model::components::space::RegionCell;
use crate::model::components::stats::Vitals;
use crate::model::npc::AggroList;
use crate::model::npc::NpcAi;
use crate::network::server_packets;
use crate::world::World;
use crate::world::regions_adjacent;
/// Makes an NPC stand still and shows it to the clients.
pub(crate) fn stop_npc(world: &mut World, npc_oid: i32) {
    if !world.objects.has_component::<Movement>(&npc_oid) {
        return;
    }
    world.objects.remove_component::<Movement>(&npc_oid);
    if let (Some(pos), Some(region)) = (
        maybe_position(world, npc_oid),
        region_cell_of(world, npc_oid),
    ) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            instance_of(world, npc_oid),
            &server_packets::stop_move(npc_oid, pos.x, pos.y, pos.z, pos.heading),
        );
    }
}

/// After a monster has stopped hating everyone, it stays calm for about 25 seconds and
/// attacks nobody by itself. A monster that has just spawned does so for 10 seconds.
const CALM_GLOBAL_AGGRO: i32 = -25;

/// The monster forgets everyone, walks again and stays calm for about 25 seconds. Otherwise
/// it would attack the next player in sight at once.
pub(crate) fn go_calm(world: &mut World, npc_oid: i32) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.global_aggro = CALM_GLOBAL_AGGRO;
    }
    clear_aggro(world, npc_oid);
    set_active(world, npc_oid);
}

/// Sets the hate to 0 for everyone who is dead, pretends to be dead, or has left the
/// regions around the NPC. Without this a monster would chase a player across the whole
/// world.
pub(super) fn check_hate(world: &mut World, npc_oid: i32) {
    let Some(region) = region_cell_of(world, npc_oid) else {
        return;
    };
    let Some(aggro) = world.objects.get_component::<AggroList>(&npc_oid) else {
        return;
    };
    let hated: Vec<i32> = aggro
        .0
        .iter()
        .filter(|(_, info)| info.hate > 0.0)
        .map(|(&id, _)| id)
        .collect();
    let obeys_an_owner = crate::game_loop::servitor::owner_of(world, npc_oid).is_some();
    let mut expired: Vec<i32> = Vec::new();
    for id in hated {
        let alive_nearby = world
            .objects
            .get_component::<Vitals>(&id)
            .is_some_and(|v| !v.dead)
            && world
                .objects
                .get_component::<RegionCell>(&id)
                .is_some_and(|r| regions_adjacent(region, r.0));
        let is_fooled = !obeys_an_owner && fools_monsters(world, id);
        if !alive_nearby || is_fooled {
            expired.push(id);
        }
    }
    if expired.is_empty() {
        return;
    }
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        for id in expired {
            if let Some(info) = aggro.0.get_mut(&id) {
                info.hate = 0.0;
                info.has_been_target = false;
            }
        }
    }
}

/// The NPC loses sight of an object that leaves the regions around it or the world. If that
/// was its current target, the target is forgotten. If nobody else is hated, the NPC
/// becomes calm.
///
/// It must happen when the object leaves, not at the next think, because an NPC without
/// players nearby does not think at all. The creature that is hated most counts as the
/// current target.
pub(crate) fn on_forget_object(world: &mut World, npc_oid: i32, object_id: i32) {
    let Some(aggro) = world.objects.get_component::<AggroList>(&npc_oid) else {
        return;
    };
    if aggro.most_hated() != Some(object_id) {
        return;
    }
    let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) else {
        return;
    };
    aggro.0.remove(&object_id);
    // Somebody with 0 hate still counts here, so the NPC does not become calm.
    if aggro.0.is_empty() {
        if follows_c4_target_rules(world, npc_oid) {
            set_active(world, npc_oid);
        } else {
            go_calm(world, npc_oid);
        }
    }
}

pub(crate) fn stop_hating(world: &mut World, npc_oid: i32, target: i32) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid)
        && let Some(info) = aggro.0.get_mut(&target)
    {
        info.hate = 0.0;
        info.has_been_target = false;
    }
}

/// Keeps the damage that each attacker has done, which decides who gets the
/// loot.
pub(crate) fn forget_hate_of_everyone(world: &mut World, npc_oid: i32) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        for info in aggro.0.values_mut() {
            info.hate = 0.0;
            info.has_been_target = false;
        }
    }
}

pub(crate) fn clear_aggro(world: &mut World, npc_oid: i32) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        aggro.0.clear();
    }
}
