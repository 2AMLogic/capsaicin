//! `capsaicin-corpus`: the manifest, fetch and oracle-runner tooling for the
//! deck corpus in `corpus/`. See `corpus/README.md` for the manifest's
//! semantics; the modules hold the contracts:
//!
//! - [`manifest`]: data model, invariants and size classes.
//! - [`paths`]: where the manifest and the corpus home are found.
//! - [`digest`]: SHA-256 pins and the tree digest of a materialized source.
//! - [`fetch`]: materializing a pinned source outside the tree, and checking
//!   it again offline.
//! - [`run`]: resolving the oracle and running decks under it.
//! - [`listing`]: device and node counts from the oracle's expanded listing.

pub mod digest;
pub mod fetch;
pub mod listing;
pub mod manifest;
pub mod paths;
pub mod run;
