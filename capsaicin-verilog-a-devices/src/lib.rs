//! The device blocks generated from Verilog-A by
//! [`capsaicin-verilog-a`](https://docs.rs/capsaicin-verilog-a): Rust that
//! implements [`capsaicin::newton::Block`], the batched device interface
//! the Newton iteration drives, for the smoke-test models of the compiler.
//!
//! Each device is one module under [`generated`], written ahead of time by
//! the `emit` example of the compiler from a fixture under
//! `capsaicin-verilog-a/tests/fixtures/smoke/` and committed here; the
//! header of the file records the command, and `tests/generated.rs`
//! regenerates the file and fails on a difference. The smoke models are
//! tests of the compiler, not supported device models.
//!
//! A device is a block of instances: one lane per instance, with the
//! parameters and the temperature bound per instance, as struct-of-arrays
//! columns. The resistor with its parameters bound by name:
//!
//! ```
//! use capsaicin::newton::Block;
//! use capsaicin_verilog_a_devices::generated::smoke_resistor::{SmokeResistor, SmokeResistorInstance};
//! use capsaicin_verilog_a_devices::Argument;
//!
//! let first = SmokeResistorInstance::bind(300.15, &[("r", Argument::from(2.0e3))])?;
//! let second = SmokeResistorInstance::bind(350.15, &[("count", Argument::from(3)), ("tc1", Argument::from(0.005))])?;
//! assert_eq!(second.r, 1.0e3);
//! assert_eq!(second.count, 3);
//! let block = SmokeResistor::from_instances(&[first, second])?;
//! assert_eq!(block.terminals(), 2);
//! assert_eq!(block.lanes(), 2);
//! # Ok::<(), capsaicin_verilog_a_devices::BindError>(())
//! ```
//!
//! Every value is checked against the ranges of its parameter before it
//! reaches `evaluate`, and the error names the parameter:
//!
//! ```
//! use capsaicin_verilog_a_devices::generated::smoke_resistor::SmokeResistorInstance;
//! use capsaicin_verilog_a_devices::{Argument, BindError};
//!
//! let error = SmokeResistorInstance::bind(300.15, &[("count", Argument::from(2))]).unwrap_err();
//! assert_eq!(error, BindError::out_of_range("smoke_resistor", "count", Argument::from(2)));
//! assert_eq!(error.to_string(), "the value 2 is out of range for parameter 'count' of smoke_resistor");
//!
//! let error = SmokeResistorInstance::bind(300.15, &[("nope", Argument::from(1.0))]).unwrap_err();
//! assert_eq!(error.to_string(), "smoke_resistor has no parameter 'nope'");
//! ```
//!
//! [`Block`]: capsaicin::newton::Block

pub mod generated;
pub mod support;

pub use support::{Argument, BindError, Constants};
