//! Skills that throw their victims away, and the charge of Frintezza's demons.

use super::apply_block_actions_interrupt;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::space::position::{fly_to, maybe_position};
use crate::model::components::space::{ChargeDestination, Position};
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets::FlightKind;
use crate::world::World;

/// A flight that is blocked is tried again at 1/2, 1/3 and so on of its length.
const MAX_FLIGHT_TRIES: i32 = 6;
/// Nobody lands further than this above or below their old place.
const MAX_LANDING_HEIGHT: i32 = 300;

/// Throws the target straight away from the caster and stops what it is doing. A target
/// that has no free place to land stays where it is.
pub(super) fn throw_away(world: &mut World, caster_oid: i32, target_oid: i32, radius: i32) {
    if is_dead(world, target_oid) {
        return;
    }
    let (Some(caster_at), Some(target_at)) = (
        maybe_position(world, caster_oid),
        maybe_position(world, target_oid),
    ) else {
        return;
    };
    apply_block_actions_interrupt(world, target_oid);
    let landing = landing_place(world, &caster_at, &target_at, radius);
    fly_to(world, target_oid, landing, FlightKind::Parabola);
}

fn landing_place(
    world: &World,
    from: &Position,
    target: &Position,
    radius: i32,
) -> (i32, i32, i32) {
    let (dx, dy, dz) = (
        f64::from(target.x - from.x),
        f64::from(target.y - from.y),
        f64::from(target.z - from.z),
    );
    // The height is part of the distance, so a target above or below the caster is thrown
    // less far.
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let (dir_x, dir_y) = if distance > 0.0 {
        (dx / distance, dy / distance)
    } else {
        (1.0, 1.0)
    };
    let geo = &world.geo;
    (1..=MAX_FLIGHT_TRIES)
        .map(|part| {
            let length = f64::from(radius / part);
            let x = (f64::from(target.x) + dir_x * length) as i32;
            let y = (f64::from(target.y) + dir_y * length) as i32;
            (x, y, geo.get_height(x, y, target.z))
        })
        .find(|&(x, y, z)| {
            (z - target.z).abs() <= MAX_LANDING_HEIGHT
                && geo.can_move_to_target(target.x, target.y, target.z, x, y, z)
        })
        .unwrap_or((target.x, target.y, target.z))
}

/// Remembers where a charging skill ends. The charge goes towards the place where the target
/// stands when the cast starts, and stops at the first wall.
pub(crate) fn aim_charge(world: &mut World, caster_oid: i32, target_oid: i32, skill: &Skill) {
    let Some(radius) = skill.effects.iter().find_map(|effect| match effect {
        SkillEffect::FlySelf { radius } => Some(f64::from(*radius)),
        _ => None,
    }) else {
        return;
    };
    let (Some(caster_at), Some(target_at)) = (
        maybe_position(world, caster_oid),
        maybe_position(world, target_oid),
    ) else {
        return;
    };
    let angle = f64::from(target_at.y - caster_at.y).atan2(f64::from(target_at.x - caster_at.x));
    let x = (f64::from(caster_at.x) + radius * angle.cos()) as i32;
    let y = (f64::from(caster_at.y) + radius * angle.sin()) as i32;
    let destination =
        world
            .geo
            .get_valid_location(caster_at.x, caster_at.y, caster_at.z, x, y, caster_at.z);
    world
        .objects
        .add_components(&caster_oid, ChargeDestination(destination));
}

/// Moves the caster to the end of the charge. The skill calls this for each victim, but only
/// the first call finds a destination.
pub(super) fn finish_charge(world: &mut World, caster_oid: i32) {
    let Some(ChargeDestination(destination)) = world
        .objects
        .get_component::<ChargeDestination>(&caster_oid)
        .copied()
    else {
        return;
    };
    world
        .objects
        .remove_component::<ChargeDestination>(&caster_oid);
    fly_to(world, caster_oid, destination, FlightKind::Blink);
}
