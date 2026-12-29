//! The battlefield NPCs: control/flame towers, siege guards, siege flags
//! and the advanced headquarter.

use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::player::{AdvancedHeadquarter, HeadquartersAttackWarning};
use crate::model::components::space::Position;
use crate::model::siege::{BattlefieldNpc, SiegeClanType, SiegeSide, SiegeSpawn};
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

enum TowerType {
    /// The defenders are resurrected while two of them stand.
    Life,
    /// Keeps the castle's traps working.
    Flame,
}

/// Spawn a set of siege NPCs (the stationed guards / control + flame towers)
/// onto the battlefield, tracking their object ids on the siege for despawn at
/// the end. NPCs carry their template AI, so aggressive guards engage attackers.
pub(super) fn spawn_siege_npcs(world: &mut World, castle_id: i32, spawns: &[SiegeSpawn]) {
    for &spawn in spawns {
        spawn_siege_npc(world, castle_id, spawn);
    }
}

pub(super) fn spawn_siege_npc(world: &mut World, castle_id: i32, spawn: SiegeSpawn) -> Option<i32> {
    let oid = crate::game_loop::npc::spawn_npc_at(
        world,
        spawn.npc_id,
        spawn.x,
        spawn.y,
        spawn.z,
        spawn.heading,
    )?;
    crate::game_loop::npc::introduce_npc(world, oid);
    // Java `spawnControlTower` counts the live control towers.
    let is_control_tower = world
        .data
        .npc_data
        .get(spawn.npc_id)
        .is_some_and(|t| t.type_name == "ControlTower");
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.spawned_npcs.push(oid);
        siege.battlefield_npcs.push(BattlefieldNpc {
            spawn,
            npc_oid: Some(oid),
        });
        if is_control_tower {
            siege.control_tower_count += 1;
        }
    }
    Some(oid)
}

/// The castle whose siege is **currently running** over `(x, y, z)` — the siege
/// zone lookup plus the `in_progress` test every "is this spot a live
/// battlefield" check needs.
pub(crate) fn active_siege_castle_at(world: &World, x: i32, y: i32, z: i32) -> Option<i32> {
    let castle_id = world.data.zone_data.siege_castle_at(x, y, z)?;
    world
        .sieges
        .get(&castle_id)
        .filter(|s| s.in_progress)
        .map(|_| castle_id)
}

/// The battlefield whose battle runs at `(x, y, z)`: a castle's id, or a
/// siegable clan hall's (CT_0 `SiegeZone.isActive()`, which both kinds of
/// siege share). The two id ranges do not overlap.
pub(crate) fn active_siege_field_at(world: &World, x: i32, y: i32, z: i32) -> Option<i32> {
    active_siege_castle_at(world, x, y, z)
        .or_else(|| crate::game_loop::hall_siege::active_hall_at(world, x, y, z))
}

fn tower_type(world: &World, npc_oid: i32) -> Option<TowerType> {
    match npc_template(world, npc_oid)?.type_name.as_str() {
        "ControlTower" => Some(TowerType::Life),
        "FlameTower" => Some(TowerType::Flame),
        _ => None,
    }
}

/// Only the attackers of a running siege can attack its towers.
pub(crate) fn attackable_siege_tower(world: &World, npc_oid: i32, attacker_oid: i32) -> bool {
    if tower_type(world, npc_oid).is_none() {
        return false;
    }
    let attacking_player = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, attacking_player);
    crate::game_loop::combat::pvp::active_siege_castle(world, npc_oid)
        .and_then(|castle_id| world.sieges.get(&castle_id))
        .is_some_and(|siege| siege.is_attacker(clan_id))
}

/// Without a flame tower its traps stop. With fewer than two life towers the
/// defenders are no longer resurrected.
pub(crate) fn killed_siege_tower(world: &mut World, npc_oid: i32) {
    let Some(tower_type) = tower_type(world, npc_oid) else {
        return;
    };
    let fallen = world.sieges.values().find_map(|siege| {
        let npc = siege
            .battlefield_npcs
            .iter()
            .find(|npc| npc.npc_oid == Some(npc_oid))?;
        Some((siege.castle_id, npc.spawn))
    });
    let Some((castle_id, spawn)) = fallen else {
        return;
    };
    match tower_type {
        TowerType::Flame => super::traps::turn_off_traps_of_tower(world, castle_id, &spawn),
        TowerType::Life => killed_life_tower(world, castle_id),
    }
}

fn killed_life_tower(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    siege.control_tower_count = (siege.control_tower_count - 1).max(0);
    if siege.control_tower_count == 1 {
        super::announce(
            world,
            castle_id,
            SiegeSide::Defenders,
            sm_ids::THE_GUARDIAN_TOWER_HAS_BEEN_DESTROYED_AND_RESURRECTION_IS_NOT_POSSIBLE,
            &[],
        );
    }
}

const HEADQUARTERS_NPC_ID: i32 = 35062;

/// The siege that a clan builds its headquarters for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeadquartersField {
    Castle(i32),
    ClanHall(i32),
}

/// The siege for which this player may build a headquarters here, or the message that
/// refuses it. There is no message for someone who does not lead a clan.
pub(crate) fn headquarters_field(
    world: &World,
    player_oid: i32,
) -> Result<HeadquartersField, Option<i16>> {
    const MIN_DISTANCE_TO_NEXT_HEADQUARTERS: f64 = 200.0;

    let clan_id = crate::game_loop::clans::led_clan_id(world, player_oid).ok_or(None)?;
    let Position { x, y, z, .. } = maybe_position(world, player_oid).ok_or(None)?;
    if !world.data.zone_data.in_hq_zone(x, y, z) {
        return Err(Some(sm_ids::YOU_CANNOT_SET_UP_A_BASE_HERE));
    }
    if !headquarters_of_clan(world, clan_id).is_empty() {
        return Err(Some(
            sm_ids::YOU_CANNOT_BUILD_ANOTHER_HEADQUARTERS_SINCE_ONE_ALREADY_EXISTS,
        ));
    }
    let field = attacked_field_at(world, clan_id, (x, y, z)).ok_or(Some(
        sm_ids::BECAUSE_YOUR_CLAN_IS_NOT_CURRENTLY_ON_THE_OFFENSIVE_IN_A_CLAN_HALL_SIEGE_WAR_IT_CANNOT_SUMMON_ITS_BASE_CAMP,
    ))?;
    let is_too_close = headquarters_on_field(world, field)
        .into_iter()
        .filter_map(|flag_oid| maybe_position(world, flag_oid))
        .any(|flag| {
            f64::from(flag.x - x).hypot(f64::from(flag.y - y)) <= MIN_DISTANCE_TO_NEXT_HEADQUARTERS
        });
    if is_too_close {
        return Err(Some(
            sm_ids::YOU_MAY_NOT_BUILD_YOUR_HEADQUARTERS_IN_CLOSE_PROXIMITY_TO_ANOTHER_HEADQUARTERS,
        ));
    }
    Ok(field)
}

fn attacked_field_at(
    world: &World,
    clan_id: i32,
    (x, y, z): (i32, i32, i32),
) -> Option<HeadquartersField> {
    const HALL_RANGE: f64 = 10_000.0;

    if let Some(castle_id) = active_siege_castle_at(world, x, y, z) {
        return world.sieges[&castle_id]
            .is_attacker(clan_id)
            .then_some(HeadquartersField::Castle(castle_id));
    }
    let hall_id = crate::game_loop::hall_siege::nearby_hall(world, x, y, HALL_RANGE)
        .filter(|&hall_id| crate::game_loop::hall_siege::is_fought_over_with_camps(hall_id))?;
    world
        .hall_sieges
        .get(&hall_id)
        .filter(|hall| hall.is_in_siege() && hall.is_attacker(clan_id))
        .map(|_| HeadquartersField::ClanHall(hall_id))
}

fn headquarters_on_field(world: &World, field: HeadquartersField) -> Vec<i32> {
    match field {
        HeadquartersField::Castle(castle_id) => world
            .sieges
            .get(&castle_id)
            .into_iter()
            .flat_map(|siege| siege.flags.iter().map(|&(_, flag_oid)| flag_oid))
            .collect(),
        HeadquartersField::ClanHall(hall_id) => world
            .hall_sieges
            .get(&hall_id)
            .into_iter()
            .flat_map(|hall| hall.flags.values().flatten().copied())
            .collect(),
    }
}

/// The clan leader finished building the headquarters. The conditions are tested once
/// more, because they may have changed during the cast.
pub(crate) fn place_siege_flag(world: &mut World, player_oid: i32, advanced: bool) -> bool {
    const HEIGHT_ABOVE_GROUND: i32 = 50;

    let field = match headquarters_field(world, player_oid) {
        Ok(field) => field,
        Err(refusal) => {
            if let Some(message_id) = refusal {
                send_sm_bare_to_player(world, player_oid, message_id);
            }
            return false;
        }
    };
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, player_oid);
    let Some(player_position) = maybe_position(world, player_oid) else {
        return false;
    };
    let place = (
        player_position.x,
        player_position.y,
        player_position.z + HEIGHT_ABOVE_GROUND,
        player_position.heading,
    );
    match field {
        HeadquartersField::Castle(castle_id) => {
            plant_headquarters(world, castle_id, clan_id, place, advanced).is_some()
        }
        HeadquartersField::ClanHall(hall_id) => {
            let Some(flag_oid) = spawn_headquarters(world, place, advanced) else {
                return false;
            };
            if let Some(hall) = world.hall_sieges.get_mut(&hall_id) {
                hall.flags.entry(clan_id).or_default().push(flag_oid);
            }
            true
        }
    }
}

fn spawn_headquarters(
    world: &mut World,
    (x, y, z, heading): (i32, i32, i32, i32),
    advanced: bool,
) -> Option<i32> {
    let flag_oid =
        crate::game_loop::npc::spawn_npc_at(world, HEADQUARTERS_NPC_ID, x, y, z, heading)?;
    crate::game_loop::npc::introduce_npc(world, flag_oid);
    if advanced {
        world.objects.add_components(&flag_oid, AdvancedHeadquarter);
    }
    Some(flag_oid)
}

pub(super) fn plant_headquarters(
    world: &mut World,
    castle_id: i32,
    clan_id: i32,
    place: (i32, i32, i32, i32),
    advanced: bool,
) -> Option<i32> {
    let flag_oid = spawn_headquarters(world, place, advanced)?;
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.add_flag(clan_id, flag_oid);
        // A headquarters that still stands at the end of the siege goes with the other NPCs.
        siege.spawned_npcs.push(flag_oid);
    }
    Some(flag_oid)
}

/// The Swoop Cannon is made against people and does not damage a headquarters.
pub(crate) fn is_harmless_to_headquarters(world: &World, npc_oid: i32, attacker_oid: i32) -> bool {
    is_headquarters(world, npc_oid)
        && crate::game_loop::servitor::is_swoop_cannon(world, attacker_oid)
}

fn is_headquarters(world: &World, npc_oid: i32) -> bool {
    npc_template(world, npc_oid).is_some_and(|t| t.id == HEADQUARTERS_NPC_ID)
}

/// Tells a clan that its headquarters is hit, at most once in 30 seconds.
pub(crate) fn warn_of_attack_on_headquarters(world: &mut World, npc_oid: i32) {
    const MILLIS_BETWEEN_WARNINGS: i64 = 30 * crate::game_loop::time::MILLIS_PER_SECOND;

    if !is_headquarters(world, npc_oid) {
        return;
    }
    let Some(clan_id) = clan_of_headquarters(world, npc_oid) else {
        return;
    };
    let now = world.tick;
    let ticks_between_warnings = crate::scheduler::ms_to_ticks(MILLIS_BETWEEN_WARNINGS);
    let was_warned_recently = world
        .objects
        .get_component::<HeadquartersAttackWarning>(&npc_oid)
        .is_some_and(|warning| now - warning.sent_at_tick < ticks_between_warnings);
    if was_warned_recently {
        return;
    }
    world
        .objects
        .add_components(&npc_oid, HeadquartersAttackWarning { sent_at_tick: now });
    let message = server_packets::system_message_with(sm_ids::YOUR_BASE_IS_BEING_ATTACKED, &[]);
    crate::game_loop::clans::broadcast_to_clan(world, clan_id, &message);
}

fn clan_of_headquarters(world: &World, flag_oid: i32) -> Option<i32> {
    let castle_flags = world
        .sieges
        .values()
        .flat_map(|siege| siege.flags.iter().copied());
    let hall_flags = world
        .hall_sieges
        .values()
        .flat_map(|hall| &hall.flags)
        .flat_map(|(clan_id, flags)| flags.iter().map(|flag| (*clan_id, *flag)));
    castle_flags
        .chain(hall_flags)
        .find(|(_, oid)| *oid == flag_oid)
        .map(|(clan_id, _)| clan_id)
}

/// The headquarters flags that a clan has standing in the sieges of castles and
/// clan halls.
pub(crate) fn headquarters_of_clan(world: &World, clan_id: i32) -> Vec<i32> {
    if clan_id == 0 {
        return Vec::new();
    }
    let castle_flags = world
        .sieges
        .values()
        .filter(|siege| siege.in_progress)
        .flat_map(|siege| &siege.flags)
        .filter(|&&(owner_clan_id, _)| owner_clan_id == clan_id)
        .map(|&(_, oid)| oid);
    castle_flags
        .chain(crate::game_loop::hall_siege::headquarters_of_clan(
            world, clan_id,
        ))
        .collect()
}

/// Whether an NPC is a registered HQ flag standing in an active siege —
/// attackable so defenders can destroy it (Java `SiegeFlag.isAutoAttackable`).
pub(crate) fn attackable_siege_flag(world: &World, npc_oid: i32) -> bool {
    world
        .sieges
        .values()
        .any(|s| s.in_progress && s.flags.iter().any(|&(_, oid)| oid == npc_oid))
        || world
            .hall_sieges
            .values()
            .any(|s| s.is_in_siege() && s.flags.values().any(|oids| oids.contains(&npc_oid)))
}

/// Java `Siege.killedFlag` — a defender destroyed an attacker's HQ flag; drop it
/// so the attacker loses that respawn point.
pub(crate) fn killed_siege_flag(world: &mut World, npc_oid: i32) {
    for siege in world.sieges.values_mut() {
        if siege.remove_flag(npc_oid) {
            return;
        }
    }
    for siege in world.hall_sieges.values_mut() {
        if siege.remove_flag(npc_oid).is_some() {
            return;
        }
    }
}

/// Whether `player_oid`'s clan defends `castle_id` — the castle owner or a
/// registered defender clan (Java `Siege.checkIsDefender`, which counts the
/// owner). Non-players and clanless players are never defenders.
pub(crate) fn is_siege_defender(world: &World, castle_id: i32, player_oid: i32) -> bool {
    let Some(clan_id) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.clan_id)
    else {
        return false;
    };
    is_defending_clan(world, castle_id, clan_id)
}

pub(super) fn is_defending_clan(world: &World, castle_id: i32, clan_id: i32) -> bool {
    if clan_id == 0 {
        return false;
    }
    if world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.castle_id == castle_id)
    {
        return true;
    }
    world.sieges.get(&castle_id).is_some_and(|s| {
        s.clans.iter().any(|c| {
            c.clan_id == clan_id && matches!(c.kind, SiegeClanType::Owner | SiegeClanType::Defender)
        })
    })
}

/// The castle or clan hall whose active siege a stationed guard (`Defender`)
/// is standing in, if any — the guard's employer.
pub(crate) fn active_siege_guard_field(world: &World, guard_oid: i32) -> Option<i32> {
    // No siege state anywhere (the overwhelming majority of uptime) answers
    // every guard with one map probe, and the `Defender` type test reads the
    // fact memoized on the `Npc` core instead of the template.
    if world.sieges.is_empty() && world.hall_sieges.is_empty() {
        return None;
    }
    let is_guard = world
        .objects
        .get_component::<crate::model::npc::Npc>(&guard_oid)
        .is_some_and(|n| n.is_defender(world));
    if !is_guard {
        return None;
    }
    let pos = world.objects.get_component::<Position>(&guard_oid)?;
    active_siege_field_at(world, pos.x, pos.y, pos.z)
}

/// Whether a stationed siege guard (`Defender`) is attackable by `attacker_oid`:
/// the guard stands in an active siege zone and the attacker is not one of that
/// castle's defenders (Java `Defender.isAutoAttackable` — attackable during the
/// siege by anyone who isn't a registered defender of this field). The same
/// predicate decides who a guard aggros (its enemies).
///
/// A clan hall's guards follow CT_0 `Defender.isAutoAttackable` to the letter:
/// they are enemies of players outside every siege and of other fields'
/// defenders, but not of the hall's attackers (siege state 1), who must force
/// the attack.
pub(crate) fn attackable_siege_guard(world: &World, guard_oid: i32, attacker_oid: i32) -> bool {
    match active_siege_guard_field(world, guard_oid) {
        Some(hall_id) if world.hall_sieges.contains_key(&hall_id) => {
            let owner = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
            world
                .objects
                .get_component::<Player>(&owner)
                .is_some_and(|p| {
                    p.siege_state == 0
                        || (p.siege_state == 2
                            && p.siege_side != hall_id
                            && !(81..=89).contains(&p.siege_side))
                })
        }
        Some(castle_id) => !is_siege_defender(world, castle_id, attacker_oid),
        None => false,
    }
}
