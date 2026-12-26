//! The hand-written reference order the stamp assertions compare against.
//!
//! Nothing here is derived from the implementation: the stamps are written
//! out kind by kind, in the order named, rather than taken from `stamp_dc`
//! or the iteration.

use capsaicin::mna::{Assembly, Matrix};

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
