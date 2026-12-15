//! capsaicin-diff: read ngspice raw files and compare waveforms against
//! tolerances.
//!
//! [`raw`] reads the files ngspice writes, binary or ASCII, real or complex.
//! [`compare`] aligns two plots on their independent variable and judges
//! every common signal against a tolerance. The `capsaicin-diff` binary
//! exposes both as a command that exits non-zero when a signal is out of
//! tolerance; see the crate README for its use.

pub mod compare;
pub mod complex;
pub mod raw;

pub use complex::Complex;
