//! The machine a run is on, as `/proc` reports it on Linux.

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

/// Reads the available hardware fields from Linux procfs.
/// On other targets all fields are unknown.
pub fn hardware() -> Hardware {
    #[cfg(target_os = "linux")]
    {
        use capsaicin_profile::host;

        Hardware {
            cpu: host::cpu_model(),
            cpus: host::logical_cpus(),
            memory_kib: host::memory_kb(),
            kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .ok()
                .map(|release| release.trim().to_owned()),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Hardware::default()
    }
}
