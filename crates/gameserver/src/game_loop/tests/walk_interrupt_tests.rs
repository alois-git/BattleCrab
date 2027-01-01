//! What stops, slows or steers a walk that is already under way: a root, a
//! fear, a change of speed, a wall between the walker and its target.

use super::*;
use crate::geo::worker::PathEvent;
use crate::model::PlayerIntent;
use crate::model::components::space::PathWait;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets::opcodes;

const CASTER: i32 = 3001;
const WALKER: i32 = 3002;
const CASTER_CLIENT: u32 = 1;
const WALKER_CLIENT: u32 = 2;
const MOB_ID: i32 = 40001;
const ROOT_ID: i32 = 9700;
const STUN_ID: i32 = 9701;
const FEAR_ID: i32 = 9702;
const RESISTED_FEAR_ID: i32 = 9703;
const SLOW_ID: i32 = 9704;

fn debuff(id: i32, effect: SkillEffect) -> Skill {
    Skill {
        id,
        level: 1,
        name: format!("Debuff{id}"),
        target_type: model::skill::target::TargetType::Enemy,
        magic_type: 1,
        effect_point: -100,
        cast_range: 900,
        effect_range: 1000,
        abnormal_time: 30,
        abnormal_level: 1,
        abnormal_type: format!("DEBUFF{id}"),
        activate_rate: -1,
        is_debuff: true,
        can_be_dispelled: true,
        effects: vec![effect],
        ..Default::default()
    }
}

fn half_speed() -> SkillEffect {
    SkillEffect::StatModifier(model::skill::effects::StatModifierEffect {
        stat: Stat::RunSpeed,
        mode: model::stats::StatModifierType::Per,
        amount: -50.0,
        ..Default::default()
    })
}

fn debuff_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, link) = combat_test_world();
    for skill in [
        debuff(ROOT_ID, SkillEffect::Root),
        debuff(STUN_ID, SkillEffect::BlockActions { conditional: false }),
        debuff(FEAR_ID, SkillEffect::Fear { ticks: 5 }),
        Skill {
            activate_rate: 1,
            basic_property: model::skill::BasicProperty::Men,
            ..debuff(RESISTED_FEAR_ID, SkillEffect::Fear { ticks: 5 })
        },
        debuff(SLOW_ID, half_speed()),
    ] {
        world.data.skill_data.insert_for_test(skill);
    }
    (world, db, link)
}

fn x_of(world: &World, oid: i32) -> i32 {
    world.objects.get_component::<Position>(&oid).unwrap().x
}

fn is_walking(world: &World, oid: i32) -> bool {
    world.objects.has_component::<Movement>(&oid)
}

fn click(world: &mut World, client_id: u32, oid: i32, to: (i32, i32, i32)) {
    let from = *world.objects.get_component::<Position>(&oid).unwrap();
    handle_move_backward_to_location(
        world,
        client_id,
        &move_body(to, (from.x, from.y, from.z), 1),
    );
}

fn count_for(packets: &[Vec<u8>], opcode: u8, oid: i32) -> usize {
    packets.iter().filter(|p| is_for(p, opcode, oid)).count()
}

fn intention_of(world: &World, oid: i32) -> NpcIntention {
    world
        .objects
        .get_component::<NpcAi>(&oid)
        .unwrap()
        .intention
}

/// World coordinates of a cell of the test region, whose fence stands at x = 10.
fn cell(world: &World, cell_x: i32, cell_y: i32) -> (i32, i32) {
    use crate::geo::region::{REGION_CELLS_X, REGION_CELLS_Y};
    (
        world.geo.get_world_x(11 * REGION_CELLS_X + cell_x),
        world.geo.get_world_y(10 * REGION_CELLS_Y + cell_y),
    )
}

fn observe_paths(world: &mut World) -> std::sync::mpsc::Receiver<PathRequest> {
    let (tx, rx) = std::sync::mpsc::channel();
    world.path = tx;
    rx
}

fn install_fence(world: &mut World) -> std::sync::mpsc::Receiver<PathRequest> {
    let mut engine = crate::geo::GeoEngine::empty();
    engine.set_region(
        11,
        10,
        crate::geo::synthetic_region(crate::geo::fence_column),
    );
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    observe_paths(world)
}

// ---------------------------------------------------------------------------
// Root (M1)
// ---------------------------------------------------------------------------

#[test]
fn a_root_stops_a_player_who_is_already_running() {
    let (mut world, _db, _l) = debuff_world();
    let mut caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    let mut walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 100, 0);
    click(&mut world, WALKER_CLIENT, WALKER, (1500, 0, 0));
    advance_world(&mut world, 5);
    drain(&mut caster_rx);
    drain(&mut walker_rx);

    land_skill_on_target(&mut world, ROOT_ID, WALKER);

    let rooted_at = x_of(&world, WALKER);
    assert!(rooted_at > 100, "the player was running");
    assert_eq!(
        count_for(&drain(&mut caster_rx), opcodes::STOP_MOVE, WALKER),
        1
    );
    assert_eq!(
        count_for(&drain(&mut walker_rx), opcodes::STOP_MOVE, WALKER),
        1
    );
    advance_world(&mut world, 20);
    assert_eq!(x_of(&world, WALKER), rooted_at);
}

#[test]
fn a_root_also_drops_the_path_a_player_waits_for() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    let _walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 100, 0);
    world.objects.add_components(&WALKER, PathWait { seq: 7 });

    land_skill_on_target(&mut world, ROOT_ID, WALKER);
    handle_path_result(
        &mut world,
        PathEvent {
            seq: 7,
            client_id: WALKER_CLIENT,
            object_id: WALKER,
            to: (500, 0, 0),
            path: Some(vec![(300, 100, 0), (500, 0, 0)]),
        },
    );

    assert!(!is_walking(&world, WALKER));
}

/// An NPC that walks to a place does not think until it arrives. A root on the
/// way must not leave it idle for ever.
#[test]
fn a_rooted_npc_stops_and_acts_again_afterwards() {
    for debuff_id in [ROOT_ID, STUN_ID] {
        let (mut world, _db, _l) = debuff_world();
        let mut caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
        add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 300, 0, 0);
        ai::set_move_to_intention(&mut world, NPC_OID, 1500, 0, 0);
        advance_world(&mut world, 5);
        drain(&mut caster_rx);

        land_skill_on_target(&mut world, debuff_id, NPC_OID);

        let rooted_at = x_of(&world, NPC_OID);
        assert_eq!(
            count_for(&drain(&mut caster_rx), opcodes::STOP_MOVE, NPC_OID),
            1
        );
        advance_world(&mut world, 20);
        assert_eq!(x_of(&world, NPC_OID), rooted_at, "skill {debuff_id}");

        effects::handle_buff_expire(&mut world, NPC_OID, debuff_id);
        assert_eq!(intention_of(&world, NPC_OID), NpcIntention::Active);
    }
}

#[test]
fn a_rooted_npc_still_hits_a_player_in_reach_and_chases_after_the_root() {
    let (mut world, _db, _l) = debuff_world();
    let mut caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 50, 0, 0);
    land_skill_on_target(&mut world, ROOT_ID, NPC_OID);
    ai::force_attack_target(&mut world, NPC_OID, CASTER);
    drain(&mut caster_rx);
    advance_world(&mut world, 20);
    assert!(count_for(&drain(&mut caster_rx), opcodes::ATTACK, NPC_OID) > 0);

    world
        .objects
        .get_component_mut::<Position>(&CASTER)
        .unwrap()
        .x = -500;
    advance_world(&mut world, 30);
    assert_eq!(x_of(&world, NPC_OID), 50, "still rooted");

    effects::handle_buff_expire(&mut world, NPC_OID, ROOT_ID);
    assert!(
        is_walking(&world, NPC_OID),
        "it chases as soon as the root ends"
    );
}

// ---------------------------------------------------------------------------
// Speed (M2)
// ---------------------------------------------------------------------------

/// Units walked in each of the next `ticks` ticks.
fn steps(world: &mut World, oid: i32, ticks: usize) -> Vec<i32> {
    (0..ticks)
        .map(|_| {
            let before = x_of(world, oid);
            advance_world(world, 1);
            x_of(world, oid) - before
        })
        .collect()
}

#[test]
fn a_slow_changes_the_pace_of_a_walk_without_a_jump() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 300);
    let _walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 0, 0);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 0, 100, 0);
    click(&mut world, WALKER_CLIENT, WALKER, (3000, 0, 0));
    let npc_speeds = world.objects.get_component_mut::<Speeds>(&NPC_OID).unwrap();
    npc_speeds.running = true;
    ai::move_npc_to(&mut world, NPC_OID, 3000, 100, 0);

    for oid in [WALKER, NPC_OID] {
        advance_world(&mut world, 1);
        let fast_step = crate::game_loop::space::position::current_speed(&world, oid) / 10.0;
        for step in steps(&mut world, oid, 5) {
            assert!((step as f64 - fast_step).abs() <= 1.0, "{oid}: {step}");
        }
        let before = x_of(&world, oid);
        land_skill_on_target(&mut world, SLOW_ID, oid);
        assert_eq!(x_of(&world, oid), before, "the slow itself moves nobody");
        let slow_step = crate::game_loop::space::position::current_speed(&world, oid) / 10.0;
        assert!(slow_step < fast_step * 0.6);
        for step in steps(&mut world, oid, 5) {
            assert!((step as f64 - slow_step).abs() <= 1.0, "{oid}: {step}");
        }
        effects::handle_buff_expire(&mut world, oid, SLOW_ID);
        for step in steps(&mut world, oid, 5) {
            assert!((step as f64 - fast_step).abs() <= 1.0, "{oid}: {step}");
        }
    }
}

#[test]
fn walking_instead_of_running_slows_a_walk_on_a_route() {
    let (mut world, _db, _l) = debuff_world();
    let _walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 0, 0);
    world.objects.add_components(&WALKER, PathWait { seq: 7 });
    handle_path_result(
        &mut world,
        PathEvent {
            seq: 7,
            client_id: WALKER_CLIENT,
            object_id: WALKER,
            to: (4000, 0, 0),
            path: Some(vec![(60, 0, 0), (4000, 0, 0)]),
        },
    );
    advance_world(&mut world, 12);
    assert!(x_of(&world, WALKER) > 60, "on the second leg of the route");

    let speeds = world.objects.get_component_mut::<Speeds>(&WALKER).unwrap();
    speeds.walk_spd = 40.0;
    speeds.running = false;
    for step in steps(&mut world, WALKER, 10) {
        assert!((step - 4).abs() <= 1, "{step}");
    }
}

/// The clients move an NPC at the speed of its last `NpcInfo`.
#[test]
fn clients_are_told_the_new_speed_of_an_npc() {
    let (mut world, _db, _l) = debuff_world();
    let mut caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    drain(&mut caster_rx);

    land_skill_on_target(&mut world, SLOW_ID, NPC_OID);
    assert_eq!(
        count_for(&drain(&mut caster_rx), opcodes::NPC_INFO, NPC_OID),
        1
    );
    effects::handle_buff_expire(&mut world, NPC_OID, SLOW_ID);
    assert_eq!(
        count_for(&drain(&mut caster_rx), opcodes::NPC_INFO, NPC_OID),
        1
    );

    land_skill_on_target(&mut world, ROOT_ID, NPC_OID);
    assert_eq!(
        count_for(&drain(&mut caster_rx), opcodes::NPC_INFO, NPC_OID),
        0
    );
}

// ---------------------------------------------------------------------------
// Fear (M4)
// ---------------------------------------------------------------------------

#[test]
fn a_resisted_fear_moves_nobody() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    let _walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 100, 0);
    world.force_rolls([99, 99, 99]);
    land_skill_on_target(&mut world, RESISTED_FEAR_ID, WALKER);
    assert!(!is_walking(&world, WALKER));
}

#[test]
fn a_feared_player_cannot_walk_attack_target_or_cast() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    let mut walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 100, 0);
    spawn_gremlin_near(&mut world, 200);
    land_skill_on_target(&mut world, FEAR_ID, WALKER);
    let flight = world
        .objects
        .get_component::<Movement>(&WALKER)
        .unwrap()
        .0
        .clone();
    assert!(flight.dest_x > 400);
    drain(&mut walker_rx);

    click(&mut world, WALKER_CLIENT, WALKER, (-500, 0, 0));
    assert_eq!(drain_count(&mut walker_rx, opcodes::ACTION_FAIL), 1);
    handle_action(&mut world, WALKER_CLIENT, &action_body(NPC_OID, 0));
    assert_eq!(drain_count(&mut walker_rx, opcodes::ACTION_FAIL), 1);
    assert_eq!(game_loop::combat::target::current(&world, WALKER), None);
    combat::start_attack_intent(&mut world, WALKER_CLIENT, WALKER, NPC_OID);
    assert_eq!(drain_count(&mut walker_rx, opcodes::ACTION_FAIL), 1);
    use_magic(&mut world, WALKER_CLIENT, WALKER, 91, false, false);
    assert_eq!(drain_count(&mut walker_rx, opcodes::ACTION_FAIL), 1);
    assert!(!world.objects.has_component::<Casting>(&WALKER));
    assert!(!world.objects.has_component::<Intent>(&WALKER));
    assert_eq!(
        world.objects.get_component::<Movement>(&WALKER).unwrap().0,
        flight
    );

    effects::handle_buff_expire(&mut world, WALKER, FEAR_ID);
    click(&mut world, WALKER_CLIENT, WALKER, (-500, 0, 0));
    let walk = &world.objects.get_component::<Movement>(&WALKER).unwrap().0;
    assert_eq!(walk.dest_x, -500);
}

fn spawn_gremlin_near(world: &mut World, x: i32) {
    add_test_npc(world, NPC_OID, MOB_ID, "Monster", 5, x, 0, 0);
}

#[test]
fn a_fear_ends_the_cast_and_the_attack_of_its_victim() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    let _walker_rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 100, 0);
    use_magic(&mut world, WALKER_CLIENT, WALKER, 1068, false, false);
    use_magic(&mut world, WALKER_CLIENT, WALKER, 91, false, false);
    assert!(world.objects.has_component::<Casting>(&WALKER));
    land_skill_on_target(&mut world, FEAR_ID, WALKER);
    assert!(!world.objects.has_component::<Casting>(&WALKER));
    assert!(is_walking(&world, WALKER));

    effects::handle_buff_expire(&mut world, WALKER, FEAR_ID);
    spawn_gremlin_near(&mut world, 900);
    combat::start_attack_intent(&mut world, WALKER_CLIENT, WALKER, NPC_OID);
    assert!(world.objects.has_component::<Intent>(&WALKER));
    land_skill_on_target(&mut world, FEAR_ID, WALKER);
    assert!(!world.objects.has_component::<Intent>(&WALKER));
}

/// A raid boss does not run away, so it must not stop fighting either.
#[test]
fn a_fear_that_cannot_start_does_not_freeze_a_raid_boss() {
    let (mut world, _db, _l) = debuff_world();
    let _caster_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 90001, "RaidBoss", 40, 60, 0, 0);
    land_skill_on_target(&mut world, FEAR_ID, NPC_OID);
    assert!(!game_loop::abnormal::is_control_blocked(&world, NPC_OID));
}

// ---------------------------------------------------------------------------
// Coming into view (M6)
// ---------------------------------------------------------------------------

#[test]
fn a_walking_npc_is_shown_walking_to_a_player_who_enters() {
    let (mut world, _db, _l) = debuff_world();
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    ai::move_npc_to(&mut world, NPC_OID, 1500, 0, 0);
    let mut player_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 0, 0);
    drain(&mut player_rx);
    visibility::on_enter_world(&world, CASTER_CLIENT, CASTER);
    assert_shown_walking(&drain(&mut player_rx), NPC_OID);
}

#[test]
fn a_walking_npc_is_shown_walking_when_either_side_crosses_a_region_border() {
    let (mut world, _db, _l) = debuff_world();
    // Region cells are 2048 wide. The player stands in cell 2, the NPC in cell 0.
    let mut player_rx = ingame_caster(&mut world, CASTER_CLIENT, CASTER, 5000, 0);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, 2040, 0, 0);
    drain(&mut player_rx);
    ai::move_npc_to(&mut world, NPC_OID, 3000, 0, 0);
    advance_world(&mut world, 5);
    assert_shown_walking(&drain(&mut player_rx), NPC_OID);

    world
        .objects
        .get_component_mut::<Position>(&CASTER)
        .unwrap()
        .x = 9000;
    visibility::update_region(&mut world, CASTER);
    drain(&mut player_rx);
    world
        .objects
        .get_component_mut::<Position>(&CASTER)
        .unwrap()
        .x = 5000;
    visibility::update_region(&mut world, CASTER);
    assert_shown_walking(&drain(&mut player_rx), NPC_OID);
}

fn assert_shown_walking(packets: &[Vec<u8>], oid: i32) {
    let info = packets
        .iter()
        .position(|p| is_for(p, opcodes::NPC_INFO, oid));
    let walk = packets
        .iter()
        .position(|p| is_for(p, opcodes::CHAR_MOVE_TO_LOCATION, oid));
    assert!(info.is_some(), "introduced");
    assert!(walk > info, "and then shown walking: {info:?} {walk:?}");
}

// Walls between a walker and the target.

#[test]
fn an_attacker_stops_at_the_wall_in_front_of_its_target() {
    let (mut world, _db, _l) = debuff_world();
    let paths = install_fence(&mut world);
    let (x, y) = cell(&world, 5, 5);
    let (mob_x, mob_y) = cell(&world, 25, 5);
    let (last_free_x, _) = cell(&world, 9, 5);
    let mut rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, x, y);
    add_test_npc(&mut world, NPC_OID, MOB_ID, "Monster", 5, mob_x, mob_y, 0);
    drain(&mut rx);

    combat::start_attack_intent(&mut world, WALKER_CLIENT, WALKER, NPC_OID);
    let packets = drain(&mut rx);
    assert_eq!(count_for(&packets, opcodes::MOVE_TO_PAWN, WALKER), 0);
    assert_eq!(
        count_for(&packets, opcodes::CHAR_MOVE_TO_LOCATION, WALKER),
        1
    );
    advance_world(&mut world, 50);

    assert!(x_of(&world, WALKER) > x);
    assert!(x_of(&world, WALKER) <= last_free_x + 8);
    assert!(requests(&paths).is_empty(), "an attacker walks straight");
    assert!(
        world.objects.has_component::<Intent>(&WALKER),
        "the attack goes on"
    );
    let failures = drain_count(&mut rx, opcodes::ACTION_FAIL);
    assert!(
        failures <= 10,
        "a blocked attacker answers every 500 ms: {failures}"
    );
}

#[test]
fn a_walk_to_talk_or_cast_goes_round_the_wall() {
    let (mut world, _db, _l) = debuff_world();
    let paths = install_fence(&mut world);
    let (x, y) = cell(&world, 5, 5);
    let (npc_x, npc_y) = cell(&world, 25, 5);
    let (round_x, round_y) = cell(&world, 9, 30);
    let _rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, x, y);
    add_test_npc(&mut world, NPC_OID, 99100, "Folk", 5, npc_x, npc_y, 0);

    combat::start_interact_intent(&mut world, WALKER, NPC_OID);
    assert!(
        !is_walking(&world, WALKER),
        "nothing walks through the wall"
    );
    combat::player_combat_tick(&mut world);
    let asked = requests(&paths);
    assert_eq!(asked.len(), 1, "one request at a time");
    assert!(asked[0].playable);

    handle_path_result(
        &mut world,
        PathEvent {
            seq: asked[0].seq,
            client_id: asked[0].client_id,
            object_id: WALKER,
            to: asked[0].to,
            path: Some(vec![(round_x, round_y, 0), (npc_x, npc_y, 0)]),
        },
    );
    let walk = &world.objects.get_component::<Movement>(&WALKER).unwrap().0;
    assert_eq!((walk.dest_x, walk.dest_y), (round_x, round_y));
    advance_world(&mut world, 5);
    assert!(is_walking(&world, WALKER));
    assert!(matches!(
        world.objects.get_component::<Intent>(&WALKER),
        Some(Intent(PlayerIntent::Interact { .. }))
    ));
}

#[test]
fn a_click_on_an_npc_on_another_floor_does_nothing() {
    let (mut world, _db, _l) = debuff_world();
    let mut rx = ingame_caster(&mut world, WALKER_CLIENT, WALKER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 99100, "Folk", 5, 10, 0, 300);
    drain(&mut rx);

    combat::target::interact_with_npc(&mut world, WALKER_CLIENT, WALKER, NPC_OID);

    assert!(!is_walking(&world, WALKER));
    assert!(!world.objects.has_component::<Intent>(&WALKER));
    let answers: Vec<u8> = drain(&mut rx).iter().map(|packet| packet[0]).collect();
    assert_eq!(answers, [opcodes::ACTION_FAIL]);
}

// Flying and swimming NPCs.

/// Ground at height 0 around a creature that starts at height 200.
fn world_with_ground_below() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, link) = debuff_world();
    let _paths = install_fence(&mut world);
    (world, db, link)
}

#[test]
fn a_flying_npc_keeps_its_height() {
    for (flies, height) in [(true, 200), (false, 0)] {
        let (mut world, _db, _l) = world_with_ground_below();
        let mut template = crate::data::npc_data::default_template(99200);
        template.type_name = "Monster".into();
        template.base_run_spd = 100.0;
        template.flying = flies;
        world.data.npc_data.insert_for_test(template);
        let (x, y) = cell(&world, 2, 5);
        let (to_x, to_y) = cell(&world, 8, 5);

        let oid = game_loop::npc::spawn_npc_at(&mut world, 99200, x, y, 200, 0).unwrap();
        let z_of = |world: &World| world.objects.get_component::<Position>(&oid).unwrap().z;
        assert_eq!(z_of(&world), height, "flies: {flies}");
        ai::move_npc_to(&mut world, oid, to_x, to_y, height);
        advance_world(&mut world, 30);
        assert_eq!(x_of(&world, oid), to_x);
        assert_eq!(z_of(&world), height, "flies: {flies}");
    }
}

#[test]
fn a_swimming_npc_keeps_its_depth_and_swims_short_legs() {
    let (mut world, _db, _l) = world_with_ground_below();
    let (x, y) = cell(&world, 2, 5);
    insert_zone(
        &mut world,
        crate::data::zone_data::ZoneKind::Water,
        x - 100,
        x + 2000,
        y - 100,
        y + 2000,
    );
    let mut template = crate::data::npc_data::default_template(99201);
    template.type_name = "Monster".into();
    template.base_run_spd = 100.0;
    world.data.npc_data.insert_for_test(template);

    let oid = game_loop::npc::spawn_npc_at(&mut world, 99201, x, y, 200, 0).unwrap();
    let z_of = |world: &World| world.objects.get_component::<Position>(&oid).unwrap().z;
    assert_eq!(z_of(&world), 200);
    ai::move_npc_to(&mut world, oid, x + 1400, y, 300);
    let swim = &world.objects.get_component::<Movement>(&oid).unwrap().0;
    assert_eq!((swim.dest_x, swim.dest_z), (x + 700, 250));
}

#[test]
fn the_datapack_tells_which_npcs_fly() {
    let npcs = dist::npcs();
    assert!(npcs.get(32123).unwrap().flying);
    assert!(!npcs.get(20001).unwrap().flying);
}
