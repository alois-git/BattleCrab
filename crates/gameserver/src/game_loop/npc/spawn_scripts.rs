//! Spawn groups with rules of their own, named by `ai="…"` in the spawn files.
//!
//! - `DayNightSpawns`: some groups only appear by day, others only by night.
//!   [`area::handle_day_night_check`] notices the change.
//! - `NoRandomActivity`: these NPCs do not walk around or play idle animations.

use super::boss_respawn;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::npc::{AggroList, Npc};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const DAY_NIGHT_AI: &str = "DayNightSpawns";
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

/// Places the monsters of the current half of the day when the server starts.
pub(crate) fn activate_at_boot(world: &mut World) {
    let night = crate::game_loop::upkeep::game_time::is_night_at(world.now_millis());
    let placed = apply_phase(world, night, false);
    tracing::info!(
        "DayNightSpawns: {} phase active, {placed} NPCs placed.",
        if night { "night" } else { "day" }
    );
}

/// Day or night has begun: its monsters appear, and those of the other half disappear.
pub(crate) fn on_day_night_change(world: &mut World, night: bool) {
    let placed = apply_phase(world, night, true);
    tracing::info!(
        "DayNightSpawns: turned {}, {placed} NPCs placed.",
        if night { "night" } else { "day" }
    );
}

/// Switches between the monsters of the day and of the night. At the start of the server
/// nothing stands yet, so `despawn_stale` is false.
fn apply_phase(world: &mut World, night: bool, despawn_stale: bool) -> usize {
    let mut groups_to_place = Vec::new();
    let mut groups_to_remove = rustc_hash::FxHashSet::default();
    for (spawn_idx, spawn) in world.data.spawn_data.spawns.iter().enumerate() {
        if spawn.ai.as_deref() != Some(DAY_NIGHT_AI) {
            continue;
        }
        for (group_idx, group) in spawn.groups.iter().enumerate() {
            match is_night_group(group.name.as_deref()) {
                Some(night_group) if night_group == night => {
                    groups_to_place.push((spawn_idx, group_idx));
                }
                Some(_) => {
                    groups_to_remove.insert((spawn_idx, group_idx));
                }
                None => {}
            }
        }
    }

    if despawn_stale {
        // This looks at every NPC of the world, so it runs once for all groups together.
        despawn_npcs_of(world, |group| groups_to_remove.contains(&group));
    }
    let mut placed = 0;
    for (spawn_idx, group_idx) in groups_to_place {
        let fresh = spawn_group(world, spawn_idx, group_idx);
        placed += fresh.len();
        // Players may already be standing there, so the new monsters must be shown
        // to them. At the server start nobody is there.
        if despawn_stale {
            for oid in fresh {
                crate::game_loop::npc::introduce_npc(world, oid);
            }
        }
    }
    placed
}

/// Places all NPCs of a group and returns their object ids.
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

/// Places all groups with this name and shows them to the players nearby.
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

/// Removes all groups with this name.
pub(crate) fn despawn_group_named(world: &mut World, name: &str) {
    for (spawn_idx, group_idx) in groups_named(world, name) {
        world.stopped_spawn_groups.insert((spawn_idx, group_idx));
        despawn_group(world, spawn_idx, group_idx);
    }
}

/// Like [`despawn_group_named`] for a name with hundreds of groups: it looks through the
/// NPCs of the world only once.
pub(crate) fn despawn_many_groups_named(world: &mut World, name: &str) {
    let groups = groups_named(world, name);
    world.stopped_spawn_groups.extend(groups.iter().copied());
    let groups: rustc_hash::FxHashSet<(usize, usize)> = groups.into_iter().collect();
    despawn_npcs_of(world, |group| groups.contains(&group));
}

/// When the body of the NPC in the group `caller` has disappeared, the group
/// `reinforcements` of the same spawn appears.
const CALLS_REINFORCEMENTS_AI: &str = "CallsReinforcements";
const REINFORCEMENTS_GROUP: &str = "reinforcements";

/// The reinforcements group of the spawn that this NPC is the caller of.
fn reinforcements_called_by(world: &World, npc: &Npc) -> Option<(usize, usize)> {
    let (spawn_idx, _, _) = npc.spawn_ref;
    let template = world.data.spawn_data.spawns.get(spawn_idx)?;
    let is_caller = template.ai.as_deref() == Some(CALLS_REINFORCEMENTS_AI)
        && template
            .parameters
            .get("caller")
            .is_some_and(|id| *id == npc.npc_id.to_string());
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

/// Spawns the missing NPCs of a named group, so that each line has its `count` of living
/// ones.
pub(crate) fn fill_group_named(world: &mut World, name: &str) {
    for (spawn_idx, group_idx) in groups_named(world, name) {
        world.stopped_spawn_groups.remove(&(spawn_idx, group_idx));
        fill_group(world, spawn_idx, group_idx);
    }
}

/// Tops up every line of the group to its `count` of living NPCs.
fn fill_group(world: &mut World, spawn_idx: usize, group_idx: usize) {
    let lines = world.data.spawn_data.spawns[spawn_idx].groups[group_idx]
        .npcs
        .len();
    for npc_idx in 0..lines {
        let line = &world.data.spawn_data.spawns[spawn_idx].groups[group_idx].npcs[npc_idx];
        let (npc_id, count) = (line.npc_id, line.count);
        let alive = world.npcs_by_id.get(&npc_id).map_or(0, |oids| {
            oids.iter()
                .filter(|oid| {
                    world
                        .objects
                        .get_component::<Npc>(oid)
                        .is_some_and(|npc| npc.spawn_ref == (spawn_idx, group_idx, npc_idx))
                        && !crate::game_loop::helpers::is_dead(world, **oid)
                })
                .count()
        });
        for _ in alive..count.max(0) as usize {
            if let Some(oid) =
                crate::game_loop::npc::spawn_one(world, spawn_idx, group_idx, npc_idx)
            {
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

pub(crate) fn spawn_name_of(world: &World, npc_oid: i32) -> Option<&str> {
    spawn_template_of(world, npc_oid)?.0.name.as_deref()
}

/// The spawn and the group that an NPC comes from. The NPC id is compared, because an NPC
/// placed by a script has a wrong `spawn_ref`.
fn spawn_template_of(
    world: &World,
    npc_oid: i32,
) -> Option<(&crate::data::spawn_data::SpawnTemplate, usize)> {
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

/// Removes all NPCs of a group, dead bodies too. Respawns that are already planned are
/// stopped by [`respawn_is_in_phase`].
fn despawn_group(world: &mut World, spawn_idx: usize, group_idx: usize) {
    despawn_npcs_of(world, |group| group == (spawn_idx, group_idx));
}

fn despawn_npcs_of(world: &mut World, is_wanted: impl Fn((usize, usize)) -> bool) {
    let mut victims: Vec<Npc> = Vec::new();
    world.objects.for_each_mut::<&Npc>(|npc| {
        if is_wanted((npc.spawn_ref.0, npc.spawn_ref.1)) {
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

/// Whether the group may respawn now. A monster killed shortly before the change between
/// day and night must not come back in the wrong half.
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

const NO_RANDOM_ACTIVITY_AI: &str = "NoRandomActivity";

/// Says for a single NPC whether it walks around and plays idle animations, instead of its
/// template. Only a few NPCs have it.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct SpawnActivity {
    pub random_walk: bool,
    pub random_animation: bool,
}

/// Applies the `ai` of the spawn files to a new NPC.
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

/// Whether this NPC walks around when idle. The spawn files can overrule its template.
pub(crate) fn random_walk_enabled(world: &World, npc_oid: i32, template_flag: bool) -> bool {
    world
        .objects
        .get_component::<SpawnActivity>(&npc_oid)
        .map_or(template_flag, |a| a.random_walk)
}

pub(crate) fn random_animation_enabled(world: &World, npc_oid: i32, template_flag: bool) -> bool {
    world
        .objects
        .get_component::<SpawnActivity>(&npc_oid)
        .map_or(template_flag, |a| a.random_animation)
}
