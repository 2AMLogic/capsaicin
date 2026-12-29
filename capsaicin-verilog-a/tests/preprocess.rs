//! What the preprocessor accepts, over an in-memory tree: no test here
//! reads a file from disk.

mod common;

use std::io;
use std::path::Path;

use capsaicin_verilog_a::{
    directive_policy, Base, Config, Define, DiagnosticKind, Diagnostics, DirectivePolicy,
    FileProvider, FsProvider, Limits, Location, Preprocessor, TokenKind,
};
use common::{errors, noted, ok, run_with, spelling};

fn spelling_with(config: Config, files: &[(&str, &str)], text: &str) -> String {
    run_with(config, files, text)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
        .spelling()
}

#[test]
fn tokens_outside_directives_pass_through() {
    assert_eq!(
        spelling(
            &[],
            "module m (a); // a comment\n  /* another, on\n     two lines */\n  parameter real x = 1.5;\nendmodule\n",
        ),
        "module m ( a ) ; parameter real x = 1.5 ; endmodule"
    );
}

#[test]
fn a_define_is_seen_by_the_files_that_follow_it() {
    assert_eq!(
        spelling(
            &[("a.va", "`define FROM_A 1\n")],
            "`define TOP 2\n`include \"a.va\"\n`TOP `FROM_A\n",
        ),
        "2 1"
    );
}

#[test]
fn a_space_before_the_parenthesis_makes_a_macro_object_like() {
    assert_eq!(
        spelling(
            &[],
            "`define F (x) (x) + 1\nmodule m; parameter n = `F(3);\nendmodule\n",
        ),
        "module m ; parameter n = ( x ) ( x ) + 1 ( 3 ) ; endmodule"
    );
}

#[test]
fn a_call_in_an_argument_is_expanded_before_it_is_substituted() {
    assert_eq!(
        spelling(
            &[],
            "`define ID(x) x\n`define TWICE(x) ((x) + (x))\n`TWICE(`ID(1.0))\n",
        ),
        "( ( 1.0 ) + ( 1.0 ) )"
    );
}

#[test]
fn based_digits_are_resolved_after_macro_expansion() {
    let stream = ok(
        &[("bits.va", "`define BITS 837FF\n")],
        "`include \"bits.va\"\n`define MASK(x) 4'b x\n`MASK(1010) 24'sh `BITS 4'b 1010\n",
    );
    let literals: Vec<_> = stream
        .tokens()
        .iter()
        .filter(|token| matches!(token.kind, TokenKind::Based { .. }))
        .collect();
    assert_eq!(literals.len(), 3);
    for (token, base, signed, digits, location, invocation) in [
        (
            literals[0],
            Base::Binary,
            false,
            "1010",
            "<string>:3:7",
            Some("MASK"),
        ),
        (
            literals[1],
            Base::Hex,
            true,
            "837FF",
            "bits.va:1:14",
            Some("BITS"),
        ),
        (
            literals[2],
            Base::Binary,
            false,
            "1010",
            "<string>:3:26",
            None,
        ),
    ] {
        assert_eq!(
            token.kind,
            TokenKind::Based {
                base,
                signed,
                digits: digits.into()
            }
        );
        assert_eq!(stream.location(token).to_string(), location);
        assert_eq!(
            token
                .invocation_chain()
                .next()
                .map(|call| call.name.as_str()),
            invocation
        );
    }
    assert_eq!(stream.text(literals[0]), "1010");
    assert_eq!(stream.text(literals[1]), "837FF");
    assert_eq!(stream.text(literals[2]), "'b 1010");
}

#[test]
fn a_macro_supplied_hex_literal_ends_before_the_operator() {
    for (op, rhs) in [
        ("+", "3"),
        ("-", "3"),
        ("+", "3.5"),
        ("-", "3e+2"),
        ("+", "3k"),
    ] {
        let field = format!("1e{op}{rhs}");
        let inline = ok(&[], &format!("8'h {field};"));
        assert_eq!(inline.spelling(), format!("8 'h 1e {op} {rhs} ;"));
        for text in [
            format!("`define HEX 8'h\n`HEX {field};"),
            format!("`define HEX(d) 8'h d\n`HEX({field});"),
            format!("`define DIGITS {field}\n8'h `DIGITS;"),
        ] {
            let expanded = ok(&[], &text);
            assert!(
                expanded
                    .tokens()
                    .iter()
                    .map(|t| &t.kind)
                    .eq(inline.tokens().iter().map(|t| &t.kind)),
                "{text}"
            );
            let operator = &expanded.tokens()[2];
            assert_eq!(expanded.text(operator), op);
            let location = expanded.location(operator);
            assert_eq!(
                (location.line, location.column),
                common::line_column(&text, op, 0)
            );
        }
    }
    assert_eq!(
        spelling(&[], "`define HEX 8'h\n`HEX 1.member;"),
        "8 1 . member ;"
    );
    let diagnostics = common::run(&[], "1e+3.5").unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics.first().unwrap().location.column, 5);
}

#[test]
fn direct_based_digits_do_not_swallow_an_operator() {
    for separator in ["", " ", "\n"] {
        let stream = ok(&[], &format!("4'sh{separator}1e+3 4'b x 4'b01?"));
        assert_eq!(
            stream.spelling(),
            format!("4 'sh{separator}1e + 3 4 'b x 4 'b01?")
        );
    }
    assert_eq!(spelling(&[], "`define BASE 'h\n1.5 `BASE 3F\n"), "1.5 3F");
}

#[test]
fn invalid_substituted_digits_are_diagnosed_at_the_argument() {
    let diagnostics = common::run(&[], "`define MASK(d) 4'b d\n`MASK(1020)\n").unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let error = diagnostics.first().unwrap();
    assert_eq!(error.kind, DiagnosticKind::MalformedNumber);
    assert_eq!(error.location.to_string(), "<string>:2:9");
}

#[test]
fn an_expanded_comma_does_not_split_an_argument() {
    let text =
        "`define PINS p,n\n`define SIGNALS `PINS\n`define VOLT(pins) V(pins)\n`VOLT(`SIGNALS)\n";
    let stream = ok(&[], text);
    assert_eq!(stream.spelling(), "V ( p , n )");
    for (index, token) in stream.tokens()[2..5].iter().enumerate() {
        assert_eq!(
            stream.location(token).to_string(),
            format!("<string>:1:{}", 14 + index)
        );
        let chain: Vec<_> = token
            .invocation_chain()
            .map(|invocation| {
                (
                    invocation.name.as_str(),
                    stream.sources().location(invocation.site).to_string(),
                )
            })
            .collect();
        assert_eq!(
            chain,
            [
                ("PINS", "<string>:2:17".to_string()),
                ("SIGNALS", "<string>:4:7".to_string())
            ]
        );
    }
    assert_eq!(
        spelling(&[], "`define PINS p,n\n`define VOLT(pins) V(pins)\n`define ALIAS `VOLT\n`ALIAS(`PINS) tail\n"),
        "V ( p , n ) tail"
    );
    assert_eq!(
        spelling(&[], "`define EMPTY\n`define ID(x) [x]\n`ID(`EMPTY) tail\n"),
        "[ ] tail"
    );
    assert_eq!(
        spelling(
            &[],
            "`define CLOSER ]\n`define ID(x) x\n`ID(`CLOSER) tail\n"
        ),
        "] tail"
    );
}

#[test]
fn commas_in_an_attribute_stay_in_the_same_macro_argument() {
    let attr = r#"(* units = "V", desc = "bias" *)"#;
    let inline = spelling(&[], &format!("{attr} parameter real v = 1.0;"));
    for call in [
        format!("`define ATTR(a) a\n`ATTR({attr}) parameter real v = 1.0;"),
        format!("`define DECL(a, v) a parameter real v\n`DECL({attr}, v) = 1.0;"),
    ] {
        assert_eq!(spelling(&[], &call), inline);
    }
}

#[test]
fn arguments_may_be_empty_span_lines_and_nest_brackets() {
    assert_eq!(
        spelling(&[], "`define SECOND(a, b) b\n`SECOND(, 4.0)\n"),
        "4.0"
    );
    assert_eq!(
        spelling(&[], "`define PAIR(a, b) a - b\n`PAIR(1,\n  2)\n"),
        "1 - 2"
    );
    assert_eq!(
        spelling(&[], "`define FIRST(a, b) a\n`FIRST({x, y}, [1, 2])\n"),
        "{ x , y }"
    );
    assert_eq!(spelling(&[], "`define Z() 7\n`Z()\n"), "7");
}

#[test]
fn a_formal_argument_may_be_a_reserved_word() {
    assert_eq!(
        spelling(
            &[],
            "`define CLIP(min, x) ((x) < (min) ? (min) : (x))\n`CLIP(1.0, v)\n",
        ),
        "( ( v ) < ( 1.0 ) ? ( 1.0 ) : ( v ) )",
        "compact models name their formal arguments min and max"
    );
    assert_eq!(
        spelling(&[], "`define M(max, a) max(a)\n`M($mfactor, 2.0)\n"),
        "$mfactor ( 2.0 )"
    );
}

#[test]
fn a_zero_argument_macro_needs_its_parentheses() {
    assert_eq!(
        errors(&[], "`define Z() 7\n`Z\n"),
        vec!["<string>:2:1: error[wrong_argument_count]: macro `Z takes 0 arguments, but no argument list follows it"]
    );
}

#[test]
fn redefining_a_macro_replaces_its_text() {
    assert_eq!(
        spelling(&[], "`define M 1\na = `M;\n`define M 2\nb = `M;\n",),
        "a = 1 ; b = 2 ;"
    );
}

#[test]
fn predefined_macros_are_defined_and_survive_undef() {
    assert_eq!(
        spelling(
            &[],
            "`ifdef __VAMS_ENABLE__ a `endif `ifdef __CAPSAICIN__ b `endif\n`undef __CAPSAICIN__ `undef __VAMS_ENABLE__\n`ifdef __CAPSAICIN__ c `endif `ifdef __VAMS_ENABLE__ d `endif\n",
        ),
        "a b c d"
    );
}

#[test]
fn redefining_predefined_macros_preserves_their_protection() {
    let config = Config::default().with_define(Define::with_value("SIM", "1"));
    assert_eq!(
        spelling_with(
            config,
            &[],
            "`define SIM 2\n`undef SIM\n`ifdef SIM `SIM `else missing `endif\n`define __CAPSAICIN__(x) x\n`undef __CAPSAICIN__\n`ifdef __CAPSAICIN__ `__CAPSAICIN__(3) `else missing `endif\n",
        ),
        "2 3"
    );
}

#[test]
fn vams_enable_is_defined_even_when_nothing_is_configured() {
    let bare = Config {
        include_paths: Vec::new(),
        defines: Vec::new(),
        limits: Limits::default(),
    };
    assert_eq!(
        spelling_with(
            bare,
            &[],
            "`ifdef __VAMS_ENABLE__ a `endif `ifdef __CAPSAICIN__ b `endif"
        ),
        "a"
    );
}

#[test]
fn a_configured_define_has_its_own_source_location() {
    let config = Config::default().with_define(Define::with_value("SIM", "\"other\" 3"));
    let stream = run_with(config, &[], "`SIM\n").unwrap();
    assert_eq!(stream.spelling(), "\"other\" 3");
    let locations: Vec<String> = stream
        .tokens()
        .iter()
        .map(|token| stream.location(token).to_string())
        .collect();
    assert_eq!(locations, ["<define SIM>:1:1", "<define SIM>:1:9"]);
}

#[test]
fn a_configured_define_that_is_not_well_formed_is_reported() {
    let config = Config::default().with_define(Define::with_value("BAD", "\"open"));
    let diagnostics = run_with(config, &[], "").unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<define BAD>:1:1: error[unterminated_string]: string without a closing quote on the same line"
    );
    let config = Config::default().with_define(Define::flag("if"));
    let diagnostics = run_with(config, &[], "").unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<define if>:1:1: error[malformed_macro_definition]: a predefined macro must be named by an identifier, found the keyword 'if'"
    );
    // The one reserved name a caller may select, besides `__VAMS_ENABLE__`.
    let compact = Config::default().with_define(Define::flag("__VAMS_COMPACT_MODELING__"));
    let source = "`ifdef __VAMS_COMPACT_MODELING__ yes `endif";
    assert_eq!(spelling_with(compact, &[], source), "yes");
    let config = Config::default().with_define(Define::flag("__VAMS_X"));
    let diagnostics = run_with(config, &[], "").unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<define __VAMS_X>:1:1: error[reserved_macro_name]: macro names beginning with __VAMS_ are reserved by the LRM (clause 10.4)"
    );
}

#[test]
fn conditional_compilation_reads_its_branches_token_by_token() {
    assert_eq!(spelling(&[], "`ifdef MISSING a `else b `endif c"), "b c");
    assert_eq!(spelling(&[], "`ifndef MISSING a `else b `endif"), "a");
    let on = Config::default().with_define(Define::flag("MISSING"));
    assert_eq!(
        spelling_with(on.clone(), &[], "`ifdef MISSING a `else b `endif c"),
        "a c"
    );
    assert_eq!(
        spelling_with(on.clone(), &[], "`ifndef MISSING a `else b `endif c"),
        "b c"
    );
}

#[test]
fn lexical_errors_are_reported_only_in_the_selected_branch() {
    let text =
        "`ifdef ENABLE_VENDOR\nparameter real hidden = .5;\n`else\nmodule top; endmodule\n`endif\n";
    assert_eq!(spelling(&[], text), "module top ; endmodule");

    let config = Config::default().with_define(Define::flag("ENABLE_VENDOR"));
    let diagnostics = run_with(config, &[], text).unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let error = diagnostics.first().unwrap();
    assert_eq!(error.kind, DiagnosticKind::MalformedNumber);
    assert_eq!(error.location.to_string(), "<string>:2:25");
}

#[test]
fn lexical_errors_in_a_macro_argument_follow_its_conditional() {
    let text =
        "`define ID(x) x\nparameter real gain = `ID(\n`ifdef VENDOR\n.5\n`else\n1.0\n`endif\n);";
    assert_eq!(spelling(&[], text), "parameter real gain = 1.0 ;");
    let config = Config::default().with_define(Define::flag("VENDOR"));
    let diagnostics = run_with(config, &[], text).unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let error = diagnostics.first().unwrap();
    assert_eq!(error.kind, DiagnosticKind::MalformedNumber);
    assert_eq!(error.location.to_string(), "<string>:4:1");
}

#[test]
fn skipped_text_may_use_undefined_macros_and_missing_includes() {
    assert_eq!(
        spelling(
            &[],
            "`ifdef OFF\n`NOPE\n`include \"nowhere.va\"\n`define WEIRD `endif\nmodule skipped;\n`endif\nmodule kept;\n",
        ),
        "module kept ;"
    );
}

#[test]
fn an_ifdef_opened_in_macro_text_is_closed_in_the_file() {
    assert_eq!(
        spelling(
            &[],
            "`define WHEN_X `ifdef X\n`WHEN_X\n`define PICK 1\n`else\n`define PICK 2\n`endif\n`PICK\n",
        ),
        "2"
    );
    let on = Config::default().with_define(Define::flag("X"));
    assert_eq!(
        spelling_with(
            on,
            &[],
            "`define WHEN_X `ifdef X\n`WHEN_X\n`define PICK 1\n`else\n`define PICK 2\n`endif\n`PICK\n",
        ),
        "1"
    );
}

#[test]
fn an_ifdef_inside_macro_text_may_be_closed_within_the_text() {
    assert_eq!(
        spelling(&[], "`define BOTH `ifdef X 1 `else 2 `endif\n`BOTH `BOTH\n",),
        "2 2"
    );
}

#[test]
fn an_undef_inside_macro_text_takes_effect() {
    assert_eq!(
        spelling(
            &[],
            "`define DROP `undef GONE\n`define GONE 1\n`DROP\n`ifdef GONE kept `else gone `endif\n"
        ),
        "gone"
    );
}

#[test]
fn an_include_is_looked_up_in_its_file_s_directory_then_in_the_include_paths() {
    let files = [
        ("top/discipline.h", "`define FOUND 1\n"),
        ("lib/discipline.h", "`define FOUND 2\n"),
        ("discipline.h", "`define FOUND 3\n"),
    ];
    let config = Config::default()
        .with_include_path("top")
        .with_include_path("lib");
    assert_eq!(
        spelling_with(
            config.clone(),
            &files,
            "`include \"discipline.h\"\n`FOUND\n"
        ),
        "3",
        "the directory of the top-level text comes first"
    );
    let with_inner = [
        &files[..],
        &[("top/inner.va", "`include \"discipline.h\"\n`FOUND\n")],
    ]
    .concat();
    assert_eq!(
        spelling_with(
            config.clone(),
            &with_inner,
            "`include \"top/inner.va\"\n`FOUND\n"
        ),
        "1 1",
        "the directory of the file that names the include comes first: inner.va's own `FOUND, then the top-level one"
    );
    let reversed = Config::default()
        .with_include_path("lib")
        .with_include_path("top");
    let stream = run_with(reversed, &files[..2], "`include \"discipline.h\"\n`FOUND\n").unwrap();
    assert_eq!(
        stream.spelling(),
        "2",
        "the include paths are searched in order"
    );
    let found = &stream.tokens()[0];
    assert_eq!(
        stream.location(found),
        Location {
            path: "lib/discipline.h".to_string(),
            line: 1,
            column: 15,
        }
    );
}

#[test]
fn an_include_in_macro_text_uses_the_directory_of_its_definition() {
    let files = [
        ("lib/model.h", "`define LOAD `include \"devices.h\"\n"),
        ("lib/devices.h", "local_device\n"),
        ("devices.h", "top_device\n"),
        ("fallback/devices.h", "fallback_device\n"),
    ];
    let config = Config::default().with_include_path("fallback");
    let text = "`include \"lib/model.h\"\n`LOAD\n";
    let stream = common::with_files(config.clone(), &files)
        .preprocess_str("top.va", text)
        .unwrap();
    assert_eq!(stream.spelling(), "local_device");
    assert_eq!(
        stream.location(&stream.tokens()[0]).to_string(),
        "lib/devices.h:1:1"
    );
    let without_local = [files[0], files[2], files[3]];
    assert_eq!(
        spelling_with(config, &without_local, text),
        "fallback_device"
    );
}

#[test]
fn includes_nest_three_deep_and_each_reading_is_its_own_file() {
    let files = [
        ("l1.va", "`include \"l2.va\"\nmodule level1;\n"),
        ("l2.va", "`include \"l3.va\"\nmodule level2;\n"),
        ("l3.va", "module level3;\n"),
    ];
    let stream = ok(&files, "`include \"l1.va\"\n");
    assert_eq!(
        stream.spelling(),
        "module level3 ; module level2 ; module level1 ;"
    );
    let paths: Vec<&str> = stream
        .sources()
        .files()
        .iter()
        .map(|source| source.path.as_str())
        .collect();
    assert_eq!(paths, ["<string>", "l1.va", "l2.va", "l3.va"]);
    let locations: Vec<String> = stream
        .tokens()
        .iter()
        .filter(|token| token.kind == TokenKind::Keyword("module"))
        .map(|token| stream.location(token).to_string())
        .collect();
    assert_eq!(locations, ["l3.va:1:1", "l2.va:2:1", "l1.va:2:1"]);
}

#[test]
fn an_ifdef_must_be_closed_in_the_file_that_opens_it() {
    assert_eq!(
        errors(&[("a.va", "`ifdef X\n")], "`include \"a.va\"\n`endif\n"),
        vec![
            noted(&[
                "a.va:1:1: error[unterminated_ifdef]: `ifdef has no matching `endif before the end of the file",
                "included from <string>:1:10",
            ]),
            "<string>:2:1: error[stray_endif]: `endif without a matching `ifdef or `ifndef".to_string(),
        ]
    );
}

#[test]
fn a_file_may_be_included_twice() {
    let files = [("a.va", "parameter real a = 1.0;\n")];
    assert_eq!(
        spelling(&files, "`include \"a.va\"\n`include \"a.va\"\n"),
        "parameter real a = 1.0 ; parameter real a = 1.0 ;"
    );
}

#[test]
fn ignored_directives_leave_no_token() {
    assert_eq!(
        spelling(
            &[],
            "`timescale 1ns / 10ps\n`default_nettype none\n`celldefine\n`resetall\n`unconnected_drive pull1\nmodule m;\n`endcelldefine\n`default_discipline ddiscrete\n`nounconnected_drive\n`pragma what_ever\nendmodule\n",
        ),
        "module m ; endmodule"
    );
}

#[test]
fn an_ignored_directive_keeps_or_drops_the_rest_of_its_line_by_its_operands() {
    // No operands: only the directive goes.
    assert_eq!(
        spelling(&[], "`celldefine module a; endmodule\n"),
        "module a ; endmodule"
    );
    for name in ["endcelldefine", "resetall", "nounconnected_drive"] {
        assert_eq!(
            spelling(&[], &format!("`{name} keep_me\n")),
            "keep_me",
            "{name}"
        );
    }
    // Operands: the rest of the line goes with it, the next line stays.
    for name in [
        "timescale",
        "default_nettype",
        "default_discipline",
        "unconnected_drive",
        "pragma",
    ] {
        assert_eq!(
            spelling(&[], &format!("`{name} drop_me\nkeep_me\n")),
            "keep_me",
            "{name}"
        );
    }
}

#[test]
fn the_directive_policies_are_the_documented_ones() {
    let ignored = [
        "celldefine",
        "default_discipline",
        "default_nettype",
        "endcelldefine",
        "nounconnected_drive",
        "pragma",
        "resetall",
        "timescale",
        "unconnected_drive",
    ];
    let rejected = [
        "begin_keywords",
        "default_transition",
        "end_keywords",
        "line",
    ];
    for name in ignored {
        assert_eq!(
            directive_policy(name),
            Some(DirectivePolicy::Ignored),
            "{name}"
        );
    }
    for name in rejected {
        assert_eq!(
            directive_policy(name),
            Some(DirectivePolicy::Rejected),
            "{name}"
        );
    }
    for name in [
        "define", "undef", "ifdef", "ifndef", "else", "elsif", "endif", "include",
    ] {
        assert_eq!(directive_policy(name), None, "{name} is implemented");
    }
    assert_eq!(
        directive_policy("undefineall"),
        Some(DirectivePolicy::Rejected)
    );
}

#[test]
fn the_stream_can_be_read_back() {
    let text = "`define M(a) a + 1.0\nmodule m; integer n = `M(2);\nendmodule\n";
    let stream = ok(&[], text);
    assert_eq!(
        stream.spelling(),
        "module m ; integer n = 2 + 1.0 ; endmodule"
    );
    let tokens = stream.tokens();
    let two = tokens
        .iter()
        .find(|token| token.kind == TokenKind::Integer("2".into()))
        .unwrap();
    assert_eq!(stream.text(two), "2");
    let (call_line, call_column) = common::line_column(text, "`M(", 0);
    assert_eq!(
        stream.location(two).to_string(),
        format!(
            "<string>:{call_line}:{}",
            call_column + "`M(".chars().count()
        ),
        "the argument stays where the call wrote it"
    );
    assert!(two.invocation_chain().count() == 0);

    // A token of the macro text points into the definition and names the call.
    let plus = tokens.iter().find(|token| token.is_punct("+")).unwrap();
    let (definition_line, definition_column) = common::line_column(text, "a + 1.0", 0);
    assert_eq!(
        stream.location(plus).to_string(),
        format!("<string>:{definition_line}:{}", definition_column + 2)
    );
    let chain: Vec<String> = plus
        .invocation_chain()
        .map(|invocation| {
            format!(
                "`{} at {}",
                invocation.name,
                stream.sources().location(invocation.site)
            )
        })
        .collect();
    assert_eq!(chain, [format!("`M at <string>:{call_line}:{call_column}")]);
}

#[test]
fn an_invocation_chain_runs_from_the_innermost_invocation() {
    let stream = ok(&[], "`define INNER 7.0\n`define OUTER `INNER\n`OUTER\n");
    let token = &stream.tokens()[0];
    let chain: Vec<(String, String)> = token
        .invocation_chain()
        .map(|invocation| {
            (
                invocation.name.clone(),
                stream.sources().location(invocation.site).to_string(),
            )
        })
        .collect();
    assert_eq!(
        chain,
        [
            ("INNER".to_string(), "<string>:2:15".to_string()),
            ("OUTER".to_string(), "<string>:3:1".to_string())
        ]
    );
    assert_eq!(stream.location(token).to_string(), "<string>:1:15");
    assert!(token.invocation.as_ref().unwrap().site.file == token.span.file);
}

#[test]
fn a_stream_without_tokens_has_an_empty_spelling() {
    assert_eq!(
        spelling(&[], "`define NOTHING_YET 1\n// only a comment\n"),
        ""
    );
}

#[test]
fn a_token_outside_any_macro_has_no_invocation() {
    let stream = ok(&[], "module m;\n");
    assert!(stream.tokens()[0].invocation.is_none());
    assert_eq!(stream.tokens()[0].invocation_chain().count(), 0);
}

#[test]
fn a_limit_is_a_diagnostic_not_a_panic() {
    let limits = Limits {
        max_include_depth: 1,
        ..Limits::default()
    };
    let files = [("l1.va", "`include \"l2.va\"\n"), ("l2.va", "module l2;\n")];
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &files,
        "`include \"l1.va\"\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "l1.va:1:10: error[include_too_deep]: the `include chain is nested deeper than the limit of 1"
    );

    let limits = Limits {
        max_expansions: 3,
        ..Limits::default()
    };
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &[],
        "`define ONE 1\n`ONE `ONE `ONE `ONE\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:2:16: error[expansion_too_large]: more than 3 macro expansions"
    );

    let limits = Limits {
        max_expanded_tokens: 2,
        ..Limits::default()
    };
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &[],
        "`define THREE 1 2 3\n`THREE\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:2:1: error[expansion_too_large]: macro expansion put more than 2 tokens in the stream"
    );

    let limits = Limits {
        max_expansion_depth: 2,
        ..Limits::default()
    };
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &[],
        "`define F(x) [x]\n`F(`F(`F(1)))\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:2:7: error[expansion_too_deep]: macro calls are nested deeper than the limit of 2 in the argument lists of macro `F"
    );

    let limits = Limits {
        max_file_bytes: 20,
        ..Limits::default()
    };
    let files = [("big.va", "012345678901234567890123456789")];
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &files,
        "`include \"big.va\"\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:10: error[file_too_large]: big.va is larger than the limit of 20 bytes"
    );

    let limits = Limits {
        max_total_bytes: 50,
        ..Limits::default()
    };
    let files = [("a.va", "0123456789"), ("b.va", "0123456789")];
    let diagnostics = run_with(
        Config {
            limits,
            ..Config::default()
        },
        &files,
        "`include \"a.va\"\n`include \"b.va\"\n",
    )
    .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "<string>:2:10: error[file_too_large]: the files read total more than the limit of 50 bytes"
    );
}

#[test]
fn several_problems_are_reported_in_source_order() {
    assert_eq!(
        errors(&[], "`undef\n`NOPE\n`endif\n"),
        vec![
            "<string>:1:1: error[malformed_directive]: `undef needs a macro name",
            "<string>:2:1: error[undefined_macro]: macro `NOPE is not defined",
            "<string>:3:1: error[stray_endif]: `endif without a matching `ifdef or `ifndef",
        ]
    );
}

#[test]
fn a_lexical_error_keeps_the_next_line_out_of_a_macro_definition() {
    assert_eq!(
        errors(&[], "`define A 1\n.5 `endif\n"),
        vec![
            "<string>:2:1: error[malformed_number]: a real number needs a digit on the left of the decimal point",
            "<string>:2:4: error[stray_endif]: `endif without a matching `ifdef or `ifndef",
        ]
    );
}

#[test]
fn a_lexical_error_names_its_file_line_and_column() {
    assert_eq!(
        errors(&[("s.va", "module \"open\n")], "`include \"s.va\"\n"),
        vec![
            "s.va:1:8: error[unterminated_string]: string without a closing quote on the same line"
        ]
    );
}

/// Serves one file that is not UTF-8.
struct NotUtf8;

impl FileProvider for NotUtf8 {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        Ok(match path.to_str() {
            Some("bad.va") => vec![b'a', 0xff, b'b'],
            _ => Vec::new(),
        })
    }
}

#[test]
fn a_file_that_is_not_utf8_or_cannot_be_read_is_a_diagnostic() {
    let diagnostics = Preprocessor::new(Config::default(), Box::new(NotUtf8))
        .preprocess_file("bad.va")
        .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "bad.va:1:1: error[invalid_utf8]: bad.va is not valid UTF-8"
    );

    let diagnostics = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file("no/such/file.va")
        .unwrap_err();
    assert_eq!(
        diagnostics.to_string(),
        "no/such/file.va:1:1: error[io]: cannot read no/such/file.va: No such file or directory (os error 2)"
    );
}

#[test]
fn every_diagnostic_names_a_file_a_line_and_a_column() {
    let inputs = [
        ("`define\n`ifdef\n`include x\n`undef\n", vec![]),
        ("`define M(a b) x\n`define M(a, a) x\n`define M(a\n", vec![]),
        ("`\"x``\n", vec![]),
        (
            "\"open\n/* open\n` 1\n$ \n\\ \n.5 9.\n'b012\n`define __VAMS_A 1\n",
            vec![],
        ),
    ];
    for (text, files) in inputs {
        let diagnostics: Diagnostics = common::run(&files, text).unwrap_err();
        assert!(!diagnostics.is_empty(), "{text:?}");
        for diagnostic in &diagnostics {
            assert!(!diagnostic.location.path.is_empty(), "{diagnostic}");
            assert!(
                diagnostic.line() >= 1 && diagnostic.column() >= 1,
                "{diagnostic}"
            );
            assert_eq!(
                diagnostic.to_string(),
                format!(
                    "{}:{}:{}: error[{}]: {}",
                    diagnostic.path(),
                    diagnostic.line(),
                    diagnostic.column(),
                    diagnostic.kind,
                    diagnostic.message.split('\n').next().unwrap_or("")
                ),
                "a diagnostic without notes is one line that names its position"
            );
        }
    }
}

#[test]
fn a_second_run_of_a_preprocessor_starts_from_the_predefined_macros() {
    let files = [("a.va", "`define A 1\n")];
    let mut preprocessor = common::with_files(Config::default(), &files);
    let first = preprocessor
        .preprocess_str("<string>", "`include \"a.va\"\n`A\n")
        .unwrap();
    assert_eq!(first.spelling(), "1");
    let second = preprocessor
        .preprocess_str("<string>", "`ifdef A stale `else fresh `endif\n")
        .unwrap();
    assert_eq!(second.spelling(), "fresh");
    assert_eq!(preprocessor.config(), &Config::default());
}

#[test]
fn a_token_stream_reports_what_it_read() {
    let stream = ok(&[("a.va", "module m (a);\n")], "`include \"a.va\"\n");
    assert_eq!(stream.sources().files().len(), 2);
    assert_eq!(stream.spelling(), "module m ( a ) ;");
    assert_eq!(stream.tokens().len(), 6);
    assert!(stream.tokens()[2].is_punct("("));
    assert!(!stream.tokens()[2].is_punct(")"));
    assert_eq!(stream.text(&stream.tokens()[2]), "(");
    assert_eq!(
        stream.location(&stream.tokens()[2]).to_string(),
        "a.va:1:10"
    );
    assert_eq!(stream.tokens()[5].kind, TokenKind::Punct(";"));
}

#[test]
fn a_formal_does_not_replace_the_scale_factor_of_a_number() {
    let inline = ok(&[], "+2 * (8'h 1e+3k)");
    let text = "`define HEX 8'h\n`define GAIN(k) k * (`HEX 1e+3k)\n`GAIN(+2)";
    let expanded = ok(&[], text);
    assert!(expanded
        .tokens()
        .iter()
        .map(|t| &t.kind)
        .eq(inline.tokens().iter().map(|t| &t.kind)));
    let scaled = &expanded.tokens()[expanded.tokens().len() - 2];
    assert_eq!(expanded.text(scaled), "3k");
    let location = expanded.location(scaled);
    assert_eq!(
        (location.line, location.column),
        common::line_column(text, "3k", 0)
    );
}

#[test]
fn a_formal_touching_a_base_is_part_of_the_literal() {
    // The expansions are those of iverilog -E (Icarus 13.0).
    for (body, formal, argument, literal) in [
        ("8'hd", "d", "3", "8'hd"),
        ("8'shd", "d", "3", "8'shd"),
        ("8'hFF", "FF", "3", "8'hFF"),
        ("8'h1_d", "d", "3", "8'h1_d"),
        ("8'hx", "x", "3", "8'hx"),
    ] {
        let inline = ok(&[], &format!("{literal};"));
        let text = format!("`define M({formal}) {body}\n`M({argument});");
        let expanded = ok(&[], &text);
        assert!(
            expanded
                .tokens()
                .iter()
                .map(|t| &t.kind)
                .eq(inline.tokens().iter().map(|t| &t.kind)),
            "{text}"
        );
        let based = &expanded.tokens()[1];
        assert_eq!(expanded.text(based), inline.text(&inline.tokens()[1]));
        assert_eq!(
            based
                .invocation_chain()
                .next()
                .map(|call| call.name.as_str()),
            Some("M")
        );
    }
    // A later use of the formal stands on its own and is replaced, and so does
    // one separated from the base by white space, which keeps the position of
    // its argument.
    assert_eq!(
        spelling(&[], "`define M(d) 8'hd + d\n`M(3);\n"),
        "8 'hd + 3 ;"
    );
    let separated = ok(&[], "`define M(d) 8'h d\n`M(3);\n");
    assert_eq!(separated.spelling(), "8 3 ;");
    assert_eq!(
        separated.location(&separated.tokens()[1]).to_string(),
        "<string>:2:4"
    );
}

#[test]
fn a_call_of_a_formal_argument_is_diagnosed_and_not_looked_up() {
    let text = "`define f(x) 0\n`define SQR(x) ((x)*(x))\n`define APPLY(f,x) `f(x)\n`APPLY(SQR,3)";
    let diagnostics = common::run(&[], text).unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let error = diagnostics.first().unwrap();
    assert_eq!(error.kind, DiagnosticKind::UnsupportedMacroConstruct);
    assert_eq!(error.location.to_string(), "<string>:3:20");
}

#[test]
fn lexical_errors_in_a_macro_body_follow_its_conditional() {
    let text = "`define ID(x) x\n`define SELECT(flag) `ifdef flag .5 `else 1.0 `endif\nparameter real gain = `ID(`SELECT(VENDOR));";
    assert_eq!(spelling(&[], text), "parameter real gain = 1.0 ;");
    let config = Config::default().with_define(Define::flag("VENDOR"));
    let diagnostics = run_with(config, &[], text).unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let error = diagnostics.first().unwrap();
    assert_eq!(error.kind, DiagnosticKind::MalformedNumber);
    assert_eq!(error.location.to_string(), "<string>:2:34");
}
