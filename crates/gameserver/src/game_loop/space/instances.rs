//! Instances: private copies of a part of the world. An instance is made from a template
//! and destroyed some time after the last player has left.

use crate::data::instance_data::ExitType;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::space::position::region_cell_of;
use crate::model::components::space::{InstanceDoorOpen, InstanceId, Position, RegionCell};
use crate::model::door::Door;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::{World, region_of};

/// Creates an instance with its NPCs. Returns its id, or `None` if there is no such
/// template.
pub(crate) fn create_from_template(world: &mut World, template_id: i32) -> Option<i32> {
    let template = world.data.instance_templates.get(template_id)?.clone();
    let instance_id = world.instances.create(template_id);
    for group in &template.groups {
        if !group.spawn_by_default {
            continue;
        }
        for spawn in &group.npcs {
            if let Some(oid) = crate::game_loop::npc::spawn_unseen_npc_at(
                world,
                spawn.npc_id,
                spawn.x,
                spawn.y,
                spawn.z,
                spawn.heading,
            ) {
                world.objects.add_components(&oid, InstanceId(instance_id));
                world.instances.record_npc(instance_id, oid);
            }
        }
    }
    spawn_instance_doors(world, instance_id, &template.doors);
    Some(instance_id)
}

/// Gives the instance its own doors. They open and close independently of those in other
/// instances.
fn spawn_instance_doors(world: &mut World, instance_id: i32, door_ids: &[i32]) {
    for &door_id in door_ids {
        let Some(t) = world.data.door_data.get(door_id) else {
            continue;
        };
        let (x, y, z, hp, default_open) = (t.x, t.y, t.z, t.hp_max, t.open_by_default);
        let object_id = world.next_npc_object_id;
        world.next_npc_object_id += 1;
        let region = region_of(x, y);
        world.objects.spawn(
            object_id,
            (
                Door {
                    object_id,
                    door_id,
                    auto_close_seq: 0,
                    current_hp: hp,
                    max_hp: hp,
                },
                Position {
                    x,
                    y,
                    z,
                    heading: 0,
                },
                RegionCell(region),
                InstanceId(instance_id),
                InstanceDoorOpen(default_open),
            ),
        );
        world
            .door_regions
            .entry(region)
            .or_default()
            .push(object_id);
        world.instances.record_door(instance_id, object_id);
    }
}

/// Opens or closes a door of an instance. Not used at the moment.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn open_close_door(world: &mut World, instance_id: i32, door_id: i32, open: bool) {
    let Some(&door_oid) = world
        .instances
        .get(instance_id)
        .map(|i| &i.doors)
        .and_then(|doors| {
            doors.iter().find(|&&oid| {
                world
                    .objects
                    .get_component::<Door>(&oid)
                    .is_some_and(|d| d.door_id == door_id)
            })
        })
    else {
        return;
    };
    if let Some(state) = world
        .objects
        .get_component_mut::<InstanceDoorOpen>(&door_oid)
    {
        state.0 = open;
    }
    broadcast_instance_door(world, instance_id, door_oid);
}

/// Push a door copy's `DoorInfo` + `DoorStatusUpdate` to the instance.
fn broadcast_instance_door(world: &World, instance_id: i32, door_oid: i32) {
    let Some(door) = world.objects.get_component::<Door>(&door_oid) else {
        return;
    };
    let Some(t) = world.data.door_data.get(door.door_id) else {
        return;
    };
    let Some(region) = region_cell_of(world, door_oid) else {
        return;
    };
    let open = crate::game_loop::npc::doors::door_open_state(world, door_oid, door.door_id);
    let enemy = crate::game_loop::npc::doors::door_is_enemy(world, door_oid, t);
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance_id,
        &server_packets::door_info(door, open, enemy),
    );
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance_id,
        &server_packets::door_status_update(door, open, enemy),
    );
}

/// Moves a player into the instance and remembers where the player came from.
pub(crate) fn enter(world: &mut World, player: i32, instance_id: i32) {
    let Some(template_id) = world.instances.get(instance_id).map(|i| i.template_id) else {
        return;
    };
    // A player with no Position cannot have entered; the origin fallback is
    // unreachable in practice and only keeps the return location total.
    let ret = pos_of(world, player).unwrap_or((0, 0, 0));
    world.instances.add_member(instance_id, player, ret);
    world
        .objects
        .add_components(&player, InstanceId(instance_id));
    if let Some(loc) = world
        .data
        .instance_templates
        .get(template_id)
        .and_then(|t| t.enter)
    {
        crate::game_loop::death::teleport_player(world, player, loc.0, loc.1, loc.2);
    }
}

/// Takes a player out of the instance and returns the place where the player belongs now,
/// with the id of the template. This is the exit of the instance or the place the player
/// came from. The caller must move the player.
fn leave_instance(
    world: &mut World,
    player: i32,
    instance_id: i32,
) -> (i32, Option<(i32, i32, i32)>) {
    let template_id = world
        .instances
        .get(instance_id)
        .map_or(0, |i| i.template_id);
    let ret = world
        .instances
        .remove_member(instance_id, player, world.tick);
    world.objects.remove_component::<InstanceId>(&player);
    let dest = match world
        .data
        .instance_templates
        .get(template_id)
        .map(|t| t.exit)
    {
        Some(ExitType::Fixed(x, y, z)) => Some((x, y, z)),
        _ => ret,
    };
    (template_id, dest)
}

/// Sends a player out of the instance. If it was the last one, the instance is destroyed
/// after a while.
pub(crate) fn exit(world: &mut World, player: i32) {
    let instance_id = instance_of(world, player);
    if instance_id == 0 {
        return;
    }
    let (template_id, dest) = leave_instance(world, player, instance_id);
    if let Some((x, y, z)) = dest {
        crate::game_loop::death::teleport_player(world, player, x, y, z);
    }

    if world.instances.member_count(instance_id) == 0 {
        let empty_min = world
            .data
            .instance_templates
            .get(template_id)
            .map_or(0, |t| t.empty_destroy_min);
        // 600 ticks are one minute.
        let delay = (empty_min.max(0) as u64) * 600;
        world.scheduler.schedule(
            world.tick + delay.max(1),
            ScheduledTask::InstanceEmptyCheck { instance_id },
        );
    }
}

/// `InstanceEmptyCheck`: destroy the instance if it is still empty (a member may
/// have re-entered during the grace period).
pub(crate) fn handle_empty_check(world: &mut World, instance_id: i32) {
    if world.instances.member_count(instance_id) == 0 {
        destroy(world, instance_id);
    }
}

/// Destroys an instance. Players who are still inside are sent out first.
pub(crate) fn destroy(world: &mut World, instance_id: i32) {
    let members: Vec<i32> = world
        .instances
        .get(instance_id)
        .map(|i| i.members.keys().copied().collect())
        .unwrap_or_default();
    for member in members {
        exit(world, member);
    }
    let npcs = world
        .instances
        .get(instance_id)
        .map(|i| i.npcs.clone())
        .unwrap_or_default();
    for npc_oid in npcs {
        crate::game_loop::npc::despawn_npc_by_oid(world, npc_oid);
    }
    let doors = world
        .instances
        .get(instance_id)
        .map(|i| i.doors.clone())
        .unwrap_or_default();
    for door_oid in doors {
        despawn_instance_door(world, instance_id, door_oid);
    }
    world.instances.destroy(instance_id);
}

/// Remove one instance door copy: DeleteObject to the instance, drop it from the
/// region index, and despawn the entity.
fn despawn_instance_door(world: &mut World, instance_id: i32, door_oid: i32) {
    let region = region_cell_of(world, door_oid).unwrap_or((0, 0));
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance_id,
        &server_packets::delete_object(door_oid),
    );
    if let Some(ids) = world.door_regions.get_mut(&region) {
        ids.retain(|&id| id != door_oid);
    }
    world.objects.despawn(&door_oid);
}

/// A player died in an instance. Without a resurrection within `EjectDeadPlayerTime` the
/// player is sent out. 0 switches this off.
pub(crate) fn arm_eject_on_death(world: &mut World, player: i32) {
    let instance_id = instance_of(world, player);
    if instance_id == 0 {
        return;
    }
    let seconds = world.cfg.general.eject_dead_player_time_seconds;
    if seconds <= 0 {
        return;
    }
    crate::game_loop::helpers::send_message_to_player(
        world,
        player,
        &format!(
            "If you are not resurrected within {seconds} seconds, you will be expelled from the instance zone."
        ),
    );
    world.scheduler.schedule(
        world.tick + (seconds as u64) * 10,
        ScheduledTask::InstanceEjectDead {
            player_object_id: player,
        },
    );
}

/// Sends the player out of the instance, unless the player is alive again.
pub(crate) fn handle_eject_dead(world: &mut World, player: i32) {
    if !crate::game_loop::helpers::is_dead(world, player) {
        return;
    }
    if instance_of(world, player) == 0 {
        return;
    }
    exit(world, player);
}

const INSTANCE_RESTORE_VAR: &str = "INSTANCE_RESTORE";

/// A player logs out inside an instance. With `RestorePlayerInstance` the instance is
/// remembered for the next login. Otherwise the character is moved to the exit.
pub(crate) fn on_player_logout(world: &mut World, player: i32) {
    let instance_id = instance_of(world, player);
    if instance_id == 0 {
        return;
    }
    if world.cfg.general.restore_player_instance {
        if let Some(vars) = world
            .objects
            .get_component_mut::<crate::model::components::player::PlayerVariables>(&player)
        {
            vars.0
                .insert(INSTANCE_RESTORE_VAR.to_string(), instance_id.to_string());
        }
        return;
    }
    // Off: park them at the exit location so the stored position is somewhere
    // that still exists next time.
    let (_, dest) = leave_instance(world, player, instance_id);
    if let Some((x, y, z)) = dest
        && let Some(pos) = world
            .objects
            .get_component_mut::<crate::model::components::space::Position>(&player)
    {
        pos.x = x;
        pos.y = y;
        pos.z = z;
    }
}

/// Brings a player back into the instance of the last logout, if it still exists.
pub(crate) fn restore_on_login(world: &mut World, player: i32) {
    let stored = world
        .objects
        .get_component::<crate::model::components::player::PlayerVariables>(&player)
        .and_then(|v| v.0.get(INSTANCE_RESTORE_VAR).cloned());
    let Some(raw) = stored else { return };
    // This is only tried once.
    if let Some(vars) = world
        .objects
        .get_component_mut::<crate::model::components::player::PlayerVariables>(&player)
    {
        vars.0.remove(INSTANCE_RESTORE_VAR);
    }
    if !world.cfg.general.restore_player_instance {
        return;
    }
    let Ok(instance_id) = raw.parse::<i32>() else {
        return;
    };
    if world.instances.get(instance_id).is_none() {
        return;
    }
    let ret = pos_of(world, player).unwrap_or((0, 0, 0));
    world.instances.add_member(instance_id, player, ret);
    world
        .objects
        .add_components(&player, InstanceId(instance_id));
}

/// [`instance_of`] for the config tests, which assert membership directly.
#[cfg(test)]
pub(crate) fn instance_of_for_test(world: &World, player: i32) -> i32 {
    instance_of(world, player)
}
