//! Fixtures on disk, read through the file-system provider the way a run
//! from a command line reads them. Every file under `tests/fixtures/` was
//! written for this repository: none is copied from a model or a PDK.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin_verilog_a::{
    Config, Define, FsProvider, Location, Preprocessor, TokenKind, TokenStream,
};
use common::{line_column, Shifted};

fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(relative)
}

fn read(relative: &str) -> String {
    fs::read_to_string(fixture(relative)).expect("the fixture is read")
}

fn preprocess(path: &Path, config: Config) -> TokenStream {
    Preprocessor::new(config, Box::new(FsProvider))
        .preprocess_file(path)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
}

fn spelled(path: &Path, config: Config) -> String {
    preprocess(path, config).spelling()
}

fn count(stream: &TokenStream, kind: &TokenKind) -> usize {
    stream
        .tokens()
        .iter()
        .filter(|token| &token.kind == kind)
        .count()
}

fn keyword(stream: &TokenStream, word: &'static str) -> usize {
    count(stream, &TokenKind::Keyword(word))
}

/// Where the `nth` occurrence (from 0) of `needle` is written in the fixture
/// `relative`, read from the file itself.
fn at(relative: &str, needle: &str, nth: usize) -> Location {
    let (line, column) = line_column(&read(relative), needle, nth);
    Location {
        path: fixture(relative).display().to_string(),
        line,
        column,
    }
}

/// The invocations a token came from, innermost first, as their names and
/// invocation sites.
fn came_from(stream: &TokenStream, token: &capsaicin_verilog_a::Token) -> Vec<(String, Location)> {
    token
        .invocation_chain()
        .map(|invocation| {
            (
                invocation.name.clone(),
                stream.sources().location(invocation.site),
            )
        })
        .collect()
}

#[test]
fn an_object_like_macro_expands_to_another_macro() {
    let path = fixture("nested_macros.va");
    let stream = preprocess(&path, Config::default());
    assert_eq!(
        stream.spelling(),
        "module top ; parameter integer n = 4 ; endmodule"
    );
    let found: Vec<_> = stream
        .tokens()
        .iter()
        .filter(|token| token.kind == TokenKind::Integer("4".into()))
        .collect();
    assert_eq!(found.len(), 1);
    let token = found[0];
    assert_eq!(
        stream.location(token),
        at("nested_macros.va", "4\n", 0),
        "the token points into the text of the macro that wrote it"
    );
    assert_eq!(
        came_from(&stream, token),
        vec![
            ("WIDTH".to_string(), at("nested_macros.va", "`WIDTH\n", 0)),
            ("BUS".to_string(), at("nested_macros.va", "`BUS;", 0)),
        ],
        "innermost invocation first"
    );
    assert_eq!(
        stream.location(token).to_string(),
        format!("{}:1:15", path.display())
    );
}

#[test]
fn a_function_like_macro_substitutes_arguments_and_expands_nested_calls() {
    let path = fixture("function_macros.va");
    let stream = preprocess(&path, Config::default());
    assert_eq!(
        stream.spelling(),
        "module top ( a ) ; inout a ; electrical a ; parameter real gain = 2.5 ; \
         analog begin \
         V ( a ) <+ ( ( gain * 2.0 ) < ( 0.0 ) ? ( 0.0 ) : ( ( gain * 2.0 ) > ( 1.0 ) ? ( 1.0 ) : ( gain * 2.0 ) ) ) ; \
         V ( a ) <+ ( ( min ( gain , 1e-3 ) ) < ( 0.0 ) ? ( 0.0 ) : ( ( min ( gain , 1e-3 ) ) > ( 1.0 ) ? ( 1.0 ) : ( min ( gain , 1e-3 ) ) ) ) ; \
         end endmodule"
    );
    let tokens = stream.tokens();

    // The `(` that opens CLAMP's text in the LIMIT statement is the third
    // parenthesis, after those of the module header and of V(a): written in
    // the definition of CLAMP, under two invocations.
    let open = tokens
        .iter()
        .filter(|token| token.is_punct("("))
        .nth(2)
        .expect("the parenthesis of CLAMP's text");
    assert_eq!(
        stream.location(open),
        at("function_macros.va", ") ((x)", 0).shifted_by(2)
    );
    assert_eq!(
        came_from(&stream, open),
        vec![
            (
                "CLAMP".to_string(),
                at("function_macros.va", "`CLAMP(x, 0.0", 0)
            ),
            ("LIMIT".to_string(), at("function_macros.va", "`LIMIT(", 0)),
        ]
    );

    // An argument token is the call's own text: it stays where the call
    // wrote it and records no invocation of its own.
    let limit_call = at("function_macros.va", "`LIMIT(", 0);
    let gain = tokens
        .iter()
        .find(|token| {
            token.kind == TokenKind::Ident("gain".into())
                && stream.location(token).line == limit_call.line
        })
        .expect("gain as an argument of LIMIT");
    assert_eq!(
        stream.location(gain),
        at("function_macros.va", "`LIMIT(gain", 0).shifted_by("`LIMIT(".len())
    );
    assert!(came_from(&stream, gain).is_empty());

    // A comma inside parentheses is part of one argument, not a separator.
    let second_statement = at("function_macros.va", "`CLAMP(min(", 0);
    let commas: Vec<_> = tokens
        .iter()
        .filter(|token| token.is_punct(","))
        .filter(|token| stream.location(token).line == second_statement.line)
        .collect();
    assert_eq!(
        commas.len(),
        3,
        "min(gain, 1e-3), 0.0, 1.0: three commas in the call"
    );
    assert_eq!(
        stream.location(commas[0]),
        at("function_macros.va", "`CLAMP(min(", 0).shifted_by("`CLAMP(min(gain".len())
    );
    assert_eq!(
        stream
            .tokens()
            .iter()
            .filter(|token| token.kind == TokenKind::Real("1e-3".into()))
            .count(),
        3,
        "the first argument, commas and all, is substituted three times"
    );
}

#[test]
fn a_line_continued_definition_keeps_the_position_of_each_line() {
    let path = fixture("continuation.va");
    let stream = preprocess(&path, Config::default());
    assert_eq!(
        stream.spelling(),
        "module top ( a , b , c ) ; inout a , b , c ; analog V ( a ) <+ ( ( V ( b ) ) + ( V ( c ) ) + ( 0.0 ) ) ; endmodule"
    );
    let plus = stream
        .tokens()
        .iter()
        .filter(|token| token.is_punct("+"))
        .collect::<Vec<_>>();
    assert_eq!(plus.len(), 2);
    assert_eq!(
        plus.iter()
            .map(|token| stream.location(token))
            .collect::<Vec<_>>(),
        vec![
            at("continuation.va", "+ \\", 0),
            at("continuation.va", "+ \\", 1),
        ],
        "each + is where its own line wrote it"
    );
    assert_eq!(
        came_from(&stream, plus[1]),
        vec![("SUM3".to_string(), at("continuation.va", "`SUM3(", 0))]
    );
}

#[test]
fn undef_then_redefine_uses_the_new_text() {
    assert_eq!(
        spelled(&fixture("undef_redefine.va"), Config::default()),
        "module fresh ; parameter real m = 2.5k ; endmodule"
    );
}

fn conditional_spelling(config: Config) -> String {
    spelled(&fixture("conditionals.va"), config)
}

#[test]
fn nested_ifdef_in_taken_and_untaken_branches() {
    let both = Config::default()
        .with_define(Define::flag("OUTER"))
        .with_define(Define::flag("INNER"));
    assert_eq!(
        conditional_spelling(both),
        "parameter real both = 1.0 ; \
         parameter real fallback = 5.0 ; \
         parameter real a = 6.0 ; \
         parameter real d = 9.0 ; \
         parameter real g = 12.0 ;"
    );
    let outer_only = Config::default().with_define(Define::flag("OUTER"));
    assert_eq!(
        conditional_spelling(outer_only),
        "parameter real outer_only = 2.0 ; \
         parameter real fallback = 5.0 ; \
         parameter real a = 6.0 ; \
         parameter real d = 9.0 ; \
         parameter real g = 12.0 ;"
    );
    assert_eq!(
        conditional_spelling(Config::default()),
        "parameter real fallback = 5.0 ; parameter real b = 7.0 ; parameter real d = 9.0 ;",
        "with nothing predefined, only the `ifndef branches are taken"
    );
}

fn pdk_config() -> Config {
    Config::default().with_include_path(fixture("pdk/models"))
}

fn in_pdk(name: &str) -> String {
    fixture("pdk/models").join(name).display().to_string()
}

#[test]
fn a_pdk_shaped_include_tree_preprocesses() {
    let top = fixture("pdk/models/smoke_model.va");
    let stream = preprocess(&top, pdk_config());

    // Four modules, three of them reached through three levels of include.
    assert_eq!(keyword(&stream, "module"), 4);
    assert_eq!(keyword(&stream, "endmodule"), 4);
    assert_eq!(keyword(&stream, "discipline"), 1);

    // discipline.h is read three times and declared once: its guard keeps
    // the second and third reading empty.
    assert_eq!(keyword(&stream, "nature"), 4);
    assert_eq!(keyword(&stream, "endnature"), 4);
    let paths: Vec<String> = stream
        .sources()
        .files()
        .iter()
        .map(|source| source.path.clone())
        .collect();
    assert_eq!(
        paths,
        vec![
            top.display().to_string(),
            in_pdk("discipline.h"),
            in_pdk("constants.vams"),
            in_pdk("macros/limits.va"),
            in_pdk("discipline.h"),
            in_pdk("macros/selectors.va"),
            in_pdk("nested/level1.va"),
            in_pdk("nested/level2.va"),
            in_pdk("nested/level3.va"),
            in_pdk("macros/limits.va"),
            in_pdk("discipline.h"),
        ],
        "each include reads its file again, from the directory that names it, through `..`, or from the include path"
    );

    // The default configuration: this simulator is recognised, noise is off.
    assert_eq!(count(&stream, &TokenKind::String("capsaicin".into())), 1);
    assert_eq!(count(&stream, &TokenKind::Ident("quiet".into())), 1);
    assert_eq!(count(&stream, &TokenKind::Ident("noisy".into())), 0);
    assert_eq!(count(&stream, &TokenKind::Keyword("white_noise")), 0);

    // Every token resolves to a line and column of a file that was read.
    for token in stream.tokens() {
        let location = stream.location(token);
        assert!(paths.contains(&location.path), "{}: {token:?}", location);
        assert!(location.line >= 1 && location.column >= 1, "{location}");
        assert!(!stream.text(token).is_empty());
    }

    // A token from a macro body points into that body, under its invocation.
    let found: Vec<_> = stream
        .tokens()
        .iter()
        .filter(|token| token.kind == TokenKind::Real("1.0m".into()))
        .collect();
    assert_eq!(
        found.len(),
        2,
        "the argument that holds R_MIN is substituted twice"
    );
    assert_eq!(
        stream.location(found[0]),
        at("pdk/models/macros/limits.va", "1.0m", 0)
    );
    assert_eq!(
        came_from(&stream, found[0]),
        vec![(
            "R_MIN".to_string(),
            at("pdk/models/smoke_model.va", "`R_MIN", 0)
        )]
    );

    // A macro named in another macro's text: two invocations deep.
    let questions: Vec<_> = stream
        .tokens()
        .iter()
        .filter(|token| token.is_punct("?"))
        .collect();
    assert_eq!(
        questions.len(),
        2,
        "SOFT_MIN expands in level2.va and once more through CLAMP_LO"
    );
    assert_eq!(
        came_from(&stream, questions[1]),
        vec![
            (
                "SOFT_MIN".to_string(),
                at("pdk/models/macros/limits.va", "`SOFT_MIN(lo, x)", 0),
            ),
            (
                "CLAMP_LO".to_string(),
                at("pdk/models/smoke_model.va", "`CLAMP_LO(", 0),
            ),
        ],
        "the second SOFT_MIN is the one CLAMP_LO names"
    );
    assert_eq!(
        stream.location(questions[1]),
        at("pdk/models/macros/limits.va", "(b) ? (a)", 0).shifted_by(4)
    );
    assert_eq!(
        came_from(&stream, questions[0]),
        vec![(
            "SOFT_MIN".to_string(),
            at("pdk/models/nested/level2.va", "`SOFT_MIN(", 0),
        )]
    );
}

#[test]
fn a_predefined_selector_selects_a_branch_in_the_include_tree() {
    let top = fixture("pdk/models/smoke_model.va");
    let noisy = preprocess(&top, pdk_config().with_define(Define::flag("SMOKE_NOISE")));
    assert_eq!(count(&noisy, &TokenKind::Ident("noisy".into())), 1);
    assert_eq!(count(&noisy, &TokenKind::Keyword("white_noise")), 1);
    assert_eq!(count(&noisy, &TokenKind::Ident("quiet".into())), 0);
    assert_eq!(keyword(&noisy, "module"), 4);
}

#[test]
fn an_include_that_no_searched_directory_holds_is_a_diagnostic() {
    let top = fixture("pdk/models/smoke_model.va");
    let diagnostics = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(&top)
        .expect_err("level2.va includes macros/limits.va through the include path");
    assert_eq!(
        diagnostics.to_string(),
        format!(
            "{}:2:10: error[missing_include]: cannot find include file \"macros/limits.va\" (searched: {})",
            in_pdk("nested/level2.va"),
            in_pdk("nested"),
        ),
        "without the include path, only the directory of level2.va is searched"
    );
}
