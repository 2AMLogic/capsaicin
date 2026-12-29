//! The SPICE semiconductor junction diode, `level = 1` and `level = 3`.
//!
//! A [`Model`] is a `.model ... d` card and an [`Instance`] an instance line;
//! [`DiodeBlock`] evaluates any number of instances together as a
//! [`Block`](crate::newton::Block), for the operating point, the small-signal
//! analysis around it and the transient analysis. A parameter the model does
//! not implement is refused, never ignored.
//!
//! The equations are those of the ngspice-47 user manual, sections 7.2 and
//! 7.2.2; `docs/diode.md` lists the parameters and every place where probe
//! decks on the oracle were needed to settle what the manual does not.

mod block;
mod model;
mod scaled;

pub use block::{DiodeBlock, Environment};
pub use model::{DiodeError, Instance, Model};
