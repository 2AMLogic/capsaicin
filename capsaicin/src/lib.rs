//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! No deck is simulated yet. The crate holds the modified nodal analysis
//! assembly of a circuit, [`mna`]: the flattened circuit, its unknowns, the
//! fixed sparsity pattern of the system matrix and the stamps that write
//! element values into it; the sparse LU behind one trait, [`solver`], for
//! real and complex values; and the AC small-signal analysis of a linear
//! circuit over a frequency grid, [`ac`]. It
//! holds the transient analysis of a linear circuit, trapezoidal and
//! Gear-2 with error-controlled steps and breakpoints ([`transient`],
//! `docs/transient.md`); the Newton iteration that finds the DC
//! operating point of a circuit whose nonlinear devices are blocks, with
//! device limiting, gmin stepping and source stepping ([`newton`],
//! `docs/newton.md`); and the BSIM4 DC core, whose threshold, drain
//! current and conductances are held to the oracle ([`bsim4`],
//! `docs/bsim4.md`). No device model implements a block yet.
//! It also holds the counter-based Monte Carlo sampling specified in
//! `docs/monte-carlo.md` ([`monte_carlo`]). See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod ac;
pub mod bsim4;
pub mod mna;
pub mod monte_carlo;
pub mod newton;
pub mod solver;
pub mod transient;
