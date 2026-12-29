//! A generated block takes the circuit's gmin only while gmin stepping
//! raises it, as the oracle adds none to a compiled model's branches.
//!
//! `tests/gmin_decks/capacitor.sp` holds the smoke capacitor, compiled by
//! openvaf-r, at 1 V with no leak; `capacitor.expected` is what the pinned
//! oracle printed for it, written by `tests/gmin_decks/update_expected.sh`.
//! The tolerance, on each source current, is the deck's `abstol`: 1e-15 A,
//! a thousandth of the current `gmin` would draw.

use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{OperatingPoint, Options, Reason, SolveError};
use capsaicin::transient::{InitialConditions, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_verilog_a_devices::generated::smoke_capacitor::{
    SmokeCapacitor, SmokeCapacitorInstance,
};
use capsaicin_verilog_a_devices::Argument;

const DECK: &str = include_str!("gmin_decks/capacitor.sp");
const EXPECTED: &str = include_str!("gmin_decks/capacitor.expected");

/// The deck's tolerance on a current, in amperes.
fn abstol() -> f64 {
    DECK.lines()
        .find_map(|line| line.strip_prefix("* tolerance: abstol="))
        .expect("the deck states its tolerance")
        .parse()
        .unwrap()
}

/// The oracle's current magnitude of `name`, such as `op_cap_current`.
fn oracle(name: &str) -> f64 {
    recorded(EXPECTED, name)
}

fn recorded(expected: &str, name: &str) -> f64 {
    expected
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(" = "))
        .unwrap_or_else(|| panic!("no {name} in the expected file"))
        .parse()
        .unwrap()
}

/// The capacitor of the deck, its source and its bound model.
fn circuit() -> (Assembly, SmokeCapacitor) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "p", "0", 1.0)
        .nonlinear("n1", ["p", "0"]);
    (circuit.assemble().unwrap(), capacitor(1))
}

fn capacitor(lanes: usize) -> SmokeCapacitor {
    let instance = SmokeCapacitorInstance::bind(
        300.15,
        &[("c", Argument::from(1e-12)), ("leak", Argument::from(0.0))],
    )
    .unwrap();
    SmokeCapacitor::from_instances(&vec![instance; lanes]).unwrap()
}

/// The oracle's side of the comparison: nothing across the compiled model,
/// and `gmin` across the junction of the diode beside it.
#[test]
fn the_oracle_adds_gmin_to_a_junction_and_not_to_a_compiled_model() {
    for analysis in ["op", "tran"] {
        assert!(oracle(&format!("{analysis}_cap_current")) <= abstol());
        assert!((oracle(&format!("{analysis}_diode_current")) - 1e-12).abs() <= abstol());
    }
}

#[test]
fn a_transient_carries_no_gmin_current() {
    let (assembly, block) = circuit();
    let result = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(0.1e-9, 5e-9),
        &Sources::default(),
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap()
    .run()
    .unwrap();
    let current = result.signal("i(v1)").unwrap();
    assert!(current.len() > 1);
    for (&time, current) in result.times().iter().zip(current) {
        assert!(
            (current.abs() - oracle("tran_cap_current")).abs() <= abstol(),
            "{current:e} A at {time:e} s"
        );
    }
}

/// The same at an operating point, at the default gmin and at one raised far
/// above it, as `.options gmin=1e-3` raises the oracle's.
#[test]
fn an_operating_point_carries_no_gmin_current() {
    let (assembly, block) = circuit();
    for gmin in [1e-12, 1e-3] {
        let options = Options {
            gmin,
            ..Options::default()
        };
        let mut op = OperatingPoint::new(&assembly, &options);
        op.block(&block, &[0]).unwrap();
        op.solve().unwrap();
        let current = op.branch_current("v1").unwrap();
        assert!(
            (current.abs() - oracle("op_cap_current")).abs() <= abstol(),
            "{current:e} A at gmin {gmin:e}"
        );
    }
}

#[test]
fn newton_only_adds_gmin_above_the_circuit_setting() {
    let (assembly, block) = circuit();
    let options = Options {
        gmin: 1e-3,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[0]).unwrap();
    for (gmin, expected) in [(1e-4, 0.0), (1e-3, 0.0), (1e-2, -1e-2)] {
        op.iterate(gmin, 1.0).unwrap();
        let current = op.branch_current("v1").unwrap();
        assert!(
            (current - expected).abs() <= abstol(),
            "{current:e} A at gmin {gmin:e}"
        );
    }
}

#[test]
fn capacitive_dividers_start_with_their_charge_and_keep_it() {
    const DECK: &str = include_str!("gmin_decks/divider.sp");
    const EXPECTED: &str = include_str!("gmin_decks/divider.expected");
    let block = capacitor(2);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .nonlinear("n1", ["in", "mid"])
        .capacitor("c1", "mid", "0", 1e-12)
        .voltage_source("vbias", "bias", "0", 1.0)
        .nonlinear("n2", ["bias", "biased"])
        .capacitor("c2", "biased", "0", 1e-12)
        .resistor("r3", "bias", "dc", 1e3)
        .capacitor("c3", "dc", "0", 1e-12);
    let assembly = circuit.assemble().unwrap();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &[0, 1]).unwrap();
    let Err(SolveError::NonConvergence(failure)) = op.solve() else {
        panic!("the divider midpoints have no DC path");
    };
    assert!(matches!(
        failure.attempts[0].reason,
        Reason::Singular { .. }
    ));

    let sources = Sources::new([(
        "v1",
        Waveform::pwl(vec![(0.0, 0.0), (1e-9, 0.0), (2e-9, 1.0), (5e-9, 1.0)]).unwrap(),
    )]);
    let result = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(0.1e-9, 5e-9),
        &sources,
        &InitialConditions::default(),
        &[(&block, &[0, 1])],
    )
    .unwrap()
    .run()
    .unwrap();

    assert_eq!(result.times().last(), Some(&5e-9));
    for (node, index, when) in [
        ("mid", 0, "start"),
        ("mid", result.times().len() - 1, "stop"),
        ("biased", 0, "start"),
        ("dc", 0, "start"),
    ] {
        let name = format!("v({node})");
        let reference = recorded(EXPECTED, &format!("{node}_{when}"));
        let tolerance = DECK
            .lines()
            .find_map(|line| line.strip_prefix(&format!("* tolerance: {name}=")))
            .unwrap()
            .parse::<f64>()
            .unwrap();
        let value = result.signal(&name).unwrap()[index];
        assert!(
            (value - reference).abs() <= tolerance,
            "{when} {name}: {value:e} V vs {reference:e} V"
        );
    }
    // The floating midpoint keeps its charge after the source stops ramping.
    let ramp_end = result
        .times()
        .iter()
        .position(|&time| time == 2e-9)
        .unwrap();
    let midpoint = result.signal("v(mid)").unwrap();
    assert!((midpoint.last().unwrap() - midpoint[ramp_end]).abs() <= 1e-12);
}
