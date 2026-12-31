//! Helpers for the tests that read a smoke fixture or lower a model.

use std::path::{Path, PathBuf};

use capsaicin_verilog_a::{Config, FsProvider, Lowerer, Model, Parser, Preprocessor, SyntaxTree};

/// The path of a file under `tests/fixtures/smoke/`.
pub fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/smoke")
        .join(relative)
}

/// Preprocesses and parses a smoke fixture with no diagnostic, or panics
/// with every diagnostic it has.
pub fn parse_fixture(relative: &str) -> SyntaxTree {
    let stream = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(fixture(relative))
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"))
}

/// The one module of a lowered tree.
pub fn one_model(tree: &SyntaxTree) -> Model {
    let models = Lowerer::new()
        .lower(tree)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    assert_eq!(models.len(), 1, "one module per tree");
    models.into_iter().next().unwrap()
}

/// The one module of a smoke fixture, lowered.
pub fn lower_fixture(relative: &str) -> Model {
    one_model(&parse_fixture(relative))
}

/// Every column of the matrix sums to zero over the nets, and every row.
pub fn conserved(matrix: &[Vec<f64>]) {
    let largest = matrix.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let limit = 1e-12 * largest;
    for column in 0..matrix[0].len() {
        let sum: f64 = matrix.iter().map(|row| row[column]).sum();
        assert!(sum.abs() <= limit, "column {column} sums to {sum}");
    }
    for (row, entries) in matrix.iter().enumerate() {
        let sum: f64 = entries.iter().sum();
        assert!(sum.abs() <= limit, "row {row} sums to {sum}");
    }
}
