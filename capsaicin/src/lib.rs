//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! [`dc`] runs operating points and one- or two-source DC sweeps of linear
//! SPICE decks. The crate holds the modified nodal analysis
//! assembly of a circuit, [`mna`]: the flattened circuit, its unknowns, the
//! fixed sparsity pattern of the system matrix and the stamps that write
//! element values into it. [`solver`] provides sparse LU for real and
//! complex values. For linear circuits, [`ac`] sweeps a frequency grid
//! and [`transient`] uses trapezoidal or Gear-2 integration with
//! error-controlled steps and breakpoints, and gives a block that carries
//! a charge its current over a prescribed waveform (`docs/transient.md`).
//! The crate also holds the Newton iteration that finds the DC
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
pub mod dc;
pub mod mna;
pub mod monte_carlo;
pub mod newton;
pub mod solver;
pub mod transient;
