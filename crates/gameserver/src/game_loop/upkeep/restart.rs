//! The scheduled restart of the server. It uses the same countdown as `//server_restart`,
//! so `//server_abort` stops it too.
//!
//! `DeadLockDetector`, `DeadLockCheckInterval` and `RestartOnDeadlock` have no effect. All
//! game state belongs to one thread, so a deadlock cannot happen.

use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE, wall_clock};
use tracing::info;

use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// The milliseconds until the next restart. Of all `HH:MM` times in `ServerRestartSchedule`
/// the soonest one counts, on a day that `ServerRestartDays` allows. `None` if no time can
/// be read.
///
/// The days are numbered from Sunday = 1 to Saturday = 7.
pub(crate) fn next_restart_delay_ms(
    now_millis: i64,
    schedule: &[String],
    days: &[i32],
) -> Option<i64> {
    let day_start = now_millis - now_millis.rem_euclid(MILLIS_PER_DAY);
    let mut best: Option<i64> = None;
    for entry in schedule {
        let mut parts = entry.trim().split(':');
        let (Some(h), Some(m)) = (parts.next(), parts.next()) else {
            continue;
        };
        let (Ok(h), Ok(m)) = (h.trim().parse::<i64>(), m.trim().parse::<i64>()) else {
            continue;
        };
        if !(0..24).contains(&h) || !(0..60).contains(&m) {
            continue;
        }
        let mut at = day_start + h * MILLIS_PER_HOUR + m * MILLIS_PER_MINUTE;
        // This time has passed today, so take tomorrow.
        if at < now_millis {
            at += MILLIS_PER_DAY;
        }
        if !days.is_empty() {
            // Seven tries are enough. A list without a valid day would otherwise loop
            // forever.
            let mut hops = 0;
            while !days.contains(&calendar_day_of_week(at)) && hops < 7 {
                at += MILLIS_PER_DAY;
                hops += 1;
            }
            if !days.contains(&calendar_day_of_week(at)) {
                continue; // no permitted day — this entry can never fire
            }
        }
        let delay = at - now_millis;
        if best.is_none_or(|b| delay < b) {
            best = Some(delay);
        }
    }
    best
}

/// `Calendar.DAY_OF_WEEK` for an epoch-millis instant: Sunday = 1 … Saturday
/// = 7.
fn calendar_day_of_week(millis: i64) -> i32 {
    let days = millis.div_euclid(MILLIS_PER_DAY);
    ((days + 4).rem_euclid(7) + 1) as i32
}

/// Schedules the next restart if `ServerRestartScheduleEnabled` is on. The countdown starts
/// early enough to end at the configured time. If there is not enough time left for that,
/// it starts at once.
pub(crate) fn schedule_server_restart(world: &mut World) {
    let cfg = &world.cfg.server;
    if !cfg.server_restart_schedule_enabled {
        return;
    }
    // The schedule is in local time.
    let now = wall_clock(commons::util::now_millis());
    let Some(delay_ms) =
        next_restart_delay_ms(now, &cfg.server_restart_schedule, &cfg.server_restart_days)
    else {
        info!(
            "ServerRestartManager: the scheduled server restart config is not set properly, please correct it!"
        );
        return;
    };
    let countdown_ms = cfg.server_restart_schedule_countdown as i64 * 1000;
    let fire_in_ms = (delay_ms - countdown_ms).max(0);
    let at = world.tick + ms_to_ticks(fire_in_ms);
    world
        .scheduler
        .schedule(at, ScheduledTask::ServerRestartSchedule);
    info!(
        "ServerRestartManager: scheduled server restart in {} minutes.",
        delay_ms / MILLIS_PER_MINUTE
    );
}

/// Starts the countdown and schedules the next restart. A game master can stop the
/// countdown, and the schedule must go on after that.
pub(crate) fn handle_server_restart_schedule(world: &mut World) {
    let countdown = world.cfg.server.server_restart_schedule_countdown;
    crate::game_loop::admin::begin_shutdown(world, countdown, true);
    schedule_server_restart(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1970-01-01 was a Thursday, which `Calendar.DAY_OF_WEEK` numbers 5.
    #[test]
    fn day_of_week_matches_javas_calendar_numbering() {
        assert_eq!(calendar_day_of_week(0), 5); // Thu
        assert_eq!(calendar_day_of_week(3 * MILLIS_PER_DAY), 1); // Sun
        assert_eq!(calendar_day_of_week(4 * MILLIS_PER_DAY), 2); // Mon
        assert_eq!(calendar_day_of_week(9 * MILLIS_PER_DAY), 7); // Sat
    }

    #[test]
    fn the_soonest_scheduled_time_is_chosen() {
        // 1970-01-01 06:00 UTC.
        let now = 6 * MILLIS_PER_HOUR;
        let sched: Vec<String> = ["23:00", "08:00", "12:00"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let delay = next_restart_delay_ms(now, &sched, &[]).unwrap();
        assert_eq!(delay, 2 * MILLIS_PER_HOUR, "08:00 is two hours out");
    }

    #[test]
    fn a_time_already_past_rolls_to_tomorrow() {
        let now = 20 * MILLIS_PER_HOUR; // 20:00
        let sched = vec!["08:00".to_string()];
        let delay = next_restart_delay_ms(now, &sched, &[]).unwrap();
        assert_eq!(delay, 12 * MILLIS_PER_HOUR, "tomorrow 08:00");
    }

    /// With `ServerRestartDays` set, the slot skips forward to a permitted
    /// weekday. From Thursday 06:00, a Monday-only schedule is four days out.
    #[test]
    fn restart_days_skip_forward_to_a_permitted_weekday() {
        let now = 6 * MILLIS_PER_HOUR; // Thu 06:00
        let sched = vec!["08:00".to_string()];
        let delay = next_restart_delay_ms(now, &sched, &[2]).unwrap(); // Monday
        assert_eq!(delay, 4 * MILLIS_PER_DAY + 2 * MILLIS_PER_HOUR);
    }

    #[test]
    fn a_malformed_schedule_arms_nothing() {
        assert!(next_restart_delay_ms(0, &[], &[]).is_none());
        assert!(next_restart_delay_ms(0, &["nonsense".to_string()], &[]).is_none());
        assert!(next_restart_delay_ms(0, &["25:00".to_string()], &[]).is_none());
        // A day list that no weekday satisfies cannot fire either.
        assert!(next_restart_delay_ms(0, &["08:00".to_string()], &[99]).is_none());
    }
}
