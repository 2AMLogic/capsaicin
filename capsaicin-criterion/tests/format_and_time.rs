use capsaicin_criterion::format::{duration, gib};
use capsaicin_criterion::time::utc_date;

#[test]
fn a_duration_takes_the_largest_unit_that_keeps_it_at_one_or_above() {
    assert_eq!(duration(0.0), "0 ns");
    assert_eq!(duration(251.2e-9), "251 ns");
    assert_eq!(duration(1.2345e-6), "1.23 µs");
    assert_eq!(duration(999.0e-9), "999 ns");
    assert_eq!(duration(12.345e-3), "12.3 ms");
    assert_eq!(duration(1.2345), "1.23 s");
    assert_eq!(duration(61.2345), "61.2 s");
}

#[test]
fn a_non_finite_duration_prints_as_it_is() {
    assert_eq!(duration(f64::NAN), "NaN s");
    assert_eq!(duration(f64::INFINITY), "inf s");
}

#[test]
fn memory_prints_in_gib_with_one_decimal() {
    assert_eq!(gib(33_530_000), "32.0 GiB");
    assert_eq!(gib(1_048_576), "1.0 GiB");
    assert_eq!(gib(0), "0.0 GiB");
}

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
fn today_is_a_date() {
    let today = capsaicin_criterion::time::today();
    let parts: Vec<&str> = today.split('-').collect();
    assert_eq!(parts.len(), 3, "{today}");
    assert!(parts[0].len() == 4 && parts[0].starts_with("20"), "{today}");
    assert!(parts
        .iter()
        .all(|part| part.chars().all(|c| c.is_ascii_digit())));
}
