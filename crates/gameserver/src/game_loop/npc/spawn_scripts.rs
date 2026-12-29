//! `ai/others/Spawns/*` — the two scripts that own spawn *templates* rather
//! than NPC ids: `DayNightSpawns` and `NoRandomActivity`.
//!
//! ## DayNightSpawns — the templates whose population follows the clock
//!
//! 53 templates on this dist carry `ai="DayNightSpawns"` with a `dayTime` group,
//! a `nightTime` group or both, all `spawnByDefault="false"`: Devil's Isle, the
//! Interlude day/night map tiles, and the vampire/undead night spawns. Java
//! tracks the activated templates in the script and calls `manageSpawns` on
//! activation and on every `OnDayNightChange`; here the template list is a
//! constant of the loaded data, so the phase is applied straight over
//! `SpawnData` — `spawnAll`/`despawnAll` on the group that just came in or out.
//!
//! The clock itself is G33's (`game_time::is_night_at`), polled by the minute
//! beat in [`area::handle_day_night_check`].
//!
//! ## NoRandomActivity — the templates that pin their NPCs down
//!
//! One template on this dist (Rune's Chapel Guards) declares
//! `disableRandomWalk`. Java's `onSpawnNpc` clears that NPC's random-walk and
//! random-animation flags; both are read off the shared *template* here, so
//! the override rides a per-instance [`SpawnActivity`] component applied by
//! [`apply_spawn_ai`] at spawn time.

use super::boss_respawn;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::npc::{AggroList, Npc};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// `ai="DayNightSpawns"`.
const DAY_NIGHT_AI: &str = "DayNightSpawns";
/// Java's `DAY_GROUP_NAME` / `NIGHT_GROUP_NAME`.
const DAY_GROUP: &str = "dayTime";
const NIGHT_GROUP: &str = "nightTime";

/// `None` for a group that ignores the clock.
fn is_night_group(group_name: Option<&str>) -> Option<bool> {
    let name = group_name?;
    if name.eq_ignore_ascii_case(NIGHT_GROUP) {
        Some(true)
    } else if name.eq_ignore_ascii_case(DAY_GROUP) {
        Some(false)
    } else {
        None
    }
}

/// Java `onSpawnActivate` — the templates activate at boot, so the half that
/// matches the current phase is placed and the other stays empty.
pub(crate) fn activate_at_boot(world: &mut World) {
    let night = crate::game_loop::upkeep::game_time::is_night_at(world.now_millis());
    let placed = apply_phase(world, night, false);
    tracing::info!(
        "DayNightSpawns: {} phase active, {placed} NPCs placed.",
        if night { "night" } else { "day" }
    );
}

/// Java `onDayNightChange` → `manageSpawns(template, isNight)` for every
/// tracked template: the group for the phase that just started spawns, the
/// other despawns.
pub(crate) fn on_day_night_change(world: &mut World, night: bool) {
    let placed = apply_phase(world, night, true);
    tracing::info!(
        "DayNightSpawns: turned {}, {placed} NPCs placed.",
        if night { "night" } else { "day" }
    );
}

/// The shared half of `manageSpawns`. `despawn_stale` is false at boot, where
/// nothing of either group is standing yet.
fn apply_phase(world: &mut World, night: bool, despawn_stale: bool) -> usize {
    let mut placed = 0;
    for spawn_idx in 0..world.data.spawn_data.spawns.len() {
        if world.data.spawn_data.spawns[spawn_idx].ai.as_deref() != Some(DAY_NIGHT_AI) {
            continue;
        }
        for group_idx in 0..world.data.spawn_data.spawns[spawn_idx].groups.len() {
            let group = &world.data.spawn_data.spawns[spawn_idx].groups[group_idx];
            let Some(night_group) = is_night_group(group.name.as_deref()) else {
                continue;
            };
            if night_group == night {
                let fresh = spawn_group(world, spawn_idx, group_idx);
                placed += fresh.len();
                // Java's `Spawn.doSpawn` puts the NPC in the world *and* shows
                // it to everyone already standing there. At boot there is no
                // audience, so the placement is silent — but a phase change
                // happens under live players, and without this the night mobs
                // only appeared once a player left the region and came back.
                if despawn_stale {
                    for oid in fresh {
                        crate::game_loop::npc::introduce_npc(world, oid);
                    }
                }
            } else if despawn_stale {
                despawn_group(world, spawn_idx, group_idx);
            }
        }
    }
    placed
}

/// `SpawnGroup.spawnAll` — place every `<npc>` line's `count`, and report the
/// object ids so the caller can show them to nearby players.
fn spawn_group(world: &mut World, spawn_idx: usize, group_idx: usize) -> Vec<i32> {
    let mut placed = Vec::new();
    for npc_idx in crate::game_loop::npc::lines_to_place(world, spawn_idx, group_idx) {
        let line = &world.data.spawn_data.spawns[spawn_idx].groups[group_idx].npcs[npc_idx];
        if line.db_save {
            placed.extend(boss_respawn::place_or_wait(
                world,
                (spawn_idx, group_idx, npc_idx),
            ));
            continue;
        }
        for _ in 0..line.count {
            if let Some(oid) =
                crate::game_loop::npc::spawn_one(world, spawn_idx, group_idx, npc_idx)
            {
                placed.push(oid);
            }
        }
    }
    placed
}

/// `SpawnData.getSpawnGroupByName(name).spawnAll()` for a script: every
/// group of that name is placed and shown to the players around it.
pub(crate) fn spawn_group_named(world: &mut World, name: &str) -> Vec<i32> {
    let mut placed = Vec::new();
    for (spawn_idx, group_idx) in groups_named(world, name) {
        world.stopped_spawn_groups.remove(&(spawn_idx, group_idx));
        for oid in spawn_group(world, spawn_idx, group_idx) {
            crate::game_loop::npc::introduce_npc(world, oid);
            placed.push(oid);
        }
    }
    placed
}

/// `SpawnData.getSpawnGroupByName(name).despawnAll()` for a script.
pub(crate) fn despawn_group_named(world: &mut World, name: &str) {
    for (spawn_idx, group_idx) in groups_named(world, name) {
        world.stopped_spawn_groups.insert((spawn_idx, group_idx));
        despawn_group(world, spawn_idx, group_idx);
    }
}

/// `ai="CallsReinforcements"`: once the corpse of the `caller` is gone, the
/// group `reinforcements` of the same spawn appears.
const CALLS_REINFORCEMENTS_AI: &str = "CallsReinforcements";
const REINFORCEMENTS_GROUP: &str = "reinforcements";

/// The reinforcements group of the spawn that this NPC is the caller of.
fn reinforcements_called_by(world: &World, npc: &Npc) -> Option<(usize, usize)> {
    let (spawn_idx, _, _) = npc.spawn_ref;
    let template = world.data.spawn_data.spawns.get(spawn_idx)?;
    let is_caller = template.ai.as_deref() == Some(CALLS_REINFORCEMENTS_AI)
        && template.parameters.get("caller").is_some_and(|id| *id == npc.npc_id.to_string());
    let group_idx = template
        .groups
        .iter()
        .position(|group| group.name.as_deref() == Some(REINFORCEMENTS_GROUP))?;
    is_caller.then_some((spawn_idx, group_idx))
}

pub(crate) fn call_reinforcements(world: &mut World, removed_npc: &Npc) {
    if let Some((spawn_idx, group_idx)) = reinforcements_called_by(world, removed_npc) {
        fill_group(world, spawn_idx, group_idx);
    }
}

fn dismiss_reinforcements(world: &mut World, npc_oid: i32) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid).cloned() else {
        return;
    };
    let Some((spawn_idx, group_idx)) = reinforcements_called_by(world, &npc) else {
        return;
    };
    let leave = world.data.spawn_data.spawns[spawn_idx]
        .parameters
        .get("reinforcementsLeaveWhenCallerReturns")
        .is_some_and(|value| value == "true");
    if leave {
        despawn_group(world, spawn_idx, group_idx);
    }
}

/// CT_0 `ImperialTombRooms.fillGroup`: every `<npc>` line of the named
/// group is topped up to its `count` of living NPCs.
pub(crate) fn fill_group_named(world: &mut World, name: &str) {
    for (spawn_idx, group_idx) in groups_named(world, name) {
        world.stopped_spawn_groups.remove(&(spawn_idx, group_idx));
        fill_group(world, spawn_idx, group_idx);
    }
}

/// Tops up every line of the group to its `count` of living NPCs.
fn fill_group(world: &mut World, spawn_idx: usize, group_idx: usize) {
    let lines = world.data.spawn_data.spawns[spawn_idx].groups[group_idx].npcs.len();
    for npc_idx in 0..lines {
        let line = &world.data.spawn_data.spawns[spawn_idx].groups[group_idx].npcs[npc_idx];
        let (npc_id, count) = (line.npc_id, line.count);
        let alive = world.npcs_by_id.get(&npc_id).map_or(0, |oids| {
            oids.iter()
                .filter(|oid| {
                    world.objects.get_component::<Npc>(oid).is_some_and(|npc| npc.spawn_ref == (spawn_idx, group_idx, npc_idx))
                        && !crate::game_loop::helpers::is_dead(world, **oid)
                })
                .count()
        });
        for _ in alive..count.max(0) as usize {
            if let Some(oid) = crate::game_loop::npc::spawn_one(world, spawn_idx, group_idx, npc_idx) {
                crate::game_loop::npc::introduce_npc(world, oid);
            }
        }
    }
}

/// The group name of a spawned NPC's spawn line, if the group has one.
pub(crate) fn group_name_of(world: &World, npc_oid: i32) -> Option<&str> {
    let (template, group_idx) = spawn_template_of(world, npc_oid)?;
    template.groups[group_idx].name.as_deref()
}

/// The name of the `<spawn>` a spawned NPC comes from.
pub(crate) fn spawn_name_of(world: &World, npc_oid: i32) -> Option<&str> {
    spawn_template_of(world, npc_oid)?.0.name.as_deref()
}

/// The spawn template and group behind an NPC placed from the spawn data.
/// A script's `addSpawn` leaves a placeholder `spawn_ref`, caught by the
/// npc id check.
fn spawn_template_of(world: &World, npc_oid: i32) -> Option<(&crate::data::spawn_data::SpawnTemplate, usize)> {
    let npc = world.objects.get_component::<Npc>(&npc_oid)?;
    let (spawn_idx, group_idx, npc_idx) = npc.spawn_ref;
    let template = world.data.spawn_data.spawns.get(spawn_idx)?;
    let line = template.groups.get(group_idx)?.npcs.get(npc_idx)?;
    (line.npc_id == npc.npc_id).then_some((template, group_idx))
}

fn groups_named(world: &World, name: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (spawn_idx, template) in world.data.spawn_data.spawns.iter().enumerate() {
        for (group_idx, group) in template.groups.iter().enumerate() {
            if group.name.as_deref() == Some(name) {
                found.push((spawn_idx, group_idx));
            }
        }
    }
    found
}

/// `SpawnGroup.despawnAll` — every NPC still standing from this group's lines
/// goes, including corpses waiting to decay. Their pending respawns are left
/// to [`respawn_is_in_phase`], which refuses to place an out-of-phase group.
fn despawn_group(world: &mut World, spawn_idx: usize, group_idx: usize) {
    let mut victims: Vec<Npc> = Vec::new();
    world.objects.for_each_mut::<&Npc>(|npc| {
        if npc.spawn_ref.0 == spawn_idx && npc.spawn_ref.1 == group_idx {
            victims.push(npc.clone());
        }
    });
    for npc in victims {
        let is_living_boss = boss_respawn::is_db_saved(world, npc.spawn_ref)
            && !crate::game_loop::helpers::is_dead(world, npc.object_id);
        if is_living_boss {
            withdraw_boss_after_fight(world, npc.object_id);
        } else {
            crate::game_loop::npc::despawn_npc_by_oid(world, npc.object_id);
        }
    }
}

const BOSS_FIGHT_CHECK_TICKS: u64 = 30 * TICKS_PER_SECOND;

/// A raid boss whose time is over leaves once nobody fights him any more.
pub(crate) fn withdraw_boss_after_fight(world: &mut World, boss_oid: i32) {
    let Some(npc) = world.objects.get_component::<Npc>(&boss_oid) else {
        return;
    };
    let (spawn_idx, group_idx, _) = npc.spawn_ref;
    if may_group_stand(world, spawn_idx, group_idx)
        || crate::game_loop::helpers::is_dead(world, boss_oid)
    {
        return;
    }
    let is_fighting = world
        .objects
        .get_component::<AggroList>(&boss_oid)
        .is_some_and(|aggro| !aggro.0.is_empty());
    if is_fighting {
        world.scheduler.schedule(
            world.tick + BOSS_FIGHT_CHECK_TICKS,
            ScheduledTask::BossWithdrawal { boss_oid },
        );
    } else {
        boss_respawn::withdraw(world, boss_oid);
    }
}

/// Whether an NPC of this group may appear now: a script has not switched the
/// group off, and it is its time of the day.
pub(crate) fn may_group_stand(world: &World, spawn_idx: usize, group_idx: usize) -> bool {
    !world.stopped_spawn_groups.contains(&(spawn_idx, group_idx))
        && respawn_is_in_phase(world, spawn_idx, group_idx)
}

/// The respawn guard: a mob killed just before its phase ended must not walk
/// back out of the ground during the other half of the day (Java's
/// `despawnAll` stops the spawns outright; here the scheduled respawn task
/// survives the despawn, so it is filtered when it fires).
fn respawn_is_in_phase(world: &World, spawn_idx: usize, group_idx: usize) -> bool {
    let Some(template) = world.data.spawn_data.spawns.get(spawn_idx) else {
        return true;
    };
    if template.ai.as_deref() != Some(DAY_NIGHT_AI) {
        return true;
    }
    let night = crate::game_loop::upkeep::game_time::is_night_at(world.now_millis());
    let group_name = template
        .groups
        .get(group_idx)
        .and_then(|g| g.name.as_deref());
    is_night_group(group_name).is_none_or(|night_group| night_group == night)
}

// ---------------------------------------------------------------------------
// NoRandomActivity
// ---------------------------------------------------------------------------

/// `ai="NoRandomActivity"`.
const NO_RANDOM_ACTIVITY_AI: &str = "NoRandomActivity";

/// Java `NoRandomActivity.onSpawnNpc`: the per-NPC `setRandomWalking` /
/// `setRandomAnimation` overrides its template would otherwise decide. Present
/// only on NPCs whose spawn template asks for it, so the common case pays
/// nothing.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct SpawnActivity {
    pub random_walk: bool,
    pub random_animation: bool,
}

/// Apply the spawn template's `ai=` script to a freshly placed NPC. Called
/// from the spawn path (Java's `onSpawnNpc` notification).
pub(crate) fn apply_spawn_ai(world: &mut World, npc_oid: i32, spawn_idx: usize) {
    dismiss_reinforcements(world, npc_oid);
    let Some(template) = world.data.spawn_data.spawns.get(spawn_idx) else {
        return;
    };
    if template.ai.as_deref() != Some(NO_RANDOM_ACTIVITY_AI) || template.parameters.is_empty() {
        return;
    }
    let flag = |name: &str| {
        template
            .parameters
            .get(name)
            .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    };
    let activity = SpawnActivity {
        random_walk: !flag("disableRandomWalk"),
        random_animation: !flag("disableRandomAnimation"),
    };
    world.objects.add_components(&npc_oid, activity);
}

/// `Npc.setRandomWalking(false)`.
pub(crate) fn disable_random_walk(world: &mut World, npc_oid: i32) {
    let template_animates = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .and_then(|npc| npc.template(world))
        .is_none_or(|template| template.random_animation);
    let activity = SpawnActivity {
        random_walk: false,
        random_animation: random_animation_enabled(world, npc_oid, template_animates),
    };
    world.objects.add_components(&npc_oid, activity);
}

/// `Npc.isRandomWalkingEnabled()` — the template flag unless this NPC's spawn
/// template overrode it.
pub(crate) fn random_walk_enabled(world: &World, npc_oid: i32, template_flag: bool) -> bool {
    world
        .objects
        .get_component::<SpawnActivity>(&npc_oid)
        .map_or(template_flag, |a| a.random_walk)
}

/// `Npc.hasRandomAnimation()`'s per-NPC half.
pub(crate) fn random_animation_enabled(world: &World, npc_oid: i32, template_flag: bool) -> bool {
    world
        .objects
        .get_component::<SpawnActivity>(&npc_oid)
        .map_or(template_flag, |a| a.random_animation)
}
