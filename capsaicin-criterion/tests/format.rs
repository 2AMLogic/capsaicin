use capsaicin_criterion::format::{duration, gib};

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
