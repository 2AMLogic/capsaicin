//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! Nothing simulates yet. The crate holds the modified nodal analysis
//! assembly of a linear circuit, [`mna`]: the flattened circuit, its
//! unknowns, the fixed sparsity pattern of the system matrix and the stamps
//! that write element values into it. The measurement harness behind the
//! Verilog-A route study is in [`study`]. See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod mna;
pub mod study;
