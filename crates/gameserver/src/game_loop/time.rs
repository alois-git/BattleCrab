//! Shared time-unit constants for the 100 ms tick world — previously
//! re-declared file-locally by two dozen modules.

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

/// Schedule `task` to fire `delay_ms` from now at whole-second resolution —
/// the arming idiom the wall-clock schedulers (siege, manor, lottery,
/// punishments, auctions, events, cursed weapons) each hand-rolled. A
/// past-due delay fires on the next timer sweep.
pub(crate) fn schedule_in_ms(
    world: &mut crate::world::World,
    delay_ms: i64,
    task: crate::scheduler::ScheduledTask,
) {
    let delay_ticks = (delay_ms.max(0) / 1000) as u64 * TICKS_PER_SECOND;
    world.scheduler.schedule(world.tick + delay_ticks, task);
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
}
