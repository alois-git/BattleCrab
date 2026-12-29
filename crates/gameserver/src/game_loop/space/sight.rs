//! Whether one object sees another.

use crate::data::door_data::DoorTemplate;
use crate::game_loop::space::position::{maybe_position, pos_of};
use crate::geo::GeoEngine;
use crate::geo::doors::share_before_outline;
use crate::model::door::Door;
use crate::world::World;

pub(crate) fn can_see(world: &World, observer_oid: i32, target_oid: i32) -> bool {
    pos_of(world, observer_oid).is_some_and(|from| can_see_from(world, from, target_oid))
}

pub(crate) fn can_see_from(world: &World, from: (i32, i32, i32), target_oid: i32) -> bool {
    let Some(target) = maybe_position(world, target_oid) else {
        return false;
    };
    let door_template = world
        .objects
        .get_component::<Door>(&target_oid)
        .and_then(|door| world.data.door_data.get(door.door_id));
    match door_template {
        Some(door) => can_see_door(&world.geo, from, door),
        None => {
            let (x, y, z) = from;
            world
                .geo
                .can_see_target(x, y, z, target.x, target.y, target.z)
        }
    }
}

/// Whether a door can be seen. A closed door would hide itself, so only the ground can hide
/// it here. Someone who sees the ground just in front of the door sees the door too. Its
/// middle is not used, because for some doors that point is under the ground or inside a
/// wall.
pub(crate) fn can_see_door(
    geo: &GeoEngine,
    (x, y, z): (i32, i32, i32),
    door: &DoorTemplate,
) -> bool {
    const GAP_TO_DOOR: f64 = 10.0;
    let middle_x = door.node_x.iter().sum::<i32>() / 4;
    let middle_y = door.node_y.iter().sum::<i32>() / 4;
    let bottom_z = door.node_z.min(geo.get_height(door.x, door.y, door.node_z)) - 1;
    if geo.is_terrain_transparent(x, y, z, middle_x, middle_y, bottom_z + door.height / 4) {
        return true;
    }
    let Some(share) =
        share_before_outline(&door.node_x, &door.node_y, (x, y), (middle_x, middle_y))
    else {
        return false;
    };
    let (dx, dy) = ((middle_x - x) as f64, (middle_y - y) as f64);
    let distance = dx.hypot(dy);
    let share = ((share * distance - GAP_TO_DOOR) / distance).max(0.0);
    let front_x = x + (dx * share) as i32;
    let front_y = y + (dy * share) as i32;
    let front_z = geo.get_height(front_x, front_y, door.node_z);
    geo.is_terrain_transparent(x, y, z, front_x, front_y, front_z)
}
