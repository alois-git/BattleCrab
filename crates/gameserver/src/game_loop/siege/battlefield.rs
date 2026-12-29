//! The battlefield NPCs: control/flame towers, siege guards, siege flags
//! and the advanced headquarter.

use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::player::AdvancedHeadquarter;
use crate::model::components::space::Position;
use crate::model::siege::{BattlefieldNpc, SiegeClanType, SiegeSpawn};
use crate::network::server_packets::sm_ids;
use crate::world::World;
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

/// Whether an NPC is a siege tower (control / flame) standing in an active
/// siege zone — attackable so attackers can tear it down.
pub(crate) fn attackable_siege_tower(world: &World, npc_oid: i32) -> bool {
    npc_template(world, npc_oid)
        .is_some_and(|t| matches!(t.type_name.as_str(), "ControlTower" | "FlameTower"))
        && crate::game_loop::combat::pvp::active_siege_castle(world, npc_oid).is_some()
}

/// Java `Siege.killedCT` — a control tower fell; decrement its castle's live
/// count. With fewer than two, defenders are no longer resurrected.
pub(crate) fn killed_control_tower(world: &mut World, npc_oid: i32) {
    let is_ct = npc_template(world, npc_oid).is_some_and(|t| t.type_name == "ControlTower");
    if !is_ct {
        return;
    }
    let Some(pos) = maybe_position(world, npc_oid) else {
        return;
    };
    let Some(castle_id) = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z) else {
        return;
    };
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.control_tower_count = (siege.control_tower_count - 1).max(0);
    }
}

/// Siege.ini `MaxFlags` (dist default) — HQ flags a clan may plant at once.
const FLAG_MAX_COUNT: i32 = 1;
/// Java `HeadquarterCreate.HQ_NPC_ID` — the "Headquarters" siege flag NPC.
const HQ_NPC_ID: i32 = 35062;

/// Java `HeadquarterCreate.instant` + `BuildCampSkillCondition`: the leader of an
/// attacker clan plants an HQ flag in the siege zone, becoming the clan's respawn
/// point until a defender destroys it. Returns whether a flag was placed.
pub(crate) fn place_siege_flag(world: &mut World, player_oid: i32, advanced: bool) -> bool {
    let Some(clan_id) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.clan_id)
    else {
        return false;
    };
    let Some((x, y, z, heading)) = world
        .objects
        .get_component::<Position>(&player_oid)
        .map(|p| (p.x, p.y, p.z, p.heading))
    else {
        return false;
    };
    // `HeadquarterCreate`: caster must be a clan leader (leaderId == objectId;
    // a player's object id is its char id).
    if clan_id == 0 || world.clans.get(&clan_id).map(|c| c.leader_id) != Some(player_oid) {
        return false;
    }
    // `BuildCampSkillCondition`: an active siege at this spot where the clan is
    // registered as an attacker.
    let Some(castle_id) = world.data.zone_data.siege_castle_at(x, y, z) else {
        return place_hall_flag(world, player_oid, clan_id, (x, y, z, heading), advanced);
    };
    let ok = world.sieges.get(&castle_id).is_some_and(|s| {
        s.in_progress
            && s.clans
                .iter()
                .any(|c| c.clan_id == clan_id && c.kind == SiegeClanType::Attacker)
            && s.flag_count(clan_id) < FLAG_MAX_COUNT // getNumFlags < MaxFlags
    });
    if !ok {
        return false;
    }
    // …and its **last** gate, which is the one with its own message: the camp
    // may only go up inside the battlefield's marked headquarters areas
    // (`isInsideZone(ZoneId.HQ)`, `castle_hq.xml` — 19 patches across the
    // castles). Without it a base camp could be planted in the courtyard.
    if world.data.zone_data.hq_castle_at(x, y, z) != Some(castle_id) {
        send_sm_bare_to_player(world, player_oid, sm_ids::YOU_CANNOT_SET_UP_A_BASE_HERE);
        return false;
    }
    // Plant it at z+50 (Java `spawnMe(x, y, z + 50)`) and register it.
    plant_headquarters(world, castle_id, clan_id, (x, y, z + 50, heading), advanced).is_some()
}

pub(super) fn plant_headquarters(
    world: &mut World,
    castle_id: i32,
    clan_id: i32,
    (x, y, z, heading): (i32, i32, i32, i32),
    advanced: bool,
) -> Option<i32> {
    let oid = crate::game_loop::npc::spawn_npc_at(world, HQ_NPC_ID, x, y, z, heading)?;
    crate::game_loop::npc::introduce_npc(world, oid);
    // `new SiegeFlag(player, template, isAdvanced)` — skill 326's flag is the
    // same NPC (35062) but takes half damage. See `AdvancedHeadquarter` and
    // docs/CUSTOM_DIST_DEVIATIONS.md for why this halves rather than
    // reproducing Java's arithmetic.
    if advanced {
        world.objects.add_components(&oid, AdvancedHeadquarter);
    }
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.add_flag(clan_id, oid);
        // Tracked for cleanup too, so a flag still standing at siege end is
        // despawned with the rest (`removeFlags`).
        siege.spawned_npcs.push(oid);
    }
    Some(oid)
}

/// `BuildCampSkillCondition` + `HeadquarterCreate` at a siegable clan hall:
/// the hall within 10 000 must be under siege with the clan attacking, below
/// Siege.ini's flag limit, and the caster inside a headquarters patch.
fn place_hall_flag(
    world: &mut World,
    player_oid: i32,
    clan_id: i32,
    (x, y, z, heading): (i32, i32, i32, i32),
    advanced: bool,
) -> bool {
    let Some(hall_id) = crate::game_loop::hall_siege::nearby_hall(world, x, y, 10_000.0) else {
        return false;
    };
    let has_camps = crate::game_loop::hall_siege::is_fought_over_with_camps(hall_id);
    let siege = world.hall_sieges.get(&hall_id).filter(|_| has_camps);
    let ok = siege.is_some_and(|s| {
        s.is_in_siege() && s.is_attacker(clan_id) && (s.flag_count(clan_id) as i32) < FLAG_MAX_COUNT
    });
    if !ok {
        return false;
    }
    if !world.data.zone_data.in_hq_zone(x, y, z) {
        send_sm_bare_to_player(world, player_oid, sm_ids::YOU_CANNOT_SET_UP_A_BASE_HERE);
        return false;
    }
    let Some(oid) = crate::game_loop::npc::spawn_npc_at(world, HQ_NPC_ID, x, y, z + 50, heading)
    else {
        return false;
    };
    crate::game_loop::npc::introduce_npc(world, oid);
    if advanced {
        world.objects.add_components(&oid, AdvancedHeadquarter);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flags.entry(clan_id).or_default().push(oid);
    }
    true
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
            world.objects.get_component::<Player>(&owner).is_some_and(|p| {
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
