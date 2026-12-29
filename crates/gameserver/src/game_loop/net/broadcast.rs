//! Broadcast helpers over regions and onlookers.

use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::space::position::region_cell_of;
use crate::world::World;
/// Sends a packet to all other players who can see the object: those in the same instance,
/// in its region or one of the eight around it.
pub(crate) fn broadcast_to_others(world: &World, from_object_id: i32, packet: &[u8]) {
    // Copy the packet once and share it between all receivers.
    broadcast_to_others_shared(world, from_object_id, bytes::Bytes::copy_from_slice(packet));
}

/// Like [`broadcast_to_others`], for a packet that is already shared.
fn broadcast_to_others_shared(world: &World, from_object_id: i32, shared: bytes::Bytes) {
    use crate::model::components::space::RegionCell;
    let Some(from) = world.objects.get_component::<RegionCell>(&from_object_id) else {
        return;
    };
    let from_region = from.0;
    let from_instance = instance_of(world, from_object_id);
    // Offline shops are also in this list, but have no client and are skipped.
    for other_id in world.players_visible_from(from_region) {
        if other_id == from_object_id {
            continue;
        }
        if instance_of(world, other_id) != from_instance {
            continue;
        }
        if let Some(cs) = world.clients.session_of_player(other_id) {
            cs.send(shared.clone());
        }
    }
}
/// Sends a packet to all players of an instance in this region or one of the eight around
/// it. Used for packets about NPCs.
pub(crate) fn broadcast_near_region_in(
    world: &World,
    region: (i32, i32),
    instance: i32,
    packet: &[u8],
) {
    // One `Bytes` for the whole block; see `broadcast_to_others`.
    let shared = bytes::Bytes::copy_from_slice(packet);
    for oid in world.players_visible_from(region) {
        if instance_of(world, oid) != instance {
            continue;
        }
        if let Some(cs) = world.clients.session_of_player(oid) {
            cs.send(shared.clone());
        }
    }
}

/// Like [`broadcast_near_region_in`], for the ordinary world outside of instances.
pub(crate) fn broadcast_near_region(world: &World, region: (i32, i32), packet: &[u8]) {
    broadcast_near_region_in(world, region, 0, packet);
}

/// Sends a packet to the player and to everyone who can see the player.
pub(crate) fn broadcast_including_self(world: &World, object_id: i32, packet: &[u8]) {
    // One `Bytes` for the mover and every onlooker alike.
    let shared = bytes::Bytes::copy_from_slice(packet);
    if let Some(client_id) = client_for_player(world, object_id)
        && let Some(cs) = world.clients.get(&client_id)
    {
        cs.send(shared.clone());
    }
    broadcast_to_others_shared(world, object_id, shared);
}

/// Sends a packet to all players around an object. Does nothing if the object left the
/// world.
pub(crate) fn broadcast_from(world: &World, object_id: i32, packet: &[u8]) {
    if let Some(region) = region_cell_of(world, object_id) {
        broadcast_near_region(world, region, packet);
    }
}
