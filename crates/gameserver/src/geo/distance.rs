use crate::model::components::space::Position;
use crate::world::World;

pub fn position_of(world: &World, oid: i32) -> Option<(i32, i32, i32)> {
    world
        .objects
        .get_component::<Position>(&oid)
        .map(|p| (p.x, p.y, p.z))
}
pub fn distance_2d(world: &World, a: i32, b: i32) -> Option<f64> {
    let (ax, ay, _) = position_of(world, a)?;
    let (bx, by, _) = position_of(world, b)?;
    Some(distance_2d_xy(ax, ay, bx, by))
}

/// The distance with the height, as used for the cast range of NPCs.
pub fn distance_3d(world: &World, a: i32, b: i32) -> Option<f64> {
    let (ax, ay, az) = position_of(world, a)?;
    let (bx, by, bz) = position_of(world, b)?;
    Some(dist3d_xyz(ax, ay, az, bx, by, bz))
}

/// Whether two objects are at most `range` apart, without the height. False if one of them
/// has left the world. Use [`within_3d`] if the height matters.
pub fn within_2d(world: &World, a: i32, b: i32, range: f64) -> bool {
    distance_2d(world, a, b).is_some_and(|d| d <= range)
}

/// Whether two objects are at most `range` apart, with the height. False if one of them has
/// left the world.
pub fn within_3d(world: &World, a: i32, b: i32, range: f64) -> bool {
    distance_3d(world, a, b).is_some_and(|d| d <= range)
}

/// Whether an object is at most `range` from a point, without the height. False if it has
/// left the world.
pub fn within_2d_xy(world: &World, oid: i32, x: i32, y: i32, range: f64) -> bool {
    position_of(world, oid).is_some_and(|(ox, oy, _)| distance_2d_xy(ox, oy, x, y) <= range)
}

/// Whether an object is at most `range` from a point, with the height. False if it has left
/// the world.
pub fn within_3d_xyz(world: &World, oid: i32, x: i32, y: i32, z: i32, range: f64) -> bool {
    position_of(world, oid).is_some_and(|(ox, oy, oz)| dist3d_xyz(ox, oy, oz, x, y, z) <= range)
}

pub fn dist3d_xyz(x1: i32, y1: i32, z1: i32, x2: i32, y2: i32, z2: i32) -> f64 {
    (((x2 - x1) as f64).powi(2) + ((y2 - y1) as f64).powi(2) + ((z2 - z1) as f64).powi(2)).sqrt()
}

pub fn distance_2d_xy(tx: i32, ty: i32, cx: i32, cy: i32) -> f64 {
    (((tx - cx) as f64).powi(2) + ((ty - cy) as f64).powi(2)).sqrt()
}

/// Like [`within_3d`], but measured between the edges of the two objects and not their
/// centres. This matters for large NPCs.
pub fn within_3d_collision(world: &World, a: i32, b: i32, range: f64) -> bool {
    use crate::model::components::space::Collision;
    let radius = |oid: &i32| {
        world
            .objects
            .get_component::<Collision>(oid)
            .map(|c| c.radius)
            .unwrap_or(0.0)
    };
    let reach = range + radius(&a) + radius(&b);
    distance_3d(world, a, b).is_some_and(|d| d <= reach)
}
