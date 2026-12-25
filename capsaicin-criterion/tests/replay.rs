//! A real `cargo bench` and the replay of the command its record prints.
//!
//! It builds and launches the placeholder bench target, so it is ignored in
//! the default `cargo test` job; `bench.yml` runs it with `--ignored`.

#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::Command;

/// Runs `command` in the crate's directory with a target directory of its own
/// and returns what it prints.
fn run(command: &mut Command, target: &Path) -> String {
    let output = command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("CARGO_TARGET_DIR", target)
        .env("CRITERION_HOME", target.join("criterion"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The value of the record's field `key`.
fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix(key))
        .unwrap_or_else(|| panic!("no {key} line in:\n{text}"))
        .trim()
}

#[test]
#[ignore = "builds and launches a bench target; bench.yml runs it"]
fn a_recorded_command_replays_the_same_build() {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replay");
    // A feature above the baseline that the CI runner of each architecture has.
    let (flags, feature) = if cfg!(target_arch = "aarch64") {
        ("-Ctarget-feature=+sve", "sve")
    } else {
        ("-Ctarget-feature=+avx2", "avx2")
    };
    let mut first = Command::new(env!("CARGO"));
    first
        .env("CARGO_ENCODED_RUSTFLAGS", flags)
        .args(["--config", "profile.bench.opt-level=0", "bench"])
        .args(["--jobs", "2", "-p", "capsaicin-criterion"])
        .args(["--bench", "placeholder", "dot_product", "--", "--list"]);
    let first = run(&mut first, &target);
    let recorded = field(&first, "command:");
    assert!(
        recorded.ends_with(
            "cargo --config profile.bench.opt-level=0 bench --jobs 2 -p capsaicin-criterion \
             --bench placeholder dot_product -- --list"
        ),
        "{recorded}"
    );
    assert!(field(&first, "rustc:").contains(feature), "{first}");

    // The line as printed, with the flags it was built with taken away.
    let mut replay = Command::new("bash");
    replay
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .args(["-c", recorded]);
    let second = run(&mut replay, &target);
    assert_eq!(field(&second, "command:"), recorded);
    assert_eq!(field(&second, "rustc:"), field(&first, "rustc:"));
}
