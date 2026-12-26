//! Every diagnostic the preprocessor issues, with the text it prints: a file,
//! a line, a column and a message that says what to change. The inputs are
//! short and written here; the tree is in memory.

mod common;

use capsaicin_verilog_a::{Config, Define, DiagnosticKind};
use common::{errors, noted, run_with};

fn one(text: &str) -> String {
    let found = errors(&[], text);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

#[test]
fn a_recursive_macro_is_diagnosed_at_the_recursive_use() {
    assert_eq!(
        one("`define LOOP `LOOP\n`LOOP\n"),
        noted(&[
            "<string>:1:14: error[recursive_macro]: recursive expansion of macro `LOOP: it is already being expanded",
            "while expanding macro `LOOP invoked at <string>:2:1",
        ])
    );
    assert_eq!(
        one("`define F(x) F(x) + `F(x)\n`F(1)\n"),
        noted(&[
            "<string>:1:21: error[recursive_macro]: recursive expansion of macro `F: it is already being expanded",
            "while expanding macro `F invoked at <string>:2:1",
        ])
    );
    assert_eq!(
        errors(
            &[("m.va", "`define A `B\n`define B `A\n")],
            "`include \"m.va\"\n`A\n",
        ),
        vec![noted(&[
            "m.va:2:11: error[recursive_macro]: recursive expansion of macro `A: it is already being expanded",
            "while expanding macro `B invoked at m.va:1:11",
            "expanded from macro `A invoked at <string>:2:1",
        ])],
        "indirect recursion is found where the recursive use is written"
    );
}

#[test]
fn a_missing_include_names_the_file_and_the_searched_directories() {
    let config = Config::default().with_include_path("b");
    let diagnostics = run_with(
        config,
        &[],
        "`include \"nowhere.h\"\n`include \"/abs/nowhere.h\"\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:10: error[missing_include]: cannot find include file \"nowhere.h\" (searched: ., b)\n\
         <string>:2:10: error[missing_include]: cannot find include file \"/abs/nowhere.h\" (searched: /abs)"
    );
    let diagnostics = common::run(
        &[("models/macros/limits.va", "`include \"../nothere.h\"\n")],
        "`include \"models/macros/limits.va\"\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "models/macros/limits.va:1:10: error[missing_include]: cannot find include file \"../nothere.h\" (searched: models/macros)"
    );
}

#[test]
fn an_unterminated_ifdef_is_diagnosed_at_its_opening() {
    assert_eq!(
        one("`ifdef X\nmodule m;\n"),
        "<string>:1:1: error[unterminated_ifdef]: `ifdef has no matching `endif before the end of the file"
    );
    assert_eq!(
        one("`ifndef X\n"),
        "<string>:1:1: error[unterminated_ifdef]: `ifndef has no matching `endif before the end of the file"
    );
    assert_eq!(
        one("`ifndef A\n`ifdef B\n`endif\n"),
        "<string>:1:1: error[unterminated_ifdef]: `ifndef has no matching `endif before the end of the file",
        "the `endif closes the inner conditional, not the outer one"
    );
    assert_eq!(
        one("`ifdef A\n`ifndef B\n"),
        "<string>:1:1: error[unterminated_ifdef]: `ifdef has no matching `endif before the end of the file",
        "the `ifndef is text of the skipped branch, not an open conditional"
    );
    assert_eq!(
        errors(&[("a.va", "`ifdef A\n")], "  `include \"a.va\"\n"),
        vec![noted(&[
            "a.va:1:1: error[unterminated_ifdef]: `ifdef has no matching `endif before the end of the file",
            "included from <string>:1:12",
        ])],
        "the note names the include that read the file"
    );
}

#[test]
fn a_stray_else_elsif_or_endif_is_diagnosed() {
    assert_eq!(
        one("`else\n"),
        "<string>:1:1: error[stray_else]: `else without a matching `ifdef or `ifndef"
    );
    assert_eq!(
        one("`elsif X\n"),
        "<string>:1:1: error[stray_elsif]: `elsif without a matching `ifdef or `ifndef"
    );
    assert_eq!(
        one("`endif\n"),
        "<string>:1:1: error[stray_endif]: `endif without a matching `ifdef or `ifndef"
    );
    assert_eq!(
        one("`ifdef X\n`else\n`else\n`endif\n"),
        "<string>:3:1: error[stray_else]: a second `else for the `ifdef at <string>:1:1"
    );
    assert_eq!(
        one("`ifdef X\n`else\n`elsif X\n`endif\n"),
        "<string>:3:1: error[stray_elsif]: an `elsif after the `else of the `ifdef at <string>:1:1"
    );
    assert_eq!(
        errors(&[], "`ifdef OFF\n`endif\n`endif\n"),
        vec!["<string>:3:1: error[stray_endif]: `endif without a matching `ifdef or `ifndef"],
    );
}

#[test]
fn a_wrong_argument_count_is_diagnosed_at_the_invocation() {
    let definition = "`define PAIR(a, b) (a) + (b)\n";
    assert_eq!(
        one(&format!("{definition}`PAIR(1)\n")),
        "<string>:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given"
    );
    assert_eq!(
        one(&format!("{definition}`PAIR(1, 2, 3)\n")),
        "<string>:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 3 given"
    );
    assert_eq!(
        one(&format!("{definition}`PAIR + 1\n")),
        "<string>:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, but no argument list follows it"
    );
    assert_eq!(
        one(&format!("{definition}`PAIR(1, 2\n")),
        "<string>:2:1: error[unclosed_argument_list]: macro `PAIR has no closing parenthesis for its argument list"
    );
    assert_eq!(
        one(&format!("{definition}`define OUTER `PAIR(1)\n`OUTER\n")),
        noted(&[
            "<string>:2:15: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given",
            "while expanding macro `OUTER invoked at <string>:3:1",
        ])
    );
    assert_eq!(
        errors(
            &[("p.va", "`define PAIR(a, b) (a) + (b)\n")],
            "`include \"p.va\"\n`PAIR(1)\n",
        ),
        vec!["<string>:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given"],
    );
}

#[test]
fn a_call_without_parentheses_leaves_the_following_directive_available() {
    let diagnostics =
        common::run(&[], "`define F(x) x\n`F\n`include \"missing.va\"\n").unwrap_err();
    assert_eq!(
        diagnostics
            .iter()
            .map(|error| error.kind)
            .collect::<Vec<_>>(),
        [
            DiagnosticKind::WrongArgumentCount,
            DiagnosticKind::MissingInclude
        ],
    );
}

#[test]
fn mismatched_argument_delimiters_are_diagnosed_even_in_unused_arguments() {
    for closer in ["]", "}"] {
        assert_eq!(
            one(&format!("`define ID(x) x\nparameter n = `ID(1{closer};\n")),
            format!("<string>:2:20: error[mismatched_argument_delimiter]: macro `ID expected ')' in its argument list, found '{closer}'")
        );
    }
    assert_eq!(
        one("`define FIRST(a,b) a\n`FIRST(1, [2})\n"),
        "<string>:2:13: error[mismatched_argument_delimiter]: macro `FIRST expected ']' in its argument list, found '}'"
    );
}

#[test]
fn an_incomplete_call_in_an_argument_cannot_consume_following_tokens() {
    assert_eq!(
        one("`define ID(x) x\n`define F(x) x\n`ID(`F) (1)\n"),
        "<string>:3:5: error[wrong_argument_count]: macro `F takes 1 arguments, but no argument list follows it"
    );
}

#[test]
fn an_unsupported_directive_is_named() {
    assert_eq!(
        one("`line 8 \"buf.v\" 0\n"),
        "<string>:1:1: error[unsupported_directive]: `line is not supported: this preprocessor reports the physical file and line of every token"
    );
    assert_eq!(
        one("`begin_keywords \"1364-2005\"\n"),
        "<string>:1:1: error[unsupported_directive]: `begin_keywords is not supported: the reserved words are those of Annex B"
    );
    assert_eq!(
        one("`end_keywords\n"),
        "<string>:1:1: error[unsupported_directive]: `end_keywords is not supported: the reserved words are those of Annex B"
    );
    assert_eq!(
        one("`default_transition 1n\n"),
        "<string>:1:1: error[unsupported_directive]: `default_transition is not supported: transition filters are outside the subset"
    );
    assert_eq!(
        one("`undefineall\n"),
        "<string>:1:1: error[unsupported_directive]: `undefineall is not supported: it is not a compiler directive of the Verilog-AMS LRM, version 2.4.0"
    );
    assert_eq!(
        errors(&[], "`line 8 \"x.v\" 0 `NOPE\n`NOPE\n"),
        vec![
            "<string>:1:1: error[unsupported_directive]: `line is not supported: this preprocessor reports the physical file and line of every token",
            "<string>:2:1: error[undefined_macro]: macro `NOPE is not defined",
        ],
        "the rest of the directive's line is not read as source"
    );
}

#[test]
fn an_undefined_macro_is_named() {
    assert_eq!(
        one("`NOPE\n"),
        "<string>:1:1: error[undefined_macro]: macro `NOPE is not defined"
    );
    assert_eq!(
        one("`define GONE 1\n`undef GONE\n`GONE\n"),
        "<string>:3:1: error[undefined_macro]: macro `GONE is not defined"
    );
    assert_eq!(
        errors(
            &[("m.va", "`define M `MISSING\n")],
            "`include \"m.va\"\n`M\n"
        ),
        vec![noted(&[
            "m.va:1:11: error[undefined_macro]: macro `MISSING is not defined",
            "while expanding macro `M invoked at <string>:2:1",
        ])],
    );
}

#[test]
fn the_string_and_pasting_constructs_of_macro_text_are_rejected() {
    assert_eq!(
        one("`\"abc`\"\n"),
        "<string>:1:1: error[unsupported_macro_construct]: `\" (a string in macro text) is not supported"
    );
    assert_eq!(
        errors(&[], "`` x ``\n"),
        vec![
            "<string>:1:1: error[unsupported_macro_construct]: `` (token pasting in macro text) is not supported",
            "<string>:1:6: error[unsupported_macro_construct]: `` (token pasting in macro text) is not supported",
        ],
        "each pasting construct is reported once"
    );
    assert_eq!(
        one("`define S(x) `\"x`\"\n`S(1)\n"),
        noted(&[
            "<string>:1:14: error[unsupported_macro_construct]: `\" (a string in macro text) is not supported",
            "while expanding macro `S invoked at <string>:2:1",
        ])
    );
}

#[test]
fn a_define_in_macro_text_is_diagnosed() {
    assert_eq!(
        one("`define M `define N 1\n`M\n"),
        noted(&[
            "<string>:1:11: error[directive_in_macro_text]: a `define cannot appear in macro text: expanded from `M`",
            "while expanding macro `M invoked at <string>:2:1",
        ])
    );
}

#[test]
fn a_macro_name_beginning_with_vams_is_rejected() {
    assert_eq!(
        one("`define __VAMS_MINE 1\n"),
        "<string>:1:9: error[reserved_macro_name]: macro names beginning with __VAMS_ are reserved by the LRM (clause 10.4)"
    );
}

#[test]
fn a_malformed_directive_says_what_it_needed() {
    assert_eq!(
        one("`define\nmodule m;\n"),
        "<string>:1:1: error[malformed_directive]: `define needs a macro name"
    );
    assert_eq!(
        one("`define if 1\n"),
        "<string>:1:1: error[malformed_directive]: `define needs an identifier as its name, found the keyword 'if'"
    );
    assert_eq!(
        one("`define 5\n"),
        "<string>:1:1: error[malformed_directive]: `define needs an identifier as its name, found the number '5'"
    );
    assert_eq!(
        one("`ifdef\n"),
        "<string>:1:1: error[malformed_directive]: `ifdef needs a macro name"
    );
    assert_eq!(
        one("`ifdef )\n"),
        "<string>:1:1: error[malformed_directive]: `ifdef needs a macro name, found ')'"
    );
    assert_eq!(
        one("`ifndef 1\n"),
        "<string>:1:1: error[malformed_directive]: `ifndef needs a macro name, found the number '1'"
    );
    assert_eq!(
        one("`include\n"),
        "<string>:1:1: error[malformed_directive]: `include needs a file name in quotes"
    );
    assert_eq!(
        one("`include x.va\n"),
        "<string>:1:1: error[malformed_directive]: `include needs a file name in quotes, found the identifier 'x'"
    );
    assert_eq!(
        one("`include \"\"\n"),
        "<string>:1:10: error[malformed_directive]: `include needs a file name in quotes"
    );
    assert_eq!(
        one("`undef\n"),
        "<string>:1:1: error[malformed_directive]: `undef needs a macro name"
    );
}

#[test]
fn a_malformed_macro_definition_is_diagnosed_at_its_name() {
    assert_eq!(
        one("`define M(a b) a\n"),
        "<string>:1:9: error[malformed_macro_definition]: the parameters of macro `M must be separated by commas, found the identifier 'b'"
    );
    assert_eq!(
        one("`define M(a, a) a\n"),
        "<string>:1:9: error[malformed_macro_definition]: macro `M names the parameter 'a' twice"
    );
    assert_eq!(
        one("`define M(a,) a\n"),
        "<string>:1:9: error[malformed_macro_definition]: a parameter of macro `M must be an identifier, found ')'"
    );
    assert_eq!(
        one("`define M(a\n"),
        "<string>:1:9: error[malformed_macro_definition]: the parameter list of macro `M has no closing parenthesis"
    );
}

#[test]
fn a_cyclic_include_names_the_chain() {
    assert_eq!(
        errors(
            &[("a.va", "`include \"b.va\"\n"), ("b.va", "`include \"a.va\"\n")],
            "`include \"a.va\"\n",
        ),
        vec!["b.va:1:10: error[include_cycle]: `include \"a.va\" is cyclic: a.va includes b.va includes a.va"],
    );
}

#[test]
fn diagnostics_are_capped_so_a_run_ends() {
    let text = "`NOPE\n".repeat(500);
    let diagnostics = common::run(&[], &text).unwrap_err();
    assert_eq!(
        diagnostics.len(),
        100,
        "one diagnostic per undefined macro, up to the cap"
    );
    assert_eq!(
        diagnostics.first().unwrap().to_string(),
        "<string>:1:1: error[undefined_macro]: macro `NOPE is not defined"
    );
}

#[test]
fn lexical_and_end_of_file_diagnostics_share_the_cap() {
    for (text, kind) in [
        ("$\n".repeat(102), DiagnosticKind::UnexpectedChar),
        (
            "`ifndef MISSING\n".repeat(102),
            DiagnosticKind::UnterminatedIfdef,
        ),
    ] {
        let diagnostics = common::run(&[], &text).unwrap_err();
        assert_eq!(diagnostics.len(), 100);
        assert!(diagnostics.iter().all(|error| error.kind == kind));
        assert_eq!(diagnostics.iter().last().unwrap().line(), 100);
    }
}

#[test]
fn predefined_macro_diagnostics_share_the_cap() {
    let mut config = Config::default();
    for _ in 0..102 {
        config = config.with_define(Define::flag("if"));
    }
    let diagnostics = run_with(config, &[], "").unwrap_err();
    assert_eq!(diagnostics.len(), 100);
}

#[test]
fn an_unclosed_comment_in_skipped_text_is_a_structural_error() {
    let diagnostics = common::run(&[], "`ifdef OFF\n/*\n`endif\n").unwrap_err();
    assert_eq!(
        diagnostics
            .iter()
            .map(|error| error.kind)
            .collect::<Vec<_>>(),
        [
            DiagnosticKind::UnterminatedComment,
            DiagnosticKind::UnterminatedIfdef
        ],
    );
}
