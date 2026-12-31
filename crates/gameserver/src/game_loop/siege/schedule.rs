//! When castles are besieged: the date of the next siege, which the lord can
//! change, and the timer that leads to it.

use super::broadcast_sm;
use super::registration::REGISTRATION_CLOSE_BEFORE_MS;
use super::{end_siege, start_siege};
use crate::db::DbCommand;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE, utc_from_wall_clock, wall_clock,
};
use crate::model::siege::SiegeClanType;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const MILLIS_PER_WEEK: i64 = 7 * MILLIS_PER_DAY;

/// The next `weekday` at `hour`:00 UTC after `now_millis`. Monday is 0.
pub(crate) fn next_siege_millis(now_millis: i64, weekday: u32, hour: u32) -> i64 {
    let now_day = now_millis.div_euclid(MILLIS_PER_DAY);
    let now_weekday = (now_day + 3).rem_euclid(7) as u32;
    let mut delta = (weekday as i64 - now_weekday as i64).rem_euclid(7);
    let mut candidate = (now_day + delta) * MILLIS_PER_DAY + hour as i64 * MILLIS_PER_HOUR;
    if candidate <= now_millis {
        delta += 7;
        candidate = (now_day + delta) * MILLIS_PER_DAY + hour as i64 * MILLIS_PER_HOUR;
    }
    candidate
}

/// Arms the timer of every castle. Called once the castles and the state of the
/// Seven Signs are loaded.
pub(crate) fn schedule_all_at_boot(world: &mut World) {
    let mut castle_ids: Vec<i32> = world.sieges.keys().copied().collect();
    castle_ids.sort_unstable();
    let now = commons::util::now_millis();
    for castle_id in castle_ids {
        let will_resume = world
            .sieges
            .get(&castle_id)
            .is_some_and(|s| s.interrupted.is_some());
        if !will_resume {
            schedule_at_boot(world, castle_id, now);
        }
    }
}

pub(super) fn schedule_at_boot(world: &mut World, castle_id: i32, now: i64) {
    set_next_siege_date(world, castle_id, now);
    arm_auto_task(world, castle_id, 0);
}

/// Sets the date of the next siege. A date that is still ahead does not change.
fn set_next_siege_date(world: &mut World, castle_id: i32, now: i64) {
    if siege_start_millis(world, castle_id) > now {
        return;
    }
    if let Some(next) = next_free_siege_time(world, castle_id, now) {
        set_siege_date(world, castle_id, next);
    }
}

/// The lord chose another date.
pub(super) fn change_siege_date(world: &mut World, castle_id: i32, siege_date: i64) {
    set_siege_date(world, castle_id, siege_date);
    arm_auto_task(world, castle_id, 0);
}

/// A game master chose another date. Clans can register again if it is far enough ahead.
pub(crate) fn change_siege_date_silently(world: &mut World, castle_id: i32, siege_date: i64) {
    save_siege_date(world, castle_id, siege_date);
    let is_too_late = siege_date <= commons::util::now_millis() + REGISTRATION_CLOSE_BEFORE_MS;
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.is_registration_closed &= is_too_late;
    }
    arm_auto_task(world, castle_id, 0);
}

fn save_siege_date(world: &mut World, castle_id: i32, siege_date: i64) {
    if let Some(castle) = world.castle_mut(castle_id) {
        castle.siege_date = siege_date;
    }
    let _ = world.db.send(DbCommand::UpdateCastleSiegeTime {
        castle_id,
        siege_date,
    });
}

/// Also tells everyone.
fn set_siege_date(world: &mut World, castle_id: i32, siege_date: i64) {
    save_siege_date(world, castle_id, siege_date);
    broadcast_sm(
        world,
        sm_ids::S1_HAS_ANNOUNCED_THE_CASTLE_SIEGE_TIME,
        castle_id,
    );
}

/// The first free siege time for which clans can still register. It is in a week of
/// seal validation, so a castle is besieged every two weeks.
fn next_free_siege_time(world: &World, castle_id: i32, now: i64) -> Option<i64> {
    const WEEKS_TO_SEARCH: i64 = 4;
    let this_week = week_start_on_wall(now);
    let times: Vec<i64> = (0..WEEKS_TO_SEARCH)
        .flat_map(|week| free_siege_times(world, castle_id, this_week + week * MILLIS_PER_WEEK))
        .filter(|time| *time > now + REGISTRATION_CLOSE_BEFORE_MS)
        .collect();
    times
        .iter()
        .find(|time| {
            crate::game_loop::seven_signs::castles::is_in_seal_validation(world, now, **time)
        })
        .or(times.first())
        .copied()
}

/// Monday 00:00 of the week of this moment, as the server's wall clock shows it.
fn week_start_on_wall(utc_millis: i64) -> i64 {
    let day = wall_clock(utc_millis).div_euclid(MILLIS_PER_DAY);
    // Day 0, 1970-01-01, was a Thursday.
    let days_since_monday = (day + 3).rem_euclid(7);
    (day - days_since_monday) * MILLIS_PER_DAY
}

/// The siege times of a week that are not yet taken by too many other castles.
fn free_siege_times(world: &World, castle_id: i32, week_start_on_wall: i64) -> Vec<i64> {
    let schedule = &world.data.siege_schedule;
    let is_free = |time: &i64| {
        let castles_at_this_time = world
            .castles
            .iter()
            .filter(|c| c.id != castle_id && c.siege_date == *time)
            .count();
        castles_at_this_time < schedule.max_castles_per_time
    };
    schedule
        .times
        .iter()
        .map(|time| {
            utc_from_wall_clock(
                week_start_on_wall
                    + i64::from(time.weekday) * MILLIS_PER_DAY
                    + i64::from(time.hour) * MILLIS_PER_HOUR,
            )
        })
        .filter(is_free)
        .collect()
}

/// Once a siege ends or is cancelled.
pub(super) fn prepare_next_siege(world: &mut World, castle_id: i32) {
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.is_registration_closed = false;
    }
    set_next_siege_date(world, castle_id, commons::util::now_millis());
    arm_auto_task(world, castle_id, 0);
}

// A single timer leads to the siege. It wakes up now and then, reads the siege date
// again, and only starts the siege once that date has passed. This is why the lord can
// change the date at any time.

/// Schedule the next hop of the auto-task chain, `delay_ms` from now.
fn arm_auto_task(world: &mut World, castle_id: i32, delay_ms: i64) {
    arm_siege_timer(world, castle_id, delay_ms, |timer_seq| {
        ScheduledTask::SiegeStart {
            castle_id,
            timer_seq,
        }
    });
}

/// Arms the castle's only siege timer. Any timer armed before it is ignored
/// when it fires.
pub(super) fn arm_siege_timer(
    world: &mut World,
    castle_id: i32,
    delay_ms: i64,
    task_for: impl FnOnce(u64) -> ScheduledTask,
) {
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    siege.timer_seq += 1;
    let task = task_for(siege.timer_seq);
    crate::game_loop::time::schedule_in_ms(world, delay_ms, task);
}

pub(super) fn is_current_timer(world: &World, castle_id: i32, timer_seq: u64) -> bool {
    world
        .sieges
        .get(&castle_id)
        .is_some_and(|s| s.timer_seq == timer_seq)
}

/// `ScheduleEndSiegeTask`: the battle's time is up.
pub(crate) fn handle_scheduled_siege_end(world: &mut World, castle_id: i32, timer_seq: u64) {
    if is_current_timer(world, castle_id, timer_seq) {
        end_siege(world, castle_id);
    }
}

/// When the next siege starts, or when the running one started. 0 without a date.
pub(crate) fn siege_start_millis(world: &World, castle_id: i32) -> i64 {
    world.castle(castle_id).map_or(0, |c| c.siege_date)
}

/// What the lord can choose from: the free times in the week of the next siege. The
/// choice ends with the registration of clans, a day before the siege.
pub(super) fn selectable_siege_times(world: &World, castle_id: i32, now_millis: i64) -> Vec<i64> {
    let siege_start = siege_start_millis(world, castle_id);
    let earliest = now_millis + REGISTRATION_CLOSE_BEFORE_MS;
    if siege_start <= earliest {
        return Vec::new();
    }
    let mut times = free_siege_times(world, castle_id, week_start_on_wall(siege_start));
    times.retain(|time| *time > earliest);
    times
}

pub(crate) fn handle_scheduled_siege_start(world: &mut World, castle_id: i32, timer_seq: u64) {
    if is_current_timer(world, castle_id, timer_seq) {
        run_auto_task(world, castle_id, commons::util::now_millis());
    }
}

/// One wake-up of the timer. The clock is a parameter because a test cannot wait for
/// the siege.
pub(crate) fn run_auto_task(world: &mut World, castle_id: i32, now: i64) {
    const WAKE_UPS_BEFORE_SIEGE_MS: [i64; 5] = [
        REGISTRATION_CLOSE_BEFORE_MS,
        MILLIS_PER_HOUR,
        10 * MILLIS_PER_MINUTE,
        MILLIS_PER_MINUTE,
        0,
    ];
    let siege_start = siege_start_millis(world, castle_id);
    let is_running = world.sieges.get(&castle_id).is_some_and(|s| s.in_progress);
    if is_running || siege_start == 0 {
        return;
    }
    let time_left_ms = siege_start - now;
    if time_left_ms <= REGISTRATION_CLOSE_BEFORE_MS {
        close_registration(world, castle_id);
    }
    match WAKE_UPS_BEFORE_SIEGE_MS
        .iter()
        .find(|ms| **ms < time_left_ms)
    {
        Some(next_wake_up_ms) => arm_auto_task(world, castle_id, time_left_ms - next_wake_up_ms),
        None => start_siege(world, castle_id),
    }
}

fn close_registration(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    if std::mem::replace(&mut siege.is_registration_closed, true) {
        return;
    }
    broadcast_sm(
        world,
        sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED,
        castle_id,
    );
    clear_siege_waiting_clans(world, castle_id);
}

/// Drops the defenders whom the owner has not approved when the registration closes.
fn clear_siege_waiting_clans(world: &mut World, castle_id: i32) {
    let waiting: Vec<i32> = world
        .sieges
        .get(&castle_id)
        .map(|s| {
            s.clans
                .iter()
                .filter(|c| c.kind == SiegeClanType::DefenderPending)
                .map(|c| c.clan_id)
                .collect()
        })
        .unwrap_or_default();
    if waiting.is_empty() {
        return;
    }
    if let Some(s) = world.sieges.get_mut(&castle_id) {
        s.clans.retain(|c| c.kind != SiegeClanType::DefenderPending);
    }
    for clan_id in waiting {
        let _ = world
            .db
            .send(DbCommand::RemoveSiegeClan { castle_id, clan_id });
    }
}
