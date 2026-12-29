//! When a season starts and ends, when its weekly points are due, and when
//! matches run. The hours, days and months are those of the server's clock.

use crate::config::OlympiadConfig;
use crate::config::olympiad::OlympiadPeriod;
use crate::game_loop::time::{MILLIS_PER_DAY, utc_from_wall_clock, wall_clock};

/// Days since the epoch of a civil date (proleptic Gregorian).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The first day of the month that comes `months_later` after the one holding `day`.
fn first_of_month(day: i64, months_later: i64) -> i64 {
    let (year, month, _) = commons::util::civil_from_days(day);
    let months = year * 12 + month - 1 + months_later;
    days_from_civil(months.div_euclid(12), months.rem_euclid(12) + 1, 1)
}

/// The 1st of the month holding `now_ms`, at midnight.
pub(crate) fn month_start_ms(now_ms: i64) -> i64 {
    let today = wall_clock(now_ms).div_euclid(MILLIS_PER_DAY);
    utc_from_wall_clock(first_of_month(today, 0) * MILLIS_PER_DAY)
}

/// The start of the season that is running at `now_ms`: the 1st of the month at
/// midnight, or midnight today for a custom season counted in days or weeks.
pub(crate) fn season_start_ms(cfg: &OlympiadConfig, now_ms: i64) -> i64 {
    if cfg.season_unit() == OlympiadPeriod::Month {
        return month_start_ms(now_ms);
    }
    let today = wall_clock(now_ms).div_euclid(MILLIS_PER_DAY);
    utc_from_wall_clock(today * MILLIS_PER_DAY)
}

/// A season lasts one month, or what the custom period settings say. The next
/// one starts at the same moment.
pub(crate) fn season_end_ms(cfg: &OlympiadConfig, season_start_ms: i64) -> i64 {
    let first_day = wall_clock(season_start_ms).div_euclid(MILLIS_PER_DAY);
    let length = cfg.season_length();
    let end_day = match cfg.season_unit() {
        OlympiadPeriod::Day => first_day + length,
        OlympiadPeriod::Week => first_day + length * 7,
        OlympiadPeriod::Month => first_of_month(first_day, length),
    };
    utc_from_wall_clock(end_day * MILLIS_PER_DAY)
}

/// How many times the weekly points of this season should have been given by
/// `now_ms`. In a month they come on days 8, 15, 22 and 29. In a February of 28
/// days the last ones come at the very end, before the heroes are chosen.
pub(crate) fn weekly_bonuses_due(cfg: &OlympiadConfig, season_start_ms: i64, now_ms: i64) -> i32 {
    let until = now_ms.min(season_end_ms(cfg, season_start_ms));
    let elapsed_ms = wall_clock(until) - wall_clock(season_start_ms);
    (elapsed_ms.max(0) / cfg.weekly_period_ms.max(1)) as i32
}

/// Day of week, 0 = Sunday … 6 = Saturday (1970-01-01 was a Thursday).
fn day_of_week(day: i64) -> i64 {
    (day + 4).rem_euclid(7)
}

/// `OlympiadCompetitionDays` counts from Sunday = 1. It is only read with the
/// custom period settings: normally matches run every day.
fn is_competition_day(cfg: &OlympiadConfig, day: i64) -> bool {
    !cfg.use_custom_period_settings
        || cfg
            .competition_days
            .iter()
            .any(|&d| (i64::from(d) - 1).rem_euclid(7) == day_of_week(day))
}

/// The end of the match hours that `now_ms` falls in, or `None` outside them.
/// Hours that started yesterday may still run after midnight.
pub(crate) fn match_hours_end_ms(cfg: &OlympiadConfig, now_ms: i64) -> Option<i64> {
    let wall_ms = wall_clock(now_ms);
    let today = wall_ms.div_euclid(MILLIS_PER_DAY);
    let length_ms = cfg.comp_period_ms.min(MILLIS_PER_DAY);
    [today, today - 1].into_iter().find_map(|day| {
        let start = day * MILLIS_PER_DAY + cfg.comp_start_ms_of_day();
        (is_competition_day(cfg, day) && (start..start + length_ms).contains(&wall_ms))
            .then(|| utc_from_wall_clock(start + length_ms))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_loop::time::{MILLIS_PER_HOUR, set_test_zone_offset};

    fn at(year: i64, month: i64, day: i64, hour: i64) -> i64 {
        days_from_civil(year, month, day) * MILLIS_PER_DAY + hour * MILLIS_PER_HOUR
    }

    #[test]
    fn matches_run_from_1800_to_midnight_on_the_servers_clock() {
        let cfg = OlympiadConfig::default();
        let midnight = at(2026, 12, 30, 0);
        assert_eq!(
            match_hours_end_ms(&cfg, at(2026, 12, 29, 18)),
            Some(midnight)
        );
        assert_eq!(match_hours_end_ms(&cfg, midnight - 1), Some(midnight));
        assert_eq!(match_hours_end_ms(&cfg, midnight), None);
        assert_eq!(match_hours_end_ms(&cfg, at(2026, 12, 29, 17)), None);

        // One hour ahead of UTC, 18:00 comes at 17:00 UTC.
        set_test_zone_offset(MILLIS_PER_HOUR);
        assert_eq!(
            match_hours_end_ms(&cfg, at(2026, 12, 29, 17)),
            Some(at(2026, 12, 29, 23))
        );
        assert_eq!(match_hours_end_ms(&cfg, at(2026, 12, 29, 23)), None);
        set_test_zone_offset(0);
    }

    #[test]
    fn a_season_is_a_calendar_month_on_the_servers_clock() {
        let cfg = OlympiadConfig::default();
        let start = season_start_ms(&cfg, at(2026, 12, 29, 15));
        assert_eq!(start, at(2026, 12, 1, 0));
        assert_eq!(season_end_ms(&cfg, start), at(2027, 1, 1, 0));

        set_test_zone_offset(MILLIS_PER_HOUR);
        let start = season_start_ms(&cfg, at(2026, 12, 31, 23));
        assert_eq!(
            start,
            at(2026, 12, 31, 23),
            "already the 1st of January here"
        );
        assert_eq!(season_end_ms(&cfg, start), at(2027, 1, 31, 23));
        set_test_zone_offset(0);
    }

    #[test]
    fn weekly_points_are_due_on_days_8_15_22_and_29() {
        let cfg = OlympiadConfig::default();
        let start = at(2026, 12, 1, 0);
        for (now, due) in [
            (at(2026, 12, 7, 23), 0),
            (at(2026, 12, 8, 0), 1),
            (at(2026, 12, 28, 23), 3),
            (at(2026, 12, 29, 0), 4),
            (at(2027, 3, 1, 0), 4),
        ] {
            assert_eq!(weekly_bonuses_due(&cfg, start, now), due);
        }
        let february = at(2027, 2, 1, 0);
        assert_eq!(weekly_bonuses_due(&cfg, february, at(2027, 3, 1, 0)), 4);
    }

    #[test]
    fn custom_settings_change_the_season_and_the_match_days() {
        let mut cfg = OlympiadConfig::default();
        cfg.use_custom_period_settings = true;
        cfg.period = OlympiadPeriod::Week;
        cfg.period_multiplier = 2;
        cfg.competition_days = vec![3]; // Tuesday
        cfg.start_hour = 22;
        cfg.comp_period_ms = 4 * MILLIS_PER_HOUR;
        let tuesday = at(2026, 12, 29, 0);
        assert_eq!(season_start_ms(&cfg, tuesday + 5), tuesday);
        assert_eq!(season_end_ms(&cfg, tuesday), tuesday + 14 * MILLIS_PER_DAY);
        let wednesday_0200 = at(2026, 12, 30, 2);
        assert_eq!(
            match_hours_end_ms(&cfg, at(2026, 12, 30, 1)),
            Some(wednesday_0200)
        );
        assert_eq!(match_hours_end_ms(&cfg, at(2026, 12, 30, 23)), None);
    }
}
