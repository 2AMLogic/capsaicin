//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! This release holds the crate name and contains no analysis yet. It holds
//! the counter-based Monte Carlo sampling specified in
//! `docs/monte-carlo.md` ([`monte_carlo`]) and the measurement harness
//! behind the Verilog-A route study ([`study`]). See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

pub mod monte_carlo;
pub mod study;
