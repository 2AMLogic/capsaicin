//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! This release holds the crate name and no simulator yet, apart from two
//! pieces: the measurement harness behind the Verilog-A route study
//! ([`study`]) and the sparse LU behind one trait ([`solver`]). See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod solver;
pub mod study;
