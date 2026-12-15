use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_capsaicin-profile"))
}

fn deck(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/decks")
        .join(name)
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-profile-test-{}-{}",
        std::process::id(),
        tag
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn oracle() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("NGSPICE") {
        return Some(PathBuf::from(path));
    }
    let found = Command::new("ngspice")
        .arg("--version-small")
        .output()
        .is_ok();
    found.then(|| PathBuf::from("ngspice"))
}

fn run(args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", bin().display()))
}

fn run_json(args: &[&str]) -> (i32, Value) {
    let output = run(args);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&output.stdout)
        )
    });
    (output.status.code().unwrap(), json)
}

fn profile(deck_name: &str, extra: &[&str]) -> (i32, Value) {
    let mut args: Vec<String> = vec![deck(deck_name).to_str().unwrap().to_owned()];
    args.extend(extra.iter().map(|s| s.to_string()));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run_json(&args)
}

fn f64_at(json: &Value, pointer: &str) -> f64 {
    json.pointer(pointer)
        .and_then(Value::as_f64)
        .unwrap_or_else(|| panic!("missing number at {pointer}: {json}"))
}

fn i64_at(json: &Value, pointer: &str) -> i64 {
    json.pointer(pointer)
        .and_then(Value::as_i64)
        .unwrap_or_else(|| panic!("missing integer at {pointer}: {json}"))
}

fn str_at(json: &Value, pointer: &str) -> String {
    json.pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing string at {pointer}: {json}"))
        .to_owned()
}

fn assert_partitions_wall_time(json: &Value) {
    let phases = json.get("phases").unwrap();
    let sum: f64 = phases
        .as_object()
        .unwrap()
        .values()
        .filter_map(Value::as_f64)
        .sum();
    let wall = f64_at(json, "/run/wall_s");
    assert!(
        (sum - wall).abs() <= 1e-9 * wall.max(1.0),
        "phases sum {sum} != wall {wall}"
    );
    assert!(f64_at(json, "/phase_sum_s") - wall <= 1e-9 * wall.max(1.0));
    assert!(
        phases.get("setup").unwrap().as_f64().unwrap() >= -0.001,
        "{phases}"
    );
    assert!(
        phases.get("other").unwrap().as_f64().unwrap() >= -0.001,
        "{phases}"
    );
    let output = phases.get("output").and_then(Value::as_f64).unwrap_or(0.0);
    assert!(output >= -0.001, "{phases}");
}

#[test]
fn usage_without_a_deck() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("USAGE"));
}

#[test]
fn help_lists_the_options() {
    let output = run(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    for flag in [
        "--ngspice",
        "--cwd",
        "--no-spiceinit",
        "--output",
        "--compact",
        "--log",
        "--min-coverage",
        "--expect-version",
    ] {
        assert!(text.contains(flag), "help lacks {flag}");
    }
}

#[test]
fn a_missing_deck_is_a_usage_error() {
    let output = run(&["/nonexistent/deck.sp"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("deck"));
}

#[test]
fn a_missing_oracle_is_reported() {
    let output = run(&[
        "--ngspice",
        "/nonexistent/ngspice",
        deck("rc_tiny.sp").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("ngspice"));
}

#[test]
fn three_decks_of_different_sizes_sum_to_within_five_percent_of_wall_time() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found (set NGSPICE or put ngspice on PATH)");
        return;
    };
    let mut previous = 0;
    for (name, equations) in [
        ("inv_chain_small.sp", 105),
        ("inv_chain_medium.sp", 255),
        ("inv_chain_large.sp", 405),
    ] {
        let (code, json) = profile(name, &["--ngspice", oracle.to_str().unwrap()]);
        assert_eq!(code, 0, "{name}: {json}");
        assert_eq!(str_at(&json, "/status"), "ok", "{name}");
        assert_eq!(str_at(&json, "/mode"), "batch", "{name}");
        assert_eq!(i64_at(&json, "/run/exit_code"), 0, "{name}");
        assert_eq!(i64_at(&json, "/counts/equations"), equations, "{name}");
        assert!(
            i64_at(&json, "/counts/equations") > previous,
            "{name} is not larger than the previous deck"
        );
        previous = i64_at(&json, "/counts/equations");
        assert!(i64_at(&json, "/counts/accepted_timepoints") > 100, "{name}");
        assert_eq!(
            i64_at(&json, "/counts/data_rows/0"),
            i64_at(&json, "/counts/accepted_timepoints"),
            "{name}"
        );
        assert!(
            str_at(&json, "/oracle/version").starts_with("ngspice-"),
            "{name}"
        );
        assert_eq!(str_at(&json, "/oracle/solver"), "SPARSE 1.3", "{name}");
        assert!(i64_at(&json, "/run/peak_threads") >= 1, "{name}");
        assert!(f64_at(&json, "/run/wall_s") > 0.1, "{name}");
        assert!(
            json.pointer("/phases/output").unwrap().is_number(),
            "{name}: {json}"
        );
        assert!(
            json.pointer("/phases/load").unwrap().as_f64().unwrap() > 0.0,
            "{name}"
        );
        assert_partitions_wall_time(&json);
        let wall = f64_at(&json, "/run/wall_s");
        let other = f64_at(&json, "/phases/other");
        assert!(
            other / wall <= 0.05,
            "{name}: {other} of {wall} is outside the named phases"
        );
        assert_eq!(
            json.pointer("/coverage_within_5_percent").unwrap(),
            &Value::Bool(true),
            "{name}"
        );
        let checks = json.pointer("/checks").expect(
            "output follows the analysis, so the rows line was flushed at the analysis end",
        );
        let difference = f64_at(&json, "/checks/difference_s");
        assert!(
            difference.abs() <= 0.01,
            "{name}: observed transient end {checks}"
        );
    }
}

#[test]
fn an_output_heavy_deck_reports_its_print_time() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "rc_ladder_output_heavy.sp",
        &["--ngspice", oracle.to_str().unwrap()],
    );
    assert_eq!(code, 0, "{json}");
    assert!(
        i64_at(&json, "/counts/accepted_timepoints") > 50_000,
        "{json}"
    );
    assert!(i64_at(&json, "/run/stdout_bytes") > 1_000_000, "{json}");
    assert!(f64_at(&json, "/phases/output") > 0.0, "{json}");
    assert_partitions_wall_time(&json);
    let difference = f64_at(&json, "/checks/difference_s");
    assert!(difference.abs() <= 0.01, "{json}");
    assert!(
        f64_at(&json, "/checks/transient_end_observed_s") < f64_at(&json, "/run/wall_s") * 0.95,
        "{json}"
    );
}

#[test]
fn an_operating_point_deck_leaves_output_unsplit() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "op_only.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 0, "{json}");
    assert_eq!(str_at(&json, "/status"), "ok", "{json}");
    assert_eq!(i64_at(&json, "/counts/data_rows/0"), 1, "{json}");
    assert!(json.pointer("/phases/output").unwrap().is_null(), "{json}");
    assert_partitions_wall_time(&json);
    assert_eq!(
        json.pointer("/coverage_within_5_percent").unwrap(),
        &Value::Bool(false),
        "{json}"
    );
    assert!(
        json.pointer("/notes")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n.as_str().unwrap().contains("transient")),
        "{json}"
    );
}

#[test]
fn a_control_section_deck_is_rerun_with_a_rawfile() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let dir = scratch("control");
    let (code, json) = profile(
        "control_section.sp",
        &[
            "--ngspice",
            oracle.to_str().unwrap(),
            "--cwd",
            dir.to_str().unwrap(),
            "--min-coverage",
            "0",
        ],
    );
    assert_eq!(code, 0, "{json}");
    assert_eq!(str_at(&json, "/status"), "ok", "{json}");
    assert_eq!(str_at(&json, "/mode"), "rawfile-fallback", "{json}");
    assert_eq!(
        str_at(&json, "/fallback/reason"),
        "control-section",
        "{json}"
    );
    assert_eq!(
        json.pointer("/control_section").unwrap(),
        &Value::Bool(true),
        "{json}"
    );
    assert_eq!(i64_at(&json, "/counts/equations"), 5, "{json}");
    assert_eq!(i64_at(&json, "/counts/data_rows/0"), 21, "{json}");
    assert_partitions_wall_time(&json);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_deck_without_print_lines_is_rerun_with_a_rawfile() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "tran_only.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 0, "{json}");
    assert_eq!(str_at(&json, "/mode"), "rawfile-fallback", "{json}");
    assert_eq!(
        str_at(&json, "/fallback/reason"),
        "no-simulations",
        "{json}"
    );
    assert_eq!(i64_at(&json, "/counts/equations"), 4, "{json}");
    assert!(
        json.pointer("/phases/output").unwrap().is_number(),
        "{json}"
    );
    assert_partitions_wall_time(&json);
}

#[test]
fn a_parse_error_is_reported_without_a_rerun() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile("bad_device.sp", &["--ngspice", oracle.to_str().unwrap()]);
    assert_eq!(code, 3, "{json}");
    assert_eq!(str_at(&json, "/status"), "failed", "{json}");
    assert_eq!(str_at(&json, "/mode"), "batch", "{json}");
    assert!(json.pointer("/fallback").unwrap().is_null(), "{json}");
    assert!(json.pointer("/phases").unwrap().is_null(), "{json}");
    assert!(
        !json
            .pointer("/log/error_lines")
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty(),
        "{json}"
    );
}

#[test]
fn a_deck_that_quits_before_the_accounting_is_reported() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile("control_quit.sp", &["--ngspice", oracle.to_str().unwrap()]);
    assert_eq!(code, 3, "{json}");
    assert_eq!(str_at(&json, "/status"), "no-accounting", "{json}");
    assert_eq!(str_at(&json, "/mode"), "rawfile-fallback", "{json}");
}

#[test]
fn a_deck_whose_plain_batch_run_skips_an_analysis_is_rerun_with_a_rawfile() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "op_and_dc_without_print.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 0, "{json}");
    assert_eq!(str_at(&json, "/status"), "ok", "{json}");
    assert_eq!(str_at(&json, "/mode"), "rawfile-fallback", "{json}");
    assert_eq!(str_at(&json, "/fallback/reason"), "nonzero-exit", "{json}");
    assert_eq!(i64_at(&json, "/fallback/first_run/exit_code"), 1, "{json}");
    // The plain run made three iterations for the operating point alone;
    // the rerun swept the source through its eleven points as well.
    assert!(i64_at(&json, "/counts/total_iterations") > 3, "{json}");
    let rows = json
        .pointer("/counts/data_rows")
        .unwrap()
        .as_array()
        .unwrap();
    assert!(rows.contains(&Value::from(11)), "{json}");
    assert_partitions_wall_time(&json);
    assert!(
        json.pointer("/notes")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n.as_str().unwrap().contains("exited with code 1")),
        "{json}"
    );
}

#[test]
fn a_failed_output_request_is_not_rerun_into_a_success() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "op_and_dc_failed_print.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 3, "{json}");
    assert_eq!(str_at(&json, "/status"), "failed", "{json}");
    assert_eq!(str_at(&json, "/mode"), "batch", "{json}");
    assert!(
        json.pointer("/fallback").is_none_or(Value::is_null),
        "{json}"
    );
    assert!(
        json.pointer("/log/error_lines")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line.as_str().unwrap().contains(".print")),
        "{json}"
    );
}

#[test]
fn the_samples_bracket_the_transient_and_its_cpu_time() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "inv_chain_medium.sp",
        &["--ngspice", oracle.to_str().unwrap()],
    );
    assert_eq!(code, 0, "{json}");
    let period_ms = f64_at(&json, "/sampling/period_ms");
    assert!((0.5..=20.0).contains(&period_ms), "{json}");
    let start = f64_at(&json, "/sampling/transient/start_s");
    let end = f64_at(&json, "/sampling/transient/end_s");
    let before = f64_at(&json, "/sampling/transient/before_s");
    let after = f64_at(&json, "/sampling/transient/after_s");
    assert!(
        (start - f64_at(&json, "/markers_s/transient_start_s")).abs() < 1e-9,
        "{json}"
    );
    // The marker's arrival is start-up plus parse plus the analysis that
    // ran before the transient.
    let before_transient = f64_at(&json, "/phases/other")
        + f64_at(&json, "/phases/parse")
        + f64_at(&json, "/breakdown/analysis/pre_transient_s");
    assert!((start - before_transient).abs() < 1e-9, "{json}");
    assert!(
        before <= start && before >= start - 2.0 * period_ms / 1e3,
        "{json}"
    );
    assert!(
        after >= end - 2.0 * period_ms / 1e3 && after <= f64_at(&json, "/run/wall_s"),
        "{json}"
    );
    let cpu = f64_at(&json, "/sampling/transient/cpu_s");
    let ratio = cpu / (after - before);
    assert!((0.5..=1.1).contains(&ratio), "{json}");
    assert!(
        str_at(&json, "/sampling/transient/cpu_clock") == "schedstat"
            || str_at(&json, "/sampling/transient/cpu_clock") == "ticks"
    );
    assert!(
        f64_at(&json, "/sampling/transient/on_cpu_fraction") > 0.5,
        "{json}"
    );
}

#[test]
fn coverage_below_the_minimum_fails_the_run() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, _) = profile(
        "op_only.sp",
        &[
            "--ngspice",
            oracle.to_str().unwrap(),
            "--min-coverage",
            "0.95",
        ],
    );
    assert_eq!(code, 4);
    let (code, _) = profile(
        "op_only.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 0);
}

#[test]
fn an_unexpected_oracle_version_fails_before_the_deck_runs() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "rc_tiny.sp",
        &[
            "--ngspice",
            oracle.to_str().unwrap(),
            "--expect-version",
            "ngspice-99",
        ],
    );
    assert_eq!(code, 5, "{json}");
    assert_eq!(str_at(&json, "/status"), "version-mismatch", "{json}");
}

#[test]
fn json_goes_to_a_file_and_stdout_stays_quiet() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let dir = scratch("output");
    let out = dir.join("profile.json");
    let output = run(&[
        "--ngspice",
        oracle.to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
        "--min-coverage",
        "0",
        deck("rc_tiny.sp").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    let json: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(str_at(&json, "/status"), "ok");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn compact_json_is_a_single_line() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "rc_tiny.sp",
        &[
            "--ngspice",
            oracle.to_str().unwrap(),
            "--compact",
            "--min-coverage",
            "0",
        ],
    );
    assert_eq!(code, 0);
    assert_eq!(str_at(&json, "/status"), "ok");
    let output = run(&[
        "--ngspice",
        oracle.to_str().unwrap(),
        "--compact",
        "--min-coverage",
        "0",
        deck("rc_tiny.sp").to_str().unwrap(),
    ]);
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 1);
}

#[test]
fn the_log_option_writes_the_full_ngspice_log() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let dir = scratch("log");
    let log = dir.join("ngspice.log");
    let (code, _) = profile(
        "rc_tiny.sp",
        &[
            "--ngspice",
            oracle.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
            "--min-coverage",
            "0",
        ],
    );
    assert_eq!(code, 0);
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.contains("Total elapsed time (seconds) ="));
    assert!(text.contains("No. of Data Rows : 246"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_recorded_command_reproduces_the_run() {
    let Some(oracle) = oracle() else {
        eprintln!("skipping: ngspice not found");
        return;
    };
    let (code, json) = profile(
        "rc_tiny.sp",
        &["--ngspice", oracle.to_str().unwrap(), "--min-coverage", "0"],
    );
    assert_eq!(code, 0, "{json}");
    let command: Vec<String> = json
        .pointer("/command")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    let command: Vec<&str> = command.iter().map(String::as_str).collect();
    assert_eq!(&command[1..4], &["-b", "-D", "acct"]);
    assert!(command[4].ends_with("rc_tiny.sp"), "{command:?}");
    assert!(Path::new(&str_at(&json, "/cwd")).is_dir(), "{json}");
    assert_eq!(
        str_at(&json, "/deck/path"),
        deck("rc_tiny.sp").to_str().unwrap()
    );
    assert_eq!(str_at(&json, "/deck/sha256").len(), 64);
    assert_eq!(str_at(&json, "/oracle/executable_sha256").len(), 64);
}
