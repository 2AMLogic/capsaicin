//! Every diagnostic the lowering stage issues, with the text it prints: a
//! file, a line, a column, a kind and a message that says what to change,
//! and, for text a macro brought to the stream, the notes that name the
//! invocations. The inputs are short and written here; the tree is in
//! memory. Each position is found in the input's own text, at the token
//! the diagnostic points to.

mod common;

use capsaicin_verilog_a::{DiagnosticKind, Lowerer};
use common::{line_column, noted, parse};

/// The disciplines every module of this suite uses: the access functions
/// are `V` and `I`.
const ELECTRICAL: &str = "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n";

/// `module m(p, n)` of `electrical` nets, with `items` before its analog
/// block, all on one line after the disciplines.
fn module(items: &str, analog: &str) -> String {
    let analog = if analog.is_empty() {
        String::new()
    } else {
        format!("analog {analog} ")
    };
    format!("{ELECTRICAL}module m(p, n); inout p, n; electrical p, n; {items}{analog}endmodule\n")
}

/// Every diagnostic of lowering `source`, as it prints.
fn failures(source: &str) -> Vec<String> {
    let tree = parse(&[], source)
        .unwrap_or_else(|diagnostics| panic!("the input parses; the parser said: {diagnostics}"));
    Lowerer::new()
        .lower(&tree)
        .expect_err("the input has diagnostics")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// `source` lowers with no diagnostic.
fn lowers(source: &str) {
    let tree = parse(&[], source)
        .unwrap_or_else(|diagnostics| panic!("the input parses; the parser said: {diagnostics}"));
    if let Err(diagnostics) = Lowerer::new().lower(&tree) {
        panic!("{source}\n{diagnostics}");
    }
}

/// The one diagnostic of `source`, as it prints.
fn one(source: &str) -> String {
    let found = failures(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

/// `<string>:line:column` of the first occurrence of `needle` in
/// `source`: where a diagnostic is expected.
fn at(source: &str, needle: &str) -> String {
    at_nth(source, needle, 0)
}

/// [`at`] for the position `skip` characters after `needle`: the token
/// that follows an operator.
fn after(source: &str, needle: &str, skip: usize) -> String {
    after_nth(source, needle, 0, skip)
}

/// [`after`] for the `nth` occurrence (from 0) of `needle`.
fn after_nth(source: &str, needle: &str, nth: usize, skip: usize) -> String {
    let position = at_nth(source, needle, nth);
    let (line, column) = position.rsplit_once(':').unwrap();
    format!("{line}:{}", column.parse::<usize>().unwrap() + skip)
}

/// [`at`] for the `nth` occurrence (from 0) of `needle`.
fn at_nth(source: &str, needle: &str, nth: usize) -> String {
    let (line, column) = line_column(source, needle, nth);
    format!("<string>:{line}:{column}")
}

/// The one diagnostic of `source` is `text` at `needle`.
fn one_at(source: &str, needle: &str, text: &str) {
    assert_eq!(
        one(source),
        format!("{}: {text}", at(source, needle)),
        "{source}"
    );
}

const PROBE: &str = "error[implicit_equation]: a flow such as I(a, b) cannot be read in an expression: where nothing contributes to the branch it is a probe, which needs an implicit equation, and the value of a contribution is not available to expressions";
const POTENTIAL: &str = "error[implicit_equation]: a contribution to the potential V({}) fixes a branch voltage, which is not supported: contribute to a flow, as 'I(a, b) <+ ...;'";
const NEITHER: &str = "error[unknown_symbol]: '{}' is neither an access function of the discipline 'electrical' (V for the potential and I for the flow) nor a supported function";
const INTEGER_OPERANDS: &str =
    "error[invalid_type]: the operator '{}' needs integer operands (LRM Table 4-2)";
const CONSTANT: &str = "error[invalid_declaration]: {} must be a constant expression: {} (LRM 3.4)";
const DDT_IN_CONDITIONAL: &str =
    "error[unsupported_operation]: ddt cannot stand in a conditional statement whose condition can change during the simulation (LRM 4.5.15, 5.8.1)";

#[test]
fn a_name_no_declaration_binds_is_an_unknown_symbol() {
    let source = module("", "x = 1.0;");
    one_at(
        &source,
        "x = 1.0",
        "error[unknown_symbol]: 'x' is not declared",
    );
    let source = module("", "I(p, n) <+ nope + 1.0;");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    // A parameter or a variable keeps the module's namespace: the nature's
    // access function of the same name is not available (LRM 3.13.2).
    let source = module("parameter real V = 1.0; ", "I(p, n) <+ V(p, n);");
    one_at(
        &source,
        "V(p, n);",
        "error[unknown_symbol]: 'V' is a parameter or a variable here, so it is not an access function or a supported function",
    );
    // The access functions come from the natures, not from the spelling.
    let source = module("", "Q(p, n) <+ 1.0;");
    one_at(&source, "Q(p, n)", &NEITHER.replacen("{}", "Q", 1));
    let source = module("", "I(p, n) <+ frob(1.0);");
    one_at(
        &source,
        "frob",
        "error[unknown_symbol]: 'frob' is neither an access function nor a supported function: a signal access takes one branch, or one net or two nets",
    );
    // An argument of $strobe is read for its names.
    let source = module("", "$strobe(\"%g\", nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
}

#[test]
fn a_discipline_or_a_nature_that_is_not_declared_is_named() {
    let source = "module m(p, n); inout p, n; thermal p, n; analog I(p, n) <+ 1.0; endmodule\n";
    one_at(
        source,
        "thermal",
        "error[unknown_symbol]: the discipline 'thermal' is not declared",
    );
    let source = format!(
        "{ELECTRICAL}discipline d; potential Nope; flow Current; enddiscipline\nmodule m; endmodule\n"
    );
    one_at(
        &source,
        "Nope",
        "error[unknown_symbol]: the nature 'Nope' is not declared",
    );
    let source = "nature X : nope.potential; endnature\nmodule m; endmodule\n";
    one_at(
        source,
        "nope",
        "error[unknown_symbol]: the discipline 'nope' is not declared",
    );
    let source = "nature X : Y; endnature\nmodule m; endmodule\n";
    one_at(
        source,
        "Y;",
        "error[unknown_symbol]: the nature 'Y' is not declared",
    );
}

#[test]
fn a_terminal_or_a_branch_that_does_not_name_a_branch_is_invalid() {
    let source = module("", "I(p, n) <+ V(x);");
    one_at(
        &source,
        "x)",
        "error[invalid_branch]: 'x' is not a net or a branch",
    );
    let source = module("parameter real r = 1.0; ", "I(p, n) <+ V(p, r);");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "V(p, r)", 5),
            "error[invalid_branch]: 'r' is not a net: the two terminals of a signal access are nets"
        )
    );
    let source = module("", "I(p, n) <+ V(p, p);");
    one_at(
        &source,
        "p);",
        "error[invalid_branch]: a signal access over 'p' and over the same net is not a branch",
    );
    let source = module("", "I(p, n) <+ V(1);");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "V(1)", 0),
            "error[unknown_symbol]: 'V' is neither an access function nor a supported function: a signal access takes one branch, or one net or two nets"
        )
    );
    let source = module("branch (p, n) b; ", "I(p, b) <+ 1.0;");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "I(p, b)", 5),
            "error[invalid_branch]: 'b' is not a net: the two terminals of a signal access are nets"
        )
    );
    let source = "module m(p, n); inout p, n; analog I(p, n) <+ 1.0; endmodule\n";
    one_at(
        source,
        "I(p, n) <+",
        "error[invalid_branch]: the net 'p' has no discipline: declare it with one, as 'electrical p;'",
    );
    let source = format!(
        "{ELECTRICAL}nature T; units = \"K\"; access = Temp; abstol = 1e-6; endnature\nnature P; units = \"W\"; access = Pwr; abstol = 1e-12; endnature\ndiscipline t; potential T; flow P; enddiscipline\nmodule m(p, n); inout p, n; electrical p; t n; analog I(p, n) <+ 1.0; endmodule\n"
    );
    one_at(
        &source,
        "I(p, n) <+",
        "error[invalid_branch]: the nets 'p' and 'n' have the disciplines 'electrical' and 't', which are not compatible",
    );
    let source = module("branch (p, x) b; ", "");
    one_at(
        &source,
        "x",
        "error[invalid_branch]: 'x' is not a declared net: a branch terminal is a net",
    );
    let source = module("parameter real r = 1.0; branch (r, n) b; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "branch (r, n)", 8),
            "error[invalid_branch]: 'r' is not a declared net: a branch terminal is a net"
        )
    );
    // A contribution cannot touch an input port (LRM 5.6.1).
    let source = format!(
        "{ELECTRICAL}module m(p, n); input p; inout n; electrical p, n; analog I(p, n) <+ 1.0; endmodule\n"
    );
    one_at(
        &source,
        "I(p, n) <+",
        "error[invalid_branch]: a contribution cannot touch the input port 'p'",
    );
}

#[test]
fn an_expression_whose_types_do_not_go_together_is_an_invalid_type() {
    let source = module("", "I(p, n) <+ \"a\" * 2;");
    one_at(
        &source,
        "\"a\"",
        "error[invalid_type]: a string is not a value in an analog expression",
    );
    for (expression, operator) in [
        ("1.0 & 2", "&"),
        ("1.0 | 2", "|"),
        ("1.0 ^ 2", "^"),
        ("1 << 2.0", "<<"),
        ("1 >> 2.0", ">>"),
    ] {
        let source = module("", &format!("I(p, n) <+ {expression};"));
        one_at(
            &source,
            expression,
            &INTEGER_OPERANDS.replacen("{}", operator, 1),
        );
    }
    let source = module("", "I(p, n) <+ ~1.0;");
    one_at(
        &source,
        "~1.0",
        "error[invalid_type]: the operator '~' needs an integer operand (LRM Table 4-2)",
    );
    let source = module("parameter real r = 1.0; ", "r = 1.0;");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[invalid_type]: 'r' is a parameter, and a parameter cannot be assigned (LRM 3.4)",
            at_nth(&source, "r = 1.0;", 1)
        )
    );
    let source = module("", "I(p, n) <+ p;");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[invalid_type]: 'p' is a net or a branch: read it through an access function, as V(p)",
            after(&source, "<+ p;", 3)
        )
    );
    let source = module("parameter string s = \"a\"; ", "I(p, n) <+ s;");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "<+ s;", 3),
            "error[invalid_type]: the string parameter 's' has no numeric value"
        )
    );
    let source = module("", "I(p, n) <+ $vt(300.0, 2.0);");
    one_at(
        &source,
        "$vt(",
        "error[invalid_type]: $vt takes at most one argument, a temperature",
    );
    let source = module("", "I(p, n) <+ $temperature(300.0);");
    one_at(
        &source,
        "$temperature(",
        "error[invalid_type]: $temperature takes no argument",
    );
    let source = module("", "I(p, n) <+ pow(1.0);");
    one_at(
        &source,
        "pow(",
        "error[invalid_type]: pow takes 2 arguments, 1 given",
    );
    let source = module("", "I(p, n) <+ exp(1.0, 2.0);");
    one_at(
        &source,
        "exp(",
        "error[invalid_type]: exp takes 1 argument, 2 given",
    );
    let source = module("parameter integer k = 4'b1x01; ", "");
    one_at(
        &source,
        "4'b1x01",
        "error[invalid_type]: a based constant with an x, a z or a ? digit has no value in an analog expression",
    );
    let source = module("parameter string s = \"a\"; ", "if (s) I(p, n) <+ 1.0;");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "if (s)", 4),
            "error[invalid_type]: the string parameter 's' has no numeric value"
        )
    );
}

#[test]
fn a_parameter_whose_default_is_not_a_constant_expression_is_an_invalid_declaration() {
    // A default can name only the parameters declared before it: neither
    // itself nor a later one (LRM 3.4).
    let source = module("parameter real a = a + 1.0; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[unknown_symbol]: 'a' is not declared: a parameter default can name only the parameters declared before it (LRM 3.4)",
            after(&source, "= a + 1.0", 2)
        )
    );
    let source = module("parameter real a = b, b = 1.0; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[unknown_symbol]: 'b' is not declared: a parameter default can name only the parameters declared before it (LRM 3.4)",
            after(&source, "= b,", 2)
        )
    );
    let source = module("real v; parameter real a = v; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= v;", 2),
            CONSTANT.replacen("{}", "a parameter default", 1).replacen(
                "{}",
                "'v' is a variable",
                1
            )
        )
    );
    let source = module("parameter real a = $temperature; ", "");
    one_at(
        &source,
        "$temperature;",
        &CONSTANT.replacen("{}", "a parameter default", 1).replacen(
            "{}",
            "$temperature is not one",
            1,
        ),
    );
    let source = module("parameter real a = V(p, n); ", "");
    one_at(
        &source,
        "V(p, n);",
        &CONSTANT.replacen("{}", "a parameter default", 1).replacen(
            "{}",
            "it cannot read a signal",
            1,
        ),
    );
    let source = module("real v; parameter real a = 1.0 from (v:inf); ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "from (v:inf)", 6),
            CONSTANT
                .replacen("{}", "a range bound", 1)
                .replacen("{}", "'v' is a variable", 1)
        )
    );
    let source = module("parameter real a = 1.0 exclude $temperature; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "exclude $temperature", 8),
            CONSTANT.replacen("{}", "a range bound", 1).replacen(
                "{}",
                "$temperature is not one",
                1
            )
        )
    );
    let source = module("real v = V(p, n); ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= V(p, n)", 2),
            CONSTANT
                .replacen("{}", "a module-level initialiser", 1)
                .replacen("{}", "it cannot read a signal", 1)
        )
    );
    let source = module("real v; real w = v; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= v;", 2),
            CONSTANT
                .replacen("{}", "a module-level initialiser", 1)
                .replacen("{}", "'v' is a variable", 1)
        )
    );
}

#[test]
fn a_name_declared_twice_in_one_scope_is_a_duplicate() {
    let source = module("real x; real x; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "x; real x;", 8),
            "error[duplicate_symbol]: 'x' is declared twice in one scope"
        )
    );
    let source = module("branch (p, n) p; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "branch (p, n) p", 14),
            "error[duplicate_symbol]: 'p' is declared twice in one scope"
        )
    );
    let source = module("parameter real r = 1.0; real r; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "real r;", 5),
            "error[duplicate_symbol]: 'r' is declared twice in one scope"
        )
    );
    // The same discipline twice is the same declaration; another one is not.
    assert!(Lowerer::new()
        .lower(&parse(&[], &module("electrical p; electrical p; ", "")).unwrap())
        .is_ok());
    let source = format!(
        "{ELECTRICAL}discipline t; potential Voltage; flow Current; enddiscipline\nmodule m(p, n); inout p, n; electrical p; t p; endmodule\n"
    );
    one_at(
        &source,
        "t p;",
        "error[duplicate_symbol]: the net 'p' is declared with two disciplines, 'electrical' and 't'",
    );
    let source = format!("{ELECTRICAL}nature Voltage; endnature\nmodule m; endmodule\n");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "nature Voltage; endnature\nmodule", 7),
            "error[duplicate_symbol]: the nature 'Voltage' is declared twice"
        )
    );
    let source = format!("{ELECTRICAL}discipline electrical; enddiscipline\nmodule m; endmodule\n");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[duplicate_symbol]: the discipline 'electrical' is declared twice",
            after_nth(&source, "discipline electrical", 1, 11)
        )
    );
    // A block is a scope: its names are not the module's.
    assert!(Lowerer::new()
        .lower(
            &parse(
                &[],
                &module("real x; ", "begin : inner real x; x = 1.0; end")
            )
            .unwrap()
        )
        .is_ok());
}

#[test]
fn module_names_are_unique_across_the_tree() {
    let source =
        "module m(p); inout p; endmodule\nmodule other; endmodule\nmodule m(n); inout n; endmodule";
    one_at(
        source,
        "m(n)",
        "error[duplicate_symbol]: the module 'm' is declared twice",
    );
    let models = Lowerer::new()
        .lower(&parse(&[], "module z; endmodule module a; endmodule").unwrap())
        .unwrap();
    assert_eq!(
        models.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
        ["z", "a"]
    );
}

#[test]
fn each_discipline_aspect_binds_one_declared_nature() {
    // The natures can follow the discipline. An unknown name still has to
    // be diagnosed, whichever side of the duplicate it appears on.
    for (aspect, first, second) in [
        ("potential", "Typo", "Voltage"),
        ("flow", "Current", "Typo"),
    ] {
        let source = format!(
            "discipline d; {aspect} {first}; {aspect} {second}; enddiscipline\n{ELECTRICAL}"
        );
        let errors = failures(&source);
        assert_eq!(errors.len(), 2, "{errors:#?}");
        assert!(errors.contains(&format!(
            "{}: error[unknown_symbol]: the nature 'Typo' is not declared",
            at(&source, "Typo")
        )));
        assert!(errors.contains(&format!(
            "{}: error[invalid_declaration]: the discipline 'd' binds its {aspect} more than once",
            at(&source, &format!("{aspect} {second}"))
        )));
    }
    let source = format!("discipline d; flow Current;\nflow Current; enddiscipline\n{ELECTRICAL}");
    one_at(
        &source,
        "flow Current; enddiscipline",
        "error[invalid_declaration]: the discipline 'd' binds its flow more than once",
    );
}

#[test]
fn a_base_nature_requires_an_access_name_even_for_generic_access() {
    let source = "nature Amps; units = \"A\"; abstol = 1e-12; endnature
        discipline d; flow Amps; enddiscipline
        module m(p); output p; d p; analog flow(p) <+ 1; endmodule";
    one_at(
        source,
        "Amps;",
        "error[invalid_declaration]: the base nature 'Amps' must declare an access function (LRM 3.6.1.2)",
    );
}

#[test]
fn a_nature_or_a_discipline_that_is_not_well_formed_is_an_invalid_declaration() {
    let source = format!(
        "{ELECTRICAL}discipline d; potential Voltage; flow Voltage; enddiscipline\nmodule m; endmodule\n"
    );
    one_at(
        &source,
        "d; potential Voltage; flow Voltage",
        "error[invalid_declaration]: the discipline 'd' binds the nature 'Voltage' to both its potential and its flow",
    );
    let source =
        format!("{ELECTRICAL}nature V2 : Voltage; access = X; endnature\nmodule m; endmodule\n");
    one_at(
        &source,
        "access = X",
        "error[invalid_declaration]: the derived nature 'V2' cannot change the access attribute it inherits from its parent",
    );
    let source =
        "nature V3; units = \"V\"; access = \"V\"; abstol = 1e-6; endnature\nmodule m; endmodule\n";
    one_at(
        source,
        "access = \"V\"",
        "error[invalid_declaration]: the access attribute of a nature is an identifier, as 'access = V;'",
    );
    let source = format!(
        "{ELECTRICAL}discipline d; potential Voltage; enddiscipline\nnature X : d.flow; endnature\nmodule m; endmodule\n"
    );
    one_at(
        &source,
        "d.flow",
        "error[invalid_declaration]: the discipline 'd' binds no flow nature to derive from",
    );
    let source = "nature A : B; endnature\nnature B : A; endnature\nmodule m; endmodule\n";
    assert_eq!(
        failures(source),
        [
            "<string>:1:8: error[invalid_declaration]: the nature 'A' derives from itself",
            "<string>:2:8: error[invalid_declaration]: the nature 'B' derives from itself",
        ]
    );
}

#[test]
fn a_construct_the_lowering_does_not_read_is_an_unsupported_operation() {
    for (call, name) in [
        ("limexp(V(p, n))", "limexp"),
        ("transition(V(p, n), 0.0, 1.0, 1.0)", "transition"),
        ("white_noise(1.0)", "white_noise"),
        ("idt(V(p, n))", "idt"),
    ] {
        let source = module("", &format!("I(p, n) <+ {call};"));
        one_at(
            &source,
            call,
            &format!("error[unsupported_operation]: '{name}' is not supported: the lowering reads the mathematical functions of LRM 4.3 and ddt"),
        );
    }
    let source = module("", "$finish;");
    one_at(
        &source,
        "$finish",
        "error[unsupported_operation]: the system task '$finish' is not supported",
    );
    let source = module("", "$display(\"%g\", 1.0);");
    one_at(
        &source,
        "$display",
        "error[unsupported_operation]: the system task '$display' is not supported",
    );
    let source = module("", "I(p, n) <+ $limit(V(p, n), 1.0);");
    one_at(
        &source,
        "$limit",
        "error[unsupported_operation]: the system function '$limit' is not supported",
    );
    let source = module("integer i; ", "I(p, n) <+ &i;");
    one_at(
        &source,
        "&i",
        "error[unsupported_operation]: the reduction operator '&' cannot be used inside the analog block (LRM 4.2.10)",
    );
    let source = module("integer i; ", "I(p, n) <+ i <<< 2;");
    one_at(
        &source,
        "i <<< 2",
        "error[unsupported_operation]: the arithmetic shift operators '<<<' and '>>>' cannot be used inside the analog block (LRM 4.2.11)",
    );
    let source = module("integer i; ", "I(p, n) <+ (i === 2) ? 1.0 : 0.0;");
    one_at(
        &source,
        "i === 2",
        "error[unsupported_operation]: the case equality operators '===' and '!==' are not supported in an analog expression",
    );
    let source = module("parameter time t = 1; ", "");
    one_at(
        &source,
        "parameter time t",
        "error[unsupported_operation]: a parameter of type 'realtime' or 'time' is not supported: use 'real'",
    );
    let source = module("", "I(p, n) <+ ddt(V(p, n), 1e-6);");
    one_at(
        &source,
        "ddt(",
        "error[unsupported_operation]: ddt takes one argument here: its optional abstol and nature forms are not supported",
    );
    // An analog operator cannot stand in a conditional whose condition can
    // change during the simulation (LRM 4.5.15, 5.8.1).
    let source = module("", "if (V(p, n) > 0.5) I(p, n) <+ ddt(V(p, n));");
    one_at(&source, "ddt(", DDT_IN_CONDITIONAL);
    let source = module("", "I(p, n) <+ V(p, n) > 0.5 ? ddt(V(p, n)) : 0.0;");
    one_at(&source, "ddt(", DDT_IN_CONDITIONAL);
    let source = format!(
        "{ELECTRICAL}discipline d; domain discrete; enddiscipline\nmodule m(p, n); inout p, n; d p, n; analog I(p, n) <+ V(p, n); endmodule\n"
    );
    let discrete = |net: &str| {
        format!("error[unsupported_operation]: the net '{net}' is of the discrete discipline 'd': an analog signal needs a continuous discipline")
    };
    assert_eq!(
        failures(&source),
        [
            format!("{}: {}", after(&source, "d p, n", 2), discrete("p")),
            format!("{}: {}", after(&source, "d p, n", 5), discrete("n")),
        ]
    );
    // A discipline that binds no flow nature has no flow access function.
    let source = format!(
        "{ELECTRICAL}discipline d; potential Voltage; enddiscipline\nmodule m(p, n); output p, n; d p, n; analog I(p, n) <+ 1.0; endmodule\n"
    );
    one_at(
        &source,
        "I(p, n) <+ 1.0",
        "error[unknown_symbol]: 'I' is neither an access function of the discipline 'd' (V for the potential, and none for the flow) nor a supported function",
    );
}

#[test]
fn a_current_probe_or_a_potential_contribution_needs_an_implicit_equation() {
    let source = module("real x; ", "x = I(p, n);");
    one_at(&source, "I(p, n);", PROBE);
    let source = module("real x; ", "x = flow(p, n);");
    one_at(&source, "flow(p, n)", PROBE);
    let source = module("branch (p, n) b; real x; ", "x = I(b);");
    one_at(&source, "I(b)", PROBE);
    let source = module("real x; ", "x = I(<p>);");
    one_at(
        &source,
        "I(<p>)",
        "error[implicit_equation]: I(<p>) is the current into the port from outside the module, which the module's equations do not determine",
    );
    let source = module("branch (<p>) b; real x; ", "x = I(b);");
    one_at(
        &source,
        "I(b)",
        "error[implicit_equation]: the port branch 'b' carries the current into its port from outside the module, which the module's equations do not determine",
    );
    let source = module("", "V(p, n) <+ 1.0;");
    one_at(&source, "V(p, n) <+", &POTENTIAL.replacen("{}", "p, n", 1));
    let source = module("", "potential(p, n) <+ 1.0;");
    one_at(
        &source,
        "potential(p, n) <+",
        "error[implicit_equation]: a contribution to the potential potential(p, n) fixes a branch voltage, which is not supported: contribute to a flow, as 'I(a, b) <+ ...;'",
    );
    let source = module("branch (p, n) b; ", "V(b) <+ 1.0;");
    one_at(&source, "V(b) <+", &POTENTIAL.replacen("{}", "b", 1));
}

#[test]
fn a_string_parameter_takes_a_string_and_a_numeric_one_a_number() {
    let source = module("parameter real r = \"a\"; ", "");
    one_at(
        &source,
        "\"a\"",
        "error[invalid_type]: a string is not the default of a numeric parameter: no conversion applies to strings (LRM 3.4.1)",
    );
    let source = module("parameter string s = 1.0; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= 1.0", 2),
            "error[invalid_type]: a string parameter defaults to a string literal or a string parameter: no conversion applies to strings (LRM 3.4.1)"
        )
    );
    let source = module("parameter string s = t; parameter string t = \"b\"; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= t;", 2),
            "error[invalid_type]: 't' is not a string parameter declared before this one"
        )
    );
    let source = module("parameter real r = 1.0; parameter string s = r; ", "");
    assert_eq!(
        one(&source),
        format!(
            "{}: {}",
            after(&source, "= r;", 2),
            "error[invalid_type]: the string parameter 's' cannot default to the numeric parameter 'r': no conversion applies to strings (LRM 3.4.1)"
        )
    );
    let source = module("real r = \"a\"; ", "");
    one_at(
        &source,
        "\"a\"",
        "error[invalid_type]: a string is not a value in an analog expression",
    );
}

#[test]
fn strobe_takes_a_format_string() {
    let source = module("", "$strobe(1.0);");
    one_at(
        &source,
        "1.0",
        "error[invalid_type]: the format of '$strobe' is a string literal",
    );
    let source = module("", "$strobe;");
    one_at(
        &source,
        "$strobe",
        "error[invalid_type]: '$strobe' takes a format string",
    );
    // $strobe adds nothing to the graph; its arguments are read.
    let source = module(
        "",
        "begin $strobe(\"v = %g\", V(p, n)); I(p, n) <+ 1.0; end",
    );
    let tree = parse(&[], &source).unwrap();
    let models = Lowerer::new().lower(&tree).unwrap();
    assert_eq!(models[0].contributions.len(), 1);
}

#[test]
fn a_run_reports_every_diagnostic_in_source_order() {
    let source = module("", "begin x = 1.0; I(p, n) <+ y; I(q, n) <+ 2.0; end");
    assert_eq!(
        failures(&source),
        [
            format!(
                "{}: error[unknown_symbol]: 'x' is not declared",
                at(&source, "x = 1.0")
            ),
            format!(
                "{}: error[unknown_symbol]: 'y' is not declared",
                at(&source, "y;")
            ),
            format!(
                "{}: error[invalid_branch]: 'q' is not a net: the two terminals of a signal access are nets",
                at(&source, "q, n")
            ),
        ]
    );
}

#[test]
fn a_diagnostic_in_text_a_macro_brought_names_the_invocations() {
    let source = format!(
        "{ELECTRICAL}`define CUR I(p, n) <+ nope;\nmodule m(p, n); inout p, n; electrical p, n; analog begin : evaluate `CUR; end endmodule\n"
    );
    assert_eq!(
        one(&source),
        noted(&[
            &format!(
                "{}: error[unknown_symbol]: 'nope' is not declared",
                at(&source, "nope")
            ),
            &format!(
                "while expanding macro `CUR invoked at {}",
                at(&source, "`CUR")
            ),
        ])
    );
    let source = format!(
        "{ELECTRICAL}`define INNER nope\n`define OUTER `INNER * 2.0\nmodule m(p, n); inout p, n; electrical p, n; analog I(p, n) <+ `OUTER; endmodule\n"
    );
    assert_eq!(
        one(&source),
        noted(&[
            &format!(
                "{}: error[unknown_symbol]: 'nope' is not declared",
                at(&source, "nope")
            ),
            &format!(
                "while expanding macro `INNER invoked at {}",
                at(&source, "`INNER * 2.0")
            ),
            &format!(
                "expanded from macro `OUTER invoked at {}",
                at(&source, "`OUTER")
            ),
        ])
    );
    // An argument of the call is the caller's own text: it keeps its
    // position and records no invocation.
    let source = format!(
        "{ELECTRICAL}`define CUR(x) I(p, n) <+ x;\nmodule m(p, n); inout p, n; electrical p, n; analog `CUR(nope) endmodule\n"
    );
    assert_eq!(
        one(&source),
        format!(
            "{}: error[unknown_symbol]: 'nope' is not declared",
            at(&source, "nope")
        )
    );
}

#[test]
fn a_run_stops_at_one_hundred_diagnostics() {
    let statements = "I(p, n) <+ x; ".repeat(150);
    let found = failures(&module("", &format!("begin {statements}end")));
    assert_eq!(found.len(), 100);
    assert!(found
        .iter()
        .all(|d| d.contains("error[unknown_symbol]: 'x' is not declared")));
    assert_eq!(
        DiagnosticKind::ImplicitEquation.to_string(),
        "implicit_equation"
    );
}

#[test]
fn a_derivative_is_never_a_constant_expression() {
    for items in [
        "parameter real k = ddt(1.0); ",
        "parameter real k = 1.0 from [ddt(1.0):2.0]; ",
        "real k = ddt(1.0); ",
    ] {
        let source = module(items, "");
        let error = one(&source);
        assert!(error.starts_with(&at(&source, "ddt(")), "{error}");
        assert!(error.contains("must be a constant expression"), "{error}");
    }
}

#[test]
fn access_requires_only_the_requested_aspect_and_distinct_endpoints() {
    let source = format!(
        "{ELECTRICAL}discipline d; potential Voltage; enddiscipline\nmodule m(sense); input sense; d sense; real x; analog x = V(sense); endmodule\n"
    );
    let tree = parse(&[], &source).unwrap();
    Lowerer::new().lower(&tree).unwrap();
    let missing = source
        .replace("input sense", "output sense")
        .replace("x = V(sense);", "flow(sense) <+ 1;");
    assert!(one(&missing).contains("binds no flow nature"));
    let branch = module("branch (p,p) loopback; ", "I(p,n) <+ V(loopback);");
    assert!(failures(&branch)
        .iter()
        .any(|error| error.contains("same net")));
}

fn has(source: &str, text: &str) {
    let found = failures(source);
    assert!(
        found.iter().any(|error| error.contains(text)),
        "{source}: {found:#?}"
    );
}

#[test]
fn an_unsigned_or_a_zero_width_constant_is_not_read_as_a_signed_one() {
    has(
        &module("parameter real q = 32'hffff_ffff / 2; ", ""),
        "unsigned based constant",
    );
    has(&module("parameter integer q = 0'h1; ", ""), "is not zero");
}

#[test]
fn port_directions_agree_with_the_header() {
    let twice = format!(
        "{ELECTRICAL}module m(p); input p; inout p; electrical p; analog I(p) <+ 3; endmodule\n"
    );
    has(&twice, "declared twice");
    has(
        &module("output ghost; ", ""),
        "not a port of the module header",
    );
}

#[test]
fn branch_terminals_are_validated_at_the_declaration() {
    let thermal = "nature T; units = \"K\"; access = Temp; abstol = 1e-6; endnature\nnature P; units = \"W\"; access = Pwr; abstol = 1e-12; endnature\ndiscipline thermal; potential T; flow P; enddiscipline\n";
    let source = format!(
        "{thermal}{}",
        module("thermal t; branch (p, t) unused; ", "")
    );
    has(&source, "not compatible");
    has(
        &module("electrical internal; branch (<internal>) pb; ", ""),
        "is not a port",
    );
}

#[test]
fn an_access_name_means_one_thing() {
    has(
        &module("electrical V; ", "I(p,n) <+ V(p,n);"),
        "is a net or a branch here",
    );
    let source = format!(
        "nature Other; units = \"V\"; access = V; abstol = 1e-6; endnature\n{}",
        module("", "")
    );
    has(&source, "declare the same access function");
}

#[test]
fn integer_expressions_keep_literal_width_and_signedness_or_report_the_literal() {
    for (declaration, literal, reason) in [
        ("parameter integer cmp = -1 < 1'b1;", "1'b1", "unsigned"),
        (
            "parameter real wide = 64'sh0000000100000000 + 1;",
            "64'sh",
            "sized arithmetic",
        ),
        (
            "parameter real wide = 129'sh1;",
            "129'sh",
            "wider than 128 bits",
        ),
        (
            "parameter integer cmp = (4'sh7 + 4'sh1) < 4'sh0;",
            "4'sh7",
            "sized arithmetic",
        ),
        ("parameter mask = 4'hf;", "4'hf", "unsigned"),
        (
            "parameter real wide = 4294967296 + 1;",
            "4294967296",
            "32-bit",
        ),
        ("parameter wide = 2147483648;", "2147483648", "32-bit"),
    ] {
        let source = module(declaration, "");
        let error = one(&source);
        assert!(
            error.starts_with(&format!("{}: error[invalid_type]", at(&source, literal))),
            "{error}"
        );
        assert!(error.contains(reason), "{error}");
    }
    let too_large = "9".repeat(309);
    let source = module(&format!("parameter real wide = {too_large};"), "");
    one_at(
        &source,
        &too_large,
        "error[invalid_type]: decimal integer is outside the finite real range",
    );
}

#[test]
fn a_branch_cannot_access_an_aspect_that_only_one_terminal_binds() {
    for (aspect, binding, function) in [
        ("flow", "potential Voltage", "I"),
        ("potential", "flow Current", "V"),
    ] {
        for terminals in ["p,s", "s,p"] {
            for access in [
                format!("{function}({terminals})"),
                format!("{function}(b)"),
                format!("{aspect}({terminals})"),
                format!("{aspect}(b)"),
            ] {
                let source = format!(
                    "{ELECTRICAL}discipline sig; {binding}; enddiscipline
                     module m(p,s); inout p; output s; electrical p; sig s;
                     branch ({terminals}) b; analog {access} <+ 1.0; endmodule"
                );
                let error = one(&source);
                assert!(error.starts_with(&at(&source, &access)), "{error}");
                assert!(error.contains("between disciplines"), "{error}");
                assert!(
                    error.contains(&format!("no {aspect} nature"))
                        || error.contains(&format!("none for the {aspect}")),
                    "{error}"
                );
            }
        }
    }
}

#[test]
fn thermal_voltage_is_an_environment_function_in_constant_expressions() {
    for (declaration, context) in [
        ("parameter real x = $vt(300);", "a parameter default"),
        ("parameter real x = 0.0 exclude $vt(300);", "a range bound"),
        (
            "parameter real x = 1.0 from [$vt(300):2.0];",
            "a range bound",
        ),
        ("real x = $vt;", "a module-level initialiser"),
    ] {
        let source = module(declaration, "");
        one_at(
            &source,
            "$vt",
            &CONSTANT
                .replacen("{}", context, 1)
                .replacen("{}", "$vt is not one", 1),
        );
    }
}

#[test]
fn a_named_block_declaration_requires_a_constant_initialiser() {
    let source = module("", "begin : b real g = V(p,n); I(p,n) <+ g; end");
    one_at(
        &source,
        "V(p,n)",
        &CONSTANT.replacen("{}", "a block initialiser", 1).replacen(
            "{}",
            "it cannot read a signal",
            1,
        ),
    );
}

#[test]
fn numeric_range_syntax_is_invalid_on_string_parameters() {
    for range in ["exclude 1", "from [0:2]", "exclude (0:2)"] {
        let source = module(&format!("parameter string ptype = \"NMOS\" {range};"), "");
        one_at(&source, range, "error[invalid_declaration]: a string parameter cannot have a numeric range (LRM 3.4.2)");
    }
}

#[test]
fn compatible_units_do_not_alias_access_functions_or_disciplines() {
    let header = "nature A; units = \"V\"; access = va; abstol = 1e-6; endnature
                  nature B; units = \"V\"; access = vb; abstol = 1e-6; endnature
                  discipline da; potential A; enddiscipline
                  discipline db; potential B; enddiscipline
                  module m(p,n); input p,n; da p; db n; branch (p,n) b; real v;";
    for (probe, reason) in [
        ("va(p,n)", "neither an access function"),
        ("vb(n,p)", "neither an access function"),
        ("va(b)", "neither an access function"),
        ("potential(p,n)", "requires the same discipline"),
    ] {
        let source = format!("{header} analog v = {probe}; endmodule");
        let error = one(&source);
        assert!(error.starts_with(&at(&source, probe)), "{error}");
        assert!(error.contains(reason), "{error}");
    }
    let different_units = header.replace("B; units = \"V\"", "B; units = \"mV\"");
    has(&format!("{different_units} endmodule"), "not compatible");
}

#[test]
fn a_named_branch_needs_a_shared_aspect_even_when_unused() {
    let source = format!(
        "{ELECTRICAL}
        discipline volt; potential Voltage; enddiscipline
        discipline amp; flow Current; enddiscipline
        module m(p,n); input p; output n; volt p; amp n; branch (p,n) b; endmodule"
    );
    one_at(&source, "branch (p,n)", "error[invalid_branch]: the branch terminals share neither a potential nor a flow nature (LRM 3.12)");
}

#[test]
fn a_read_of_a_written_variable_requires_an_assignment_on_every_path() {
    for (items, analog) in [
        (
            "",
            "begin : sample real held = 0.0; if (V(p,n)>1.0) held=2.0; I(p,n)<+held; end",
        ),
        ("real held = 0.0;", "begin I(p,n)<+held; held=2.0; end"),
        (
            "",
            "begin : sample integer held; held = held + 1; I(p,n)<+held; end",
        ),
    ] {
        let source = module(items, analog);
        let error = one(&source);
        let read = if analog.contains("= held") {
            after(&source, "= held +", 2)
        } else {
            after(&source, "<+held", 2)
        };
        assert_eq!(
            error,
            format!("{read}: error[unsupported_operation]: 'held' may read a value retained from a previous analog evaluation (LRM 3.2, 5.3.2)")
        );
    }
}

#[test]
fn port_directions_are_required_and_signal_flow_ports_are_unidirectional() {
    let source = format!("{ELECTRICAL}module m(p,n); inout p; electrical p,n; endmodule");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[invalid_declaration]: the port 'n' needs a direction (LRM 6.5.2.2)",
            after(&source, "m(p,n)", 4)
        )
    );
    for binding in ["flow Current", "potential Voltage"] {
        let source = format!(
            "{ELECTRICAL}discipline sig; {binding}; enddiscipline
             module m(p); inout p; sig p; endmodule"
        );
        assert_eq!(
            one(&source),
            format!(
                "{}: error[invalid_declaration]: the signal-flow port 'p' must be input or output (LRM 1.3.4)",
                after(&source, "m(p)", 2)
            )
        );
    }
}

#[test]
fn base_natures_require_units_and_abstol_even_when_unused() {
    for (present, missing) in [("abstol = 1e-6;", "units"), ("units = \"V\";", "abstol")] {
        let source = format!("nature Test; access = V; {present} endnature");
        one_at(
            &source,
            "Test",
            &format!("error[invalid_declaration]: the base nature 'Test' must declare {missing} (LRM 3.6.1.2)"),
        );
    }
}

#[test]
fn discipline_domains_cannot_repeat_or_bind_discrete_natures() {
    let source = "discipline d; domain continuous; domain discrete; enddiscipline";
    one_at(
        source,
        "domain discrete",
        "error[invalid_declaration]: the discipline 'd' declares its domain more than once",
    );
    for binding in ["potential Voltage", "flow Current"] {
        let source = format!("{ELECTRICAL}discipline d; {binding}; domain discrete; enddiscipline");
        assert_eq!(
            one(&source),
            format!(
                "{}: error[invalid_declaration]: the discrete discipline 'd' cannot bind natures (LRM 3.6.2.2)",
                at_nth(&source, binding, 1)
            )
        );
    }
}

#[test]
fn named_blocks_are_names_of_their_scope() {
    for analog in [
        "begin begin : value real q; end begin : value real q; end end",
        "begin begin : value end begin begin : value end end end",
        "begin : top if (0) begin : value end else begin : value end end",
        "begin : top real value; begin : value end end",
    ] {
        let source = module("", analog);
        let found = failures(&source);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("is declared twice in one scope"),
            "{found:#?}"
        );
    }
    for source in [
        module("", "begin : V I(p, n) <+ V(p, n); end"),
        module("", "I(p, n) <+ V(p, n); analog begin : V end"),
    ] {
        let found = failures(&source);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("'V' is a named block here"), "{found:#?}");
    }
}

/// A tolerance follows the arity and operand types of any constant
/// expression, in a nature and in a discipline override alike.
#[test]
fn tolerances_follow_the_rules_of_constant_expressions() {
    for (value, needle, expected) in [
        (
            "sqrt()",
            "sqrt",
            "error[invalid_type]: sqrt takes 1 argument, 0 given",
        ),
        (
            "1.0 + pow(2.0)",
            "pow",
            "error[invalid_type]: pow takes 2 arguments, 1 given",
        ),
        (
            "~1.5",
            "~",
            "error[invalid_type]: the operator '~' needs an integer operand (LRM Table 4-2)",
        ),
        (
            "abs(x)",
            "x)",
            "error[unknown_symbol]: 'x' is not declared: abstol is a constant outside every module (LRM 3.6.1.2)",
        ),
        (
            "$vt",
            "$vt",
            "error[invalid_declaration]: abstol must be a constant expression: $vt is not one (LRM 3.4)",
        ),
        (
            "1 % 0",
            "1 % 0",
            "error[invalid_declaration]: abstol cannot be evaluated: this operation divides an integer by zero",
        ),
        (
            "sqrt(-1.0)",
            "sqrt",
            "error[invalid_declaration]: abstol cannot be evaluated: this operation takes an argument outside its domain",
        ),
    ] {
        let source = format!("nature T; units = \"V\"; access = T; abstol = {value}; endnature");
        one_at(&source, needle, expected);
        let source = format!(
            "{ELECTRICAL}discipline d; potential Voltage; potential.abstol = {value}; enddiscipline"
        );
        one_at(&source, needle, expected);
    }
}

#[test]
fn nature_and_discipline_operands_are_validated() {
    let base = "nature T; units = \"V\"; access = T; ";
    for (attributes, needle, expected) in [
        (
            "abstol = 1e-6; ddt_nature = Missing;",
            "Missing",
            "error[unknown_symbol]: the nature 'Missing' is not declared",
        ),
        (
            "abstol = 1e-6; idt_nature = 1;",
            "idt_nature",
            "error[invalid_declaration]: idt_nature must name a nature (LRM 3.6.1.2)",
        ),
        (
            "abstol = \"oops\";",
            "abstol",
            "error[invalid_declaration]: abstol must be a numeric constant expression (LRM 3.6.1.2)",
        ),
    ] {
        one_at(&format!("{base}{attributes} endnature"), needle, expected);
    }
    for (attribute, needle, expected) in [
        (
            "flow.abstol = 1.0;",
            "flow.abstol",
            "error[invalid_declaration]: the discipline 'd' overrides an attribute of its flow, which binds no nature (LRM 3.6.2.5)",
        ),
        (
            "potential.abstol = \"oops\";",
            "potential.abstol",
            "error[invalid_declaration]: abstol must be a numeric constant expression (LRM 3.6.1.2)",
        ),
        (
            "potential.ddt_nature = Missing;",
            "Missing",
            "error[unknown_symbol]: the nature 'Missing' is not declared",
        ),
    ] {
        let source =
            format!("{ELECTRICAL}discipline d; potential Voltage; {attribute} enddiscipline");
        one_at(&source, needle, expected);
    }
}

#[test]
fn nature_user_attributes_use_constant_expression_rules() {
    for (expression, token, expected) in [
        (
            "ddt(1.0)",
            "ddt",
            "error[invalid_declaration]: a nature attribute must be a constant expression: ddt is an analog operator (LRM 3.4)",
        ),
        (
            "sqrt()",
            "sqrt",
            "error[invalid_type]: sqrt takes 1 argument, 0 given",
        ),
    ] {
        let source = format!("nature T; units = \"V\"; access = T; abstol = 1e-6; maxval = {expression}; endnature");
        one_at(&source, token, expected);
    }
}

#[test]
fn disciplines_can_only_override_allowed_nature_attributes() {
    for (attribute, value) in [("units", "7"), ("access", "W"), ("maxval", "7")] {
        let source = format!("{ELECTRICAL}discipline d; potential Voltage; potential.{attribute} = {value}; enddiscipline");
        one_at(
            &source,
            &format!("potential.{attribute}"),
            &format!("error[invalid_declaration]: a discipline cannot override '{attribute}' (LRM 3.6.2.5)"),
        );
    }
}

#[test]
fn related_nature_overrides_must_share_the_inherited_base() {
    for (declaration, attribute) in [
        ("nature Derived : Voltage; ddt_nature = Current; endnature", "ddt_nature"),
        ("nature Intermediate : Voltage; endnature\nnature Derived : Intermediate; idt_nature = Current; endnature", "idt_nature"),
        ("discipline d; potential Voltage; enddiscipline\nnature Derived : d.potential; ddt_nature = Current; endnature", "ddt_nature"),
        ("discipline d; potential Voltage; potential.idt_nature = Current; enddiscipline", "idt_nature"),
    ] {
        let source = format!("{declaration}\n{ELECTRICAL}");
        assert_eq!(one(&source), format!(
            "{}: error[invalid_declaration]: '{attribute}' must name a nature with the same base as the inherited '{attribute}' (LRM 3.6.1.2)",
            after(&source, &format!("{attribute} = Current"), attribute.len() + 3)
        ));
    }
}

#[test]
fn a_discrete_port_outside_every_branch_is_diagnosed() {
    let source = format!(
        "{ELECTRICAL}discipline sampled; domain discrete; enddiscipline\nmodule m(p, n, clk); inout p, n; input clk; electrical p, n; sampled clk; analog I(p, n) <+ V(p, n); endmodule\n"
    );
    one_at(
        &source,
        "clk; analog",
        "error[unsupported_operation]: the net 'clk' is of the discrete discipline 'sampled': an analog signal needs a continuous discipline",
    );
}

#[test]
fn a_conditional_does_not_mix_a_truth_value_with_an_integer() {
    const MIXED: &str = "error[unsupported_operation]: one arm of '?:' is a comparison or logical result and the other an integer: convert the first through an integer variable or parameter";
    let declarations = "parameter integer b = 1, c = 2; ";
    for expression in [
        "(b < c) ? -1 : (b < c)",
        "b ? !c : c",
        "b ? 2 : (b && c)",
        "b ? (c ? b == c : b > c) : -1",
    ] {
        let source = module(
            &format!("{declarations}parameter real gain = {expression}; "),
            "I(p, n) <+ gain;",
        );
        one_at(&source, expression, MIXED);
        let source = module(declarations, &format!("I(p, n) <+ {expression};"));
        one_at(&source, expression, MIXED);
    }
}

#[test]
fn attribute_values_are_constants_and_standard_ones_are_strings() {
    let parameter = |attribute: &str| {
        module(
            &format!("(* {attribute} *) parameter real r = 1.0; "),
            "I(p, n) <+ V(p, n) / r;",
        )
    };
    for (attribute, needle, name) in [
        ("desc = V(p, n)", "V(p, n) *)", "desc"),
        ("units = 7", "7 *)", "units"),
        ("desc", "desc", "desc"),
    ] {
        one_at(
            &parameter(attribute),
            needle,
            &format!("error[invalid_type]: the attribute '{name}' needs a string (LRM 2.9.2)"),
        );
    }
    one_at(
        &parameter("scale = 1 / 0"),
        "1 / 0",
        "error[invalid_declaration]: the value of the attribute 'scale' cannot be evaluated",
    );
    assert_eq!(failures(&parameter("scale = V(p, n)")).len(), 1);
    // The same rule holds wherever a declaration or statement has one.
    for source in [
        module("(* units = 7 *) real x; ", ""),
        module("(* units = 7 *) branch (p, n) res; ", ""),
        module("", "(* units = 7 *) I(p, n) <+ 1.0;"),
    ] {
        one_at(
            &source,
            "7 *)",
            "error[invalid_type]: the attribute 'units' needs a string (LRM 2.9.2)",
        );
    }
}

#[test]
fn a_truth_value_keeps_its_kind_through_plus_equality_and_complement() {
    let declarations = "parameter integer b = 1, c = 2; ";
    let fails = |expression: &str, needle: &str, start: &str| {
        let source = module(declarations, &format!("I(p, n) <+ {expression};"));
        let got = one(&source);
        let expected = format!(
            "{}: error[unsupported_operation]: {start}",
            at(&source, needle)
        );
        assert!(got.starts_with(&expected), "{got}");
    };
    fails("b ? -1 : +(b < c)", "b ? -1", "one arm of '?:'");
    fails("(b < c) == -1", "(b < c) ==", "one operand of '=='");
    fails("-1 != +(b < c)", "-1 !=", "one operand of '!='");
    fails("~(b < c) + 0", "~(b", "'~' of a comparison");

    // The mixes that the reference compiler reads as integers still lower.
    for expression in [
        "b ? -1 : (b < c) + 0",
        "(b < c) == 1",
        "(b == 1) == (c == 2)",
        "(b < c) == -1.0",
        "(b < c) > -1",
        "~((b < c) + 0)",
    ] {
        let source = module(declarations, &format!("I(p, n) <+ {expression};"));
        lowers(&source);
    }
}

#[test]
fn a_net_attribute_sees_the_parameters_declared_before_it() {
    let source = |items: &str| {
        format!("{ELECTRICAL}module m(p, n); {items} analog I(p, n) <+ V(p, n); endmodule\n")
    };
    for items in [
        "parameter real scale = 2; inout p, n; (* factor = scale *) electrical p, n;",
        "parameter real scale = 2; (* factor = scale *) inout p, n; electrical p, n;",
    ] {
        lowers(&source(items));
    }
    let later =
        source("inout p, n; (* factor = scale *) electrical p, n; parameter real scale = 2;");
    assert!(one(&later).contains("error[unknown_symbol]"));
}

#[test]
fn a_port_is_listed_once_in_the_module_header() {
    let source = format!(
        "{ELECTRICAL}module m(p, p, n); inout p, n; electrical p, n; analog I(p, n) <+ V(p, n); endmodule\n"
    );
    one_at(
        &source,
        "p, n); inout",
        "error[duplicate_symbol]: the port 'p' is listed twice",
    );
}

#[test]
fn a_refused_attribute_leaves_no_branch_or_temperature_behind() {
    for value in ["V(p, n)", "$temperature + 1 / 0"] {
        let source = module(
            &format!("(* scale = {value} *) real x; "),
            "I(p, n) <+ V(p, n) * $temperature;",
        );
        assert_eq!(failures(&source).len(), 1, "{value}");
    }
}
