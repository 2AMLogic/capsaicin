use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct Checks {
    pub transient_end_predicted_s: f64,
    pub transient_end_observed_s: f64,
    pub difference_s: f64,
}

#[derive(Serialize)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

#[derive(Serialize)]
pub struct Deck {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Serialize)]
pub struct OracleReport {
    pub path: String,
    pub version: String,
    pub creation_date: Option<String>,
    pub executable_sha256: String,
    pub solver: Option<String>,
    pub banner: Vec<String>,
}

#[derive(Serialize)]
pub struct Fallback {
    pub reason: String,
    pub first_run: FirstRun,
}

#[derive(Serialize)]
pub struct FirstRun {
    pub exit_code: Option<i32>,
    pub wall_s: f64,
}

#[derive(Serialize)]
pub struct Host {
    pub cpu: Option<String>,
    pub logical_cpus: Option<u64>,
    pub kernel: Option<String>,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct Split {
    pub total_s: f64,
    pub transient_s: Option<f64>,
    pub ac_s: Option<f64>,
    pub dc_op_s: Option<f64>,
}

#[derive(Serialize)]
pub struct ParseSplit {
    pub total_s: f64,
    pub loading_s: f64,
    pub prep_s: f64,
    pub parsing_s_inside_prep: f64,
}

#[derive(Serialize)]
pub struct AnalysisSplit {
    pub total_s: f64,
    pub pre_transient_s: f64,
    pub transient_s: f64,
    pub ac_s: f64,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct Markers {
    pub circuit_s: Option<f64>,
    pub doing_analysis_s: Vec<f64>,
    pub transient_start_s: Option<f64>,
    pub data_rows_s: Vec<f64>,
}

#[derive(Serialize)]
pub struct LogReport {
    pub error_lines: Vec<String>,
    pub warning_lines: usize,
    pub stderr: String,
}
