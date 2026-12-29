//! The grand-boss respawn lifecycle — the part every `ai/bosses` script shares.
//!
//! Each script's `onKill` does the same four things: mark the boss **dead**,
//! roll a respawn window, **persist** it so a restart doesn't forget, and arm a
//! timer to bring the boss back. Java repeats that block in every boss file;
//! the port keeps it here once, driven by `GrandBoss.ini`.
//!
//! What stays per-boss is the interesting part — Queen Ant's nurses, Antharas's
//! phases, Baium's sleep — not the bookkeeping.

use crate::game_loop::time::{MILLIS_PER_HOUR, TICKS_PER_SECOND};
use commons::util::now_millis;

use crate::db::DbCommand;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::area::find_by_npc_id;
use crate::scheduler::ScheduledTask;
use crate::scripts::antharas::{self, ANTHARAS};
use crate::scripts::baium::{self, BAIUM};
use crate::scripts::core_boss::{CORE, CORE_SPAWN};
use crate::scripts::dr_chaos::CHAOS_GOLEM;
use crate::scripts::frintezza::FRINTEZZA;
use crate::scripts::valakas::{self, VALAKAS};
use crate::scripts::orfen::{self, ORFEN};
use crate::scripts::queen_ant::{self, QUEEN_ANT};
use crate::scripts::zaken::{self, ZAKEN, ZAKEN_SPAWN};
use crate::world::World;

/// Java's `ALIVE`/`DEAD` for the simple bosses (Queen Ant, Orfen, Core).
/// Antharas/Valakas/Baium use a wider ladder; this slice only drives the
/// two-state ones.
pub const ALIVE: i32 = 0;
pub const DEAD: i32 = 1;

/// The bosses whose scripts play the stock roars — `BS01_A` on spawn, `BS02_D`
/// on death: Queen Ant, Core, Orfen, Zaken. The cinematic bosses voice
/// themselves (Baium roars `BS01_D` from his death tail, Antharas `BS01_D` and
/// Valakas `B03_D` from theirs) and spawn silently, DORMANT.
fn plays_stock_roars(boss_id: i32) -> bool {
    [QUEEN_ANT, CORE, ORFEN, ZAKEN].contains(&boss_id)
}

/// `npc.broadcastPacket(new PlaySound(1, sound, 1, oid, x, y, z))` — the roar,
/// anchored to the boss and sent to everyone near its region.
fn roar(world: &World, boss_oid: i32, sound: &str) {
    use crate::model::components::space::Position;
    let Some(pos) = world.objects.get_component::<Position>(&boss_oid) else {
        return;
    };
    let pkt = crate::network::server_packets::play_sound_at(sound, boss_oid, pos.x, pos.y, pos.z);
    broadcast::broadcast_from(world, boss_oid, &pkt);
}

/// The stored "dead" status differs by boss family: the simple bosses use the
/// two-state 0/1 pair, but the four-state bosses (Antharas, Valakas —
/// DORMANT 0, WAITING 1, IN_FIGHT 2, DEAD 3) read **1 as WAITING**, so
/// writing the generic `DEAD` there would let `try_enter` admit raids into a
/// dead boss's lair. Latent until the entry flows landed, because nothing
/// ever set WAITING before.
pub(crate) fn dead_status(boss_id: i32) -> i32 {
    if boss_id == ANTHARAS
        || boss_id == VALAKAS
        || boss_id == BAIUM
        || boss_id == FRINTEZZA
    {
        3
    } else {
        DEAD
    }
}

/// `GrandBossManager.getStatus`.
pub(crate) fn status(world: &World, boss_id: i32) -> Option<i32> {
    world.grand_bosses.get(&boss_id).map(|b| b.status)
}

/// `GrandBossManager.setStatus` — move a boss's state machine and write it
/// through, so a restart mid-fight resumes where the encounter left off.
///
/// A no-op for a boss id with no row, matching the read half above.
pub(crate) fn set_status(world: &mut World, boss_id: i32, status: i32) {
    if let Some(b) = world.grand_bosses.get_mut(&boss_id) {
        b.status = status;
    }
    persist(world, boss_id);
}

/// The object id of a **living** NPC with this template id, if one stands in
/// the world.
///
/// Backed by [`World::npcs_with_id`] — a map hit, not the whole-entity-store
/// sweep this used to be.
///
/// Use [`find_spawned`] when a dead-but-not-yet-despawned corpse should still
/// count.
pub(crate) fn find_alive(world: &World, npc_id: i32) -> Option<i32> {
    world.npcs_with_id(npc_id).iter().copied().find(|oid| {
        world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(oid)
            .is_some_and(|v| !v.dead)
    })
}

/// The object id of an NPC with this template id, **alive or dead** — the
/// corpse-inclusive counterpart of [`find_alive`].
pub(crate) fn find_spawned(world: &World, npc_id: i32) -> Option<i32> {
    world.npcs_with_id(npc_id).first().copied()
}

/// The NPC a boss is now. Only Antharas has several.
fn current_npc_id(world: &World, boss_id: i32) -> i32 {
    if boss_id == ANTHARAS {
        antharas::current_npc_id(world)
    } else {
        boss_id
    }
}

pub(crate) fn is_alive(world: &World, boss_id: i32) -> bool {
    status(world, boss_id) == Some(ALIVE)
}

/// A grand boss died: mark it dead, roll the respawn window, persist, and arm
/// the timer.
pub(crate) fn on_grand_boss_killed(world: &mut World, npc_id: i32) {
    let boss_id = if antharas::is_antharas(npc_id) {
        ANTHARAS
    } else {
        npc_id
    };
    let Some(window) = world.cfg.grand_boss.window_for(boss_id) else {
        return;
    };
    // His death is part of a scene. The fight ends with Scarlet's last form,
    // in his script.
    if boss_id == FRINTEZZA {
        return;
    }
    start_respawn_window(world, boss_id, window);
}

/// Marks the boss dead until a random time in its window, and arms the timer
/// that brings it back.
pub(crate) fn start_respawn_window(
    world: &mut World,
    boss_id: i32,
    window: crate::config::grand_boss::RespawnWindow,
) {
    // The stock death roar, first thing in every simple script's `onKill`.
    if plays_stock_roars(boss_id)
        && let Some(oid) = find_by_npc_id(world, boss_id)
    {
        roar(world, oid, "BS02_D");
    }
    let spread_millis = window.random_hours * MILLIS_PER_HOUR as i32;
    let spread = i64::from(world.roll(spread_millis * 2 + 1) - spread_millis);
    let interval_millis = i64::from(window.interval_hours) * MILLIS_PER_HOUR;
    let respawn_millis = (interval_millis + spread).max(0);
    mark_dead(world, boss_id, dead_status(boss_id), respawn_millis);

    world.scheduler.schedule(
        world.tick + (respawn_millis / 1000) as u64 * TICKS_PER_SECOND,
        ScheduledTask::GrandBossRespawn { boss_id },
    );
}

/// The timer set when the boss died. If a GM brought the boss back earlier and
/// it died again, the first timer is too early for the second death.
pub(crate) fn handle_respawn_timer(world: &mut World, boss_id: i32) {
    const TIMER_ERROR_MS: i64 = 60_000;
    let is_time = world
        .grand_bosses
        .get(&boss_id)
        .is_some_and(|boss| boss.respawn_time <= now_millis() + TIMER_ERROR_MS);
    if is_time {
        handle_grand_boss_respawn(world, boss_id);
    }
}

/// Brings a dead boss back. Does nothing when the boss is not dead, or there
/// would be two of them.
pub(crate) fn handle_grand_boss_respawn(world: &mut World, boss_id: i32) {
    if status(world, boss_id) != Some(dead_status(boss_id)) {
        return;
    }
    let respawn_place = match boss_id {
        CORE => Some(CORE_SPAWN),
        ORFEN => Some(orfen::random_lair(world)),
        QUEEN_ANT => Some(queen_ant::NEST),
        ZAKEN => Some(ZAKEN_SPAWN),
        _ => None,
    };
    if let Some(b) = world.grand_bosses.get_mut(&boss_id) {
        b.status = ALIVE;
        b.respawn_time = 0;
        if let Some(place) = respawn_place {
            (b.loc_x, b.loc_y, b.loc_z) = place;
            b.heading = 0;
        }
    }
    persist(world, boss_id);
    spawn_from_record(world, boss_id);
    if boss_id == ANTHARAS {
        antharas::announce_return(world);
    }
}

/// Boot resolution — Java's `onSpawn`/init block, which is a three-way branch
/// and the reason boss state is in a table at all:
///
/// - **alive**: spawn at the stored location with the stored HP/MP.
/// - **dead, timer still running**: arm the remaining time.
/// - **dead, timer already expired while the server was down**: spawn now.
///
/// The third case is the one that is easy to miss and the most visible when
/// missing: a boss whose window elapsed during downtime would otherwise stay
/// dead until someone killed it again, which cannot happen.
pub(crate) fn resolve_at_boot(world: &mut World) {
    world.scheduler.schedule(
        world.tick + STORE_PERIOD_TICKS,
        ScheduledTask::StoreGrandBosses,
    );
    let ids: Vec<i32> = world.grand_bosses.keys().copied().collect();
    for boss_id in ids {
        if world.cfg.grand_boss.window_for(boss_id).is_none() {
            continue; // not a boss this slice drives
        }
        match status(world, boss_id) {
            Some(s) if s == dead_status(boss_id) => {
                let remaining = world
                    .grand_bosses
                    .get(&boss_id)
                    .map(|b| b.respawn_time - now_millis())
                    .unwrap_or(0);
                if remaining > 0 {
                    world.scheduler.schedule(
                        world.tick + (remaining / 1000).max(1) as u64 * TICKS_PER_SECOND,
                        ScheduledTask::GrandBossRespawn { boss_id },
                    );
                } else {
                    handle_grand_boss_respawn(world, boss_id);
                }
            }
            Some(_) => spawn_from_record(world, boss_id),
            None => {}
        }
    }
}

/// Place the boss at its stored location with its stored vitals.
pub(crate) fn spawn_from_record(world: &mut World, boss_id: i32) {
    let Some(b) = world.grand_bosses.get(&boss_id).cloned() else {
        return;
    };
    // Nobody is inside after a restart, and he only appears in the fight.
    if boss_id == FRINTEZZA {
        set_status(world, FRINTEZZA, ALIVE);
        return;
    }
    if boss_id == BAIUM && b.status != baium::status::IN_FIGHT {
        baium::spawn_statue(world);
        return;
    }
    let mut place = (b.loc_x, b.loc_y, b.loc_z);
    if boss_id == QUEEN_ANT && !queen_ant::is_in_nest(world, place) {
        place = queen_ant::NEST;
    }
    let mut heading = b.heading;
    if boss_id == ANTHARAS && b.status != antharas::status::IN_FIGHT {
        (place, heading) = (antharas::RESTING_PLACE, 0);
    }
    let (x, y, z) = place;
    let npc_id = current_npc_id(world, boss_id);
    let Some(oid) = crate::game_loop::npc::spawn_npc_at(world, npc_id, x, y, z, heading) else {
        return;
    };
    // The stock spawn roar, common to the four simple scripts' `spawnBoss`.
    if plays_stock_roars(boss_id) {
        roar(world, oid, "BS01_A");
    }
    match boss_id {
        ANTHARAS => antharas::on_boss_spawned(world, oid),
        BAIUM => baium::resume_fight(world, oid),
        VALAKAS => valakas::on_boss_spawned(world, oid),
        QUEEN_ANT => queen_ant::on_boss_spawned(world, oid),
        ORFEN => orfen::on_boss_spawned(world, oid),
        ZAKEN => zaken::on_boss_spawned(world, oid),
        _ => {}
    }
    // A stored HP of 0 means "was never wounded" (a fresh respawn), so only a
    // positive value overrides the template's full vitals. A resting Antharas is
    // always healthy: his record holds the health of the form that fought.
    let keeps_wounds = boss_id != ANTHARAS || npc_id != ANTHARAS;
    if b.current_hp > 0.0
        && keeps_wounds
        && let Some(v) = world
            .objects
            .get_component_mut::<crate::model::components::stats::Vitals>(&oid)
    {
        v.cur_hp = b.current_hp.min(v.max_hp as f64);
        v.cur_mp = b.current_mp.min(v.max_mp as f64);
    }
}

pub(crate) fn mark_dead(world: &mut World, boss_id: i32, dead_status: i32, respawn_millis: i64) {
    if let Some(boss) = world.grand_bosses.get_mut(&boss_id) {
        boss.status = dead_status;
        boss.respawn_time = now_millis() + respawn_millis;
        // 0 stands for "full" when the boss spawns again.
        boss.current_hp = 0.0;
        boss.current_mp = 0.0;
    }
    persist(world, boss_id);
}

/// The bosses whose place and health are stored while they live. The others
/// still spawn again at the stored place, so it must not change for them.
const STORED_WHILE_ALIVE: [i32; 8] = [
    ANTHARAS,
    BAIUM,
    CORE,
    CHAOS_GOLEM,
    ORFEN,
    QUEEN_ANT,
    VALAKAS,
    ZAKEN,
];
const STORE_PERIOD_TICKS: u64 = 5 * 60 * TICKS_PER_SECOND;

/// `GrandBossManager.storeMe`.
pub(crate) fn store_all(world: &mut World) {
    for boss_id in STORED_WHILE_ALIVE {
        store_place_and_health(world, boss_id);
    }
}

pub(crate) fn store_place_and_health(world: &mut World, boss_id: i32) {
    use crate::model::components::space::Position;
    use crate::model::components::stats::Vitals;
    let Some(oid) = find_alive(world, current_npc_id(world, boss_id)) else {
        return;
    };
    let place = world.objects.get_component::<Position>(&oid).copied();
    let health = world
        .objects
        .get_component::<Vitals>(&oid)
        .map(|v| (v.cur_hp, v.cur_mp));
    if let (Some(place), Some((hp, mp)), Some(boss)) =
        (place, health, world.grand_bosses.get_mut(&boss_id))
    {
        (boss.loc_x, boss.loc_y, boss.loc_z) = (place.x, place.y, place.z);
        boss.heading = place.heading;
        (boss.current_hp, boss.current_mp) = (hp, mp);
    }
    persist(world, boss_id);
}

pub(crate) fn handle_store(world: &mut World) {
    store_all(world);
    world.scheduler.schedule(
        world.tick + STORE_PERIOD_TICKS,
        ScheduledTask::StoreGrandBosses,
    );
}

pub(crate) fn persist(world: &mut World, boss_id: i32) {
    if let Some(b) = world.grand_bosses.get(&boss_id).cloned() {
        let _ = world.db.send(DbCommand::StoreGrandBoss { boss: b });
    }
}
