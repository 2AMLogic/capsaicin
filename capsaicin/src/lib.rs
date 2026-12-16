//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! No deck is simulated yet. The crate holds the modified nodal analysis
//! assembly of a circuit, [`mna`]: the flattened circuit, its unknowns, the
//! fixed sparsity pattern of the system matrix and the stamps that write
//! element values into it; the sparse LU behind one trait, [`solver`]. It
//! holds the Newton iteration that finds the DC
//! operating point of a circuit whose nonlinear devices are blocks, with
//! device limiting, gmin stepping and source stepping ([`newton`],
//! `docs/newton.md`); and the first increment of the BSIM4 DC core,
//! whose threshold-voltage model is held to the oracle ([`bsim4`],
//! `docs/bsim4.md`). No device model implements a block yet.
//! It also holds the counter-based Monte Carlo sampling specified in
//! `docs/monte-carlo.md` ([`monte_carlo`]) and the measurement harness
//! behind the Verilog-A route study ([`study`]). See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod bsim4;
pub mod mna;
pub mod monte_carlo;
pub mod newton;
pub mod solver;
pub mod study;
