//! BSIM4, written from the manuals.
//!
//! The DC core ([`dc`]) evaluates the drain current and its conductances
//! for the feature set the sky130 and gf180mcu cards reach, which
//! `docs/bsim4.md` records: the threshold-voltage model of chapter 2, the
//! channel-charge model of chapter 3, the drain-current model of chapter 5
//! with `mobmod` 0 and `rdsmod` 0 and 1, the impact-ionisation and GIDL
//! currents of chapter 6, the layout dependence of chapter 11, the
//! temperature model of chapter 12 with `tempmod` 0, and the stress model
//! of chapter 13. Its derivatives are carried by forward-mode automatic
//! differentiation ([`dual`]) rather than derived by hand.
//!
//! The reference is the BSIM4.5.0 manual (BSIM Group, UC Berkeley, 2005,
//! `docs/sources.md`, row "BSIM4.5.0 manual"). The Berkeley reference code
//! and the oracle's BSIM4 sources are not opened for this model
//! (`CONTRIBUTING.md`, the licence boundary).

pub mod dc;
pub mod dual;
pub mod params;

pub use dc::{Dc, DcPoint};
pub use params::{Instance, Params, Polarity};
