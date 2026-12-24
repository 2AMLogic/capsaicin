//! Measurement harness for the Verilog-A route study.
//!
//! [`docs/verilog-a.md`](https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md)
//! decides between loading compiled models and compiling Verilog-A to
//! batched code. It rests on one measurement, made here: the same toy
//! device model, evaluated batched over instances (the form a Verilog-A
//! compiler would emit), by one direct scalar call per instance, and by one
//! scalar call per instance through an opaque C ABI (the form of a model
//! loaded from a compiled shared object).
//!
//! Nothing here loads a compiled model or declares an external model
//! interface. The opaque ABI in [`modes`] is a stand-in written for the
//! study. The models in [`toy`] are not compact models.
//!
//! The module is not part of the `capsaicin` library. `scalar_call.rs`,
//! beside it, includes it for the measurement, and `tests/study.rs`
//! includes it for the tests. Run `cargo bench --bench scalar_call` for
//! the table.

pub mod data;
pub mod driver;
pub mod modes;
pub mod timing;
pub mod toy;
