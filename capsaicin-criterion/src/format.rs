//! The units a record prints in.

const UNITS: [(&str, f64); 4] = [("ns", 1e-9), ("µs", 1e-6), ("ms", 1e-3), ("s", 1.0)];

/// A duration in seconds, as `251 ns`, `1.23 µs`, `12.3 ms` or `1.23 s`: the
/// largest unit that keeps the value at 1 or above, with three significant
/// digits. A duration that is not finite prints as it is, in seconds.
pub fn duration(seconds: f64) -> String {
    if !seconds.is_finite() {
        return format!("{seconds} s");
    }
    let magnitude = seconds.abs();
    let (unit, scale) = UNITS
        .iter()
        .rev()
        .find(|(_, scale)| magnitude >= *scale)
        .unwrap_or(&UNITS[0]);
    let value = seconds / scale;
    let decimals = if value == 0.0 {
        0
    } else {
        (2 - value.abs().log10().floor() as i32).clamp(0, 3) as usize
    };
    format!("{value:.decimals$} {unit}")
}

/// A memory in KiB, in GiB with one decimal.
pub fn gib(kib: u64) -> String {
    format!("{:.1} GiB", kib as f64 / 1_048_576.0)
}
