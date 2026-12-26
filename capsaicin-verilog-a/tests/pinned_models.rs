//! The preprocessor against a compact model the oracle compiles, when the
//! checkout has one. Nothing from the model is committed: the test reads the
//! directory that `CAPSAICIN_VA_ROOT` names, `libs.tech/verilog-a` of
//! `IHP-GmbH/IHP-Open-PDK` at the revision `tools/oracle/osdi.lock` pins, and
//! is skipped without it. Run it with
//! `CAPSAICIN_VA_ROOT=<dir> cargo test -p capsaicin-verilog-a -- --ignored`.

use std::path::PathBuf;

use capsaicin_verilog_a::{Config, FsProvider, Preprocessor, TokenKind};

#[test]
#[ignore = "needs CAPSAICIN_VA_ROOT, the verilog-a directory of IHP-Open-PDK"]
fn psp103_preprocesses_without_a_diagnostic() {
    let root = match std::env::var_os("CAPSAICIN_VA_ROOT") {
        Some(root) => PathBuf::from(root),
        None => {
            eprintln!("skipping: CAPSAICIN_VA_ROOT is not set");
            return;
        }
    };
    let config = Config::default()
        .with_include_path(root.join("psp103"))
        .with_include_path(root.join("mosvar"));
    let mut preprocessor = Preprocessor::new(config, Box::new(FsProvider));
    for top in ["psp103.va", "psp103_nqs.va", "psp103t.va", "juncap200.va"] {
        let path = root.join("psp103").join(top);
        let stream = preprocessor
            .preprocess_file(&path)
            .unwrap_or_else(|diagnostics| panic!("{top}: {diagnostics}"));
        assert!(
            stream
                .tokens()
                .iter()
                .any(|token| token.kind == TokenKind::Keyword("module")),
            "{top} holds a module"
        );
        eprintln!(
            "{}: {} tokens from {} files",
            top,
            stream.tokens().len(),
            stream.sources().files().len()
        );
    }
}
