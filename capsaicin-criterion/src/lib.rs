//! The criterion harness behind `docs/benchmarks.md`.
//!
//! Every benchmark in the workspace runs through [`run`]. It prints the
//! record the protocol requires before criterion prints a number, and the
//! median, minimum and maximum of each benchmark's samples after it, so a
//! transcript carries the eight fields by construction. A field the host
//! cannot answer prints as unknown or unresolved, never as a guess: a run
//! whose reference is unresolved is not published.
//!
//! [`Subject`] is the part only the benchmark's author knows. [`probe`]
//! reads the rest from the host, the checkout and the pinned oracle.
//!
//! A bench target sets `harness = false` and its `main` calls [`run`] once.

pub mod format;
pub mod host;
pub mod record;
pub mod reference;
pub mod statistics;
pub mod time;

pub use record::{
    captured_command, cargo_bench_args, command, probe, profile, record, run_environment, Command,
    Environment, Subject,
};
pub use reference::Reference;

use criterion::Criterion;
use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::time::SystemTime;

/// Runs `benches` on a criterion configured from this process's arguments,
/// between the record of the run and the table of its samples. `package` is
/// the cargo package of the crate that holds the bench target, as
/// `env!("CARGO_PKG_NAME")` gives it there, and `bench` is the target's name:
/// the record's reproducing command names both.
pub fn run(package: &str, bench: &str, subject: Subject<'_>, benches: impl FnOnce(&mut Criterion)) {
    let started = SystemTime::now();
    let environment = probe(package, bench);
    let criterion = Criterion::default().configure_from_args();
    measured(
        criterion,
        &criterion_directory(),
        started,
        subject,
        &environment,
        benches,
    );
}

/// Prints the record, runs `benches` on `criterion` with its samples under
/// `directory`, then prints the table of every sample written since `started`.
pub fn measured(
    criterion: Criterion,
    directory: &Path,
    started: SystemTime,
    subject: Subject<'_>,
    environment: &Environment,
    benches: impl FnOnce(&mut Criterion),
) {
    println!("{}", record(&subject, environment));
    let mut criterion = criterion.output_directory(directory);
    benches(&mut criterion);
    criterion.final_summary();
    match statistics::saved(directory, started) {
        Ok(rows) => println!("{}", statistics::table(&rows)),
        Err(error) => eprintln!(
            "capsaicin-criterion: cannot read criterion's samples under {}: {error}",
            directory.display()
        ),
    }
}

/// Where criterion keeps its samples, as criterion resolves it: the
/// `criterion` directory of cargo's target directory, or `$CRITERION_HOME`
/// where that is set.
pub fn criterion_directory() -> PathBuf {
    if let Some(home) = std::env::var_os("CRITERION_HOME") {
        return PathBuf::from(home);
    }
    target_directory().join("criterion")
}

fn target_directory() -> PathBuf {
    if let Some(target) = std::env::var_os("CARGO_TARGET_DIR") {
        return PathBuf::from(target);
    }
    cargo_target_directory().unwrap_or_else(|| PathBuf::from("target"))
}

fn cargo_target_directory() -> Option<PathBuf> {
    #[derive(serde::Deserialize)]
    struct Metadata {
        target_directory: PathBuf,
    }
    let output = Process::new(std::env::var_os("CARGO")?)
        .args(["metadata", "--format-version", "1"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let metadata: Metadata = serde_json::from_slice(&output.stdout).ok()?;
    Some(metadata.target_directory)
}
