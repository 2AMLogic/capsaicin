//! The oracle. The reports of `capsaicin-bench` and `capsaicin-profile` are
//! committed with the identity of the oracle that ran, so the two must report
//! the same one for the repository's wrapper `tools/oracle/ngspice`: both
//! ask `capsaicin_profile::oracle::identify`, and these tests hold them to it.
//!
//! The first test runs the reference side against the pinned oracle and the
//! pinned sky130A library. The run needs both: `$NGSPICE` names the oracle
//! (the wrapper or its binary) and `$SKY130_A` the library's root. Without
//! them the test skips, since neither is in the tree; `$NGSPICE` is read
//! from the test's working directory, so an absolute path is the safe one.
//! With them it checks what the protocol claims: the two arrangements
//! compute the same figures of merit for every sample, and the samples
//! differ.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_capsaicin-bench"))
}

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
}

fn deck(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benchmarks/sky130")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn the_two_arrangements_agree_under_the_oracle() {
    let (Ok(ngspice), Ok(sky130)) = (std::env::var("NGSPICE"), std::env::var("SKY130_A")) else {
        eprintln!("skipping: set NGSPICE and SKY130_A to run against the oracle");
        return;
    };
    let scratch =
        std::env::temp_dir().join(format!("capsaicin-bench-oracle-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let job = scratch.join("mc.sweep");
    std::fs::write(
        &job,
        ".sweep lib=sky130.lib.spice:tt_mm\n.sweep monte_carlo count=4 seed=1\n",
    )
    .unwrap();
    let library = PathBuf::from(&sky130).join("libs.tech/ngspice/sky130.lib.spice");
    let output = scratch.join("report.json");
    let status = Command::new(bin())
        .args([
            "run",
            "--deck",
            &deck("inverter.sp"),
            "--job",
            &job.to_string_lossy(),
            "--ngspice",
            &ngspice,
            "--library",
            &library.to_string_lossy(),
            "--repeats",
            "1",
            "--output",
            &output.to_string_lossy(),
        ])
        .status()
        .unwrap();
    let code = status.code().unwrap_or(-1);
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&output).unwrap_or_default())
            .unwrap_or(serde_json::Value::Null);
    let _ = std::fs::remove_dir_all(&scratch);
    assert_eq!(code, 0, "{report}");
    assert_eq!(report["versions"]["ngspice"], "ngspice-47");
    assert_eq!(report["circuit"]["equations"], 12);
    assert_eq!(report["agreement"]["variants_compared"], 4);
    assert_eq!(report["agreement"]["max_rel_difference"], 0.0);
    let samples = report["arrangements"][0]["values"].as_array().unwrap();
    let delays: Vec<f64> = samples
        .iter()
        .map(|sample| sample["values"][2].as_f64().unwrap())
        .collect();
    assert!(
        delays.windows(2).any(|pair| pair[0] != pair[1]),
        "every sample drew the same delay: {delays:?}"
    );
}

/// What each crate reports for the wrapper at `path`: the same binary, with
/// the same release, digest and banner, provided with the same configure
/// options and pin.
fn assert_same_identity(wrapper: &Path) {
    let named = wrapper.to_str().expect("the wrapper's path is UTF-8");
    let bench = capsaicin_bench::oracle::resolve_path(wrapper)
        .expect("capsaicin-bench identifies the wrapper");
    let (oracle, pin) = capsaicin_profile::corpus::resolve_oracle(Some(named), repo())
        .expect("capsaicin-profile identifies the wrapper");
    assert_eq!(pin.wrapper.as_deref(), Some(named));
    assert_eq!(Path::new(&pin.binary), bench.binary);
    assert_eq!(oracle.path, bench.binary);
    assert_eq!(pin.version, bench.version);
    assert_eq!(oracle.version, bench.version);
    assert_eq!(pin.configure, bench.configure);
    assert_eq!(pin.pin, bench.pin);
    assert_eq!(oracle.executable_sha256, bench.sha256);
    assert_eq!(oracle.banner, bench.banner);
    assert!(bench.version.starts_with("ngspice-"), "{}", bench.version);
    assert_eq!(bench.sha256.len(), 64);
    assert!(bench.configure.is_some() && bench.pin.is_some());
}

#[test]
fn bench_and_profile_report_the_same_identity_for_the_pinned_wrapper() {
    let wrapper = repo().join("tools/oracle/ngspice");
    // The wrapper builds the oracle on a host that has none yet. The default suite may run where the wrapper cannot build the oracle (no
    // toolchain, no network): it skips there. A job that provisions the oracle
    // sets CAPSAICIN_REQUIRE_ORACLE, and a failure to provide or identify the
    // pinned oracle then fails the test instead of skipping it.
    let required = std::env::var_os("CAPSAICIN_REQUIRE_ORACLE").is_some_and(|v| !v.is_empty());
    let provided = Command::new(&wrapper).arg("--path").output();
    let unavailable = match &provided {
        Ok(output) if output.status.success() => None,
        Ok(output) => Some(format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )),
        Err(error) => Some(error.to_string()),
    };
    if let Some(why) = unavailable {
        assert!(
            !required,
            "the pinned oracle is required but not available: {why}"
        );
        eprintln!("skipping: the pinned oracle is not available: {why}");
        return;
    }
    assert_same_identity(&wrapper);
}

#[test]
fn bench_and_profile_report_the_same_identity_for_a_stand_in_wrapper() {
    assert_same_identity(&fixture("fake-ngspice.sh"));
}

#[test]
fn a_wrapper_whose_binary_reports_another_release_is_refused_by_both_crates() {
    let other = fixture("other-release-wrapper.sh");
    let refused = capsaicin_bench::oracle::resolve_path(&other).unwrap_err();
    assert!(
        refused.contains("says ngspice 46, but its binary reports ngspice-47"),
        "{refused}"
    );
    let refused = capsaicin_profile::corpus::resolve_oracle(Some(other.to_str().unwrap()), repo())
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("says ngspice 46, but its binary reports ngspice-47"),
        "{refused}"
    );
}

#[test]
fn a_release_that_is_only_a_suffix_of_the_binarys_is_refused_by_both_crates() {
    let other = fixture("suffix-release-wrapper.sh");
    let refused = capsaicin_bench::oracle::resolve_path(&other).unwrap_err();
    assert!(
        refused.contains("says ngspice 7, but its binary reports ngspice-47"),
        "{refused}"
    );
    let refused = capsaicin_profile::corpus::resolve_oracle(Some(other.to_str().unwrap()), repo())
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("says ngspice 7, but its binary reports ngspice-47"),
        "{refused}"
    );
}

#[test]
fn a_launcher_is_the_oracle_to_profile_and_refused_by_bench() {
    let launcher = fixture("launcher.sh");
    let refused = capsaicin_bench::oracle::resolve_path(&launcher).unwrap_err();
    assert!(refused.contains("launcher.sh"), "{refused}");
    let (oracle, pin) =
        capsaicin_profile::corpus::resolve_oracle(Some(launcher.to_str().unwrap()), repo())
            .unwrap();
    assert_eq!(pin.wrapper, None);
    assert_eq!(pin.binary, launcher.to_str().unwrap());
    assert_eq!(oracle.path, launcher);
    assert_eq!(pin.version, "ngspice-47");
}
