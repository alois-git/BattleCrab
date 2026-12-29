//! The clock of the game world. A day in the game takes 4 hours, so a game minute takes 10
//! seconds.
//!
//! The game day starts at midnight UTC and then every 4 hours, so the time follows directly
//! from the server's clock. The client gets it once, when it enters, and then counts on its
//! own.

/// Real milliseconds per game-minute (`MILLIS_IN_TICK * 100`, i.e. 10 s).
const MILLIS_PER_GAME_MINUTE: i64 = 10_000;
/// Game-minutes in an in-game day (24 h × 60).
const GAME_MINUTES_PER_DAY: i64 = 1440;
/// It is night from 0:00 to 6:00 in the game.
const NIGHT_UNTIL_HOUR: i32 = 6;

/// The minutes since midnight in the game (0 to 1439).
pub(crate) fn game_time_minutes_at(now_millis: i64) -> i32 {
    ((now_millis / MILLIS_PER_GAME_MINUTE).rem_euclid(GAME_MINUTES_PER_DAY)) as i32
}

/// The current game time in minutes since midnight.
pub(crate) fn game_time_minutes() -> i32 {
    game_time_minutes_at(commons::util::now_millis())
}

/// Whether it is night in the game.
pub(crate) fn is_night_at(now_millis: i64) -> bool {
    game_time_minutes_at(now_millis) / 60 < NIGHT_UNTIL_HOUR
}

#[cfg(test)]
mod tests {
    use super::*;

    const IG_DAY_MS: i64 = 14_400_000; // 4 real hours

    #[test]
    fn midnight_is_zero_and_the_day_wraps() {
        // Any exact in-game-day boundary reads as game-midnight.
        assert_eq!(game_time_minutes_at(0), 0);
        assert_eq!(game_time_minutes_at(IG_DAY_MS), 0);
        assert_eq!(game_time_minutes_at(6 * IG_DAY_MS), 0); // a real-day midnight
        // 10 real seconds = one game-minute; 600 s = 60 game-min = 01:00.
        assert_eq!(game_time_minutes_at(10_000), 1);
        assert_eq!(game_time_minutes_at(600_000), 60);
        // Just before the wrap: 1439 game-min (23:59), then back to 0.
        assert_eq!(
            game_time_minutes_at(IG_DAY_MS - MILLIS_PER_GAME_MINUTE),
            1439
        );
    }

    #[test]
    fn night_is_before_the_sixth_in_game_hour() {
        // 00:00..05:59 night (game-min 0..359); 06:00 (game-min 360) day.
        assert!(is_night_at(0));
        assert!(is_night_at(359 * MILLIS_PER_GAME_MINUTE));
        assert!(!is_night_at(360 * MILLIS_PER_GAME_MINUTE));
        assert!(!is_night_at(720 * MILLIS_PER_GAME_MINUTE)); // noon
    }
}
