//! The civil UTC date of a Unix time, without a calendar crate: the profile,
//! criterion and model-card records all print the day of the run from this
//! one conversion. It lives here because this is the one crate all three
//! reach on every target; `capsaicin-profile`, the other shared home, is a
//! Linux-only dependency of the criterion harness.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: i64 = 86_400;

/// The civil date of a day count since 1970-01-01: the year, month and day.
/// A negative count counts back from the epoch.
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let days = days_since_epoch + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_pointer = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_pointer + 2) / 5 + 1) as u32;
    let month = if month_pointer < 10 {
        month_pointer + 3
    } else {
        month_pointer - 9
    } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// The civil UTC date of a Unix time in seconds: the year, month and day.
pub fn utc_date(unix_seconds: i64) -> (i64, u32, u32) {
    civil_from_days(unix_seconds.div_euclid(SECONDS_PER_DAY))
}

/// A civil date as `YYYY-MM-DD`.
pub fn ymd(date: (i64, u32, u32)) -> String {
    let (year, month, day) = date;
    format!("{year:04}-{month:02}-{day:02}")
}

/// Today's UTC date as `YYYY-MM-DD`; a clock before the epoch gives the date
/// it reads.
pub fn today() -> String {
    ymd(utc_date(now()))
}

/// The Unix seconds of `at`, with a time before the epoch read as the epoch:
/// the clock policy of the profile and model-card records.
pub fn seconds_since_epoch(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

/// The UTC date of `at` as `YYYY-MM-DD`, under the same policy as
/// [`seconds_since_epoch`].
pub fn date_since_epoch(at: SystemTime) -> String {
    ymd(utc_date(seconds_since_epoch(at)))
}

/// Now, in Unix seconds; a clock before the epoch reads negative.
fn now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_unix_time_becomes_its_utc_date() {
        for (seconds, date) in [
            (0, (1970, 1, 1)),
            (86_399, (1970, 1, 1)),
            (951_782_400, (2000, 2, 29)),
            (1_709_164_800, (2024, 2, 29)),
            (1_709_251_200, (2024, 3, 1)),
            (1_797_292_800, (2026, 12, 15)),
            (4_107_542_400, (2100, 3, 1)),
        ] {
            assert_eq!(utc_date(seconds), date, "unix time {seconds}");
        }
    }

    #[test]
    fn a_time_before_the_epoch_counts_backwards() {
        assert_eq!(utc_date(-86_400), (1969, 12, 31));
        assert_eq!(utc_date(-1), (1969, 12, 31));
    }

    #[test]
    fn the_civil_date_matches_the_days_since_the_epoch() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_000), (2022, 1, 8));
        assert_eq!(civil_from_days(20_802), (2026, 12, 15));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn a_day_count_in_the_era_before_the_first_one_floors_to_it() {
        assert_eq!(civil_from_days(-719_468), (0, 3, 1));
        assert_eq!(civil_from_days(-719_469), (0, 2, 29));
    }

    #[test]
    fn a_clock_before_the_epoch_is_clamped_to_it() {
        for before in [1, 86_400, 100 * 86_400] {
            let at = UNIX_EPOCH - Duration::from_secs(before);
            assert_eq!(seconds_since_epoch(at), 0);
            assert_eq!(date_since_epoch(at), "1970-01-01");
        }
        let at = UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(seconds_since_epoch(at), 951_782_400);
        assert_eq!(date_since_epoch(at), "2000-02-29");
    }

    #[test]
    fn a_date_prints_year_month_day() {
        assert_eq!(ymd((1970, 1, 1)), "1970-01-01");
        assert_eq!(ymd((2026, 12, 15)), "2026-12-15");
    }

    #[test]
    fn today_is_a_date() {
        let today = today();
        let parts: Vec<&str> = today.split('-').collect();
        assert_eq!(parts.len(), 3, "{today}");
        assert!(parts[0].len() == 4 && parts[0].starts_with("20"), "{today}");
        assert!(parts
            .iter()
            .all(|part| part.chars().all(|c| c.is_ascii_digit())));
    }
}
