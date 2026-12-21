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

/// Object ids of the online players standing in the lair zone.
pub fn players_in_lair_oids(world: &World, zone: i32) -> Vec<i32> {
    crate::game_loop::space::zones::players_in_zone(world, zone)
}

/// Is the object inside a boss zone? Falls **open** when the zone table isn't
/// loaded (minimal test worlds) — the dist always carries these zones, so the
/// gates keyed on this never misfire in production.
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

/// The strict variant of [`in_boss_zone`]: a missing zone row counts as
/// **outside** — for the anti-exploit gates (Valakas' kill-from-outside rule)
/// where falling open would punish nobody but falling closed must not punish
/// everybody in a world that genuinely has the zone.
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

/// The buttons of `//grandboss`. CT_0 also accepts them from players, as events
/// of the boss's script.
#[derive(Debug, Clone, Copy)]
pub(crate) enum AdminOrder {
    SkipWaiting,
    Respawn,
    DespawnMinions,
    AbortFight,
}

/// CT_0 `teleToLocation(TeleportWhereType.TOWN)`.
pub(crate) fn send_to_town(world: &mut World, player: i32) {
    let pick = if world.cfg.character.random_respawn_in_town {
        world.roll(64) as usize
    } else {
        0
    };
    crate::game_loop::combat::death::teleport_to_town(world, player, pick);
}
