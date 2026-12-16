use capsaicin_criterion::record::{Command, Environment, Subject};
use capsaicin_criterion::reference::Reference;
use capsaicin_criterion::{host::Hardware, measured};
use criterion::Criterion;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-criterion-test-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn subject() -> Subject<'static> {
    Subject {
        circuit: "none",
        timed: "nothing",
        threads: "1",
    }
}

fn environment() -> Environment {
    Environment {
        hardware: Hardware::default(),
        available_cpus: None,
        platform: "test".to_owned(),
        commit: None,
        dirty: None,
        rustc: None,
        target_features: Vec::new(),
        reference: Reference::Unresolved {
            why: "a test".to_owned(),
        },
        command: Command {
            environment: Vec::new(),
            line: "cargo bench".to_owned(),
            caveat: None,
        },
        date: "2026-12-15".to_owned(),
    }
}

#[test]
fn measured_runs_the_benchmarks_and_reports_their_samples() {
    let dir = scratch("measured");
    let criterion = Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_millis(1))
        .measurement_time(Duration::from_millis(10));
    let mut ran = 0;
    let started = SystemTime::now();
    measured(
        criterion,
        &dir,
        started,
        subject(),
        &environment(),
        |criterion| {
            ran += 1;
            criterion.bench_function("placeholder", |bencher| {
                bencher.iter(|| black_box(1u64) + 1)
            });
        },
    );
    assert_eq!(ran, 1);
    let rows = capsaicin_criterion::statistics::saved(&dir, started).unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].id, "placeholder");
    assert_eq!(rows[0].summary.samples, 10);
    assert!(rows[0].summary.min <= rows[0].summary.median);
    assert!(rows[0].summary.median <= rows[0].summary.max);
    assert!(rows[0].summary.min > 0.0);
}
