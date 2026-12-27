//! `capsaicin-device-oracle`: the single-device oracle harness.
//!
//! For a PDK device, a geometry, a corner and a temperature, the harness
//! drives the pinned ngspice to produce a reference table of terminal
//! currents, conductances and capacitances over a bias grid, validates the
//! table against its own consistency rules and caches it outside the tree.
//! The comparison metric a model implementation must meet is defined in
//! [`compare`] and documented in `docs/models.md`.
//!
//! ```no_run
//! use capsaicin_device_oracle::compare;
//! use capsaicin_device_oracle::harness::{self, Harness};
//! use capsaicin_device_oracle::ngspice::Oracle;
//! use capsaicin_device_oracle::request::{PdkId, RequestSpec};
//!
//! # fn main() -> Result<(), String> {
//! let mut spec = RequestSpec::new(PdkId::Gf180mcu, "nfet_03v3");
//! spec.corner = Some("ss".to_string());
//! let request = spec.resolve()?;
//! let oracle = Oracle::locate(None)?;
//! let harness = Harness::new(oracle, harness::default_pdk_root(None), harness::default_cache_dir(None));
//! let generated = harness.generate(&request, false)?;
//! let result = compare::compare(&generated.table, &generated.table, &Default::default())?;
//! assert!(result.passed());
//! # Ok(()) }
//! ```

pub mod compare;
pub mod date;
pub mod deck;
pub mod harness;
pub mod hash;
pub mod identify;
pub mod ngspice;
pub mod request;
pub mod table;
pub mod validate;
pub mod wrdata;

pub use table::{Point, ReferenceTable, SCHEMA_VERSION};

/// Bumped with the crate; written into every table header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
