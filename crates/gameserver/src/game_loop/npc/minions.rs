//! Minions: monsters that belong to a leader, such as a raid boss.
//!
//! - The leader appears: [`spawn_minions`] places its minions around it.
//! - A minion dies: [`on_minion_die`] brings it back later if the leader is still alive.
//! - The leader dies: [`on_master_die`] removes the minions of a raid boss at once. Those
//!   of an ordinary leader go as soon as they are not fighting, as in the C4 script
//!   `party_private`.
//! - One of them is attacked: [`on_assist`] makes the others help.

use crate::data::npc_data::MinionHolder;
use crate::game_loop;
use crate::game_loop::hall_siege::fortress_of_resistance::ATTACKING_NURKA;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::ai::set_attack_intention;
use crate::game_loop::npc::is_raid_npc;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::npc::npc_template;
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::raid_curse;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::combat::Casting;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::npc;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::scripts::queen_ant;
use crate::world::World;
use commons::util::rnd;

/// How far around the leader its minions appear.
const SPAWN_OFFSET: i32 = 200;

/// Spawns the missing minions of a leader and returns how many. Only the group "Privates"
/// is spawned. Other groups are chosen by scripts with [`spawn_minion_group`].
pub(crate) fn spawn_minions(world: &mut World, master_oid: i32) -> usize {
    spawn_minion_group(world, master_oid, "Privates")
}

/// Spawns the missing minions of one group.
pub(crate) fn spawn_minion_group(world: &mut World, master_oid: i32, group: &str) -> usize {
    if is_dead(world, master_oid) {
        return 0;
    }
    let Some(master_npc_id) = npc_id_of(world, master_oid) else {
        return 0;
    };
    let Some(entries) = world.data.npc_data.get(master_npc_id).map(|t| {
        t.minions
            .iter()
            .filter(|m| m.group == group)
            .cloned()
            .collect::<Vec<_>>()
    }) else {
        return 0;
    };
    if entries.is_empty() {
        return 0;
    }

    let mut placed = 0;
    for entry in entries {
        let alive = count_alive_minions(world, master_oid, entry.npc_id);
        for _ in alive..entry.count.max(0) {
            if spawn_one_minion(world, master_oid, entry.npc_id) {
                placed += 1;
            }
        }
    }
    // Counted here for the log at the server start, because minions can also be placed by a
    // script.
    world.minions_placed += placed;
    placed
}

/// Places one more minion next to its leader, even if the leader already has all of them.
/// Scripts use it for leaders that call for help.
pub(crate) fn add_minion(world: &mut World, master_oid: i32, npc_id: i32) -> bool {
    if is_dead(world, master_oid) {
        return false;
    }
    spawn_one_minion(world, master_oid, npc_id)
}

/// How many minions with this id the leader has. It only looks at the leader's own list. A
/// search through all NPCs would make the server start very slow.
fn count_alive_minions(world: &World, master_oid: i32, npc_id: i32) -> i32 {
    let Some(roster) = world.objects.get_component::<Minions>(&master_oid) else {
        return 0;
    };
    roster
        .0
        .iter()
        .filter(|&&oid| {
            world
                .objects
                .get_component::<npc::Npc>(&oid)
                .is_some_and(|n| n.npc_id == npc_id)
                && world
                    .objects
                    .get_component::<Vitals>(&oid)
                    .is_some_and(|v| !v.dead)
        })
        .count() as i32
}

/// Live members of a leader's escort, from its roster.
pub(crate) fn live_pack(world: &World, master_oid: i32) -> Vec<i32> {
    let Some(roster) = world.objects.get_component::<Minions>(&master_oid) else {
        return Vec::new();
    };
    roster
        .0
        .iter()
        .copied()
        .filter(|oid| {
            world
                .objects
                .get_component::<Vitals>(oid)
                .is_some_and(|v| !v.dead)
        })
        .collect()
}

/// Places a minion in a ring around its leader.
fn spawn_one_minion(world: &mut World, master_oid: i32, minion_npc_id: i32) -> bool {
    let Some(master_pos) = maybe_position(world, master_oid) else {
        return false;
    };
    let min_radius = npc_template(world, master_oid)
        .map(|t| t.collision_radius as i32 + 30)
        .unwrap_or(30);

    let mut new_x = rnd::get_range(min_radius * 2, (SPAWN_OFFSET * 2).max(min_radius * 2 + 1));
    let mut new_y = rnd::get_range(new_x, (SPAWN_OFFSET * 2).max(new_x + 1));
    new_y = (((new_y * new_y) - (new_x * new_x)) as f64).sqrt() as i32;

    new_x = if new_x > (SPAWN_OFFSET + min_radius) {
        master_pos.x + new_x - SPAWN_OFFSET
    } else {
        master_pos.x - new_x + min_radius
    };
    new_y = if new_y > (SPAWN_OFFSET + min_radius) {
        master_pos.y + new_y - SPAWN_OFFSET
    } else {
        master_pos.y - new_y + min_radius
    };

    // The point may be behind a wall or over a hole.
    let (x, y, z) = if npc_template(world, master_oid).is_some_and(|t| t.flying) {
        (new_x, new_y, master_pos.z)
    } else {
        world.geo.get_valid_location(
            master_pos.x,
            master_pos.y,
            master_pos.z,
            new_x,
            new_y,
            master_pos.z,
        )
    };
    let place = Position {
        x,
        y,
        z,
        ..master_pos
    };
    spawn_minion_at(world, master_oid, minion_npc_id, place).is_some()
}

/// Places one more minion of the leader at this point and returns its object id.
pub(crate) fn spawn_minion_at(
    world: &mut World,
    master_oid: i32,
    minion_npc_id: i32,
    place: Position,
) -> Option<i32> {
    let Position { x, y, z, heading } = place;
    let oid = game_loop::npc::spawn_unseen_minion_at(world, minion_npc_id, x, y, z, heading)?;
    world.objects.add_components(&oid, MinionOf(master_oid));
    clear_champion_for_raid_minion(world, master_oid, oid);
    game_loop::npc::introduce_npc(world, oid);
    match world.objects.get_component_mut::<Minions>(&master_oid) {
        Some(roster) => roster.0.push(oid),
        None => world
            .objects
            .add_components(&master_oid, Minions(vec![oid])),
    }
    Some(oid)
}

/// The minion of a raid boss cannot be a champion, but at its spawn it was not yet known as
/// one. This takes the champion away again before any client has seen it.
fn clear_champion_for_raid_minion(world: &mut World, master_oid: i32, minion_oid: i32) {
    if is_raid_npc(world, master_oid) {
        make_raid_minion(world, minion_oid);
    }
}

/// Marks a monster as the minion of a raid boss, even if it has no leader.
pub(crate) fn make_raid_minion(world: &mut World, minion_oid: i32) {
    world.objects.add_components(&minion_oid, RaidMinion);
    let Some(npc_id) = world
        .objects
        .get_component_mut::<npc::Npc>(&minion_oid)
        .map(|npc| {
            npc.champion = false;
            npc.npc_id
        })
    else {
        return;
    };
    // The stats still contain the champion bonus, so they are computed again.
    let Some(t) = world.data.npc_data.get(npc_id).cloned() else {
        return;
    };
    // The minions of a raid boss have the same stat multipliers as the boss.
    let mods = crate::model::npc_stats::NpcStatMods::of(&world.cfg, false, true);
    super::recompute_npc_stats(&mut world.objects, &world.data, minion_oid, &t, mods);
}

/// Plans the return of a dead minion. `CustomMinionsRespawnTime` comes first, and 0 there
/// means never. Otherwise a raid boss has one time for all, and the minion of an ordinary
/// leader or of the attacking Nurka has its own, as in C4 `party_leader`.
pub(crate) fn on_minion_die(world: &mut World, minion_oid: i32) {
    let Some(master_oid) = world
        .objects
        .get_component::<MinionOf>(&minion_oid)
        .map(|m| m.0)
    else {
        return;
    };
    let Some(minion_npc_id) = npc_id_of(world, minion_oid) else {
        return;
    };

    if is_dead(world, master_oid) {
        return;
    }
    let master_is_raid = npc_template(world, master_oid)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"));

    let delay_ms = match world
        .cfg
        .npc
        .custom_minions_respawn_time
        .get(&minion_npc_id)
    {
        Some(&secs) => secs * 1000,
        None if master_is_raid => {
            raid_minion_delay_ms(world, master_oid, minion_npc_id).unwrap_or(0)
        }
        None if is_ordinary_monster(world, master_oid)
            || npc_id_of(world, master_oid) == Some(ATTACKING_NURKA) =>
        {
            escort_entry(world, master_oid, minion_npc_id).map_or(0, |entry| entry.respawn_secs)
                * 1000
        }
        None => 0,
    };
    if delay_ms > 0 {
        respawn_minion_after(world, minion_oid, delay_ms);
    }
}

const NURSE_ANT_RETURN_MS: i32 = 10_000;

/// How many minions this boss has called back.
#[derive(Debug, Default, Clone, Copy, bevy_ecs::component::Component)]
struct CalledBackMinions(i32);

/// C4: a raid boss's minion returns after 270 to 329 seconds. Ixion has faster
/// minions, but he calls back only a limited number.
fn raid_minion_delay_ms(world: &mut World, boss: i32, minion_npc_id: i32) -> Option<i32> {
    if minion_npc_id == queen_ant::NURSE_ANT {
        return Some(NURSE_ANT_RETURN_MS);
    }
    if minion_npc_id == queen_ant::ROYAL_GUARD_ANT
        || npc_id_of(world, boss) == Some(crate::scripts::core_boss::CORE)
    {
        return Some(guard_of_grand_boss_delay_ms());
    }
    let limit = npc_template(world, boss)?.ai_param_i32("MaxPrivateNumber", 0);
    if limit > 0 {
        let entry_ms = escort_entry(world, boss, minion_npc_id)?.respawn_secs * 1000;
        let called_back = world
            .objects
            .get_component::<CalledBackMinions>(&boss)
            .map_or(0, |count| count.0);
        world
            .objects
            .add_components(&boss, CalledBackMinions(called_back + 1));
        return (called_back < limit).then_some(entry_ms);
    }
    let average_ms = world.cfg.npc.raid_minion_respawn_time;
    let spread_ms = average_ms / 10;
    Some(average_ms - spread_ms + rnd::get((2 * spread_ms).max(1)))
}

/// The royal guards of Queen Ant and the guards of Core return after 280 to 319
/// seconds.
fn guard_of_grand_boss_delay_ms() -> i32 {
    (280 + rnd::get(40)) * 1000
}

fn escort_entry(world: &World, leader: i32, minion_npc_id: i32) -> Option<&MinionHolder> {
    npc_template(world, leader)?
        .minions
        .iter()
        .find(|entry| entry.group == "Privates" && entry.npc_id == minion_npc_id)
}

/// Brings a dead minion back after the time that a script says.
fn respawn_minion_after(world: &mut World, minion_oid: i32, delay_ms: i32) {
    let Some(MinionOf(master_oid)) = world.objects.get_component(&minion_oid).copied() else {
        return;
    };
    let Some(minion_npc_id) = npc_id_of(world, minion_oid) else {
        return;
    };
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms).max(1),
        ScheduledTask::MinionRespawn {
            master_object_id: master_oid,
            minion_npc_id,
        },
    );
}

/// Brings one minion back, unless its leader is gone or already has all its minions.
pub(crate) fn handle_minion_respawn(world: &mut World, master_object_id: i32, minion_npc_id: i32) {
    if is_dead(world, master_object_id) {
        return;
    }
    let full_count: i32 = npc_template(world, master_object_id).map_or(0, |t| {
        t.minions
            .iter()
            .filter(|m| m.group == "Privates" && m.npc_id == minion_npc_id)
            .map(|m| m.count)
            .sum()
    });
    if count_alive_minions(world, master_object_id, minion_npc_id) < full_count {
        spawn_one_minion(world, master_object_id, minion_npc_id);
    }
}

/// The leader has died. The minions of a raid boss disappear with it, and with
/// `ForceDeleteMinions` all others too. Otherwise they stay until their fight is over.
pub(crate) fn on_master_die(world: &mut World, master_oid: i32) {
    let is_raid = npc_template(world, master_oid)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"));
    let is_whole_pack_leaving = is_raid || world.cfg.npc.force_delete_minions;
    for minion in live_pack(world, master_oid) {
        if is_whole_pack_leaving {
            game_loop::npc::despawn_npc_by_oid(world, minion);
        } else if is_ordinary_monster(world, minion) {
            schedule_orphan_check(world, minion);
        }
    }
}

/// Removes the minions of this leader at once, even if they are fighting.
pub(crate) fn despawn_pack(world: &mut World, leader_oid: i32) {
    for minion in live_pack(world, leader_oid) {
        game_loop::npc::despawn_npc_by_oid(world, minion);
    }
}

/// A leader that leaves without dying, for example at the end of the night,
/// also comes back with a new escort.
pub(crate) fn on_living_leader_removed(world: &mut World, leader_oid: i32) {
    for minion in live_pack(world, leader_oid) {
        if is_ordinary_monster(world, minion) {
            schedule_orphan_check(world, minion);
        }
    }
}

/// C4 `party_private` looks at its leader every 20 seconds.
const ORPHAN_CHECK_PERIOD_TICKS: u64 = 20 * TICKS_PER_SECOND;

fn schedule_orphan_check(world: &mut World, minion_oid: i32) {
    world.scheduler.schedule(
        world.tick + ORPHAN_CHECK_PERIOD_TICKS,
        ScheduledTask::OrphanedMinionCheck {
            minion_object_id: minion_oid,
        },
    );
}

/// A minion without a leader disappears once it neither fights nor casts.
/// Otherwise the leader would come back with a new escort beside the old one.
pub(crate) fn handle_orphan_check(world: &mut World, minion_oid: i32) {
    let Some(&MinionOf(leader)) = world.objects.get_component(&minion_oid) else {
        return;
    };
    if is_dead(world, minion_oid) || !is_dead(world, leader) {
        return;
    }
    let is_busy = world.objects.has_component::<Casting>(&minion_oid)
        || world
            .objects
            .get_component::<npc::NpcAi>(&minion_oid)
            .is_some_and(|ai| ai.intention == npc::NpcIntention::Attack);
    if is_busy {
        schedule_orphan_check(world, minion_oid);
    } else {
        game_loop::npc::despawn_npc_by_oid(world, minion_oid);
    }
}

/// When one member of a pack is attacked, the others help. The leader gets 1 hate. The
/// minions get 1 if a minion was attacked and 10 if it was the leader, and ten times as
/// much for a raid boss.
pub(crate) fn on_assist(world: &mut World, victim_oid: i32, attacker_oid: i32) {
    // The leader of the pack that was hit.
    let (master_oid, caller_is_master) = match world.objects.get_component::<MinionOf>(&victim_oid)
    {
        Some(m) => (m.0, false),
        None => (victim_oid, true),
    };
    // Only packs with a leader answer.
    if !caller_is_master && world.objects.get_component::<Vitals>(&master_oid).is_none() {
        return;
    }

    let master_is_raid = npc_template(world, master_oid)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"));

    // The leader joins the fight, unless it already has one.
    let master_alive = world
        .objects
        .get_component::<Vitals>(&master_oid)
        .is_some_and(|v| !v.dead);
    let master_engaged = world
        .objects
        .get_component::<npc::NpcAi>(&master_oid)
        .is_some_and(|ai| ai.intention == npc::NpcIntention::Attack);
    let leader_curses_attacker = raid_curse::should_curse(world, master_oid, attacker_oid);
    if master_alive && !master_engaged && !leader_curses_attacker {
        add_hate(world, master_oid, attacker_oid, 1.0);
    }

    let aggro =
        (if caller_is_master { 10.0 } else { 1.0 }) * if master_is_raid { 10.0 } else { 1.0 };
    for oid in live_pack(world, master_oid) {
        // A minion that is already fighting only turns when the leader was hit.
        let engaged = world
            .objects
            .get_component::<npc::NpcAi>(&oid)
            .is_some_and(|ai| ai.intention == npc::NpcIntention::Attack);
        let curses_attacker = raid_curse::should_curse(world, oid, attacker_oid);
        if (caller_is_master || !engaged) && !curses_attacker {
            add_hate(world, oid, attacker_oid, aggro);
        }
    }
}

/// Adds hate without damage and wakes the NPC up. An NPC never hates itself.
pub(crate) fn add_hate(world: &mut World, npc_oid: i32, attacker_oid: i32, hate: f64) {
    if npc_oid == attacker_oid {
        return;
    }
    if let Some(aggro) = world.objects.get_component_mut::<npc::AggroList>(&npc_oid) {
        let entry = aggro.0.entry(attacker_oid).or_default();
        entry.hate += hate;
    }
    // The minion must also run, or it would walk to the fight.
    if world
        .objects
        .get_component::<npc::NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.intention != npc::NpcIntention::Attack && !ai.is_retreating())
    {
        super::ai::set_running(world, npc_oid);
        set_attack_intention(world, npc_oid);
    }
}

/// On a minion: the object id of its leader.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct MinionOf(pub i32);

/// Marks the minion of a raid boss.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct RaidMinion;

/// On a leader: the object ids of its minions. Dead ones may still be in the list.
#[derive(Debug, Clone, bevy_ecs::component::Component)]
pub struct Minions(pub Vec<i32>);

/// Whether the NPC is the minion of a raid boss.
pub(crate) fn is_raid_minion(world: &World, npc_oid: i32) -> bool {
    if world.objects.has_component::<RaidMinion>(&npc_oid) {
        return true;
    }
    let Some(MinionOf(master)) = world.objects.get_component::<MinionOf>(&npc_oid).copied() else {
        return false;
    };
    is_raid_npc(world, master)
}
