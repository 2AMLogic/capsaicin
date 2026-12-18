//! The hardware a measurement ran on, read from `/proc` and `/sys`.

pub use capsaicin_profile::host::{date_utc, physical_cores};
use capsaicin_profile::host::{governor, loadavg, memory_kb};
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
            governor: governor(),
            loadavg_1m_start: loadavg(),
            loadavg_1m_end: None,
        }
    }

    /// Record the load average at the end of the measurement.
    pub fn finish(&mut self) {
        self.loadavg_1m_end = loadavg();
    }
}
