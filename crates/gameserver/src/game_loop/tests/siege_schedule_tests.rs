//! The automatic weekly siege schedule (G24 slice 1).

use super::*;

use crate::data::siege_data::{SiegeScheduleEntry, load_siege_schedule};
use crate::game_loop::siege::next_siege_millis;
use crate::model::siege::{Siege, SiegeClanType};
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;

const DIST: &str = crate::data::DIST_GAME;
const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;

fn weekday_of(millis: i64) -> u32 {
    (millis.div_euclid(DAY_MS) + 3).rem_euclid(7) as u32
}

/// `next_siege_millis` lands strictly in the future, on the target weekday, at
/// `hour`:00 UTC, within a week.
#[test]
fn next_siege_is_the_next_matching_weekday_and_hour() {
    // A fixed reference: 1970-01-01 00:00 UTC was a Thursday (weekday 3).
    let thursday_midnight = 0i64;
    assert_eq!(weekday_of(thursday_midnight), 3, "epoch is Thursday");

    for now in [
        0i64,
        5 * DAY_MS + 3 * HOUR_MS,
        123_456_789_000,
        1_700_000_000_000,
    ] {
        for weekday in 0..7u32 {
            for hour in [0u32, 16, 20, 23] {
                let at = next_siege_millis(now, weekday, hour);
                assert!(at > now, "strictly future: now={now} -> {at}");
                assert_eq!(weekday_of(at), weekday, "on the target weekday");
                assert_eq!(at.rem_euclid(DAY_MS), hour as i64 * HOUR_MS, "at hour:00");
                assert!(at - now <= 7 * DAY_MS, "within a week");
            }
        }
    }
}

/// A slot earlier *today* rolls to next week, not today.
#[test]
fn a_passed_slot_today_rolls_a_week_forward() {
    // Epoch is Thursday(3) 00:00. Asking for Thursday@0 must skip to next week.
    let at = next_siege_millis(0, 3, 0);
    assert_eq!(at, 7 * DAY_MS, "next Thursday, not today");
    // Thursday@16 the same day is still ahead → today.
    let at = next_siege_millis(0, 3, 16);
    assert_eq!(at, 16 * HOUR_MS, "later today");
}

/// The dist schedule loads: all nine castles, Sunday, enabled, hours 16/20.
#[test]
fn the_dist_schedule_loads_all_nine_castles() {
    let sched = load_siege_schedule(DIST);
    assert_eq!(sched.len(), 9, "nine castles");
    for id in 1..=9 {
        let e = sched.get(&id).unwrap_or_else(|| panic!("castle {id}"));
        assert_eq!(e.weekday, 6, "Sunday");
        assert!(e.enabled);
        assert!(e.hour == 16 || e.hour == 20, "hour {}", e.hour);
    }
    // Gludio 16:00, Dion 20:00 (transcribed from the file).
    assert_eq!(sched.get(&1).unwrap().hour, 16);
    assert_eq!(sched.get(&2).unwrap().hour, 20);
}

fn schedule_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    world.castles = vec![castle_row(1, "Gludio"), castle_row(2, "Dion")];
    world.sieges.insert(1, siege_with_an_attacker(1));
    world.sieges.insert(2, Siege::new(2));
    world.data.siege_schedule.insert(
        1,
        SiegeScheduleEntry {
            weekday: 6,
            hour: 16,
            enabled: true,
        },
    );
    // Castle 2 is disabled — it must not be armed.
    world.data.siege_schedule.insert(
        2,
        SiegeScheduleEntry {
            weekday: 6,
            hour: 20,
            enabled: false,
        },
    );
    (world, db, l)
}

/// The scheduled hops that will still do something when they fire.
fn pending_siege_starts(world: &World) -> usize {
    world
        .scheduler
        .pending_tasks_for_test()
        .iter()
        .filter(|t| match t {
            ScheduledTask::SiegeStart {
                castle_id,
                timer_seq,
            } => world.sieges[castle_id].timer_seq == *timer_seq,
            _ => false,
        })
        .count()
}

/// Boot arms exactly one auto-task per *enabled* castle (the disabled one is
/// skipped), and a hop days out **re-arms rather than starting**.
///
/// This replaced an assertion that the first firing started the siege outright.
/// That was the old one-shot design, and it is exactly what made the owner's
/// chosen hour unreachable: a task armed against the fixed schedule could never
/// notice a date set after it was armed.
#[test]
fn boot_arms_enabled_castles_and_a_distant_hop_only_re_arms() {
    let (mut world, _db, _l) = schedule_world();

    crate::game_loop::siege::schedule_all_at_boot(&mut world);
    assert_eq!(
        pending_siege_starts(&world),
        1,
        "only the enabled castle is armed"
    );

    assert!(!world.sieges[&1].in_progress);
    let now = commons::util::now_millis();
    crate::game_loop::siege::run_auto_task(&mut world, 1, now);
    assert!(
        !world.sieges[&1].in_progress,
        "a hop days out re-arms, it does not start the siege"
    );
    assert_eq!(
        pending_siege_starts(&world),
        1,
        "and it arms exactly one next hop"
    );
}

/// The ladder walks down Java's rungs and only then starts. Driven with an
/// explicit clock: each step sets "now" to the rung distance and checks the
/// chain has not fired early.
#[test]
fn the_auto_task_ladder_starts_only_once_the_date_passes() {
    let (mut world, _db, _l) = schedule_world();
    let siege_at = next_siege_millis(commons::util::now_millis(), 6, 16);

    // Every rung above zero must re-arm without starting. 13_600_000 is Java's
    // registration-close rung — its comment claims "1 hr" but the literal is
    // 3 h 46 m 40 s, and the value is what retail runs on.
    for remaining in [
        2 * DAY_MS,
        DAY_MS - 1,
        13_600_000 - 1,
        600_000 - 1,
        300_000 - 1,
        10_000 - 1,
    ] {
        let (mut w, _d, _l) = schedule_world();
        // The stored date is what the chain reads; boot stamps it in
        // production, and this test drives `run_auto_task` directly.
        w.castles.iter_mut().find(|c| c.id == 1).unwrap().siege_date = siege_at;
        crate::game_loop::siege::run_auto_task(&mut w, 1, siege_at - remaining);
        assert!(
            !w.sieges[&1].in_progress,
            "{remaining} ms out: re-arm, never start"
        );
        assert_eq!(
            pending_siege_starts(&w),
            1,
            "{remaining} ms out: exactly one next hop armed"
        );
    }

    // Once the moment has passed, it starts.
    world
        .castles
        .iter_mut()
        .find(|c| c.id == 1)
        .unwrap()
        .siege_date = siege_at;
    crate::game_loop::siege::run_auto_task(&mut world, 1, siege_at + 1);
    assert!(
        world.sieges[&1].in_progress,
        "the siege begins once its date is behind us"
    );
}

/// **The feature.** An hour chosen by the castle owner *after* the chain was
/// armed is honored, because every hop re-reads the date.
///
/// Under the old one-shot timer the task was pinned to the `SiegeSchedule.xml`
/// hour at arming time, so a later choice changed the SiegeInfo window and the
/// registration cut-off but never the moment the siege actually began.
#[test]
fn an_hour_chosen_after_arming_is_honoured() {
    let (mut world, _db, _l) = schedule_world();
    let now = commons::util::now_millis();
    let fixed = next_siege_millis(now, 6, 16);

    crate::game_loop::siege::schedule_all_at_boot(&mut world);

    // The owner picks the *other* dist hour, 20:00 — four hours after the
    // fixed slot the chain was armed against. Derived from `fixed` rather than
    // from a second `next_siege_millis(now, 6, 20)`: between 16:00 and 20:00 on
    // a Sunday that call returns *today* 20:00 while `fixed` has already rolled
    // to next week, so the "later hour" the test needs would be earlier.
    let chosen = fixed + 4 * 60 * 60 * 1000;
    world
        .castles
        .iter_mut()
        .find(|c| c.id == 1)
        .unwrap()
        .siege_date = chosen;

    // At the old fixed moment the siege must NOT begin — the chain re-reads and
    // sees the chosen date still ahead.
    crate::game_loop::siege::run_auto_task(&mut world, 1, fixed + 1);
    assert!(
        !world.sieges[&1].in_progress,
        "the fixed hour no longer starts the siege once an hour was chosen"
    );

    // At the chosen moment it does.
    crate::game_loop::siege::run_auto_task(&mut world, 1, chosen + 1);
    assert!(
        world.sieges[&1].in_progress,
        "the siege begins at the hour the owner chose"
    );
}

/// A siege ending reopens the owner's hour-picking window for 24 h (Java
/// `saveCastleSiege`). Without this half the window never opens on its own —
/// `regTimeOver` defaults to `true` — and hour-picking stays dormant.
#[test]
fn ending_a_siege_reopens_the_hour_picking_window() {
    let (mut world, _db, _l) = schedule_world();
    world
        .castles
        .iter_mut()
        .find(|c| c.id == 1)
        .unwrap()
        .time_registration_over = true;
    world.sieges.get_mut(&1).unwrap().in_progress = true;

    let before = commons::util::now_millis();
    crate::game_loop::siege::end_siege(&mut world, 1);

    let c = world.castles.iter().find(|c| c.id == 1).unwrap();
    assert!(
        !c.time_registration_over,
        "the owner may pick the next siege's hour again"
    );
    let window = c.siege_time_registration_end - before;
    assert!(
        (DAY_MS - 5_000..=DAY_MS + 5_000).contains(&window),
        "the window is 24 h (got {window} ms)"
    );
}

const TICKS_PER_HOUR: u64 = 36_000;
const OWNER_CLAN: i32 = 500;
const ATTACKER_CLAN: i32 = 700;
const ATTACKER_LEADER: i32 = 8003;

fn wait_hours(world: &mut World, hours: u64) {
    world.tick += hours * TICKS_PER_HOUR;
    apply_due_tasks(world);
}

/// Lets the clock pass the date of the next siege and the owner's 24 hours. The
/// tests read the real clock, so the dates are moved instead.
fn pass_the_siege_date(world: &mut World) {
    let now = commons::util::now_millis();
    let castle = world.castles.iter_mut().find(|c| c.id == 1).unwrap();
    castle.siege_date = now - 1000;
    castle.siege_time_registration_end = now - 1000;
}

fn siege_date(world: &World) -> i64 {
    world.castles.iter().find(|c| c.id == 1).unwrap().siege_date
}

fn system_messages(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Vec<i16> {
    ids_after_opcode(&drain(rx), server_packets::opcodes::SYSTEM_MESSAGE)
}

/// The timers alone start a siege, end it, and start the next one.
#[test]
fn sieges_keep_starting_by_themselves() {
    let (mut world, _db, _l) = schedule_world();
    crate::game_loop::siege::schedule_all_at_boot(&mut world);

    for siege_number in 1..=3 {
        world
            .sieges
            .get_mut(&1)
            .unwrap()
            .clans
            .retain(|c| c.clan_id != ATTACKER_CLAN);
        world
            .sieges
            .get_mut(&1)
            .unwrap()
            .add_clan(ATTACKER_CLAN, SiegeClanType::Attacker);
        pass_the_siege_date(&mut world);
        wait_hours(&mut world, 24);
        assert!(
            world.sieges[&1].in_progress,
            "siege {siege_number} starts by itself"
        );

        wait_hours(&mut world, 2);
        assert!(
            !world.sieges[&1].in_progress,
            "siege {siege_number} ends by itself"
        );
        assert!(
            siege_date(&world) > commons::util::now_millis(),
            "the date of the next siege is set"
        );
        assert_eq!(pending_siege_starts(&world), 1, "one timer leads to it");
    }
}

/// A siege started by a GM ends before its date. The next one is still armed,
/// once.
#[test]
fn a_siege_started_by_hand_leaves_one_timer_for_the_next() {
    let (mut world, _db, _l) = schedule_world();
    crate::game_loop::siege::schedule_all_at_boot(&mut world);
    let date_before = siege_date(&world);

    crate::game_loop::siege::start_siege(&mut world, 1);
    wait_hours(&mut world, 1);
    crate::game_loop::siege::end_siege(&mut world, 1);

    assert_eq!(siege_date(&world), date_before, "a future date is kept");
    assert_eq!(pending_siege_starts(&world), 1);

    // The timer that would have ended the first siege must not end this one.
    world.sieges.insert(
        1,
        Siege {
            timer_seq: world.sieges[&1].timer_seq,
            ..siege_with_an_attacker(1)
        },
    );
    crate::game_loop::siege::start_siege(&mut world, 1);
    wait_hours(&mut world, 1);
    assert!(
        world.sieges[&1].in_progress,
        "only one hour of the second siege has passed"
    );
    wait_hours(&mut world, 1);
    assert!(!world.sieges[&1].in_progress);
}

/// The date saved at the end of a siege is the one the server finds after a
/// restart. A date that passed while the server was down moves to the next slot.
#[test]
fn the_next_date_survives_a_restart() {
    let (mut world, mut db, _l) = schedule_world();
    pass_the_siege_date(&mut world);
    crate::game_loop::siege::run_auto_task(&mut world, 1, commons::util::now_millis());
    crate::game_loop::siege::end_siege(&mut world, 1);
    let next_date = siege_date(&world);
    let saved_date = drain_db(&mut db).iter().rev().find_map(|c| match c {
        db::DbCommand::UpdateCastleSiegeTime {
            castle_id: 1,
            siege_date,
            ..
        } => Some(*siege_date),
        _ => None,
    });
    assert_eq!(saved_date, Some(next_date));

    let (mut restarted, _db, _l) = schedule_world();
    restarted
        .castles
        .iter_mut()
        .find(|c| c.id == 1)
        .unwrap()
        .siege_date = next_date;
    crate::game_loop::siege::schedule_all_at_boot(&mut restarted);
    assert_eq!(siege_date(&restarted), next_date);

    pass_the_siege_date(&mut restarted);
    crate::game_loop::siege::schedule_all_at_boot(&mut restarted);
    assert!(siege_date(&restarted) > commons::util::now_millis());
    assert!(!restarted.sieges[&1].in_progress);
}

/// The hours the owner may choose from are on the day of the next siege, not on
/// the next Sunday, which can be a week earlier.
#[test]
fn the_owner_chooses_an_hour_of_the_day_the_siege_is_set_for() {
    let (mut world, _db, _l) = schedule_world();
    let now = commons::util::now_millis();
    let in_two_weeks = next_siege_millis(now + 7 * DAY_MS, 6, 16);
    world.clans.insert(
        OWNER_CLAN,
        Clan {
            castle_id: 1,
            ..test_clan(OWNER_CLAN, 8002)
        },
    );
    let _rx = ingame_player(&mut world, 1, 8002, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&8002)
        .unwrap()
        .clan_id = OWNER_CLAN;
    let castle = world.castles.iter_mut().find(|c| c.id == 1).unwrap();
    castle.siege_date = in_two_weeks;
    castle.time_registration_over = false;

    let choose = |world: &mut World, siege_time_ms: i64| {
        let mut body = PacketWriter::new();
        body.write_i32(1);
        body.write_i32((siege_time_ms / 1000) as i32);
        crate::game_loop::siege::handle_request_set_castle_siege_time(
            world,
            1,
            &body.into_bytes(),
        );
    };
    choose(&mut world, in_two_weeks - 7 * DAY_MS);
    assert_eq!(siege_date(&world), in_two_weeks, "a week too early");
    let hour = world.cfg.feature.siege_hour_list[0];
    let chosen = in_two_weeks - 16 * HOUR_MS + i64::from(hour) * HOUR_MS;
    choose(&mut world, chosen);
    assert_eq!(siege_date(&world), chosen);
    assert!(world.castles[0].time_registration_over);
}

/// When nobody registered to attack, the siege is cancelled for everyone to
/// read, the defenders are dropped, and the next siege is prepared.
#[test]
fn a_siege_without_attackers_is_cancelled() {
    for (has_owner, announcement) in [
        (
            true,
            sm_ids::S1_S_SIEGE_WAS_CANCELED_BECAUSE_THERE_WERE_NO_CLANS_THAT_PARTICIPATED,
        ),
        (
            false,
            sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST,
        ),
    ] {
        let (mut world, mut db, _l) = schedule_world();
        world.sieges.insert(1, Siege::new(1));
        world
            .sieges
            .get_mut(&1)
            .unwrap()
            .add_clan(600, SiegeClanType::Defender);
        if has_owner {
            world.clans.insert(
                OWNER_CLAN,
                Clan {
                    castle_id: 1,
                    ..test_clan(OWNER_CLAN, 8002)
                },
            );
        }
        let mut rx = ingame_player(&mut world, 1, 8010, 0, 0, 0);
        crate::game_loop::siege::schedule_all_at_boot(&mut world);
        pass_the_siege_date(&mut world);
        drain(&mut rx);
        drain_db(&mut db);

        wait_hours(&mut world, 1);

        assert!(!world.sieges[&1].in_progress);
        let messages = system_messages(&mut rx);
        assert!(messages.contains(&announcement), "{messages:?}");
        assert!(!messages.contains(&sm_ids::THE_SIEGE_OF_S1_HAS_STARTED));
        assert!(world.sieges[&1].clans.is_empty());
        assert!(
            drain_db(&mut db)
                .iter()
                .any(|c| matches!(c, db::DbCommand::ClearSiegeClans { castle_id: 1 }))
        );
        assert!(siege_date(&world) > commons::util::now_millis());
        assert_eq!(pending_siege_starts(&world), 1);
    }
}

/// The clans of a finished siege have to register again, and an attacker can
/// plant a headquarters in every siege.
#[test]
fn the_second_siege_starts_from_a_clean_roster() {
    let (mut world, mut db, _l) = schedule_world();
    world.id_pool = 0x6000_0000..0x6000_1000;
    insert_siege_zone(&mut world, 1, -1000, 1000, -1000, 1000);
    insert_hq_zone(&mut world, 1, -1000, 1000, -1000, 1000);
    let mut headquarters = crate::data::npc_data::default_template(35062);
    headquarters.base_hp_max = 100.0;
    world.data.npc_data.insert_for_test(headquarters);
    world.clans.insert(
        OWNER_CLAN,
        Clan {
            castle_id: 1,
            ..test_clan(OWNER_CLAN, 8002)
        },
    );
    world
        .clans
        .insert(ATTACKER_CLAN, test_clan(ATTACKER_CLAN, ATTACKER_LEADER));
    let _rx = ingame_player(&mut world, 1, ATTACKER_LEADER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&ATTACKER_LEADER)
        .unwrap()
        .clan_id = ATTACKER_CLAN;

    for siege_number in 1..=2 {
        crate::game_loop::siege::start_siege(&mut world, 1);
        let siege = &world.sieges[&1];
        assert!(siege.is_defender(OWNER_CLAN), "the owner defends");
        assert!(siege.is_attacker(ATTACKER_CLAN));
        // The start of the siege sent the leader to town.
        *world
            .objects
            .get_component_mut::<Position>(&ATTACKER_LEADER)
            .unwrap() = Position {
            x: 0,
            y: 0,
            z: 0,
            heading: 0,
        };
        assert!(
            crate::game_loop::siege::place_siege_flag(&mut world, ATTACKER_LEADER, false),
            "a headquarters can be planted in siege {siege_number}"
        );
        drain_db(&mut db);

        crate::game_loop::siege::end_siege(&mut world, 1);

        assert!(world.sieges[&1].clans.is_empty(), "no clan stays registered");
        assert!(world.sieges[&1].flags.is_empty());
        assert!(
            drain_db(&mut db)
                .iter()
                .any(|c| matches!(c, db::DbCommand::ClearSiegeClans { castle_id: 1 }))
        );
        world
            .sieges
            .get_mut(&1)
            .unwrap()
            .add_clan(ATTACKER_CLAN, SiegeClanType::Attacker);
    }
}
