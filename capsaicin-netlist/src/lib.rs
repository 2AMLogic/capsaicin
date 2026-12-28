//! capsaicin-netlist: lexer, parser and parameter evaluator for the linear
//! SPICE subset.
//!
//! The crate turns a deck into a [`Deck`] of statements, checks every
//! construct it does not support, evaluates `.param` expressions and
//! subcircuits the way ngspice does, and prints a deck back as text.
//!
//! ```
//! use capsaicin_netlist::{Parser, Statement, Element};
//!
//! let deck = Parser::new().parse_str(
//!     "RC divider\n.param r={2k}\nV1 in 0 5\nR1 in out {r}\nR2 out 0 {r}\n.op\n",
//! )?;
//! assert_eq!(deck.statements.len(), 5);
//! assert_eq!(deck.title, "RC divider");
//!
//! // Expand: every value evaluated, subcircuits instantiated.
//! let flat = capsaicin_netlist::expand(&deck)?;
//! assert_eq!(flat.elements.len(), 3);
//!
//! // Round-trip through the debug printer.
//! let text = deck.to_string();
//! assert_eq!(Parser::new().parse_str(&text)?, deck);
//! # Ok::<(), capsaicin_netlist::Error>(())
//! ```
//!
//! Errors carry file, line and column:
//!
//! ```
//! use capsaicin_netlist::Parser;
//!
//! let err = Parser::new()
//!     .parse_str("deck\nM1 d g s b mosmod\n")
//!     .unwrap_err();
//! assert_eq!(
//!     err.to_string(),
//!     "<string>:2:1: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)",
//! );
//! ```
//!
//! The supported subset and the ngspice behaviours it was measured against
//! are documented in `docs/netlist-subset.md`.

pub mod ast;
pub mod error;
pub mod expand;
pub mod expr;
pub mod lexer;
pub mod parser;
pub mod printer;
pub mod source;

pub use ast::{
    AcSpec, AcSweep, AcSweepKind, Analysis, AnalysisCard, Coupling, DcSweep, Deck, Element,
    GlobalCard, IcCard, OptionCard, ParamCard, SaveCard, SaveVector, Statement, SubcktDef,
    SubcktInstance, TempCard, Tran, TwoTerminal, Waveform,
};
pub use error::{Error, ErrorKind, Result};
pub use expand::{expand, FlatCircuit, FlatElement, FlatWaveform};
pub use expr::{parse_number, parse_signed_number, scale_factor, Expr, ExprKind};
pub use parser::{FileResolver, FsResolver, MemResolver, ParseOptions, Parser, PathKind};
pub use printer::{write_deck, write_element, write_statement};
pub use source::{FileId, Location, SourceMap, Span};

/// Convenience: parses a string as a deck with default options.
pub fn parse_str(text: &str) -> Result<Deck> {
    Parser::new().parse_str(text)
}
