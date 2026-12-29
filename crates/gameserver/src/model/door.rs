//! Doors. All doors of `DoorData.xml` are created at boot. A closed door blocks movement
//! and sight, which the grid in `geo::doors::DoorGrid` handles. The gates of a castle have
//! HP and can be destroyed.

use bevy_ecs::component::Component;

use crate::model::components::space::{Position, RegionCell};
use crate::world::{World, region_of};

/// The basics of a door. Whether it is open is only stored in `geo::doors::DoorGrid`,
/// because the pathfinding thread needs it too.
#[derive(Debug, Clone, Component)]
pub struct Door {
    pub object_id: i32,
    pub door_id: i32,
    /// Raised whenever the door opens or closes, so that an older timer does not close it.
    pub auto_close_seq: u64,
    /// Only the doors of castles and clan halls with a siege take damage. 0 means
    /// destroyed.
    pub current_hp: i32,
    /// The template's HP times the reinforcement bought at the chamberlain.
    pub max_hp: i32,
}

/// Creates all doors at boot. The collision grid is filled separately.
pub fn spawn_doors(world: &mut World) -> usize {
    let mut placed = 0;
    for i in 0..world.data.door_data.doors.len() {
        spawn_door_at(world, i);
        placed += 1;
    }
    if placed > 0 {
        tracing::info!("DoorData: Spawned {placed} doors.");
    }
    placed
}

/// Test hook: spawn one synthetic door (template + entity + collision shape).
#[doc(hidden)]
pub fn spawn_door_for_test(
    world: &mut World,
    template: crate::data::door_data::DoorTemplate,
) -> i32 {
    // Collision registration needs a uniquely-held engine (tests only).
    if let Some(geo) = std::sync::Arc::get_mut(&mut world.geo) {
        geo.doors.register(
            template.id,
            template.node_x,
            template.node_y,
            template.z_min(),
            template.z_max(),
            template.open_by_default,
        );
    }
    world.data.door_data.insert_for_test(template);
    spawn_door_at(world, world.data.door_data.doors.len() - 1)
}

/// Creates one door from its template and returns its object id. It takes an index, because
/// `world` cannot be borrowed twice.
fn spawn_door_at(world: &mut World, index: usize) -> i32 {
    let t = &world.data.door_data.doors[index];
    let (door_id, x, y, z, hp) = (t.id, t.x, t.y, t.z, t.hp_max);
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
        ),
    );
    world
        .door_regions
        .entry(region)
        .or_default()
        .push(object_id);
    object_id
}
