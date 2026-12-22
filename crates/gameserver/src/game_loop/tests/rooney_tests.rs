//! CT_0 `ai/areas/ForgeOfTheGods/Rooney`.

use super::*;

const ROONEY: i32 = 32049;
const ONE_MINUTE_TICKS: u64 = 600;

fn rooney_world() -> (World, i32) {
    let (mut world, _db, _link) = quest_test_world();
    let mut template = crate::data::npc_data::default_template(ROONEY);
    template.type_name = "Folk".into();
    world.data.npc_data.insert_for_test(template);
    crate::game_loop::quests::notify_load(&mut world);
    let rooney = world
        .npcs_by_id
        .get(&ROONEY)
        .and_then(|oids| oids.first().copied())
        .expect("Rooney spawns at boot");
    (world, rooney)
}

fn position(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world
        .objects
        .get_component::<model::components::space::Position>(&oid)
        .unwrap();
    (pos.x, pos.y, pos.z)
}

fn script_value(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<model::npc::Npc>(&oid)
        .unwrap()
        .script_value
}

#[test]
fn rooney_waits_four_minutes_after_seeing_a_player_then_moves() {
    let (mut world, rooney) = rooney_world();
    let (x, y, z) = position(&world, rooney);
    assert_eq!(script_value(&world, rooney), 0);

    let _rx = ingame_player(&mut world, 1, 5001, x + 50, y, z);
    crate::game_loop::quests::handle_creature_see_sweep(&mut world);
    assert_eq!(script_value(&world, rooney), 1, "he greets the player");

    for minutes_waited in 2..=5 {
        advance_ticks(&mut world, ONE_MINUTE_TICKS);
        assert_eq!(script_value(&world, rooney), minutes_waited);
        assert_eq!(position(&world, rooney), (x, y, z));
    }
    advance_ticks(&mut world, ONE_MINUTE_TICKS);
    assert_eq!(script_value(&world, rooney), 0, "ready to greet again");

    // Nothing more happens until somebody new comes along.
    let after_the_move = position(&world, rooney);
    advance_ticks(&mut world, 5 * ONE_MINUTE_TICKS);
    assert_eq!(position(&world, rooney), after_the_move);
}
