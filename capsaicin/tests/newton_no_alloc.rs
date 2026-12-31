//! An iteration of the Newton loop allocates nothing.
//!
//! The counting allocator in `tests/counting` counts the allocations made
//! on the test's own thread while counting is on. Every buffer the loop
//! uses is sized when the blocks are placed, so a solve must run from the
//! initial guess to convergence, limiters and dense solver included,
//! without allocating.

use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
use capsaicin::mna::Circuit;
use capsaicin::newton::{OperatingPoint, Options};

mod common;
use common::{Diode, SquareLawFet, KELVIN};

mod counting;
use counting::counted;

/// A junction-limited block, a FET-limited block with its source and gate
/// limits, a diode on the ground, a FET gate on a voltage source, and a
/// current source: several iterations from zero, with limiting.
fn circuit() -> (
    capsaicin::mna::Assembly,
    Diode,
    SquareLawFet,
    Vec<usize>,
    Vec<usize>,
) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .voltage_source("v2", "gate", "0", 3.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "in", "out", 1e3)
        .current_source("i1", "0", "b", 1e-5)
        .nonlinear("d1", ["a", "0"])
        .nonlinear("d2", ["b", "a"])
        .nonlinear("m1", ["out", "gate", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Diode::new(vec![1e-14, 1e-14], vec![1.0, 1.0], KELVIN, true);
    let fet = SquareLawFet::new(vec![1e-3], vec![1.0], true);
    let diodes: Vec<usize> = ["d1", "d2"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    let fets = vec![assembly.nonlinear.find("m1").unwrap()];
    (assembly, diode, fet, diodes, fets)
}

#[test]
fn a_solve_from_the_initial_guess_allocates_nothing() {
    let (assembly, diode, fet, diodes, fets) = circuit();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&diode, &diodes).unwrap();
    op.block(&fet, &fets).unwrap();
    // The blocks record where they were evaluated; the recording is the
    // test's, not the loop's, and its storage is provided up front.
    diode.evaluated.borrow_mut().reserve(4096);
    fet.evaluated.borrow_mut().reserve(4096);

    let (result, count) = counted(|| op.iterate(1e-12, 1.0));
    assert!(result.is_ok(), "{result:?}");
    assert!(
        result.unwrap() >= 3,
        "the solve took fewer than three iterations"
    );
    assert_eq!(count, 0, "the solve allocated {count} times");

    // Limiting was exercised on the way.
    assert!(
        diode.evaluated.borrow().iter().any(|v| *v < 0.8),
        "the diode was not limited"
    );
}

#[test]
fn a_source_stepping_solve_allocates_nothing() {
    let (assembly, diode, fet, diodes, fets) = circuit();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&diode, &diodes).unwrap();
    op.block(&fet, &fets).unwrap();
    diode.evaluated.borrow_mut().reserve(65536);
    fet.evaluated.borrow_mut().reserve(65536);

    // Every step of the ramp scales the independent sources before it
    // stamps them.
    let (result, count) = counted(|| op.source_stepping());
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(count, 0, "the solve allocated {count} times");
}

/// The BSIM4 block writes its batched evaluation straight into the loop's
/// buffers: a pair of lanes and an odd one, internal nodes, a p-channel
/// card and a substrate current.
#[test]
fn a_bsim4_solve_allocates_nothing() {
    let card = |polarity, extra: &[(&str, f64)]| {
        let mut params = Params::with_polarity(polarity);
        for &(name, value) in [("toxe", 4e-9)].iter().chain(extra) {
            assert!(params.set(name, value), "{name}");
        }
        Dc::new(params, polarity, 27.0)
    };
    let n = card(
        Polarity::Nmos,
        &[("rsh", 100.0), ("alpha0", 1e-6), ("beta0", 10.0)],
    );
    let p = card(Polarity::Pmos, &[("rdsmod", 1.0), ("rsw", 200.0)]);
    let instance = Instance {
        nrd: 2.0,
        ..Instance::default()
    };
    let block = MosfetBlock::new([(&n, &instance), (&p, &instance), (&n, &instance)]).unwrap();

    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vdd", "vdd", "0", 1.8)
        .voltage_source("vg", "g", "0", 0.9)
        .resistor("r1", "vdd", "a", 1e4)
        .resistor("r2", "b", "0", 1e4)
        .nonlinear("m1", block.connections(0, ["a", "g", "0", "0"], "m1"))
        .nonlinear("m2", block.connections(1, ["b", "g", "vdd", "vdd"], "m2"))
        .nonlinear("m3", block.connections(2, ["vdd", "g", "a", "0"], "m3"));
    let assembly = circuit.assemble().unwrap();
    let instances = ["m1", "m2", "m3"].map(|name| assembly.nonlinear.find(name).unwrap());
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &instances).unwrap();

    // The first solve reads the block's charges once, for its time
    // integrals; what follows is the iteration alone.
    op.iterate(1e-12, 1.0).unwrap();
    let (result, count) = counted(|| op.source_stepping());
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(count, 0, "the solve allocated {count} times");
}
