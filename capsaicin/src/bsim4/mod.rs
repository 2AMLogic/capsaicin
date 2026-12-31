//! BSIM4, written from the manuals.
//!
//! The DC core ([`dc`]) evaluates, on a card of either polarity, the
//! threshold voltage of chapter 2, the gate overdrive and channel charge
//! of chapter 3, the bulk charge factor, mobility, series resistance,
//! `Vdsat`, `Vdseff` and drain current of chapter 5, the output
//! conductance of 5.7, the substrate current and the gate-induced drain and
//! source leakage of chapter 6, the
//! temperature mapping of chapter 12 (`tempmod` 0 and 1), the stress
//! effect of chapter 13 and the substrate-resistance network of 8.3.2
//! (`rbodymod` 1 and 2), with `gm`, `gds` and `gmb` from the current
//! derivatives. `capsaicin/tests/
//! bsim4_oracle.rs` holds each to the oracle on the decks of
//! `capsaicin/tests/bsim4_decks/`; `docs/bsim4.md` records what is covered
//! and where the oracle differs from the page. Features that the oracle
//! decks do not yet reach return [`Unsupported`]. For each card in
//! `bsim4_decks/aborted/`, both current entry points name the parameter
//! that prevents evaluation.
//! The depletion charge and capacitance of the source and drain junctions
//! (10.2, 12.6) are [`Dc::junction_charges`]; the intrinsic gate and channel
//! charges and capacitances of chapter 7 (`capmod = 2`) are
//! [`Dc::terminal_charges`], and those of the gate overlap and fringing
//! [`Dc::overlap_charges`].
//!
//! [`Block`] evaluates many instances at once, from and to
//! struct-of-arrays buffers, with each instance's bias-independent setup
//! done once. On x86-64 with SSE2 and AArch64 with NEON, pairs evaluate
//! the source-relative voltages, effective body bias and depletion lengths
//! with packed doubles. Network solves and the remaining channel equations
//! run per lane. Pairs without cached setup or with a lower body-bias limit
//! below −30 V, odd tails and other targets use scalar arithmetic.
//! [`Block::evaluate_scalar`] selects it explicitly.
//!
//! [`MosfetBlock`] places that evaluator in the Newton iteration of
//! [`newton`](crate::newton), for a DC operating point.
//!
//! Reproduce the per-field bit comparisons and the ngspice-47 checks on
//! the pinned sky130 and gf180mcu decks from the workspace root.
//!
//! ```sh
//! cargo test --release -p capsaicin --lib bsim4
//! cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
//! eval "$(cargo run -q -p capsaicin-corpus -- env)"
//! CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test --release -p capsaicin --test bsim4_oracle
//! ```
//!
//! The reference is the BSIM4.5.0 manual (BSIM Group, UC Berkeley, 2005,
//! `docs/sources.md`, row "BSIM4.5.0 manual"). The Berkeley reference code
//! and the oracle's BSIM4 sources are not opened for this model
//! (`CONTRIBUTING.md`, the licence boundary).

mod block;
mod body;
mod charge;
pub mod dc;
mod junction;
mod mosfet;
pub mod params;
mod tangent;

pub use block::{Block, Field, Outputs};
pub use charge::TerminalCharges;
pub use dc::{Dc, GateNetwork, OperatingPoint, Unsupported};
pub use junction::JunctionCharge;
pub use mosfet::{MosfetBlock, SetupError};
pub use params::{Instance, Params, Polarity, Release};
