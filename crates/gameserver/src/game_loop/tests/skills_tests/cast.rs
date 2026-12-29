//! The cast pipeline itself — charging a shot, aborting, the MP shortfall,
//! a precast broken by damage, and how far a cast broadcasts.

use super::*;

/// The reuse time that started with the cast continues.
#[test]
fn esc_aborts_cast_and_stale_tasks_noop() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    drain(&mut a_rx);
    drain(&mut b_rx);
    let mp_after_start = pvit(&world, 3001).cur_mp;

    // The first Esc only drops the target, and the second one stops the cast.
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(false));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "the first Esc clears the target, the cast runs on"
    );
    drain(&mut a_rx);
    drain(&mut b_rx);
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(false));
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::MAGIC_SKILL_CANCELD
    );
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert_eq!(
        b_rx.try_recv().unwrap()[0],
        server_packets::opcodes::MAGIC_SKILL_CANCELD
    );

    // The scheduled launch is stale: nothing fires, nothing lands.
    world.tick += 40;
    apply_due_tasks(&mut world);
    assert!(a_rx.try_recv().is_err());
    assert!(b_rx.try_recv().is_err());
    assert_eq!(
        pvit(&world, 3001).cur_mp,
        mp_after_start,
        "no finish consume after abort"
    );
    assert_eq!(pvit(&world, 3002).cur_hp, 100.0);

    // Reuse (registered at cast start) still blocks, then expires.
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert_eq!(
        sm_id(&a_rx.try_recv().unwrap()),
        server_packets::sm_ids::S1_IS_NOT_AVAILABLE_AT_THIS_TIME_BEING_PREPARED_FOR_REUSE
    );
    drain(&mut a_rx);
    world.tick += 60;
    apply_due_tasks(&mut world);
    // The first Esc dropped the target: select it again.
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "castable again after reuse expiry"
    );
}

/// The caster gets message 24 but no `MagicSkillCanceled`.
#[test]
fn finish_phase_mp_shortfall_aborts_quietly() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    drain(&mut a_rx);
    drain(&mut b_rx);

    world
        .objects
        .get_component_mut::<Vitals>(&3001)
        .unwrap()
        .cur_mp = 0.0;

    advance_ticks(&mut world, 45);
    // Launch fires normally (range fine), then the finish fails on MP.
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::MAGIC_SKILL_LAUNCHED
    );
    assert_eq!(
        sm_id(&a_rx.try_recv().unwrap()),
        server_packets::sm_ids::NOT_ENOUGH_MP
    );
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(a_rx.try_recv().is_err());
    assert_eq!(
        b_rx.try_recv().unwrap()[0],
        server_packets::opcodes::MAGIC_SKILL_LAUNCHED
    );
    assert!(b_rx.try_recv().is_err(), "no cancel packet on a quiet stop");
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert_eq!(pvit(&world, 3002).cur_hp, 100.0, "no damage landed");
}

/// Incoming magic damage can break a victim's pre-launch cast
/// (official C4 rule): `MagicSkillCanceled` broadcast + SM 27 to the victim, and their stale launch task no-ops.
#[test]
fn incoming_magic_damage_can_break_precast() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);

    // B starts a slow self-cast (hit = 9500 ms = 95 ticks).
    handle_request_magic_skill_use(&mut world, 2, &magic_skill_use_body(91, false));
    assert!(world.objects.has_component::<Casting>(&3002));

    // A nukes B; the nuke lands at 40 ticks, well before B's launch.
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    drain(&mut a_rx);
    drain(&mut b_rx);

    // The rolls: no magic critical, no resist, a random spread in the middle (×1.0), and an
    // interruption.
    world.force_rolls([999, 0, 10, 0]);

    advance_ticks(&mut world, 45);

    assert!(
        !world.objects.has_component::<Casting>(&3002),
        "victim's cast broken"
    );
    let b_packets = drain(&mut b_rx);
    assert!(
        b_packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_CANCELD)
    );
    assert!(
        b_packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::YOUR_CASTING_HAS_BEEN_INTERRUPTED)
    );
    let a_packets = drain(&mut a_rx);
    assert!(
        a_packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_CANCELD)
    );

    // B's stale launch task fires and no-ops: no buff ever lands.
    advance_ticks(&mut world, 60);
    assert_eq!(pbuffs(&world, 3002), 0);
}

/// The player stays where the cast began and does not walk on afterwards.
#[test]
fn cast_discards_inflight_move() {
    use model::components::combat::QueuedAction;

    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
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

    handle_move_backward_to_location(&mut world, 1, &move_body((600, 0, 0), (0, 0, 0), 1));
    assert!(world.objects.has_component::<Movement>(&3001));
    drain(&mut a_rx);

    // Slow Aura (good, self): the move stops and its destination is dropped.
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(91, false));
    assert!(world.objects.has_component::<Casting>(&3001));
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "cast stops the move"
    );
    assert!(
        !world.objects.has_component::<QueuedAction>(&3001),
        "good skill forgets the move (startCasting sets IDLE)"
    );

    // hit 9500 ms (95 ticks) + finish 5 ticks later: still standing.
    advance_ticks(&mut world, 101);
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "move must not resume after the cast"
    );

    // An offensive cast forgets the interrupted move the same way.
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    drain(&mut a_rx);
    drain(&mut b_rx);
    handle_move_backward_to_location(&mut world, 1, &move_body((600, 0, 0), (0, 0, 0), 1));
    assert!(world.objects.has_component::<Movement>(&3001));
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(world.objects.has_component::<Casting>(&3001));
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "cast stops the move"
    );
    assert!(
        !world.objects.has_component::<QueuedAction>(&3001),
        "bad skill forgets the move"
    );
    advance_ticks(&mut world, 45);
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "nothing resumes after a nuke"
    );
}

/// A broadcast reaches the players in the same region and the eight regions around it.
#[test]
fn broadcast_is_scoped_to_surrounding_regions() {
    let (mut world, ..) = test_world();
    let _mover_rx = ingame_player(&mut world, 1, 6101, 0, 0, 0);
    let mut near_rx = ingame_player(&mut world, 2, 6102, 500, 500, 0);
    let mut far_rx = ingame_player(&mut world, 3, 6103, 10_000, 10_000, 0);
    world
        .objects
        .get_component_mut::<Speeds>(&6101)
        .unwrap()
        .run_spd = 100.0;

    handle_move_backward_to_location(&mut world, 1, &move_body((1000, 0, 0), (0, 0, 0), 1));

    assert_eq!(
        near_rx.try_recv().unwrap()[0],
        server_packets::opcodes::CHAR_MOVE_TO_LOCATION
    );
    assert!(
        far_rx.try_recv().is_err(),
        "far player must not see the move"
    );
}

/// With a spiritshot, a magic skill needs only 60 % of its casting time.
#[test]
fn a_charged_spiritshot_shortens_the_cast() {
    use crate::model::components::stats::CombatStats;
    use crate::model::formulas;

    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let skill = world
        .data
        .skill_data
        .get(1177, 1)
        .expect("Wind Strike loads");
    assert_eq!(skill.magic_type, 1, "the fixture skill must be magic");
    let combat = *world
        .objects
        .get_component::<CombatStats>(&3001)
        .expect("combat");

    let total = |charged: bool| {
        let (hit, cancel, _) = formulas::timing::calc_cast_times(&combat, skill, charged);
        hit + cancel
    };
    let plain = total(false);
    let charged = total(true);
    assert_eq!(charged, (f64::from(plain) / 1.4).round() as i32);
}
