use super::*;
use crate::game_loop;
use crate::game_loop::client::actions;
use crate::game_loop::combat::death;
/// The click is saved, and the move starts when the cast ends.
#[test]
fn move_click_during_cast_is_queued_and_replayed_when_cast_stops() {
    use crate::model::components::combat::QueuedAction;

    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    world
        .objects
        .get_component_mut::<Speeds>(&3001)
        .unwrap()
        .run_spd = 100.0;
    world
        .objects
        .get_component_mut::<Speeds>(&3001)
        .unwrap()
        .running = true;

    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(world.objects.has_component::<Casting>(&3001));
    drain(&mut a_rx);
    drain(&mut b_rx);

    // Click to move mid-cast: rejected, cast intact, click remembered.
    handle_move_backward_to_location(&mut world, 1, &move_body((500, 0, 0), (0, 0, 0), 1));
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(a_rx.try_recv().is_err(), "nothing else while the cast runs");
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "the cast is not aborted"
    );
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "no move yet"
    );
    assert!(matches!(
        world.objects.get_component::<QueuedAction>(&3001),
        Some(QueuedAction::Move { .. })
    ));

    // Launch (35 ticks) + finish (5 more, coolTime 0 frees the slot): the
    // queued click replays through the normal move pipeline.
    advance_ticks(&mut world, 45);
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert!(
        !world.objects.has_component::<QueuedAction>(&3001),
        "queue consumed"
    );
    let mv = world
        .objects
        .get_component::<Movement>(&3001)
        .expect("move started at cast end");
    assert_eq!((mv.0.dest_x, mv.0.dest_y), (500, 0));
    let a_packets = drain(&mut a_rx);
    assert!(
        a_packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION)
    );
    let b_packets = drain(&mut b_rx);
    assert!(
        b_packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION)
    );
}

/// The move starts at the end of the swing, although the click has already cancelled the
/// attack.
#[test]
fn move_click_mid_swing_defers_to_swing_end() {
    use crate::game_loop;
    use crate::model::components::combat::QueuedAction;

    let (mut world, ..) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 21;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 30, 0, 0, 100_000, 30);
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

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    world.force_rolls([0, 99, 10]);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    drain(&mut a_rx);
    let swing_end = world
        .objects
        .get_component::<model::components::combat::AttackState>(&3001)
        .unwrap()
        .attack_end_tick;

    handle_move_backward_to_location(&mut world, 1, &move_body((500, 0, 0), (0, 0, 0), 1));
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "no move mid-swing"
    );
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "move click ends the attack loop"
    );
    assert!(matches!(
        world.objects.get_component::<QueuedAction>(&3001),
        Some(QueuedAction::Move { .. })
    ));

    let remaining = swing_end - world.tick;
    advance_ticks(&mut world, remaining);
    let mv = world
        .objects
        .get_component::<Movement>(&3001)
        .expect("move started at swing end");
    assert_eq!((mv.0.dest_x, mv.0.dest_y), (500, 0));
}

/// The client starts to walk only when the server confirms with `MoveToLocation`.
#[test]
fn move_backward_to_location_interpolates_and_arrives() {
    let (mut world, ..) = test_world();
    let mut mover_rx = ingame_player(&mut world, 1, 4001, 0, 0, 0);
    let mut bystander_rx = ingame_player(&mut world, 2, 4002, 500, 500, 0);
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .run_spd = 100.0;
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .running = true;

    handle_move_backward_to_location(&mut world, 1, &move_body((1000, 0, 0), (0, 0, 0), 1));

    assert_eq!(
        mover_rx.try_recv().unwrap()[0],
        server_packets::opcodes::CHAR_MOVE_TO_LOCATION
    );
    assert!(
        mover_rx.try_recv().is_err(),
        "exactly one packet to the mover"
    );
    assert_eq!(
        bystander_rx.try_recv().unwrap()[0],
        server_packets::opcodes::CHAR_MOVE_TO_LOCATION
    );

    // 1000 units at 100 units per second.
    let walk_ticks = 100;

    // Half way: linear interpolation.
    world.tick += walk_ticks / 2;
    model::movement::tick(&mut world);
    let pos = world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!((pos.x, pos.y, pos.z), (500, 0, 0));
    assert!(world.objects.has_component::<Movement>(&4001));

    // Arrival: snapped exactly, move_data cleared, no StopMove needed.
    world.tick += walk_ticks / 2;
    model::movement::tick(&mut world);
    let pos = world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!((pos.x, pos.y, pos.z), (1000, 0, 0));
    assert!(!world.objects.has_component::<Movement>(&4001));
}

/// The client sends the same origin and target when it wants to stop.
#[test]
fn move_backward_to_location_same_origin_and_target_sends_stop_move() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 5001, 10, 20, 30);

    handle_move_backward_to_location(
        &mut world,
        1,
        &move_body((100, 100, 100), (100, 100, 100), 1),
    );

    assert_eq!(
        rx.try_recv().unwrap()[0],
        server_packets::opcodes::STOP_MOVE
    );
    assert_eq!(
        rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(!world.objects.has_component::<Movement>(&5001));
}

/// When a wall would shorten the move by more than 30 units, the path worker looks for a
/// way around it. Until it answers, `PathWait` marks the request and no packet is sent.
#[test]
fn move_blocked_by_wall_defers_to_path_worker() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut mover_rx = ingame_player(&mut world, 1, 4001, 8, 8, 0); // cell 0
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .run_spd = 100.0;

    // Click to cell 20 (x = 328), on the far side of the wall at cell 10:
    // the clamp to cell 9 (x = 152) shortens 320 → 144, well over 30.
    handle_move_backward_to_location(&mut world, 1, &move_body((328, 8, 0), (8, 8, 0), 1));

    assert!(
        !world.objects.has_component::<Movement>(&4001),
        "move deferred, not started"
    );
    assert!(
        world
            .objects
            .has_component::<model::components::space::PathWait>(&4001)
    );
    assert!(
        mover_rx.try_recv().is_err(),
        "no packet until the path reply lands"
    );
}

/// A clamp of ≤ 30 units starts the move directly with the clamped
/// destination (`GeoEngine.getValidLocation` in `Creature.moveToLocation`) —
/// no pathfinding round-trip.
#[test]
fn move_destination_is_clamped_by_geodata() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut mover_rx = ingame_player(&mut world, 1, 4001, 120, 8, 0); // cell 7
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .run_spd = 100.0;

    // Click one cell into the wall (cell 10, x = 168): clamped to cell 9
    // (x = 152), only 16 units short of the request.
    handle_move_backward_to_location(&mut world, 1, &move_body((168, 8, 0), (120, 8, 0), 1));

    let md = world
        .objects
        .get_component::<Movement>(&4001)
        .map(|m| m.0.clone())
        .expect("move must start");
    assert_eq!(
        (md.dest_x, md.dest_y),
        (152, 8),
        "clamped to cell 9, before the wall"
    );
    let pkt = mover_rx.try_recv().unwrap();
    assert_eq!(pkt[0], server_packets::opcodes::CHAR_MOVE_TO_LOCATION);
    let dest_x = i32::from_le_bytes(pkt[5..9].try_into().unwrap());
    assert_eq!(
        dest_x, 152,
        "MoveToLocation carries the clamped destination"
    );
}

/// The wall has a gap further south. Every part of the route sends its own
/// `MoveToLocation`.
#[test]
fn path_worker_round_trip_walks_around_wall() {
    use crate::geo::path::PathConfig;
    use crate::geo::{synthetic_region, wall_column_with_gap};
    use crate::model::components::space::PathWait;

    let (mut world, ..) = test_world();
    // Mid-region wall at cell x == 10 with a gap at y ∈ [1010, 1014) — far
    // from region edges so the search can't skirt through unloaded void.
    Arc::get_mut(&mut world.geo)
        .expect("geo Arc not shared yet")
        .set_region(20, 18, synthetic_region(wall_column_with_gap(1010..1014)));
    let (req_tx, req_rx) = std::sync::mpsc::channel();
    let (ev_tx, ev_rx) = std::sync::mpsc::channel();
    let worker = crate::geo::worker::spawn(
        world.geo.clone(),
        PathConfig::default(),
        req_rx,
        crate::geo::worker::PathEventTx(ev_tx),
    );
    world.path = req_tx;

    // Player at cell (0, 1000) = (8, 16008); click to cell (20, 1000).
    let mut mover_rx = ingame_player(&mut world, 1, 4001, 8, 16008, 0);
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .run_spd = 100.0;
    handle_move_backward_to_location(&mut world, 1, &move_body((328, 16008, 0), (8, 16008, 0), 1));
    assert!(world.objects.has_component::<PathWait>(&4001));

    // The reply normally lands via the unified event channel.
    let ev = match ev_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("worker reply")
    {
        crate::events::GameEvent::Path(ev) => ev,
        _ => unreachable!("the path worker only sends path events"),
    };
    handle_path_result(&mut world, ev);
    assert!(!world.objects.has_component::<PathWait>(&4001));

    let md = world
        .objects
        .get_component::<Movement>(&4001)
        .map(|m| m.0.clone())
        .expect("route move started");
    let path = md.geo_path.expect("move carries the geodata route");
    assert_eq!(path.index, 0);
    assert!(
        path.points.len() > 1,
        "walking around needs several segments"
    );
    assert_eq!((path.accurate_tx, path.accurate_ty), (328, 16008));
    assert_eq!(
        mover_rx.try_recv().unwrap()[0],
        server_packets::opcodes::CHAR_MOVE_TO_LOCATION
    );

    // Walk the whole route: each segment completion advances to the next
    // point and broadcasts another MoveToLocation; the last one arrives.
    let mut advances = 0;
    for _ in 0..10_000 {
        if !world.objects.has_component::<Movement>(&4001) {
            break;
        }
        world.tick += 1;
        visibility::movement_tick(&mut world);
        // Count segment-advance MoveToLocation broadcasts; ignore other
        // legitimate mid-walk packets (e.g. ExSetCompassZoneCode when the
        // route crosses into a different compass zone code).
        while let Ok(pkt) = mover_rx.try_recv() {
            if pkt[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION {
                advances += 1;
            }
        }
    }
    assert!(
        !world.objects.has_component::<Movement>(&4001),
        "route must complete"
    );
    assert!(advances >= 1, "route advances broadcast MoveToLocation");
    let pos = world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (328, 16008),
        "arrived at the exact requested destination"
    );

    drop(world);
    worker.join().unwrap();
}

#[test]
fn move_into_wall_from_adjacent_cell_is_cancelled() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut mover_rx = ingame_player(&mut world, 1, 4001, 152, 8, 0); // cell 9
    world
        .objects
        .get_component_mut::<Speeds>(&4001)
        .unwrap()
        .run_spd = 100.0;

    handle_move_backward_to_location(&mut world, 1, &move_body((168, 8, 0), (152, 8, 0), 1));

    assert!(
        !world.objects.has_component::<Movement>(&4001),
        "no movement into the wall"
    );
    assert_eq!(
        mover_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(mover_rx.try_recv().is_err());
}

/// The server compares the client's position with its own, and never takes it
/// over for a player on foot.
#[test]
fn validate_position_reconciles_client_and_server() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);
    {
        let speeds = world.objects.get_component_mut::<Speeds>(&4001).unwrap();
        speeds.run_spd = 600.0;
        speeds.running = true;
    }
    // The enter-world revalidate pushes the initial compass code; do it here
    // so the reconciliation branches below are packet-exact.
    zones::revalidate_zone(&mut world, 4001, true);
    drain(&mut rx);

    // Stairs: a gap under 500 units is ignored, and the server keeps the height
    // of its own ground.
    handle_validate_position(&mut world, 1, &validate_position_body(1000, 1000, 300, 0));
    assert_eq!(world.objects.get_component::<Position>(&4001).unwrap().z, 0);
    assert!(rx.try_recv().is_err(), "no correction on stairs");

    handle_validate_position(&mut world, 1, &validate_position_body(1520, 1000, 0, 0));
    assert_eq!(
        world.objects.get_component::<Position>(&4001).unwrap().x,
        1000,
        "server position kept on drift"
    );
    let pkt = rx.try_recv().unwrap();
    assert_eq!(pkt[0], server_packets::opcodes::VALIDATE_LOCATION);
    assert!(rx.try_recv().is_err());

    // 2000 units in one report: the player is teleported back.
    handle_validate_position(&mut world, 1, &validate_position_body(3000, 1000, 0, 0));
    let pos = world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!((pos.x, pos.y), (1000, 1000));
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::TELEPORT_TO_LOCATION)
    );
    let c = world.objects.get_component::<ClientPos>(&4001).unwrap();
    assert_eq!((c.x, c.y, c.z), (3000, 1000, 0));
}

/// The client keeps reporting its old position until the new area has loaded. Correcting it
/// then would undo the teleport and leave the client on the loading screen.
#[test]
fn validate_position_ignored_while_teleporting() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);
    death::teleport_player(&mut world, 4001, 48765, 248461, -6160);
    // The teleport packet must reach the player, or the client never shows
    // the loading screen (it answers with `Appearing` once loaded).
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::TELEPORT_TO_LOCATION),
        "TeleportToLocation sent to the teleporting player"
    );

    // The stale in-flight report from the old spot must not move the server.
    handle_validate_position(&mut world, 1, &validate_position_body(1000, 1000, 0, 0));
    let pos = *world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!(
        (pos.x, pos.y, pos.z),
        (48765, 248461, -6155),
        "teleport destination kept (z lifted by 5)"
    );
    assert!(
        rx.try_recv().is_err(),
        "no correction packet while teleporting"
    );

    // Appearing completes the teleport; afterwards reports count again.
    death::handle_appearing(&mut world, 1);
    assert!(
        !world
            .objects
            .get_component::<Player>(&4001)
            .unwrap()
            .teleporting
    );
    handle_validate_position(
        &mut world,
        1,
        &validate_position_body(48765, 248461, -6160, 0),
    );
    let c = world.objects.get_component::<ClientPos>(&4001).unwrap();
    assert_eq!(
        (c.x, c.y, c.z),
        (48765, 248461, -6160),
        "client pos tracked again"
    );
}

/// `TeleportWatchdogTimeout` is 0 by default. A client that never sends `Appearing` then
/// stays in the teleporting state.
#[test]
fn teleport_watchdog_off_by_default() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let _rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);
    assert_eq!(world.cfg.character.teleport_watchdog_timeout_ticks, 0);

    death::teleport_player(&mut world, 4001, 48765, 248461, -6160);
    assert!(
        world.teleport_watchdog_due.is_empty(),
        "nothing armed while the feature is disabled"
    );

    world.tick += 10_000; // ~16 minutes
    death::teleport_watchdog_tick(&mut world);
    assert!(
        world
            .objects
            .get_component::<Player>(&4001)
            .unwrap()
            .teleporting,
        "still waiting on the client — the server never steps in"
    );
}

/// With a timeout set, the server finishes the teleport itself when `Appearing` does not
/// arrive in time.
#[test]
fn teleport_watchdog_forces_completion_when_appearing_never_arrives() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    world.cfg.character.teleport_watchdog_timeout_ticks = 600; // 60 s
    let mut rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);

    death::teleport_player(&mut world, 4001, 48765, 248461, -6160);
    assert_eq!(
        world.teleport_watchdog_due.get(&4001),
        Some(&(world.tick + 600)),
        "armed for tick + timeout"
    );
    let _ = drain(&mut rx);

    // One tick short of the deadline: still the client's turn.
    world.tick += 599;
    death::teleport_watchdog_tick(&mut world);
    assert!(
        world
            .objects
            .get_component::<Player>(&4001)
            .unwrap()
            .teleporting,
        "watchdog must not fire early"
    );

    world.tick += 1;
    death::teleport_watchdog_tick(&mut world);
    assert!(
        !world
            .objects
            .get_component::<Player>(&4001)
            .unwrap()
            .teleporting,
        "watchdog completed the teleport"
    );
    assert!(
        world.teleport_watchdog_due.is_empty(),
        "the fired entry is retired, not left to fire again"
    );
    // The client gets the same packets as after `Appearing`.
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::USER_INFO),
        "the player is told about themselves at the destination"
    );
}

/// Otherwise the old timeout would end the next teleport too early.
#[test]
fn appearing_cancels_the_watchdog_so_the_next_teleport_arms_fresh() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    world.cfg.character.teleport_watchdog_timeout_ticks = 600;
    let _rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);

    death::teleport_player(&mut world, 4001, 48765, 248461, -6160);
    death::handle_appearing(&mut world, 1);
    assert!(
        world.teleport_watchdog_due.is_empty(),
        "completed teleport leaves no armed watchdog"
    );

    // A second teleport 30 s later gets its own full window, not the remains
    // of the first one's.
    world.tick += 300;
    death::teleport_player(&mut world, 4001, 1000, 1000, 0);
    assert_eq!(
        world.teleport_watchdog_due.get(&4001),
        Some(&(world.tick + 600))
    );
}

#[test]
fn move_click_cancels_walk_to_cast() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 10;
    spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 700);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(world.objects.has_component::<Intent>(&3001));

    handle_move_backward_to_location(&mut world, 1, &move_body((0, 300, 0), (0, 0, 0), 1));
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "move click drops the walk-to-cast"
    );
    advance_world(&mut world, 60);
    assert!(!world.objects.has_component::<Casting>(&3001));
    let packets = drain(&mut a_rx);
    assert!(
        !packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "the cast never fires"
    );
}

/// The client also sends `RequestTargetCanceld` when it changes target. The cast still goes
/// to the first target.
#[test]
fn retarget_mid_walk_keeps_cast_intent() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_a = NPC_OID + 60;
    spawn_targeted_monster(&mut world, &mut a_rx, npc_a, 700);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Intent>(&3001),
        "walk-to-cast started"
    );

    // Walk a couple of ticks, then switch to monster B — the client emits
    // a target cancel followed by the new select click.
    advance_world(&mut world, 2);
    let npc_b = NPC_OID + 61;
    let (npc, extra) = model::npc::Npc::for_test(npc_b, 40001, 300, 300, 0, 5000, 30);
    world.npc_regions.entry(extra.1.0).or_default().push(npc_b);
    world.objects.spawn(npc_b, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_b, cs);
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(true));
    handle_action(&mut world, 1, &action_body(npc_b, 0));
    drain(&mut a_rx);

    assert!(
        world.objects.has_component::<Intent>(&3001),
        "re-target must not drop the cast intent"
    );
    assert_eq!(
        world.objects.get_component::<TargetRef>(&3001).unwrap().0,
        Some(npc_b),
        "target switched to B"
    );
    advance_world(&mut world, 60);
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "cast fires at the snapshotted target after the walk"
    );
    assert!(
        nvit(&world, npc_a).cur_hp < 5000.0,
        "nuke landed on monster A"
    );
    assert_eq!(nvit(&world, npc_b).cur_hp, 5000.0, "monster B untouched");
}

/// Same as `retarget_mid_walk_keeps_cast_intent`, but the new target is far
/// away (out of the skill's cast range) — the reported live repro: the switch
/// must still not drop the walk-to-cast, and the nuke still lands on A.
#[test]
fn retarget_mid_walk_to_far_target_keeps_cast_intent() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_a = NPC_OID + 62;
    spawn_targeted_monster(&mut world, &mut a_rx, npc_a, 700);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Intent>(&3001),
        "walk-to-cast started"
    );

    // Walk a couple of ticks, then switch to monster B, far off to the side
    // (well beyond castRange 600 from the walking player).
    advance_world(&mut world, 2);
    let npc_b = NPC_OID + 63;
    let (npc, extra) = model::npc::Npc::for_test(npc_b, 40001, 700, 1500, 0, 5000, 30);
    world.npc_regions.entry(extra.1.0).or_default().push(npc_b);
    world.objects.spawn(npc_b, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_b, cs);
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(true));
    handle_action(&mut world, 1, &action_body(npc_b, 0));
    drain(&mut a_rx);

    assert!(
        world.objects.has_component::<Intent>(&3001),
        "re-target must not drop the cast intent"
    );
    assert_eq!(
        world.objects.get_component::<TargetRef>(&3001).unwrap().0,
        Some(npc_b),
        "target switched to B"
    );
    advance_world(&mut world, 60);
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "cast fires at the snapshotted target after the walk"
    );
    assert!(
        nvit(&world, npc_a).cur_hp < 5000.0,
        "nuke landed on monster A"
    );
    assert_eq!(nvit(&world, npc_b).cur_hp, 5000.0, "monster B untouched");
}

/// From (0, 0) to a monster at (500, 500), the point at exactly the casting range of 619
/// rounds to (62, 62). That is 619.4 units from the monster, just too far. The walk
/// therefore ends a little closer.
#[test]
fn walk_to_cast_boundary_rounding_still_casts() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 64;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 500, 500, 0, 5000, 30);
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
    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut a_rx);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Intent>(&3001),
        "walk-to-cast started"
    );

    // ~93 units to walk at run speed — in range well within 20 ticks.
    advance_world(&mut world, 20);
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "cast starts on arrival despite boundary rounding"
    );
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "the walk-to-cast intent is consumed"
    );
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "the cast fires"
    );
}

/// The walk-to-cast target dying mid-walk drops the intention on the next
/// think (`checkTargetLost`).
#[test]
fn walk_to_cast_target_death_drops_intent() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 11;
    spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 700);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(world.objects.has_component::<Intent>(&3001));

    world
        .objects
        .get_component_mut::<Vitals>(&npc_oid)
        .unwrap()
        .dead = true;
    advance_world(&mut world, 1);
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "dead target ends the walk-to-cast"
    );
    assert!(!world.objects.has_component::<Casting>(&3001));
}

/// A monster with random walk disabled stays put when idle: the roll is never
/// even reached, so it never starts a wander.
#[test]
fn idle_monster_without_random_walk_stays_put() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    // 40001 already has random_walk = false in the base test template.
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 9;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 0, 0, 0, 5000, 30);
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
    drain(&mut a_rx);

    // Even if a 0 were queued, the random_walk gate short-circuits before it.
    world.force_rolls([0, 0, 0]);
    ai::npc_ai_tick(&mut world);

    assert!(
        !world.objects.has_component::<Movement>(&npc_oid),
        "a non-wandering mob never moves while idle"
    );
    let packets = drain(&mut a_rx);
    assert!(
        !packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION),
        "no wander broadcast"
    );
}

/// `CannotMoveAnymore` (0x47): the client walked into something. The server takes over the
/// position it reports, and drops a waiting cast.
#[test]
fn a_client_stuck_report_stops_the_walk_where_it_says() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    for oid in [3001, 3002] {
        let sp = world.objects.get_component_mut::<Speeds>(&oid).unwrap();
        sp.run_spd = 100.0;
        sp.running = true;
    }

    handle_move_backward_to_location(&mut world, 1, &move_body((5000, 0, 0), (0, 0, 0), 1));
    assert!(world.objects.has_component::<Movement>(&3001), "walking");
    world.objects.add_components(
        &3001,
        Intent(model::PlayerIntent::Cast {
            skill_id: 1177,
            ctrl: false,
            shift: false,
            target_object_id: 3002,
        }),
    );
    drain(&mut a_rx);
    drain(&mut b_rx);

    for _ in 0..25 {
        world.tick += 1;
        visibility::movement_tick(&mut world);
    }
    drain(&mut a_rx);
    drain(&mut b_rx);
    // The client is a little ahead of the server, and hit geometry.
    let mut w = PacketWriter::new();
    for v in [300, 0, 0, 16384] {
        w.write_i32(v);
    }
    let mut body = vec![cp::opcodes::CANNOT_MOVE_ANYMORE];
    body.extend_from_slice(&w.into_bytes());
    on_packet(&mut world, 1, body);

    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "the walk is dropped, not resumed toward 5000"
    );
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "the queued cast intention goes with it"
    );
    let pos = world.objects.get_component::<Position>(&3001).unwrap();
    assert_eq!(
        (pos.x, pos.y, pos.z, pos.heading),
        (300, 0, 0, 16384),
        "the player lands where the client reported"
    );

    // Both the mover and the onlooker see the stop.
    for (who, rx) in [("mover", &mut a_rx), ("onlooker", &mut b_rx)] {
        let stop = drain(rx)
            .into_iter()
            .find(|p| p[0] == server_packets::opcodes::STOP_MOVE)
            .unwrap_or_else(|| panic!("{who} is told to stop"));
        assert_eq!(
            i32::from_le_bytes([stop[1], stop[2], stop[3], stop[4]]),
            3001
        );
        assert_eq!(
            i32::from_le_bytes([stop[5], stop[6], stop[7], stop[8]]),
            300,
            "…at the reported spot"
        );
    }

    // The walk really is over: ticking does not creep toward the old target.
    advance_ticks(&mut world, 5);
    let pos = world.objects.get_component::<Position>(&3001).unwrap();
    assert_eq!(pos.x, 300, "no drift after the stop");
}

fn sit_action_body(action_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(action_id);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_u8(0);
    w.into_bytes()
}

/// Sitting down sets the flag at once but blocks actions for 2.5 s. Standing up clears the
/// flag only when its animation ends.
#[test]
fn sitting_down_and_standing_up_each_take_an_animation() {
    let (mut world, ..) = cast_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    drain(&mut rx);
    let seated = |w: &World| crate::game_loop::character::sit_stand::is_sitting(w, 3001);
    let blocked = |w: &World| abnormal::is_blocked_from_actions(w, 3001);

    actions::handle_request_action_use(&mut world, 1, &sit_action_body(0));
    assert!(seated(&world), "seated the instant the toggle is used");
    assert!(blocked(&world), "…and blocked while the animation plays");
    let wt = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::CHANGE_WAIT_TYPE)
        .expect("ChangeWaitType broadcast");
    assert_eq!(
        i32::from_le_bytes([wt[5], wt[6], wt[7], wt[8]]),
        0,
        "WT_SITTING"
    );

    advance_ticks(&mut world, 26); // past 2.5 s
    assert!(seated(&world), "still seated after the animation");
    assert!(!blocked(&world), "but free to act again");

    // Stand: the flag survives until the stand animation finishes.
    actions::handle_request_action_use(&mut world, 1, &sit_action_body(0));
    assert!(
        seated(&world),
        "standing up is not instant — the flag holds through the animation"
    );
    advance_ticks(&mut world, 26);
    assert!(!seated(&world), "on their feet");
}

#[test]
fn sitting_selects_the_seated_regen_multiplier() {
    use crate::model::stats::MoveType;
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    assert_eq!(
        crate::game_loop::stats::regen::move_type_of(&world, 3001),
        MoveType::Standing
    );
    crate::game_loop::character::sit_stand::sit_down(&mut world, 3001);
    assert_eq!(
        crate::game_loop::stats::regen::move_type_of(&world, 3001),
        MoveType::Sitting,
        "the seated branch wins"
    );
    assert!(
        crate::game_loop::stats::regen::movement_regen_multiplier(MoveType::Sitting)
            > crate::game_loop::stats::regen::movement_regen_multiplier(MoveType::Standing),
        "and it regenerates faster than standing"
    );
}

/// A hit makes a sitting player stand up and closes their private store.
#[test]
fn taking_a_hit_stands_a_seated_player_up() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let _rx2 = ingame_caster(&mut world, 2, 3002, 60, 0);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&3001) {
        v.cur_hp = 500.0;
    }
    crate::game_loop::character::sit_stand::sit_down(&mut world, 3001);
    advance_ticks(&mut world, 26);
    assert!(crate::game_loop::character::sit_stand::is_sitting(
        &world, 3001
    ));

    combat::player_receive_damage(&mut world, 3001, 3002, 50.0);
    // The stand-up is scheduled, as any other is.
    advance_ticks(&mut world, 26);
    assert!(
        !crate::game_loop::character::sit_stand::is_sitting(&world, 3001),
        "a hit puts them back on their feet"
    );
}

#[test]
fn a_shopkeeper_cannot_stand_while_the_store_is_open() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    crate::game_loop::character::sit_stand::sit_down(&mut world, 3001);
    advance_ticks(&mut world, 26);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .store_type = 1;

    crate::game_loop::character::sit_stand::stand_up(&mut world, 3001);
    advance_ticks(&mut world, 26);
    assert!(
        crate::game_loop::character::sit_stand::is_sitting(&world, 3001),
        "the store keeps them seated"
    );

    // Close the store and they can get up.
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .store_type = 0;
    crate::game_loop::character::sit_stand::stand_up(&mut world, 3001);
    advance_ticks(&mut world, 26);
    assert!(!crate::game_loop::character::sit_stand::is_sitting(
        &world, 3001
    ));
}

/// `SitBlock` lasts only for the 2.5 s of the animation. After that, the sitting state
/// itself must refuse casts (message 31), attacks (without a message) and moves.
#[test]
fn a_seated_player_cannot_cast_attack_or_move_once_the_animation_lapses() {
    use crate::game_loop;
    use crate::model::components::combat::Intent;
    use crate::model::components::space::Movement;

    let (mut world, ..) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    let npc_oid = NPC_OID + 22;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 30, 0, 0, 100_000, 30);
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

    crate::game_loop::character::sit_stand::sit_down(&mut world, 3001);
    advance_ticks(&mut world, 26); // past the 2.5 s sit animation
    assert!(crate::game_loop::character::sit_stand::is_sitting(
        &world, 3001
    ));
    assert!(
        !abnormal::is_blocked_from_actions(&world, 3001),
        "the animation block has lapsed — only the seated state is left to say no"
    );
    drain(&mut rx);
    drain(&mut b_rx);

    // Cast: SM 31, and nothing starts.
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(
        has_system_message(
            &drain(&mut rx),
            server_packets::sm_ids::YOU_CANNOT_MOVE_WHILE_SITTING
        ),
        "told to get up first"
    );
    assert!(
        !world.objects.has_component::<Casting>(&3001),
        "no cast from the chair"
    );

    // An attack is refused without a message.
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "no attack intent from the chair"
    );

    // Move: ActionFailed, no movement, no drift.
    drain(&mut rx);
    handle_move_backward_to_location(&mut world, 1, &move_body((500, 0, 0), (0, 0, 0), 1));
    assert_eq!(
        drain(&mut rx).first().map(|p| p[0]),
        Some(server_packets::opcodes::ACTION_FAIL),
        "the click is answered with ActionFailed and nothing else"
    );
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "no move started"
    );
    advance_world(&mut world, 5);
    assert_eq!(
        world.objects.get_component::<Position>(&3001).unwrap().x,
        0,
        "and no drift"
    );

    // Positive control: on their feet again, the very same clicks work.
    crate::game_loop::character::sit_stand::stand_up(&mut world, 3001);
    advance_ticks(&mut world, 26);
    assert!(!crate::game_loop::character::sit_stand::is_sitting(
        &world, 3001
    ));
    drain(&mut rx);
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "standing, the cast goes through"
    );
}

/// Sitting down ends the current swing. The combat stance goes on until its own 15 s are
/// over, and then `AutoAttackStop` is sent. Without that packet the client keeps the weapon
/// drawn.
#[test]
fn sitting_down_keeps_the_combat_stance_ticking_toward_its_own_expiry() {
    let (mut world, ..) = combat_test_world();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 23;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 30, 0, 0, 100_000, 30);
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

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    world.force_rolls([0, 99, 10]);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    assert!(
        combat::has_attack_stance(&world, 3001),
        "swinging draws the sword"
    );

    // Sit mid-fight: the swing is cut, the stance is not.
    world.objects.remove_component::<Casting>(&3001);
    if let Some(st) = world
        .objects
        .get_component_mut::<model::components::combat::AttackState>(&3001)
    {
        st.attack_end_tick = 0; // let the sit request past `isAttackingNow()`
    }
    crate::game_loop::character::sit_stand::sit_down(&mut world, 3001);
    assert!(crate::game_loop::character::sit_stand::is_sitting(
        &world, 3001
    ));
    assert!(
        combat::has_attack_stance(&world, 3001),
        "sitting does not sheathe the sword"
    );
    drain(&mut rx);

    // The monster is removed, because each of its hits would start the 15 s again and make
    // the player stand up.
    let region = region_cell_of(&world, npc_oid).unwrap();
    game_loop::npc::despawn_npc(&mut world, npc_oid, region);
    advance_ticks(&mut world, combat::COMBAT_STANCE_TICKS + 1);
    combat::stance_tick(&mut world);
    assert!(
        !combat::has_attack_stance(&world, 3001),
        "the stance expires on schedule instead of hanging forever"
    );
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::AUTO_ATTACK_STOP),
        "and the client is told to sheathe it"
    );
}

/// `//instant_move` teleports a GM to the next click. The click after that walks again.
#[test]
fn demonic_tele_mode_teleports_the_click_and_disarms() {
    use crate::enums::AdminTeleportType;
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut rx = ingame_player(&mut world, 1, 4101, 1000, 1000, 0);
    world
        .objects
        .get_component_mut::<Player>(&4101)
        .unwrap()
        .tele_mode = AdminTeleportType::Demonic;
    drain(&mut rx);

    handle_move_backward_to_location(
        &mut world,
        1,
        &move_body((1500, 1000, 0), (1000, 1000, 0), 1),
    );

    let pos = *world.objects.get_component::<Position>(&4101).unwrap();
    assert_eq!((pos.x, pos.y), (1500, 1000), "warped to the click");
    assert!(
        !world.objects.has_component::<Movement>(&4101),
        "a teleport, not a walk"
    );
    let out = drain(&mut rx);
    assert!(
        out.iter()
            .any(|p| p[0] == server_packets::opcodes::TELEPORT_TO_LOCATION),
        "TeleportToLocation went out"
    );
    assert!(
        out.iter()
            .any(|p| p[0] == server_packets::opcodes::ACTION_FAIL),
        "Java answers the consumed click with ActionFailed"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&4101)
            .unwrap()
            .tele_mode,
        AdminTeleportType::Normal,
        "one-shot latch"
    );

    // Disarmed: the next click is an ordinary walk.
    world
        .objects
        .get_component_mut::<Player>(&4101)
        .unwrap()
        .teleporting = false;
    handle_move_backward_to_location(
        &mut world,
        1,
        &move_body((1700, 1000, 0), (1500, 1000, 0), 1),
    );
    assert!(
        world.objects.has_component::<Movement>(&4101),
        "back to walking"
    );
}
