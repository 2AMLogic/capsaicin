//! capsaicin-verilog-a: the source-aware lexer and macro preprocessor of the
//! Verilog-A front end.
//!
//! The crate turns Verilog-A source text into a flat stream of
//! [`Token`]s. Every token carries the [`Span`] of the text it was written
//! at, so a token that macro expansion copies out of a definition still
//! points into that definition, and a token that came from an expansion also
//! carries the [`Invocation`]s that put it there. The crate parses nothing:
//! that is the next stage, issue #277.
//!
//! ```
//! use capsaicin_verilog_a::{Config, MemProvider, Preprocessor, TokenKind};
//!
//! # fn main() -> Result<(), capsaicin_verilog_a::Diagnostics> {
//! let mut files = MemProvider::new();
//! files.add("discipline.h", "`ifndef D\n`else\n`define D\n`endif\n");
//! let mut preprocessor = Preprocessor::new(
//!     Config::default().with_include_path("lib"),
//!     Box::new(files),
//! );
//! let stream = preprocessor.preprocess_str(
//!     "top.va",
//!     "`include \"discipline.h\"\n`define TWICE(x) ((x) + (x))\nmodule top;\nendmodule\n",
//! )?;
//! assert_eq!(stream.spelling(), "module top ; endmodule");
//! # let _ = TokenKind::Ident(String::new());
//! # Ok(())
//! # }
//! ```
//!
//! A run collects a diagnostic for every problem it can recover from, each
//! naming its file, line and column:
//!
//! ```
//! use capsaicin_verilog_a::{Config, MemProvider, Preprocessor};
//!
//! let mut preprocessor = Preprocessor::new(Config::default(), Box::new(MemProvider::new()));
//! let diagnostics = preprocessor
//!     .preprocess_str("t.va", "`define PAIR(a, b) (a) + (b)\n`PAIR(1)\n")
//!     .unwrap_err();
//! assert_eq!(
//!     diagnostics.to_string(),
//!     "t.va:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given",
//! );
//! ```
//!
//! The token stream, the configuration and the diagnostics are documented in
//! `docs/verilog-a.md`.

pub mod config;
pub mod diagnostic;
pub mod files;
pub mod keywords;
pub mod lexer;
pub mod preprocess;
pub mod source;

pub use config::{Config, Define, Limits};
pub use diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
pub use files::{FileProvider, FsProvider, MemProvider};
pub use lexer::{Base, RawToken, TokenKind};
pub use preprocess::{
    directive_policy, DirectivePolicy, Invocation, Preprocessor, Token, TokenStream,
};
pub use source::{FileId, Location, SourceMap, Span};
