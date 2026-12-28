//! Transient waveforms of circuits with device blocks agree with the
//! oracle.
//!
//! `tests/transient_nonlinear_decks/*.sp` are three decks of the oracle's
//! own devices that `update_expected.sh` beside them runs through the
//! pinned oracle (`tools/oracle/ngspice`, ngspice-47), and the `.raw`
//! files hold what it wrote: a half-wave rectifier with an RC load, a
//! pulse-driven diode clamp and a circuit with a behavioural capacitor of
//! nonlinear charge that starts from a biased operating point. The test
//! builds each circuit here from the blocks in `tests/common`, with the
//! blocks placed by [`TransientAnalysis::with_blocks`], and compares every
//! waveform the oracle saved with `capsaicin-diff` on the union of the two
//! time grids, as `transient_oracle.rs` does for linear decks.
//!
//! The conventions the decks reconcile:
//!
//! - **The diode.** `Diode` follows the oracle's diode without series
//!   resistance, junction capacitance or breakdown, which is what the
//!   decks' `.model` cards give with their defaults; the oracle's `gmin`
//!   is the block's.
//! - **The charge.** The oracle expands a behavioural capacitor into an
//!   internal inductor and node: the inductor's current is the charge
//!   (5.9 nC at the initial point, `1n (v + v^2)` at 1.98 V) and the
//!   node's voltage its current. The charge of the block, evaluated at
//!   the accepted voltages, is compared with that current as the signal
//!   `q(out)`; the node is not a terminal quantity and is left out.
//! - **The initial point.** The operating point of a circuit with blocks
//!   uses each source's waveform value at time zero. The charge deck assigns
//!   0 V DC and starts its pulse at 2 V.

use capsaicin::mna::{Assembly, Circuit};
use capsaicin::transient::{Method, Sources, Tran, TranResult, TransientAnalysis, Waveform};
use capsaicin_diff::compare::{compare, CompareOptions, Comparison, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};
use common::{Charge, Diode, KELVIN};
use std::path::{Path, PathBuf};

mod common;

/// The committed tolerance of each deck: a sample passes when
/// `|ours - oracle| <= atol + rtol * |oracle|`, in volts, amperes or
/// coulombs. See docs/transient.md for the error budget of each deck.
const DECKS: [(&str, Tolerance); 3] = [
    ("rectifier-rc-load", Tolerance::new(1e-4, 1e-3)),
    ("diode-clamp-pulse", Tolerance::new(5e-4, 1e-3)),
    ("nonlinear-charge-bias", Tolerance::new(1e-6, 1e-3)),
];

/// The signals whose tolerance differs from their deck's.
const PER_SIGNAL: [(&str, &str, Tolerance); 4] = [
    ("rectifier-rc-load", "i(v1)", Tolerance::new(1e-8, 0.2)),
    ("diode-clamp-pulse", "i(v1)", Tolerance::new(1e-6, 1e-3)),
    ("nonlinear-charge-bias", "i(v1)", Tolerance::new(1e-8, 1e-3)),
    (
        "nonlinear-charge-bias",
        "q(out)",
        Tolerance::new(1e-15, 1e-3),
    ),
];

/// The circuit tolerances every deck carries in its `.options` card and
/// its `Tran` here: `reltol`, `vntol` and `abstol`. At the defaults the
/// integration error of either simulator at a diode's turn-on is several
/// times the difference of the two interpolated grids; at these it is
/// below them, so the tolerances bound interpolation alone.
const TOLERANCES: [f64; 3] = [1e-6, 1e-9, 1e-15];
fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/transient_nonlinear_decks")
}

/// The circuit of one deck and its blocks, as the deck's comment says.
fn build(
    name: &str,
) -> (
    Assembly,
    Vec<Box<dyn capsaicin::newton::Block>>,
    Vec<Vec<usize>>,
) {
    let mut circuit = Circuit::new();
    let mut blocks: Vec<Box<dyn capsaicin::newton::Block>> = Vec::new();
    let mut instances = Vec::new();
    fn diode(circuit: &mut Circuit, name: &str, a: &str, b: &str) {
        circuit.nonlinear(name, [a, b]);
    }
    match name {
        "rectifier-rc-load" => {
            circuit
                .voltage_source("v1", "in", "0", 0.0)
                .resistor("r1", "out", "0", 10e3)
                .capacitor("c1", "out", "0", 1e-6);
            diode(&mut circuit, "d1", "in", "out");
            blocks.push(Box::new(Diode::new(vec![1e-14], vec![1.0], KELVIN, true)));
            instances.push(vec![0]);
        }
        "diode-clamp-pulse" => {
            circuit
                .voltage_source("v1", "in", "0", -5.0)
                .resistor("r1", "in", "out", 1e3)
                .resistor("r2", "out", "0", 10e3)
                .capacitor("c1", "out", "0", 1e-9);
            diode(&mut circuit, "d1", "out", "0");
            blocks.push(Box::new(Diode::new(vec![1e-14], vec![1.0], KELVIN, true)));
            instances.push(vec![0]);
        }
        "nonlinear-charge-bias" => {
            circuit
                .voltage_source("v1", "in", "0", 0.0)
                .resistor("r1", "in", "out", 10e3)
                .resistor("r2", "out", "0", 1e6);
            circuit.nonlinear("cq1", ["out", "0"]);
            blocks.push(Box::new(Charge { c: 1e-9, k: 1.0 }));
            instances.push(vec![0]);
        }
        other => panic!("no deck called {other}"),
    }
    let assembly = circuit.assemble().unwrap();
    (assembly, blocks, instances)
}

/// The card and sources of one deck.
fn card(name: &str) -> (Tran, Sources) {
    let (tstep, tstop, waveform) = match name {
        "rectifier-rc-load" => (
            10e-6,
            2e-3,
            Waveform::sin(0.0, 5.0, Some(1e3), None, None, None, 2e-3),
        ),
        "diode-clamp-pulse" => (
            0.5e-6,
            40e-6,
            Waveform::pulse(
                -5.0,
                5.0,
                Some(5e-6),
                Some(1e-6),
                Some(1e-6),
                Some(10e-6),
                Some(30e-6),
                0.5e-6,
                40e-6,
            ),
        ),
        "nonlinear-charge-bias" => (
            1e-6,
            80e-6,
            Waveform::pulse(
                2.0,
                4.0,
                Some(5e-6),
                Some(10e-6),
                Some(10e-6),
                Some(20e-6),
                Some(80e-6),
                1e-6,
                80e-6,
            ),
        ),
        other => panic!("no deck called {other}"),
    };
    // The decks name their step ceilings: 2 us for the rectifier, where
    // the diode current rises six decades at each turn-on, and 25 ns for
    // the clamp, whose edges move the output by 5 V in a microsecond.
    let tmax = match name {
        "rectifier-rc-load" => Some(2e-6),
        "diode-clamp-pulse" => Some(25e-9),
        _ => None,
    };
    (
        Tran {
            tmax,
            ..Tran::new(tstep, tstop)
        },
        Sources::new([("v1", waveform.unwrap())]),
    )
}

fn run(name: &str, method: Method) -> TranResult {
    let (assembly, blocks, instances) = build(name);
    let (mut tran, sources) = card(name);
    tran.method = method;
    tran.reltol = TOLERANCES[0];
    tran.vntol = TOLERANCES[1];
    tran.abstol = TOLERANCES[2];
    let placed: Vec<(&dyn capsaicin::newton::Block, &[usize])> = blocks
        .iter()
        .zip(&instances)
        .map(|(block, instances)| (block.as_ref(), instances.as_slice()))
        .collect();
    let mut analysis =
        TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &placed)
            .unwrap();
    analysis.run().unwrap()
}

/// The result as a plot of the form the oracle writes.
fn plot(name: &str, result: &TranResult) -> Plot {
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
    if name == "nonlinear-charge-bias" {
        // The charge of the block at the accepted voltages, `1n (v + v^2)`.
        let out = result.signal("v(out)").unwrap();
        variables.push(variable("q(out)"));
        columns.push(out.iter().map(|&v| 1e-9 * (v + v * v)).collect());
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

/// The oracle's saved signals of `name`, with the block's charge in
/// place of the behavioural capacitor's internal node.
fn saved(reference: &Plot) -> Vec<String> {
    reference.variables[1..]
        .iter()
        .map(|v| match v.name.as_str() {
            "i(lcq1)" => "q(out)".to_owned(),
            "v(cq1_int1)" => String::new(),
            other => other.to_owned(),
        })
        .filter(|s| !s.is_empty())
        .collect()
}

fn against_oracle(name: &str, actual: Plot, tolerance: Tolerance) -> Comparison {
    let mut reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
    let last = |p: &Plot| p.scale().get(p.n_points - 1).re;
    assert!(
        (last(&actual) / last(&reference) - 1.0).abs() < 1e-12,
        "{name}: missing end of run"
    );
    // The internal inductor of the behavioural capacitor carries the charge.
    if let Some(v) = reference.variables.iter_mut().find(|v| v.name == "i(lcq1)") {
        v.name = "q(out)".to_owned();
    }
    let saved = saved(&reference);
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
    let print = std::env::var_os("CAPSAICIN_TRAN_PRINT_DEVIATION").is_some();
    let mut failed = Vec::new();
    for (name, tolerance) in DECKS {
        for method in [Method::Trapezoidal, Method::Gear2] {
            let comparison = against_oracle(name, plot(name, &run(name, method)), tolerance);
            if print || !comparison.passed() {
                eprintln!("{name} {method:?}: {}", summary(&comparison));
            }
            if !comparison.passed() {
                failed.push(format!("{name} {method:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// The worst sample of each signal, with the share of its tolerance.
fn summary(comparison: &Comparison) -> String {
    comparison
        .signals
        .iter()
        .map(|signal| {
            let worst = signal.worst.map_or_else(
                || "none".to_owned(),
                |w| {
                    format!(
                        "at {:e}: |{:e}| over {:e} ({:.3})",
                        w.x,
                        w.abs,
                        w.limit,
                        w.abs / w.limit
                    )
                },
            );
            format!(
                "{}: {} of {} samples failed, max absolute error {:e}, worst failure {}",
                signal.name, signal.n_failed, comparison.n_samples, signal.max_abs, worst
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}
