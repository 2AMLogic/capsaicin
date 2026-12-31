//! Helpers the integration tests share: a run over an in-memory tree, a
//! position in a fixture read from the fixture's own text, and, in [`model`],
//! the smoke fixtures and the models lowered from them.

#![allow(dead_code)]

pub mod model;

use std::path::Path;

use capsaicin_verilog_a::{
    Config, Diagnostics, Location, MemProvider, Parser, Preprocessor, SyntaxTree, TokenStream,
};

pub trait Shifted {
    /// The same position, `columns` further to the right.
    fn shifted_by(self, columns: usize) -> Location;
}

impl Shifted for Location {
    fn shifted_by(mut self, columns: usize) -> Location {
        self.column += columns;
        self
    }
}

/// A diagnostic followed by its notes, as `Diagnostics::to_string` prints
/// it: the main line, then each note indented by two spaces.
pub fn noted(lines: &[&str]) -> String {
    lines.join("\n  ")
}

/// The 1-based line and column of the `nth` occurrence (from 0) of `needle`
/// in `text`.
pub fn line_column(text: &str, needle: &str, nth: usize) -> (usize, usize) {
    let mut from = 0;
    let mut found = None;
    for _ in 0..=nth {
        found = text[from..].find(needle).map(|at| from + at);
        match found {
            Some(at) => from = at + 1,
            None => panic!("{needle:?} occurs fewer than {} times", nth + 1),
        }
    }
    let at = found.expect("found above");
    let before = &text[..at];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    (line, column)
}

/// A preprocessor over an in-memory tree, with `files` as `(path, text)`.
pub fn with_files(config: Config, files: &[(&str, &str)]) -> Preprocessor {
    let mut provider = MemProvider::new();
    for (path, content) in files {
        provider.add(Path::new(path), *content);
    }
    Preprocessor::new(config, Box::new(provider))
}

/// Preprocesses `text` as the top-level file `<string>`, reading `files`.
pub fn run_with(
    config: Config,
    files: &[(&str, &str)],
    text: &str,
) -> Result<TokenStream, Diagnostics> {
    with_files(config, files).preprocess_str("<string>", text)
}

pub fn run(files: &[(&str, &str)], text: &str) -> Result<TokenStream, Diagnostics> {
    run_with(Config::default(), files, text)
}

pub fn ok(files: &[(&str, &str)], text: &str) -> TokenStream {
    run(files, text).unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
}

pub fn spelling(files: &[(&str, &str)], text: &str) -> String {
    ok(files, text).spelling()
}

pub fn errors(files: &[(&str, &str)], text: &str) -> Vec<String> {
    run(files, text)
        .expect_err("the input has diagnostics")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Preprocesses `text` as the top-level file `<string>`, reading `files`,
/// then parses the token stream.
pub fn parse_with(
    config: Config,
    files: &[(&str, &str)],
    text: &str,
) -> Result<SyntaxTree, Diagnostics> {
    Parser::new(config.limits).parse(run_with(config, files, text)?)
}

pub fn parse(files: &[(&str, &str)], text: &str) -> Result<SyntaxTree, Diagnostics> {
    parse_with(Config::default(), files, text)
}

/// The tree of `text`, or a panic that prints every diagnostic.
pub fn parsed(files: &[(&str, &str)], text: &str) -> SyntaxTree {
    parse(files, text).unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
}

/// The tree of `text` with no file but the top-level one.
pub fn tree(text: &str) -> SyntaxTree {
    parsed(&[], text)
}

/// Every diagnostic of parsing `text`, as it prints.
pub fn failures(files: &[(&str, &str)], text: &str) -> Vec<String> {
    parse(files, text)
        .expect_err("the input has diagnostics")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The one module of `text`.
pub fn module(text: &str) -> capsaicin_verilog_a::Module {
    let tree = tree(text);
    let [capsaicin_verilog_a::Description::Module(module)] = tree.descriptions.as_slice() else {
        panic!("expected exactly one module in {text}");
    };
    module.clone()
}
