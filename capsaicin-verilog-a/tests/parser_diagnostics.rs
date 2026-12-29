//! Every diagnostic the parser issues, with the text it prints: a file, a
//! line, a column and a message that says what to change, and, for text a
//! macro brought to the stream, the notes that name the invocations. The
//! inputs are short and written here; the tree is in memory.

mod common;

use capsaicin_verilog_a::{Config, DiagnosticKind, Parser, TokenKind};
use common::{noted, parse, parse_with, run};

/// The one diagnostic of `text`, as it prints.
fn one(text: &str) -> String {
    let found = common::failures(&[], text);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

fn in_module(statement: &str) -> String {
    one(&format!(
        "module m; analog begin {statement} end endmodule\n"
    ))
}

#[test]
fn a_delimiter_that_does_not_match_its_opener_names_the_opener() {
    assert_eq!(
        one("module m(a, b];\nendmodule\n"),
        "<string>:1:14: error[unexpected_token]: expected ')' to close the port list opened at <string>:1:9, found ']'"
    );
    assert_eq!(
        in_module("V(a) <+ (1.0 + 2.0];"),
        "<string>:1:42: error[unexpected_token]: expected ')' to close the parenthesised expression opened at <string>:1:32, found ']'"
    );
    assert_eq!(
        in_module("x = f(a, b];"),
        "<string>:1:34: error[unexpected_token]: expected ')' to close the argument list opened at <string>:1:29, found ']'"
    );
    assert_eq!(
        one("module m; branch (a, b] br;\nendmodule\n"),
        "<string>:1:23: error[unexpected_token]: expected ')' to close the branch terminals opened at <string>:1:18, found ']'"
    );
    // Either bracket closes a range, so this is not a mismatch (LRM 3.4.2).
    assert!(parse(
        &[],
        "module m; parameter real r = 1.0 from (0:7];\nendmodule\n"
    )
    .is_ok());
}

#[test]
fn a_declaration_that_is_not_the_grammar_is_named() {
    assert_eq!(
        one("module m; parameter real;\nendmodule\n"),
        "<string>:1:25: error[unexpected_token]: expected the name of a parameter, found ';'"
    );
    assert_eq!(
        one("module m; parameter real r;\nendmodule\n"),
        "<string>:1:27: error[unexpected_token]: expected '=' and a default value after the name of a parameter, found ';'"
    );
    assert_eq!(
        one("module m; parameter real from = 1.0;\nendmodule\n"),
        "<string>:1:26: error[unexpected_token]: expected the name of a parameter, found the keyword 'from'",
        "a reserved word cannot name a parameter"
    );
    assert_eq!(
        one("module m; electrical;\nendmodule\n"),
        "<string>:1:21: error[unexpected_token]: expected the name of a net, found ';'"
    );
    assert_eq!(
        one("module m; branch (p, n);\nendmodule\n"),
        "<string>:1:24: error[unexpected_token]: expected the name of a branch, found ';'"
    );
    assert_eq!(
        one("module m; real a = ;\nendmodule\n"),
        "<string>:1:20: error[unexpected_token]: expected an expression, found ';'"
    );
    assert_eq!(
        one("module (a);\nendmodule\n"),
        "<string>:1:8: error[unexpected_token]: expected the name of the module, found '('"
    );
    assert_eq!(
        one("module m; parameter real r = 1.0 from 0:inf;\nendmodule\n"),
        "<string>:1:39: error[unexpected_token]: expected '(' or '[' after 'from', found the number '0'"
    );
    assert_eq!(
        one("module m; parameter real r = 1.0 from (0 inf);\nendmodule\n"),
        "<string>:1:42: error[unexpected_token]: expected ':' between the bounds of a range, found the keyword 'inf'"
    );
    assert_eq!(
        one("module m; parameter real r = 1.0 from (0:inf;\nendmodule\n"),
        "<string>:1:45: error[unexpected_token]: expected ')' or ']' to close the range, found ';'"
    );
}

#[test]
fn declarations_require_identifiers_and_complete_port_and_terminal_lists() {
    for (source, message) in [
        ("module m(p,); endmodule", "omitted positional port"),
        ("module m(,p); endmodule", "omitted positional port"),
        ("module m(p,,n); endmodule", "omitted positional port"),
        ("module m(input p,); endmodule", "name of a port"),
        ("module m; branch () br; endmodule", "name of a net"),
        ("module m; branch (p,n,g) br; endmodule", "branch terminals"),
        (
            "module m; parameter real $vt = 1; endmodule",
            "name of a parameter",
        ),
        (
            "module m; real $temperature; endmodule",
            "name of a real variable",
        ),
    ] {
        let diagnostic = one(source);
        assert!(diagnostic.contains(message), "{diagnostic}");
    }
}

#[test]
fn only_a_named_block_can_declare_locals() {
    for declaration in ["real x;", "(* flag *) integer x;", "parameter real x = 1;"] {
        let diagnostic = in_module(declaration);
        assert!(diagnostic.contains("named block"), "{diagnostic}");
    }
}

#[test]
fn a_declaration_that_is_not_the_grammar_is_named_once() {
    // The cases above that leave a second diagnostic: the vector range and
    // the net type are each reported where they stand.
    let found = common::failures(&[], "module m(input [3:0] a);\nendmodule\n");
    assert_eq!(
        found,
        ["<string>:1:16: error[unexpected_token]: expected the name of a port, found '['"],
        "one diagnostic for the range: the second one would point at the same bracket"
    );
    let found = common::failures(&[], "module m; output reg a; endmodule\n");
    assert_eq!(
        found,
        ["<string>:1:18: error[unexpected_token]: expected the name of a port, found the keyword 'reg'"]
    );
}

#[test]
fn the_input_can_end_inside_any_construct() {
    let eof = |text: &str| one(text);
    assert_eq!(
        eof("module m; analog begin v = "),
        "<string>:1:27: error[unexpected_eof]: expected an expression, found the end of the input"
    );
    assert_eq!(
        eof("module m; analog begin x = (1.0 + 2.0"),
        "<string>:1:38: error[unexpected_eof]: expected ')' to close the parenthesised expression opened at <string>:1:28, found the end of the input"
    );
    assert_eq!(
        eof("module m; analog f("),
        "<string>:1:20: error[unexpected_eof]: expected an expression, found the end of the input"
    );
    assert_eq!(
        eof("module m; analog begin if (x"),
        "<string>:1:29: error[unexpected_eof]: expected ')' after the condition of 'if', found the end of the input"
    );
    assert_eq!(
        eof("module m; analog begin if (x)"),
        "<string>:1:30: error[unexpected_eof]: expected a statement after the condition of 'if', found the end of the input"
    );
    assert_eq!(
        eof("module m; analog begin if (x) x = 1.0; else"),
        "<string>:1:44: error[unexpected_eof]: expected a statement after 'else', found the end of the input"
    );
    assert_eq!(
        eof("module m; analog begin x = 1.0;"),
        "<string>:1:32: error[unexpected_eof]: expected 'end' to close the block opened at <string>:1:18"
    );
    assert_eq!(
        eof("module m;"),
        "<string>:1:10: error[unexpected_eof]: expected 'endmodule' to close the module opened at <string>:1:1"
    );
    assert_eq!(
        eof("module m(a"),
        "<string>:1:11: error[unexpected_eof]: expected ')' to close the port list opened at <string>:1:9, found the end of the input"
    );
    assert_eq!(
        eof("module m; (* a = 1"),
        "<string>:1:19: error[unexpected_eof]: expected '*)' to close the attribute instance opened at <string>:1:11, found the end of the input"
    );
    assert_eq!(
        eof("module m; analog V(a) <+ "),
        "<string>:1:25: error[unexpected_eof]: expected an expression, found the end of the input"
    );
    assert_eq!(
        eof("module m; parameter real r = 1.0 from (0"),
        "<string>:1:41: error[unexpected_eof]: expected ':' between the bounds of a range, found the end of the input"
    );
}

#[test]
fn a_statement_the_subset_does_not_read_is_diagnosed_and_skipped() {
    let unsupported = |statement: &str, column: usize, message: &str| {
        let found = in_module(statement);
        assert_eq!(
            found,
            format!("<string>:1:{column}: error[unsupported_statement]: {message}"),
            "{statement}"
        );
    };
    unsupported(
        "casex (x) 1: x = 1; endcase",
        24,
        "the 'casex' statement is not supported",
    );
    unsupported(
        "casez (x) 1: begin case (y) 2: x = 1; endcase end endcase x = 2.0;",
        24,
        "the 'casez' statement is not supported",
    );
    unsupported(
        "for (i = 0; i < 2; i = i + 1) begin x = x + 1; end",
        24,
        "the 'for' statement is not supported",
    );
    for event in [
        "@(final_step) x = 1;",
        "@(initial_model) x = 1;",
        "@(initial_step(\"dc\")) x = 1;",
        "@(initial_step or final_step) x = 1;",
    ] {
        unsupported(
            event,
            24,
            "an analog event control statement is not supported",
        );
    }
    unsupported(
        "@clk x = 1;",
        24,
        "an analog event control statement is not supported",
    );
    unsupported(
        "#5 x = 1.0;",
        24,
        "a delay control statement is not supported",
    );
    unsupported(
        "V(a) : I(a) == 1.0;",
        29,
        "an indirect contribution (V(a) : I(a) == ...) is not supported",
    );
    // The statement is skipped whole: what follows it is read.
    let diagnostics = parse(
        &[],
        "module m; real x; analog begin casex (x) 1: x = 1; endcase x + 1; end endmodule\n",
    )
    .expect_err("two problems");
    assert_eq!(
        diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.kind, diagnostic.column()))
            .collect::<Vec<_>>(),
        [
            (DiagnosticKind::UnsupportedStatement, 32),
            (DiagnosticKind::UnexpectedToken, 65)
        ],
        "{diagnostics}"
    );
}

#[test]
fn dangling_attributes_and_missing_block_terminators_are_diagnosed() {
    for source in [
        "module m; analog (* flag *) endmodule",
        "module m; analog begin (* flag *) end endmodule",
        "module m; analog begin if (x) (* flag *) else x = 1; end endmodule",
    ] {
        assert!(one(source).contains("a statement after the attributes"));
    }
    let eof = common::failures(&[], "module m; analog (* flag *)");
    assert_eq!(eof.len(), 2);
    assert!(eof[0].contains("a statement after the attributes"));
    assert!(eof[1].contains("expected 'endmodule'"));
    let messages = common::failures(&[], "module m; analog begin x = 1; (* flag *) endmodule");
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].contains("a statement after the attributes"));
    assert!(messages[1].contains("expected 'end' to close the block opened at <string>:1:18"));
    for source in [
        "module m; analog begin x = 1; endmodule",
        "module m; analog if (x) begin x = 1; else x = 2; endmodule",
    ] {
        assert!(one(source).contains("expected 'end' to close the block"));
    }
}

#[test]
fn dangling_module_attributes_are_diagnosed_at_the_opener() {
    for (source, line) in [("(* keep *)", 1), ("module m; endmodule\n(* keep *)", 2)] {
        assert_eq!(
            one(source),
            format!("<string>:{line}:1: error[unexpected_token]: expected a module after the attributes")
        );
    }
    assert_eq!(
        common::failures(&[], "module m;\n(* keep *)"),
        [
            "<string>:2:1: error[unexpected_token]: expected a module item after the attributes",
            "<string>:2:11: error[unexpected_eof]: expected 'endmodule' to close the module opened at <string>:1:1",
        ]
    );
    assert_eq!(
        common::failures(&[], "module m; (* keep *) endmodule\nmodule ; endmodule"),
        [
            "<string>:1:11: error[unexpected_token]: expected a module item after the attributes",
            "<string>:2:8: error[unexpected_token]: expected the name of the module, found ';'",
        ]
    );
}

#[test]
fn a_statement_that_assigns_nothing_is_diagnosed() {
    assert_eq!(
        in_module("x + 1;"),
        "<string>:1:29: error[unexpected_token]: expected '=' or '<+' after the expression, found ';'"
    );
    assert_eq!(
        in_module("x <+ 1.0;"),
        "<string>:1:24: error[unexpected_token]: the left side of '<+' must be a signal access such as V(a, b)"
    );
    assert_eq!(
        in_module("V(a) = 1.0;"),
        "<string>:1:24: error[unexpected_token]: the left side of '=' must be a variable"
    );
    assert_eq!(
        in_module("I(<a>) <+ 1.0;"),
        "<string>:1:24: error[unexpected_token]: a port probe cannot receive a contribution"
    );
    assert_eq!(
        in_module("x = ddt;"),
        "<string>:1:31: error[unexpected_token]: expected '(' after the name of a function, found ';'"
    );
    assert_eq!(
        in_module("x = begin;"),
        "<string>:1:28: error[unexpected_token]: expected an expression, found the keyword 'begin'"
    );
    assert_eq!(
        in_module("if x > 0 x = 1.0;"),
        "<string>:1:27: error[unexpected_token]: expected '(' after 'if', found the identifier 'x'"
    );
    assert_eq!(
        in_module("if (x) else x = 1.0;"),
        "<string>:1:31: error[unexpected_token]: expected a statement after the condition of 'if', found the keyword 'else'"
    );
    assert_eq!(
        one("module m; analog begin if (x) end endmodule\n"),
        "<string>:1:31: error[unexpected_token]: expected a statement after the condition of 'if', found the keyword 'end'",
        "the end closes the block; the if has no statement"
    );
    assert_eq!(
        in_module("else x = 1.0;"),
        "<string>:1:24: error[unexpected_token]: expected a statement, found the keyword 'else'"
    );
    assert_eq!(
        one("module m; analog endmodule\n"),
        "<string>:1:18: error[unexpected_token]: expected a statement after 'analog', found the keyword 'endmodule'"
    );
    assert_eq!(
        one("module m; analog\n"),
        "<string>:1:17: error[unexpected_eof]: expected a statement after 'analog', found the end of the input"
    );
}

#[test]
fn a_construct_the_subset_does_not_read_is_diagnosed() {
    let construct = |text: &str, message: &str| {
        let found = one(text);
        assert!(
            found.ends_with(&format!("error[unsupported_construct]: {message}")),
            "{text}: {found}"
        );
    };
    construct(
        "module m; real a[0:3];\nendmodule\n",
        "arrays are not supported",
    );
    construct(
        "module m; electrical [3:0] a; endmodule\n",
        "vector nets are not supported",
    );
    construct(
        "module m; electrical a = 1.0; endmodule\n",
        "an initial value on a net declaration is not supported",
    );
    construct(
        "module m; generate endgenerate endmodule\n",
        "the keyword 'generate' is not supported at module level",
    );
    construct(
        "module m; string s; endmodule\n",
        "the keyword 'string' is not supported at module level",
    );
    construct(
        "module m; analog begin : locals string s; x = 1.0; end endmodule\n",
        "this declaration is not supported in a block: expected a parameter, an integer or a real",
    );
    construct(
        "module m; analog begin x = a.b; end endmodule\n",
        "a hierarchical name is not supported",
    );
    construct(
        "module m; analog begin x = a[0]; end endmodule\n",
        "an array element is not supported",
    );
    construct(
        "module m; analog begin x = b + (* mode = \"cla\" *) c; end endmodule\n",
        "an attribute inside an expression is not supported",
    );
    construct(
        "module m; analog begin x = {a, b}; end endmodule\n",
        "a concatenation is not supported",
    );
    construct(
        "module m; analog initial x = 1; endmodule\n",
        "an analog initial block is not supported",
    );
    construct(
        "module m; analog function real f; output x; real x; f = x; endfunction endmodule\n",
        "an 'output' or 'inout' argument of an analog function is not supported",
    );
    construct(
        "module m #(parameter real w = 1.0) (a); endmodule\n",
        "a parameter port list (#(...)) in a module header is not supported",
    );
    construct(
        "module m; other i1 (a, b); endmodule\n",
        "a module instantiation is not supported",
    );
    construct(
        "module m; parameter real p[0:1]; endmodule\n",
        "parameter arrays and signed parameters are not supported",
    );
}

#[test]
fn a_top_level_construct_the_subset_does_not_read_is_diagnosed() {
    assert_eq!(
        one("connectrules cr; endconnectrules\n"),
        "<string>:1:1: error[unsupported_construct]: the keyword 'connectrules' is not supported at the top level: expected a nature, a discipline or a module"
    );
    assert_eq!(
        one("connectmodule cm; endmodule\n"),
        "<string>:1:1: error[unsupported_construct]: the keyword 'connectmodule' is not supported at the top level: expected a nature, a discipline or a module",
        "the block is skipped whole, so its endmodule is not reported too"
    );
    assert_eq!(
        one("endmodule module m; endmodule\n"),
        "<string>:1:1: error[unsupported_construct]: the keyword 'endmodule' is not supported at the top level: expected a nature, a discipline or a module"
    );
    assert_eq!(
        one("endnature\nmodule m; endmodule\n"),
        "<string>:1:1: error[unsupported_construct]: the keyword 'endnature' is not supported at the top level: expected a nature, a discipline or a module"
    );
    assert_eq!(
        one("generate endgenerate module m; endmodule\n"),
        "<string>:1:1: error[unsupported_construct]: the keyword 'generate' is not supported at the top level: expected a nature, a discipline or a module"
    );
    assert_eq!(
        one("module m; endmodule +\n"),
        "<string>:1:21: error[unexpected_token]: expected a nature, a discipline or a module, found '+'"
    );
    assert_eq!(
        one("module m; electrical a + b; endmodule\n"),
        "<string>:1:24: error[unexpected_token]: expected ';' after the net declaration, found '+'"
    );
}

#[test]
fn a_malformed_case_statement_is_diagnosed_once() {
    for (statement, expected) in [
        (
            "case x 1: x = 1; endcase",
            "1:29: error[unexpected_token]: expected '(' after 'case'",
        ),
        (
            "case (x) endcase",
            "1:33: error[unexpected_token]: expected an item before 'endcase'",
        ),
        (
            "case (x) 1 x = 1; endcase",
            "1:35: error[unexpected_token]: expected ':' after the expressions of a 'case' item",
        ),
        (
            "case (x) 1 endcase",
            "1:35: error[unexpected_token]: expected ':' after the expressions of a 'case' item",
        ),
        (
            "case (x) default x = 1; default: x = 2; endcase",
            "1:48: error[unexpected_token]: a 'case' statement has at most one 'default'",
        ),
        (
            "case (x) 1: x = 1;",
            "1:43: error[unexpected_token]: expected 'endcase' to close the 'case' opened at <string>:1:24",
        ),
    ] {
        let found = in_module(statement);
        assert!(
            found.starts_with(&format!("<string>:{expected}")) && found.lines().count() == 1,
            "{statement}: {found}"
        );
    }
}

#[test]
fn one_run_reports_every_problem_in_source_order() {
    let found = common::failures(
        &[],
        "module m; parameter real; real a[0:1]; analog begin casex (x) endcase x + 1; end endmodule\n",
    );
    assert_eq!(
        found,
        [
            "<string>:1:25: error[unexpected_token]: expected the name of a parameter, found ';'",
            "<string>:1:33: error[unsupported_construct]: arrays are not supported",
            "<string>:1:53: error[unsupported_statement]: the 'casex' statement is not supported",
            "<string>:1:76: error[unexpected_token]: expected '=' or '<+' after the expression, found ';'",
        ]
    );
    let found = common::failures(
        &[],
        "module m; parameter real a = 1 parameter real b = 2; endmodule\n",
    );
    assert_eq!(
        found,
        ["<string>:1:32: error[unexpected_token]: expected ';' after the parameter declaration, found the keyword 'parameter'"],
        "the next declaration is read after the one that lacks its semicolon"
    );
    let found = common::failures(
        &[],
        "module m;\n  real a;\n  real b\n  analog begin x = 1.0 y = 2.0; end\nendmodule\n",
    );
    assert_eq!(found.len(), 2, "{found:#?}");
}

#[test]
fn a_diagnostic_in_macro_text_names_the_invocations() {
    assert_eq!(
        common::failures(
            &[],
            "`define BAD real x[0:1];\nmodule m;\n  `BAD\nendmodule\n",
        ),
        vec![noted(&[
            "<string>:1:19: error[unsupported_construct]: arrays are not supported",
            "while expanding macro `BAD invoked at <string>:3:3",
        ])],
        "the position is in the macro's text, where the bracket is written"
    );
    assert_eq!(
        common::failures(
            &[],
            "`define INNER(x) x[0:1];\n`define OUTER `INNER(1)\nmodule m;\n`OUTER\nendmodule\n",
        ),
        vec![noted(&[
            "<string>:2:22: error[unexpected_token]: expected a module item, found the number '1'",
            "while expanding macro `OUTER invoked at <string>:4:1",
        ])],
        "one diagnostic for the one construct, at the first token it brought"
    );
    assert_eq!(
        common::failures(
            &[("x.va", "module m; real a[0:1];\nendmodule\n")],
            "`include \"x.va\"\n"
        ),
        vec!["x.va:1:17: error[unsupported_construct]: arrays are not supported"],
        "an include is not a macro expansion: there is no note"
    );
}

#[test]
fn exceeding_expression_height_points_to_the_construct_in_the_macro() {
    for (body, column) in [
        ("1 + 2 + 3", 19),     // second plus
        ("-(1)", 13),          // unary minus
        ("(1 + 2)", 13),       // opening parenthesis
        ("exp(1 + 2)", 13),    // callee
        ("1 ? 2 + 3 : 0", 15), // question mark
    ] {
        let mut config = Config::default();
        config.limits.max_expression_depth = 2;
        let source = format!("`define SUM {body}\nmodule m; analog x = `SUM; endmodule");
        let diagnostics = parse_with(config, &[], &source).expect_err(body);
        assert_eq!(
            diagnostics.to_string(),
            noted(&[
                &format!("<string>:1:{column}: error[nesting_too_deep]: expression deeper than the limit of 2"),
                "while expanding macro `SUM invoked at <string>:2:22",
            ]),
            "{body}"
        );
    }
}

#[test]
fn deeply_nested_input_is_one_diagnostic() {
    let deep = format!("{}1.0{}", "(".repeat(400), ")".repeat(400));
    let diagnostics = parse_with(
        Config::default(),
        &[],
        &format!("module m; analog begin x = {deep}; end endmodule"),
    )
    .expect_err("too deep");
    // A statement is one level, the expression it assigns a second and the
    // content of each parenthesis one more: the limit is reached at the
    // parenthesis whose content would be the 201st level, and nothing after
    // it is reported.
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:226: error[nesting_too_deep]: nested deeper than the limit of 200"
    );
}

#[test]
fn every_prefix_of_a_token_stream_parses_without_a_panic() {
    let text = concat!(
        "(* desc = \"m\" *) module m(a, b, c);\n",
        "  input a; inout b, c; electrical a, b, c; branch (a, b) br;\n",
        "  parameter real r = 1.0k from (0.0:inf), s = r exclude 0;\n",
        "  integer n = 2 * 3; real v, i;\n",
        "  analog begin\n",
        "    v = V(a, b) / (r * (1.0 + exp(-V(br) / $vt)));\n",
        "    I(a, b) <+ v + 1.0;\n",
        "    if (v > 0.0) begin i = 1.0; end else i = 2.0;\n",
        "    $strobe(\"v = %g\", v);\n",
        "  end\n",
        "endmodule\n",
    );
    let stream = run(&[], text).expect("the text parses");
    let tokens = stream.tokens();
    let mut parser = Parser::default();
    for end in 0..=tokens.len() {
        let prefix = tokens[..end]
            .iter()
            .map(|token| {
                let text = stream.text(token);
                match &token.kind {
                    TokenKind::String(_) => format!("\"{text}\""),
                    _ => text.to_string(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        // A prefix can end inside a string or a based constant; those are
        // lexical, and the preprocessor reports them.
        if let Ok(stream) = run(&[], &prefix) {
            let _ = parser.parse(stream);
        }
    }
}

#[test]
fn a_stream_of_arbitrary_tokens_parses_without_a_panic() {
    let words = [
        "module",
        "endmodule",
        "analog",
        "begin",
        "end",
        "if",
        "else",
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        ";",
        ",",
        "=",
        "<+",
        "+",
        "-",
        "*",
        "/",
        "?",
        ":",
        ".",
        "<",
        ">",
        "(*",
        "*)",
        "parameter",
        "real",
        "integer",
        "from",
        "exclude",
        "inf",
        "x",
        "y",
        "1.0",
        "$vt",
        "ddt",
        "V",
        "I",
        "#",
        "@",
        "&",
        "|",
        "case",
        "endcase",
        "for",
        "branch",
        "electrical",
        "inout",
        "potential",
        "flow",
        "localparam",
        "string",
        "\"s\"",
        "4'sb1",
        "'h",
        "ff",
        "nature",
        "endnature",
        "discipline",
        "enddiscipline",
        "module_keyword_no_such_thing",
        "!=",
        "~",
        "%",
        "macromodule",
    ];
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut seed = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut parser = Parser::default();
    let mut parsed = 0;
    for round in 0..20_000 {
        let length = (seed() % 40) as usize + 1;
        let text: Vec<&str> = (0..length)
            .map(|_| words[(seed() as usize) % words.len()])
            .collect();
        let text = text.join(" ");
        if let Ok(stream) = run(&[], &text) {
            let _ = parser.parse(stream);
            parsed += 1;
        }
        if round % 7 == 0 {
            let preprocessed = common::with_files(Config::default(), &[])
                .preprocess_str("<string>", &format!("{text} `define X 1\n"))
                .ok();
            if let Some(stream) = preprocessed {
                let _ = parser.parse(stream);
                parsed += 1;
            }
        }
    }
    assert!(parsed > 5000, "{parsed} token streams reached the parser");
}

#[test]
fn a_contribution_needs_the_shape_of_a_branch_access() {
    for target in [
        "exp(1)",
        "$vt(<p>)",
        "I()",
        "I(p + n)",
        "I((p))",
        "I(p, n, g)",
        "ddt(p)",
    ] {
        let found = common::failures(
            &[],
            &format!("module m; analog begin {target} <+ 2; end endmodule\n"),
        );
        assert!(!found.is_empty(), "{target}");
    }
    assert_eq!(
        in_module("exp(1) <+ 2;"),
        "<string>:1:24: error[unexpected_token]: the left side of '<+' must be a signal access such as V(a, b)"
    );
}

#[test]
fn invalid_statement_targets_retain_macro_provenance() {
    for (body, statement, invocation_column, message) in [
        (
            "exp",
            "`ACCESS(p) <+ 2;",
            9,
            "the left side of '<+' must be a signal access such as V(a, b)",
        ),
        (
            "p+n",
            "I(p, `ACCESS) <+ 2;",
            14,
            "a signal access terminal must be a branch or net name",
        ),
        (
            "g",
            "I(p, n, `ACCESS) <+ 2;",
            17,
            "a signal access takes one or two terminals",
        ),
        (
            "I",
            "`ACCESS(<p>) <+ 2;",
            9,
            "a port probe cannot receive a contribution",
        ),
        (
            "V",
            "`ACCESS(p) = 2;",
            9,
            "the left side of '=' must be a variable",
        ),
    ] {
        let source = format!(
            "`define ACCESS {body}\nmodule m(input electrical p);\n analog {statement}\nendmodule\n"
        );
        assert_eq!(
            one(&source),
            noted(&[
                &format!("<string>:1:16: error[unexpected_token]: {message}"),
                &format!("while expanding macro `ACCESS invoked at <string>:3:{invocation_column}"),
            ]),
            "{source}"
        );
    }
}

#[test]
fn a_port_probe_needs_a_flow_access_function() {
    for probe in ["exp(<p>)", "$vt(<p>)", "potential(<p>)"] {
        let found = in_module(&format!("x = {probe};"));
        assert!(
            found.ends_with("a port probe needs a flow access function, such as I(<p>)"),
            "{found}"
        );
    }
}

#[test]
fn a_header_with_directions_leaves_no_port_declaration_for_the_body() {
    assert_eq!(
        one("module m(input p); output q; endmodule\n"),
        "<string>:1:20: error[unexpected_token]: a port cannot be declared in the body of a module whose header declares its ports"
    );
}

#[test]
fn inf_is_not_an_operand_of_an_expression() {
    for statement in ["x = inf;", "x = -inf;", "x = 1 + inf;"] {
        let found = in_module(statement);
        assert!(
            found.ends_with("'inf' can only be a bound of a range, as 'inf' or '-inf'"),
            "{found}"
        );
    }
    let found = one("module m; parameter real r = 1 exclude inf;\nendmodule\n");
    assert!(found.contains("can only be a bound"), "{found}");
}

#[test]
fn a_while_loop_needs_parentheses_a_condition_and_a_statement() {
    assert_eq!(
        in_module("while x > 0.0 x = 1.0;"),
        "<string>:1:30: error[unexpected_token]: expected '(' after 'while', found the identifier 'x'"
    );
    assert_eq!(
        in_module("while (x > 0.0"),
        "<string>:1:39: error[unexpected_token]: expected ')' after the condition of 'while', found the keyword 'end'"
    );
    assert_eq!(
        in_module("while x > 0.0 x = 1.0; y = 2.0;")
            .split('\n')
            .count(),
        1,
        "the loop is skipped to its semicolon and the next statement is read"
    );
    for (text, message) in [
        (
            "module m; analog begin while",
            "expected '(' after 'while', found the end of the input",
        ),
        (
            "module m; analog begin while (",
            "expected an expression, found the end of the input",
        ),
        (
            "module m; analog begin while (x",
            "expected ')' after the condition of 'while', found the end of the input",
        ),
        (
            "module m; analog begin while (x)",
            "expected a statement after the condition of 'while', found the end of the input",
        ),
    ] {
        let end = text.len() + 1;
        assert_eq!(
            one(text),
            format!("<string>:1:{end}: error[unexpected_eof]: {message}"),
            "{text}"
        );
    }
}

#[test]
fn an_alias_needs_a_name_a_parameter_and_a_semicolon() {
    let alias = |declaration: &str, column: usize, found: &str| {
        assert_eq!(
            one(&format!("module m; {declaration}\nendmodule\n")),
            format!("<string>:1:{column}: error[unexpected_token]: expected {found}"),
            "{declaration}"
        );
    };
    alias("aliasparam;", 21, "the name of the alias, found ';'");
    alias(
        "aliasparam a;",
        23,
        "'=' and a parameter after the name of an alias, found ';'",
    );
    alias(
        "aliasparam a = ;",
        26,
        "the parameter the alias names, found ';'",
    );
    alias(
        "aliasparam a = 1.0;",
        26,
        "the parameter the alias names, found the number '1.0'",
    );
    // One alias per declaration.
    alias(
        "aliasparam a = b, c = d;",
        27,
        "';' after the alias declaration, found ','",
    );
    for (text, message) in [
        (
            "module m; aliasparam",
            "the name of the alias, found the end of the input",
        ),
        (
            "module m; aliasparam a",
            "'=' and a parameter after the name of an alias, found the end of the input",
        ),
        (
            "module m; aliasparam a =",
            "the parameter the alias names, found the end of the input",
        ),
    ] {
        let end = text.len() + 1;
        assert_eq!(
            one(text),
            format!("<string>:1:{end}: error[unexpected_eof]: expected {message}"),
            "{text}"
        );
    }
    // After a bad alias the next item is read: one diagnostic, no cascade.
    let found = common::failures(
        &[],
        "module m; aliasparam a = ; parameter real b = 1.0; endmodule\n",
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    // An alias is a module item: a block declares none.
    let construct = |text: &str, message: &str| {
        let found = one(text);
        assert!(
            found.ends_with(&format!("error[unsupported_construct]: {message}")),
            "{text}: {found}"
        );
    };
    construct(
        "module m; analog begin : b aliasparam a = b; x = 1.0; end endmodule",
        "this declaration is not supported in a block: expected a parameter, an integer or a real",
    );
    assert!(in_module("x = 1.0; aliasparam a = b;")
        .contains("a local declaration must be at the start of a named block"));
}
