//! A generated block takes the circuit's gmin only while gmin stepping
//! raises it, as the oracle adds none to a compiled model's branches.
//!
//! `tests/gmin_decks/capacitor.sp` holds the smoke capacitor, compiled by
//! openvaf-r, at 1 V with no leak; `capacitor.expected` is what the pinned
//! oracle printed for it, written by `tests/gmin_decks/update_expected.sh`.
//! The tolerance, on each source current, is the deck's `abstol`: 1e-15 A,
//! a thousandth of the current `gmin` would draw.

use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Sources, Tran, TransientAnalysis};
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

/// The oracle's current magnitude of `name`, such as `op i(v1)`.
fn oracle(name: &str) -> f64 {
    EXPECTED
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(" = "))
        .unwrap_or_else(|| panic!("no {name} in the expected file"))
        .parse()
        .unwrap()
}

/// The capacitor of the deck, its source and its bound model.
fn circuit() -> (Assembly, SmokeCapacitor) {
    let instance = SmokeCapacitorInstance::bind(
        300.15,
        &[("c", Argument::from(1e-12)), ("leak", Argument::from(0.0))],
    )
    .unwrap();
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "p", "0", 1.0)
        .nonlinear("n1", ["p", "0"]);
    (
        circuit.assemble().unwrap(),
        SmokeCapacitor::from_instances(&[instance]).unwrap(),
    )
}

/// The oracle's side of the comparison: nothing across the compiled model,
/// and `gmin` across the junction of the diode beside it.
#[test]
fn the_oracle_adds_gmin_to_a_junction_and_not_to_a_compiled_model() {
    for analysis in ["op", "tran"] {
        assert!(oracle(&format!("{analysis} i(v1)")) <= abstol());
        assert!((oracle(&format!("{analysis} i(v2)")) - 1e-12).abs() <= abstol());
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
            (current.abs() - oracle("tran i(v1)")).abs() <= abstol(),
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
            (current.abs() - oracle("op i(v1)")).abs() <= abstol(),
            "{current:e} A at gmin {gmin:e}"
        );
    }
}
