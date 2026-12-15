//! One measurement: derive the decks, run the arrangements, write the report.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use capsaicin_profile::oracle::sha256_file;

use crate::deck::{self, DriverEntry};
use crate::host::Host;
use crate::job;
use crate::oracle::Oracle;
use crate::report::{ArrangementReport, Circuit, Library, Report, Tool, Versions};
use crate::run::{self, Options};

/// Which arrangements to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrangements {
    Processes,
    Loop,
    Both,
}

/// What to measure.
#[derive(Debug, Clone)]
pub struct Request {
    pub deck: PathBuf,
    pub job: PathBuf,
    /// The swept library, in place of the path on the deck's `.lib` line.
    pub library: Option<PathBuf>,
    /// The circuit's name in the report; the deck's file stem by default.
    pub name: Option<String>,
    pub arrangements: Arrangements,
    pub workers: usize,
    pub repeats: usize,
    pub oracle: Oracle,
    /// Where the derived decks go; a temporary directory by default.
    pub work_dir: Option<PathBuf>,
    /// Keep the work directory after the run.
    pub keep: bool,
}

/// A finished measurement.
pub struct Measured {
    pub report: Report,
    pub work_dir: PathBuf,
}

/// The exit codes of `capsaicin-bench run`.
pub const EXIT_FAILED_VARIANT: i32 = 3;
pub const EXIT_DISAGREEMENT: i32 = 4;

pub fn run(request: &Request) -> Result<Measured, String> {
    let deck_text = fs::read_to_string(&request.deck)
        .map_err(|error| format!("cannot read the deck {}: {error}", request.deck.display()))?;
    let deck_dir = request
        .deck
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let job_text = fs::read_to_string(&request.job)
        .map_err(|error| format!("cannot read the job {}: {error}", request.job.display()))?;
    let job =
        job::parse(&job_text).map_err(|error| format!("{}: {error}", request.job.display()))?;
    let mut hooks = deck::hooks(&deck_text, &job)
        .map_err(|error| format!("{}: {error}", request.deck.display()))?;
    if let (Some(library), Some((path, _))) = (&request.library, hooks.lib.as_mut()) {
        let library = if library.is_absolute() {
            library.clone()
        } else {
            std::env::current_dir().unwrap_or_default().join(library)
        };
        *path = library.to_string_lossy().into_owned();
    }
    let variants = job.variants();
    let measures = hooks.measures.len();

    let work_dir = match &request.work_dir {
        Some(dir) => dir.clone(),
        None => {
            static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let unique = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            std::env::temp_dir().join(format!("capsaicin-bench-{}-{unique}", std::process::id()))
        }
    };
    fs::create_dir_all(&work_dir)
        .map_err(|error| format!("cannot create {}: {error}", work_dir.display()))?;

    // One body per distinct text: the samples of a Monte Carlo share theirs.
    let mut body_paths: HashMap<String, PathBuf> = HashMap::new();
    let mut process_decks = Vec::with_capacity(variants.len());
    let mut entries = Vec::with_capacity(variants.len());
    let mut previous: Option<String> = None;
    for variant in &variants {
        let text = deck::body(&deck_text, &hooks, variant, &deck_dir);
        let path = match body_paths.get(&text) {
            Some(path) => path.clone(),
            None => {
                let path = work_dir.join(format!("v{}.cir", variant.id));
                fs::write(&path, &text)
                    .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
                body_paths.insert(text.clone(), path.clone());
                path
            }
        };
        let process_deck = deck::process_deck(&text, &hooks, variant);
        let process_path = work_dir.join(format!("p{}.cir", variant.id));
        fs::write(&process_path, process_deck)
            .map_err(|error| format!("cannot write {}: {error}", process_path.display()))?;
        process_decks.push((variant.id, process_path));
        let same_body = previous.as_ref() == Some(&text);
        entries.push(if same_body {
            DriverEntry::Reset {
                variant: variant.clone(),
            }
        } else {
            DriverEntry::Source {
                variant: variant.clone(),
                path,
            }
        });
        previous = Some(text);
    }
    let standalone_path = work_dir.join("standalone.cir");
    let first = variants.first().cloned().unwrap_or_default();
    fs::write(
        &standalone_path,
        deck::body_with_measures(&deck_text, &hooks, &first, &deck_dir, true),
    )
    .map_err(|error| format!("cannot write {}: {error}", standalone_path.display()))?;
    let driver_path = work_dir.join("driver.cir");
    fs::write(&driver_path, deck::driver(&entries, &hooks))
        .map_err(|error| format!("cannot write {}: {error}", driver_path.display()))?;

    let name = request
        .name
        .clone()
        .or_else(|| {
            request
                .deck
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "deck".to_owned());
    let library = hooks.lib.as_ref().and_then(|(path, _)| {
        let path = deck_dir.join(path);
        let text = fs::read_to_string(&path).ok()?;
        let sections: Vec<String> = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix(".lib "))
            .map(|rest| rest.split_whitespace().next().unwrap_or(rest).to_owned())
            .collect();
        Some(Library {
            path: path.to_string_lossy().into_owned(),
            sha256: sha256_file(&path).ok()?,
            sections,
        })
    });
    let circuit = Circuit {
        name,
        deck: request.deck.to_string_lossy().into_owned(),
        deck_sha256: sha256_file(&request.deck)
            .map_err(|error| format!("{}: {error}", request.deck.display()))?,
        library,
        analyses: deck_text
            .lines()
            .filter(|line| {
                let card = line
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                matches!(
                    card.as_str(),
                    ".op" | ".dc" | ".ac" | ".tran" | ".noise" | ".tf" | ".pz"
                )
            })
            .map(str::to_owned)
            .collect(),
        measures: hooks
            .measures
            .iter()
            .map(|measure| measure.command.replacen("meas", ".meas", 1))
            .collect(),
        equations: None,
    };

    let mut host = Host::now();
    let argv: Vec<String> = std::env::args().collect();
    let mut report = Report::new(
        Tool {
            name: "capsaicin-bench".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        circuit,
        &request.job.to_string_lossy(),
        &job,
        host.clone(),
        Versions {
            ngspice: request.oracle.version.clone(),
            ngspice_banner: request.oracle.banner.clone(),
            ngspice_sha256: request.oracle.sha256.clone(),
            configure: request.oracle.configure.clone(),
            pin: request.oracle.pin.clone(),
        },
        crate::report::CommandReport {
            argv,
            cwd: std::env::current_dir()
                .map(|dir| dir.to_string_lossy().into_owned())
                .unwrap_or_default(),
            ngspice_argv: Options::ngspice_argv(
                process_decks
                    .first()
                    .map_or(Path::new("deck"), |(_, path)| path.as_path()),
            ),
        },
        Vec::new(),
    );
    let options = Options {
        ngspice: request.oracle.binary.clone(),
        cwd: deck_dir.clone(),
        workers: request.workers,
        repeats: request.repeats,
    };
    let run_arrangement = request.arrangements != Arrangements::Loop;
    let loop_arrangement = request.arrangements != Arrangements::Processes;
    let outcome_processes = run_arrangement.then(|| {
        run::run_processes(&process_decks, measures, &options)
            .map_err(|error| format!("cannot run the oracle: {error}"))
    });
    let outcome_processes = match outcome_processes {
        Some(Ok(outcome)) => Some(outcome),
        Some(Err(error)) => return Err(error),
        None => None,
    };
    if let Some(outcome) = &outcome_processes {
        report.arrangements.push(ArrangementReport::from_outcome(
            "processes",
            "One ngspice process per variant, all cores busy: `workers` processes run at once, each `-b -n` on its own derived deck, which ends in a control block that seeds, runs and measures the variant.",
            options.workers,
            outcome,
            variants.len(),
        ));
    }
    let outcome_loop = loop_arrangement.then(|| {
        run::run_loop(&driver_path, variants.len(), measures, &options)
            .map_err(|error| format!("cannot run the oracle: {error}"))
    });
    let outcome_loop = match outcome_loop {
        Some(Ok(outcome)) => Some(outcome),
        Some(Err(error)) => return Err(error),
        None => None,
    };
    if let Some(outcome) = &outcome_loop {
        report.arrangements.push(ArrangementReport::from_outcome(
            "loop",
            "One ngspice process driving every variant in its control language: a `source` when the variant's deck differs from the one before it, which reads the library again, and a `setseed` with a `reset` when only the seed changes; then `run` and the measurements.",
            1,
            outcome,
            variants.len(),
        ));
    }
    if let (Some(processes), Some(driven)) = (&outcome_processes, &outcome_loop) {
        report.agreement = Some(crate::report::agreement(processes, driven));
    }
    report.standalone = standalone(&standalone_path, &deck_dir, &options).ok();
    if let Some(split) = &report.standalone {
        report.circuit.equations = split.equations;
    }
    host.finish();
    report.hardware = host;
    if request.keep || request.work_dir.is_some() {
        report
            .notes
            .push(format!("the derived decks are in {}", work_dir.display()));
    } else {
        let _ = fs::remove_dir_all(&work_dir);
    }
    Ok(Measured { report, work_dir })
}

/// The first variant's deck with its `.meas` cards and no control block, once,
/// with the oracle's accounting on: batch mode runs it and prints the split.
fn standalone(deck: &Path, cwd: &Path, options: &Options) -> io::Result<crate::report::Standalone> {
    let started = Instant::now();
    let output = Command::new(&options.ngspice)
        .args(["-b", "-n", "-D", "acct"])
        .arg(deck)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(crate::report::standalone(
        &text,
        started.elapsed().as_secs_f64(),
    ))
}

/// The exit code of a finished measurement: a failed variant first, then a
/// disagreement between the arrangements.
pub fn exit_code(report: &Report) -> i32 {
    if report
        .arrangements
        .iter()
        .any(|arrangement| !arrangement.variants_failed.is_empty())
    {
        EXIT_FAILED_VARIANT
    } else if report
        .agreement
        .as_ref()
        .is_some_and(|agreement| !agreement.agree)
    {
        EXIT_DISAGREEMENT
    } else {
        0
    }
}
