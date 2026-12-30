use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::accounting::{self, Accounting, Log, Marker};
use crate::cli::Options;
use crate::host;
use crate::oracle::{self, Oracle};
use crate::phases::{self, External, Phases};
use crate::procfs;
use crate::report::{
    AnalysisSplit, Breakdown, Checks, Counts, Deck, Fallback, FirstRun, Host, IntervalReport,
    LogReport, Markers, OracleReport, ParseSplit, PhasesReport, Report, RunReport, SamplingReport,
    Split, Tool,
};
use crate::runner::{self, Run};

pub const SAMPLE_PERIOD: Duration = Duration::from_millis(1);
const STDERR_EXCERPT_CHARS: usize = 2048;
const STDIO_BUFFER_BYTES: usize = 4096;
const LARGE_TRANSIENT_TABLE_BYTES: usize = 65536;
const LOADED_HOST_CPU_UTILIZATION: f64 = 0.9;
const LOADED_HOST_MINIMUM_WALL_S: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Failed,
    NoAccounting,
    VersionMismatch,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Failed => "failed",
            Status::NoAccounting => "no-accounting",
            Status::VersionMismatch => "version-mismatch",
        }
    }
}

#[derive(Debug)]
pub enum SetupError {
    DeckNotFound(PathBuf),
    DeckUnreadable(PathBuf, io::Error),
    OracleNotFound(String),
    OracleUnusable(PathBuf, io::Error),
    WorkingDirectory(PathBuf, io::Error),
    Spawn(PathBuf, io::Error),
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetupError::DeckNotFound(path) => write!(f, "deck not found: {}", path.display()),
            SetupError::DeckUnreadable(path, error) => {
                write!(f, "cannot read deck {}: {error}", path.display())
            }
            SetupError::OracleNotFound(name) => write!(
                f,
                "ngspice not found: {name} is not an executable file and is not on PATH"
            ),
            SetupError::OracleUnusable(path, error) => {
                write!(f, "cannot run ngspice at {}: {error}", path.display())
            }
            SetupError::WorkingDirectory(path, error) => write!(
                f,
                "cannot use working directory {}: {error}",
                path.display()
            ),
            SetupError::Spawn(path, error) => {
                write!(f, "cannot start ngspice at {}: {error}", path.display())
            }
        }
    }
}

pub struct Profiled {
    pub report: Report,
    pub status: Status,
    pub coverage_ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub fn exit_code(profiled: &Profiled) -> i32 {
    match profiled.status {
        Status::Ok if profiled.coverage_ok => 0,
        Status::Ok => 4,
        Status::VersionMismatch => 5,
        Status::Failed | Status::NoAccounting => 3,
    }
}

fn execute(
    oracle: &Path,
    args: &[OsString],
    deck: &Path,
    cwd: &Path,
    env: &BTreeMap<String, String>,
) -> Result<Run, SetupError> {
    let mut command = Command::new(oracle);
    command.args(args).arg(deck).current_dir(cwd).envs(env);
    runner::run(&mut command, SAMPLE_PERIOD)
        .map_err(|error| SetupError::Spawn(oracle.to_path_buf(), error))
}

/// Whether every error the plain run printed is ngspice's note that an
/// analysis had no data to save, which is what a batch run without a raw
/// file prints for a sweep nothing asks for. Any other error (a `.print`
/// naming an analysis that did not run, a failed model load) is a broken
/// deck, and a rerun would hide it.
fn only_unsaved_analyses(stdout: &Log, stderr: &Log) -> bool {
    stdout
        .error_lines
        .iter()
        .chain(&stderr.error_lines)
        .all(|line| line.contains("no data saved for") && line.contains("analysis not run"))
}

/// Why a plain batch run is not the measurement, when the deck has to run
/// again with `-r /dev/null`.
fn rerun_reason(stdout: &Log, stderr: &Log, exited_cleanly: bool) -> Option<&'static str> {
    let has = |marker| stdout.has(marker) || stderr.has(marker);
    if has(Marker::ParseError) {
        None
    } else if has(Marker::NoSimulations) {
        Some("no-simulations")
    } else if has(Marker::ControlSection) {
        Some("control-section")
    } else if !exited_cleanly && has(Marker::Circuit) && only_unsaved_analyses(stdout, stderr) {
        Some("nonzero-exit")
    } else if exited_cleanly && has(Marker::Circuit) && has(Marker::DoingAnalysis) {
        Some("no-accounting")
    } else {
        None
    }
}

fn spiceinit_source(options: &Options, cwd: &Path) -> &'static str {
    if options.no_spiceinit {
        "ignored"
    } else if cwd.join(".spiceinit").is_file() {
        "cwd"
    } else if std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".spiceinit").is_file())
        .unwrap_or(false)
    {
        "home"
    } else {
        "none"
    }
}

fn excerpt(text: &str) -> String {
    let mut excerpt: String = text.chars().take(STDERR_EXCERPT_CHARS).collect();
    if excerpt.len() < text.len() {
        excerpt.push_str("...");
    }
    excerpt
}

fn split(total: f64, transient: f64, ac: f64) -> Split {
    Split {
        total_s: total,
        transient_s: Some(transient),
        ac_s: Some(ac),
        dc_op_s: Some(total - transient - ac),
    }
}

fn breakdown(acct: &Accounting, phases: &Phases) -> Breakdown {
    let pre_transient = acct.total_analysis_s - acct.transient_analysis_s - acct.ac_analysis_s;
    Breakdown {
        parse: ParseSplit {
            total_s: phases.parse,
            loading_s: acct.netlist_loading_s,
            prep_s: acct.netlist_prep_s,
            parsing_s_inside_prep: acct.netlist_parsing_s,
        },
        analysis: AnalysisSplit {
            total_s: acct.total_analysis_s,
            pre_transient_s: pre_transient,
            transient_s: acct.transient_analysis_s,
            ac_s: acct.ac_analysis_s,
        },
        load: split(acct.matrix_load_s, acct.transient_load_s, acct.ac_load_s),
        sync: split(acct.matrix_sync_s, acct.transient_sync_s, acct.ac_sync_s),
        reorder: Split {
            total_s: acct.matrix_reorder_s,
            transient_s: None,
            ac_s: None,
            dc_op_s: None,
        },
        factor: split(
            acct.matrix_factor_s,
            acct.transient_factor_s,
            acct.ac_factor_s,
        ),
        solve: split(acct.matrix_solve_s, acct.transient_solve_s, acct.ac_solve_s),
        truncation: Split {
            total_s: acct.transient_trunc_s,
            transient_s: Some(acct.transient_trunc_s),
            ac_s: None,
            dc_op_s: None,
        },
    }
}

fn counts(acct: &Accounting, data_rows: Vec<u64>) -> Counts {
    Counts {
        total_iterations: acct.total_iterations,
        transient_iterations: acct.transient_iterations,
        transient_last_point_iterations: acct.transient_last_point_iterations,
        equations: acct.equations,
        original_nonzeros: acct.original_nonzeros,
        fillin_nonzeros: acct.fillin_nonzeros,
        total_nonzeros: acct.total_nonzeros,
        transient_timepoints: acct.transient_timepoints,
        accepted_timepoints: acct.accepted_timepoints,
        rejected_timepoints: acct.rejected_timepoints,
        deck_lines: acct.deck_lines,
        data_rows,
    }
}

fn time_at(run: &Run, span: (usize, usize)) -> Option<f64> {
    run.stdout_time_at(span.1)
}

fn markers(run: &Run, log: &Log) -> Markers {
    Markers {
        circuit_s: log
            .spans(Marker::Circuit)
            .next()
            .and_then(|span| time_at(run, span)),
        doing_analysis_s: log
            .spans(Marker::DoingAnalysis)
            .filter_map(|span| time_at(run, span))
            .collect(),
        transient_start_s: log
            .spans(Marker::TransientStart)
            .next()
            .and_then(|span| time_at(run, span)),
        data_rows_s: log
            .spans(Marker::DataRow(0))
            .filter_map(|span| time_at(run, span))
            .collect(),
    }
}

/// The byte range of the transient marker that bounds the analysis: the only
/// one in a log of a deck without a `.control` section.
fn transient_span(log: &Log, control_section: bool) -> Option<(usize, usize)> {
    let mut spans = log.spans(Marker::TransientStart);
    match (control_section, spans.next(), spans.next()) {
        (false, Some(span), None) => Some(span),
        _ => None,
    }
}

fn transient_end_check(
    run: &Run,
    log: &Log,
    transient: Option<(usize, usize)>,
    acct: &Accounting,
    transient_start_s: Option<f64>,
) -> Option<Checks> {
    let (marker_offset, _) = transient?;
    let start = transient_start_s?;
    let rows = log
        .spans(Marker::DataRow(0))
        .rev()
        .find(|(start, _)| *start > marker_offset)?;
    if run.stdout.len() - rows.1 < STDIO_BUFFER_BYTES {
        return None;
    }
    let transient_end_predicted_s = start + acct.transient_analysis_s + acct.ac_analysis_s;
    let transient_end_observed_s = time_at(run, rows)?;
    Some(Checks {
        transient_end_predicted_s,
        transient_end_observed_s,
        difference_s: transient_end_observed_s - transient_end_predicted_s,
    })
}

fn rows_around(log: &Log, transient: Option<(usize, usize)>) -> (usize, usize) {
    let Some((boundary, _)) = transient else {
        return (0, 0);
    };
    let before = log
        .spans(Marker::DataRow(0))
        .filter(|(start, _)| *start < boundary)
        .count();
    (before, log.count(Marker::DataRow(0)) - before)
}

fn transient_table_bytes(log: &Log, transient: Option<(usize, usize)>) -> Option<usize> {
    let (_, table_start) = transient?;
    let (table_end, _) = log
        .spans(Marker::DataRow(0))
        .find(|(start, _)| *start > table_start)?;
    Some(table_end - table_start)
}

fn extra_notes(
    report: &Report,
    acct: Option<&Accounting>,
    transient_table: Option<usize>,
) -> Vec<String> {
    let mut notes = Vec::new();
    if let Some(fallback) = &report.fallback {
        notes.push(format!(
            "rerun with -r /dev/null after the plain batch run ({}): in this mode ngspice ignores .print, .plot and .fourier lines, cannot evaluate .measure, and packs a raw file whose time is counted in `output`",
            fallback.reason
        ));
        if fallback.reason == "nonzero-exit" {
            notes.push(format!(
                "the plain batch run exited with code {} after it printed an accounting block: without a raw file, batch mode skips every analysis whose data nothing prints, so that block described the operating point alone; the phases are the rerun's",
                fallback.first_run.exit_code.map(|c| c.to_string()).unwrap_or_else(|| "a signal".to_owned())
            ));
        }
    }
    if let Some(run_report) = &report.run {
        if run_report.wall_s > LOADED_HOST_MINIMUM_WALL_S
            && run_report.cpu_utilization < LOADED_HOST_CPU_UTILIZATION
        {
            notes.push(format!(
                "the oracle used only {:.0}% of a CPU over its wall time: the host was loaded, and ngspice's timers are wall-clock, so the time it spent waiting is charged to whatever phase was running",
                run_report.cpu_utilization * 100.0
            ));
        }
        if run_report.peak_threads > 1 {
            notes.push(format!(
                "the oracle ran up to {} threads at once (its OpenMP pool for BSIM3 and BSIM4 loads); its timers are wall-clock, so each phase is elapsed time and a `cpu_utilization` above 1 shows the parallel part",
                run_report.peak_threads
            ));
        }
        if run_report.samples == 0 {
            notes.push(
                "no process samples were taken: the run was shorter than the sampling period"
                    .to_owned(),
            );
        }
    }
    if report.spiceinit == "home" {
        notes.push(
            "a .spiceinit from the home directory was loaded: its settings are part of this run"
                .to_owned(),
        );
    }
    if let Some(bytes) = transient_table.filter(|bytes| *bytes > LARGE_TRANSIENT_TABLE_BYTES) {
        notes.push(format!(
            "the initial transient solution table is about {bytes} bytes; with accounting enabled ngspice prints it before the transient starts, and that printing is counted in `setup`"
        ));
    }
    if let Some(acct) = acct {
        if acct.netlist_parsing_s > acct.netlist_prep_s + 1e-6 {
            notes.push(
                "the netlist parsing timer exceeds the preparation timer that should contain it; the two were added as if disjoint".to_owned(),
            );
        }
    }
    notes
}

pub fn profile(options: &Options) -> Result<Profiled, SetupError> {
    let deck_path = &options.deck;
    if !deck_path.is_file() {
        return Err(SetupError::DeckNotFound(deck_path.clone()));
    }
    let deck_bytes = std::fs::read(deck_path)
        .map_err(|error| SetupError::DeckUnreadable(deck_path.clone(), error))?;
    let deck_sha256 = oracle::sha256_file(deck_path)
        .map_err(|error| SetupError::DeckUnreadable(deck_path.clone(), error))?;
    let deck_absolute = std::fs::canonicalize(deck_path)
        .map_err(|error| SetupError::DeckUnreadable(deck_path.clone(), error))?;
    let oracle_path = oracle::locate(options.ngspice.as_deref()).ok_or_else(|| {
        SetupError::OracleNotFound(
            options
                .ngspice
                .clone()
                .unwrap_or_else(|| "ngspice".to_owned()),
        )
    })?;
    let oracle: Oracle = oracle::probe(&oracle_path)
        .map_err(|error| SetupError::OracleUnusable(oracle_path.clone(), error))?;
    let cwd = options
        .cwd
        .clone()
        .or_else(|| deck_absolute.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::fs::canonicalize(&cwd)
        .map_err(|error| SetupError::WorkingDirectory(cwd.clone(), error))?;
    let spiceinit = spiceinit_source(options, &cwd);

    let mut report = Report {
        schema_version: 1,
        tool: Tool {
            name: "capsaicin-profile".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        status: Status::Ok.as_str().to_owned(),
        deck: Deck {
            path: deck_path.to_string_lossy().into_owned(),
            sha256: deck_sha256,
            bytes: deck_bytes.len() as u64,
        },
        oracle: OracleReport {
            path: oracle.path.to_string_lossy().into_owned(),
            version: oracle.version.clone(),
            creation_date: oracle.creation_date.clone(),
            executable_sha256: oracle.executable_sha256.clone(),
            solver: None,
            banner: oracle.banner.clone(),
        },
        command: Vec::new(),
        cwd: cwd.to_string_lossy().into_owned(),
        spiceinit: spiceinit.to_owned(),
        mode: String::new(),
        control_section: false,
        fallback: None,
        host: Host {
            cpu: host::cpu_model(),
            logical_cpus: host::logical_cpus(),
            kernel: procfs::kernel_release(),
        },
        run: None,
        sampling: None,
        phases: None,
        phase_sum_s: None,
        coverage: None,
        coverage_within_5_percent: None,
        breakdown: None,
        counts: None,
        ngspice_accounting: None,
        markers_s: None,
        checks: None,
        log: LogReport {
            error_lines: Vec::new(),
            warning_lines: 0,
            stderr: String::new(),
        },
        notes: Vec::new(),
    };

    if let Some(expected) = &options.expect_version {
        if !oracle.matches(expected) {
            report.status = Status::VersionMismatch.as_str().to_owned();
            report.notes.push(format!(
                "the oracle reports version {} which does not contain the expected {expected:?}",
                oracle.version
            ));
            return Ok(Profiled {
                report,
                status: Status::VersionMismatch,
                coverage_ok: false,
                stdout: Vec::new(),
                stderr: Vec::new(),
            });
        }
    }

    let mut args: Vec<OsString> = vec!["-b".into(), "-D".into(), "acct".into()];
    if options.no_spiceinit {
        args.push("-n".into());
    }
    let first = execute(&oracle_path, &args, &deck_absolute, &cwd, &options.env)?;
    let first_stdout = accounting::scan(&first.stdout_text());
    let first_stderr = accounting::scan(&first.stderr_text());
    let first_control_section = first_stdout.has(Marker::ControlSection);

    let (run, log, stderr_log, mode, fallback) = match first_stdout.accounting {
        Some(_) if first.exit.success() => (first, first_stdout, first_stderr, "batch", None),
        _ => match rerun_reason(&first_stdout, &first_stderr, first.exit.success()) {
            None => (first, first_stdout, first_stderr, "batch", None),
            Some(reason) => {
                let first_run = FirstRun {
                    exit_code: first.exit.code,
                    wall_s: first.wall_s,
                };
                args.extend([OsString::from("-r"), OsString::from("/dev/null")]);
                let second = execute(&oracle_path, &args, &deck_absolute, &cwd, &options.env)?;
                let second_stdout = accounting::scan(&second.stdout_text());
                let second_stderr = accounting::scan(&second.stderr_text());
                (
                    second,
                    second_stdout,
                    second_stderr,
                    "rawfile-fallback",
                    Some(Fallback {
                        reason: reason.to_owned(),
                        first_run,
                    }),
                )
            }
        },
    };

    report.control_section = first_control_section || log.has(Marker::ControlSection);
    report.mode = mode.to_owned();
    report.fallback = fallback;
    report.command = std::iter::once(oracle_path.to_string_lossy().into_owned())
        .chain(args.iter().map(|arg| arg.to_string_lossy().into_owned()))
        .chain(std::iter::once(
            deck_absolute.to_string_lossy().into_owned(),
        ))
        .collect();

    report.log = LogReport {
        error_lines: [log.error_lines.clone(), stderr_log.error_lines].concat(),
        warning_lines: log.warning_count + stderr_log.warning_count,
        stderr: excerpt(&run.stderr_text()),
    };

    let acct = log.accounting.as_ref();
    let status = match (acct, run.exit.success()) {
        (Some(_), true) => Status::Ok,
        (Some(_), false) => Status::Failed,
        (None, true) => Status::NoAccounting,
        (None, false) => Status::Failed,
    };
    report.status = status.as_str().to_owned();
    report.run = Some(RunReport {
        wall_s: run.wall_s,
        ngspice_elapsed_s: acct.map(|acct| acct.elapsed_s),
        cpu_user_s: run.rusage.user_s,
        cpu_sys_s: run.rusage.sys_s,
        cpu_utilization: if run.wall_s > 0.0 {
            (run.rusage.user_s + run.rusage.sys_s) / run.wall_s
        } else {
            0.0
        },
        exit_code: run.exit.code,
        signal: run.exit.signal,
        peak_threads: run.sampler.peak_threads,
        peak_rss_kb: run.rusage.max_rss_kb.max(run.sampler.peak_rss_kb),
        minor_page_faults: run.rusage.minor_faults,
        major_page_faults: run.rusage.major_faults,
        voluntary_context_switches: run.rusage.voluntary_switches,
        involuntary_context_switches: run.rusage.involuntary_switches,
        bytes_read: run.sampler.bytes_read,
        bytes_written: run.sampler.bytes_written,
        stdout_bytes: run.stdout.len() as u64,
        on_cpu_fraction: run.sampler.on_cpu_fraction(),
        samples: run.sampler.samples,
    });
    report.oracle.solver = log.solver_name().map(str::to_owned);

    let coverage_ok;
    if let Some(acct) = acct {
        let transient = transient_span(&log, report.control_section);
        let transient_start_s = transient.and_then(|span| time_at(&run, span));
        let (rows_before_transient, rows_after_transient) = rows_around(&log, transient);
        let ac_present = acct.ac_analysis_s > 0.0
            || acct.ac_load_s > 0.0
            || acct.ac_factor_s > 0.0
            || acct.ac_solve_s > 0.0;
        let external = External {
            wall_s: run.wall_s,
            transient_start_s,
            control_section: report.control_section,
            ac_present,
            rows_before_transient,
            rows_after_transient,
        };
        let phases = phases::derive(acct, &external);
        let mut notes: Vec<String> = phases.notes.iter().map(|note| note.text()).collect();
        if transient.is_none() && log.count(Marker::TransientStart) > 1 {
            notes.push(format!(
                "{} transient analyses ran; their marker cannot place a single analysis, so start-up and output are in `other`",
                log.count(Marker::TransientStart)
            ));
        }
        notes.extend(extra_notes(
            &report,
            Some(acct),
            transient_table_bytes(&log, transient),
        ));

        let coverage = phases.coverage(run.wall_s);
        coverage_ok = phases.within_tolerance(run.wall_s, 1.0 - options.min_coverage);
        let tick_s = procfs::ticks_to_seconds(1);
        report.sampling = Some(SamplingReport {
            period_ms: run.sample_period_ms(),
            transient: transient_start_s
                .and_then(|start_s| {
                    run.interval(
                        start_s,
                        start_s + acct.transient_analysis_s + acct.ac_analysis_s,
                        tick_s,
                    )
                })
                .map(|interval| IntervalReport {
                    start_s: interval.start_s,
                    end_s: interval.end_s,
                    before_s: interval.before_s,
                    after_s: interval.after_s,
                    cpu_s: interval.cpu_s,
                    cpu_clock: interval.cpu_clock.to_owned(),
                    samples: interval.samples,
                    on_cpu_fraction: interval.on_cpu_fraction,
                    written_before_bytes: interval.written_before_bytes,
                    written_inside_bytes: interval.written_inside_bytes,
                }),
        });
        report.phases = Some(PhasesReport {
            parse: phases.parse,
            setup: phases.setup,
            load: phases.load,
            sync: phases.sync,
            reorder: phases.reorder,
            factor: phases.factor,
            solve: phases.solve,
            truncation: phases.truncation,
            analysis_other: phases.analysis_other,
            output: phases.output,
            other: phases.other,
        });
        report.phase_sum_s = Some(phases.sum());
        report.coverage = Some(coverage);
        report.coverage_within_5_percent = Some(phases.within_tolerance(run.wall_s, 0.05));
        report.breakdown = Some(breakdown(acct, &phases));
        report.counts = Some(counts(acct, log.data_rows()));
        report.ngspice_accounting = Some(acct.raw.clone());
        report.markers_s = Some(markers(&run, &log));
        report.checks = transient_end_check(&run, &log, transient, acct, transient_start_s);
        report.notes = notes;
    } else {
        let extra = extra_notes(&report, None, None);
        report.notes = extra;
        coverage_ok = false;
    }

    Ok(Profiled {
        report,
        status,
        coverage_ok,
        stdout: run.stdout.clone(),
        stderr: run.stderr.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "Initial Transient Solution\n";
    const ROWS: &str = "No. of Data Rows : 3\n";

    #[test]
    fn only_a_unique_transient_marker_bounds_the_analysis() {
        let one = accounting::scan(&[ROWS, START, "table\n", ROWS].concat());
        let span = (ROWS.len(), ROWS.len() + START.len());
        assert_eq!(transient_span(&one, false), Some(span));
        assert_eq!(transient_span(&one, true), None);
        assert_eq!(rows_around(&one, Some(span)), (1, 1));
        assert_eq!(
            transient_table_bytes(&one, Some(span)),
            Some("table\n".len())
        );

        for text in [ROWS.to_owned(), [START, ROWS, START].concat()] {
            let log = accounting::scan(&text);
            assert_eq!(transient_span(&log, false), None, "{text:?}");
            assert_eq!(rows_around(&log, None), (0, 0));
            assert_eq!(transient_table_bytes(&log, None), None);
        }
    }
}
