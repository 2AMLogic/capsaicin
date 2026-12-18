use capsaicin_criterion::record::{command, record, Command, Environment, Subject};
use capsaicin_criterion::reference::Reference;

fn subject() -> Subject<'static> {
    Subject {
        circuit: "corpus rc_ladder.sp: 100 devices, 101 nodes; .tran 1u 10m",
        timed: "the solve alone: start-up, parsing and output are outside the clock",
        threads: "1: sequential, no thread pool",
    }
}

fn environment() -> Environment {
    Environment {
        hardware: capsaicin_criterion::host::Hardware {
            cpu: Some("Example CPU @ 3.0GHz".to_owned()),
            cpus: Some(16),
            memory_kib: Some(33_530_000),
            kernel: Some("6.8.0-1".to_owned()),
        },
        available_cpus: Some(16),
        platform: "x86_64 linux".to_owned(),
        commit: Some("c06ac69".to_owned()),
        dirty: Some(false),
        rustc: Some("rustc 1.100.0 (0ef1bc386 2026-11-09)".to_owned()),
        target_features: vec!["avx2".to_owned(), "avx512f".to_owned()],
        reference: Reference::Pinned {
            version: "0.0.0".to_owned(),
            configure: "--enable-osdi --with-x=no".to_owned(),
            pin: "https://example.invalid/pdks/blob/0000/tools/versions.lock".to_owned(),
        },
        command: Command {
            environment: Vec::new(),
            line: "cargo bench -p capsaicin-criterion --bench solver".to_owned(),
            caveat: None,
        },
        date: "2026-12-15".to_owned(),
    }
}

fn line<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find(|line| line.trim_start().starts_with(key))
        .unwrap_or_else(|| panic!("no {key} line in:\n{text}"))
        .trim_start()
}

#[test]
fn record_names_what_the_benchmark_measures() {
    let text = record(&subject(), &environment());
    assert!(line(&text, "circuit:").contains(subject().circuit));
    assert!(line(&text, "threads:").contains(subject().threads));
    assert!(line(&text, "timed:").contains(subject().timed));
}

#[test]
fn record_names_the_hardware() {
    let text = record(&subject(), &environment());
    let hardware = line(&text, "hardware:");
    assert!(hardware.contains("Example CPU @ 3.0GHz"), "{hardware}");
    assert!(hardware.contains("16 logical CPUs"), "{hardware}");
    assert!(hardware.contains("32.0 GiB memory"), "{hardware}");
    assert!(hardware.contains("x86_64 linux 6.8.0-1"), "{hardware}");
    assert!(
        !hardware.contains("available to this process"),
        "{hardware}"
    );
}

#[test]
fn a_process_with_fewer_cpus_than_the_machine_says_so() {
    let mut environment = environment();
    environment.available_cpus = Some(4);
    let text = record(&subject(), &environment);
    let hardware = line(&text, "hardware:");
    assert!(hardware.contains("16 logical CPUs (4 available to this process)"));
}

#[test]
fn record_names_the_versions() {
    let text = record(&subject(), &environment());
    assert_eq!(line(&text, "capsaicin:"), "capsaicin:   c06ac69");
    assert_eq!(
        line(&text, "rustc:"),
        "rustc:       rustc 1.100.0 (0ef1bc386 2026-11-09); target features: avx2, avx512f"
    );
    assert!(
        line(&text, "reference:").contains(
            "ngspice 0.0.0; configure --enable-osdi --with-x=no; pin https://example.invalid/pdks/blob/0000/tools/versions.lock"
        ),
        "{}",
        text
    );
    assert_eq!(line(&text, "date:"), "date:        2026-12-15");
}

#[test]
fn a_dirty_checkout_is_named() {
    let mut environment = environment();
    environment.dirty = Some(true);
    let text = record(&subject(), &environment);
    assert_eq!(
        line(&text, "capsaicin:"),
        "capsaicin:   c06ac69 (with uncommitted changes)"
    );
}

#[test]
fn record_names_the_reproducing_command_with_its_environment() {
    let mut environment = environment();
    environment.command = command(
        "capsaicin-criterion",
        "solver",
        None,
        Some(std::ffi::OsStr::new("-C target-cpu=native")),
        &words(&["--sample-size", "10"]),
    );
    assert_eq!(
        line(&record(&subject(), &environment), "command:"),
        "command:     RUSTFLAGS='-C target-cpu=native' cargo bench -p capsaicin-criterion --bench solver -- --sample-size 10"
    );
}

#[test]
fn record_speaks_to_the_repetitions() {
    let text = record(&subject(), &environment());
    let repetitions = line(&text, "repetitions:");
    assert!(repetitions.contains("median"));
    assert!(repetitions.contains("minimum"));
    assert!(repetitions.contains("maximum"));
}

#[test]
fn fields_are_in_the_order_of_the_protocol() {
    let text = record(&subject(), &environment());
    let position = |key: &str| {
        text.find(key)
            .unwrap_or_else(|| panic!("no {key} in:\n{text}"))
    };
    let keys = [
        "circuit:",
        "hardware:",
        "threads:",
        "capsaicin:",
        "rustc:",
        "reference:",
        "command:",
        "timed:",
        "repetitions:",
        "date:",
    ];
    let positions: Vec<usize> = keys.iter().map(|key| position(key)).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted);
}

#[test]
fn an_unresolved_reference_refuses_publication() {
    let mut environment = environment();
    environment.reference = Reference::Unresolved {
        why: "tools/oracle/ngspice: cannot fetch the pin".to_owned(),
    };
    let text = record(&subject(), &environment);
    let reference = line(&text, "reference:");
    assert!(reference.contains("unresolved"), "{reference}");
    assert!(reference.contains("cannot fetch the pin"), "{reference}");
    assert!(reference.contains("not published"), "{reference}");
}

#[test]
fn what_the_host_did_not_answer_prints_as_unknown() {
    let environment = Environment {
        hardware: capsaicin_criterion::host::Hardware::default(),
        available_cpus: None,
        platform: "aarch64 linux".to_owned(),
        commit: None,
        dirty: None,
        rustc: None,
        target_features: Vec::new(),
        reference: Reference::Unresolved {
            why: "no checkout".to_owned(),
        },
        command: Command {
            environment: Vec::new(),
            line: "cargo bench".to_owned(),
            caveat: None,
        },
        date: "2026-12-15".to_owned(),
    };
    let text = record(&subject(), &environment);
    assert_eq!(
        line(&text, "hardware:"),
        "hardware:    unknown CPU; aarch64 linux"
    );
    assert_eq!(line(&text, "capsaicin:"), "capsaicin:   unknown commit");
    assert_eq!(
        line(&text, "rustc:"),
        "rustc:       unknown version; target features: none beyond the baseline"
    );
    assert!(line(&text, "threads:").contains(subject().threads));
}

#[test]
fn a_multi_line_field_keeps_its_lines_inside_the_record() {
    let text = record(
        &Subject {
            circuit: "first line\nsecond line",
            ..subject()
        },
        &environment(),
    );
    let circuit = line(&text, "circuit:");
    assert!(circuit.contains("first line"), "{text}");
    assert!(text.contains("\n               second line"), "{text}");
}

fn words(strings: &[&str]) -> Vec<String> {
    strings.iter().map(|s| (*s).to_owned()).collect()
}

/// Replays `command` in bash with a stand-in `cargo` that prints the
/// `RUSTFLAGS` it was given and then each argument on a line of its own.
#[cfg(unix)]
fn replay(command: &Command, tag: &str) -> Vec<String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-criterion-test-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cargo = dir.join("cargo");
    std::fs::write(
        &cargo,
        "#!/bin/sh\nprintf '%s\\n' \"RUSTFLAGS=$RUSTFLAGS\"\nfor a in \"$@\"; do printf '%s\\n' \"$a\"; done\n",
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    let line = format!("{} {}", command.environment.join(" "), command.line);
    let output = std::process::Command::new("bash")
        .args(["-c", &line])
        .env("PATH", path)
        .env_remove("RUSTFLAGS")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "`{line}` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[cfg(unix)]
#[test]
fn the_reproducing_command_replays_with_its_values_intact() {
    let command = command(
        "bench-consumer",
        "solver",
        Some("dev"),
        Some(std::ffi::OsStr::new("-C target-cpu=native")),
        &words(&[
            "--sample-size",
            "10",
            "--save-baseline",
            "it's a name",
            "dot product",
            "$HOME",
        ]),
    );
    assert_eq!(
        replay(&command, "replay"),
        [
            "RUSTFLAGS=-C target-cpu=native",
            "bench",
            "--profile",
            "dev",
            "-p",
            "bench-consumer",
            "--bench",
            "solver",
            "--",
            "--sample-size",
            "10",
            "--save-baseline",
            "it's a name",
            "dot product",
            "$HOME",
        ]
    );
}

#[test]
fn the_reproducing_command_names_the_package_of_the_calling_target() {
    let command = command("bench-consumer", "solver", None, None, &[]);
    assert_eq!(command.line, "cargo bench -p bench-consumer --bench solver");
    assert!(command.environment.is_empty());
}

#[test]
fn the_reproducing_command_drops_the_bench_flag_cargo_adds() {
    let command = command(
        "c",
        "b",
        None,
        None,
        &words(&["--bench", "--sample-size", "10"]),
    );
    assert_eq!(
        command.line,
        "cargo bench -p c --bench b -- --sample-size 10"
    );
}

#[test]
fn the_reproducing_command_names_a_profile_that_is_not_the_default() {
    let command = command("c", "b", Some("dev"), None, &[]);
    assert_eq!(command.line, "cargo bench --profile dev -p c --bench b");
}

#[test]
fn the_profile_is_read_from_where_cargo_put_the_executable() {
    use std::path::Path;
    let exe = |path: &str| capsaicin_criterion::profile(Path::new(path));
    assert_eq!(exe("/t/release/deps/placeholder-1a2b"), None);
    assert_eq!(
        exe("/t/debug/deps/placeholder-1a2b").as_deref(),
        Some("dev")
    );
    assert_eq!(
        exe("/t/aarch64-unknown-linux-gnu/debug/deps/placeholder-1a2b").as_deref(),
        Some("dev")
    );
    assert_eq!(
        exe("/t/x86_64-unknown-linux-gnu/release/deps/placeholder-1a2b"),
        None
    );
    assert_eq!(
        exe("/t/profiling/deps/placeholder-1a2b").as_deref(),
        Some("profiling")
    );
    assert_eq!(exe("/t/debug/placeholder"), None);
    assert_eq!(
        exe("/t/debug/build/pkg/0a1b/out/placeholder-0a1b").as_deref(),
        Some("dev")
    );
    assert_eq!(exe("/t/release/build/pkg/0a1b/out/placeholder-0a1b"), None);
    assert_eq!(
        exe("/t/x86_64-unknown-linux-gnu/profiling/build/pkg/0a1b/out/p-0a1b").as_deref(),
        Some("profiling")
    );
}

#[test]
fn the_profile_of_this_test_executable_matches_how_it_was_built() {
    let exe = std::env::current_exe().unwrap();
    let profile = capsaicin_criterion::profile(&exe);
    if cfg!(debug_assertions) {
        assert_eq!(profile.as_deref(), Some("dev"), "{}", exe.display());
    }
}

#[test]
fn cargo_bench_args_reads_the_build_options_cargo_was_given() {
    let argv = words(&[
        "/home/u/.cargo/bin/cargo",
        "--config",
        "profile.bench.opt-level=0",
        "bench",
        "-p",
        "c",
        "--features",
        "solver",
        "--",
        "--sample-size",
        "10",
    ]);
    assert_eq!(
        capsaicin_criterion::cargo_bench_args(&argv).unwrap(),
        words(&[
            "--config",
            "profile.bench.opt-level=0",
            "bench",
            "-p",
            "c",
            "--features",
            "solver"
        ])
    );
    assert!(capsaicin_criterion::cargo_bench_args(&words(&["cargo", "test"])).is_none());
    assert!(capsaicin_criterion::cargo_bench_args(&words(&["bash", "bench"])).is_none());
    assert!(capsaicin_criterion::cargo_bench_args(&words(&["cargo-nextest", "bench"])).is_none());
}

#[test]
fn the_captured_command_keeps_every_build_option_and_drops_the_bench_flag() {
    let cargo = words(&["bench", "--features", "solver", "--bench", "solver"]);
    let command = capsaicin_criterion::captured_command(
        &cargo,
        vec!["CARGO_PROFILE_BENCH_OPT_LEVEL=0".to_owned()],
        &words(&["--bench", "--sample-size", "10"]),
    );
    assert_eq!(
        command.line,
        "cargo bench --features solver --bench solver -- --sample-size 10"
    );
    assert_eq!(command.environment, ["CARGO_PROFILE_BENCH_OPT_LEVEL=0"]);
    assert!(command.caveat.is_none());
}

#[test]
fn the_run_environment_names_what_changes_the_build() {
    let vars = [
        ("PATH", "/bin"),
        ("RUSTFLAGS", "-C target-cpu=native"),
        ("CARGO_PROFILE_BENCH_OPT_LEVEL", "0"),
        ("CARGO_HOME", "/h"),
    ]
    .map(|(n, v)| (n.into(), v.into()));
    assert_eq!(
        capsaicin_criterion::run_environment(vars),
        [
            "CARGO_PROFILE_BENCH_OPT_LEVEL=0",
            "RUSTFLAGS='-C target-cpu=native'"
        ]
    );
}

#[test]
fn a_caveat_is_printed_with_the_command() {
    let mut environment = environment();
    environment.command.caveat = Some("not reproducible from this record: why".to_owned());
    let text = record(&subject(), &environment);
    let at = text.find("command:").unwrap();
    let after = &text[at..];
    let second = after.lines().nth(1).unwrap();
    assert!(
        second
            .trim_start()
            .starts_with("not reproducible from this record"),
        "{after}"
    );
}

/// A real `cargo bench`, with a `--config` that changes the build and a
/// feature-free target: the record's command must carry the `--config`, and
/// replaying it must print the same command again.
#[cfg(target_os = "linux")]
#[test]
fn a_real_cargo_bench_records_its_build_options_and_replays() {
    let target =
        std::env::temp_dir().join(format!("capsaicin-criterion-cargo-{}", std::process::id()));
    let run = |line: &[&str]| {
        let output = std::process::Command::new(env!("CARGO"))
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("CARGO_TARGET_DIR", &target)
            .env("CRITERION_HOME", target.join("criterion"))
            .env_remove("RUSTFLAGS")
            .args(line)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{line:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    let first = run(&[
        "bench",
        "--jobs",
        "2",
        "--config",
        "profile.bench.opt-level=0",
        "-p",
        "capsaicin-criterion",
        "--bench",
        "placeholder",
        "--",
        "--list",
    ]);
    let recorded = first
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("command:"))
        .unwrap_or_else(|| panic!("no command line in:\n{first}"))
        .trim();
    // Variables the outer cargo exported (`CARGO_PROFILE_*`) come first; the
    // child inherits them, so the replay needs only the words from `cargo`.
    let from_cargo = &recorded[recorded.find("cargo bench").unwrap_or(0)..];
    assert!(
        from_cargo.starts_with("cargo bench --jobs 2 --config profile.bench.opt-level=0 -p"),
        "{recorded}"
    );
    assert!(
        !first.contains("not reproducible from this record"),
        "{first}"
    );
    let words: Vec<&str> = from_cargo.split(' ').skip(1).collect();
    let second = run(&words);
    assert!(second.contains(recorded), "{second}");
    let _ = std::fs::remove_dir_all(&target);
}
