//! The wall-clock daily reset (Java `instancemanager/DailyTaskManager.onReset`,
//! G33): fired at 06:30 each day, it runs the vitality
//! refill (weekly-full on Wednesday, else the daily add), for online **and**
//! offline characters, then reschedules itself for the next day.

use crate::game_loop::time::{local_weekday, next_local_time_of_day, ticks_until_next_daily_run};
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// 06:30, as milliseconds past midnight.
const DAILY_RESET_MS_OF_DAY: i64 = (6 * 3600 + 30 * 60) * 1000;
/// The day of the weekly (full) vitality refill, with 0 for Sunday.
const WEDNESDAY: i64 = 3;

fn is_weekly_reset_day(now: i64) -> bool {
    local_weekday(now) == WEDNESDAY
}

/// `ScheduledTask::DailyReset` → Java `DailyTaskManager.onReset`: run each daily
/// sub-reset, then re-arm for the next day.
pub(crate) fn handle_daily_reset(world: &mut World) {
    // Wednesday → clan-leader transfers + full vitality; any other day → the
    // daily vitality add (Java's `Calendar.DAY_OF_WEEK == WEDNESDAY` branch).
    run_reset(world, is_weekly_reset_day(commons::util::now_millis()));

    let ticks = ticks_until_next_daily_run(commons::util::now_millis(), DAILY_RESET_MS_OF_DAY);
    world
        .scheduler
        .schedule(world.tick + ticks, ScheduledTask::DailyReset);
}

/// The sub-resets themselves, with the weekday decided by the caller — split
/// out so a test can run either branch without moving the wall clock.
pub(crate) fn run_reset(world: &mut World, weekly: bool) {
    // Java `onReset`'s first line: stamp the reset. Nothing in this chronicle
    // reads it back (see `schedule_initial_daily_reset`), but writing it keeps
    // the stored state honest and is what a fixed catch-up would need.
    super::global_vars::set(
        world,
        super::global_vars::DAILY_TASK_RESET,
        commons::util::now_millis(),
    );
    if weekly {
        clan_leader_apply(world);
    }
    crate::game_loop::character::vitality::reset_vitality(world, weekly);
}

/// Java `DailyTaskManager.clanLeaderApply`: every clan carrying a pending
/// `new_leader_id` hands leadership over, provided the nominee is still a
/// member (Java `getClanMember(newLeaderId) == null → continue`, so a nominee
/// who left keeps the clan's stamp rather than clearing it — the transfer just
/// never fires).
///
/// This is the delivery half of the delegated transfer stamped by the village
/// master's `change_clan_leader` bypass; `clans::force_new_leader` is the port's
/// `Clan.setNewLeader`, so it also clears the stamp and persists the row.
fn clan_leader_apply(world: &mut World) {
    let pending: Vec<(i32, i32)> = world
        .clans
        .values()
        .filter(|c| c.new_leader_id != 0)
        .filter(|c| c.members.iter().any(|m| m.char_id == c.new_leader_id))
        .map(|c| (c.id, c.new_leader_id))
        .collect();
    let applied = pending.len();
    for (clan_id, new_leader) in pending {
        crate::game_loop::clans::force_new_leader(world, clan_id, new_leader);
    }
    if applied > 0 {
        tracing::info!("DailyTaskManager: {applied} clan leader(s) have been updated.");
    }
}

/// The midnight a castle tax rate set at `now` takes effect.
pub(crate) fn next_midnight_millis(now: i64) -> i64 {
    next_local_time_of_day(now, 0)
}

pub(crate) fn schedule_castle_tax_change(world: &mut World) {
    let now = commons::util::now_millis();
    let delay_ticks = ms_to_ticks(next_midnight_millis(now) - now);
    // One tick late, so the clock is past midnight when the task runs.
    world
        .scheduler
        .schedule(world.tick + delay_ticks + 1, ScheduledTask::CastleTaxChange);
}

pub(crate) fn handle_castle_tax_change(world: &mut World) {
    crate::game_loop::siege::treasury::apply_next_tax_percents(world);
    schedule_castle_tax_change(world);
}

/// Schedule the first `DailyReset` for the next 06:30 (Java
/// `DailyTaskManager`'s constructor). Called once at game-loop start.
///
/// Java's boot "catch-up" is **not** ported, because as written it cannot fire.
/// `DailyTaskManager`'s constructor computes `calendarTime` = the *next* 06:30
/// (today's if still ahead, else tomorrow's) and then runs `onReset()` only
/// when the stored `DAILY_TASK_RESET` stamp is **not** less than it. The stamp
/// is always a past timestamp and `calendarTime` is always in the future, so
/// the comparison is true and the catch-up branch is dead — despite the comment
/// above it reading "Check if 24 hours have passed since the last daily reset",
/// which would need a comparison against the *previous* occurrence.
///
/// So a reset missed while the server was down runs at the next 06:30 in Java
/// too, which is what this port already did. The stamp itself **is** written
/// (below) so the value is there if a later chronicle fixes the comparison.
pub(crate) fn schedule_initial_daily_reset(world: &mut World) {
    let now = commons::util::now_millis();
    let delay_ticks = ms_to_ticks(next_local_time_of_day(now, DAILY_RESET_MS_OF_DAY) - now);
    world
        .scheduler
        .schedule(world.tick + delay_ticks, ScheduledTask::DailyReset);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_loop::time::MILLIS_PER_DAY;

    #[test]
    fn wednesday_is_the_weekly_reset_day() {
        // 1970-01-07 was a Wednesday (epoch day 6).
        assert!(is_weekly_reset_day(6 * MILLIS_PER_DAY));
        // The surrounding days are not.
        assert!(!is_weekly_reset_day(5 * MILLIS_PER_DAY)); // Tue
        assert!(!is_weekly_reset_day(7 * MILLIS_PER_DAY)); // Thu
        // A modern Wednesday: 2024-01-03.
        assert!(is_weekly_reset_day(19725 * MILLIS_PER_DAY));
        assert!(!is_weekly_reset_day(19726 * MILLIS_PER_DAY));
    }
}
