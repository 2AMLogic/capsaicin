//! Dates from the system clock, without a calendar crate: a record needs the
//! day of the run.

use std::time::{SystemTime, UNIX_EPOCH};

const DAY: i64 = 86_400;

/// The UTC date of a Unix time: the year, month and day.
pub fn utc_date(unix_seconds: i64) -> (i64, u32, u32) {
    let mut year = 1970;
    let mut days = unix_seconds.div_euclid(DAY);
    while days < 0 {
        year -= 1;
        days += year_length(year);
    }
    while days >= year_length(year) {
        days -= year_length(year);
        year += 1;
    }
    let mut month = 1;
    while days >= month_length(year, month) {
        days -= month_length(year, month);
        month += 1;
    }
    (year, month, (days + 1) as u32)
}

/// Today's UTC date as `YYYY-MM-DD`.
pub fn today() -> String {
    let (year, month, day) = utc_date(now());
    format!("{year:04}-{month:02}-{day:02}")
}

fn year_length(year: i64) -> i64 {
    if is_leap(year) {
        366
    } else {
        365
    }
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn month_length(year: i64, month: u32) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}
