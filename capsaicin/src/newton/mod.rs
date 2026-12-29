//! The Newton iteration of the DC operating point, with device limiting,
//! gmin stepping and source stepping.
//!
//! A circuit with nonlinear devices is solved by linearising every device
//! at an expansion point, solving the linearised circuit for the next
//! iterate, and repeating until an iterate no longer moves. The devices
//! are [`Block`]s: every instance of one model evaluated in one call, in a
//! `[field][lane]` layout. The iteration gathers their terminal voltages,
//! limits them, calls each block once and stamps the result, so the blocks
//! never touch the matrix and keep no state between calls.
//!
//! ```
//! use capsaicin::mna::Circuit;
//! use capsaicin::newton::{Block, Linearized, OperatingPoint, Options, Path};
//!
//! struct Cubic {
//!     g: f64,
//!     b: f64,
//! }
//!
//! impl Block for Cubic {
//!     fn terminals(&self) -> usize {
//!         2
//!     }
//!
//!     fn evaluate(&self, v: &[f64], _: f64, out: &mut Linearized) {
//!         for lane in 0..out.lanes() {
//!             let voltage = v[lane] - v[out.lanes() + lane];
//!             let current = self.g * voltage + self.b * voltage.powi(3);
//!             let conductance = self.g + 3.0 * self.b * voltage * voltage;
//!             out.set_current(0, lane, current);
//!             out.set_current(1, lane, -current);
//!             out.set_conductance(0, 0, lane, conductance);
//!             out.set_conductance(0, 1, lane, -conductance);
//!             out.set_conductance(1, 0, lane, -conductance);
//!             out.set_conductance(1, 1, lane, conductance);
//!         }
//!     }
//! }
//!
//! let mut circuit = Circuit::new();
//! circuit
//!     .voltage_source("v1", "in", "0", 5.0)
//!     .resistor("r1", "in", "a", 1e3)
//!     .nonlinear("n1", ["a", "0"]);
//! let assembly = circuit.assemble()?;
//! let block = Cubic { g: 1e-3, b: 1e-4 };
//!
//! let mut op = OperatingPoint::new(&assembly, &Options::default());
//! op.block(&block, &[0])?;
//! let converged = op.solve()?;
//!
//! // (5 - v) / 1k = 1e-3 v + 1e-4 v^3.
//! assert_eq!(converged.path, Path::Direct);
//! assert!((op.node_voltage("a").unwrap() - 2.0617770665).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The layout is:
//!
//! - [`block`]: the [`Block`] a device model implements, its
//!   [`Linearized`] output, the [`Charges`] of a block that carries a
//!   charge, and the [`Limiter`]s that bound its voltages.
//! - [`limiting`]: junction limiting and FET limiting.
//! - [`operating_point`]: [`OperatingPoint`], the iteration, the stepping
//!   aids and what they report, and the small-signal model
//!   [`crate::ac`] stamps around a converged operating point.
//! - [`schedule`]: the gmin and source scales each step solves at.
//! - [`solver`]: the [`LinearSolver`] the iteration needs, and [`DenseLu`].
//! - [`tolerance`]: the convergence criterion.
//!
//! A junction's voltage limiting is SPICE's (Nagel, SPICE2, UCB/ERL M520,
//! 1975). The tolerances, the convergence criterion and the two stepping
//! aids follow the oracle's manual (ngspice-47, sections 1.4, 11.1.2 and
//! 11.3.5). `docs/newton.md` sets out the whole scheme.

pub mod block;
pub mod limiting;
pub mod operating_point;
pub mod schedule;
pub mod solver;
pub mod tolerance;

#[cfg(test)]
mod tests;

pub use block::{Block, Charges, DelayedGain, IntegralState, Limiter, Linearized};
pub(crate) use operating_point::SmallSignal;
pub use operating_point::{
    Attempt, Converged, NonConvergence, OperatingPoint, Options, Path, Reason, SetupError,
    SolveError,
};
pub use solver::{DenseLu, LinearSolver, Singular};
