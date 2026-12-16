//! Parameter expressions and nested subcircuits evaluate to the same
//! values ngspice does.
//!
//! Each probe deck in `tests/probes` names observable nodes in a
//! `* observe:` comment and ends in `.op`. The matching `.expected` file
//! holds what ngspice printed for those nodes, with 15 digits, generated
//! by `tests/probes/update_expected.sh`. A node is observed through the
//! voltage source that drives it to ground, which our expander evaluates
//! as a DC value.

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin_netlist::{expand, FlatElement, Parser};

fn probes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/probes")
}

fn probes() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(probes_dir())
        .expect("tests/probes exists")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

/// Parses `v(node) = value` lines.
fn expected_values(path: &Path) -> Vec<(String, f64)> {
    fs::read_to_string(path)
        .expect("expected file")
        .lines()
        .filter(|l| l.starts_with("v("))
        .map(|l| {
            let (node, value) = l.split_once(") = ").expect("`v(node) = value` line");
            (
                node.trim_start_matches("v(").to_string(),
                value.trim().parse().expect("a float"),
            )
        })
        .collect()
}

fn dc_at(flat: &[FlatElement], node: &str) -> Option<f64> {
    flat.iter().find_map(|e| match e {
        FlatElement::VoltageSource {
            n_plus,
            n_minus,
            dc,
            ..
        } if n_plus == node && n_minus == "0" => Some(*dc),
        _ => None,
    })
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn probe_decks_match_ngspice() {
    let decks = probes();
    assert!(decks.len() >= 2);
    let mut compared = 0;
    for deck_path in decks {
        let expected_path = deck_path.with_extension("expected");
        let deck = Parser::new()
            .parse_file(&deck_path)
            .unwrap_or_else(|e| panic!("{}: {e}", deck_path.display()));
        let flat = expand(&deck).unwrap_or_else(|e| panic!("{}: {e}", deck_path.display()));
        for (node, expected) in expected_values(&expected_path) {
            let got = dc_at(&flat.elements, &node)
                .unwrap_or_else(|| panic!("{}: nothing drives node {node}", deck_path.display()));
            assert!(
                close(got, expected),
                "{}: v({node}) = {got:e} here, {expected:e} in {}",
                deck_path.display(),
                expected_path.display()
            );
            compared += 1;
        }
    }
    assert!(compared >= 100, "only {compared} values compared");
}

#[test]
fn every_probe_value_is_listed_once() {
    for deck_path in probes() {
        let text = fs::read_to_string(&deck_path).unwrap();
        let observe = text
            .lines()
            .find_map(|l| l.strip_prefix("* observe:"))
            .expect("an `* observe:` line");
        let observed: Vec<&str> = observe.split_whitespace().collect();
        let expected = expected_values(&deck_path.with_extension("expected"));
        assert_eq!(observed.len(), expected.len(), "{}", deck_path.display());
        for node in observed {
            assert!(
                expected.iter().any(|(n, _)| n == node),
                "{}: node {node} missing from the expected file",
                deck_path.display()
            );
        }
    }
}

/// Re-derives the expected values from a live ngspice and checks that the
/// committed files still match. Enabled with `CAPSAICIN_NGSPICE=/path/to/ngspice`.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn committed_expected_files_match_a_live_ngspice() {
    let ngspice =
        std::env::var("CAPSAICIN_NGSPICE").expect("set CAPSAICIN_NGSPICE to a ngspice binary");
    let work = std::env::temp_dir().join(format!("capsaicin-probes-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let source = probes_dir();
    for entry in fs::read_dir(&source).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "sp" || e == "sh") {
            fs::copy(&path, work.join(path.file_name().unwrap())).unwrap();
        }
    }
    let lib = source.join("lib");
    fs::create_dir_all(work.join("lib")).unwrap();
    for entry in fs::read_dir(&lib).unwrap() {
        let path = entry.unwrap().path();
        fs::copy(&path, work.join("lib").join(path.file_name().unwrap())).unwrap();
    }
    let script = work.join("update_expected.sh");
    let status = std::process::Command::new("bash")
        .arg(&script)
        .env("NGSPICE", &ngspice)
        .current_dir(&work)
        .status()
        .expect("run update_expected.sh");
    assert!(status.success(), "update_expected.sh failed");
    for deck_path in probes() {
        let name = deck_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".sp", ".expected");
        let live = fs::read_to_string(work.join(&name)).unwrap();
        let committed = fs::read_to_string(source.join(&name)).unwrap();
        let values = |text: String| {
            text.lines()
                .filter(|l| l.starts_with("v("))
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            values(live),
            values(committed),
            "{name} differs from the live oracle (version lines excluded)"
        );
    }
    fs::remove_dir_all(&work).unwrap();
}

#[test]
fn the_expected_files_come_from_a_recorded_ngspice_version() {
    for deck_path in probes() {
        let text = fs::read_to_string(deck_path.with_extension("expected")).unwrap();
        assert!(
            text.starts_with("# ngspice-"),
            "expected files record the oracle version"
        );
    }
}
