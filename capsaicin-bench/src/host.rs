//! The hardware a measurement ran on, read from `/proc` and `/sys`.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use capsaicin_profile::procfs::{cpu_model, kernel_release, logical_cpus};
use serde::Serialize;

/// What a published number must name about the host.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Host {
    pub cpu_model: Option<String>,
    pub physical_cores: Option<u64>,
    pub logical_cpus: Option<u64>,
    pub memory_kb: Option<u64>,
    pub kernel_release: Option<String>,
    /// The CPU frequency governor of the first CPU, when it is readable.
    pub governor: Option<String>,
    /// The one-minute load average when the measurement started and when it
    /// ended: a loaded host stretches every timing.
    pub loadavg_1m_start: Option<f64>,
    pub loadavg_1m_end: Option<f64>,
}

impl Host {
    /// Read the host, with the load average at this moment.
    pub fn now() -> Self {
        Self {
            cpu_model: cpu_model(),
            physical_cores: physical_cores(),
            logical_cpus: logical_cpus(),
            memory_kb: memory_kb(),
            kernel_release: kernel_release(),
            governor: read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
            loadavg_1m_start: loadavg(),
            loadavg_1m_end: None,
        }
    }

    /// Record the load average at the end of the measurement.
    pub fn finish(&mut self) {
        self.loadavg_1m_end = loadavg();
    }
}

/// The number of distinct physical cores: unique `(physical id, core id)`
/// pairs in `/proc/cpuinfo`. `None` where the kernel reports neither, as on
/// arm64, where a core and a logical CPU are the same thing.
pub fn physical_cores() -> Option<u64> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    count_physical_cores(&info)
}

/// The pairs are read one `processor` block at a time, so a block that lacks
/// one of the two ids never borrows the other from the block before it.
fn count_physical_cores(info: &str) -> Option<u64> {
    let mut seen: Vec<(String, String)> = Vec::new();
    for block in info.split("\n\n") {
        let mut physical: Option<&str> = None;
        let mut core: Option<&str> = None;
        for line in block.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "physical id" => physical = Some(value.trim()),
                "core id" => core = Some(value.trim()),
                _ => {}
            }
        }
        if let (Some(physical), Some(core)) = (physical, core) {
            let pair = (physical.to_owned(), core.to_owned());
            if !seen.contains(&pair) {
                seen.push(pair);
            }
        }
    }
    (!seen.is_empty()).then_some(seen.len() as u64)
}

fn memory_kb() -> Option<u64> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    let total = info
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    total.split_whitespace().next()?.parse().ok()
}

fn loadavg() -> Option<f64> {
    let text = fs::read_to_string("/proc/loadavg").ok()?;
    text.split_whitespace().next()?.parse().ok()
}

fn read_trimmed(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Today's date in UTC, as `YYYY-MM-DD`.
pub fn date_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The civil date of a day count since 1970-01-01.
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let days = days_since_epoch + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two sockets of two cores, two threads each, with `core id` numbered
    /// globally rather than per socket: four cores, not five.
    #[test]
    fn globally_numbered_core_ids_on_two_sockets_count_four_cores() {
        let mut info = String::new();
        for (cpu, (physical, core)) in [
            (0, (0, 0)),
            (1, (0, 1)),
            (2, (0, 0)),
            (3, (0, 1)),
            (4, (1, 2)),
            (5, (1, 3)),
            (6, (1, 2)),
            (7, (1, 3)),
        ] {
            info +=
                &format!("processor\t: {cpu}\nphysical id\t: {physical}\ncore id\t\t: {core}\n\n");
        }
        assert_eq!(count_physical_cores(&info), Some(4));
    }

    #[test]
    fn per_socket_numbered_core_ids_count_four_cores() {
        let mut info = String::new();
        for (cpu, (physical, core)) in [(0, (0, 0)), (1, (0, 1)), (2, (1, 0)), (3, (1, 1))] {
            info +=
                &format!("processor\t: {cpu}\nphysical id\t: {physical}\ncore id\t\t: {core}\n\n");
        }
        assert_eq!(count_physical_cores(&info), Some(4));
    }

    #[test]
    fn a_cpuinfo_without_core_ids_reports_nothing() {
        assert_eq!(
            count_physical_cores("processor\t: 0\nBogoMIPS\t: 50.00\n\n"),
            None
        );
    }

    #[test]
    fn the_civil_date_matches_the_days_since_the_epoch() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_000), (2022, 1, 8));
        assert_eq!(civil_from_days(20_802), (2026, 12, 15));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
