//! Picking and keeping a target: walking into range, retargeting, the cast
//! queue, mid-swing and mid-cast interruptions, and line of sight.

use super::*;

/// A shift-click never moves the caster. The player gets message 748.
#[test]
fn shift_cast_out_of_range_cancelled_without_moving() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 700, 0); // castRange 600
    handle_action(&mut world, 1, &action_body(3002, 0));
    pvp_flag(&mut world, 3002);
    drain(&mut a_rx);
    drain(&mut b_rx);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body_shift(1177, true));
    assert_eq!(
        sm_id(&a_rx.try_recv().unwrap()),
        server_packets::sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED
    );
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(a_rx.try_recv().is_err());
    assert!(b_rx.try_recv().is_err());
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "dontMove must not start a walk-to-cast"
    );
    assert!(!world.objects.has_component::<Movement>(&3001));
}

/// The range is checked again when the skill is launched. If the target is too far away by
/// then, the caster gets message 748 but no cancel packet.
#[test]
fn effect_range_recheck_cancels_when_target_moves_away() {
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
        .get_component_mut::<Position>(&3002)
        .unwrap()
        .x = 5000; // > effectRange 1100

    world.tick += 40;
    apply_due_tasks(&mut world);
    assert_eq!(
        sm_id(&a_rx.try_recv().unwrap()),
        server_packets::sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED
    );
    assert!(
        a_rx.try_recv().is_err(),
        "no MagicSkillLaunched, no cancel packet"
    );
    assert!(b_rx.try_recv().is_err());
    assert!(!world.objects.has_component::<Casting>(&3001));
    assert_eq!(pvit(&world, 3002).cur_hp, 100.0);
}

/// A skill clicked during a cast is saved and then cast on the target that the player has
/// at that time.
#[test]
fn skill_queued_during_cast_replays_on_current_target() {
    use model::components::combat::QueuedAction;

    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let _b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    pvp_flag(&mut world, 3002);
    let _c_rx = ingame_caster(&mut world, 3, 3003, 150, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&3003)
        .unwrap()
        .cur_hp = 50.0;

    // A nukes B (hit 3500 + finish 500 ms = 40 ticks).
    handle_action(&mut world, 1, &action_body(3002, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(world.objects.has_component::<Casting>(&3001));
    drain(&mut a_rx);

    // Mid-cast: select C, then click Battle Heal → rejected but queued. C is
    // flagged, so the heal needs Ctrl.
    handle_action(&mut world, 1, &action_body(3003, 0));
    drain(&mut a_rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1015, true));
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(a_rx.try_recv().is_err(), "nothing else while the cast runs");
    assert!(
        matches!(
            world.objects.get_component::<QueuedAction>(&3001),
            Some(QueuedAction::Skill { skill_id: 1015, .. })
        ),
        "skill click parked in the queue slot"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Casting>(&3001)
            .unwrap()
            .0
            .skill_id,
        1177,
        "the running cast is untouched"
    );

    // The nuke finishes → the queued heal starts by itself, aimed at C.
    advance_ticks(&mut world, 45);
    let cast = world
        .objects
        .get_component::<Casting>(&3001)
        .expect("queued skill cast started");
    assert_eq!(cast.0.skill_id, 1015);
    assert_eq!(
        cast.0.target_object_id, 3003,
        "replay resolves the mid-cast re-target"
    );
    assert!(
        !world.objects.has_component::<QueuedAction>(&3001),
        "queue consumed"
    );

    // Heal phases (hit 500 + finish 500 ms): C's HP goes up.
    advance_ticks(&mut world, 12);
    assert!(
        pvit(&world, 3003).cur_hp > 50.0,
        "heal landed on the new target"
    );
}

/// The attack starts after the cast.
#[test]
fn force_attack_mid_cast_engages_new_target_after_cast() {
    let (mut world, ..) = cast_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    // Nuke victim + the mob we force-attack next (in melee reach at x=20).
    add_test_npc(&mut world, NPC_OID + 90, 45001, "Monster", 5, 60, 0, 0);
    add_test_npc(&mut world, NPC_OID + 91, 45002, "Monster", 5, 20, 0, 0);
    let cast_target = NPC_OID + 90;
    let next = NPC_OID + 91;

    // Start a nuke on the first monster.
    handle_action(&mut world, 1, &action_body(cast_target, 0));
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "nuke is casting"
    );
    drain(&mut a_rx);

    // A SINGLE Ctrl-click on the second monster mid-cast: switches target AND
    // parks the attack as the intention (it can't swing yet — still casting).
    on_packet(
        &mut world,
        1,
        [vec![cop::ATTACK_REQUEST], attack_request_body(next)].concat(),
    );
    assert_eq!(
        world.objects.get_component::<TargetRef>(&3001).unwrap().0,
        Some(next),
        "target switched to the ctrl-clicked mob"
    );
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::Attack { target_object_id })) if *target_object_id == next
        ),
        "the force-attack is remembered as the next intention"
    );
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "the running nuke is untouched"
    );

    // When the nuke finishes, the parked attack engages the new mob.
    let hp_before = nvit(&world, next).cur_hp;
    world.force_rolls(std::iter::repeat_n([0i32, 99, 10], 12).flatten());
    advance_world(&mut world, 55);
    assert!(
        nvit(&world, next).cur_hp < hp_before,
        "the new target took melee damage after the cast"
    );
}

/// The skill is cast after the swing, and then the attack goes on.
#[test]
fn skill_mid_swing_is_queued_until_swing_end() {
    use crate::game_loop;
    use model::components::combat::QueuedAction;

    let (mut world, ..) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 20;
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
    // Swing rolls: hit, no crit, ±0 random damage.
    world.force_rolls([0, 99, 10]);
    handle_attack_request(&mut world, 1, &attack_request_body(npc_oid));
    drain(&mut a_rx);
    let swing_end = world
        .objects
        .get_component::<model::components::combat::AttackState>(&3001)
        .unwrap()
        .attack_end_tick;
    assert!(swing_end > world.tick, "swing in flight");

    // Mid-swing skill click: rejected, queued, intent intact.
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(91, false));
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(
        !world.objects.has_component::<Casting>(&3001),
        "no cast mid-swing"
    );
    assert!(matches!(
        world.objects.get_component::<QueuedAction>(&3001),
        Some(QueuedAction::Skill { skill_id: 91, .. })
    ));
    assert!(
        world.objects.has_component::<Intent>(&3001),
        "skill click keeps the attack intent"
    );

    // Swing period over (`AttackFinish`): the queued cast starts.
    let remaining = swing_end - world.tick;
    advance_ticks(&mut world, remaining);
    let cast = world
        .objects
        .get_component::<Casting>(&3001)
        .expect("queued skill fired at swing end");
    assert_eq!(cast.0.skill_id, 91);
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "the cast ends the attack: this skill has no next action"
    );
}

/// The target-handler geodata check: a wall between caster and target
/// fails the cast with SM 181 (`CANNOT_SEE_TARGET`); with the target on
/// the caster's side the same cast starts normally.
#[test]
fn cast_blocked_by_wall_sends_cannot_see_target() {
    let (mut world, ..) = cast_test_world();
    install_wall_region(&mut world);
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 8, 8);
    let _b_rx = ingame_caster(&mut world, 2, 3002, 328, 8); // across the wall

    handle_action(&mut world, 1, &action_body(3002, 0));
    pvp_flag(&mut world, 3002);
    drain(&mut a_rx);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert_eq!(
        sm_id(&a_rx.try_recv().unwrap()),
        server_packets::sm_ids::CANNOT_SEE_TARGET
    );
    assert_eq!(
        a_rx.try_recv().unwrap()[0],
        server_packets::opcodes::ACTION_FAIL
    );
    assert!(!world.objects.has_component::<Casting>(&3001));

    // Same side of the wall: the cast starts.
    world
        .objects
        .get_component_mut::<Position>(&3002)
        .unwrap()
        .x = 72; // cell 4
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(world.objects.has_component::<Casting>(&3001));
}

#[test]
fn cast_out_of_range_walks_into_range_then_casts() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 9;
    // 700 away — castRange 600 + collision 9 + 10 leaves ~81 units to walk.
    spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 700);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "walks toward the cast target"
    );
    assert!(
        !packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "no cast before range"
    );
    assert!(world.objects.has_component::<Intent>(&3001));
    assert!(!world.objects.has_component::<Casting>(&3001));

    // ~81 units at run speed 115 ⇒ in range in ~8 ticks.
    advance_world(&mut world, 15);
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "cast starts on arrival"
    );
    assert!(
        !world.objects.has_component::<Intent>(&3001),
        "the walk-to-cast intent is consumed"
    );
    assert!(
        !world.objects.has_component::<Movement>(&3001),
        "chase leg stopped before casting"
    );
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE)
    );

    // Launch (35 ticks) + finish (5): the nuke lands on the walked-to monster.
    advance_world(&mut world, 45);
    assert!(
        nvit(&world, npc_oid).cur_hp < 5000.0,
        "nuke landed after the walk"
    );
}

#[test]
fn a_caster_walks_to_a_hidden_target_that_is_out_of_range() {
    let (mut world, ..) = cast_test_world();
    install_wall_region(&mut world);
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 8, 8);
    let _b_rx = ingame_caster(&mut world, 2, 3002, 1500, 8);
    handle_action(&mut world, 1, &action_body(3002, 0));
    pvp_flag(&mut world, 3002);
    drain(&mut a_rx);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, true));
    assert!(matches!(
        world.objects.get_component::<Intent>(&3001),
        Some(Intent(model::PlayerIntent::Cast { .. }))
    ));
}

/// Sweeper has a range of 20, so its user nearly always walks to the corpse first.
#[test]
fn a_skill_for_corpses_walks_to_a_dead_target() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 9;
    let living_target_skill = world.data.skill_data.get(1177, 1).unwrap().clone();
    world.data.skill_data.insert_for_test(Skill {
        target_type: TargetType::NpcBody,
        cast_range: 20,
        ..living_target_skill
    });
    spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 150);
    world
        .objects
        .get_component_mut::<Vitals>(&npc_oid)
        .unwrap()
        .dead = true;

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(!world.objects.has_component::<Casting>(&3001));
    advance_world(&mut world, 20);
    assert!(world.objects.has_component::<Casting>(&3001));
}

/// A skill clicked during a cast goes to the new target, and the caster walks there first
/// if it is too far away.
#[test]
fn queued_skill_on_far_retarget_walks_into_range_after_cast() {
    use crate::game_loop;
    use model::components::combat::QueuedAction;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let near = NPC_OID + 70;
    let far = NPC_OID + 71;
    spawn_targeted_monster(&mut world, &mut a_rx, near, 100);
    // The far monster: outside castRange 600, spawned untargeted.
    let (npc, extra) = model::npc::Npc::for_test(far, 40001, 900, 0, 0, 5000, 30);
    world.npc_regions.entry(extra.1.0).or_default().push(far);
    world.objects.spawn(far, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&far, cs);

    // Nuke the near monster (hit 3500 + finish 500 ms = 40 ticks).
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "first cast running"
    );

    // The reuse time is cleared to get a skill that is ready again before its cast ends.
    advance_world(&mut world, 15);
    if let Some(reuses) = world.objects.get_component_mut::<Reuses>(&3001) {
        reuses.0.clear();
    }
    handle_action(&mut world, 1, &action_body(far, 0));
    drain(&mut a_rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        matches!(
            world.objects.get_component::<QueuedAction>(&3001),
            Some(QueuedAction::Skill { skill_id: 1177, .. })
        ),
        "second click parked in the queue slot"
    );
    drain(&mut a_rx);

    // Cast end → replay → out of range → walk-to-cast toward the far monster.
    advance_world(&mut world, 30);
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::Cast { target_object_id, .. })) if *target_object_id == far
        ),
        "replayed click walks to the far monster (got intent {:?}, queued {:?}, casting {:?})",
        world.objects.get_component::<Intent>(&3001),
        world.objects.get_component::<QueuedAction>(&3001),
        world.objects.get_component::<Casting>(&3001)
    );
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "MoveToPawn broadcast for the walk"
    );

    // The first monster survives and would kill the caster, who has only 100 HP, during the
    // walk. It is therefore made to stop, and the caster is healed.
    world
        .objects
        .get_component_mut::<AggroList>(&near)
        .unwrap()
        .0
        .clear();
    world
        .objects
        .get_component_mut::<NpcAi>(&near)
        .unwrap()
        .intention = NpcIntention::Active;
    {
        let v = world.objects.get_component_mut::<Vitals>(&3001).unwrap();
        v.cur_hp = v.max_hp as f64;
    }

    // The walk of about 300 units takes 40 ticks. A few more are allowed, and the cast
    // itself takes another 40.
    advance_world(&mut world, 45);
    let cast = world
        .objects
        .get_component::<Casting>(&3001)
        .expect("cast started after the walk");
    assert_eq!(
        cast.0.target_object_id, far,
        "cast aimed at the far monster"
    );
}

#[test]
fn far_retarget_after_target_cancel_walks_into_range() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let near = NPC_OID + 72;
    let far = NPC_OID + 73;
    spawn_targeted_monster(&mut world, &mut a_rx, near, 100);
    let (npc, extra) = model::npc::Npc::for_test(far, 40001, 900, 0, 0, 5000, 30);
    world.npc_regions.entry(extra.1.0).or_default().push(far);
    world.objects.spawn(far, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&far, cs);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        world.objects.has_component::<Casting>(&3001),
        "first cast running"
    );

    // Client target switch: TargetCanceld (aborts the cast) + Action(far).
    advance_world(&mut world, 15);
    if let Some(reuses) = world.objects.get_component_mut::<Reuses>(&3001) {
        reuses.0.clear();
    }
    // The first Esc drops the target, and the second one stops the cast.
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(false));
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(false));
    assert!(
        !world.objects.has_component::<Casting>(&3001),
        "cast aborted by the switch"
    );
    handle_action(&mut world, 1, &action_body(far, 0));
    drain(&mut a_rx);

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1177, false));
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::Cast { target_object_id, .. })) if *target_object_id == far
        ),
        "second click walks to the far monster (got intent {:?})",
        world.objects.get_component::<Intent>(&3001)
    );
    let packets = drain(&mut a_rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "MoveToPawn broadcast for the walk"
    );

    advance_world(&mut world, 40);
    let cast = world
        .objects
        .get_component::<Casting>(&3001)
        .expect("cast started after the walk");
    assert_eq!(
        cast.0.target_object_id, far,
        "cast aimed at the far monster"
    );
}

/// Restore Life (1258) heals any selected target that is not an
/// enemy.
#[test]
fn restore_life_heals_a_friendly_player() {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();

    // The cast time depends on the casting speed. A fighter would need minutes for this
    // skill.
    let mut chr = dummy_char(5401, "Healer");
    chr.class_id = 10;
    chr.base_class_id = 10;
    chr.skills = vec![(1258, 1, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    let mut a_rx = ingame_bundle(&mut world, 1, vec![], bundle);
    // `chr.cur_mp` gets clamped to the class's computed max MP at spawn (59
    // for a level-1 Mystic) — below level-1 Restore Life's 80 MP cost, so
    // bump it directly rather than fighting the clamp through `CharData`.
    world
        .objects
        .get_component_mut::<Vitals>(&5401)
        .unwrap()
        .cur_mp = 200.0;

    let mut b_rx = ingame_player_access(&mut world, 2, 5402, 0);
    drain(&mut a_rx);
    drain(&mut b_rx);
    // Distinct position from the caster's default (1, 2, 3) — same-position
    // casters/targets aren't exercised elsewhere in this suite.
    world
        .objects
        .get_component_mut::<Position>(&5402)
        .unwrap()
        .x = 50;

    let max_hp = pvit(&world, 5402).max_hp as f64;
    let half = max_hp * 0.5;
    world
        .objects
        .get_component_mut::<Vitals>(&5402)
        .unwrap()
        .cur_hp = half;

    handle_action(&mut world, 1, &action_body(5402, 0));
    drain(&mut a_rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1258, false));
    advance_world(&mut world, 200); // hitTime 8000 ms at a Mystic's casting speed

    let expected = half + max_hp * 0.15; // level 1 power = 15%, no overheal clamp hit
    assert!(
        (pvit(&world, 5402).cur_hp - expected).abs() < 1e-6,
        "healed a friendly player 15% of max HP: {} (expected {})",
        pvit(&world, 5402).cur_hp,
        expected
    );
    let b_packets = drain(&mut b_rx);
    assert!(
        has_system_message(
            &b_packets,
            server_packets::sm_ids::S2_HP_HAS_BEEN_RESTORED_BY_S1
        ),
        "target sees the heal SystemMessage"
    );
}

/// Restore Life (1258) is refused on a hostile target.
#[test]
fn restore_life_refuses_a_hostile_target() {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();

    let mut a_rx = ingame_player_access(&mut world, 1, 5411, 0);
    drain(&mut a_rx);
    world
        .objects
        .get_component_mut::<SkillBook>(&5411)
        .unwrap()
        .0
        .insert(1258, 1);
    world
        .objects
        .get_component_mut::<Vitals>(&5411)
        .unwrap()
        .cur_mp = 200.0;

    let npc_oid = NPC_OID + 1;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 20001, 50, 0, 0, 1000, 30);
    world
        .npc_regions
        .entry(extra.1.0)
        .or_default()
        .push(npc_oid);
    world.objects.spawn(npc_oid, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(20001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_oid, cs);

    handle_action(&mut world, 1, &action_body(npc_oid, 0));
    drain(&mut a_rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1258, false));
    assert!(
        !world.objects.has_component::<Casting>(&5411),
        "refused: no cast against a hostile target"
    );
}
