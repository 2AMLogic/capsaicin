//! Modified nodal analysis: the flattened circuit, its unknowns, the fixed
//! sparsity pattern of the system matrix, and the stamps that write element
//! values into it.
//!
//! The system of a circuit is `A x = b`. The unknowns `x` are the voltage
//! of every node but the ground and the current through every element that
//! has one as an unknown: a voltage source, an inductor, a
//! voltage-controlled voltage source and a current-controlled voltage
//! source. The first rows of `A` are Kirchhoff's current law at each node;
//! the rest are the branch equations of those elements.
//!
//! Each element writes a fixed set of entries, its stamp. Assembly gives
//! every element the slot of each of its entries once, so that writing the
//! element's values later is a handful of additions to known indices. A
//! nonlinear instance has no stamp of its own: assembly reserves every pair
//! of its terminals, and the Newton iteration ([`crate::newton`]) writes
//! the companion model into those slots. The stamps, with their signs, are
//! tabulated in `docs/mna.md`.
//!
//! ```
//! use capsaicin::mna::{Ac, Circuit, Complex};
//!
//! let mut circuit = Circuit::new();
//! circuit
//!     .voltage_source_ac("v1", "in", "0", 5.0, Ac::ONE)
//!     .resistor("r1", "in", "out", 1e3)
//!     .capacitor("c1", "out", "0", 1e-6);
//! let assembly = circuit.assemble()?;
//!
//! // Real values for a DC operating point: the capacitor is an open circuit.
//! let mut dc = assembly.matrix::<f64>();
//! assembly.stamp_dc(&mut dc);
//!
//! // Complex values for the small-signal analysis, over the same pattern.
//! let mut ac = assembly.matrix::<Complex>();
//! assembly.stamp_ac(1e3, &mut ac);
//! assert_eq!(ac.pattern(), dc.pattern());
//! # Ok::<(), capsaicin::mna::BuildError>(())
//! ```
//!
//! The formulation is the published one (Nagel, SPICE2, UCB/ERL M520,
//! 1975; Vlach and Singhal, 1983); see `docs/mna.md`.
//!
//! The layout is:
//!
//! - [`circuit`]: the flattened circuit, [`Circuit`], a flat list of
//!   [`circuit::Element`]s with node names and values, and the errors
//!   assembly can report.
//! - [`assembly`]: [`Assembly`], the numbered unknowns, the pattern and the
//!   slot records, grouped by element kind, and the nonlinear instances'
//!   terminals and slots ([`NonlinearInstances`]).
//! - [`pattern`]: the compressed sparse column [`Pattern`], and the
//!   [`Matrix`] that holds real or complex values in its slots.
//! - [`stamp`]: the slot records and the kernels that write one value array
//!   per quantity, for many instances in one call.
//! - [`scalar`]: [`Scalar`], implemented by `f64` and [`Complex`].

pub mod assembly;
pub mod circuit;
mod deck;
pub mod pattern;
pub mod scalar;
pub mod stamp;

pub use assembly::{Assembly, NonlinearInstances};
pub use circuit::{Ac, BuildError, Circuit, Element, GROUND};
pub use pattern::{Matrix, Pattern, NO_SLOT};
pub use scalar::{Complex, Scalar};
pub use stamp::{
    admittances, cccs, ccvs, couplings, currents, inductors, vccs, vcvs, voltage_sources,
};

#[cfg(test)]
mod tests;
