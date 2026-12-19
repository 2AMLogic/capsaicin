//! Re-stamping a circuit allocates nothing.
//!
//! The counting allocator in `tests/counting` counts the allocations made
//! on the test's own thread while counting is on. Stamping only adds to
//! slots that were computed once at setup, so after a matrix exists,
//! clearing it and writing every stamp again must not allocate: not the
//! real system, not the complex one, not the batched stamps.

use capsaicin::mna::{stamp, Ac, Circuit, Complex};

mod counting;
use counting::counted;

/// Every element kind, with at least one instance on the ground node.
fn circuit() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 5.0, Ac::new(1.0, 0.0))
        .resistor("r1", "in", "out", 1e3)
        .resistor("r2", "out", "0", 1e3)
        .capacitor("c1", "out", "0", 1e-6)
        .inductor("l1", "in", "a", 1e-3)
        .inductor("l2", "0", "b", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .voltage_source("vs", "s", "0", 0.0)
        .ccvs("h1", "h", "0", "vs", 10.0)
        .cccs("f1", "f", "0", "vs", 5.0)
        .vcvs("e1", "e", "0", "in", "0", 3.0)
        .vccs("g1", "g", "0", "in", "0", 2e-3)
        .current_source("i1", "0", "g", 1e-3);
    circuit
}

#[test]
fn clearing_and_restamping_allocates_nothing() {
    let assembly = circuit().assemble().unwrap();

    let mut real = assembly.matrix::<f64>();
    let mut complex = assembly.matrix::<Complex>();
    assembly.stamp_dc(&mut real);
    assembly.stamp_ac(1e3, &mut complex);

    // The circuit has two resistors, one capacitor, two inductors, one
    // coupling, two voltage sources, one current source and one of each
    // controlled source.
    let two = [1e-3, 2e-3];
    let one = [1e-3];

    let ((), count) = counted(|| {
        real.clear();
        assembly.stamp_dc(&mut real);
        complex.clear();
        assembly.stamp_ac(1e3, &mut complex);

        stamp::admittances(&assembly.resistors.slots, &two, &mut real);
        stamp::admittances(&assembly.capacitors.slots, &one, &mut real);
        stamp::currents(&assembly.capacitors.current, &one, &mut real);
        stamp::currents(&assembly.current_sources.slots, &one, &mut real);
        stamp::inductors(&assembly.inductors.slots, &two, &two, &mut real);
        stamp::voltage_sources(&assembly.voltage_sources.slots, &two, &mut real);
        stamp::vcvs(&assembly.vcvss.slots, &one, &mut real);
        stamp::vccs(&assembly.vccss.slots, &one, &mut real);
        stamp::ccvs(&assembly.ccvss.slots, &one, &mut real);
        stamp::cccs(&assembly.cccss.slots, &one, &mut real);
        stamp::couplings(&assembly.couplings.slots, &one, &mut real);
        real.add(0, 1.0);
        real.add_rhs(0, 1.0);
    });
    assert_eq!(count, 0, "re-stamping allocated {count} times");
}
