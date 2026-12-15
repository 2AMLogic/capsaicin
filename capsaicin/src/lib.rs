//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! Nothing simulates yet. The crate holds the modified nodal analysis
//! assembly of a linear circuit, [`mna`]: the flattened circuit, its
//! unknowns, the fixed sparsity pattern of the system matrix and the stamps
//! that write element values into it; the sparse LU behind one trait,
//! [`solver`]; the counter-based Monte Carlo sampling specified in
//! `docs/monte-carlo.md` ([`monte_carlo`]); and the measurement harness behind
//! the Verilog-A route study ([`study`]). See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod mna;
pub mod monte_carlo;
pub mod solver;
pub mod study;
