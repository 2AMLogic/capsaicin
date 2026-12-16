//! BSIM4, written from the manuals.
//!
//! The DC core ([`dc`]) so far evaluates the threshold voltage of chapter 2
//! with the temperature mapping of chapter 12 (`tempmod` 0), held to the
//! oracle by `capsaicin/tests/bsim4_oracle.rs`; `docs/bsim4.md` records
//! what is covered. Features that the oracle decks do not yet reach return
//! [`Unsupported`]. The drain current and its conductances follow under
//! #120. The forward-mode automatic differentiation ([`dual`]) is kept
//! for them.
//!
//! The reference is the BSIM4.5.0 manual (BSIM Group, UC Berkeley, 2005,
//! `docs/sources.md`, row "BSIM4.5.0 manual"). The Berkeley reference code
//! and the oracle's BSIM4 sources are not opened for this model
//! (`CONTRIBUTING.md`, the licence boundary).

pub mod dc;
pub mod dual;
pub mod params;

pub use dc::{Dc, Unsupported};
pub use params::{Instance, Params, Polarity};
