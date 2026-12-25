//! Transient waveforms agree with the oracle.
//!
//! `tests/transient_decks/*.raw` holds what the pinned oracle
//! (`tools/oracle/ngspice`, ngspice-47) wrote for the four transient decks
//! of `corpus/decks/generic/` that hold linear elements only, and for the
//! decks beside them: `rc-uic-tran` (`uic`, `ic=` on a capacitor and an
//! inductor, and `.ic`), `rc-ic-tran` (`.ic` without `uic`), one deck per
//! waveform, a coupled inductor pair and a pulse much narrower than the
//! largest step. `update_expected.sh` regenerates them. Each deck is run
//! here from its own `.tran` card and compared with `capsaicin-diff`,
//! which interpolates both runs onto the union of their times: the
//! waveforms are compared, not the step sequences.

use capsaicin::transient::{Method, TransientAnalysis, Tran, TranResult};
use capsaicin_diff::compare::{compare, CompareOptions, Comparison, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "transient/deck.rs"]
mod transient;
use transient::deck;

/// The largest relative difference between two runs of a smooth
/// waveform: both integrate with `reltol` 1e-3 and different step
/// controllers, so their truncation errors differ by this much at most.
const SMOOTH_RTOL: f64 = 1e-2;

/// The committed tolerance of each deck: a sample passes when
/// `|ours - oracle| <= atol + rtol * |oracle|`, in volts or amperes.
const DECKS: [(&str, Tolerance); 11] = [
    (
        "rc-step-tran",
        Tolerance::new(1e-5, SMOOTH_RTOL),
    ),
    (
        "rc-ladder-40-tran",
        Tolerance::new(1e-6, SMOOTH_RTOL),
    ),
    (
        "rlc-ringdown-tran",
        Tolerance::new(2.5e-5, 2e-2),
    ),
    (
        "opamp-macro-tran",
        Tolerance::new(1e-9, 0.25),
    ),
    ("rc-uic-tran", Tolerance::new(1e-6, SMOOTH_RTOL)),
    ("rc-ic-tran", Tolerance::new(1e-6, SMOOTH_RTOL)),
    ("wave-pulse", Tolerance::new(1e-5, SMOOTH_RTOL)),
    ("wave-sin", Tolerance::new(1e-5, SMOOTH_RTOL)),
    ("wave-pwl", Tolerance::new(1e-5, SMOOTH_RTOL)),
    ("wave-exp", Tolerance::new(1e-5, SMOOTH_RTOL)),
    (
        "coupled-inductors-tran",
        Tolerance::new(1e-12, 2e-2),
    ),
];

/// The signals whose tolerance differs from their deck's.
const PER_SIGNAL: [(&str, &str, Tolerance); 3] = [
    ("opamp-macro-tran", "v(in)", Tolerance::new(1e-6, 1e-3)),
    ("opamp-macro-tran", "i(e2)", Tolerance::new(1e-12, 8.0)),
    ("opamp-macro-tran", "i(vin)", Tolerance::new(1e-12, 8.0)),
];

/// The decks whose voltage sources are the waveform under test, with the
/// node each source holds.
const WAVEFORMS: [(&str, [(&str, &str); 2]); 4] = [
    ("wave-pulse", [("v1", "in"), ("v2", "in2")]),
    ("wave-sin", [("v1", "in"), ("v2", "in2")]),
    ("wave-pwl", [("v1", "in"), ("v2", "in2")]),
    ("wave-exp", [("v1", "in"), ("v2", "in2")]),
];

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn decks_dir() -> PathBuf {
    manifest_dir().join("tests/transient_decks")
}

/// The text of a deck, or `None` when it is not in the checkout, as in a
/// packaged crate.
fn load(path: &str) -> Option<String> {
    let path = manifest_dir().join(path);
    if !path.exists() && !manifest_dir().join("../.git").exists() {
        return None;
    }
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

fn corpus(name: &str) -> Option<String> {
    load(&format!("../corpus/decks/generic/{name}.spice"))
}

fn beside(name: &str) -> Option<String> {
    load(&format!("tests/transient_decks/{name}.sp"))
}

fn run(text: &str, method: Method, breakpoints: bool) -> TranResult {
    let deck = deck(text);
    let mut tran: Tran = deck.tran;
    tran.method = method;
    tran.breakpoints = breakpoints;
    TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial)
        .unwrap()
        .run()
        .unwrap()
}

/// The result as a plot of the form the oracle writes.
fn plot(result: &TranResult) -> Plot {
    let variable = |name: &str| Variable {
        name: name.to_owned(),
        kind: String::new(),
        extra: Vec::new(),
    };
    let n = result.names().len();
    let points = result.times().len();
    let mut variables = vec![variable("time")];
    let mut columns = vec![result.times().to_vec()];
    for (k, name) in result.names().iter().enumerate() {
        variables.push(variable(name));
        columns.push((0..points).map(|p| result.values()[p * n + k]).collect());
    }
    Plot {
        title: String::new(),
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["real".to_owned()],
        n_points: points,
        variables,
        data: Data::Real(columns),
    }
}

/// Compares `actual` with the oracle's `name.raw` on every vector the
/// oracle saved.
/// The decks compared over a window only: the time both plots are cut at.
const WINDOW: [(&str, f64); 1] = [("opamp-macro-tran", 150e-6)];

fn against_oracle(name: &str, actual: &Plot, tolerance: Tolerance) -> Comparison {
    let reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
    let mut reference = reference;
    let mut actual = actual.clone();
    if let Some(&(_, limit)) = WINDOW.iter().find(|&&(deck, _)| deck == name) {
        truncate(&mut reference, limit);
        truncate(&mut actual, limit);
    }
    let reference = &reference;
    let actual = &actual;
    let saved = reference.variables[1..]
        .iter()
        .map(|v| v.name.clone())
        .collect();
    let options = CompareOptions {
        signals: Some(saved),
        default: tolerance,
        per_signal: PER_SIGNAL
            .iter()
            .filter(|(deck, _, _)| *deck == name)
            .map(|(_, signal, tolerance)| (signal.to_string(), *tolerance))
            .collect(),
        ..CompareOptions::default()
    };
    compare(&reference, actual, &options).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn texts(name: &str) -> Option<String> {
    corpus(name).or_else(|| beside(name))
}

#[test]
fn decks_match_the_oracle() {
    for (name, tolerance) in DECKS {
        let Some(text) = texts(name) else {
            continue;
        };
        for method in [Method::Trapezoidal, Method::Gear2] {
            let comparison = against_oracle(name, &plot(&run(&text, method, true)), tolerance);
            assert!(
                comparison.passed(),
                "{name} {method:?}: {}",
                summary(&comparison)
            );
        }
    }
}

/// The worst sample of each failing signal.
fn summary(comparison: &Comparison) -> String {
    comparison
        .failed()
        .map(|signal| {
            let worst = signal.worst.map_or_else(
                || "none".to_owned(),
                |w| format!("at {:e}: |{:e}| > {:e}", w.x, w.abs, w.limit),
            );
            format!(
                "{}: {} of {} samples, {}",
                signal.name, signal.n_failed, comparison.n_samples, worst
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[test]
fn the_negative_control_fails_without_breakpoints() {
    let Some(text) = beside("narrow-pulse-tran") else {
        return;
    };
    let tolerance = Tolerance::new(1e-5, 1e-2);
    let with = against_oracle("narrow-pulse-tran", &plot(&run(&text, Method::Trapezoidal, true)), tolerance);
    assert!(with.passed(), "{}", summary(&with));
    let result = run(&text, Method::Trapezoidal, true);
    let peak = result.signal("v(out)").unwrap().into_iter().fold(0.0, f64::max);
    assert!(peak > 1.08e-2 && peak < 1.10e-2, "the pulse is seen: {peak:e}");
    let without = against_oracle(
        "narrow-pulse-tran",
        &plot(&run(&text, Method::Trapezoidal, false)),
        tolerance,
    );
    assert!(!without.passed(), "the pulse was not missed without breakpoints");
}

#[test]
fn every_waveform_matches_the_oracle_point_by_point() {
    /// The oracle's values are the waveform evaluated exactly, as ours:
    /// the difference is the round-off of two maths libraries.
    const ATOL: f64 = 1e-12;
    const RTOL: f64 = 1e-9;
    for (name, sources) in WAVEFORMS {
        let Some(text) = beside(name) else {
            continue;
        };
        let deck = deck(&text);
        let reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
        let times = reference.scale();
        for (source, node) in sources {
            let waveform = &deck
                .sources
                .waveforms
                .iter()
                .find(|(n, _)| n == source)
                .unwrap_or_else(|| panic!("{name}: no waveform for {source}"))
                .1;
            let oracle = reference.signal(&format!("v({node})")).unwrap();
            let mut worst = 0.0_f64;
            for k in 0..times.len() {
                let (t, expected) = (times.get(k).re, oracle.get(k).re);
                let error = (waveform.value(t) - expected).abs();
                assert!(
                    error <= ATOL + RTOL * expected.abs(),
                    "{name} {source} at t = {t:e}: {} against {expected:e}",
                    waveform.value(t)
                );
                worst = worst.max(error);
            }
            assert!(worst < ATOL, "{name} {source}: {worst:e}");
        }
    }
}
/// Keeps the points at or before `limit`.
fn truncate(plot: &mut Plot, limit: f64) {
    if let Data::Real(columns) = &mut plot.data {
        let keep = columns[0].partition_point(|&t| t <= limit);
        for column in columns.iter_mut() {
            column.truncate(keep);
        }
        plot.n_points = keep;
    }
}
