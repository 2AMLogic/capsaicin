use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u32,
    pub tool: Tool,
    pub status: String,
    pub deck: Deck,
    pub oracle: OracleReport,
    pub command: Vec<String>,
    pub cwd: String,
    pub spiceinit: String,
    pub mode: String,
    pub control_section: bool,
    pub fallback: Option<Fallback>,
    pub host: Host,
    pub run: Option<RunReport>,
    /// What the process samples say about the run, when it was sampled.
    #[serde(default)]
    pub sampling: Option<SamplingReport>,
    pub phases: Option<PhasesReport>,
    pub phase_sum_s: Option<f64>,
    pub coverage: Option<f64>,
    pub coverage_within_5_percent: Option<bool>,
    pub breakdown: Option<Breakdown>,
    pub counts: Option<Counts>,
    pub ngspice_accounting: Option<BTreeMap<String, String>>,
    pub markers_s: Option<Markers>,
    pub checks: Option<Checks>,
    pub log: LogReport,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checks {
    pub transient_end_predicted_s: f64,
    pub transient_end_observed_s: f64,
    pub difference_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SamplingReport {
    /// The median time between two samples.
    pub period_ms: Option<f64>,
    /// The transient and AC jobs, from the arrival of the transient marker
    /// to its predicted end: the one interval of a run whose boundaries are
    /// known from outside the oracle. Its CPU time is what the process used
    /// between the two bracketing samples, so `cpu_s` over `after_s -
    /// before_s` is the on-CPU ratio, to within a sampling period on each
    /// side.
    pub transient: Option<IntervalReport>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntervalReport {
    pub start_s: f64,
    pub end_s: f64,
    pub before_s: f64,
    pub after_s: f64,
    pub cpu_s: f64,
    pub cpu_clock: String,
    pub samples: usize,
    pub on_cpu_fraction: f64,
    pub written_before_bytes: u64,
    pub written_inside_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OracleReport {
    pub path: String,
    pub version: String,
    pub creation_date: Option<String>,
    pub executable_sha256: String,
    pub solver: Option<String>,
    pub banner: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fallback {
    pub reason: String,
    pub first_run: FirstRun,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FirstRun {
    pub exit_code: Option<i32>,
    pub wall_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Host {
    pub cpu: Option<String>,
    pub logical_cpus: Option<u64>,
    pub kernel: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunReport {
    pub wall_s: f64,
    pub ngspice_elapsed_s: Option<f64>,
    pub cpu_user_s: f64,
    pub cpu_sys_s: f64,
    pub cpu_utilization: f64,
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub peak_threads: u64,
    pub peak_rss_kb: u64,
    pub minor_page_faults: u64,
    pub major_page_faults: u64,
    pub voluntary_context_switches: u64,
    pub involuntary_context_switches: u64,
    pub bytes_read: u64,
    pub bytes_written: u64,
    pub stdout_bytes: u64,
    pub on_cpu_fraction: f64,
    pub samples: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhasesReport {
    pub parse: f64,
    pub setup: f64,
    pub load: f64,
    pub sync: f64,
    pub reorder: f64,
    pub factor: f64,
    pub solve: f64,
    pub truncation: f64,
    pub analysis_other: f64,
    pub output: Option<f64>,
    pub other: f64,
}

impl PhasesReport {
    /// The phases in the order the tables show them, with `output` only
    /// when the run could separate it from `other`.
    pub fn entries(&self) -> Vec<(&'static str, f64)> {
        let mut entries: Vec<(&'static str, f64)> = vec![
            ("parse", self.parse),
            ("setup", self.setup),
            ("load", self.load),
            ("sync", self.sync),
            ("reorder", self.reorder),
            ("factor", self.factor),
            ("solve", self.solve),
            ("truncation", self.truncation),
            ("analysis_other", self.analysis_other),
        ];
        if let Some(output) = self.output {
            entries.push(("output", output));
        }
        entries.push(("other", self.other));
        entries
    }

    /// The phases the oracle's own timers give directly, and the residuals.
    pub const ALL: [&'static str; 11] = [
        "parse",
        "setup",
        "load",
        "sync",
        "reorder",
        "factor",
        "solve",
        "truncation",
        "analysis_other",
        "output",
        "other",
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Split {
    pub total_s: f64,
    pub transient_s: Option<f64>,
    pub ac_s: Option<f64>,
    pub dc_op_s: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseSplit {
    pub total_s: f64,
    pub loading_s: f64,
    pub prep_s: f64,
    pub parsing_s_inside_prep: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisSplit {
    pub total_s: f64,
    pub pre_transient_s: f64,
    pub transient_s: f64,
    pub ac_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Breakdown {
    pub parse: ParseSplit,
    pub analysis: AnalysisSplit,
    pub load: Split,
    pub sync: Split,
    pub reorder: Split,
    pub factor: Split,
    pub solve: Split,
    pub truncation: Split,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Counts {
    pub total_iterations: u64,
    pub transient_iterations: u64,
    pub transient_last_point_iterations: u64,
    pub equations: u64,
    pub original_nonzeros: u64,
    pub fillin_nonzeros: u64,
    pub total_nonzeros: u64,
    pub transient_timepoints: u64,
    pub accepted_timepoints: u64,
    pub rejected_timepoints: u64,
    pub deck_lines: u64,
    pub data_rows: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Markers {
    pub circuit_s: Option<f64>,
    pub doing_analysis_s: Vec<f64>,
    pub transient_start_s: Option<f64>,
    pub data_rows_s: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogReport {
    pub error_lines: Vec<String>,
    pub warning_lines: usize,
    pub stderr: String,
}
