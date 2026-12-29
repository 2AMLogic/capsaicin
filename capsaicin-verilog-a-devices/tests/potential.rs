//! Branches with a contributed potential, in a circuit: the generated
//! devices of `capsaicin-verilog-a/tests/fixtures/smoke/potential.va`, whose
//! flows the circuit solves for.
//!
//! The decks in `tests/potential_decks` use the same source compiled by
//! openvaf-r and loaded into the pinned ngspice, so both sides evaluate one
//! model. `tests/potential_decks/update_expected.sh` writes the expected
//! files. The one difference in the source the two sides read is stated in
//! the fixture: openvaf-r reads 0 for the flow of a branch it collapses, so
//! the oracle's build writes that zero so that it is not collapsed. The
//! block here is generated from the literal `V(sense) <+ 0.0`.
//!
//! AC has no deck: a linear block's small-signal response has a closed form,
//! which the AC tests here use.

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::{Block, Linearized, OperatingPoint, Options, SetupError};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_verilog_a_devices::generated::smoke_inductor::{
    SmokeInductor, SmokeInductorInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_sense::{SmokeSense, SmokeSenseInstance};
use capsaicin_verilog_a_devices::generated::smoke_series::{SmokeSeries, SmokeSeriesInstance};
use capsaicin_verilog_a_devices::generated::smoke_switched::{
    SmokeSwitched, SmokeSwitchedInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_vcvs::{SmokeVcvs, SmokeVcvsInstance};
use capsaicin_verilog_a_devices::Argument;

#[path = "../../capsaicin/tests/oracle_check/mod.rs"]
mod oracle_check;
use oracle_check::{check_expected_file, check_operating_point};

const KELVIN: f64 = 300.15;

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/potential_decks")
}

/// The overrides of an instance, as `bind` takes them.
fn arguments<'a>(values: &[(&'a str, f64)]) -> Vec<(&'a str, Argument)> {
    values
        .iter()
        .map(|&(name, value)| {
            let value = match name {
                "resistive" => Argument::from(value as i32),
                _ => Argument::from(value),
            };
            (name, value)
        })
        .collect()
}

macro_rules! block {
    ($block:ident, $instance:ident, $lanes:expr) => {{
        let instances: Vec<_> = $lanes
            .iter()
            .map(|values: &&[(&str, f64)]| $instance::bind(KELVIN, &arguments(values)).unwrap())
            .collect();
        Box::new($block::from_instances(&instances).unwrap()) as Box<dyn Block>
    }};
}

/// A block and the names of the instances it evaluates.
type Placement = (Box<dyn Block>, Vec<&'static str>);

fn indices(assembly: &Assembly, names: &[&str]) -> Vec<usize> {
    names
        .iter()
        .map(|name| assembly.nonlinear.find(name).expect("the instance"))
        .collect()
}

/// The circuit of `dc.sp`. Each instance's flow is a name of its own.
fn dc_circuit() -> (Circuit, Vec<Placement>) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0", "n1#i"])
        .voltage_source("v2", "x", "0", 1.0)
        .resistor("rz", "x", "y", 1e3)
        .nonlinear("n2", ["y", "0", "n2#i"])
        .voltage_source("v3", "z", "0", 6.0)
        .resistor("r3", "z", "w", 1e3)
        .nonlinear("n3", ["w", "0", "n3#i"])
        .voltage_source("v7", "k", "0", 4.0)
        .resistor("r7", "k", "kk", 1e3)
        .nonlinear("n14", ["kk", "0", "n14#i"])
        .nonlinear("n4", ["o", "0", "in", "0", "n4#i"])
        .resistor("rl", "o", "0", 1e3)
        .nonlinear("n5", ["o2", "0", "a", "0", "n5#i"])
        .resistor("r5", "o2", "0", 1e3)
        .voltage_source("v4", "p", "0", 2.0)
        .resistor("r4", "p", "q", 100.0)
        .nonlinear("n6", ["q", "0", "n6#i"])
        .voltage_source("v5", "s1", "0", 1.0)
        .resistor("rs1", "s1", "t1", 1e3)
        .nonlinear("n7", ["t1", "0", "o3", "n7#i"])
        .resistor("rs2", "s1", "t2", 1e3)
        .nonlinear("n8", ["t2", "0", "o4", "n8#i"])
        .resistor("rs3", "s1", "t3", 1e3)
        .nonlinear("n9", ["t3", "0", "o5", "n9#i"])
        .resistor("rs4", "s1", "t4", 1e3)
        .nonlinear("n10", ["t4", "0", "o6", "n10#i"])
        .voltage_source("v6", "u", "0", 3.0)
        .nonlinear("n11", ["u", "0", "o7", "n11#m", "n11#i"])
        .nonlinear("n12", ["u", "0", "o8", "n12#m", "n12#i"])
        .nonlinear("n13", ["u", "0", "o9", "n13#m", "n13#i"]);
    let blocks: Vec<Placement> = vec![
        (
            block!(
                SmokeSeries,
                SmokeSeriesInstance,
                [
                    &[("r", 2e3)][..],
                    &[("r", 0.0)],
                    &[("r", 3e3), ("$mfactor", 3.0)],
                    &[("r", 100.0), ("r3", 2e8)],
                ]
            ),
            vec!["n1", "n2", "n3", "n14"],
        ),
        (
            block!(
                SmokeVcvs,
                SmokeVcvsInstance,
                [&[("gain", 0.5)][..], &[("gain", 0.5), ("$mfactor", 2.0)]]
            ),
            vec!["n4", "n5"],
        ),
        (
            block!(
                SmokeInductor,
                SmokeInductorInstance,
                [&[("l", 1e-3), ("r", 100.0)][..]]
            ),
            vec!["n6"],
        ),
        // Two instances in each mode, in one block.
        (
            block!(
                SmokeSwitched,
                SmokeSwitchedInstance,
                [
                    &[("r", 1e-4)][..],
                    &[("r", 500.0)],
                    &[("r", 1e-4), ("$mfactor", 4.0)],
                    &[("r", 500.0), ("$mfactor", 4.0)],
                ]
            ),
            vec!["n7", "n8", "n9", "n10"],
        ),
        (
            block!(
                SmokeSense,
                SmokeSenseInstance,
                [
                    &[("r", 1e3)][..],
                    &[("r", 1e3), ("resistive", 1.0)],
                    &[("r", 1e3), ("$mfactor", 3.0)],
                ]
            ),
            vec!["n11", "n12", "n13"],
        ),
    ];
    (circuit, blocks)
}

/// The operating point of `assembly` with `blocks` placed.
fn solve<'a>(
    assembly: &'a Assembly,
    blocks: &'a [Placement],
    options: &Options,
) -> OperatingPoint<'a> {
    let mut op = OperatingPoint::new(assembly, options);
    for (block, names) in blocks {
        op.block(block.as_ref(), &indices(assembly, names)).unwrap();
    }
    op.solve().unwrap();
    op
}

fn roundoff() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-15,
        vntol: 1e-13,
        ..Options::default()
    }
}

#[test]
fn operating_points_match_the_oracle() {
    let deck = decks_dir().join("dc.sp");
    check_expected_file(&deck);
    let (circuit, blocks) = dc_circuit();
    let assembly = circuit.assemble().unwrap();
    for options in [Options::default(), roundoff()] {
        check_operating_point(&deck, &solve(&assembly, &blocks, &options));
    }
}

/// The flow read where the branch is a literal short, which the oracle's
/// build writes otherwise, is the current that flows: 3 V over 1 kOhm, drawn
/// through the output's 1 kOhm, for one instance and for each of three.
#[test]
fn the_flow_of_a_literal_short_is_the_current_through_it() {
    let (circuit, blocks) = dc_circuit();
    let assembly = circuit.assemble().unwrap();
    let op = solve(&assembly, &blocks, &roundoff());
    let at = |name: &str| op.node_voltage(name).unwrap();
    for (node, expected) in [("o7", 3.0), ("o8", 0.0), ("o9", 3.0)] {
        assert!((at(node) - expected).abs() < 1e-8, "{node}: {}", at(node));
    }
    assert!((at("n11#i") - 3e-3).abs() < 1e-11);
    // The unknown is the flow of one of the parallel instances.
    assert!((at("n13#i") - 3e-3).abs() < 1e-11);
    // 3 mA, 1.5 mA and three times 3 mA from the source.
    assert!((op.branch_current("v6").unwrap() + 13.5e-3).abs() < 1e-10);
}

/// An instance with a multiplier of three draws what three instances in
/// parallel draw, and reads the flow each of them reads.
#[test]
fn a_multiplier_is_that_many_instances_in_parallel() {
    let lane: &[(&str, f64)] = &[("r", 1e3), ("r3", 1e8)];
    let multiplied: &[(&str, f64)] = &[("r", 1e3), ("r3", 1e8), ("$mfactor", 3.0)];
    let current = |circuit: Circuit, blocks: Vec<Placement>| {
        let assembly = circuit.assemble().unwrap();
        let op = solve(&assembly, &blocks, &roundoff());
        op.branch_current("v1").unwrap()
    };
    let mut one = Circuit::new();
    one.voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0", "n1#i"]);
    let one = current(
        one,
        vec![(
            block!(SmokeSeries, SmokeSeriesInstance, [multiplied]),
            vec!["n1"],
        )],
    );
    let mut three = Circuit::new();
    three
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0", "n1#i"])
        .nonlinear("n2", ["a", "0", "n2#i"])
        .nonlinear("n3", ["a", "0", "n3#i"]);
    let three = current(
        three,
        vec![(
            block!(SmokeSeries, SmokeSeriesInstance, [lane, lane, lane]),
            vec!["n1", "n2", "n3"],
        )],
    );
    assert!(
        (one - three).abs() <= 1e-9 * three.abs(),
        "{one:e} {three:e}"
    );
}

/// A flow's terminal is an unknown of its own: not the ground, and used by
/// nothing else.
#[test]
fn a_flow_terminal_cannot_be_shared() {
    let block = block!(SmokeSeries, SmokeSeriesInstance, [&[("r", 1.0)][..]]);
    for flow in ["0", "a", "other"] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "a", "0", 1.0)
            .resistor("r1", "other", "0", 1.0)
            .nonlinear("n1", ["a", "0", flow]);
        let assembly = circuit.assemble().unwrap();
        let mut op = OperatingPoint::new(&assembly, &Options::default());
        assert_eq!(
            op.block(block.as_ref(), &[0]),
            Err(SetupError::FlowTerminal {
                instance: 0,
                terminal: 2
            }),
            "{flow}"
        );
    }
}

/// Every conductance of every block, the flows' rows and columns included,
/// against a central difference of its currents, at one arbitrary point.
#[test]
fn the_derivatives_match_finite_differences() {
    let (_, blocks) = dc_circuit();
    for (block, names) in blocks {
        let (terminals, lanes) = (block.terminals(), names.len());
        let v: Vec<f64> = (0..terminals * lanes)
            .map(|k| {
                let flow = k / lanes >= terminals - block.flows();
                let scale = if flow { 1e-3 } else { 1.0 };
                scale * (0.3 + 0.17 * k as f64).sin()
            })
            .collect();
        let at = |v: &[f64]| {
            let mut out = Linearized::new(terminals, lanes);
            block.evaluate(v, 1e-12, &mut out);
            out
        };
        let out = at(&v);
        for lane in 0..lanes {
            for col in 0..terminals {
                let step = 1e-6;
                let (mut up, mut down) = (v.clone(), v.clone());
                up[col * lanes + lane] += step;
                down[col * lanes + lane] -= step;
                let (up, down) = (at(&up), at(&down));
                for row in 0..terminals {
                    let difference =
                        (up.current(row, lane) - down.current(row, lane)) / (2.0 * step);
                    let actual = out.conductance(row, col, lane);
                    assert!(
                        (actual - difference).abs() <= 1e-4 * actual.abs() + 1e-8,
                        "{names:?} lane {lane}, ({row}, {col}): {actual:e} against {difference:e}"
                    );
                }
            }
        }
    }
}

/// The waveform of `tran.sp`'s source.
fn pulse() -> Sources {
    let points = vec![
        (0.0, 0.0),
        (1e-6, 1.0),
        (40e-6, 1.0),
        (41e-6, 0.0),
        (80e-6, 0.0),
    ];
    Sources::new([("v1", Waveform::pwl(points).unwrap())])
}

/// The observables of `tran.sp` at its times, linearly interpolated between
/// the run's points, against the oracle's.
#[test]
fn transients_match_the_oracle() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "q", 100.0)
        .nonlinear("n1", ["q", "0", "n1#i"])
        .nonlinear("n2", ["o", "0", "in", "0", "n2#i"])
        .resistor("r2", "o", "c", 1e3)
        .capacitor("c2", "c", "0", 5e-9)
        .nonlinear("n3", ["in", "d", "n3#i"])
        .capacitor("c3", "d", "0", 5e-9)
        .nonlinear("n4", ["in", "e", "n4#i"])
        .capacitor("c4", "e", "0", 5e-9);
    let assembly = circuit.assemble().unwrap();
    let blocks: Vec<Placement> = vec![
        (
            block!(
                SmokeInductor,
                SmokeInductorInstance,
                [&[("l", 1e-3), ("r", 100.0)][..]]
            ),
            vec!["n1"],
        ),
        (
            block!(SmokeVcvs, SmokeVcvsInstance, [&[("gain", 0.5)][..]]),
            vec!["n2"],
        ),
        (
            block!(
                SmokeSeries,
                SmokeSeriesInstance,
                [&[("r", 1e3)][..], &[("r", 1e3), ("$mfactor", 2.0)]]
            ),
            vec!["n3", "n4"],
        ),
    ];
    let placed: Vec<Vec<usize>> = blocks
        .iter()
        .map(|(_, names)| indices(&assembly, names))
        .collect();
    let placed: Vec<(&dyn Block, &[usize])> = blocks
        .iter()
        .zip(&placed)
        .map(|((block, _), instances)| (block.as_ref(), instances.as_slice()))
        .collect();
    let expected = fs::read_to_string(decks_dir().join("tran.expected")).unwrap();
    let tolerance = |name: &str| -> f64 {
        expected
            .lines()
            .find_map(|l| l.strip_prefix("# tolerance:"))
            .and_then(|l| {
                l.split_whitespace()
                    .find_map(|f| f.strip_prefix(&format!("{name}=")))
            })
            .unwrap()
            .parse()
            .unwrap()
    };
    let (reltol, vntol, abstol) = (tolerance("reltol"), tolerance("vntol"), tolerance("abstol"));
    for method in [Method::Trapezoidal, Method::Gear2] {
        let tran = Tran {
            method,
            tmax: Some(10e-9),
            ..Tran::new(10e-9, 80e-6)
        };
        let result = TransientAnalysis::with_blocks(
            &assembly,
            tran,
            &pulse(),
            &InitialConditions::default(),
            &placed,
        )
        .unwrap()
        .run()
        .unwrap();
        let times = result.times();
        let mut compared = 0;
        for line in expected.lines().filter(|l| !l.starts_with('#')) {
            let (name, rest) = line.split_once(" @ ").expect("name @ time = value");
            let (time, value) = rest.split_once(" = ").expect("time = value");
            let time: f64 = time.strip_suffix('u').unwrap().parse::<f64>().unwrap() * 1e-6;
            let oracle: f64 = value.trim().parse().unwrap();
            let (signal, absolute) = match name.strip_prefix("v(") {
                Some(_) => (result.signal(name).unwrap(), vntol),
                None => (result.signal(name).unwrap(), abstol),
            };
            let after = times.iter().position(|&t| t >= time).expect("in the run");
            let before = after.saturating_sub(1);
            let span = times[after] - times[before];
            let part = if span > 0.0 {
                (time - times[before]) / span
            } else {
                0.0
            };
            let ours = signal[before] + part * (signal[after] - signal[before]);
            assert!(
                (ours - oracle).abs() <= reltol * oracle.abs() + absolute,
                "{method:?}: {name} at {time:e} = {ours:e} here, {oracle:e} in the oracle"
            );
            compared += 1;
        }
        assert_eq!(compared, 48);
    }
}

/// The small-signal response of the inductor, the controlled source and the
/// series resistance against their closed forms.
#[test]
fn small_signal_responses_match_the_closed_forms() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, Ac::ONE)
        .resistor("r1", "in", "q", 100.0)
        .nonlinear("n1", ["q", "0", "n1#i"])
        .nonlinear("n2", ["o", "0", "q", "0", "n2#i"])
        .nonlinear("n3", ["o", "d", "n3#i"])
        .capacitor("c3", "d", "0", 5e-9);
    let assembly = circuit.assemble().unwrap();
    let blocks: Vec<Placement> = vec![
        (
            block!(
                SmokeInductor,
                SmokeInductorInstance,
                [&[("l", 1e-3), ("r", 100.0)][..]]
            ),
            vec!["n1"],
        ),
        (
            block!(SmokeVcvs, SmokeVcvsInstance, [&[("gain", 0.5)][..]]),
            vec!["n2"],
        ),
        (
            block!(SmokeSeries, SmokeSeriesInstance, [&[("r", 1e3)][..]]),
            vec!["n3"],
        ),
    ];
    let op = solve(&assembly, &blocks, &Options::default());
    let frequencies = [1e2, 3e4, 1e6];
    let result = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    for (k, frequency) in frequencies.into_iter().enumerate() {
        let omega = std::f64::consts::TAU * frequency;
        let coil = Complex::new(100.0, omega * 1e-3);
        let q = coil / (coil + Complex::new(100.0, 0.0));
        let d = Complex::new(0.5, 0.0) * q / Complex::new(1.0, omega * 1e3 * 5e-9);
        for (name, expected) in [("v(q)", q), ("v(d)", d)] {
            let actual = result.signal(name).unwrap()[k];
            assert!(
                (actual - expected).magnitude() < 1e-9,
                "{name} at {frequency}: {actual:?}, {expected:?}"
            );
        }
    }
}

/// Re-derives the expected files with the pinned oracle and compiler and
/// checks that the committed ones still match.
#[test]
#[ignore = "needs ngspice and openvaf-r; set CAPSAICIN_NGSPICE and OPENVAF"]
fn committed_expected_files_match_a_live_ngspice() {
    let ngspice = std::env::var_os("CAPSAICIN_NGSPICE").expect("set CAPSAICIN_NGSPICE");
    assert!(std::env::var_os("OPENVAF").is_some(), "set OPENVAF");
    let work = std::env::temp_dir().join(format!("capsaicin-potential-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for name in ["dc.sp", "tran.sp", "update_expected.sh"] {
        fs::copy(decks_dir().join(name), work.join(name)).unwrap();
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../capsaicin-verilog-a/tests/fixtures/smoke/potential.va");
    let status = std::process::Command::new("bash")
        .arg(work.join("update_expected.sh"))
        .env("NGSPICE", ngspice)
        .env("VA", source)
        .status()
        .unwrap();
    assert!(status.success());
    for name in ["dc.expected", "tran.expected"] {
        assert_eq!(
            fs::read_to_string(work.join(name)).unwrap(),
            fs::read_to_string(decks_dir().join(name)).unwrap(),
            "{name}"
        );
    }
    let _ = fs::remove_dir_all(&work);
}
