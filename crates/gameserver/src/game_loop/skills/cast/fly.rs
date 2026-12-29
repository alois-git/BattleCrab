//! Rush skills, which move the caster to the target when the cast launches.

use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components;
use crate::model::skill::Skill;
use crate::model::skill::target::SkillFly;
use crate::world::World;

/// Moves the caster of a rush or jump skill to where it ends, as far as the terrain allows,
/// and drops what the caster was about to do.
pub(super) fn handle_skill_fly(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    fly: SkillFly,
) {
    let Some(from) = maybe_position(world, caster_oid) else {
        return;
    };
    use std::f64::consts::PI;
    let offset = position::heading_offset;
    let mut fly_type = crate::enums::FlyType::Charge;
    let (x, y, z) = match fly {
        SkillFly::ToTarget if caster_oid == target_oid => {
            // The formula turns the caster around twice, so the flight goes `cast_range`
            // straight ahead.
            offset(&from, from.heading, PI, skill.cast_range as f64)
        }
        SkillFly::ToTarget => {
            let Some(to) = maybe_position(world, target_oid) else {
                return;
            };
            (to.x, to.y, to.z)
        }
        SkillFly::Back => {
            fly_type = crate::enums::FlyType::WarpBack;
            offset(&from, from.heading, 0.0, skill.cast_range as f64)
        }
        SkillFly::TargetLeft | SkillFly::TargetRight => {
            let Some(to) = maybe_position(world, target_oid) else {
                return;
            };
            let course = if fly == SkillFly::TargetLeft {
                270f64.to_radians()
            } else {
                90f64.to_radians()
            };
            let radius = |oid: i32| {
                world
                    .objects
                    .get_component::<components::space::Collision>(&oid)
                    .map_or(0.0, |c| c.radius)
            };
            offset(
                &to,
                to.heading,
                course,
                radius(caster_oid) + radius(target_oid),
            )
        }
    };

    // A player on a wyvern does not need solid ground.
    let flying = world
        .objects
        .get_component::<Player>(&caster_oid)
        .is_some_and(Player::is_flying);
    let dest = if flying {
        (x, y, z)
    } else {
        world
            .geo
            .get_valid_location(from.x, from.y, from.z, x, y, z)
    };

    // This drops only what waits behind the cast. `attack_after_cast` starts the attack for
    // a skill that is followed by one.
    world
        .objects
        .remove_component::<components::combat::Intent>(&caster_oid);

    position::slide_to(world, caster_oid, dest, fly_type);
    // Forced, because `slide_to` skips the zone check for moves shorter than 100 units.
    crate::game_loop::space::zones::revalidate_zone(world, caster_oid, true);
}
