//! The time-integral operator `idt` of generated devices, in a circuit: the
//! operating point, the AC analysis around it and the transient, against the
//! oracle and against the equations of LRM 4.5.4.
//!
//! The decks in `tests/idt_decks` compile the same fixtures with OpenVAF and
//! run them in ngspice-47; `tests/idt_decks/update_expected.sh` records the
//! `.expected` files.

mod common;

use std::f64::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_verilog_a_devices::generated::smoke_dual::{SmokeDual, SmokeDualInstance};
use capsaicin_verilog_a_devices::generated::smoke_equilibrium::{
    SmokeEquilibrium, SmokeEquilibriumInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_follower::{
    SmokeFollower, SmokeFollowerInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_guards::{SmokeGuards, SmokeGuardsInstance};
use capsaicin_verilog_a_devices::generated::smoke_integrator::{
    SmokeIntegrator, SmokeIntegratorInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_reset::{SmokeReset, SmokeResetInstance};
use capsaicin_verilog_a_devices::Argument;

const KELVIN: f64 = 300.15;

fn integrator() -> SmokeIntegrator {
    SmokeIntegrator::from_instances(&[SmokeIntegratorInstance::bind(KELVIN, &[]).unwrap()]).unwrap()
}

fn equilibrium() -> SmokeEquilibrium {
    SmokeEquilibrium::from_instances(&[SmokeEquilibriumInstance::bind(KELVIN, &[]).unwrap()])
        .unwrap()
}

fn reset() -> SmokeReset {
    SmokeReset::from_instances(&[SmokeResetInstance::bind(KELVIN, &[]).unwrap()]).unwrap()
}

fn dual(overrides: &[(&str, f64)]) -> SmokeDual {
    let overrides: Vec<_> = overrides
        .iter()
        .map(|&(name, value)| (name, Argument::from(value)))
        .collect();
    SmokeDual::from_instances(&[SmokeDualInstance::bind(KELVIN, &overrides).unwrap()]).unwrap()
}

/// A source of a deck: its name, node, operating-point value, whether it
/// drives the AC analysis, and its waveform in time.
struct Source {
    name: &'static str,
    node: &'static str,
    dc: f64,
    ac: bool,
    wave: Option<Waveform>,
}

fn dc(name: &'static str, node: &'static str, value: f64) -> Source {
    Source {
        name,
        node,
        dc: value,
        ac: false,
        wave: None,
    }
}

fn ac(source: Source) -> Source {
    Source { ac: true, ..source }
}

fn sine(name: &'static str, node: &'static str, vo: f64, va: f64, freq: f64, stop: f64) -> Source {
    let wave = Waveform::sin(vo, va, Some(freq), None, None, None, stop).unwrap();
    Source {
        wave: Some(wave),
        ..dc(name, node, vo)
    }
}

fn pulse(name: &'static str, node: &'static str, width: f64, stop: f64) -> Source {
    let wave = Waveform::pulse(
        0.0,
        1.0,
        Some(1e-3),
        Some(1e-6),
        Some(1e-6),
        Some(width),
        Some(10e-3),
        20e-6,
        stop,
    )
    .unwrap();
    Source {
        wave: Some(wave),
        ..dc(name, node, 0.0)
    }
}

/// The circuit of a deck: the device over `terminals`, its sources, and a
/// 1 MOhm load on each of `loads`.
fn circuit(terminals: &[&str], sources: &[Source], loads: &[&str]) -> Assembly {
    let mut circuit = Circuit::new();
    for source in sources {
        if source.ac {
            let spec = Ac {
                magnitude: 1.0,
                phase_deg: 0.0,
            };
            circuit.voltage_source_ac(source.name, source.node, "0", source.dc, spec);
        } else {
            circuit.voltage_source(source.name, source.node, "0", source.dc);
        }
    }
    for load in loads {
        circuit.resistor(format!("r{load}"), *load, "0", 1e6);
    }
    circuit.nonlinear("n1", terminals.iter().copied());
    circuit.assemble().unwrap()
}

/// The rows of an expected file: the abscissa, then the values.
fn expected(name: &str) -> Vec<Vec<f64>> {
    let path = decks_dir().join(format!("{name}.expected"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    assert!(lines.next().unwrap().starts_with("# ngspice-47"), "{name}");
    let rows: Vec<Vec<f64>> = lines
        .map(|line| {
            line.split_whitespace()
                .map(|field| field.parse().expect("a float"))
                .collect()
        })
        .collect();
    assert!(rows.len() >= 7, "{name}: {} rows", rows.len());
    rows
}

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/idt_decks")
}

fn solve<'a>(assembly: &'a Assembly, block: &'a dyn Block) -> OperatingPoint<'a> {
    let options = Options {
        reltol: 1e-6,
        vntol: 1e-9,
        abstol: 1e-15,
        ..Options::default()
    };
    let mut point = OperatingPoint::new(assembly, &options);
    point.block(block, &[0]).unwrap();
    point.solve().unwrap();
    point
}

/// The complex response of `v(out)` around the operating point, at each
/// frequency.
fn response(point: &OperatingPoint, frequencies: &[f64]) -> Vec<Complex> {
    let mut ac = AcAnalysis::around(point).unwrap();
    ac.sweep(frequencies).unwrap().signal("v(out)").unwrap()
}

/// Holds our response to the deck's, within `1e-5` of its magnitude.
fn check_ac(name: &str, point: &OperatingPoint) {
    let rows = expected(name);
    let frequencies: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    for (row, ours) in rows.iter().zip(response(point, &frequencies)) {
        let oracle = Complex::new(row[1], row[2]);
        let bound = 1e-5 * oracle.magnitude() + 1e-12;
        assert!(
            (ours - oracle).magnitude() <= bound,
            "{name} at {} Hz: {ours:?} against {oracle:?}",
            row[0]
        );
    }
}

fn integrator_circuit(ac_in: bool, ac_ctl: bool) -> Assembly {
    let mut input = dc("vin", "in", 0.6);
    let mut control = dc("vctl", "ctl", 0.4);
    input.ac = ac_in;
    control.ac = ac_ctl;
    circuit(&["in", "ctl", "out", "x"], &[input, control], &["out"])
}

#[test]
fn an_initial_condition_gives_the_dc_value_and_not_the_dynamics() {
    let assembly = integrator_circuit(true, false);
    let block = integrator();
    let point = solve(&assembly, &block);
    // `start + 0.25 V(ctl)`, through the 1 Ohm of the output into 1 MOhm.
    let y = 0.6;
    assert!((point.node_voltage("x").unwrap() - y).abs() < 1e-9);
    check_ac("integrator_ac", &point);
    // jw y = k (in - y0 v(out)), with v(out) = g y.
    let g = 1.0 / (1.0 + 1e-6);
    let y0 = y * g;
    let frequencies = [10.0, 100.0, 1000.0];
    for (&f, ours) in frequencies.iter().zip(response(&point, &frequencies)) {
        let expected = Complex::new(1000.0 * g, 0.0) / Complex::new(1000.0 * y0 * g, TAU * f);
        assert!((ours - expected).magnitude() < 1e-9, "{f}: {ours:?}");
        // The DC constraint as the AC Jacobian would hold y still.
        assert!(ours.magnitude() > 0.1);
    }
    check_ac(
        "integrator_control_ac",
        &solve(&integrator_circuit(false, true), &block),
    );
}

/// The AC Jacobian needs both the dynamic integral equation and the
/// generated block's solved (zero) branch shunt.
#[test]
fn a_large_circuit_gmin_preserves_the_integrators_ac_response() {
    let block = integrator();
    let assembly = integrator_circuit(true, false);
    let options = Options {
        gmin: 1e-2,
        ..Options::default()
    };
    let mut point = OperatingPoint::new(&assembly, &options);
    point.block(&block, &[0]).unwrap();
    point.solve().unwrap();
    check_ac("integrator_ac", &point);
}

fn equilibrium_circuit(input: Source) -> Assembly {
    circuit(&["in", "out", "x"], &[input], &["out"])
}

#[test]
fn an_integral_without_an_initial_condition_starts_at_its_equilibrium() {
    let assembly = equilibrium_circuit(ac(dc("vin", "in", 10.0)));
    let block = equilibrium();
    let point = solve(&assembly, &block);
    // y + y^3 = v(in) with v(out) = g y and g close to 1: v(in) = 10, y = 2.
    assert!((point.node_voltage("out").unwrap() - 2.0).abs() < 1e-9);
    assert!((point.node_voltage("x").unwrap() - 2.000002).abs() < 1e-8);
    check_ac("equilibrium_ac", &point);
}

#[test]
fn an_integral_with_no_equilibrium_is_a_solve_failure() {
    // Nothing drives out back to in: V(in) - V(out)^3 with out pinned.
    let assembly = circuit(
        &["in", "out", "x"],
        &[dc("vin", "in", 8.0), dc("vout", "out", 1.0)],
        &[],
    );
    let block = equilibrium();
    let mut point = OperatingPoint::new(&assembly, &Options::default());
    point.block(&block, &[0]).unwrap();
    let error = point.solve().unwrap_err().to_string();
    assert!(error.contains("singular"), "{error}");
}

fn reset_circuit(input: Source, rst: Source) -> Assembly {
    circuit(&["in", "rst", "out", "x"], &[input, rst], &["out"])
}

/// While the reset is active, the increment of the value is that of the
/// initial condition, `0.25 V(in)`.
#[test]
fn an_active_reset_linearizes_to_the_initial_value() {
    let assembly = reset_circuit(ac(dc("vin", "in", 0.6)), dc("vrst", "rst", 1.0));
    let block = reset();
    let point = solve(&assembly, &block);
    assert!((point.node_voltage("x").unwrap() - 0.4).abs() < 1e-9);
    check_ac("reset_held_ac", &point);
}

/// The samples of `v` of each of `nodes` at the times of the deck.
fn transient(
    assembly: &Assembly,
    block: &dyn Block,
    sources: &[Source],
    method: Method,
    times: &[f64],
    nodes: &[&str],
    reltol: f64,
) -> (Vec<Vec<f64>>, usize, usize) {
    let stop = *times.last().unwrap();
    let mut tran = Tran::new(20e-6, stop);
    tran.method = method;
    tran.reltol = reltol;
    tran.vntol = 1e-9;
    tran.abstol = 1e-15;
    tran.tmax = Some(1e-6);
    let waves = Sources::new(
        sources
            .iter()
            .filter_map(|s| s.wave.clone().map(|wave| (s.name, wave))),
    );
    let initial = InitialConditions::default();
    let instances: &[usize] = &[0];
    let mut run =
        TransientAnalysis::with_blocks(assembly, tran, &waves, &initial, &[(block, instances)])
            .unwrap();
    let unknowns: Vec<usize> = nodes
        .iter()
        .map(|node| assembly.node_unknown(node).unwrap() as usize)
        .collect();
    let mut samples = Vec::new();
    let mut point = run.step().unwrap().expect("the initial point");
    let mut time = point.time;
    let mut values: Vec<f64> = unknowns.iter().map(|&k| point.values[k]).collect();
    for &sample in times {
        while time < sample * (1.0 - 1e-12) {
            run.cut_at(sample);
            point = run.step().unwrap().expect("a point before the stop");
            time = point.time;
            values = unknowns.iter().map(|&k| point.values[k]).collect();
        }
        assert!((time - sample).abs() <= 1e-12 * stop, "{time} {sample}");
        samples.push(values.clone());
    }
    let state = run.integration();
    (samples, state.accepted(), state.rejected())
}

/// Holds our samples to the deck's, under each method, within `bound` volts
/// away from the reset's edges.
fn check_tran(
    name: &str,
    assembly: &Assembly,
    block: &dyn Block,
    sources: &[Source],
    nodes: &[&str],
    edges: &[f64],
    bound: f64,
) {
    for (suffix, method) in [("trap", Method::Trapezoidal), ("gear", Method::Gear2)] {
        let rows = expected(&format!("{name}_{suffix}"));
        let times: Vec<f64> = rows.iter().map(|row| row[0]).collect();
        let (ours, _, _) = transient(assembly, block, sources, method, &times, nodes, 1e-6);
        let mut worst = 0.0_f64;
        let mut span = 0.0_f64;
        for (row, ours) in rows.iter().zip(&ours) {
            // The two locate a switching edge to their own steps.
            if edges.iter().any(|edge| (row[0] - edge).abs() < 3e-6) {
                continue;
            }
            for (k, &value) in ours.iter().enumerate() {
                worst = worst.max((value - row[k + 1]).abs());
                span = span.max((row[k + 1] - rows[0][k + 1]).abs());
            }
        }
        eprintln!("{name} {suffix}: worst {worst:e}, span {span:e}");
        assert!(span > 0.05, "{name}: the trace moves {span:e}");
        assert!(worst <= bound, "{name} {suffix}: {worst:e}");
    }
}

#[test]
fn an_integrator_with_an_initial_condition_follows_the_oracle_in_time() {
    let sources = [
        sine("vin", "in", 0.6, 0.4, 1e3, 4e-3),
        dc("vctl", "ctl", 0.4),
    ];
    let assembly = circuit(&["in", "ctl", "out", "x"], &sources, &["out"]);
    check_tran(
        "integrator_tran",
        &assembly,
        &integrator(),
        &sources,
        &["out"],
        &[],
        1e-4,
    );
}

#[test]
fn a_floating_capacitor_preserves_the_initial_value_of_an_integral() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vin", "in", "0", 0.0)
        .voltage_source("vrst", "rst", "0", 0.0)
        .capacitor("c1", "in", "mid", 1e-9)
        .capacitor("c2", "mid", "0", 1e-9)
        .nonlinear("n1", ["in", "rst", "out", "x"])
        .resistor("r1", "out", "0", 1e6);
    let instance = SmokeResetInstance::bind(KELVIN, &[("leak", Argument::from(0.0))]).unwrap();
    let block = SmokeReset::from_instances(&[instance]).unwrap();
    let mut input = dc("vin", "in", 0.0);
    input.wave =
        Some(Waveform::pwl(vec![(0.0, 0.0), (1e-6, 0.0), (2e-6, 1.0), (160e-6, 1.0)]).unwrap());
    let rows = expected("reset_floating_start");
    let times: Vec<_> = rows.iter().map(|row| row[0]).collect();
    assert_eq!(times.first(), Some(&0.0));
    assert_eq!(times.last(), Some(&160e-6));
    let (ours, _, _) = transient(
        &circuit.assemble().unwrap(),
        &block,
        &[input],
        Method::Trapezoidal,
        &times,
        &["out", "mid"],
        1e-6,
    );
    for (row, voltages) in rows.iter().zip(ours) {
        for (name, (actual, reference)) in ["out", "mid"].iter().zip(voltages.iter().zip(&row[1..]))
        {
            assert!(
                (actual - reference).abs() <= 1e-6,
                "v({name}) at {} s: {actual} vs {reference}",
                row[0]
            );
        }
    }
}

#[test]
fn an_equilibrium_integral_follows_the_oracle_in_time() {
    let sources = [sine("vin", "in", 1.0, 0.5, 1e3, 3e-3)];
    let assembly = circuit(&["in", "out", "x"], &sources, &["out"]);
    check_tran(
        "equilibrium_tran",
        &assembly,
        &equilibrium(),
        &sources,
        &["out"],
        &[],
        1e-4,
    );
}

#[test]
fn a_reset_holds_and_releases_as_the_oracle_does() {
    let sources = [
        sine("vin", "in", 0.6, 0.4, 700.0, 4e-3),
        pulse("vrst", "rst", 1e-3, 4e-3),
    ];
    let assembly = circuit(&["in", "rst", "out", "x"], &sources, &["out"]);
    check_tran(
        "reset_tran",
        &assembly,
        &reset(),
        &sources,
        &["out"],
        &[1.0005e-3, 2.0015e-3],
        2e-3,
    );
}

#[test]
fn two_integrals_follow_the_oracle_in_time() {
    let sources = [
        sine("vin", "in", 0.6, 0.4, 1e3, 3e-3),
        pulse("vrst", "rst", 0.5e-3, 3e-3),
    ];
    let assembly = circuit(&["in", "rst", "a", "b", "x", "y"], &sources, &["a", "b"]);
    check_tran(
        "dual_tran",
        &assembly,
        &dual(&[]),
        &sources,
        &["a", "b"],
        &[1.0005e-3, 1.5015e-3],
        2e-3,
    );
}

/// The terminal voltages of instance `lane`, a spread of values with the
/// reset well to either side of its threshold.
fn bias(terminals: &[f64]) -> impl Fn(usize, usize) -> f64 + '_ {
    move |lane, terminal| terminals[terminal] * (1.0 + 0.1 * lane as f64)
}

/// Every conductance of both linearizations, and every capacitance, is the
/// central difference of its current or charge.
fn check_derivatives(block: &dyn Block, lanes: usize, at: &[f64]) {
    let n = block.terminals();
    assert_eq!(at.len(), n);
    let v = common::voltages(lanes, n, bias(at));
    let currents = |v: &[f64], dynamic: bool| {
        let mut out = Linearized::new(n, lanes);
        if dynamic {
            block.evaluate_dynamic(v, 0.0, &mut out);
        } else {
            block.evaluate(v, 0.0, &mut out);
        }
        out
    };
    let charges = |v: &[f64]| {
        let mut out = Charges::new(n, lanes);
        block.evaluate_charge(v, &mut out);
        out
    };
    let step = 1e-6;
    let shifted = |col: usize, by: f64| {
        let mut v = v.clone();
        for lane in 0..lanes {
            v[col * lanes + lane] += by;
        }
        v
    };
    let close = |exact: f64, difference: f64, what: String| {
        let bound = 1e-6 * exact.abs().max(1.0);
        assert!(
            (exact - difference).abs() <= bound,
            "{what}: {exact} against {difference}"
        );
    };
    for col in 0..n {
        for dynamic in [false, true] {
            let here = currents(&v, dynamic);
            let above = currents(&shifted(col, step), dynamic);
            let below = currents(&shifted(col, -step), dynamic);
            for lane in 0..lanes {
                for row in 0..n {
                    let difference =
                        (above.current(row, lane) - below.current(row, lane)) / (2.0 * step);
                    close(
                        here.conductance(row, col, lane),
                        difference,
                        format!("dI{row}/dV{col}, lane {lane}, dynamic {dynamic}, at {at:?}"),
                    );
                }
            }
        }
        let here = charges(&v);
        let above = charges(&shifted(col, step));
        let below = charges(&shifted(col, -step));
        for lane in 0..lanes {
            for row in 0..n {
                let difference = (above.charge(row, lane) - below.charge(row, lane)) / (2.0 * step);
                close(
                    here.capacitance(row, col, lane),
                    difference,
                    format!("dQ{row}/dV{col}, lane {lane}, at {at:?}"),
                );
            }
        }
    }
}

#[test]
fn the_derivatives_hold_in_every_mode() {
    check_derivatives(&integrator_lanes(), 2, &[0.7, 0.3, 0.4, 0.8]);
    check_derivatives(&equilibrium(), 1, &[0.7, 0.4, 0.8]);
    for rst in [0.0, 1.0] {
        check_derivatives(&reset(), 1, &[0.7, rst, 0.4, 0.8]);
        check_derivatives(&dual(&[]), 1, &[0.7, rst, 0.2, 0.3, 0.8, -0.4]);
    }
}

fn integrator_lanes() -> SmokeIntegrator {
    let lane = |k: f64, start: f64| {
        let overrides = [("k", Argument::from(k)), ("start", Argument::from(start))];
        SmokeIntegratorInstance::bind(KELVIN, &overrides).unwrap()
    };
    SmokeIntegrator::from_instances(&[lane(1000.0, 0.5), lane(400.0, -0.3)]).unwrap()
}

/// Two instances in one block, each with two integrals, are the two
/// instances alone.
#[test]
fn lanes_and_occurrences_are_independent() {
    let instance = |ka: f64, starta: f64, startb: f64| {
        let overrides = [
            ("ka", Argument::from(ka)),
            ("starta", Argument::from(starta)),
            ("startb", Argument::from(startb)),
        ];
        SmokeDualInstance::bind(KELVIN, &overrides).unwrap()
    };
    let instances = [instance(1000.0, 0.1, -0.2), instance(300.0, 0.7, 0.9)];
    let both = SmokeDual::from_instances(&instances).unwrap();
    let at = [0.7, 1.0, 0.2, 0.3, 0.8, -0.4];
    let v = common::voltages(2, 6, bias(&at));
    let mut together = Linearized::new(6, 2);
    let mut together_charges = Charges::new(6, 2);
    both.evaluate(&v, 0.0, &mut together);
    both.evaluate_charge(&v, &mut together_charges);
    for (lane, instance) in instances.iter().enumerate() {
        let alone = SmokeDual::from_instances(std::slice::from_ref(instance)).unwrap();
        let v = common::voltages(1, 6, |_, terminal| bias(&at)(lane, terminal));
        let mut out = Linearized::new(6, 1);
        let mut charges = Charges::new(6, 1);
        alone.evaluate(&v, 0.0, &mut out);
        alone.evaluate_charge(&v, &mut charges);
        for row in 0..6 {
            assert_eq!(out.current(row, 0), together.current(row, lane));
            assert_eq!(charges.charge(row, 0), together_charges.charge(row, lane));
            assert_eq!(
                charges.integral(row, 0),
                together_charges.integral(row, lane)
            );
        }
    }
    let integral = |terminal| together_charges.integral(terminal, 0).unwrap();
    assert!(integral(4).held && !integral(5).held);
    assert_eq!(integral(4).tolerance, Some(1e-9));
    // The nature's abstol.
    assert_eq!(integral(5).tolerance, Some(1e-15));
}

/// A reset active at the initial point holds the value, and a release
/// resumes from it. Each run of the same block starts its own history.
#[test]
fn a_reset_active_at_the_start_releases_into_a_fresh_history() {
    let fall = Waveform::pwl(vec![(0.0, 1.0), (1e-3, 1.0), (1.001e-3, 0.0)]).unwrap();
    let sources = [
        dc("vin", "in", 0.6),
        Source {
            wave: Some(fall),
            ..dc("vrst", "rst", 1.0)
        },
    ];
    let assembly = circuit(&["in", "rst", "out", "x"], &sources, &["out"]);
    let block = reset();
    let times = [0.0, 0.5e-3, 1e-3, 1.5e-3, 2e-3];
    let run = || {
        transient(
            &assembly,
            &block,
            &sources,
            Method::Trapezoidal,
            &times,
            &["x"],
            1e-6,
        )
    };
    let (first, ..) = run();
    for sample in &first[..3] {
        assert!((sample[0] - 0.4).abs() < 1e-9, "{sample:?}");
    }
    assert!(first[3][0] > 0.5, "{first:?}");
    let (second, ..) = run();
    assert_eq!(first, second);
}

/// A reset that switches on a ramp, away from any breakpoint: the step is
/// cut to the switching time, and the value holds from there.
#[test]
fn a_reset_on_a_ramp_is_located_by_rejected_steps() {
    let ramp = Waveform::pwl(vec![(0.0, 0.0), (2e-3, 1.0)]).unwrap();
    let sources = [
        dc("vin", "in", 0.6),
        Source {
            wave: Some(ramp),
            ..dc("vrst", "rst", 0.0)
        },
    ];
    let assembly = circuit(&["in", "rst", "out", "x"], &sources, &["out"]);
    let times = [0.99e-3, 1.01e-3, 2e-3];
    let (samples, _, rejected) = transient(
        &assembly,
        &reset(),
        &sources,
        Method::Gear2,
        &times,
        &["x"],
        1e-6,
    );
    assert!(rejected > 0);
    assert!(samples[0][0] > 0.6, "{samples:?}");
    for sample in &samples[1..] {
        assert!((sample[0] - 0.4).abs() < 1e-9, "{samples:?}");
    }
}

/// Without an operating point, an integral starts at its initial condition.
#[test]
fn uic_starts_each_integral_at_its_initial_condition() {
    let sources = [dc("vin", "in", 0.6), dc("vrst", "rst", 0.0)];
    let assembly = circuit(&["in", "rst", "a", "b", "x", "y"], &sources, &["a", "b"]);
    let mut tran = Tran::new(20e-6, 1e-3);
    tran.uic = true;
    let block = dual(&[]);
    let instances: &[usize] = &[0];
    let mut run = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::default(),
        &InitialConditions::default(),
        &[(&block, instances)],
    )
    .unwrap();
    let x = assembly.node_unknown("x").unwrap() as usize;
    let y = assembly.node_unknown("y").unwrap() as usize;
    let initial = run.step().unwrap().unwrap();
    assert_eq!((initial.values[x], initial.values[y]), (0.1, -0.2));
}

/// `y' = ka (t / T)^2` has `y = y0 + ka t^3 / (3 T^2)`: the tolerance on the
/// integrand sets the steps and with them the error.
#[test]
fn the_tolerance_on_the_integrand_sets_the_integration_error() {
    let (ka, ramp) = (1000.0, 2e-3);
    let wave = Waveform::pwl(vec![(0.0, 0.0), (ramp, 1.0)]).unwrap();
    let sources = [
        Source {
            wave: Some(wave.clone()),
            ..dc("vin", "in", 0.0)
        },
        dc("vrst", "rst", 0.0),
    ];
    let assembly = circuit(&["in", "rst", "a", "b", "x", "y"], &sources, &["a", "b"]);
    let run = |tolerance: f64| {
        let block = dual(&[("tol", tolerance)]);
        let mut tran = Tran::new(ramp, ramp);
        // Only the integral's own tolerance holds the steps down.
        tran.reltol = 1e-12;
        tran.vntol = 1.0;
        tran.tmax = Some(ramp / 4.0);
        let waves = Sources::new([("vin", wave.clone())]);
        let instances: &[usize] = &[0];
        let mut run = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &waves,
            &InitialConditions::default(),
            &[(&block, instances)],
        )
        .unwrap();
        let result = run.run().unwrap();
        let end = *result.signal("v(x)").unwrap().last().unwrap();
        let exact = 0.1 + ka * ramp / 3.0;
        ((end - exact).abs(), result.accepted())
    };
    let (loose_error, loose_steps) = run(1.0);
    let (tight_error, tight_steps) = run(1e-4);
    eprintln!("loose {loose_error:e} in {loose_steps}, tight {tight_error:e} in {tight_steps}");
    assert!(tight_steps > 3 * loose_steps);
    assert!(tight_error < loose_error / 5.0);
}

/// An integral that drives a potential: one block with the integral's state
/// and the flow of the source, `v(out) = y` and `y' = k (in - y)`.
#[test]
fn an_integral_drives_a_potential_contribution() {
    let block = SmokeFollower::from_instances(&[SmokeFollowerInstance::bind(KELVIN, &[]).unwrap()])
        .unwrap();
    assert_eq!(block.flows(), 1);
    let step = Waveform::pwl(vec![(0.0, 1.0)]).unwrap();
    let sources = [Source {
        wave: Some(step),
        ..ac(dc("vin", "in", 1.0))
    }];
    let assembly = circuit(&["in", "out", "x", "i"], &sources, &["out"]);
    let point = solve(&assembly, &block);
    assert!((point.node_voltage("out").unwrap() - 0.25).abs() < 1e-9);
    for (&f, ours) in [10.0, 1000.0].iter().zip(response(&point, &[10.0, 1000.0])) {
        let expected = Complex::new(1000.0, 0.0) / Complex::new(1000.0, TAU * f);
        assert!((ours - expected).magnitude() < 1e-9, "{f}: {ours:?}");
    }
    let times = [0.0, 1e-3, 3e-3];
    for method in [Method::Trapezoidal, Method::Gear2] {
        let (samples, ..) = transient(&assembly, &block, &sources, method, &times, &["out"], 1e-6);
        for (&t, sample) in times.iter().zip(&samples) {
            let exact = 1.0 - 0.75 * (-1000.0 * t).exp();
            assert!((sample[0] - exact).abs() < 1e-5, "{t}: {sample:?}");
        }
    }
}

fn guards(overrides: &[(&str, f64)]) -> SmokeGuards {
    let overrides: Vec<_> = overrides
        .iter()
        .map(|&(name, value)| (name, Argument::from(value)))
        .collect();
    SmokeGuards::from_instances(&[SmokeGuardsInstance::bind(KELVIN, &overrides).unwrap()]).unwrap()
}

fn guards_circuit(sources: &[Source]) -> Assembly {
    circuit(
        // The ports, the ten integrals and the three flows.
        &[
            "ctl", "rst", "chain", "off", "tol", "rel", "y0", "y1", "y2", "y3", "y4", "y5", "y6",
            "y7", "y8", "y9", "i0", "i1", "i2",
        ],
        sources,
        &["chain", "off", "tol", "rel"],
    )
}

/// The released value is the initial condition at the release, to `reltol`,
/// though the release is at no breakpoint.
#[test]
fn a_released_integral_keeps_the_value_of_the_release() {
    let ramp = |from, to| Waveform::pwl(vec![(0.0, from), (1.0, to)]).unwrap();
    let sources = [
        Source {
            wave: Some(ramp(0.0, 1.0)),
            ..dc("vctl", "ctl", 0.0)
        },
        Source {
            wave: Some(ramp(1.0, 0.0)),
            ..dc("vrst", "rst", 1.0)
        },
    ];
    let assembly = guards_circuit(&sources);
    let block = guards(&[]);
    let waves = Sources::new(
        sources
            .iter()
            .map(|s| (s.name, s.wave.clone().expect("a ramp"))),
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(0.1, 1.0);
        tran.method = method;
        tran.reltol = 1e-8;
        tran.vntol = 1e-9;
        tran.tmax = Some(0.1);
        let instances: &[usize] = &[0];
        let mut run = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &waves,
            &InitialConditions::default(),
            &[(&block, instances)],
        )
        .unwrap();
        let result = run.run().unwrap();
        let end = *result.signal("v(rel)").unwrap().last().unwrap();
        assert!((end - 0.5).abs() < 1e-8, "{method:?}: {end:.12}");
    }
}

#[test]
fn uic_passes_an_initial_condition_on_to_the_integral_that_reads_it() {
    let sources = [dc("vctl", "ctl", 0.0), dc("vrst", "rst", 0.0)];
    let assembly = guards_circuit(&sources);
    let block = guards(&[]);
    let mut tran = Tran::new(20e-6, 1e-3);
    tran.uic = true;
    let instances: &[usize] = &[0];
    let mut run = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::default(),
        &InitialConditions::default(),
        &[(&block, instances)],
    )
    .unwrap();
    let result = run.run().unwrap();
    let out = result.signal("v(chain)").unwrap();
    assert!((out.last().unwrap() - 1.0).abs() < 1e-9, "{out:?}");
}

/// The reset of the untaken arm is the square root of a negative number and
/// its tolerance is zero: neither fails an analysis.
#[test]
fn an_untaken_integral_has_no_errors_and_no_tolerance() {
    let sources = [dc("vctl", "ctl", 0.0), dc("vrst", "rst", 0.0)];
    let assembly = guards_circuit(&sources);
    let off = assembly.node_unknown("off").unwrap() as usize;
    // An active tolerance of zero is the next test's.
    let block = guards(&[]);
    let (samples, ..) = transient(
        &assembly,
        &block,
        &sources,
        Method::Trapezoidal,
        &[0.0, 1e-4],
        &["off"],
        1e-6,
    );
    assert!(
        samples.iter().all(|s| s[0].abs() < 1e-12),
        "{off} {samples:?}"
    );
}

#[test]
fn an_active_tolerance_that_is_not_positive_fails_the_operating_point_and_uic() {
    let sources = [dc("vctl", "ctl", 2.0), dc("vrst", "rst", 0.0)];
    let assembly = guards_circuit(&sources);
    for bad in [0.0, -1.0] {
        let block = guards(&[("eps", bad)]);
        let mut point = OperatingPoint::new(&assembly, &Options::default());
        point.block(&block, &[0]).unwrap();
        let error = point.solve().unwrap_err().to_string();
        assert!(error.contains("idt tolerance"), "{error}");
        let mut tran = Tran::new(20e-6, 1e-3);
        tran.uic = true;
        let instances: &[usize] = &[0];
        let run = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &Sources::default(),
            &InitialConditions::default(),
            &[(&block, instances)],
        );
        assert!(run.is_err(), "{bad}");
    }
}

/// The end of `v(rel)` with `ctl` and `rst` on the given corners.
fn released(
    ctl: Vec<(f64, f64)>,
    rst: Vec<(f64, f64)>,
    method: Method,
    reltol: f64,
) -> (f64, usize) {
    let wave = |points| Waveform::pwl(points).unwrap();
    let sources = [
        Source {
            wave: Some(wave(ctl)),
            ..dc("vctl", "ctl", 0.0)
        },
        Source {
            wave: Some(wave(rst)),
            ..dc("vrst", "rst", 1.0)
        },
    ];
    let assembly = guards_circuit(&sources);
    let block = guards(&[]);
    let waves = Sources::new(
        sources
            .iter()
            .map(|s| (s.name, s.wave.clone().expect("a ramp"))),
    );
    let mut tran = Tran::new(0.1, 1.0);
    tran.method = method;
    tran.reltol = reltol;
    tran.vntol = 1e-9;
    tran.tmax = Some(0.1);
    let instances: &[usize] = &[0];
    let mut run = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &waves,
        &InitialConditions::default(),
        &[(&block, instances)],
    )
    .unwrap();
    let result = run.run().unwrap();
    let end = *result.signal("v(rel)").unwrap().last().unwrap();
    (end, run.integration().rejected())
}

/// The released value is that of the switching time however fast the
/// initial condition moves there, and the search for that time ends even
/// where `reltol` asks for more than the time can represent.
#[test]
fn a_release_is_located_on_a_fast_ramp_and_at_the_limit_of_the_time() {
    for (from, to, reltol) in [
        (0.5, 0.500001, 1e-3),
        (0.59, 0.591, 1e-14),
        (0.5, 0.500001, 1e-14),
        // Shorter than the shortest step the ceiling alone asks for.
        (0.5, 0.5000000001, 1e-3),
    ] {
        for method in [Method::Trapezoidal, Method::Gear2] {
            let ramp = |a, b| vec![(0.0, a), (from, a), (to, b), (1.0, b)];
            // Half way up, `rst` falls through its threshold.
            let (end, _) = released(ramp(0.0, 1.0), ramp(1.0, 0.0), method, reltol);
            assert!(
                (end - 0.5).abs() < 5e-4,
                "{method:?} {from} {reltol}: {end:.12}"
            );
        }
    }
}

/// An initial condition that scales another integral up is consistent with
/// it under `uic`, however small the change of the other one.
#[test]
fn uic_settles_an_initial_condition_that_scales_another_integral() {
    let sources = [dc("vctl", "ctl", 0.0), dc("vrst", "rst", 0.0)];
    let assembly = guards_circuit(&sources);
    let block = guards(&[("gain", 1e9)]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(20e-6, 1e-3);
        tran.method = method;
        tran.uic = true;
        tran.vntol = 1e-6;
        let instances: &[usize] = &[0];
        let mut run = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &Sources::default(),
            &InitialConditions::default(),
            &[(&block, instances)],
        )
        .unwrap();
        let result = run.run().unwrap();
        let out = result.signal("v(chain)").unwrap();
        assert!(
            // The zeros of `uic` stand at time zero.
            out[1..].iter().all(|v| (v - 1.0).abs() < 1e-9),
            "{method:?}: {out:?}"
        );
    }
}

/// A tolerance is sampled at the start of an analysis: losing its value
/// later does not fail the run, and having none at the sample does, though
/// the expression around the error gives a number.
#[test]
fn a_tolerance_counts_only_where_it_is_sampled() {
    let ramp = Waveform::pwl(vec![(0.0, 0.0), (1e-3, 2.0)]).unwrap();
    let sources = [
        Source {
            wave: Some(ramp),
            ..dc("vctl", "ctl", 0.0)
        },
        dc("vrst", "rst", 0.0),
    ];
    let assembly = guards_circuit(&sources);
    let block = guards(&[]);
    transient(
        &assembly,
        &block,
        &sources,
        Method::Trapezoidal,
        &[0.0, 1e-3],
        &["tol"],
        1e-3,
    );

    // The operating point samples at its initial guess, 0 V, where the
    // square root of a negative `lim` has none.
    let block = guards(&[("lim", -1.0)]);
    let mut point = OperatingPoint::new(&assembly, &Options::default());
    point.block(&block, &[0]).unwrap();
    let error = point.solve().unwrap_err().to_string();
    assert!(error.contains("idt tolerance"), "{error}");
}

/// A replaced guess starts another analysis, which samples the tolerances
/// again.
#[test]
fn a_second_operating_point_samples_the_tolerances_again() {
    let sources = [dc("vctl", "ctl", 0.0), dc("vrst", "rst", 0.0)];
    let assembly = guards_circuit(&sources);
    let block = guards(&[]);
    let mut point = OperatingPoint::new(&assembly, &Options::default());
    point.block(&block, &[0]).unwrap();
    point.solve().unwrap();
    let mut guess = point.solution().to_vec();
    guess[assembly.node_unknown("ctl").unwrap() as usize] = 2.0;
    let mut point = point.with_initial_guess(guess).unwrap();
    let error = point.solve().unwrap_err().to_string();
    assert!(error.contains("idt tolerance"), "{error}");
}
