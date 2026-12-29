//! The committed generated files are what the emitter writes. For each
//! smoke fixture, the module is lowered and emitted again here, through the
//! same `rustfmt` the command in the file's header pipes it through, and
//! compared byte for byte with the committed file; and emitting twice gives
//! the same text, so the same inputs give the same output.

mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use capsaicin_verilog_a::{Lowerer, Model, Parser, Preprocessor};

/// The fixtures whose devices are committed, with the module each holds.
const DEVICES: [(&str, &str); 15] = [
    (common::CAPACITOR, "smoke_capacitor"),
    (common::DIODE, "smoke_diode"),
    (common::DUAL, "smoke_dual"),
    (common::EQUILIBRIUM, "smoke_equilibrium"),
    (common::FOLLOWER, "smoke_follower"),
    (common::GUARDS, "smoke_guards"),
    (common::INTEGRATOR, "smoke_integrator"),
    (common::RESET, "smoke_reset"),
    (common::RESISTOR, "smoke_resistor"),
    (common::SELECTOR, "smoke_selector"),
    (common::POTENTIAL, "smoke_inductor"),
    (common::POTENTIAL, "smoke_sense"),
    (common::POTENTIAL, "smoke_series"),
    (common::POTENTIAL, "smoke_switched"),
    (common::POTENTIAL, "smoke_vcvs"),
];

/// The module `name` of the fixture at `relative`, lowered and split.
fn lowered(relative: &str, name: &str) -> Model {
    let stream = Preprocessor::new(
        capsaicin_verilog_a::Config::default(),
        Box::new(capsaicin_verilog_a::FsProvider),
    )
    .preprocess_file(common::repo_root().join(relative))
    .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    let tree = Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    let mut models = Lowerer::new()
        .lower(&tree)
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    let index = models
        .iter()
        .position(|model| model.name == name)
        .unwrap_or_else(|| panic!("{relative}: no module {name}"));
    models.remove(index)
}

/// What the command in a generated file's header writes: the emitter's text
/// through the toolchain's `rustfmt`.
fn generated(relative: &str, name: &str) -> String {
    let first = capsaicin_verilog_a::emit(&mut lowered(relative, name), relative)
        .unwrap_or_else(|error| panic!("{relative}: {error}"));
    let again = capsaicin_verilog_a::emit(&mut lowered(relative, name), relative)
        .unwrap_or_else(|error| panic!("{relative}: {error}"));
    assert_eq!(
        first, again,
        "{relative}: the same inputs give the same text"
    );
    let mut rustfmt = Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("rustfmt, the formatter of the pinned toolchain (`rustup component add rustfmt`)");
    rustfmt
        .stdin
        .take()
        .unwrap()
        .write_all(first.as_bytes())
        .unwrap();
    let output = rustfmt.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "rustfmt: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_generated_devices_are_what_the_emitter_writes() {
    for (relative, name) in DEVICES {
        let path = common::repo_root()
            .join("capsaicin-verilog-a-devices/src/generated")
            .join(format!("{name}.rs"));
        let committed = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            generated(relative, name),
            committed,
            "{} is not what the emitter writes for {relative}: regenerate it with the command in its header",
            path.display()
        );
    }
}

#[test]
fn every_generated_file_belongs_to_a_fixture_above() {
    let directory = common::repo_root().join("capsaicin-verilog-a-devices/src/generated");
    let entries: Vec<String> = std::fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".rs") && name != "mod.rs")
        .collect();
    let mut listed: Vec<String> = DEVICES
        .iter()
        .map(|(_, name)| format!("{name}.rs"))
        .collect();
    listed.sort_unstable();

    // Exercise the order returned by read_dir and its reverse.
    let reversed = entries.iter().rev().cloned().collect();
    for mut entries in [entries, reversed] {
        entries.sort_unstable();
        assert_eq!(
            entries, listed,
            "generated files must match the fixture list"
        );
    }
}
