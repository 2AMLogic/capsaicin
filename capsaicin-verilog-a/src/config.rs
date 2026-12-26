//! The public configuration of a run: where includes are found, which
//! macros are defined before any file is read, and the limits.

use std::path::{Path, PathBuf};

/// A macro defined before any file is read, as a `-D` option defines one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Define {
    pub name: String,
    /// The macro text, lexed as Verilog-A tokens. Empty for a macro that is
    /// only tested with `ifdef.
    pub value: String,
}

impl Define {
    /// A macro with no text, for `ifdef.
    pub fn flag(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: String::new(),
        }
    }

    /// An object-like macro whose text is `value`.
    pub fn with_value(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// What keeps hostile or broken input from exhausting memory or the stack.
/// The defaults are generous for real models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Files on one `include chain (default 64).
    pub max_include_depth: usize,
    /// Bytes per file (default 16 MiB).
    pub max_file_bytes: usize,
    /// Bytes summed over all files of one run (default 64 MiB).
    pub max_total_bytes: usize,
    /// Macro calls of one run (default 1 million).
    pub max_expansions: usize,
    /// Macro calls nested in one another's argument lists (default 200).
    pub max_expansion_depth: usize,
    /// Tokens macro expansion puts into the stream (default 4 million).
    pub max_expanded_tokens: usize,
    /// Parentheses, unary operators, calls, blocks and statements nested
    /// one inside another in one construct (default 200).
    pub max_nesting_depth: usize,
    /// Levels of one expression tree (default 500): each operator, pair of
    /// parentheses, call and conditional above an operand is one, so a chain
    /// of `n` binary operators is `n + 1` levels. Code that walks, prints,
    /// clones, compares or drops an expression recurses once per level, so
    /// a much larger value can exhaust the stack.
    pub max_expression_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_include_depth: 64,
            max_file_bytes: 16 << 20,
            max_total_bytes: 64 << 20,
            max_expansions: 1_000_000,
            max_expansion_depth: 200,
            max_expanded_tokens: 4_000_000,
            max_nesting_depth: 200,
            max_expression_depth: 500,
        }
    }
}

/// The configuration of one run.
///
/// The default defines the two predefined macros of
/// [`docs/verilog-a.md`](https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md):
/// `` `__VAMS_ENABLE__ ``, which the LRM asks every Verilog-AMS implementation
/// to define (clause 10.5), and `` `__CAPSAICIN__ ``, this simulator's
/// selector. No include path is set, so a relative include is looked up in
/// the directory of the file that names it and nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Searched, in order, for a relative include that is not in the
    /// directory of the file that names it.
    pub include_paths: Vec<PathBuf>,
    /// Macros defined before any file is read, in order. Each is predefined:
    /// an `undef of it has no effect (LRM clause 10.4).
    pub defines: Vec<Define>,
    pub limits: Limits,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            include_paths: Vec::new(),
            defines: vec![
                Define::flag("__VAMS_ENABLE__"),
                Define::flag("__CAPSAICIN__"),
            ],
            limits: Limits::default(),
        }
    }
}

impl Config {
    /// Adds a directory to the end of the include search path.
    pub fn with_include_path(mut self, path: impl AsRef<Path>) -> Self {
        self.include_paths.push(path.as_ref().to_path_buf());
        self
    }

    /// Adds a predefined macro after those already configured.
    pub fn with_define(mut self, define: Define) -> Self {
        self.defines.push(define);
        self
    }
}
