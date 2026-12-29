//! What the server does once a day at a fixed local time.

use crate::game_loop::time::{local_weekday, next_local_time_of_day, ticks_until_next_daily_run};
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// 06:30, as milliseconds past midnight.
const DAILY_RESET_MS_OF_DAY: i64 = (6 * 3600 + 30 * 60) * 1000;
/// The day on which clans change their leader, with 0 for Sunday.
const WEDNESDAY: i64 = 3;

pub(crate) fn handle_daily_reset(world: &mut World) {
    let now = commons::util::now_millis();
    if local_weekday(now) == WEDNESDAY {
        apply_planned_leader_changes(world);
    }
    let ticks = ticks_until_next_daily_run(now, DAILY_RESET_MS_OF_DAY);
    world
        .scheduler
        .schedule(world.tick + ticks, ScheduledTask::DailyReset);
}

/// Makes the member named at the village master the new clan leader. Nothing happens
/// when that member has left the clan.
pub(crate) fn apply_planned_leader_changes(world: &mut World) {
    let planned: Vec<(i32, i32)> = world
        .clans
        .values()
        .filter(|clan| clan.members.iter().any(|m| m.char_id == clan.new_leader_id))
        .map(|clan| (clan.id, clan.new_leader_id))
        .collect();
    for (clan_id, new_leader) in planned {
        crate::game_loop::clans::force_new_leader(world, clan_id, new_leader);
    }
}

pub(crate) fn next_midnight_millis(now: i64) -> i64 {
    next_local_time_of_day(now, 0)
}

pub(crate) fn schedule_castle_tax_day(world: &mut World) {
    let now = commons::util::now_millis();
    let delay_ticks = ms_to_ticks(next_midnight_millis(now) - now);
    // One tick late, so the clock is past midnight when the task runs.
    world
        .scheduler
        .schedule(world.tick + delay_ticks + 1, ScheduledTask::CastleTaxDay);
}

pub(crate) fn handle_castle_tax_day(world: &mut World) {
    crate::game_loop::siege::treasury::close_tax_day(world);
    schedule_castle_tax_day(world);
}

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
        assert!(local_weekday(6 * MILLIS_PER_DAY) == WEDNESDAY);
        // The surrounding days are not.
        assert!(local_weekday(5 * MILLIS_PER_DAY) != WEDNESDAY); // Tue
        assert!(local_weekday(7 * MILLIS_PER_DAY) != WEDNESDAY); // Thu
        // A modern Wednesday: 2024-01-03.
        assert!(local_weekday(19725 * MILLIS_PER_DAY) == WEDNESDAY);
        assert!(local_weekday(19726 * MILLIS_PER_DAY) != WEDNESDAY);
    }
}
