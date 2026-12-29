use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::network::server_packets::sm_ids;
use crate::world::World;
pub(crate) fn maybe_distance_too_far(world: &World, player_object_id: i32) {
    send_sm_bare_to_player(
        world,
        player_object_id,
        sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED,
    );
}

/// Whether the object is in a boss zone. If the zone does not exist, as in small tests, the
/// answer is yes.
pub(crate) fn in_boss_zone(world: &World, zone_id: i32, oid: i32) -> bool {
    let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)
    else {
        return false;
    };
    world
        .data
        .zone_data
        .by_id(zone_id)
        .is_none_or(|z| z.contains(pos.x, pos.y, pos.z))
}

/// Like [`in_boss_zone`], but the answer is no if the zone does not exist.
pub(crate) fn in_boss_zone_strict(world: &World, zone_id: i32, oid: i32) -> bool {
    let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)
    else {
        return false;
    };
    world
        .data
        .zone_data
        .by_id(zone_id)
        .is_some_and(|z| z.contains(pos.x, pos.y, pos.z))
}

/// The buttons of `//grandboss`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum AdminOrder {
    SkipWaiting,
    Respawn,
    DespawnMinions,
    AbortFight,
}

pub(crate) fn send_to_town(world: &mut World, player: i32) {
    let pick = if world.cfg.character.random_respawn_in_town {
        world.roll(64) as usize
    } else {
        0
    };
    crate::game_loop::combat::death::teleport_to_town(world, player, pick);
}
