//! Minions — port of `util/MinionList`.
//!
//! 460 NPCs on this dist declare an escort (962 `<minions><npc>` entries).
//! The parser skipped them entirely, so every "boss with a pack" — raid bosses
//! and ordinary leaders alike — stood alone.
//!
//! Lifecycle:
//! - **Leader spawns** → [`spawn_minions`] tops the escort up to each entry's
//!   `count`, scattered in a ring around the leader.
//! - **Minion dies** → [`on_minion_die`] schedules its return, but only if the
//!   leader is still alive and the respawn delay resolves to something > 0. The
//!   minion of an ordinary leader has its delay in the NPC data.
//! - **Leader dies** → [`on_master_die`] despawns the surviving escort of a
//!   raid boss at once. The escort of an ordinary leader leaves as in the C4
//!   script `party_private`: each one as soon as it does not fight.
//! - **Either is attacked** → [`on_assist`] spreads aggro across the pack.

use crate::data::npc_data::MinionHolder;
use crate::game_loop;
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
use crate::model::components::stats::Vitals;
use crate::model::npc;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::scripts::queen_ant;
use crate::world::World;
use commons::util::rnd;

/// `MinionList.initializeNpc`: minions land in a ring around the leader,
/// `offset` out, no closer than the leader's collision radius + 30.
const SPAWN_OFFSET: i32 = 200;

/// Top the leader's escort up to the declared counts (`MinionList.spawnMinions`
/// — it spawns `count - alreadyAlive`, so it doubles as the respawn top-up).
/// Returns how many minions were actually placed, so callers that keep a
/// spawn tally (`spawn_all`) stay consistent with the world's NPC count.
///
/// Only the default `"Privates"` group spawns here — that is the group Java's
/// generic escort path asks for by name. Named groups (the Ragna Orc leaders'
/// `Privates1`/`2`/`3`) are chosen by their scripts via
/// [`spawn_minion_group`]; spawning them all would over-escort the leader.
pub(crate) fn spawn_minions(world: &mut World, master_oid: i32) -> usize {
    spawn_minion_group(world, master_oid, "Privates")
}

/// `spawnMinions(npc, "<group>")` — top up one named `<minions>` group.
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
    // Every escort spawn lands in the boot tally here — including the ones a
    // leader's `onSpawn` script places (which `spawn_one`'s own call cannot
    // see); `spawn_all` folds and resets the counter once boot placement ends.
    world.minions_placed += placed;
    placed
}

/// `MinionList.addMinion(master, npcId)` — place **one** extra minion of the
/// given id beside its leader, ignoring the `<minions>` count cap. The
/// on-attack "call for help" scripts (Timak Orc Troop Leader) summon one at a
/// time instead of topping a whole group up.
pub(crate) fn add_minion(world: &mut World, master_oid: i32, npc_id: i32) -> bool {
    if is_dead(world, master_oid) {
        return false;
    }
    spawn_one_minion(world, master_oid, npc_id)
}

/// `MinionList.countSpawnedMinionsById`, over the leader's own roster.
///
/// **Not** a world scan: this runs once per minion spawned, and a full
/// `for_each` over ~39k NPCs here made boot take long enough that the game
/// server missed its login-server registration window. Java keeps the same
/// per-master `_spawnedMinions` list for the same reason.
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

/// `MinionList.initializeNpc`'s placement, transcribed. The odd
/// `sqrt(newY² - newX²)` shape is Java's own — it biases minions into a band
/// around the leader rather than a uniform disc, and is kept as-is so packs
/// sit the way retail players expect.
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
    match crate::game_loop::npc::spawn_minion_npc_at(
        world,
        minion_npc_id,
        x,
        y,
        z,
        master_pos.heading,
    ) {
        Some(oid) => {
            world.objects.add_components(&oid, MinionOf(master_oid));
            clear_champion_for_raid_minion(world, master_oid, oid);
            // Keep the leader's roster in step (Java `onMinionSpawn`).
            match world.objects.get_component_mut::<Minions>(&master_oid) {
                Some(roster) => roster.0.push(oid),
                None => world
                    .objects
                    .add_components(&master_oid, Minions(vec![oid])),
            }
            true
        }
        None => false,
    }
}

/// Java `MinionList.initializeNpcInstance` sets `minion.setIsRaidMinion(true)`
/// for a raid boss's minions, and `Attackable.onRespawn`'s champion guard
/// chain then rejects on `!_isRaidMinion`. The port has no raid-minion flag —
/// the relationship only exists as the `MinionOf` component written just
/// above — so the roll is undone here instead. Nothing has observed the minion
/// between the two points (it has not been introduced to any client yet), so
/// this is the same outcome, including the team aura the roll would have set.
fn clear_champion_for_raid_minion(world: &mut World, master_oid: i32, minion_oid: i32) {
    if is_raid_npc(world, master_oid) {
        make_raid_minion(world, minion_oid);
    }
}

/// `setIsRaidMinion(true)`, also for a monster without a leader.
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
    // The spawn already finalized the stats *with* the champion multipliers,
    // so undoing the flag alone would leave a raid minion swinging at
    // `ChampionAtk`× — recompute off the plain template. A just-spawned minion
    // carries no buffs, so this lands back on the template values exactly.
    let Some(t) = world.data.npc_data.get(npc_id).cloned() else {
        return;
    };
    // `setIsRaidMinion(true)` writes Java's `_isRaid`, the same field
    // `isRaid()` reads — so the escort keeps the raid stat multipliers even
    // though the spawn (which only saw the template) gave it none.
    let mods = crate::model::npc_stats::NpcStatMods::of(&world.cfg, false, true);
    super::recompute_npc_stats(&mut world.objects, &world.data, minion_oid, &t, mods);
}

/// `Attackable.doDie` → `MinionList.onMinionDie`. The delay is Java's ladder:
/// a per-npc `CustomMinionsRespawnTime` override wins outright (so an explicit
/// `0` means "gone for good" even on a raid), then the time of a **raid**
/// leader. The minion of an ordinary leader has its own time, as in C4
/// `party_leader`.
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

    // A dead (or vanished) leader doesn't rebuild its pack.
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
        None if is_ordinary_monster(world, master_oid) => {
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

/// `MinionList.onMinionDie` with the respawn time of a script.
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

/// `ScheduledTask::MinionRespawn` — one minion's return, unless its leader is
/// gone or the pack is complete again.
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

/// `MinionList.onMasterDie`: a **raid** leader takes its escort with it
/// (or any leader when `ForceDeleteMinions` is on). The escort of an ordinary
/// leader stays until its fight is over.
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

/// `MinionList.onAssist`: attacking any member of a pack pulls the rest in.
/// The leader takes 1 hate; the pack takes 10 when the *leader* was the one
/// attacked (versus 1 for a minion), ×10 again for a raid — so hitting the
/// boss aggros its escort far harder than hitting one minion does.
pub(crate) fn on_assist(world: &mut World, victim_oid: i32, attacker_oid: i32) {
    // Resolve the pack's leader from whichever member was hit.
    let (master_oid, caller_is_master) = match world.objects.get_component::<MinionOf>(&victim_oid)
    {
        Some(m) => (m.0, false),
        None => (victim_oid, true),
    };
    // Only packs participate.
    if !caller_is_master && world.objects.get_component::<Vitals>(&master_oid).is_none() {
        return;
    }

    let master_is_raid = npc_template(world, master_oid)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"));

    // The leader wakes with 1 hate, unless it's already fighting.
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
        // A minion already in a fight of its own is left alone unless the
        // leader itself was the one struck.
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

/// `addDamageHate(attacker, 0, n)` — hate without damage, plus the AI wake.
/// An NPC never hates itself.
pub(crate) fn add_hate(world: &mut World, npc_oid: i32, attacker_oid: i32, hate: f64) {
    if npc_oid == attacker_oid {
        return;
    }
    if let Some(aggro) = world.objects.get_component_mut::<npc::AggroList>(&npc_oid) {
        let entry = aggro.0.entry(attacker_oid).or_default();
        entry.hate += hate;
    }
    // Java's `MinionList.onAssist` only seeds hate; the minion's own
    // `thinkActive` then promotes it to `AI_INTENTION_ATTACK` **and** calls
    // `setRunning()` in the same breath. This helper short-circuits straight to
    // the attack intention, so it has to do the run flip `thinkActive` would
    // otherwise have done — without it an assisting minion walks to the fight.
    if world
        .objects
        .get_component::<npc::NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.intention != npc::NpcIntention::Attack && !ai.is_retreating())
    {
        super::ai::set_running(world, npc_oid);
        set_attack_intention(world, npc_oid);
    }
}

/// Marks an NPC as a member of a leader's escort (Java `Monster._master` /
/// `setLeader`). Held on the minion, pointing at the leader's object id.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct MinionOf(pub i32);

/// Java `Attackable._isRaidMinion`.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct RaidMinion;

/// The leader's side of the link (Java `MinionList._spawnedMinions`): the
/// object ids it has spawned. Dead entries are tolerated and filtered on read,
/// so nothing has to prune it from the death path.
#[derive(Debug, Clone, bevy_ecs::component::Component)]
pub struct Minions(pub Vec<i32>);

/// Java `Attackable.isRaidMinion()` — set by `Monster.onSpawn` as
/// `setIsRaidMinion(_master.isRaid())`, so it is simply "my master is a raid".
///
/// The port has no separate minion NPC type; the link is the `MinionOf`
/// component written when the master spawns its group, which is why this is a
/// lookup rather than a template flag.
pub(crate) fn is_raid_minion(world: &World, npc_oid: i32) -> bool {
    if world.objects.has_component::<RaidMinion>(&npc_oid) {
        return true;
    }
    let Some(MinionOf(master)) = world.objects.get_component::<MinionOf>(&npc_oid).copied() else {
        return false;
    };
    is_raid_npc(world, master)
}
