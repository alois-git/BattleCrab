//! Units of time and conversions for the game loop.

/// Game-loop ticks per second (the loop runs at [`super::TICK`], 100 ms).
pub(crate) const TICKS_PER_SECOND: u64 = 10;
pub(crate) const MILLIS_PER_SECOND: i64 = 1000;
pub(crate) const MILLIS_PER_MINUTE: i64 = 60_000;
pub(crate) const MILLIS_PER_HOUR: i64 = 3_600_000;
pub(crate) const MILLIS_PER_DAY: i64 = 86_400_000;

/// What a clock on the server's wall shows, as milliseconds since 1970.
///
/// Calendar math (hour of the day, day of the week, first of the month) is done on
/// this value. The result goes back through [`utc_from_wall_clock`] before it is
/// compared with `now_millis()`, stored or scheduled.
///
/// For example, in Paris in winter, 19:00 UTC gives the value of 20:00.
pub(crate) fn wall_clock(utc_millis: i64) -> i64 {
    utc_millis + zone_offset(utc_millis)
}

/// The moment at which the server's wall clock shows this value.
pub(crate) fn utc_from_wall_clock(wall_millis: i64) -> i64 {
    utc_from_wall_clock_in(wall_millis, zone_offset)
}

/// The next moment, later than `utc_millis`, when the server's wall clock shows this time
/// of day.
pub(crate) fn next_local_time_of_day(utc_millis: i64, time_of_day_ms: i64) -> i64 {
    let wall = wall_clock(utc_millis);
    let midnight = wall - wall.rem_euclid(MILLIS_PER_DAY);
    (0..=2)
        .map(|days| utc_from_wall_clock(midnight + days * MILLIS_PER_DAY + time_of_day_ms))
        .find(|&moment| moment > utc_millis)
        .unwrap_or(utc_millis + MILLIS_PER_DAY)
}

/// Ticks until a daily task that just ran is due again. A task can run a moment early,
/// so the search starts an hour later to skip the time of day that it ran for.
pub(crate) fn ticks_until_next_daily_run(now_millis: i64, time_of_day_ms: i64) -> u64 {
    let next_run = next_local_time_of_day(now_millis + MILLIS_PER_HOUR, time_of_day_ms);
    crate::scheduler::ms_to_ticks(next_run - now_millis)
}

/// The weekday on the server's wall clock, 0 for Sunday to 6 for Saturday.
pub(crate) fn local_weekday(utc_millis: i64) -> i64 {
    // 1970-01-01 was a Thursday.
    (wall_clock(utc_millis).div_euclid(MILLIS_PER_DAY) + 4).rem_euclid(7)
}

fn utc_from_wall_clock_in(wall_millis: i64, offset_at: impl Fn(i64) -> i64) -> i64 {
    // The offset depends on the moment we are looking for. The first guess can be on the
    // wrong side of a summer time change, so the offset is read again at that guess.
    let guess = wall_millis - offset_at(wall_millis);
    wall_millis - offset_at(guess)
}

#[cfg(not(test))]
fn zone_offset(utc_millis: i64) -> i64 {
    commons::util::local_offset_millis(utc_millis)
}

#[cfg(test)]
thread_local! {
    static TEST_ZONE_OFFSET: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

/// Unit tests run in UTC, wherever the computer is, unless they choose another offset.
#[cfg(test)]
pub(crate) fn set_test_zone_offset(offset_millis: i64) {
    TEST_ZONE_OFFSET.set(offset_millis);
}

#[cfg(test)]
fn zone_offset(_utc_millis: i64) -> i64 {
    TEST_ZONE_OFFSET.get()
}

/// Schedules `task` to run `delay_ms` from now, in whole seconds. A delay in the past runs
/// with the next tick.
pub(crate) fn schedule_in_ms(
    world: &mut crate::world::World,
    delay_ms: i64,
    task: crate::scheduler::ScheduledTask,
) {
    let delay_ticks = (delay_ms.max(0) / 1000) as u64 * TICKS_PER_SECOND;
    world.scheduler.schedule(world.tick + delay_ticks, task);
}

/// `dd.MM.yyyy HH:mm` on the server's clock.
pub(crate) fn format_datetime(millis: i64) -> String {
    let (year, month, day, hour, minute, _) = commons::util::civil_from_millis(wall_clock(millis));
    format!("{day:02}.{month:02}.{year:04} {hour:02}:{minute:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-03-29 01:00 UTC, when Paris goes from UTC+1 to UTC+2.
    const SUMMER_TIME_STARTS: i64 = 1_774_746_000_000;

    fn paris_offset(utc_millis: i64) -> i64 {
        if utc_millis < SUMMER_TIME_STARTS {
            MILLIS_PER_HOUR
        } else {
            2 * MILLIS_PER_HOUR
        }
    }

    #[test]
    fn wall_clock_times_around_the_start_of_summer_time() {
        for hours_from_change in [-30, -2, -1, 0, 1, 2, 30] {
            let utc = SUMMER_TIME_STARTS + hours_from_change * MILLIS_PER_HOUR;
            let wall = utc + paris_offset(utc);
            assert_eq!(
                utc_from_wall_clock_in(wall, paris_offset),
                utc,
                "{hours_from_change} h from the change"
            );
        }
    }

    #[test]
    fn a_daily_time_follows_the_local_clock() {
        set_test_zone_offset(2 * MILLIS_PER_HOUR);
        let one_o_clock = 13 * MILLIS_PER_HOUR;
        let eleven_utc = 11 * MILLIS_PER_HOUR;
        assert_eq!(next_local_time_of_day(0, one_o_clock), eleven_utc);
        assert_eq!(
            next_local_time_of_day(eleven_utc, one_o_clock),
            eleven_utc + MILLIS_PER_DAY
        );
    }

    #[test]
    fn a_daily_task_that_ran_early_is_not_due_again_the_same_day() {
        let half_past_six = 6 * MILLIS_PER_HOUR + 30 * MILLIS_PER_MINUTE;
        let ran_at = half_past_six - 100;
        assert_eq!(
            ticks_until_next_daily_run(ran_at, half_past_six),
            crate::scheduler::ms_to_ticks(MILLIS_PER_DAY + 100)
        );
    }

    #[test]
    fn the_weekday_changes_at_local_midnight() {
        let late_thursday_utc = 23 * MILLIS_PER_HOUR;
        assert_eq!(local_weekday(late_thursday_utc), 4);
        set_test_zone_offset(2 * MILLIS_PER_HOUR);
        assert_eq!(local_weekday(late_thursday_utc), 5);
    }

    #[test]
    fn a_date_is_written_day_first() {
        assert_eq!(format_datetime(0), "01.01.1970 00:00");
        assert_eq!(format_datetime(1_609_459_200_000), "01.01.2021 00:00");
        assert_eq!(format_datetime(1_614_606_300_000), "01.03.2021 13:45");
    }
}
