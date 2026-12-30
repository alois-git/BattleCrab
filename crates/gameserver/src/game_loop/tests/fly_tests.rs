//! Skills that throw their victims away, and charges.

use super::*;
use crate::game_loop::skills::effects::fly;
use crate::model::components::space::{ChargeDestination, Movement, Position};
use crate::network::server_packets::opcodes;

const CASTER: i32 = 1001;
const VICTIM: i32 = 1002;

fn place(world: &World, oid: i32) -> (i32, i32) {
    let at = world.objects.get_component::<Position>(&oid).unwrap();
    (at.x, at.y)
}

fn dist_skill(id: i32, level: i32) -> crate::model::skill::Skill {
    crate::data::SkillData::load_from(crate::data::DIST_GAME)
        .get(id, level)
        .unwrap()
        .clone()
}

/// Dimensional Shock (5004) throws its victims 300 away from the caster.
#[test]
fn a_shock_throws_the_victim_away_and_stops_it() {
    let (mut world, _db, _l) = cast_test_world();
    let _caster = ingame_caster(&mut world, 1, CASTER, 0, 0);
    let mut rx = ingame_caster(&mut world, 2, VICTIM, 100, 0);
    let skill = dist_skill(5004, 1);
    let vitals = world
        .objects
        .get_component_mut::<model::components::stats::Vitals>(&VICTIM)
        .unwrap();
    (vitals.max_hp, vitals.cur_hp) = (1_000_000, 1_000_000.0);
    drain(&mut rx);
    crate::game_loop::skills::effects::apply_skill_effects(&mut world, CASTER, VICTIM, &skill);
    assert_eq!(place(&world, VICTIM), (400, 0));
    assert!(!world.objects.has_component::<Movement>(&VICTIM));
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == opcodes::FLY_TO_LOCATION)
    );
}

/// The charge goes where the target stood when the cast began, and only once per cast.
#[test]
fn a_charge_ends_where_it_was_aimed() {
    let (mut world, _db, _l) = cast_test_world();
    let _caster = ingame_caster(&mut world, 1, CASTER, 0, 0);
    let _victim = ingame_caster(&mut world, 2, VICTIM, 100, 0);
    let skill = dist_skill(5015, 2);
    fly::aim_charge(&mut world, CASTER, VICTIM, &skill);
    crate::game_loop::space::position::set_position(&mut world, VICTIM, (0, 100, 0));
    for _ in 0..2 {
        crate::game_loop::skills::effects::apply_skill_effects(&mut world, CASTER, VICTIM, &skill);
        assert_eq!(place(&world, CASTER), (500, 0));
    }
    assert!(!world.objects.has_component::<ChargeDestination>(&CASTER));
}
