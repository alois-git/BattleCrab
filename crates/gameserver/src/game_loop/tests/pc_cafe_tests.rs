//! Earning PC Cafe points, either for time online or for experience.

use super::*;

use crate::game_loop::character::pc_cafe;
use crate::model::Player;
use crate::network::server_packets::sm_ids;

const PLAYER: i32 = 6001;
const CID: u32 = 1;

/// The setup of our config files. Each test changes what it needs.
fn enable(world: &mut World, retail_like: bool) {
    world.cfg.premium.pc_cafe_enabled = true;
    world.cfg.premium.pc_cafe_retail_like = retail_like;
    world.cfg.premium.pc_cafe_only_premium = false;
    world.cfg.premium.pc_cafe_enable_double_points = false;
    world.cfg.premium.pc_cafe_random_point = false;
    world.cfg.premium.pc_cafe_reward_low_exp_kills = false;
}

fn points(world: &World) -> i32 {
    pc_cafe::points_of(world, PLAYER)
}

/// The timer pays `AcquisitionPointsRetailLikePoints` after every `PcCafeRewardTime`.
#[test]
fn the_retail_timer_pays_on_every_period_and_keeps_going() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    // 5 s instead of 5 minutes, so that the test can see three rewards.
    world.cfg.premium.pc_cafe_reward_time = 5_000;

    pc_cafe::on_enter_world(&mut world, PLAYER);
    drain(&mut out);
    assert_eq!(points(&world), 0, "nothing before the first period elapses");

    advance_ticks(&mut world, 50);
    assert_eq!(points(&world), 10, "one period, one flat award");
    let msgs = drain(&mut out);
    assert!(
        has_system_message(&msgs, sm_ids::YOU_ACQUIRED_S1_PC_BANG_POINT),
        "the single-point message, not the double one"
    );
    assert!(
        has_opcode(&msgs, server_packets::opcodes::EX),
        "and an ExPCCafePointInfo to refresh the counter"
    );

    advance_ticks(&mut world, 100);
    assert_eq!(points(&world), 30, "the task re-arms itself");
}

/// Buying premium starts the timer again. The old one must stop, or the player would be
/// paid twice.
#[test]
fn re_arming_replaces_the_timer_rather_than_doubling_it() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    world.cfg.premium.pc_cafe_reward_time = 5_000;

    pc_cafe::run(&mut world, PLAYER);
    advance_ticks(&mut world, 10);
    pc_cafe::run(&mut world, PLAYER);
    drain(&mut out);

    // Far enough for both schedules to have fired had they both survived.
    advance_ticks(&mut world, 100);
    assert_eq!(
        points(&world),
        20,
        "two periods' worth from one timer, not four from two"
    );
}

/// Nothing is armed at all while the system is off, or while it is in
/// exp-proportional mode — `run`'s own two guards.
#[test]
fn the_timer_is_not_armed_when_disabled_or_not_retail_like() {
    for (enabled, retail) in [(false, true), (true, false)] {
        let (mut world, _db, _l) = cast_test_world();
        let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
        enable(&mut world, retail);
        world.cfg.premium.pc_cafe_enabled = enabled;
        world.cfg.premium.pc_cafe_reward_time = 5_000;

        pc_cafe::on_enter_world(&mut world, PLAYER);
        // The timer must not even start.
        assert!(
            !world
                .scheduler
                .pending_tasks_for_test()
                .iter()
                .any(|t| matches!(t, crate::scheduler::ScheduledTask::PcCafeReward { .. })),
            "enabled={enabled} retail_like={retail} arms no task"
        );
        advance_ticks(&mut world, 200);
        assert_eq!(
            points(&world),
            0,
            "enabled={enabled} retail_like={retail} pays nothing"
        );
    }
}

#[test]
fn logging_in_arms_the_timer() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = entering_player(&mut world, CID, PLAYER, 0, 0, 0);
    world.cfg.premium.pc_cafe_enabled = true;
    world.cfg.premium.pc_cafe_retail_like = true;

    handle_enter_world(&mut world, CID);
    assert!(
        world
            .scheduler
            .pending_tasks_for_test()
            .iter()
            .any(|t| matches!(
                t,
                crate::scheduler::ScheduledTask::PcCafeReward { player_object_id, .. }
                    if *player_object_id == PLAYER
            )),
        "enter-world armed the PA-point timer"
    );
}

/// With `PcCafeOnlyPremium` the timer runs for everyone, but only premium accounts are
/// paid.
#[test]
fn only_premium_gates_the_award() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    world.cfg.premium.pc_cafe_reward_time = 5_000;
    world.cfg.premium.pc_cafe_only_premium = true;
    world.cfg.premium.enabled = true;

    pc_cafe::on_enter_world(&mut world, PLAYER);
    advance_ticks(&mut world, 60);
    assert_eq!(points(&world), 0, "no premium, no points");

    // Grant premium to this character's account; the *same* timer now pays.
    let account = world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .account
        .clone();
    crate::game_loop::admin::premium::add_premium_time(
        &mut world,
        &account,
        30 * crate::game_loop::admin::premium::DAY_MILLIS,
    );
    advance_ticks(&mut world, 60);
    assert_eq!(points(&world), 10);
}

// ---------------------------------------------------------------------------
// The exp-proportional award
// ---------------------------------------------------------------------------

/// `points = experience · 0.0001 · rate`, rounded down.
#[test]
fn the_exp_award_is_a_ten_thousandth_of_the_exp() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, false);

    pc_cafe::give_point(&mut world, PLAYER, 100_000.0);
    assert_eq!(points(&world), 10);

    // `AcquisitionPointsRate` scales it.
    world.cfg.premium.pc_cafe_point_rate = 2.5;
    pc_cafe::give_point(&mut world, PLAYER, 100_000.0);
    assert_eq!(points(&world), 35);

    let msgs = drain(&mut out);
    assert!(has_system_message(
        &msgs,
        sm_ids::YOU_ACQUIRED_S1_PC_BANG_POINT
    ));
    assert!(!has_system_message(
        &msgs,
        sm_ids::DOUBLE_POINTS_YOU_ACQUIRED_S1_PC_BANG_POINT
    ));
}

/// Only one of the two ways to earn points is active at a time. With the retail-like mode
/// on, kills give no points.
#[test]
fn the_exp_award_is_dead_while_retail_like_is_on() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);

    pc_cafe::give_point(&mut world, PLAYER, 10_000_000.0);
    assert_eq!(points(&world), 0);
}

/// No points from a peace, PVP or siege zone, and none while jailed.
#[test]
fn the_exp_award_is_refused_in_the_guarded_states() {
    use crate::data::zone_data::ZoneKind;
    use crate::model::components::space::ZoneFlags;

    for kind in [ZoneKind::Peace, ZoneKind::Pvp, ZoneKind::Siege] {
        let (mut world, _db, _l) = cast_test_world();
        let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
        enable(&mut world, false);
        if let Some(f) = world.objects.get_component_mut::<ZoneFlags>(&PLAYER) {
            f.mask |= kind.bit();
        }
        pc_cafe::give_point(&mut world, PLAYER, 100_000.0);
        assert_eq!(points(&world), 0, "{kind:?} pays nothing");
    }

    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, false);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .jailed = true;
    pc_cafe::give_point(&mut world, PLAYER, 100_000.0);
    assert_eq!(points(&world), 0, "a jailed player earns nothing");
}

/// A kill too small to be worth a point still pays 1, `RewardLowExpKillsChance`
/// percent of the time — and only when there *was* exp.
#[test]
fn a_low_exp_kill_can_still_pay_one_point() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, false);
    world.cfg.premium.pc_cafe_reward_low_exp_kills = true;
    world.cfg.premium.pc_cafe_low_exp_kills_chance = 50;

    // A winning roll (49 < 50), then a losing one (50 is not < 50).
    world.force_rolls([49]);
    pc_cafe::give_point(&mut world, PLAYER, 500.0);
    assert_eq!(points(&world), 1);

    world.force_rolls([50]);
    pc_cafe::give_point(&mut world, PLAYER, 500.0);
    assert_eq!(points(&world), 1, "the losing roll pays nothing");

    // Zero exp is not a low-exp kill, it is no kill — no roll, no point.
    pc_cafe::give_point(&mut world, PLAYER, 0.0);
    assert_eq!(points(&world), 1);
}

// ---------------------------------------------------------------------------
// The shared tail
// ---------------------------------------------------------------------------

#[test]
fn double_points_doubles_the_award_and_the_message() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    world.cfg.premium.pc_cafe_enable_double_points = true;
    world.cfg.premium.pc_cafe_double_points_chance = 10;

    world.force_rolls([9]); // 9 < 10 → doubled
    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 20);
    let msgs = drain(&mut out);
    assert!(has_system_message(
        &msgs,
        sm_ids::DOUBLE_POINTS_YOU_ACQUIRED_S1_PC_BANG_POINT
    ));

    world.force_rolls([10]); // not < 10 → plain
    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 30);
    let msgs = drain(&mut out);
    assert!(has_system_message(
        &msgs,
        sm_ids::YOU_ACQUIRED_S1_PC_BANG_POINT
    ));
}

/// The balance stops at `MaxPcCafePoints`, and the message shows the points really added.
#[test]
fn the_award_is_clamped_to_the_ceiling() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    world.cfg.premium.pc_cafe_max_points = 105;
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .pccafe_points = 100;

    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 105, "10 offered, 5 taken");
    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 105, "already full");
}

/// A player who has the maximum gets a message instead of points.
#[test]
fn a_player_at_the_maximum_is_told_so() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, true);
    world.cfg.premium.pc_cafe_max_points = 5;

    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 5, "up to the maximum");
    pc_cafe::give_retail_point(&mut world, PLAYER);
    assert_eq!(points(&world), 5);
    // The Interlude client has no id for the "maximum" line: literal text.
    assert!(drain(&mut out).iter().filter_map(|p| sysmsg_text(p)).any(|t| t
        == "The maximum accumulation allowed of PC cafe points has been exceeded. You can no longer acquire PC cafe points."));
}

// ---------------------------------------------------------------------------
// Call sites
// ---------------------------------------------------------------------------

#[test]
fn a_kill_pays_pa_points() {
    const NPC_OID: i32 = 6100;

    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    enable(&mut world, false);
    drain(&mut out);

    let mut t = crate::data::npc_data::default_template(20001);
    t.type_name = "Monster".into();
    t.level = 10;
    t.base_hp_max = 100.0;
    t.exp = 1_000_000.0;
    t.sp = 100.0;
    world.data.npc_data.insert_for_test(t);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 10, 0, 0, 0);
    add_hate(&mut world, NPC_OID, PLAYER, 100.0, 100.0);
    world
        .objects
        .get_component_mut::<Vitals>(&NPC_OID)
        .unwrap()
        .cur_hp = 1.0;
    crate::game_loop::npc::npc_do_die(&mut world, NPC_OID, PLAYER);

    assert!(points(&world) > 0, "the kill pays PA points");
}

/// The settings come from `Custom/PremiumSystem.ini`. The file `Custom/PcCafe.ini` also
/// exists, but nothing reads it.
#[test]
fn the_pc_cafe_block_is_read_from_the_dist_ini() {
    let cfg = crate::config::premium::PremiumConfig::load_from(crate::data::DIST_GAME);
    assert!(!cfg.pc_cafe_enabled, "PcCafeEnabled = False");
    assert!(cfg.pc_cafe_retail_like, "PcCafeRetailLike = True");
    assert!(cfg.pc_cafe_only_premium, "PcCafeOnlyPremium = True");
    assert_eq!(cfg.pc_cafe_reward_time, 300_000);
    assert_eq!(cfg.pc_cafe_max_points, 200_000);
    assert_eq!(cfg.acquisition_pc_cafe_retail_like_points, 10);
    assert!((cfg.pc_cafe_point_rate - 1.0).abs() < 1e-9);
    assert!(!cfg.pc_cafe_random_point);
    assert!(
        cfg.pc_cafe_enable_double_points,
        "DoublingAcquisitionPoints"
    );
    assert_eq!(cfg.pc_cafe_double_points_chance, 1);
    assert!(cfg.pc_cafe_reward_low_exp_kills);
    assert_eq!(cfg.pc_cafe_low_exp_kills_chance, 50);
}

/// A doubling chance outside 0 to 100 becomes 1, but the low-experience chance is limited
/// to the nearest bound. A negative maximum becomes 0 and a negative rate becomes 1.
#[test]
fn the_out_of_range_rules_differ_between_the_two_chances() {
    let dir = std::env::temp_dir().join("l2r_pc_cafe_cfg_test");
    let ini = dir.join("config/Custom/PremiumSystem.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(
        &ini,
        "DoublingAcquisitionPointsChance = 500\n\
         RewardLowExpKillsChance = 500\n\
         MaxPcCafePoints = -7\n\
         AcquisitionPointsRate = -2.0\n",
    )
    .unwrap();

    let cfg = crate::config::premium::PremiumConfig::load_from(&format!("{}/", dir.display()));
    assert_eq!(cfg.pc_cafe_double_points_chance, 1, "reset, not clamped");
    assert_eq!(cfg.pc_cafe_low_exp_kills_chance, 100, "clamped, not reset");
    assert_eq!(cfg.pc_cafe_max_points, 0);
    assert!((cfg.pc_cafe_point_rate - 1.0).abs() < 1e-9);

    std::fs::remove_dir_all(&dir).ok();
}

/// The account may earn points from this moment on, so the timer must start: after buying
/// premium on the community board and after `//premium_add`.
#[test]
fn buying_premium_arms_the_timer_on_both_paths() {
    let armed = |world: &World, oid: i32| {
        world.scheduler.pending_tasks_for_test().iter().any(|t| {
            matches!(
                t,
                crate::scheduler::ScheduledTask::PcCafeReward { player_object_id, .. }
                    if *player_object_id == oid
            )
        })
    };

    // --- community board `_bbspremium` ---
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    world.cfg.premium.enabled = true;
    world.cfg.premium.pc_cafe_enabled = true;
    world.cfg.premium.pc_cafe_retail_like = true;
    world.cfg.community_board.enabled = true;
    world.cfg.community_board.premium_price_per_day = 0;
    drain(&mut out);
    assert!(!armed(&world, PLAYER), "nothing armed yet");

    crate::game_loop::community_board::handle_parse_command(&mut world, CID, "_bbspremium;7");
    assert!(armed(&world, PLAYER), "the board purchase armed the timer");

    // The GM grants premium to their own account. Only `admin_world` has the access levels
    // that the command needs.
    let (mut world, _tx, _db, _l) = admin_world();
    let _out = ingame_player_access(&mut world, CID, PLAYER, 100);
    world.cfg.premium.enabled = true;
    world.cfg.premium.pc_cafe_enabled = true;
    world.cfg.premium.pc_cafe_retail_like = true;
    let account = world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .account
        .clone();
    assert!(!armed(&world, PLAYER));

    crate::game_loop::admin::use_admin_command(
        &mut world,
        CID,
        &format!("admin_premium_add1 {account}"),
        false,
    );
    assert!(armed(&world, PLAYER), "the GM grant armed it too");
}

/// Each member's points come from their own share of the experience.
#[test]
fn a_party_kill_pays_each_member_from_their_own_share() {
    const OTHER: i32 = 6002;

    let (mut world, _db, _l) = cast_test_world();
    let _a = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let _b = ingame_caster(&mut world, 2, OTHER, 0, 0);
    enable(&mut world, false);

    let mut t = crate::data::npc_data::default_template(20002);
    t.type_name = "Monster".into();
    t.level = 10;
    world.data.npc_data.insert_for_test(t.clone());

    // Two same-level members split 200 000 exp, plus the party bonus ladder.
    crate::game_loop::party::distribute_xp_and_sp(
        &mut world,
        &[(PLAYER, 10), (OTHER, 10)],
        10,
        200_000.0,
        0.0,
    );

    let a = pc_cafe::points_of(&world, PLAYER);
    let b = pc_cafe::points_of(&world, OTHER);
    assert_eq!(a, b, "an even split pays both members alike");
    assert!(
        (10..20).contains(&a),
        "each member's share, not the party total: {a}"
    );
}
