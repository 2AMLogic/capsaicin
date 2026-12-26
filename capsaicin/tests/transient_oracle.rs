//! Transient waveforms agree with the oracle.
//!
//! `tests/transient_decks/*.raw` holds what the pinned oracle
//! (`tools/oracle/ngspice`, ngspice-47) wrote for the four transient decks
//! of `corpus/decks/generic/` that hold linear elements only, and for the
//! decks beside them: `rc-uic-tran` (`uic`, `ic=` on a capacitor and an
//! inductor, and `.ic`), `rc-ic-tran` (`.ic` without `uic`), one deck per
//! waveform, a coupled inductor pair and a pulse much narrower than the
//! largest step. The balanced-capacitor deck checks a load current that
//! shares a node with two capacitors carrying opposite currents.
//! `update_expected.sh` regenerates the plots. Each deck is run
//! here from its own `.tran` card and compared with `capsaicin-diff`,
//! which interpolates both runs onto the union of their times: the
//! waveforms are compared, not the step sequences.

use capsaicin::transient::{Method, TranResult, TransientAnalysis};
use capsaicin_diff::compare::{compare, CompareOptions, Comparison, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};
use std::path::{Path, PathBuf};

#[path = "transient/deck.rs"]
mod transient;
use transient::deck;

/// The committed tolerance of each deck: a sample passes when
/// `|ours - oracle| <= atol + rtol * |oracle|`, in volts or amperes.
/// See docs/transient.md for the error budget of each deck.
const DECKS: [(&str, Tolerance); 13] = [
    ("rc-step-tran", Tolerance::new(5e-6, 1e-4)),
    ("rc-ladder-40-tran", Tolerance::new(5e-7, 1e-4)),
    ("rlc-ringdown-tran", Tolerance::new(3e-6, 1e-3)),
    ("opamp-macro-tran", Tolerance::new(1e-9, 0.2)),
    ("opamp-refined", Tolerance::new(2e-7, 0.003)),
    ("rc-uic-tran", Tolerance::new(1e-9, 1e-6)),
    ("rc-ic-tran", Tolerance::new(1e-11, 1e-7)),
    ("wave-pulse", Tolerance::new(1e-12, 1e-10)),
    ("wave-sin", Tolerance::new(2e-6, 1e-3)),
    ("wave-pwl", Tolerance::new(1e-12, 1e-10)),
    ("wave-exp", Tolerance::new(1e-5, 1e-2)),
    ("coupled-inductors-tran", Tolerance::new(5e-9, 2e-2)),
    ("balanced-capacitor-currents", Tolerance::new(1e-10, 0.0)),
];

/// The signals whose tolerance differs from their deck's.
const PER_SIGNAL: [(&str, &str, Tolerance); 7] = [
    ("rc-step-tran", "i(v1)", Tolerance::new(1e-9, 1e-4)),
    ("rlc-ringdown-tran", "i(l1)", Tolerance::new(1e-7, 1e-3)),
    ("opamp-macro-tran", "v(in)", Tolerance::new(1e-6, 1e-3)),
    ("opamp-macro-tran", "i(e2)", Tolerance::new(5e-9, 0.2)),
    ("opamp-macro-tran", "i(vin)", Tolerance::new(5e-9, 0.2)),
    ("opamp-refined", "i(e2)", Tolerance::new(1e-10, 0.003)),
    ("opamp-refined", "i(vin)", Tolerance::new(1e-10, 0.003)),
];

/// The decks whose voltage sources are the waveform under test, with the
/// node each source holds.
const WAVEFORMS: [(&str, [(&str, &str); 2]); 4] = [
    ("wave-pulse", [("v1", "in"), ("v2", "in2")]),
    ("wave-sin", [("v1", "in"), ("v2", "in2")]),
    ("wave-pwl", [("v1", "in"), ("v2", "in2")]),
    ("wave-exp", [("v1", "in"), ("v2", "in2")]),
];

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/transient_decks")
}

fn run(text: &str, method: Method, breakpoints: bool) -> TranResult {
    let deck = deck(text);
    let mut tran = deck.tran;
    tran.method = method;
    tran.breakpoints = breakpoints;
    // The secondary response is almost quadratic on the 1 ns ramp.
    // Its small third derivative allows long steps, yet a line through
    // their endpoints can miss the curvature. Limit growth for sampling.
    if !deck.assembly.couplings.is_empty() {
        tran.max_growth = 1.25;
    }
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
fn against_oracle(name: &str, mut actual: Plot, tolerance: Tolerance) -> Comparison {
    let mut reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
    let last = |p: &Plot| p.scale().get(p.n_points - 1).re;
    assert!(
        (last(&actual) / last(&reference) - 1.0).abs() < 1e-12,
        "{name}: missing end of run"
    );
    // The unmodified positive-feedback deck is very sensitive to the
    // integration step. Check start-up on the original grid and the full
    // 3 ms on both methods with a common 100 ns ceiling (opamp-refined).
    if name == "opamp-macro-tran" {
        truncate(&mut reference, 150e-6);
        truncate(&mut actual, 150e-6);
    }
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
    compare(&reference, &actual, &options).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn decks_match_the_oracle() {
    let mut failed = Vec::new();
    for (name, tolerance) in DECKS {
        let Some(text) = transient::text(name) else {
            continue;
        };
        for method in [Method::Trapezoidal, Method::Gear2] {
            let comparison = against_oracle(name, plot(&run(&text, method, true)), tolerance);
            if !comparison.passed() {
                failed.push(format!("{name} {method:?}: {}", summary(&comparison)));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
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
    let Some(text) = transient::text("narrow-pulse-tran") else {
        return;
    };
    let tolerance = Tolerance::new(1e-5, 1e-2);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = run(&text, method, true);
        let with = against_oracle("narrow-pulse-tran", plot(&result), tolerance);
        assert!(with.passed(), "{method:?}: {}", summary(&with));
        let peak = result
            .signal("v(out)")
            .unwrap()
            .into_iter()
            .fold(0.0, f64::max);
        assert!(
            (1.08e-2..1.10e-2).contains(&peak),
            "{method:?}: peak {peak:e}"
        );
        let missed = run(&text, method, false);
        assert!(missed.signal("v(out)").unwrap().iter().all(|&v| v == 0.0));
        let without = against_oracle("narrow-pulse-tran", plot(&missed), tolerance);
        assert!(
            !without.passed(),
            "{method:?}: the pulse was not missed without breakpoints"
        );
    }
}

#[test]
fn every_waveform_matches_the_oracle_point_by_point() {
    /// The oracle's values are the waveform evaluated exactly, as ours:
    /// the difference is the round-off of two maths libraries.
    const ATOL: f64 = 1e-12;
    for (name, sources) in WAVEFORMS {
        let Some(text) = transient::text(name) else {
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
            for k in 0..times.len() {
                let (t, expected) = (times.get(k).re, oracle.get(k).re);
                let error = (waveform.value(t) - expected).abs();
                assert!(
                    error < ATOL,
                    "{name} {source} at t = {t:e}: {} against {expected:e}",
                    waveform.value(t)
                );
            }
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
