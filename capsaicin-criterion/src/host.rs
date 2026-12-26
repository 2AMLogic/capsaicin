//! The machine a run is on, as `/proc` reports it on Linux.

use capsaicin_profile::host::{cpu_model, logical_cpus, memory_kb};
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
        cpu: cpu_model(),
        cpus: logical_cpus(),
        memory_kib: memory_kb(),
        kernel: read("/proc/sys/kernel/osrelease").map(|release| release.trim().to_owned()),
    }
}

fn read(path: &str) -> Option<String> {
    fs::read_to_string(path).ok()
}
