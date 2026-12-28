//! The hand-written reference order the stamp assertions compare against,
//! and the every-linear-kind circuit the stamp-order tests share.
//!
//! Nothing here is derived from the implementation: the stamps are written
//! out kind by kind, in the order named, rather than taken from `stamp_dc`
//! or the iteration. The circuit is input only, so sharing it leaves every
//! expected entry hand-written.

use capsaicin::mna::{Assembly, Circuit, Matrix};

/// The linear stamps written kind by kind in the order the iteration
/// loads them, the other order from `stamp_dc`: the passives, the
/// controlled sources before the independent sources, each independent
/// source scaled by `source_scale`.
pub fn stamped_controlled_first(assembly: &Assembly, source_scale: f64, m: &mut Matrix<f64>) {
    assembly.resistors.stamp_dc(m);
    assembly.capacitors.stamp_dc(m);
    assembly.inductors.stamp_dc(m);
    assembly.vcvss.stamp(m);
    assembly.vccss.stamp(m);
    assembly.ccvss.stamp(m);
    assembly.cccss.stamp(m);
    for (slots, &dc) in assembly
        .voltage_sources
        .slots
        .iter()
        .zip(&assembly.voltage_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
    for (slots, &dc) in assembly
        .current_sources
        .slots
        .iter()
        .zip(&assembly.current_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
}

/// Every linear element kind, with at least one instance on the ground
/// node. `v`, `f2` and `f3` overlap: the two current-controlled sources of
/// gains `1e16` and `-1e16` write the entry `A[x][i(v)]` that the
/// incidence of `v` writes. `rx` loads `x`.
pub fn every_linear_kind() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "a", "0", 2e3)
        .capacitor("c1", "a", "0", 1e-6)
        .inductor("l1", "a", "b", 1e-3)
        .resistor("r3", "b", "0", 4e3)
        .inductor("l2", "0", "c", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .current_source("i1", "0", "c", 1e-3)
        .vcvs("e1", "e", "0", "a", "0", 3.0)
        .resistor("re", "e", "0", 1.0)
        .vccs("g1", "g", "0", "a", "0", 2e-3)
        .resistor("rg", "g", "0", 10.0)
        .ccvs("h1", "h", "0", "v1", 10.0)
        .resistor("rh", "h", "0", 5.0)
        .cccs("f1", "f", "0", "v1", 5.0)
        .resistor("rf", "f", "0", 2.0)
        .voltage_source("v", "x", "0", 3.0)
        .cccs("f2", "x", "0", "v", 1e16)
        .cccs("f3", "x", "0", "v", -1e16)
        .resistor("rx", "x", "0", 1e3);
    circuit
}
