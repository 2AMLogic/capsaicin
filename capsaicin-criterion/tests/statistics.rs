use capsaicin_criterion::statistics::{saved, summarize, table, Sample, Statistic, Summary};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const SAMPLE: &str =
    r#"{"sampling_mode":"Linear","iters":[1.0,2.0,4.0,8.0],"times":[100.0,240.0,400.0,1000.0]}"#;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-criterion-test-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, contents: &str) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
    path.to_path_buf()
}

fn age(path: &Path, before: SystemTime) {
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(before)
        .unwrap();
}

fn rows(dir: &Path) -> Vec<Statistic> {
    saved(dir, SystemTime::now() - Duration::from_secs(60)).unwrap()
}

#[test]
fn a_sample_is_per_iteration_time_in_nanoseconds() {
    let sample = Sample::parse(SAMPLE).unwrap();
    assert_eq!(sample.sampling_mode, "Linear");
    assert_eq!(sample.per_iteration(), [100.0, 120.0, 100.0, 125.0]);
}

#[test]
fn a_flat_sample_is_one_iteration_per_point() {
    let sample =
        Sample::parse(r#"{"sampling_mode":"Flat","iters":[1.0,1.0,1.0],"times":[5.0,7.0,6.0]}"#)
            .unwrap();
    assert_eq!(sample.per_iteration(), [5.0, 7.0, 6.0]);
}

#[test]
fn text_that_is_not_a_sample_is_an_error() {
    assert!(Sample::parse("{}").is_err());
    assert!(Sample::parse("not json").is_err());
    assert!(
        Sample::parse(r#"{"sampling_mode":"Linear","iters":[1.0],"times":[1.0,2.0]}"#).is_err()
    );
}

#[test]
fn the_summary_is_the_median_with_the_minimum_and_maximum() {
    assert_eq!(
        summarize(&[125.0, 100.0, 120.0, 100.0]),
        Some(Summary {
            median: 110.0,
            min: 100.0,
            max: 125.0,
            samples: 4,
        })
    );
    assert_eq!(
        summarize(&[3.0, 1.0, 2.0]),
        Some(Summary {
            median: 2.0,
            min: 1.0,
            max: 3.0,
            samples: 3,
        })
    );
    assert_eq!(summarize(&[]), None);
}

#[test]
fn saved_reads_what_criterion_wrote_since_the_run_started() {
    let dir = scratch("saved");
    let start = SystemTime::now() - Duration::from_secs(1);
    write(&dir.join("solver/lu/1000/base/sample.json"), SAMPLE);
    write(&dir.join("solver/lu/1000/new/sample.json"), SAMPLE);
    write(&dir.join("solver/lu/1000/base/estimates.json"), "{}");
    write(&dir.join("a_first/base/sample.json"), SAMPLE);
    write(&dir.join("a_first/after/base/sample.json"), SAMPLE);
    age(
        &write(&dir.join("stale/base/sample.json"), SAMPLE),
        start - Duration::from_secs(1),
    );
    write(&dir.join("report/index.html"), "");

    let rows = saved(&dir, start).unwrap();
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["a_first", "a_first/after", "solver/lu/1000"]);
    assert!(rows.iter().all(|row| row.summary.samples == 4), "{rows:?}");
}

#[test]
fn saved_on_a_directory_criterion_never_wrote_is_empty() {
    assert!(rows(&scratch("empty")).is_empty());
}

#[test]
fn the_table_gives_each_benchmark_its_median_minimum_and_maximum() {
    let rows = vec![Statistic {
        id: "solver/lu/1000".to_owned(),
        sampling_mode: "Linear".to_owned(),
        summary: summarize(&[125.0, 100.0, 120.0, 100.0]).unwrap(),
    }];
    let text = table(&rows);
    let line = text
        .lines()
        .find(|line| line.contains("solver/lu/1000"))
        .unwrap_or_else(|| panic!("no row in:\n{text}"));
    for expected in ["110 ns", "100 ns", "125 ns", "4"] {
        assert!(line.contains(expected), "no {expected} in {line}");
    }
    assert!(text.contains("median") && text.contains("minimum") && text.contains("maximum"));
}

#[test]
fn the_table_says_when_nothing_was_saved() {
    assert!(table(&[]).contains("no samples were saved"));
}

#[test]
fn a_named_baseline_saved_beside_an_older_default_is_read() {
    let dir = scratch("named");
    let start = SystemTime::now() - Duration::from_secs(1);
    let old = r#"{"sampling_mode":"Linear","iters":[1.0],"times":[999.0]}"#;
    age(
        &write(&dir.join("dot/base/sample.json"), old),
        start - Duration::from_secs(60),
    );
    // The second run: `new` and the saved baseline are fresh, `base` is not.
    write(&dir.join("dot/new/sample.json"), SAMPLE);
    write(&dir.join("dot/revised/sample.json"), SAMPLE);

    let rows = saved(&dir, start).unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].id, "dot");
    assert_eq!(rows[0].summary.samples, 4);
    assert_eq!(rows[0].summary.max, 125.0);
}

#[test]
fn a_baseline_saved_without_new_is_read_when_it_is_the_only_fresh_sample() {
    let dir = scratch("revised-only");
    let start = SystemTime::now() - Duration::from_secs(1);
    let old = r#"{"sampling_mode":"Linear","iters":[1.0],"times":[999.0]}"#;
    age(
        &write(&dir.join("dot/base/sample.json"), old),
        start - Duration::from_secs(60),
    );
    write(&dir.join("dot/revised/sample.json"), SAMPLE);
    let rows = saved(&dir, start).unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].summary.max, 125.0);
}

#[test]
fn a_benchmark_and_the_benchmarks_filed_beneath_it_each_get_a_row() {
    // `bench_function("solver")` and `bench_with_input(BenchmarkId::new("solver", 64))`
    // in one run: criterion writes `solver/new` and `solver/64/new`.
    let dir = scratch("parent-and-child");
    write(&dir.join("solver/new/sample.json"), SAMPLE);
    write(&dir.join("solver/base/sample.json"), SAMPLE);
    write(&dir.join("solver/64/new/sample.json"), SAMPLE);
    write(&dir.join("solver/64/base/sample.json"), SAMPLE);
    write(&dir.join("solver/report/index.html"), "");
    let ids: Vec<String> = rows(&dir).into_iter().map(|row| row.id).collect();
    assert_eq!(ids, ["solver", "solver/64"]);
}

#[test]
fn a_benchmark_named_report_gets_a_row_beside_criterions_report_directories() {
    let dir = scratch("named-report");
    write(&dir.join("solver/new/sample.json"), SAMPLE);
    write(&dir.join("solver/64/new/sample.json"), SAMPLE);
    write(&dir.join("report/new/sample.json"), SAMPLE);
    write(&dir.join("report/index.html"), "");
    write(&dir.join("solver/report/index.html"), "");
    let ids: Vec<String> = rows(&dir).into_iter().map(|row| row.id).collect();
    assert_eq!(ids, ["report", "solver", "solver/64"]);
}
