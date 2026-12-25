//! The machine a run is on, as `/proc` reports it on Linux.

use std::fs;

/// The hardware of the host, for the second field of the record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hardware {
    /// The CPU model, or what stands in for it where the kernel names none.
    pub cpu: Option<String>,
    /// The logical CPUs on the machine.
    pub cpus: Option<u64>,
    /// The memory of the machine, in KiB.
    pub memory_kib: Option<u64>,
    /// The kernel release.
    pub kernel: Option<String>,
}

/// Reads the hardware of this host; a field the host does not report is
/// `None`.
pub fn hardware() -> Hardware {
    Hardware {
        cpu: read("/proc/cpuinfo").and_then(|info| cpu_model(&info)),
        cpus: read("/proc/cpuinfo").and_then(|info| logical_cpus(&info)),
        memory_kib: read("/proc/meminfo").and_then(|info| memory_kib(&info)),
        kernel: read("/proc/sys/kernel/osrelease").map(|release| release.trim().to_owned()),
    }
}

/// The model of the first CPU in a `/proc/cpuinfo`. A CPU without a model
/// name, as arm64 kernels report theirs, is named by its part and
/// implementer.
pub fn cpu_model(cpuinfo: &str) -> Option<String> {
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
pub fn logical_cpus(cpuinfo: &str) -> Option<u64> {
    let count = cpuinfo
        .lines()
        .filter_map(field)
        .filter(|(key, _)| *key == "processor")
        .count();
    u64::try_from(count).ok().filter(|count| *count > 0)
}

/// `MemTotal` of a `/proc/meminfo`, in KiB.
pub fn memory_kib(meminfo: &str) -> Option<u64> {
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

fn read(path: &str) -> Option<String> {
    fs::read_to_string(path).ok()
}
