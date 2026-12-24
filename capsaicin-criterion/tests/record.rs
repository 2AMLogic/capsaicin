use capsaicin_criterion::record::{captured, record, Command, Environment, Subject};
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
        command: Command::Captured {
            environment: Vec::new(),
            line: "cargo bench -p capsaicin-criterion --bench solver".to_owned(),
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
    environment.command = captured(
        &argv(&[
            "cargo",
            "bench",
            "--bench",
            "solver",
            "--",
            "--sample-size",
            "10",
        ]),
        &vars(&[("RUSTFLAGS", "-C target-cpu=native")]),
    );
    assert_eq!(
        line(&record(&subject(), &environment), "command:"),
        "command:     RUSTFLAGS='-C target-cpu=native' cargo bench --bench solver -- --sample-size 10"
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
        command: Command::Captured {
            environment: Vec::new(),
            line: "cargo bench".to_owned(),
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

fn argv(words: &[&str]) -> Vec<Vec<u8>> {
    words.iter().map(|word| word.as_bytes().to_vec()).collect()
}

fn vars(pairs: &[(&str, &str)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    pairs
        .iter()
        .map(|(name, value)| (name.as_bytes().to_vec(), value.as_bytes().to_vec()))
        .collect()
}

fn parts(command: Command) -> (Vec<String>, String) {
    match command {
        Command::Captured { environment, line } => (environment, line),
        Command::Unreproducible { why } => panic!("unreproducible: {why}"),
    }
}

#[test]
fn every_word_cargo_was_given_is_kept_on_both_sides_of_the_separator() {
    let (environment, line) = parts(captured(
        &argv(&[
            "/home/u/.cargo/bin/cargo",
            "--color",
            "never",
            "--config",
            "profile.bench.opt-level=0",
            "bench",
            "--features",
            "solver",
            "--bench",
            "placeholder",
            "dot_product",
            "--",
            "--save-baseline",
            "it's a name",
            "$HOME",
            "",
        ]),
        &[],
    ));
    assert!(environment.is_empty());
    assert_eq!(
        line,
        "cargo --color never --config profile.bench.opt-level=0 bench --features solver \
         --bench placeholder dot_product -- --save-baseline 'it'\\''s a name' '$HOME' ''"
    );
}

#[test]
fn the_environment_names_what_changes_the_build() {
    let (environment, _) = parts(captured(
        &argv(&["cargo", "bench"]),
        &vars(&[
            ("PATH", "/bin"),
            ("RUSTFLAGS", "-C target-cpu=native"),
            ("CARGO_ENCODED_RUSTFLAGS", "-Ctarget-feature=+avx2"),
            (
                "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS",
                "-Ctarget-feature=+fma",
            ),
            ("CARGO_TARGET_DIR", "/t"),
            ("CARGO_PROFILE_BENCH_OPT_LEVEL", "0"),
            ("CARGO_HOME", "/h"),
            ("RUSTUP_TOOLCHAIN", "nightly"),
        ]),
    ));
    assert_eq!(
        environment,
        [
            "CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=+avx2",
            "CARGO_PROFILE_BENCH_OPT_LEVEL=0",
            "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-Ctarget-feature=+fma",
            "RUSTFLAGS='-C target-cpu=native'",
            "RUSTUP_TOOLCHAIN=nightly",
        ]
    );
}

#[test]
fn what_cannot_be_captured_is_unreproducible() {
    let bench = argv(&["cargo", "bench"]);
    let mut not_utf8 = bench.clone();
    not_utf8.push(vec![0xff]);
    let cases = [
        captured(&[], &[]),
        captured(&argv(&["cargo", "test"]), &[]),
        captured(&argv(&["bash", "bench"]), &[]),
        captured(&argv(&["cargo-nextest", "bench"]), &[]),
        captured(&argv(&["/t/release/deps/placeholder-1a2b"]), &[]),
        captured(&not_utf8, &[]),
        captured(&argv(&["cargo", "bench", "two\nlines"]), &[]),
        // Cargo separates the flags of this variable with a unit separator.
        captured(
            &bench,
            &vars(&[("CARGO_ENCODED_RUSTFLAGS", "-C\u{1f}opt-level=1")]),
        ),
    ];
    for command in cases {
        let mut environment = environment();
        environment.command = command;
        let text = record(&subject(), &environment);
        let printed = line(&text, "command:");
        assert!(
            printed.starts_with("command:     unreproducible: "),
            "{printed}"
        );
        assert!(printed.ends_with("is not published"), "{printed}");
    }
}
