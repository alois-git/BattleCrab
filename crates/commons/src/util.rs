//! Random numbers, date formatting and other small helpers.

use num_bigint_dig::BigInt;
use rand::RngExt;

/// Parses a base-16 server id, which may be negative, into signed big-endian bytes.
pub fn hexid_from_string(s: &str) -> Option<Vec<u8>> {
    let big = BigInt::parse_bytes(s.trim().as_bytes(), 16)?;
    Some(big.to_signed_bytes_be())
}

/// The bytes as a hexadecimal number with a sign.
pub fn hexid_to_string(bytes: &[u8]) -> String {
    BigInt::from_signed_bytes_be(bytes).to_str_radix(16)
}

pub mod rnd {
    use super::*;
    use rand::random;
    use rand::seq::{IndexedRandom, SliceRandom};

    /// Any random `i32`.
    pub fn next_int() -> i32 {
        random()
    }

    /// A random number from 0 to `n - 1`.
    pub fn get(n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        rand::rng().random_range(0..n)
    }

    /// A random value from `min` to `max`, both included.
    pub fn get_range(min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        rand::rng().random_range(min..=max)
    }

    pub fn fill_bytes(buf: &mut [u8]) {
        rand::rng().fill(buf);
    }

    /// Returns true if random(0..100) < chance.
    pub fn chance(chance: f64) -> bool {
        rand::rng().random_range(0.0..100.0) < chance
    }

    pub fn get_random_element<T>(slice: &[T]) -> Option<&T> {
        slice.choose(&mut rand::rng())
    }

    pub fn shuffle<T>(slice: &mut [T]) {
        slice.shuffle(&mut rand::rng());
    }

    /// Internal wrapper to use our RNG where `rsa` wants `CryptoRng + RngCore`.
    /// Those are `rsa`'s own `rand_core` (0.6), not the one `rand` is built on,
    /// so the traits are implemented against its re-export.
    pub struct InternalRng;
    impl rsa::rand_core::RngCore for InternalRng {
        fn next_u32(&mut self) -> u32 {
            rand::Rng::next_u32(&mut rand::rng())
        }
        fn next_u64(&mut self) -> u64 {
            rand::Rng::next_u64(&mut rand::rng())
        }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            rand::Rng::fill_bytes(&mut rand::rng(), dest)
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rsa::rand_core::Error> {
            self.fill_bytes(dest);
            Ok(())
        }
    }
    impl rsa::rand_core::CryptoRng for InternalRng {}

    /// Returns a random i32 in `[0, bound)`.
    pub fn get_bound(bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        rand::rng().random_range(0..bound)
    }

    /// Returns a random f64 in `[0.0, 1.0)`.
    pub fn get_f64() -> f64 {
        rand::rng().random_range(0.0..1.0)
    }

    /// Returns a standard normal draw (mean 0, sd 1).
    pub fn next_gaussian() -> f64 {
        use rand_distr::{Distribution, StandardNormal};
        let mut rng = rand::rng();
        StandardNormal.sample(&mut rng)
    }
}

/// Hex-encode bytes (lowercase, no separator).
pub fn hex_string(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Returns `size` random bytes, none of them zero. The RSA step of the server link strips
/// leading zeros, so a key must not contain any.
pub fn generate_hex(size: usize) -> Vec<u8> {
    let mut array = vec![0u8; size];
    rnd::fill_bytes(&mut array);
    for b in array.iter_mut() {
        while *b == 0 {
            *b = rnd::get(i8::MAX as i32) as u8;
        }
    }
    array
}

pub fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// How far the server's time zone is ahead of UTC at this moment, summer time included.
/// The zone is the one of the operating system, or of the `TZ` variable.
pub fn local_offset_millis(utc_millis: i64) -> i64 {
    use chrono::{Local, Offset, TimeZone};
    match Local.timestamp_millis_opt(utc_millis) {
        chrono::LocalResult::Single(moment) => {
            i64::from(moment.offset().fix().local_minus_utc()) * 1000
        }
        _ => 0,
    }
}

/// Turns days since 1970-01-01 into `(year, month, day)`, with Howard Hinnant's
/// `civil_from_days`. All date formatting below is built on it.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Formats epoch milliseconds as `YYYY-MM-DD`.
pub fn format_date(millis: i64) -> String {
    let (y, m, d) = civil_from_days(millis.div_euclid(86_400_000));
    format!("{y:04}-{m:02}-{d:02}")
}

/// The `(day, month, year)` in UTC of a time in milliseconds, for dialogs that need them
/// one by one.
pub fn date_parts(millis: i64) -> (i64, i64, i64) {
    let (y, m, d) = civil_from_days(millis.div_euclid(86_400_000));
    (d, m, y)
}

/// Splits epoch milliseconds into `(year, month, day, hour, minute, second)` in UTC.
pub fn civil_from_millis(millis: i64) -> (i64, i64, i64, i64, i64, i64) {
    let secs = millis.div_euclid(1000);
    let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
    let tod = secs.rem_euclid(86_400);
    (year, month, day, tod / 3600, (tod % 3600) / 60, tod % 60)
}

/// Formats epoch milliseconds as `dd/MM HH:mm:ss` in UTC. The manor window uses it for the
/// next mode change, which is always within a day, so it needs no year.
pub fn format_day_month_time(millis: i64) -> String {
    let (_, month, day, h, mi, s) = civil_from_millis(millis);
    format!("{day:02}/{month:02} {h:02}:{mi:02}:{s:02}")
}
