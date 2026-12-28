//! The expected-file checks that the operating-point oracle tests share.
//!
//! The module is not part of the `capsaicin` library. The Newton tests
//! (`tests/newton_oracle.rs`) declare it as a module, and the generated-
//! device tests of `capsaicin-verilog-a-devices` (`tests/oracle.rs`)
//! include this file by path, so that both suites hold their decks to one
//! expected-file format and one comparison policy: the oracle's own
//! convergence criterion as the committed tolerance, and a tenth of it as
//! the margin a real disagreement shows through.
//!
//! Each suite keeps its own decks, circuit construction and solve passes.
//! What lives here is what the `.expected` file of a deck must hold and
//! how a solved operating point is compared with it.

use std::fs;
use std::path::Path;

use capsaicin::newton::tolerance::within;
use capsaicin::newton::OperatingPoint;

/// The tolerance the expected file commits: (`reltol`, `vntol`, `abstol`),
/// from its `# tolerance:` line.
fn tolerance(path: &Path) -> (f64, f64, f64) {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let line = text
        .lines()
        .find(|l| l.starts_with("# tolerance:"))
        .unwrap_or_else(|| panic!("{}: no `# tolerance:` line", path.display()));
    let value = |name: &str| {
        line.split_whitespace()
            .find_map(|field| field.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("{}: no {name} in {line:?}", path.display()))
            .parse::<f64>()
            .unwrap()
    };
    (value("reltol"), value("vntol"), value("abstol"))
}

/// Parses `v(node) = value` and `i(v1) = value` lines.
fn expected_values(path: &Path) -> Vec<(String, f64)> {
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| l.starts_with("v(") || l.starts_with("i("))
        .map(|l| {
            let (name, value) = l.split_once(") = ").expect("`name = value` line");
            (format!("{name})"), value.trim().parse().expect("a float"))
        })
        .collect()
}

/// Checks that the `.expected` file of `deck` names the oracle version,
/// commits the oracle's default tolerances, and lists, in order, the
/// observables the deck's `* observe:` line names.
pub fn check_expected_file(deck: &Path) {
    let expected_path = deck.with_extension("expected");
    let text = fs::read_to_string(&expected_path)
        .unwrap_or_else(|e| panic!("{}: {e}", expected_path.display()));
    assert!(
        text.lines().next().unwrap().starts_with("# ngspice-"),
        "{}: the expected file names the oracle version",
        expected_path.display()
    );
    assert_eq!(
        tolerance(&expected_path),
        (1e-3, 1e-6, 1e-12),
        "{}: the oracle's defaults",
        expected_path.display()
    );
    let deck_text = fs::read_to_string(deck).unwrap();
    let observe = deck_text
        .lines()
        .find_map(|l| l.strip_prefix("* observe:"))
        .unwrap_or_else(|| panic!("{}: no `* observe:` line", deck.display()));
    let observed: Vec<String> = observe
        .split_whitespace()
        .map(|item| match item.contains('(') {
            true => item.to_owned(),
            false => format!("v({item})"),
        })
        .collect();
    let expected: Vec<String> = expected_values(&expected_path)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(observed, expected, "{}", deck.display());
}

/// Compares every observable the `.expected` file of `deck` lists with the
/// solved operating point `op`: each within the committed tolerance, and no
/// further than a tenth of it away.
pub fn check_operating_point(deck: &Path, op: &OperatingPoint<'_>) {
    let name = deck.file_stem().unwrap().to_string_lossy();
    let expected_path = deck.with_extension("expected");
    let (reltol, vntol, abstol) = tolerance(&expected_path);
    for (observable, oracle) in expected_values(&expected_path) {
        let inside = |prefix: &str| {
            observable
                .strip_prefix(prefix)
                .and_then(|r| r.strip_suffix(')'))
        };
        let (ours, absolute) = match inside("v(") {
            Some(node) => (op.node_voltage(node).unwrap(), vntol),
            None => (
                op.branch_current(inside("i(").expect("v(...) or i(...)"))
                    .unwrap(),
                abstol,
            ),
        };
        assert!(
            within(ours, oracle, reltol, absolute),
            "{name}: {observable} = {ours:e} here, {oracle:e} in the oracle"
        );
        // The oracle's own error is second order against its
        // criterion: a tenth of the tolerance would be a real
        // disagreement showing through it.
        let margin = (ours - oracle).abs() / (reltol * ours.abs().max(oracle.abs()) + absolute);
        assert!(
            margin <= 0.1,
            "{name}: {observable} is {margin:.3} of the tolerance away"
        );
    }
}
