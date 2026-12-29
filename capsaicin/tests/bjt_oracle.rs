//! The bipolar transistor agrees with the oracle.
//!
//! `tests/bjt_decks/*.sp` are decks of the oracle's built-in Gummel-Poon
//! transistor. The `.expected` file of a static deck holds the current of
//! every voltage source at the operating point and at each AC frequency,
//! written by the pinned oracle (`tools/oracle/ngspice`, ngspice-47); the
//! `.raw` file of the transient deck holds its waveforms. Each deck is read
//! here (`tests/bjt_support`), solved with [`capsaicin::bjt::BjtBlock`] and
//! compared. `pdk_*.sp` decks take a transistor from an open PDK and are
//! skipped when its `$CAPSAICIN_PDK_<ID>` variable is unset.
//!
//! # Tolerances
//!
//! A sample passes when `|ours - oracle| <= atol + rtol * |oracle|`.
//!
//! | Quantity | `rtol` | `atol` |
//! |---|---|---|
//! | operating-point current | `1e-6` | `1e-14` A |
//! | AC current, each of real and imaginary part against the magnitude | `1e-5` | `1e-14` A |
//! | `tran_switch` node voltages | `1e-3` | `5e-3` V |
//! | `tran_switch` source currents | `1e-3` | `2e-5` A |
//! | `tran_phase` source currents | `1e-3` | `1e-6` A |
//!
//! The current floor is the round-off of a current that is a difference of
//! two node voltages over a series resistance, in either simulator.
//!
//! Regenerate with `tests/bjt_decks/update_expected.sh`; compare with a live
//! oracle by
//! `CAPSAICIN_NGSPICE=tools/oracle/ngspice cargo test -p capsaicin --test bjt_oracle -- --ignored`.

use std::fs;
use std::path::PathBuf;

use capsaicin::ac::{AcAnalysis, AcError};
use capsaicin::bjt::{BjtBlock, Environment, Instance, Model, Polarity};
use capsaicin::mna::Circuit;
use capsaicin::newton::{Block, Charges, DelayedGain, Linearized, OperatingPoint, Options};
use capsaicin::transient::{Method, Sources, Tran, TranResult, TransientAnalysis};
use capsaicin_diff::compare::{compare, CompareOptions, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};

mod bjt_support;
use bjt_support::{decks_dir, read, Deck};

mod rederive;
use rederive::rederive;

const RTOL: f64 = 1e-6;
const AC_RTOL: f64 = 1e-5;
const ATOL: f64 = 1e-14;
/// The transient deck's `(atol, rtol)` for node voltages, peaks of 5 V, and
/// for source currents, peaks of 5 mA.
const TRANSIENT_VOLTAGE: Tolerance = Tolerance::new(5e-3, 1e-3);
const TRANSIENT_CURRENT: Tolerance = Tolerance::new(2e-5, 1e-3);
const PHASE_CURRENT: Tolerance = Tolerance::new(1e-6, 1e-3);

fn exact() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-12,
        vntol: 1e-15,
        ..Options::default()
    }
}

fn decks() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(decks_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

/// Solves a static deck and compares every line of its expected file.
fn compare_static(name: &str, deck: &Deck, expected: &str) -> Vec<String> {
    let mut options = exact();
    if let Some(gmin) = deck.gmin {
        options.gmin = gmin;
    }
    let mut op = OperatingPoint::new(&deck.assembly, &options);
    for (block, instances) in &deck.blocks {
        op.block(block, instances).unwrap();
    }
    op.solve().unwrap_or_else(|e| panic!("{name}: {e}"));
    let ac = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&deck.frequencies)
        .unwrap();

    let mut failures = Vec::new();
    let mut seen = 0;
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let source = &fields[1][2..fields[1].len() - 1];
        let oracle: Vec<f64> = fields[2..].iter().map(|v| v.parse().unwrap()).collect();
        seen += 1;
        let (ours, rtol) = if fields[0] == "op" {
            (vec![op.branch_current(source).unwrap()], RTOL)
        } else {
            let frequency: f64 = fields[0].parse().unwrap();
            let point = deck
                .frequencies
                .iter()
                .position(|&f| f == frequency)
                .unwrap();
            let current = ac.signal(&format!("i({source})")).unwrap()[point];
            (vec![current.re, current.im], AC_RTOL)
        };
        let magnitude = oracle.iter().map(|v| v * v).sum::<f64>().sqrt();
        for (ours, oracle) in ours.iter().zip(&oracle) {
            let limit = ATOL + rtol * magnitude;
            if (ours - oracle).abs() > limit {
                failures.push(format!(
                    "{name} {} {}: {ours:e} here, {oracle:e} in the oracle ({:.1} of the limit)",
                    fields[0],
                    fields[1],
                    (ours - oracle).abs() / limit
                ));
            }
        }
    }
    assert_eq!(
        seen,
        deck.sources.len() * (deck.frequencies.len() + 1),
        "{name}: values missing"
    );
    failures
}

#[test]
fn static_decks_match_the_oracle() {
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut sky130_npns = 0;
    for path in decks() {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let deck = match read(&path) {
            Ok(deck) => deck,
            Err(variable) => {
                assert!(
                    std::env::var_os("CAPSAICIN_BJT_REQUIRE_PDK").is_none(),
                    "{name}: {variable} is not set"
                );
                eprintln!("{name}: skipped, {variable} is not set");
                continue;
            }
        };
        if deck.tran.is_some() {
            continue;
        }
        let expected = fs::read_to_string(path.with_extension("expected")).unwrap();
        assert!(expected.starts_with("# ngspice-47"), "{name}");
        let found = compare_static(&name, &deck, &expected);
        if !found.is_empty() {
            failures.push(format!("== {name}: {} failures", found.len()));
            failures.extend(found.into_iter().take(200));
        }
        compared += 1;
        if name.starts_with("pdk_sky130_npn_") {
            sky130_npns += 1;
            eprintln!("{name}: compared DC and AC");
        }
    }
    if std::env::var_os("CAPSAICIN_PDK_SKY130").is_some() {
        assert_eq!(sky130_npns, 3, "expected all three pinned SKY130 NPN cards");
    }
    assert!(compared >= 24, "only {compared} decks compared");
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Re-derives the expected files from a live ngspice and checks that the
/// committed ones still match.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn committed_expected_files_match_a_live_ngspice() {
    let work = rederive(&decks_dir(), "capsaicin-bjt-decks");
    let mut checked = 0;
    for path in decks() {
        for extension in ["expected", "raw"] {
            let committed = path.with_extension(extension);
            let live = work.join(committed.file_name().unwrap());
            // A deck has one of the two, and a PDK deck whose variable is
            // unset has neither here.
            if !live.exists() {
                continue;
            }
            assert!(
                committed.exists(),
                "{} is not committed; run tests/bjt_decks/update_expected.sh",
                committed.display()
            );
            assert!(
                fs::read(&live).unwrap() == fs::read(&committed).unwrap(),
                "{}",
                committed.display()
            );
            checked += 1;
        }
    }
    assert!(checked >= 24, "only {checked} references compared");
    let _ = fs::remove_dir_all(&work);
}

fn run(deck: &Deck, method: Method) -> TranResult {
    let (mut tran, sources) = deck.tran.clone().unwrap();
    tran.method = method;
    let placed: Vec<(&dyn Block, &[usize])> = deck
        .blocks
        .iter()
        .map(|(block, instances)| (block as &dyn Block, instances.as_slice()))
        .collect();
    TransientAnalysis::with_blocks(&deck.assembly, tran, &sources, &Default::default(), &placed)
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
    let mut variables = vec![variable("time")];
    let mut columns = vec![result.times().to_vec()];
    for name in result.names() {
        variables.push(variable(name));
        columns.push(result.signal(name).unwrap());
    }
    Plot {
        title: String::new(),
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["real".to_owned()],
        n_points: result.times().len(),
        variables,
        data: Data::Real(columns),
    }
}

/// An `npn` and a `pnp` inverter driven into saturation and out again.
#[test]
fn the_switching_transient_matches_the_oracle() {
    let name = "tran_switch";
    let deck = read(&decks_dir().join(format!("{name}.sp"))).unwrap();
    let reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
    // Every saved signal but the internal nodes, which the two name
    // differently.
    let signals: Vec<String> = reference.variables[1..]
        .iter()
        .map(|v| v.name.clone())
        .filter(|n| !n.contains('#') || n.ends_with("#branch"))
        .collect();
    assert!(signals.len() >= 8, "{signals:?}");
    for method in [Method::Trapezoidal, Method::Gear2] {
        let actual = plot(&run(&deck, method));
        let last = |p: &Plot| p.scale().get(p.n_points - 1).re;
        assert!((last(&actual) / last(&reference) - 1.0).abs() < 1e-12);
        let options = CompareOptions {
            signals: Some(signals.clone()),
            default: TRANSIENT_VOLTAGE,
            per_signal: signals
                .iter()
                .filter(|s| s.starts_with("i("))
                .map(|s| (s.clone(), TRANSIENT_CURRENT))
                .collect(),
            ..CompareOptions::default()
        };
        let comparison = compare(&reference, &actual, &options).unwrap();
        for signal in &comparison.signals {
            eprintln!(
                "{name} {method:?} {}: {} of {} samples failed, max error {:e}",
                signal.name, signal.n_failed, comparison.n_samples, signal.max_abs
            );
        }
        assert!(comparison.passed(), "{name} {method:?}");
    }
}

/// Compare the lagged and control collector currents, and their common
/// base drive, throughout both edges and the intervening settled bias.
#[test]
fn excess_phase_transient_matches_the_oracle() {
    let deck = read(&decks_dir().join("tran_phase.sp")).unwrap();
    let reference = raw::read_file(decks_dir().join("tran_phase.raw")).unwrap();
    let lagged = reference.signal("i(vc)").unwrap();
    let control = reference.signal("i(vc0)").unwrap();
    assert_eq!(lagged.get(0), control.get(0));
    // The difference the phase makes must be resolved by the comparison.
    assert!((0..reference.n_points).any(|i| {
        let value = lagged.get(i).re;
        (value - control.get(i).re).abs()
            > 50.0 * (PHASE_CURRENT.atol + PHASE_CURRENT.rtol * value.abs())
    }));
    let options = CompareOptions {
        signals: Some(["i(vc)", "i(vc0)", "i(vb)"].map(str::to_owned).to_vec()),
        default: PHASE_CURRENT,
        ..Default::default()
    };
    for method in [Method::Trapezoidal, Method::Gear2] {
        let actual = run(&deck, method);
        let stop = reference.scale().get(reference.n_points - 1).re;
        assert!((actual.times().last().unwrap() / stop - 1.0).abs() < 1e-12);
        let comparison = compare(&reference, &plot(&actual), &options).unwrap();
        assert!(comparison.passed(), "{method:?}: {comparison:#?}");
    }
}

/// A capacitor whose block asks for gmin only while stepping, as a compiled
/// model does. Between a node and an otherwise floating one, it makes the
/// DC system singular and starts the run through the charge-based fallback.
struct FloatingCapacitor(f64);

impl Block for FloatingCapacitor {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
    }

    fn gmin_only_while_stepping(&self) -> bool {
        true
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let charge = self.0 * (v[0] - v[1]);
        for (row, sign) in [(0, 1.0), (1, -1.0)] {
            out.set_charge(row, 0, sign * charge);
            out.set_capacitance(row, 0, 0, sign * self.0);
            out.set_capacitance(row, 1, 0, -sign * self.0);
        }
    }
}

/// The charge-based startup of a singular DC circuit solves for the steady
/// state: excess phase must not hold its provisional zero-bias current.
#[test]
fn excess_phase_follows_the_bias_through_a_charge_based_startup() {
    let solve = |ptf: f64, method: Method| {
        let model = Model::new(
            Polarity::Npn,
            [("is", 1e-15), ("bf", 100.0), ("tf", 1e-9), ("ptf", ptf)],
        )
        .unwrap();
        let bjt = BjtBlock::new(&[(&model, &Instance::default())], Environment::default()).unwrap();
        let capacitor = FloatingCapacitor(1e-12);
        let mut circuit = Circuit::new();
        circuit.voltage_source("vb", "b", "0", 0.7);
        circuit.voltage_source("vcc", "cc", "0", 1.0);
        circuit.resistor("rc", "cc", "c", 1e3);
        circuit.nonlinear(
            "q",
            bjt.connections(0, ["c", "b", "0", "0"], ["q#c", "q#b", "q#e"]),
        );
        circuit.nonlinear("cf", ["c", "float"]);
        let assembly = circuit.assemble().unwrap();
        let q = [assembly.nonlinear.find("q").unwrap()];
        let cf = [assembly.nonlinear.find("cf").unwrap()];
        let blocks: [(&dyn Block, &[usize]); 2] = [(&bjt, &q), (&capacitor, &cf)];
        let mut tran = Tran::new(1e-10, 1e-9);
        tran.method = method;
        let result = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &Sources::default(),
            &Default::default(),
            &blocks,
        )
        .unwrap()
        .run()
        .unwrap();
        [
            result.signal("v(c)").unwrap(),
            result.signal("i(vcc)").unwrap(),
        ]
    };
    for method in [Method::Trapezoidal, Method::Gear2] {
        let [voltage, current] = solve(0.0, method);
        let [lagged_voltage, lagged_current] = solve(20.0, method);
        // Forward active, well away from the supply.
        assert!(voltage[0] < 0.5, "{}", voltage[0]);
        for (control, lagged, tolerance) in [
            (&voltage, &lagged_voltage, 1e-6),
            (&current, &lagged_current, 1e-9),
        ] {
            // The bias is constant, so both cards hold their first value.
            for &value in control.iter().chain(lagged) {
                assert!(
                    (value - control[0]).abs() < tolerance,
                    "{method:?}: {value:e} against {:e}",
                    control[0]
                );
            }
        }
    }
}

/// With every terminal voltage prescribed, the terminal charges are the same
/// after one step and after two halves. Only the excess-phase state shows
/// that the first step is too long.
#[test]
fn the_first_step_error_weighs_the_excess_phase_state() {
    let deck = bjt_support::read_text(
        "excess phase first step",
        "\
.model q npn (is=1e-15 bf=100 tf=28.6478897565p ptf=20)
vc c 0 dc 1
vb b 0 pulse(0.65 0.95 0 1n 1n 5n 10n)
q1 c b 0 0 q
.options reltol=1e-6
.tran 1n 2n 0 1n
",
    )
    .unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = run(&deck, method);
        let first = result.times()[1];
        assert!(
            first < 9e-12,
            "{method:?} accepted a first step of {first:e}"
        );
    }
}

/// After the first step the circuit unknowns have a second-order predictor,
/// while the excess-phase states stay first order. The controller must hold
/// their own error to the tolerance while the delayed current settles.
#[test]
fn ordinary_steps_weigh_the_excess_phase_state_through_settling() {
    let current = |ceiling: &str, method: Method| {
        let deck = bjt_support::read_text(
            "excess phase settling",
            &format!(
                "\
.model q npn (is=1e-15 bf=100 tf=1n ptf=20)
vc c 0 dc 1
vb b 0 pulse(0.65 0.75 0 1n 1n 5n 10n)
q1 c b 0 0 q
.options reltol=1e-5 vntol=1e-8 abstol=1e-13
.tran 1n 3n 0 {ceiling}
"
            ),
        )
        .unwrap();
        let result = run(&deck, method);
        let (times, values) = (result.times().to_vec(), result.signal("i(vc)").unwrap());
        (times, values.to_vec())
    };
    for method in [Method::Trapezoidal, Method::Gear2] {
        let (times, values) = current("1n", method);
        let (fine_times, fine) = current("0.2p", method);
        let mut worst = 0.0_f64;
        for (&t, &i) in times.iter().zip(&values) {
            let after = fine_times
                .partition_point(|&at| at < t)
                .clamp(1, fine_times.len() - 1);
            let (t0, t1) = (fine_times[after - 1], fine_times[after]);
            let weight = (t - t0) / (t1 - t0);
            let reference = fine[after - 1] + weight * (fine[after] - fine[after - 1]);
            worst = worst.max((i - reference).abs());
        }
        assert!(worst < 8e-6, "{method:?}: i(vc) is off by {worst:e} A");
    }
}

/// A block of no instances has no states to weigh.
#[test]
fn an_empty_bjt_block_takes_the_first_step() {
    let block = BjtBlock::new(&[], Environment::default()).unwrap();
    let mut circuit = Circuit::new();
    circuit.voltage_source("v", "a", "0", 1.0);
    circuit.resistor("r", "a", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    let result = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(1e-9, 1e-8),
        &Sources::default(),
        &Default::default(),
        &[(&block as &dyn Block, &[][..])],
    )
    .unwrap()
    .run()
    .unwrap();
    let current = result.signal("i(v)").unwrap();
    assert!(current.iter().all(|i| (i + 1e-3).abs() < 1e-12));
}

/// Conductances of 1 mS whose delayed gain the test chooses for each lane.
struct DelayedConductance([([usize; 2], [usize; 2]); 2]);

impl Block for DelayedConductance {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
        for lane in 0..out.lanes() {
            for row in 0..2 {
                for col in 0..2 {
                    let g = if row == col { 1e-3 } else { -1e-3 };
                    out.set_conductance(row, col, lane, g);
                }
            }
        }
    }

    fn delayed_gain(&self, lane: usize, _linearized: &Linearized) -> Option<DelayedGain> {
        let (output, input) = self.0[lane];
        Some(DelayedGain {
            output,
            input,
            gain: 1e-3,
            delay: 0.5e-9,
        })
    }
}

/// A terminal past the instance would index the next instance's matrix slots.
#[test]
fn ac_setup_rejects_a_delayed_gain_on_a_missing_terminal() {
    let mut circuit = Circuit::new();
    for (source, node, resistor, device) in [("v0", "a0", "r0", "x0"), ("v1", "a1", "r1", "x1")] {
        let inner = format!("{node}i");
        circuit.voltage_source(source, node, "0", 1.0);
        circuit.resistor(resistor, node, inner.as_str(), 1e3);
        circuit.nonlinear(device, [inner.as_str(), "0"]);
    }
    let assembly = circuit.assemble().unwrap();
    let instances = ["x0", "x1"].map(|name| assembly.nonlinear.find(name).unwrap());
    let valid = ([0, 1], [0, 1]);
    for (lane, name) in ["x0", "x1"].into_iter().enumerate() {
        for position in 0..4 {
            let mut terminals = [0, 1, 0, 1];
            terminals[position] = 2;
            let [p, n, a, b] = terminals;
            let mut stamps = [valid; 2];
            stamps[lane] = ([p, n], [a, b]);
            let block = DelayedConductance(stamps);
            let options = exact();
            let mut op = OperatingPoint::new(&assembly, &options);
            op.block(&block, &instances).unwrap();
            op.solve().unwrap();
            let error = AcAnalysis::around(&op).err();
            assert_eq!(
                error,
                Some(AcError::DelayedTerminal {
                    instance: name.to_string(),
                    terminal: 2,
                })
            );
        }
    }
}

/// The trait call with the buffer a BJT without excess phase asks for.
#[test]
fn a_bjt_without_excess_phase_accepts_an_empty_state_buffer() {
    let model = Model::new(Polarity::Npn, [("is", 1e-15)]).unwrap();
    let block = BjtBlock::new(&[(&model, &Instance::default())], Environment::default()).unwrap();
    assert_eq!(block.transient_states(), 0);
    let voltages = vec![0.0; block.terminals()];
    let mut out = Linearized::new(block.terminals(), 1);
    block.evaluate(&voltages, 0.0, &mut out);
    let evaluated = out.clone();
    block.update_transient(&voltages, None, &mut [], &mut out);
    block.update_transient(&voltages, Some((1e-12, &[])), &mut [], &mut out);
    assert_eq!(out, evaluated);
}
