//! The weekly siege schedule.

use super::*;

use crate::data::siege_data::{SiegeTime, load_siege_schedule};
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

const SATURDAY_20: SiegeTime = SiegeTime {
    weekday: 5,
    hour: 20,
};
const SUNDAY_16: SiegeTime = SiegeTime {
    weekday: 6,
    hour: 16,
};

#[test]
fn castles_are_besieged_on_saturday_evening_and_sunday_afternoon() {
    let schedule = load_siege_schedule(DIST);
    assert_eq!(schedule.times, [SATURDAY_20, SUNDAY_16]);
    assert_eq!(schedule.max_castles_per_time, 5);
}

fn schedule_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    world.castles = vec![castle_row(1, "Gludio")];
    world.sieges.insert(1, siege_with_an_attacker(1));
    world.data.siege_schedule = load_siege_schedule(DIST);
    (world, db, l)
}

/// The day and hour that a clock of the server shows.
fn time_of_week(utc_millis: i64) -> SiegeTime {
    let wall = crate::game_loop::time::wall_clock(utc_millis);
    assert_eq!(wall % HOUR_MS, 0);
    SiegeTime {
        weekday: weekday_of(wall),
        hour: (wall.rem_euclid(DAY_MS) / HOUR_MS) as u32,
    }
}

/// All nine castles get a date on the server's own clock. Only five fit on one time.
#[test]
fn the_castles_share_the_siege_times_of_a_weekend() {
    for offset_hours in [-8, 0, 2] {
        crate::game_loop::time::set_test_zone_offset(offset_hours * HOUR_MS);
        let (mut world, _db, _l) = schedule_world();
        world.castles = (1..=9).map(|id| castle_row(id, "Castle")).collect();
        world.sieges = (1..=9).map(|id| (id, Siege::new(id))).collect();

        crate::game_loop::siege::schedule_all_at_boot(&mut world);

        let mut castles_by_date = std::collections::BTreeMap::new();
        for castle in &world.castles {
            let time = time_of_week(castle.siege_date);
            assert!(time == SATURDAY_20 || time == SUNDAY_16, "{offset_hours} h");
            *castles_by_date.entry(castle.siege_date).or_insert(0) += 1;
        }
        // From Friday evening on, the first possible time is on Sunday.
        let castles_from_first_date: Vec<i32> = castles_by_date.into_values().collect();
        assert_eq!(castles_from_first_date, [5, 4], "{offset_hours} h");
        let earliest = commons::util::now_millis() + DAY_MS;
        assert!(
            world
                .castles
                .iter()
                .all(|c| c.siege_date > earliest - 5_000)
        );
    }
    crate::game_loop::time::set_test_zone_offset(0);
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

/// The siege starts when its date has passed, and not at an earlier wake-up of the timer.
#[test]
fn the_timer_starts_the_siege_only_once_its_date_has_passed() {
    let siege_at = commons::util::now_millis() + 7 * DAY_MS;
    for millis_left in [2 * DAY_MS, DAY_MS, HOUR_MS, 600_000, 60_000, 1] {
        let (mut world, _db, _l) = schedule_world();
        world.castles[0].siege_date = siege_at;
        crate::game_loop::siege::run_auto_task(&mut world, 1, siege_at - millis_left);
        assert!(!world.sieges[&1].in_progress, "{millis_left} ms before");
        assert_eq!(pending_siege_starts(&world), 1, "{millis_left} ms before");
    }
    let (mut world, _db, _l) = schedule_world();
    world.castles[0].siege_date = siege_at;
    crate::game_loop::siege::run_auto_task(&mut world, 1, siege_at);
    assert!(world.sieges[&1].in_progress);
}

/// The end of the registration is announced once, and the defenders whom the lord did not
/// approve are dropped.
#[test]
fn the_registration_closes_a_day_before_the_siege() {
    let (mut world, _db, _l) = schedule_world();
    let mut rx = ingame_player(&mut world, 1, 8010, 0, 0, 0);
    let siege = world.sieges.get_mut(&1).unwrap();
    siege.add_clan(600, SiegeClanType::DefenderPending);
    siege.add_clan(601, SiegeClanType::Defender);
    let siege_at = commons::util::now_millis() + 7 * DAY_MS;
    world.castles[0].siege_date = siege_at;
    drain(&mut rx);

    let mut announcements_at = |millis_left: i64| {
        crate::game_loop::siege::run_auto_task(&mut world, 1, siege_at - millis_left);
        let announcements = system_messages(&mut rx)
            .into_iter()
            .filter(|id| *id == sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED)
            .count();
        (announcements, world.sieges[&1].clans.len())
    };
    assert_eq!(announcements_at(DAY_MS + 1), (0, 3));
    assert_eq!(announcements_at(DAY_MS), (1, 2));
    assert_eq!(announcements_at(HOUR_MS), (0, 2));
}

const TICKS_PER_HOUR: u64 = 36_000;
const OWNER_CLAN: i32 = 500;
const ATTACKER_CLAN: i32 = 700;
const ATTACKER_LEADER: i32 = 8003;

fn wait_hours(world: &mut World, hours: u64) {
    world.tick += hours * TICKS_PER_HOUR;
    apply_due_tasks(world);
}

/// Longer than the timer can wait for a siege date.
const LONGEST_WAIT_HOURS: u64 = 5 * 7 * 24;

/// The tests read the real clock, so the date is moved instead.
fn pass_the_siege_date(world: &mut World) {
    let now = commons::util::now_millis();
    let castle = world.castles.iter_mut().find(|c| c.id == 1).unwrap();
    castle.siege_date = now - 1000;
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
        wait_hours(&mut world, LONGEST_WAIT_HOURS);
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

        wait_hours(&mut world, LONGEST_WAIT_HOURS);

        assert!(!world.sieges[&1].in_progress);
        let reputation = world.clans.get(&OWNER_CLAN).map(|c| c.reputation_score);
        assert_eq!(reputation, has_owner.then_some(500));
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

        assert!(
            world.sieges[&1].clans.is_empty(),
            "no clan stays registered"
        );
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
