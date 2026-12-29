//! The built-in Gummel-Poon bipolar transistor, `level = 1` of an `npn` or
//! `pnp` card, as a [`Block`](crate::newton::Block) (`docs/bjt.md`).
//!
//! [`Model`] and [`Instance`] take parameters by name and refuse what the
//! model does not implement; [`BjtBlock`] scales them to each instance's
//! temperature and size and evaluates the instances together.

mod block;
mod equations;
mod model;
mod scaled;
#[cfg(test)]
mod tests;

pub use crate::diode::Environment;
pub use block::BjtBlock;
pub use model::{BjtError, Instance, Model, Polarity};
