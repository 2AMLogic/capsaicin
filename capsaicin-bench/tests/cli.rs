use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_capsaicin-bench"))
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-bench-test-{}-{}",
        std::process::id(),
        tag
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(bin());
    command
        .args(args)
        .env_remove("NGSPICE")
        .env_remove("CAPSAICIN_NGSPICE")
        .env("CAPSAICIN_BENCH_TEST", "1");
    for (key, value) in env {
        command.env(key, value);
    }
    command
        .output()
        .unwrap_or_else(|error| panic!("{}: {error}", bin().display()))
}

fn report(args: &[&str], env: &[(&str, &str)], tag: &str) -> (Output, serde_json::Value) {
    let output = scratch(tag).join("report.json");
    let full: Vec<String> = std::iter::once("run".to_owned())
        .chain(args.iter().map(|arg| (*arg).to_owned()))
        .chain(["--output".to_owned(), output.to_string_lossy().into_owned()])
        .collect();
    let output_text = run(&full.iter().map(String::as_str).collect::<Vec<_>>(), env);
    let stderr = String::from_utf8_lossy(&output_text.stderr).into_owned();
    let bytes = std::fs::read(&output)
        .unwrap_or_else(|error| panic!("{}: {error}; stderr:\n{stderr}", output.display()));
    let json =
        serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}; stderr:\n{stderr}"));
    (output_text, json)
}

const DECK: &str = "--deck";
const JOB: &str = "--job";
const FAKE: &str = "--ngspice";

fn deck() -> String {
    fixture("rc-step.sp").to_string_lossy().into_owned()
}

fn job() -> String {
    fixture("job.sweep").to_string_lossy().into_owned()
}

fn fake() -> String {
    fixture("fake-ngspice.sh").to_string_lossy().into_owned()
}

#[test]
fn a_run_reports_both_arrangements_with_their_conditions() {
    let (output, report) = report(
        &[
            DECK,
            &deck(),
            JOB,
            &job(),
            FAKE,
            &fake(),
            "--repeats",
            "2",
            "--workers",
            "3",
        ],
        &[],
        "both",
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(report["tool"]["name"], "capsaicin-bench");
    assert_eq!(report["circuit"]["name"], "rc-step");
    assert_eq!(
        report["circuit"]["analyses"],
        serde_json::json!([".tran 1n 50n"])
    );
    assert_eq!(report["circuit"]["equations"], 12);
    assert_eq!(
        report["circuit"]["library"]["sections"],
        serde_json::json!(["tt", "ss"])
    );
    assert_eq!(report["job"]["variants"], 6);
    assert_eq!(report["job"]["monte_carlo"]["count"], 3);
    assert_eq!(report["job"]["axes"].as_array().unwrap().len(), 2);
    assert_eq!(report["versions"]["ngspice"], "ngspice-47");
    assert_eq!(report["versions"]["configure"], "--disable-openmp");
    assert_eq!(
        report["versions"]["ngspice_sha256"].as_str().unwrap().len(),
        64
    );
    assert!(
        report["hardware"]["cpu_model"].is_string() || report["hardware"]["cpu_model"].is_null()
    );
    assert!(report["hardware"]["loadavg_1m_end"].is_number());
    assert_eq!(report["command"]["ngspice_argv"][1], "-n");
    assert_eq!(report["standalone"]["netlist_loading_s"], 0.01);
    assert_eq!(report["standalone"]["analysis_s"], 0.02);
    assert_eq!(report["date"].as_str().unwrap().len(), 10);

    let arrangements = report["arrangements"].as_array().unwrap();
    assert_eq!(arrangements.len(), 2);
    assert_eq!(arrangements[0]["name"], "processes");
    assert_eq!(arrangements[0]["threads"], 3);
    assert_eq!(arrangements[0]["repeats"], 2);
    assert_eq!(arrangements[0]["variants_expected"], 6);
    assert_eq!(arrangements[0]["variants_failed"], serde_json::json!([]));
    assert_eq!(arrangements[0]["values"].as_array().unwrap().len(), 6);
    assert_eq!(
        arrangements[0]["values"][3]["values"],
        serde_json::json!([1.5, 2.5])
    );
    assert!(arrangements[0]["per_variant_s"]["median"].as_f64().unwrap() >= 0.0);
    assert!(
        arrangements[0]["wall_s"]["max"].as_f64().unwrap()
            >= arrangements[0]["wall_s"]["min"].as_f64().unwrap()
    );
    assert_eq!(arrangements[1]["name"], "loop");
    assert_eq!(arrangements[1]["threads"], 1);
    assert_eq!(arrangements[1]["per_variant_s"], serde_json::Value::Null);
    assert_eq!(report["agreement"]["variants_compared"], 6);
    assert_eq!(report["agreement"]["agree"], true);
}

#[test]
fn the_environment_names_the_oracle_by_capsaicin_ngspice_then_ngspice() {
    let args = [
        DECK,
        &deck(),
        JOB,
        &job(),
        "--arrangement",
        "loop",
        "--repeats",
        "1",
    ];
    let fake = fake();
    let scenarios: [(&str, Vec<(&str, &str)>); 3] = [
        (
            "first",
            vec![
                ("CAPSAICIN_NGSPICE", fake.as_str()),
                ("NGSPICE", "/nonexistent/ngspice"),
            ],
        ),
        ("second", vec![("NGSPICE", fake.as_str())]),
        (
            "set-to-nothing",
            vec![("CAPSAICIN_NGSPICE", ""), ("NGSPICE", fake.as_str())],
        ),
    ];
    for (tag, env) in scenarios {
        let (_, report) = report(&args, &env, tag);
        assert_eq!(report["versions"]["configure"], "--disable-openmp", "{tag}");
    }
}

#[test]
fn one_arrangement_alone_leaves_the_agreement_unchecked() {
    let (output, report) = report(
        &[
            DECK,
            &deck(),
            JOB,
            &job(),
            FAKE,
            &fake(),
            "--arrangement",
            "loop",
            "--repeats",
            "1",
        ],
        &[],
        "loop",
    );
    assert_eq!(output.status.code(), Some(0));
    let arrangements = report["arrangements"].as_array().unwrap();
    assert_eq!(arrangements.len(), 1);
    assert_eq!(arrangements[0]["name"], "loop");
    assert_eq!(report["agreement"], serde_json::Value::Null);
}

#[test]
fn a_variant_that_prints_nothing_fails_the_run_and_is_named() {
    let (output, report) = report(
        &[DECK, &deck(), JOB, &job(), FAKE, &fake(), "--repeats", "1"],
        &[("FAKE_FAIL_ID", "2")],
        "failed",
    );
    assert_eq!(output.status.code(), Some(3));
    for arrangement in report["arrangements"].as_array().unwrap() {
        assert_eq!(arrangement["variants_failed"], serde_json::json!([2]));
    }
}

#[test]
fn the_work_directory_is_kept_only_when_asked_for() {
    let dir = scratch("work");
    let output = run(
        &[
            "run",
            DECK,
            &deck(),
            JOB,
            &job(),
            FAKE,
            &fake(),
            "--arrangement",
            "processes",
            "--repeats",
            "1",
            "--work-dir",
            &dir.to_string_lossy(),
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    let entries: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.contains(&"p0.cir".to_owned()), "{entries:?}");
    assert!(entries.contains(&"v0.cir".to_owned()));
    assert!(entries.contains(&"driver.cir".to_owned()));
    assert!(entries.contains(&"standalone.cir".to_owned()));
    let driver = std::fs::read_to_string(dir.join("driver.cir")).unwrap();
    assert!(driver.contains("\nsource "), "{driver}");
    assert!(driver.contains("\nsetseed 2\nreset\nrun\n"));
}

#[test]
fn variants_lists_the_job() {
    let output = run(&["variants", JOB, &job()], &[]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("id\tcorner\ttemp\tparams\tseed"));
    assert!(text.contains("3\tss\t-\t-\t1"));
    assert!(text.contains("4\tss\t-\t-\t2"));
    assert!(!text.contains("6\t"));
}

#[test]
fn derive_prints_the_deck_of_one_variant() {
    let output = run(
        &["derive", DECK, &deck(), JOB, &job(), "--variant", "4"],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains(".lib /"), "{text}");
    assert!(text.contains(" ss\n"));
    assert!(text.contains("\nsetseed 2\nreset\nrun\n"));
    assert!(text.contains("echo VARIANT 4 $&vhigh $&vlow"));
    assert!(!text.contains(".meas"));
}

#[test]
fn a_bad_option_or_a_missing_hook_exits_2() {
    let output = run(&["run", DECK, &deck()], &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--job is required"));
    let output = run(&["run", DECK, &deck(), JOB, &job(), "--bogus"], &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown option"));

    let output = run(&["run", DECK, &deck(), JOB, &fake(), FAKE, &fake()], &[]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("line 1") || stderr.contains("expected a comment"),
        "{stderr}"
    );

    let output = run(
        &[
            "run",
            DECK,
            &deck(),
            JOB,
            &job(),
            "--arrangement",
            "sideeways",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(2));

    let output = run(
        &[
            "run",
            DECK,
            &deck(),
            JOB,
            &job(),
            FAKE,
            "/nonexistent/ngspice",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn workers_prints_a_positive_count() {
    let output = run(&["workers"], &[]);
    assert_eq!(output.status.code(), Some(0));
    let count: usize = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("a number");
    assert!(count >= 1);
}

#[test]
fn a_real_library_path_is_recorded_by_its_digest() {
    let (_, report) = report(
        &[
            DECK,
            &deck(),
            JOB,
            &job(),
            FAKE,
            &fake(),
            "--arrangement",
            "loop",
            "--repeats",
            "1",
            "--library",
            &fixture("models.lib").to_string_lossy(),
        ],
        &[],
        "library",
    );
    assert_eq!(
        report["circuit"]["library"]["path"],
        fixture("models.lib").to_string_lossy().into_owned()
    );
    assert_eq!(
        report["circuit"]["library"]["sha256"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
}

#[test]
fn help_prints_the_usage() {
    let output = run(&["--help"], &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("capsaicin-bench run"));
    assert!(Path::new(&fake()).is_file());
}
