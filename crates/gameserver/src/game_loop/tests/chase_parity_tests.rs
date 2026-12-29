//! How a character walks up to its target to attack, cast, talk or pick something up.
//!
//! In the test world the player has an attack range of 20 and a collision radius of 9, and
//! monster 40001 has a radius of 10. Melee reach is therefore 20 + 9 + 10 = 39. Skill 1177
//! has a cast range of 600, so it reaches 619.

use super::*;
use crate::game_loop;
use crate::model::components::combat::{Immobilized, Intent};
use crate::model::components::space::{Following, Movement};

/// The gremlin from `combat_test_world`, spawned at (x, 0) with combat stats.
fn spawn_gremlin(world: &mut World, npc_oid: i32, x: i32) {
    spawn_gremlin_at(world, npc_oid, x, 0);
}

/// [`spawn_gremlin`] with a height difference, for the `moveToLocation` z
/// compensation.
fn spawn_gremlin_at(world: &mut World, npc_oid: i32, x: i32, z: i32) {
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, x, 0, z, 5000, 30);
    world
        .npc_regions
        .entry(extra.1.0)
        .or_default()
        .push(npc_oid);
    world.objects.spawn(npc_oid, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_oid, cs);
}

fn x_of(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
        .unwrap()
        .x
}

fn swung(rx: &mut UnboundedReceiver<bytes::Bytes>) -> bool {
    drain(rx)
        .iter()
        .any(|p| p[0] == server_packets::opcodes::ATTACK)
}

/// A gremlin at `x`, targeted and attacked by a fresh player at the origin.
fn attack_gremlin_at(x: i32) -> (World, UnboundedReceiver<bytes::Bytes>, i32) {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 21;
    spawn_gremlin(&mut world, npc_oid, x);
    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    (world, rx, npc_oid)
}

/// Runs the world until the first swing and returns the distance it was made at.
fn distance_at_first_swing(
    world: &mut World,
    rx: &mut UnboundedReceiver<bytes::Bytes>,
    npc_oid: i32,
) -> i32 {
    for _ in 0..200 {
        if swung(rx) {
            return x_of(world, npc_oid) - x_of(world, 3001);
        }
        advance_world(world, 1);
    }
    panic!("no swing within 200 ticks");
}

/// A normal attack gets no extra range while walking. The walk ends 15 units from the
/// target's centre, well inside the reach of 39.
#[test]
fn a_standing_target_is_walked_up_to_before_the_first_swing() {
    // 45, 100 and 138 sit inside `reach + 100`; 150 and 200 start outside it.
    for start in [45, 100, 138, 150, 200] {
        let (mut world, mut rx, npc_oid) = attack_gremlin_at(start);
        assert!(!swung(&mut rx), "{start}: no swing from outside reach");
        let distance = distance_at_first_swing(&mut world, &mut rx, npc_oid);
        assert!(distance <= 39, "{start}: swung {distance} away");
    }
}

/// The follow itself hands out nothing while the walk is running: the think
/// right after `startFollow` neither swings nor drops the follow.
#[test]
fn a_walking_follower_does_not_read_the_slack() {
    let (mut world, mut rx, npc_oid) = attack_gremlin_at(100);
    assert_eq!(
        world.objects.get_component::<Following>(&3001).copied(),
        Some(Following {
            target_object_id: npc_oid,
            offset: 20,
        }),
        "startFollow registered at the plain attack range (target is standing still)"
    );
    drain(&mut rx);
    combat::player_combat_tick(&mut world);
    assert!(!swung(&mut rx));
    assert!(world.objects.get_component::<Following>(&3001).is_some());
}

/// The official C4 server gives an attacker no extra reach at the end of a walk:
/// he walks on until the target is in the range of his weapon.
#[test]
fn an_ended_walk_gives_an_attack_no_extra_reach() {
    let (mut world, mut rx, npc_oid) = attack_gremlin_at(100);
    drain(&mut rx);
    crate::game_loop::space::position::stop_movement(&mut world, 3001);
    combat::player_combat_tick(&mut world);
    assert!(!swung(&mut rx));
    assert!(world.objects.get_component::<Movement>(&3001).is_some());
    assert!(distance_at_first_swing(&mut world, &mut rx, npc_oid) <= 39);
}

/// A walker strikes as soon as the target steps into his exact range.
#[test]
fn a_walker_strikes_a_target_that_steps_into_reach() {
    let (mut world, mut rx, npc_oid) = attack_gremlin_at(1000);
    drain(&mut rx);
    advance_world(&mut world, 12);
    let mut step_to = |distance: i32| {
        let x = x_of(&world, 3001) + distance;
        world
            .objects
            .get_component_mut::<crate::model::components::space::Position>(&npc_oid)
            .unwrap()
            .x = x;
        advance_world(&mut world, 1);
        swung(&mut rx)
    };
    assert!(!step_to(110));
    assert!(step_to(45), "he walks about 11 in one tick, so 34 are left");
}

/// A runner is still caught, because the chase aims 100 units deeper.
#[test]
fn a_fleeing_target_is_caught_in_the_exact_reach() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 21;
    spawn_gremlin(&mut world, npc_oid, 300);
    // 60 units a second, slower than the player, for 20 seconds.
    let speeds = world
        .objects
        .get_component_mut::<crate::model::components::stats::Speeds>(&npc_oid)
        .unwrap();
    speeds.run_spd = 60.0;
    speeds.walk_spd = 60.0;
    world.objects.add_components(
        &npc_oid,
        Movement(model::movement::MoveData::new(
            (300, 0, 0),
            (1500, 0, 0),
            1200.0,
            world.tick,
        )),
    );
    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    let distance = distance_at_first_swing(&mut world, &mut rx, npc_oid);
    assert!(distance <= 39, "swung {distance} away");
}

/// Clicking attack again during the walk must not allow a swing from further away.
#[test]
fn repeating_the_attack_does_not_grant_the_slack() {
    let (mut world, mut rx, npc_oid) = attack_gremlin_at(100);
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    assert!(!swung(&mut rx));
    assert!(world.objects.get_component::<Following>(&3001).is_some());
}

/// The walk aims 100 units closer to a target that moves, so the chaser catches up with it.
/// The bow range of 500 keeps the result above the minimum of 5.
#[test]
fn a_moving_pawn_is_chased_100_units_deeper() {
    fn chase_destination(target_moving: bool) -> i32 {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = NPC_OID + 23;
        spawn_gremlin(&mut world, npc_oid, 1000);
        // A bow has an attack range of 500.
        world
            .objects
            .get_component_mut::<CombatStats>(&3001)
            .unwrap()
            .atk_range = 500;
        if target_moving {
            world.objects.add_components(
                &npc_oid,
                Movement(model::movement::MoveData::new(
                    (1000, 0, 0),
                    (3000, 0, 0),
                    2000.0,
                    world.tick,
                )),
            );
        }

        handle_action(&mut world, 1, &action_body(npc_oid, 0));
        drain(&mut rx);
        handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
        drain(&mut rx);

        let Movement(m) = world
            .objects
            .get_component::<Movement>(&3001)
            .expect("chase started");
        m.dest_x
    }

    let standing = chase_destination(false);
    let running = chase_destination(true);
    assert_eq!(
        running - standing,
        100,
        "a moving pawn is chased to `offset - 100`, so the walk actually catches it \
         (standing {standing}, running {running})"
    );
}

#[test]
fn a_rooted_attacker_gives_up_instead_of_walking() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 24;
    spawn_gremlin(&mut world, npc_oid, 400);
    // `Immobilized` only stops movement, so the attack order itself is accepted.
    world.objects.add_components(&3001, Immobilized);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));

    assert!(
        !drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "a rooted player does not walk"
    );
    assert!(
        world.objects.get_component::<Movement>(&3001).is_none(),
        "and no server-side path is laid down either"
    );
    assert!(
        world.objects.get_component::<Intent>(&3001).is_none(),
        "AI_INTENTION_ATTACK becomes AI_INTENTION_IDLE"
    );
    assert!(
        world.objects.get_component::<Following>(&3001).is_none(),
        "no follow survives the abandoned intention"
    );
}

/// A rooted caster waits for the root to end, while a rooted attacker gives up.
#[test]
fn a_rooted_caster_keeps_waiting_where_an_attacker_gives_up() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 25;
    // 1500 units out: past skill 1177's cast reach of 600 + 9 + 10 = 619.
    spawn_gremlin(&mut world, npc_oid, 1500);
    world.objects.add_components(&3001, Immobilized);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    drain(&mut rx);
    combat::player_combat_tick(&mut world);
    drain(&mut rx);

    assert!(
        world.objects.get_component::<Movement>(&3001).is_none(),
        "a rooted caster does not walk into range"
    );
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(crate::model::PlayerIntent::Cast { .. }))
        ),
        "but the CAST intention survives"
    );
}

/// A ground item is not a `Creature`, so `maybeMoveToPawn` never calls
/// `startFollow` for it — which means the pick-up walk gets none of the
/// moving-target slack, and stops at the strict 36 + picker-radius gate.
#[test]
fn a_pickup_walk_never_follows_and_so_never_gets_the_slack() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let item_oid = crate::game_loop::items::ground_items::spawn_ground_item(
        &mut world,
        57,
        5,
        0,
        100,
        0,
        0,
        0,
        crate::game_loop::items::ground_items::DropSource::Player,
    );

    combat::start_pickup_intent(&mut world, 3001, item_oid);
    drain(&mut rx);
    assert!(
        world.objects.get_component::<Following>(&3001).is_none(),
        "`moveToPawn` branch, not `startFollow` — an item is no Creature"
    );

    // 100 units out is inside reach + 100 (45 + 100) but well past reach
    // itself, so a second think must still be walking rather than lifting.
    combat::player_combat_tick(&mut world);
    drain(&mut rx);
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::PickUp { .. }))
        ),
        "no slack for a non-creature pawn: still walking, item not yet lifted"
    );
}

/// The collision radii only count when the range is checked. The walk and the `MoveToPawn`
/// packet use the plain range, and the walk ends 5 units closer than that.
#[test]
fn the_walk_destination_and_packet_carry_the_raw_offset() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 26;
    spawn_gremlin(&mut world, npc_oid, 1000);
    world
        .objects
        .get_component_mut::<CombatStats>(&3001)
        .unwrap()
        .atk_range = 500;

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));

    let Movement(m) = world
        .objects
        .get_component::<Movement>(&3001)
        .expect("chase started");
    assert_eq!(
        m.dest_x, 505,
        "walk ends 495 = offset - 5 from the pawn's centre, not 514 = offset + radii - 5"
    );

    let pkt = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN)
        .expect("MoveToPawn broadcast");
    assert_eq!(
        i32::from_le_bytes(pkt[9..13].try_into().unwrap()),
        500,
        "`new MoveToPawn(actor, pawn, offset)` sends the raw offset, not offset + radii"
    );
}

/// The height difference is subtracted from the distance to keep, down to a minimum of 5,
/// because the walk is computed in two dimensions.
#[test]
fn a_height_difference_shortens_the_walk_offset() {
    fn destination(target_z: i32) -> i32 {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = NPC_OID + 27;
        spawn_gremlin_at(&mut world, npc_oid, 1000, target_z);
        world
            .objects
            .get_component_mut::<CombatStats>(&3001)
            .unwrap()
            .atk_range = 500;

        handle_action(&mut world, 1, &action_body(npc_oid, 0));
        drain(&mut rx);
        handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
        let Movement(m) = world
            .objects
            .get_component::<Movement>(&3001)
            .expect("chase started");
        m.dest_x
    }

    assert_eq!(destination(0), 505, "level ground: offset 500");
    assert_eq!(
        destination(300),
        805,
        "300 units up: offset 500 - 300 = 200, so the walk ends 195 out"
    );
}

/// A new path to the same target is computed at most once a second (10 ticks).
#[test]
fn a_chase_re_paths_once_a_second_not_twice() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 28;
    // Far enough that the walk cannot finish inside the window under test.
    spawn_gremlin(&mut world, npc_oid, 1000);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    assert_eq!(
        drain(&mut rx)
            .iter()
            .filter(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN)
            .count(),
        1,
        "the first chase paths immediately (nothing is moving yet)"
    );

    // Ticks 1..=9 of the 1 s window: the think runs every tick and the target
    // stays out of reach, but the throttle holds every one of them.
    advance_world(&mut world, 9);
    assert_eq!(
        drain(&mut rx)
            .iter()
            .filter(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN)
            .count(),
        0,
        "no re-path inside the 1 s window — a 500 ms cadence would have sent one here"
    );

    advance_world(&mut world, 1);
    assert_eq!(
        drain(&mut rx)
            .iter()
            .filter(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN)
            .count(),
        1,
        "and exactly one the tick the window expires"
    );
}

#[test]
fn a_follow_gives_up_past_3000_units() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 29;
    spawn_gremlin(&mut world, npc_oid, 4000);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));

    assert!(
        !drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "no cross-map walk"
    );
    assert!(
        world.objects.get_component::<Movement>(&3001).is_none(),
        "and no server-side path"
    );
    assert!(
        world.objects.get_component::<Intent>(&3001).is_none(),
        "AI_INTENTION_IDLE"
    );
    assert!(
        world.objects.get_component::<Following>(&3001).is_none(),
        "the follow is unregistered with it"
    );
}

/// Inside 3000 the same click chases normally — the bail is a distance gate,
/// not a blanket refusal.
#[test]
fn a_follow_inside_3000_units_still_chases() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 30;
    spawn_gremlin(&mut world, npc_oid, 2500);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));

    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "2500 units is a walk, not a write-off"
    );
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::Attack { .. }))
        ),
        "and the intention survives"
    );
}

/// A shift-cast is refused beyond the plain cast range of 600, while a normal cast also
/// adds both collision radii (619). At 610 units only the normal cast works.
#[test]
fn a_shift_cast_refuses_without_collision_radii() {
    fn cast(shift: bool) -> (bool, bool, Vec<Vec<u8>>) {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = NPC_OID + 31;
        // 610: outside the bare castRange 600, inside 600 + 9 + 10 = 619.
        spawn_gremlin(&mut world, npc_oid, 610);
        handle_action(&mut world, 1, &action_body(npc_oid, 0));
        drain(&mut rx);

        let body = if shift {
            magic_skill_use_body_shift(1177, false)
        } else {
            magic_skill_use_body(1177, false)
        };
        handle_request_magic_skill_use(&mut world, 1, &body);
        let casting = world.objects.has_component::<Casting>(&3001);
        let walking = world.objects.has_component::<Movement>(&3001);
        (casting, walking, drain(&mut rx))
    }

    let (casting, _, packets) = cast(true);
    assert!(!casting, "shift-cast refused: 610 > castRange 600");
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED),
        "with SM 748"
    );

    let (casting, walking, _) = cast(false);
    assert!(
        casting,
        "a plain click at the same 610 units casts — the walk gate adds the radii"
    );
    assert!(!walking, "and does not need to move first");
}
