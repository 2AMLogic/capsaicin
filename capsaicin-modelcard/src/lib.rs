//! A SPICE model-card and library reader for open-PDK MOSFETs.
//!
//! The crate reads what a PDK ships around each device and resolves one
//! instance of it: the `.model` cards of a binned BSIM4 family, the `.lib`
//! sections that hold a corner, the `.param` statements they carry, and the
//! subcircuit wrappers that stand between a deck and the MOSFET. Nothing of
//! a PDK is vendored; the libraries are read from an install of
//! [2AMLogic/pdks] (see [`pdk`]).
//!
//! [2AMLogic/pdks]: https://github.com/2AMLogic/pdks
//!
//! Passive devices compiled from Verilog-A sit behind wrappers of their own;
//! [`wrapper`] resolves those.
//!
//! # Load a corner
//!
//! sky130 is one file with a `.lib` section per corner; gf180mcu is the
//! global switches of `design.spice` followed by a corner section. Both
//! load through [`LibraryBuilder`], and [`Pdks`] knows each layout.
//!
//! ```no_run
//! use capsaicin_modelcard::{Pdks, Pdk};
//!
//! # fn main() -> Result<(), capsaicin_modelcard::Error> {
//! let pdks = Pdks::from_env()?;
//! let sky = pdks.library(Pdk::Sky130, "tt")?;
//! let gf = pdks.library(Pdk::Gf180mcu, "typical")?;
//! # let _ = (sky, gf);
//! # Ok(())
//! # }
//! ```
//!
//! For the numeric BSIM-CMG 107 cards in ASAP7, [`Asap7Corner`] reads the
//! original HSPICE corner file and resolves explicit instance length and fins.
//!
//! # Resolve an instance
//!
//! Parameters go in as the PDK's own decks write them: micrometres for
//! sky130, whose library sets `.option scale=1u`; metres for gf180mcu. What
//! comes out is in metres.
//!
//! ```no_run
//! # use capsaicin_modelcard::{Instance, Pdks, Pdk};
//! # fn main() -> Result<(), capsaicin_modelcard::Error> {
//! # let sky = Pdks::from_env()?.library(Pdk::Sky130, "tt")?;
//! let fet = sky.resolve(&Instance::subckt("sky130_fd_pr__nfet_01v8").w(1.0).l(0.15))?;
//! assert_eq!(fet.bin, "sky130_fd_pr__nfet_01v8__model.62");
//! assert_eq!(fet.l, 1.5e-7);
//! assert_eq!(fet.param("level"), Some(54.0));
//! # Ok(())
//! # }
//! ```
//!
//! # What is checked against ngspice
//!
//! ngspice is the oracle. `tests/pdk_oracle.rs` runs it on the installed
//! PDKs and checks, per device, corner and geometry, that this crate picks
//! the same bin and evaluates the same model parameters; it is skipped
//! when `PDK_ROOT` is not set. `tests/pdk_models.rs` resolves every bin of
//! every MOSFET family in every corner, and `tests/timing.rs` reports how
//! long the two libraries take to load. The guide, the bin rules as
//! measured, and those timings are in `docs/modelcard.md`.

#![forbid(unsafe_code)]

mod asap7;
pub mod error;
pub mod expr;
pub mod library;
pub mod pdk;
pub mod psp;
pub mod resolve;
pub mod wrapper;

mod ast;
mod text;

pub use asap7::Asap7Corner;
pub use error::{Error, Location};
pub use library::{Bin, Library, LibraryBuilder, LoadStats, MosDevice, Subckt, Warning};
pub use pdk::{Pdk, Pdks};
pub use psp::{PspArguments, PspDevice, PSP103_INSTANCE_PARAMETERS};
pub use resolve::{
    BinRule, Binding, Instance, Resistance, ResolveKind, ResolvedInstance, SeriesResistance,
    SeriesResistor, Sg13Hbt, BIN_EDGE_TOLERANCE,
};
pub use wrapper::{WrapperDevice, WrapperDiode, WrapperNode};
