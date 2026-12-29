//! Castle doors, the artifact engraving, battlefield despawn and the
//! end-of-siege ousting teleports.

use super::{announce, capture};
use crate::db::DbCommand;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::servitor;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::MILLIS_PER_MINUTE;
use crate::model::castle::CastleSide;
use crate::model::components::space::Position;
use crate::model::door::Door;
use crate::model::siege::{SavedDoorDamage, SiegeSide};
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;
/// Despawn every NPC spawned for this siege (Java `removeSiegeGuards` + the
/// control/flame towers — the latter unported yet).
pub(super) fn despawn_siege_npcs(world: &mut World, castle_id: i32) {
    let oids = world
        .sieges
        .get_mut(&castle_id)
        .map(|s| {
            s.battlefield_npcs.clear();
            s.mercenaries.clear();
            std::mem::take(&mut s.spawned_npcs)
        })
        .unwrap_or_default();
    for oid in oids {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
    }
}

/// The object ids of a castle's doors — the doors standing inside its siege
/// zone (Java `Door.getCastle()` is region-based; the siege-zone polygon is the
/// port's proxy for the castle grounds).
fn castle_door_oids(world: &World, castle_id: i32) -> Vec<i32> {
    world
        .door_regions
        .values()
        .flatten()
        .copied()
        .filter(|&oid| {
            world
                .objects
                .get_component::<Position>(&oid)
                .and_then(|p| world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
                == Some(castle_id)
        })
        .collect()
}

pub(super) const FULL_HP_PERCENT: i32 = 100;

pub(super) fn repair_castle_doors(world: &mut World, castle_id: i32, hp_percent: i32) {
    for oid in castle_door_oids(world, castle_id) {
        if let Some(door) = world.objects.get_component_mut::<Door>(&oid) {
            door.current_hp = (door.max_hp * hp_percent / 100).max(1);
        }
    }
}

pub(super) fn close_castle_doors(world: &mut World, castle_id: i32) {
    for oid in castle_door_oids(world, castle_id) {
        crate::game_loop::npc::doors::close_door(world, oid);
    }
}

/// Some doors stand open and the others are closed, as when the server started.
pub(super) fn return_castle_doors_to_normal(world: &mut World, castle_id: i32) {
    for oid in castle_door_oids(world, castle_id) {
        let is_normally_open = world
            .objects
            .get_component::<Door>(&oid)
            .and_then(|door| world.data.door_data.get(door.door_id))
            .is_some_and(|template| template.open_by_default);
        if is_normally_open {
            crate::game_loop::npc::doors::open_door(world, oid);
        } else {
            crate::game_loop::npc::doors::close_door(world, oid);
        }
    }
}

pub(super) fn damaged_castle_doors(world: &World, castle_id: i32) -> Vec<SavedDoorDamage> {
    castle_door_oids(world, castle_id)
        .into_iter()
        .filter_map(|oid| world.objects.get_component::<Door>(&oid))
        .filter(|door| door.current_hp < door.max_hp)
        .map(|door| SavedDoorDamage {
            door_id: door.door_id,
            hp: door.current_hp,
        })
        .collect()
}

pub(super) fn damage_castle_doors(
    world: &mut World,
    castle_id: i32,
    damaged_doors: &[SavedDoorDamage],
) {
    for oid in castle_door_oids(world, castle_id) {
        let Some(door) = world.objects.get_component_mut::<Door>(&oid) else {
            continue;
        };
        let Some(saved) = damaged_doors.iter().find(|d| d.door_id == door.door_id) else {
            continue;
        };
        door.current_hp = saved.hp.clamp(0, door.max_hp);
        if door.current_hp == 0 {
            crate::game_loop::npc::doors::open_door(world, oid);
        }
    }
}

/// Whether the attacker may attack this door now: a castle's door while its
/// siege runs, unless the attacker or their master defends the castle
/// (`Door.isAutoAttackable`). The attackers of Devastated Castle and of Fortress
/// of the Dead can break the doors during the battle; no other clan hall has doors
/// that can be broken.
pub(crate) fn attackable_door(world: &World, attacker_oid: i32, door_oid: i32) -> bool {
    if !world.objects.has_component::<Door>(&door_oid) {
        return false;
    }
    let player = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
    if let Some(hall_id) = crate::game_loop::hall_siege::hall_of_door(world, door_oid) {
        let clan_id = clan_of_or_zero(world, player);
        return crate::game_loop::hall_siege::is_fought_over_with_camps(hall_id)
            && world
                .hall_sieges
                .get(&hall_id)
                .is_some_and(|s| s.is_in_siege() && s.is_attacker(clan_id));
    }
    crate::game_loop::combat::pvp::active_siege_castle(world, door_oid)
        .is_some_and(|castle_id| !super::is_siege_defender(world, castle_id, player))
}

/// Whether a hit from this attacker damages the door. Only siege weapons damage a wall.
/// The Swoop Cannon is made against people and damages no door at all.
pub(crate) fn can_damage_door(world: &World, attacker_oid: i32, door_oid: i32) -> bool {
    attackable_door(world, attacker_oid, door_oid)
        && !servitor::is_swoop_cannon(world, attacker_oid)
        && (!is_wall(world, door_oid) || servitor::is_siege_weapon(world, attacker_oid))
}

fn is_wall(world: &World, door_oid: i32) -> bool {
    world
        .objects
        .get_component::<Door>(&door_oid)
        .and_then(|d| world.data.door_data.get(d.door_id))
        .is_some_and(|t| t.is_wall)
}

/// Apply siege damage to a door; at 0 HP it's breached (opens). Returns whether
/// it broke on this hit. Every kind of hit goes through here, so this is where
/// [`can_damage_door`] is enforced.
pub(crate) fn damage_door(
    world: &mut World,
    attacker_oid: i32,
    door_oid: i32,
    damage: i32,
) -> bool {
    if !can_damage_door(world, attacker_oid, door_oid) {
        return false;
    }
    let breached = {
        let Some(d) = world.objects.get_component_mut::<Door>(&door_oid) else {
            return false;
        };
        if d.current_hp <= 0 {
            return false; // already breached
        }
        d.current_hp = (d.current_hp - damage).max(0);
        d.current_hp == 0
    };
    if breached {
        // `open_door` broadcasts the new state itself, HP included.
        crate::game_loop::npc::doors::open_door(world, door_oid);
        tell_defenders_of_breach(world, door_oid);
    } else {
        // Java `Door.reduceCurrentHp` → `broadcastStatusUpdate`: the gate's HP
        // and its 0..6 crack grade go out on **every** hit, which is what makes
        // a gate under attack visibly fall apart. Only the breach was announced
        // before, so a besieged gate looked untouched until it burst open.
        crate::game_loop::npc::doors::broadcast_status(world, door_oid);
    }
    breached
}

fn tell_defenders_of_breach(world: &World, door_oid: i32) {
    let message_id = if is_wall(world, door_oid) {
        sm_ids::STONES_AND_MORTAR_TUMBLE_TO_THE_EARTH_THE_CASTLE_WALL_HAS_TAKEN_DAMAGE
    } else {
        sm_ids::THE_CASTLE_GATE_HAS_BEEN_BROKEN_DOWN
    };
    if let Some(castle_id) = crate::game_loop::combat::pvp::active_siege_castle(world, door_oid) {
        announce(world, castle_id, SiegeSide::Defenders, message_id, &[]);
    }
}

pub(crate) fn announce_engraving_started(world: &World, engraver_oid: i32) {
    if let Some(castle_id) = active_siege_castle_of(world, engraver_oid) {
        announce(
            world,
            castle_id,
            SiegeSide::Defenders,
            sm_ids::THE_OPPOSING_CLAN_HAS_STARTED_TO_ENGRAVE_THE_MONUMENT,
            &[],
        );
    }
}

fn active_siege_castle_of(world: &World, object_id: i32) -> Option<i32> {
    let position = maybe_position(world, object_id)?;
    super::active_siege_castle_at(world, position.x, position.y, position.z)
}

/// The engraver's clan takes the castle. Nothing happens if the siege is over by now, if
/// the clan is no longer an attacker, or if the castle changed hands less than five
/// minutes ago.
pub(crate) fn engrave(world: &mut World, player_oid: i32, artifact_oid: i32, side: CastleSide) {
    const MILLIS_BETWEEN_CAPTURES: i64 = 5 * MILLIS_PER_MINUTE;

    let Some(castle_id) = active_siege_castle_of(world, player_oid) else {
        return;
    };
    let is_this_castles_artifact = crate::game_loop::skills::cast::is_artefact(world, artifact_oid)
        && active_siege_castle_of(world, artifact_oid) == Some(castle_id);
    let clan_id = clan_of_or_zero(world, player_oid);
    let now = world.tick;
    let ticks_between_captures = crate::scheduler::ms_to_ticks(MILLIS_BETWEEN_CAPTURES);
    let may_capture = world.sieges.get(&castle_id).is_some_and(|siege| {
        siege.is_attacker(clan_id)
            && siege
                .last_capture_tick
                .is_none_or(|captured_at| now - captured_at >= ticks_between_captures)
    });
    if !is_this_castles_artifact || !may_capture {
        return;
    }
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.last_capture_tick = Some(now);
    }

    let clan_name = world
        .clans
        .get(&clan_id)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    announce(
        world,
        castle_id,
        SiegeSide::Both,
        sm_ids::CLAN_S1_HAS_SUCCEEDED_IN_ENGRAVING_THE_RULER,
        &[SmParam::Text(clan_name)],
    );
    if let Some(castle) = world.castle_mut(castle_id) {
        castle.side = side;
    }
    let _ = world.db.send(DbCommand::UpdateCastleSide {
        castle_id,
        side: side.as_db().to_string(),
    });
    capture(world, castle_id, clan_id);
}

/// Java `Castle.oustAllPlayers()` → `getTeleZone().oustAllPlayers()`: every
/// player standing in the castle's `ResidenceTeleportZone` (the owner-restart
/// territory) is dropped on one of the zone's `<spawn>` points — the inner
/// castle. Used by the mass gatekeeper's `MASS_TELEPORT`.
pub(crate) fn oust_all_players(world: &mut World, castle_id: i32) {
    let Some(zone) = world.data.zone_data.residence_teleport_zone(castle_id) else {
        return;
    };
    if world
        .data
        .zone_data
        .residence_teleport_spawns(castle_id)
        .is_empty()
    {
        return;
    }
    let (min_z, max_z) = (zone.territory.min_z, zone.territory.max_z);
    // Collect first — teleporting mutates the world and re-runs visibility.
    let inside: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<Position>(oid)
                .is_some_and(|p| {
                    p.z >= min_z && p.z <= max_z && zone.territory.contains_2d(p.x, p.y)
                })
        })
        .collect();

    for oid in inside {
        // `ZoneRespawn.getSpawnLoc()` picks a random point per player.
        let spawns: Vec<(i32, i32, i32)> = world
            .data
            .zone_data
            .residence_teleport_spawns(castle_id)
            .to_vec();
        let idx = world.roll(spawns.len() as i32) as usize;
        let (x, y, z) = spawns[idx];
        crate::game_loop::death::teleport_player(world, oid, x, y, z);
    }
}
