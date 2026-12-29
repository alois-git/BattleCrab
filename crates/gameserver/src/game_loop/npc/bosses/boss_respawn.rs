//! Raid-boss persistence — port of `DBSpawnManager` (the `npc_respawns` table).
//!
//! A `dbSave="true"` spawn's boss keeps its **live HP/MP** and its **pending
//! respawn time** across a server restart. 225 spawns on this dist carry the
//! flag, all raid bosses in `RaidbossSpawns.xml`; before this they were placed
//! like ordinary static spawns, so every restart handed players a fresh
//! full-HP boss and wiped any respawn timer.
//!
//! **Ownership split, straight from Java.** `NpcSpawnTemplate.spawnNpc` sends a
//! `dbSave` spawn to `DBSpawnManager.addNewSpawn` instead of spawning it, and
//! only when `!DBSpawnManager.isDefined(id)` — i.e. the DB owns these NPCs and
//! the static spawn pass defers to it. The port mirrors that: [`spawn_all`]
//! collects `db_save` definitions into `World.pending_boss_spawns` rather than
//! placing them, and [`resolve_boot`] settles them once the `npc_respawns` rows
//! arrive from the DB thread. That keeps boot asynchronous (no blocking wait on
//! the DB) while preserving the "DB wins" rule.
//!
//! [`spawn_all`]: crate::game_loop::npc::spawn_all
use std::collections::HashMap;

use super::grand_boss::find_alive;
use crate::data::spawn_data;
use crate::db::{DbCommand, NpcRespawnRow};
use crate::game_loop::npc::{self, npc_id_of, spawn_scripts};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::npc::Npc;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

type SpawnRef = (usize, usize, usize);

/// What `npc_respawns` holds for one boss.
#[derive(Debug, Clone, Copy, Default)]
pub struct BossRecord {
    /// Unix millis, 0 while the boss lives.
    pub respawn_time: i64,
    pub cur_hp: f64,
    pub cur_mp: f64,
}

/// The records of all bosses once they have come from the database.
#[derive(Debug, Default)]
pub struct BossRecords(Option<HashMap<i32, BossRecord>>);

impl BossRecords {
    fn is_loaded(&self) -> bool {
        self.0.is_some()
    }

    fn get(&self, npc_id: i32) -> Option<BossRecord> {
        self.0.as_ref()?.get(&npc_id).copied()
    }

    fn set(&mut self, npc_id: i32, record: BossRecord) {
        self.0.get_or_insert_default().insert(npc_id, record);
    }
}

/// How long this dead boss stays away once its corpse is gone. It is drawn at the
/// moment of death, when it is also stored.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct DrawnRespawnDelay {
    pub secs: i32,
}

/// The task's clock counts ticks, so it can be a little early.
const TIMER_ERROR_MS: i64 = 60_000;

/// `DBSpawnManager.load`: places the bosses that the static spawn pass left to
/// the database, or waits for their respawn time.
pub(crate) fn resolve_boot(world: &mut World, rows: Vec<NpcRespawnRow>) {
    crate::game_loop::safe_spots::schedule_home_check(world);
    let records = rows.into_iter().map(|row| {
        let record = BossRecord {
            respawn_time: row.respawn_time,
            cur_hp: row.cur_hp,
            cur_mp: row.cur_mp,
        };
        (row.npc_id, record)
    });
    world.boss_records = BossRecords(Some(records.collect()));

    let pending = std::mem::take(&mut world.pending_boss_spawns);
    let boss_count = pending.len();
    let spawned = pending
        .into_iter()
        .filter(|&spawn_ref| place_or_wait(world, spawn_ref).is_some())
        .count();
    if boss_count > 0 {
        tracing::info!(
            "DBSpawnManager: {spawned} raid bosses spawned, {} awaiting respawn.",
            boss_count - spawned
        );
    }
}

/// Places a boss with its stored health, or waits until its respawn time.
/// Returns the boss if it was placed now.
pub(crate) fn place_or_wait(world: &mut World, spawn_ref: SpawnRef) -> Option<i32> {
    if !world.boss_records.is_loaded() {
        world.pending_boss_spawns.push(spawn_ref);
        return None;
    }
    let npc_id = npc_spawn_def(world, spawn_ref)?.npc_id;
    world.boss_spawn_refs.insert(npc_id, spawn_ref);
    if find_alive(world, npc_id).is_some() {
        return None;
    }
    let record = world.boss_records.get(npc_id).unwrap_or_default();
    let wait_ms = record.respawn_time - world.now_millis();
    if wait_ms > 0 {
        world.scheduler.schedule(
            world.tick + ms_to_ticks(wait_ms).max(1),
            ScheduledTask::BossRespawn { spawn_ref },
        );
        return None;
    }
    let oid = npc::spawn_one(world, spawn_ref.0, spawn_ref.1, spawn_ref.2)?;
    restore_vitals(world, oid, record.cur_hp, record.cur_mp);
    persist_alive(world, npc_id, oid);
    Some(oid)
}

/// Takes a living boss off the map until its group is switched on again. It
/// keeps its health.
pub(crate) fn withdraw(world: &mut World, boss_oid: i32) {
    let Some(npc_id) = npc_id_of(world, boss_oid) else {
        return;
    };
    persist_alive(world, npc_id, boss_oid);
    for minion in npc::minions::live_pack(world, boss_oid) {
        npc::despawn_npc_by_oid(world, minion);
    }
    npc::despawn_npc_by_oid(world, boss_oid);
}

/// Clamp the stored vitals onto a freshly spawned boss. A stored value above
/// the template maximum (a datapack buff since the row was written) clamps
/// down rather than over-filling the bar.
fn restore_vitals(world: &mut World, oid: i32, cur_hp: f64, cur_mp: f64) {
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
        // A row written for a *dead* boss holds 0 HP; spawning it at 0 would
        // kill it on the next tick, so only a positive value is restored.
        if cur_hp > 0.0 {
            v.cur_hp = cur_hp.min(v.max_hp as f64);
        }
        if cur_mp > 0.0 {
            v.cur_mp = cur_mp.min(v.max_mp as f64);
        }
    }
}

/// `DBSpawnManager.updateStatus` for a living boss: no respawn time, its current
/// health and its place.
pub(crate) fn persist_alive(world: &mut World, npc_id: i32, oid: i32) {
    let Some(pos) = maybe_position(world, oid) else {
        return;
    };
    let (cur_hp, cur_mp) = world
        .objects
        .get_component::<Vitals>(&oid)
        .map(|v| (v.cur_hp, v.cur_mp))
        .unwrap_or((0.0, 0.0));
    let record = BossRecord {
        respawn_time: 0,
        cur_hp,
        cur_mp,
    };
    store(world, npc_id, pos, record);
}

/// The boss is gone and returns after this delay.
pub(crate) fn persist_death(world: &mut World, npc_id: i32, pos: Position, delay_secs: i32) {
    let record = BossRecord {
        respawn_time: world.now_millis() + i64::from(delay_secs) * 1000,
        ..Default::default()
    };
    store(world, npc_id, pos, record);
}

fn store(world: &mut World, npc_id: i32, pos: Position, record: BossRecord) {
    world.boss_records.set(npc_id, record);
    let _ = world.db.send(DbCommand::StoreNpcRespawn {
        npc_id,
        x: pos.x,
        y: pos.y,
        z: pos.z,
        heading: pos.heading,
        respawn_time: record.respawn_time,
        cur_hp: record.cur_hp,
        cur_mp: record.cur_mp,
    });
}

/// Stores the respawn time at the moment of death, so that a restart does not
/// bring the boss back while its corpse still lies there.
pub(crate) fn on_boss_died(world: &mut World, boss_oid: i32, corpse_secs: i32) {
    let Some(npc) = world.objects.get_component::<Npc>(&boss_oid).cloned() else {
        return;
    };
    let Some(pos) = maybe_position(world, boss_oid) else {
        return;
    };
    if npc.respawn_secs <= 0 || !is_db_saved(world, npc.spawn_ref) {
        return;
    }
    let secs = draw_respawn_delay(world, &npc);
    world
        .objects
        .add_components(&boss_oid, DrawnRespawnDelay { secs });
    persist_death(world, npc.npc_id, pos, corpse_secs + secs);
}

/// A GM revived the corpse: the stored death is taken back.
pub(crate) fn on_boss_revived(world: &mut World, boss_oid: i32) {
    if !world.objects.has_component::<DrawnRespawnDelay>(&boss_oid) {
        return;
    }
    world
        .objects
        .remove_component::<DrawnRespawnDelay>(&boss_oid);
    if let Some(npc_id) = npc_id_of(world, boss_oid) {
        persist_alive(world, npc_id, boss_oid);
    }
}

/// `DBSpawnManager.updateStatus` scales the window before it draws from it.
pub(crate) fn draw_respawn_delay(world: &mut World, npc: &Npc) -> i32 {
    let cfg = &world.cfg.npc;
    let earliest = f64::from((npc.respawn_secs - npc.respawn_random_secs).max(0));
    let latest = f64::from(npc.respawn_secs + npc.respawn_random_secs);
    let earliest = (earliest * cfg.raid_min_respawn_multiplier) as i32;
    let latest = ((latest * cfg.raid_max_respawn_multiplier) as i32).max(earliest);
    earliest + world.roll(latest - earliest + 1)
}

/// The corpse is gone: the boss returns after the delay drawn at its death.
pub(crate) fn schedule_return(
    world: &mut World,
    npc: &Npc,
    removed_at: Position,
    drawn_delay_secs: Option<i32>,
) {
    let delay_secs = drawn_delay_secs.unwrap_or_else(|| draw_respawn_delay(world, npc));
    persist_death(world, npc.npc_id, removed_at, delay_secs);
    world.scheduler.schedule(
        world.tick + delay_secs as u64 * TICKS_PER_SECOND,
        ScheduledTask::BossRespawn {
            spawn_ref: npc.spawn_ref,
        },
    );
}

/// Is this NPC one the DB owns? (`NpcSpawnDef.db_save` on its spawn line.)
pub(crate) fn is_db_saved(world: &World, spawn_ref: SpawnRef) -> bool {
    npc_spawn_def(world, spawn_ref).is_some_and(|d| d.db_save)
}

/// `ScheduledTask::BossRespawn`: the respawn time has come, unless the boss
/// already stands, died again later, or its group is switched off now.
pub(crate) fn handle_boss_respawn(world: &mut World, spawn_ref: SpawnRef) {
    let Some(npc_id) = npc_spawn_def(world, spawn_ref).map(|def| def.npc_id) else {
        return;
    };
    let has_later_time = world
        .boss_records
        .get(npc_id)
        .is_some_and(|record| record.respawn_time > world.now_millis() + TIMER_ERROR_MS);
    let (spawn_idx, group_idx, npc_idx) = spawn_ref;
    if has_later_time
        || find_alive(world, npc_id).is_some()
        || !spawn_scripts::may_group_stand(world, spawn_idx, group_idx)
    {
        return;
    }
    let npc_idx = npc::line_to_respawn(world, spawn_idx, group_idx, npc_idx);
    if let Some(oid) = npc::spawn_one(world, spawn_idx, group_idx, npc_idx) {
        persist_alive(world, npc_id, oid);
        npc::introduce_npc(world, oid);
    }
}

/// Shutdown flush (`DBSpawnManager.updateDb`): write every living boss's
/// current HP/MP so the restart picks up where the fight left off.
pub(crate) fn save_all_bosses(world: &mut World) {
    // Iterate the registered bosses and ask the id index, instead of sweeping
    // every NPC in the world for the handful that persist.
    let boss_ids: Vec<i32> = world.boss_spawn_refs.keys().copied().collect();
    for npc_id in boss_ids {
        if let Some(oid) = find_alive(world, npc_id) {
            persist_alive(world, npc_id, oid);
        }
    }
}

fn npc_spawn_def(world: &World, spawn_ref: SpawnRef) -> Option<&spawn_data::NpcSpawnDef> {
    world
        .data
        .spawn_data
        .spawns
        .get(spawn_ref.0)
        .and_then(|t| t.groups.get(spawn_ref.1))
        .and_then(|g| g.npcs.get(spawn_ref.2))
}
