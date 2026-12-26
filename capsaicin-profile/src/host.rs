//! The host a measurement ran on, read from `/proc` and `/sys`, and the
//! clock its date comes from.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

/// The number of distinct physical cores: unique `(physical id, core id)`
/// pairs in `/proc/cpuinfo`. `None` where the kernel reports neither, as on
/// arm64, where a core and a logical CPU are the same thing.
pub fn physical_cores() -> Option<u64> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    count_physical_cores(&info)
}

/// The number of logical CPUs: one per `processor` line of `/proc/cpuinfo`.
pub fn logical_cpus() -> Option<u64> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    count_logical_cpus(&info)
}

/// The model of the first CPU in `/proc/cpuinfo`, or what stands in for it
/// where the kernel names none, as arm64 kernels report theirs.
pub fn cpu_model() -> Option<String> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    first_cpu_model(&info)
}

/// The pairs are read one `processor` block at a time, so a block that lacks
/// one of the two ids never borrows the other from the block before it.
fn count_physical_cores(info: &str) -> Option<u64> {
    let mut seen: Vec<(String, String)> = Vec::new();
    for block in info.split("\n\n") {
        let mut physical: Option<&str> = None;
        let mut core: Option<&str> = None;
        for (key, value) in block.lines().filter_map(field) {
            match key {
                "physical id" => physical = Some(value),
                "core id" => core = Some(value),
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

/// The model of the first CPU in a `/proc/cpuinfo`. A CPU without a model
/// name, as arm64 kernels report theirs, is named by its part and
/// implementer; an empty model name is not one.
fn first_cpu_model(cpuinfo: &str) -> Option<String> {
    let fields: Vec<(&str, &str)> = cpuinfo.lines().filter_map(field).collect();
    let first = |key: &str| {
        fields
            .iter()
            .find_map(|(k, value)| (*k == key).then_some(*value))
    };
    if let Some(model) = first("model name").filter(|model| !model.is_empty()) {
        return Some(model.to_owned());
    }
    let part = first("CPU part")?;
    Some(match first("CPU implementer") {
        Some(implementer) => format!("CPU part {part} (implementer {implementer})"),
        None => format!("CPU part {part}"),
    })
}

/// The number of logical CPUs in a `/proc/cpuinfo`, one per `processor`.
/// Zero lines are no count, not a count of zero.
fn count_logical_cpus(cpuinfo: &str) -> Option<u64> {
    let count = cpuinfo
        .lines()
        .filter_map(field)
        .filter(|(key, _)| *key == "processor")
        .count();
    u64::try_from(count).ok().filter(|count| *count > 0)
}

/// `MemTotal` of `/proc/meminfo`, in kilobytes.
pub fn memory_kb() -> Option<u64> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    mem_total_kib(&info)
}

/// `MemTotal` of a `/proc/meminfo`, in KiB.
fn mem_total_kib(meminfo: &str) -> Option<u64> {
    meminfo
        .lines()
        .filter_map(field)
        .find(|(key, _)| *key == "MemTotal")
        .and_then(|(_, value)| value.split_whitespace().next())
        .and_then(|kib| kib.parse().ok())
}

/// The key and the value of a `/proc` line, `key\t: value`.
fn field(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    Some((key.trim(), value.trim()))
}

/// The one-minute load average.
pub fn loadavg() -> Option<f64> {
    let text = fs::read_to_string("/proc/loadavg").ok()?;
    text.split_whitespace().next()?.parse().ok()
}

/// The CPU frequency governor of the first CPU, when it is readable.
pub fn governor() -> Option<String> {
    read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
}

fn read_trimmed(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn unix_seconds_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn format_utc_date(seconds: u64) -> String {
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Today's date in UTC, as `YYYY-MM-DD`.
pub fn date_utc() -> String {
    format_utc_date(unix_seconds_now())
}

/// Now, as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_now_iso8601() -> String {
    let seconds = unix_seconds_now();
    let date = format_utc_date(seconds);
    let time_of_day = seconds % 86_400;
    format!(
        "{date}T{:02}:{:02}:{:02}Z",
        time_of_day / 3600,
        (time_of_day % 3600) / 60,
        time_of_day % 60
    )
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

    const X86: &str = "processor\t: 0
vendor_id\t: GenuineIntel
cpu family\t: 6
model\t\t: 85
model name\t: Intel(R) Xeon(R) Platinum 8488C
stepping\t: 7
cpu cores\t: 16

processor\t: 1
vendor_id\t: GenuineIntel
cpu family\t: 6
model\t\t: 85
model name\t: Intel(R) Xeon(R) Platinum 8488C
stepping\t: 7
cpu cores\t: 16
";

    const ARM64: &str = "processor\t: 0
BogoMIPS\t: 50.00
Features\t: fp asimd evtstrm aes pmull sha1 sha2 crc32
CPU implementer\t: 0x41
CPU architecture: 8
CPU variant\t: 0x1
CPU part\t: 0xd4c
CPU revision\t: 0

processor\t: 1
BogoMIPS\t: 50.00
Features\t: fp asimd
CPU implementer\t: 0x41
CPU architecture: 8
CPU variant\t: 0x1
CPU part\t: 0xd4c
CPU revision\t: 0
";

    const MEMINFO: &str = "MemTotal:       32755640 kB
MemFree:         12345678 kB
MemAvailable:    23456789 kB
";

    #[test]
    fn the_x86_model_name_is_the_first_one_listed() {
        assert_eq!(
            first_cpu_model(X86).as_deref(),
            Some("Intel(R) Xeon(R) Platinum 8488C")
        );
    }

    #[test]
    fn a_cpu_with_no_model_name_is_named_by_its_part() {
        assert_eq!(
            first_cpu_model(ARM64).as_deref(),
            Some("CPU part 0xd4c (implementer 0x41)")
        );
        assert_eq!(
            first_cpu_model("CPU part\t: 0xd4c\n").as_deref(),
            Some("CPU part 0xd4c")
        );
    }

    #[test]
    fn an_empty_model_name_is_no_model() {
        assert_eq!(
            first_cpu_model("model name\t:  \nCPU part\t: 0xd4c\n").as_deref(),
            Some("CPU part 0xd4c")
        );
        assert_eq!(first_cpu_model("model name\t:  \n"), None);
    }

    #[test]
    fn a_cpuinfo_with_neither_has_no_model() {
        assert_eq!(first_cpu_model("processor\t: 0\n"), None);
        assert_eq!(first_cpu_model(""), None);
    }

    #[test]
    fn logical_cpus_are_counted_once_per_processor() {
        assert_eq!(count_logical_cpus(X86), Some(2));
        assert_eq!(count_logical_cpus(ARM64), Some(2));
        assert_eq!(count_logical_cpus(""), None);
    }

    #[test]
    fn memory_is_the_mem_total_in_kib() {
        assert_eq!(mem_total_kib(MEMINFO), Some(32_755_640));
        assert_eq!(mem_total_kib("MemFree: 1 kB\n"), None);
        assert_eq!(mem_total_kib(""), None);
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
