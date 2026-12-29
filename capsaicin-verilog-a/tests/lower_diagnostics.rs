//! Every diagnostic the lowering stage issues, with the text it prints: a
//! file, a line, a column, a kind and a message that says what to change,
//! and, for text a macro brought to the stream, the notes that name the
//! invocations. The inputs are short and written here; the tree is in
//! memory. Each position is found in the input's own text, at the token
//! the diagnostic points to.

mod common;

use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::lower::Potential;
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

const PROBE: &str = "error[implicit_equation]: a flow such as I(a, b) cannot be read in an expression: nothing contributes to the branch anywhere in the module, so it is a probe whose flow the circuit determines, and that needs an implicit equation";
const VARYING_COLLAPSE: &str = "error[implicit_equation]: a contribution to the potential {target} is zero under a condition that can change during the simulation: a collapse must be decided when the instance binds";
const GROUNDED: &str = "error[implicit_equation]: a contribution to the potential {target} is zero: grounding a net is not supported, as a block has no terminal for the ground";
const SWITCHED: &str = "error[implicit_equation]: the branch changes between a potential and a flow source under a condition that can change during the simulation: the switch must be decided when the instance binds";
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
        ("idt(V(p, n))", "idt"),
    ] {
        let source = module("", &format!("I(p, n) <+ {call};"));
        one_at(
            &source,
            call,
            &format!("error[unsupported_operation]: '{name}' is not supported: the lowering reads the mathematical functions of LRM 4.3 and ddt"),
        );
    }
    let source = module("", "$display(\"%g\", 1.0);");
    one_at(
        &source,
        "$display",
        "error[unsupported_operation]: the system task '$display' is not supported",
    );
    // The severity tasks of the LRM that the models do not use stay
    // unsupported: $info.
    let source = module("", "$info(\"m\");");
    one_at(
        &source,
        "$info",
        "error[unsupported_operation]: the system task '$info' is not supported",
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
fn a_voltage_read_before_other_contributions_keeps_its_branch_identity() {
    let statements = "r = V(c, d); I(a, b) <+ r; I(p, n) <+ I(c, d);";
    let items = "electrical a, b, c, d; real r; ";
    let source = module(items, &format!("begin {statements} end"));
    one_at(&source, "I(c, d)", PROBE);
    // A contribution to the potential in the other direction makes the
    // same branch a source, whose flow can be read.
    lowers(&module(
        items,
        &format!("begin {statements} V(d, c) <+ 0.0; end"),
    ));
}

#[test]
fn parallel_named_and_unnamed_branches_remain_distinct_probes() {
    for (probe, source) in [
        ("I(sense)", "I(p)"),
        ("I(p)", "I(sense)"),
        ("I(par)", "I(sense)"),
    ] {
        let source = module(
            "branch (p) sense, par; ",
            &format!("begin I(p, n) <+ {probe}; {source} <+ 1.0; end"),
        );
        one_at(&source, probe, PROBE);
    }
}

#[test]
fn a_current_probe_needs_an_implicit_equation() {
    let source = module("real x; ", "x = I(p, n);");
    one_at(&source, "I(p, n);", PROBE);
    let source = module("real x; ", "x = flow(p, n);");
    one_at(&source, "flow(p, n)", PROBE);
    let source = module("branch (p, n) b; real x; ", "x = I(b);");
    one_at(&source, "I(b)", PROBE);
    // A probe inside a macro keeps its invocation notes.
    let source = format!(
        "{ELECTRICAL}`define READ x = I(p, n);\nmodule m(p, n); inout p, n; electrical p, n; real x; analog begin `READ end endmodule\n"
    );
    assert_eq!(
        one(&source),
        noted(&[
            &format!("{}: {PROBE}", at(&source, "I(p, n);")),
            &format!(
                "while expanding macro `READ invoked at {}",
                at(&source, "`READ ")
            ),
        ])
    );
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
fn the_simulation_control_tasks_take_their_argument_forms() {
    // `$finish [ ( n ) ]`, `$stop [ ( n ) ]` and `$fatal [ ( n [ , message ] ) ]`
    // (LRM 9.7.1 to 9.7.3); `$warning` and `$error` an optional message.
    for statement in [
        "$warning;",
        "$error;",
        "$fatal;",
        "$finish;",
        "$stop;",
        "$finish(1);",
        "$stop(0);",
        "$fatal(2, \"m\");",
        "$fatal(1, \"v = %g\", V(p, n));",
        "$warning(\"m\");",
        "$error(\"v = %g\", V(p, n));",
    ] {
        lowers(&module("", statement));
    }
    // A name in an argument is resolved, whatever the form.
    let source = module("", "$warning(\"m\", nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    let source = module("", "$fatal(1, \"m\", nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    let source = module("", "$finish(nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    // The number of $finish, $stop and $fatal, and the format of a message.
    for task in ["$finish", "$stop"] {
        let source = module("", &format!("{task}(1, 2);"));
        one_at(
            &source,
            task,
            &format!("error[invalid_type]: '{task}' takes at most one argument, a number, 2 given"),
        );
        let source = module("", &format!("{task}(\"m\");"));
        one_at(
            &source,
            "\"m\"",
            &format!("error[invalid_type]: the argument of '{task}' is a number, as {task}(1)"),
        );
    }
    let source = module("", "$fatal(\"m\");");
    one_at(
        &source,
        "\"m\"",
        "error[invalid_type]: the argument of '$fatal' is a number, as $fatal(1)",
    );
    let source = module("", "$fatal(1, 2.0);");
    one_at(
        &source,
        "2.0",
        "error[invalid_type]: the format of '$fatal' is a string literal",
    );
    for task in ["$warning", "$error"] {
        let source = module("", &format!("{task}(1.0);"));
        one_at(
            &source,
            "1.0",
            &format!("error[invalid_type]: the format of '{task}' is a string literal"),
        );
    }
}

#[test]
fn port_connected_takes_one_port_of_the_module() {
    const IDENTIFIER: &str = "error[invalid_type]: the argument of $port_connected is a port identifier, as $port_connected(dt) (LRM 9.19)";
    const NOT_A_PORT: &str =
        "error[invalid_type]: '{}' is not a port: $port_connected takes a port identifier (LRM 9.19)";
    // A port of the module is an input of the graph, in a condition or in
    // an expression, and the form R3_CMC writes, an `if` over an empty
    // statement, lowers.
    for analog in [
        "I(p, n) <+ $port_connected(p);",
        "begin if ($port_connected(n)); I(p, n) <+ 1.0; end",
    ] {
        lowers(&module("", analog));
    }
    lowers(&format!(
        "{ELECTRICAL}module r3(a, b, dt); inout a, b, dt; electrical a, b, dt; analog begin if ($port_connected(dt)); I(a, b) <+ 1.0; end endmodule\n"
    ));
    // The argument names a port: not an internal net, an unknown name, a
    // variable, or an expression.
    let source = module("electrical q; ", "I(p, n) <+ $port_connected(q);");
    one_at(
        &source,
        "q)",
        "error[invalid_type]: 'q' is a net of the module, and $port_connected names a port (LRM 9.19)",
    );
    let source = module("", "I(p, n) <+ $port_connected(nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    let source = module("real v; ", "I(p, n) <+ $port_connected(v);");
    one_at(&source, "v)", &NOT_A_PORT.replace("{}", "v"));
    let source = module("parameter real r = 1.0; ", "I(p, n) <+ $port_connected(r);");
    one_at(&source, "r)", &NOT_A_PORT.replace("{}", "r"));
    for argument in ["p + 1.0", "1.0", "\"p\""] {
        let source = module("", &format!("I(p, n) <+ $port_connected({argument});"));
        assert_eq!(
            one(&source),
            format!("{}: {IDENTIFIER}", after(&source, "$port_connected(", 16)),
            "{argument}"
        );
    }
    // One argument.
    for (arguments, count) in [("", "0"), ("p, n", "2")] {
        let source = module("", &format!("I(p, n) <+ $port_connected({arguments});"));
        one_at(
            &source,
            "$port_connected(",
            &format!(
                "error[invalid_type]: $port_connected takes 1 argument, a port, {count} given (LRM 9.19)"
            ),
        );
    }
    // The value is fixed at elaboration, not at declaration, so it is not
    // a constant expression (LRM 3.4, 9.19).
    let source = module(
        "parameter real r = 1.0; parameter real q = $port_connected(p) ? 1.0 : 2.0; ",
        "",
    );
    one_at(
        &source,
        "$port_connected(",
        "error[invalid_declaration]: a parameter default must be a constant expression: $port_connected is not one (LRM 3.4)",
    );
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
    let source = module("parameter integer cmp = (4'sh7 + 4'sh1) < 4'sh0;", "");
    assert_eq!(failures(&source), ["4'sh7", "4'sh1", "4'sh0"].map(|literal| format!(
        "{}: error[invalid_type]: a 4-bit signed based constant in an expression needs sized arithmetic, which is not supported",
        at(&source, literal)
    )));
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

#[test]
fn an_alias_names_a_parameter_of_the_module() {
    // A name no declaration binds.
    let source = module("parameter real x = 1.0; aliasparam a = nope; ", "");
    one_at(
        &source,
        "nope;",
        "error[unknown_symbol]: 'nope' is not declared: an alias names a parameter of the module (LRM 3.4.7)",
    );
    // A net, a variable or a branch is not a parameter, nor is another alias.
    for (items, target, what) in [
        ("aliasparam a = p; ", "p", "'p' is not a parameter"),
        ("real v; aliasparam a = v; ", "v", "'v' is not a parameter"),
        (
            "branch (p, n) b; aliasparam a = b; ",
            "b",
            "'b' is not a parameter",
        ),
        (
            "parameter real x = 1.0; aliasparam a = x; aliasparam c = a; ",
            "a",
            "'a' is an alias, not a parameter",
        ),
    ] {
        let source = module(items, "");
        let found = one(&source);
        assert_eq!(
            found,
            format!(
                "{}: error[invalid_declaration]: {what}: an alias names a parameter of the module (LRM 3.4.7)",
                after(&source, &format!("= {target};"), 2)
            ),
            "{items}"
        );
    }
    // A hierarchical parameter system function is a legal target: the alias
    // of $mfactor names the multiplier of the instance and lowers; the
    // geometrical ones are not lowered; any other system function is not a
    // legal one (LRM 9.18).
    lowers(&module(
        "aliasparam m = $mfactor; ",
        "I(p, n) <+ V(p, n) / $mfactor;",
    ));
    let source = module("aliasparam x = $xposition; ", "");
    one_at(
        &source,
        "$xposition;",
        "error[unsupported_operation]: the alias 'x' of the hierarchical parameter system function '$xposition' is not lowered: the value of that function is not an input of the graph (LRM 3.4.7, 9.18)",
    );
    let source = module("aliasparam v = $vt; ", "");
    one_at(
        &source,
        "$vt;",
        "error[invalid_declaration]: '$vt' is not a hierarchical parameter system function: an alias names a parameter, or one of $mfactor, $xposition, $yposition, $angle, $hflip and $vflip (LRM 3.4.7, 9.18)",
    );
}

#[test]
fn an_alias_clashes_with_any_other_name_of_the_module() {
    // The alias comes second.
    let source = module(
        "parameter real x = 1.0; aliasparam x = y; parameter real y = 2.0; ",
        "",
    );
    assert_eq!(
        one(&source),
        format!(
            "{}: error[duplicate_symbol]: 'x' is already declared, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
            after(&source, "aliasparam x", 11)
        )
    );
    // The alias comes first: a parameter, a net or another alias of the
    // same name is the duplicate, whoever is declared later.
    for (items, needle, nth, skip, message) in [
        (
            "parameter real y = 2.0; aliasparam x = y; parameter real x = 1.0; ",
            "parameter real x",
            0,
            15,
            "'x' is an alias, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
        ),
        (
            "parameter real y = 2.0; aliasparam p = y; ",
            "aliasparam p",
            0,
            11,
            "'p' is already declared, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
        ),
        (
            "parameter real y = 2.0; aliasparam x = y; real x; ",
            "real x;",
            0,
            5,
            "'x' is an alias, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
        ),
        (
            "parameter real y = 2.0; aliasparam x = y; aliasparam x = y; ",
            "aliasparam x",
            1,
            11,
            "'x' is already declared, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
        ),
    ] {
        let source = module(items, "");
        assert_eq!(
            one(&source),
            format!(
                "{}: error[duplicate_symbol]: {message}",
                after_nth(&source, needle, nth, skip)
            ),
            "{items}"
        );
    }
}

#[test]
fn an_alias_is_not_a_value_in_the_equations() {
    let items = "parameter real y = 1.0; aliasparam x = y; ";
    let source = module(items, "I(p, n) <+ x;");
    one_at(
        &source,
        "x;",
        "error[invalid_type]: 'x' is an alias of the parameter 'y': the equations of a module name a parameter by its original name, not by its alias (LRM 3.4.7)",
    );
    let source = module(items, "x = 1.0;");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[invalid_type]: 'x' is an alias of the parameter 'y', and an alias cannot be assigned (LRM 3.4.7)",
            at_nth(&source, "x =", 1)
        )
    );
    // An alias hides an access function of the same name, as a parameter does.
    let source = module("parameter real y = 1.0; aliasparam V = y; ", "V(p) <+ 1.0;");
    one_at(
        &source,
        "V(p)",
        "error[unknown_symbol]: 'V' is an alias here, so it is not an access function or a supported function",
    );
    let source = module(items, "V(x) <+ 1.0;");
    one_at(
        &source,
        "x)",
        "error[invalid_branch]: 'x' is not a net or a branch",
    );
    // An alias whose target is unknown names no parameter in the message.
    let source = module("aliasparam x = nope; ", "I(p, n) <+ x;");
    assert_eq!(
        failures(&source),
        [
            format!(
                "{}: error[unknown_symbol]: 'nope' is not declared: an alias names a parameter of the module (LRM 3.4.7)",
                at(&source, "nope;")
            ),
            format!(
                "{}: error[invalid_type]: 'x' is an alias: the equations of a module name a parameter by its original name, not by its alias (LRM 3.4.7)",
                at(&source, "x;")
            ),
        ]
    );
}

const POSITION: &str =
    "error[unsupported_operation]: the system function '$xposition' is not supported";
const DDX_FLOW: &str = "error[unsupported_operation]: ddx with respect to the branch flow {} is not supported: a flow is not an input of the graph, so there is no derivative with respect to one; differentiate with respect to the potential of a net, as V(a) (LRM 4.5.6)";
const DDX_PROBE: &str =
    "error[invalid_type]: the second argument of ddx must be a scalar node potential or a branch flow, such as V(a) or I(a, b) (LRM 4.5.6)";
const DDX_REMAINDER: &str = "error[unsupported_operation]: the real remainder '%' has no derivative inside ddx: at a wrap it is not a chain-rule expression, which is all a symbolic derivative carries";

#[test]
fn param_given_takes_one_parameter_of_the_module() {
    const IDENTIFIER: &str = "error[invalid_type]: the argument of $param_given is a parameter identifier, as $param_given(r) (LRM 9.19)";
    const NOT_A_PARAMETER: &str =
        "error[invalid_type]: '{}' is not a parameter: $param_given takes a parameter identifier (LRM 9.19)";
    const NOT_CONSTANT: &str =
        "error[invalid_declaration]: a parameter default must be a constant expression: $param_given is not one (LRM 3.4)";
    let items = "parameter real r = 1.0; localparam real l = 2.0; parameter string s = \"a\"; ";
    // Any parameter of the module, a localparam or a string one included,
    // is an input of the graph and lowers.
    for parameter in ["r", "l", "s"] {
        lowers(&module(
            items,
            &format!("I(p, n) <+ $param_given({parameter});"),
        ));
    }
    // The argument names a parameter: not a net, an unknown name, a
    // variable, or an expression.
    let source = module("", "I(p, n) <+ $param_given(p);");
    one_at(&source, "p);", &NOT_A_PARAMETER.replace("{}", "p"));
    let source = module("", "I(p, n) <+ $param_given(nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    let source = module("real v; ", "I(p, n) <+ $param_given(v);");
    one_at(&source, "v)", &NOT_A_PARAMETER.replace("{}", "v"));
    for argument in ["r + 1.0", "1.0"] {
        let source = module(
            "parameter real r = 1.0; ",
            &format!("I(p, n) <+ $param_given({argument});"),
        );
        assert_eq!(
            one(&source),
            format!("{}: {IDENTIFIER}", after(&source, "$param_given(", 13)),
            "{argument}"
        );
    }
    // The alias is not the parameter.
    let source = module(
        "parameter real r = 1.0; aliasparam t = r; ",
        "I(p, n) <+ $param_given(t);",
    );
    one_at(
        &source,
        "t)",
        "error[invalid_type]: 't' is an alias of the parameter 'r', and $param_given names the parameter itself (LRM 9.19)",
    );
    // Nor is a parameter that is private to a named block.
    let source = module(
        "",
        "begin : b parameter real q = 1.0; I(p, n) <+ $param_given(q); end",
    );
    one_at(
        &source,
        "q)",
        "error[invalid_type]: 'q' is a parameter of a named block, and $param_given names a parameter of the module (LRM 9.19)",
    );
    // One argument.
    for (arguments, count) in [("", "0"), ("r, r", "2")] {
        let source = module(
            "parameter real r = 1.0; ",
            &format!("I(p, n) <+ $param_given({arguments});"),
        );
        one_at(
            &source,
            "$param_given(",
            &format!(
                "error[invalid_type]: $param_given takes 1 argument, a parameter, {count} given"
            ),
        );
    }
    // A parameter default is a constant expression, which this is not
    // (LRM 3.4), as the value is fixed at elaboration, not at declaration.
    let source = module(
        "parameter real r = 1.0; parameter real q = $param_given(r) ? 1.0 : 2.0; ",
        "",
    );
    one_at(&source, "$param_given(", NOT_CONSTANT);
}

#[test]
fn mfactor_takes_no_argument_and_is_the_multiplier_of_the_instance() {
    // The simulator scales every contribution by the multiplier itself
    // (LRM 6.3.6); a model that scales again, as the LRM's badres does, is
    // not refused.
    lowers(&module("", "I(p, n) <+ V(p, n) * $mfactor;"));
    lowers(&module("", "if ($mfactor > 1.0) I(p, n) <+ 1.0;"));
    let source = module("", "I(p, n) <+ $mfactor(2);");
    one_at(
        &source,
        "$mfactor(",
        "error[invalid_type]: $mfactor takes no argument, 1 given",
    );
    // A parameter default is a constant expression (LRM 3.4).
    let source = module("parameter k = ($mfactor > 0) ? 1 : 2; ", "");
    one_at(
        &source,
        "$mfactor",
        "error[invalid_declaration]: a parameter default must be a constant expression: $mfactor is not one (LRM 3.4)",
    );
}

#[test]
fn simparam_takes_a_string_and_a_number() {
    let items = "parameter real r = 1.0; parameter string s = \"gmin\"; ";
    // A string literal or a string parameter, with a fallback or without.
    for (call, _) in [
        ("$simparam(\"gmin\", 1e-12)", ""),
        ("$simparam(\"gmin\")", ""),
        ("$simparam(s, r)", ""),
        ("$simparam(s)", ""),
    ] {
        lowers(&module(items, &format!("I(p, n) <+ {call};")));
    }
    // The name is a string.
    for argument in ["1.0", "r"] {
        let source = module(items, &format!("I(p, n) <+ $simparam({argument});"));
        assert_eq!(
            one(&source),
            format!(
                "{}: error[invalid_type]: the first argument of $simparam is a string, as $simparam(\"gmin\", 1e-12) (LRM 9.15)",
                after(&source, "$simparam(", 10)
            ),
            "{argument}"
        );
    }
    // The fallback is a number, and its names resolve.
    let source = module(items, "I(p, n) <+ $simparam(\"gmin\", s);");
    one_at(
        &source,
        "s);",
        "error[invalid_type]: the string parameter 's' has no numeric value",
    );
    let source = module(items, "I(p, n) <+ $simparam(\"gmin\", nope);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    // One or two arguments.
    for (arguments, count) in [("", "0"), ("\"gmin\", 1.0, 2.0", "3")] {
        let source = module(items, &format!("I(p, n) <+ $simparam({arguments});"));
        one_at(
            &source,
            "$simparam(",
            &format!("error[invalid_type]: $simparam takes a parameter name and an optional fallback: 1 or 2 arguments, {count} given"),
        );
    }
}

/// `$simparam` stands in a parameter default, which is resolved when the
/// model is bound, and in no other constant expression. Nothing else a
/// default refuses is let in through it.
#[test]
fn simparam_is_the_one_simulator_read_a_parameter_default_takes() {
    for default in [
        "$simparam(\"gmin\", 1e-12)",
        "$simparam(\"gmin\")",
        "2.0 * $simparam(\"gmin\", k) + k",
        "$simparam(\"a\", $simparam(\"b\", 1.0))",
    ] {
        let items = format!("parameter real k = 1.0; parameter real g = {default}; ");
        lowers(&module(&items, ""));
    }
    for (read, found) in [
        ("$temperature", "$temperature is not one"),
        ("$vt", "$vt is not one"),
        ("$mfactor", "$mfactor is not one"),
        ("$param_given(k)", "$param_given is not one"),
        ("$port_connected(p)", "$port_connected is not one"),
        ("V(p, n)", "it cannot read a signal"),
        ("I(p, n)", "it cannot read a signal"),
    ] {
        let items =
            format!("parameter real k = 1.0; parameter real g = $simparam(\"gmin\", {read}); ");
        one_at(
            &module(&items, ""),
            read,
            &format!("error[invalid_declaration]: a parameter default must be a constant expression: {found} (LRM 3.4)"),
        );
    }
    for (items, what) in [
        (
            "parameter real g = 1.0 from [0:$simparam(\"x\", 2.0)]; ",
            "a range bound",
        ),
        ("real v = $simparam(\"x\", 2.0); ", "a variable initialiser"),
    ] {
        let found = one(&module(items, ""));
        assert!(found.contains("$simparam is not one"), "{what}: {found}");
    }
}

#[test]
fn ddx_takes_an_expression_and_the_potential_of_a_scalar_net() {
    let items = "real g; branch (p, n) b; branch (p) to_ground; branch (<p>) port_flow; ";
    // A scalar node potential is a probe (LRM 4.5.6): a net to ground, a
    // named branch to ground, or the generic access. The derivative lowers.
    for probe in [
        "V(p)",
        "V(to_ground)",
        "potential(p)",
        "potential(to_ground)",
    ] {
        let source = module(items, &format!("g = ddx(V(p, n) * 2.0, {probe});"));
        lowers(&source);
    }
    // A branch flow is a probe the LRM allows and the graph has no input
    // for: a diagnostic names the kind, at the probe.
    for probe in [
        "I(n, p)",
        "I(b)",
        "flow(b)",
        "I(port_flow)",
        "flow(port_flow)",
    ] {
        let source = module(items, &format!("g = ddx(V(p, n) * 2.0, {probe});"));
        one_at(&source, probe, &DDX_FLOW.replace("{}", probe));
    }
    for probe in ["V(p, n)", "V(n, p)", "V(b)", "potential(b)"] {
        let source = module(items, &format!("g = ddx(1.0, {probe});"));
        one_at(&source, probe, DDX_PROBE);
    }
    // A string is not an expression.
    let source = module(items, "g = ddx(\"a\", V(p));");
    one_at(
        &source,
        "\"a\"",
        "error[invalid_type]: a string is not a value in an analog expression",
    );
    // Exactly two arguments.
    for (arguments, count) in [("V(p, n)", "1"), ("V(p, n), V(p), 1.0", "3"), ("", "0")] {
        let source = module(items, &format!("g = ddx({arguments});"));
        one_at(
            &source,
            "ddx(",
            &format!("error[invalid_type]: ddx takes 2 arguments, {count} given"),
        );
    }
    // The second argument is a probe, not a name or a number or a function.
    for probe in ["p", "1.0", "exp(1.0)", "V", "I(<p>)"] {
        let source = module(items, &format!("g = ddx(V(p, n), {probe});"));
        assert_eq!(
            one(&source),
            format!("{}: {DDX_PROBE}", after(&source, "ddx(V(p, n), ", 13)),
            "{probe}"
        );
    }
    let source = module(items, "g = ddx(1.0, potential(port_flow));");
    one_at(
        &source,
        "potential(port_flow)",
        "error[invalid_branch]: the port branch 'port_flow' binds no potential nature, so it has no potential access function",
    );
    // The names of the probe resolve: an unknown net or branch is named.
    let source = module(items, "g = ddx(V(p, n), V(nope));");
    one_at(
        &source,
        "nope",
        "error[invalid_branch]: 'nope' is not a net or a branch",
    );
    let source = module(items, "g = ddx(V(p, n), I(nope));");
    one_at(
        &source,
        "nope",
        "error[invalid_branch]: 'nope' is not a net or a branch",
    );
    // So do the names of the expression.
    let source = module(items, "g = ddx(nope, V(p));");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    // A derivative is not a constant expression.
    let source = module("parameter real r = ddx(1.0, V(p)); ", "");
    one_at(
        &source,
        "ddx(",
        "error[invalid_declaration]: a parameter default must be a constant expression: ddx is an analog operator (LRM 3.4)",
    );
    // The real remainder has no symbolic derivative; the integer one is a
    // constant, and the derivative around it lowers.
    let source = module(items, "g = ddx(V(p, n) % 1.0 + 2.0, V(p));");
    one_at(&source, "V(p, n) % 1.0", DDX_REMAINDER);
    let source = module(items, "g = ddx(V(p, n) * (3 % 2), V(p));");
    lowers(&source);
    // The LRM exempts ddx from the restrictions on analog operators in
    // conditionals and loops, as it keeps no state (4.5.15).
    let source = module(items, "if (V(p, n) > 0.5) g = ddx(V(p, n), V(p));");
    lowers(&source);
    let source = module(
        items,
        "g = V(p, n) > 0.5 ? ddx(V(p, n), V(p)) : ddx(V(p, n), V(n));",
    );
    lowers(&source);
    let source = module(
        items,
        "begin g = 1.0; while (g > 0.0) g = -ddx(V(p, n), V(p)); end",
    );
    lowers(&source);
    // A nested derivative, and one of a time derivative, lower too.
    let source = module(items, "g = ddx(ddx(V(p, n) * V(p, n), V(p)), V(n));");
    lowers(&source);
    let source = module(
        &format!("{items}real q; "),
        "begin q = ddt(V(p, n)); g = ddx(q, V(p)); end",
    );
    lowers(&source);
}

#[test]
fn ddx_rejects_loop_carried_operands_at_the_call() {
    for body in [
        "begin x = V(p, n); while (x > 0.0) x = ddx(x * x, V(p)); end",
        "begin x = V(p, n); while (ddx(x, V(p)) > 0.0) x = -x; end",
        "begin x = V(p, n); while (x > 1.0) x = 0.5 * x; g = ddx(2.0 * x, V(p)); end",
        "begin i = 0; while (i < V(n, p)) i = i + 1; g = ddx(V(p, n) * i, V(p)); end",
        "begin x = 1.0; while (x > 0.0) begin i = 0; while (i < x) i = i + 1; g = ddx(V(p, n) * i, V(p)); x = V(p, n); end end",
    ] {
        let source = module("real x, g; integer i; ", body);
        one_at(
            &source,
            "ddx(",
            "error[unsupported_operation]: ddx cannot differentiate a live carried value or a loop that depends on the probe",
        );
    }
}

#[test]
fn a_noise_source_takes_its_power_an_exponent_and_a_name() {
    // A noise source returns zero outside a small-signal noise analysis
    // (LRM 4.6.4) and lowers; its arguments are still checked.
    for call in [
        "white_noise(1.0)",
        "white_noise(1.0, \"thermal\")",
        "flicker_noise(1.0, 2.0)",
        "flicker_noise(1.0, 2.0, \"flicker\")",
    ] {
        lowers(&module("", &format!("I(p, n) <+ V(p, n) / 1.0k + {call};")));
    }
    // Arity.
    for (call, name, takes) in [
        ("white_noise()", "white_noise", "1 or 2 arguments, 0 given"),
        (
            "white_noise(1.0, \"a\", \"b\")",
            "white_noise",
            "1 or 2 arguments, 3 given",
        ),
        (
            "flicker_noise(1.0)",
            "flicker_noise",
            "2 or 3 arguments, 1 given",
        ),
        (
            "flicker_noise(1.0, 2.0, \"a\", \"b\")",
            "flicker_noise",
            "2 or 3 arguments, 4 given",
        ),
    ] {
        let source = module("", &format!("I(p, n) <+ {call};"));
        one_at(
            &source,
            call,
            &format!("error[invalid_type]: {name} takes {takes}"),
        );
    }
    // The name is a string literal.
    for (call, name) in [
        ("white_noise(1.0, label)", "white_noise"),
        ("flicker_noise(1.0, 2.0, label)", "flicker_noise"),
    ] {
        let source = module("", &format!("I(p, n) <+ {call};"));
        let found = one(&source);
        assert_eq!(
            found,
            format!(
                "{}: error[invalid_type]: the name of a '{name}' source is a string literal, as {name}(1.0, \"thermal\")",
                after(&source, "label", 0)
            ),
            "{call}"
        );
    }
    // The power and the exponent are numbers, and their names resolve.
    let source = module("parameter string s = \"a\"; ", "I(p, n) <+ white_noise(s);");
    one_at(
        &source,
        "s)",
        "error[invalid_type]: the string parameter 's' has no numeric value",
    );
    let source = module("", "I(p, n) <+ flicker_noise(nope, 2.0);");
    one_at(
        &source,
        "nope",
        "error[unknown_symbol]: 'nope' is not declared",
    );
    // Not a constant expression.
    let source = module("parameter real r = white_noise(1.0); ", "");
    one_at(
        &source,
        "white_noise(",
        "error[invalid_declaration]: a parameter default must be a constant expression: white_noise is not one (LRM 3.4)",
    );
}

#[test]
fn a_while_loop_lowers_and_its_names_resolve() {
    let items = "real x, y; ";
    let source = module(items, "begin x = 1.0; while (x > 0.0) x = x - 1.0; end");
    lowers(&source);
    // Every name of the condition and of the body is resolved, and the
    // condition comes first.
    let source = module(items, "while (nope > 0.0) begin x = other; y = 1.0; end");
    assert_eq!(
        failures(&source),
        [
            format!(
                "{}: error[unknown_symbol]: 'nope' is not declared",
                at(&source, "nope")
            ),
            format!(
                "{}: error[unknown_symbol]: 'other' is not declared",
                at(&source, "other")
            ),
        ]
    );
    // A named block as the body is a scope, and its name is a name of the
    // enclosing scope.
    let source = module(
        items,
        "begin while (x > 0.0) begin : body real t = 0.0; t = 1.0; end y = body; end",
    );
    assert_eq!(
        one(&source),
        format!(
            "{}: error[invalid_type]: 'body' is a named block and has no value",
            after(&source, "= body", 2)
        )
    );
    // The condition is a number.
    let source = module(items, "while (\"a\") x = 1.0;");
    one_at(
        &source,
        "\"a\"",
        "error[invalid_type]: a string is not a value in an analog expression",
    );
    // A loop in a loop lowers.
    let source = module(
        items,
        "begin x = 1.0; while (x > 0.0) while (y > 0.0) x = 1.0; end",
    );
    lowers(&source);
}

#[test]
fn a_while_loop_allows_no_contribution_and_no_analog_operator() {
    let items = "real x; ";
    for (body, needle, text) in [
        (
            "I(p, n) <+ 1.0;",
            "I(p, n)",
            "error[unsupported_operation]: a contribution cannot stand in a 'while' loop (LRM 5.9)",
        ),
        (
            "x = ddt(V(p, n));",
            "ddt(",
            "error[unsupported_operation]: ddt cannot stand in a 'while' loop (LRM 4.5.15, 5.9)",
        ),
        (
            "begin x = 1.0; I(p, n) <+ x; end",
            "I(p, n)",
            "error[unsupported_operation]: a contribution cannot stand in a 'while' loop (LRM 5.9)",
        ),
    ] {
        let source = module(items, &format!("begin x = 1.0; while (x > 0.0) {body} end"));
        one_at(&source, needle, text);
    }
}

#[test]
fn a_while_loop_preserves_definite_assignment() {
    // A loop may leave a previously assigned variable unchanged or assign
    // it again. Either way, the read after it is defined.
    let source = module(
        "real x, y; ",
        "begin x = 1.0; y = 0.0; while (x > 0.0) begin x = x - 1.0; y = 1.0; end I(p, n) <+ x + y; end",
    );
    lowers(&source);
    // The body can read and update an enclosing variable.
    let source = module(
        "real x; ",
        "begin x = 1.0; while (x > 0.0) x = x + 1.0; end",
    );
    lowers(&source);
    let source = module("real x; ", "begin begin : outer real t; t = 0.0; while (t < x) begin t = t + 1.0; end end I(p, n) <+ V(p, n); end");
    lowers(&source);
}

#[test]
fn a_refused_assignment_does_not_report_a_retained_value() {
    // The value is refused where it stands; the read after it must not add
    // that the variable may keep a value from the last evaluation.
    // A noise source is zero, so this lowers without a diagnostic.
    lowers(&module(
        "real a, b; ",
        "begin if (V(p, n) > 0.5) begin a = white_noise(1.0); b = a; end else b = 1.0; I(p, n) <+ b; end",
    ));
    // Two arms, each reading after a refused assignment, as a model that
    // differentiates both ways round does.
    let source = module(
        "real c, d; ",
        "begin if (V(p, n) > 0.0) begin c = ddx(V(p) % 1.0, V(p)); d = c + 1.0; end else begin d = ddx(V(n) % 1.0, V(n)); c = d + 2.0; end I(p, n) <+ c + d; end",
    );
    assert_eq!(
        failures(&source),
        [
            format!("{}: {DDX_REMAINDER}", at(&source, "V(p) % 1.0")),
            format!("{}: {DDX_REMAINDER}", at(&source, "V(n) % 1.0")),
        ]
    );
}

#[test]
fn a_zero_potential_contribution_collapses_its_branch() {
    // The short is kept with the condition that must hold for it, and
    // lowers with no diagnostic.
    for value in ["0.0", "0", "(0.0)"] {
        let source = module(
            "",
            &format!("begin I(p, n) <+ V(p, n); V(p, n) <+ {value}; end"),
        );
        let tree = parse(&[], &source).unwrap();
        let model = Lowerer::new().lower(&tree).unwrap().remove(0);
        assert_eq!(model.collapses.len(), 1, "{source}");
        let collapse = &model.collapses[0];
        assert_eq!(collapse.guard, None);
        let branch = &model.branches[collapse.branch];
        assert_eq!(
            (branch.plus, branch.minus),
            (model.net("p").unwrap(), Some(model.net("n").unwrap()))
        );
        assert_eq!(
            u32::try_from(source.rfind("V(p, n)").unwrap()).unwrap(),
            collapse.site.start.start
        );
    }
    let source = module("branch (p, n) b; ", "V(b) <+ 0;");
    lowers(&source);
    // A condition that can change during the simulation would redraw the
    // circuit as it solves, and a short to ground has no second net.
    for condition in ["V(p, n) > 1.0", "$simparam(\"gmin\", 0.0) > 0.0"] {
        let source = module("", &format!("if ({condition}) V(p, n) <+ 0.0;"));
        one_at(
            &source,
            "V(p, n) <+ 0.0",
            &VARYING_COLLAPSE.replace("{target}", "V(p, n)"),
        );
    }
    let source = module(
        "parameter real vth = 1.0; ",
        "if (V(p, n) > vth) V(p, n) <+ 0.0;",
    );
    one_at(
        &source,
        "V(p, n) <+ 0.0",
        &VARYING_COLLAPSE.replace("{target}", "V(p, n)"),
    );
    for target in ["V(p)", "V(n)", "potential(p)"] {
        let source = module("", &format!("{target} <+ 0.0;"));
        one_at(
            &source,
            &format!("{target} <+ 0.0"),
            &GROUNDED.replace("{target}", target),
        );
    }
    // A condition on parameters cannot change during the simulation: the
    // collapse holds for the instances that bind it, under the conjunction
    // of the conditions around the statement.
    let source = module(
        "parameter real r = 0.0; parameter integer k = 1; electrical m; ",
        "begin if (k > 0) begin if (r > 0.0) I(p, m) <+ V(p, m) / r; else V(p, m) <+ 0.0; end I(m, n) <+ V(m, n); end",
    );
    let tree = parse(&[], &source).unwrap();
    let model = Lowerer::new().lower(&tree).unwrap().remove(0);
    assert_eq!(model.collapses.len(), 1);
    let guard = model.collapses[0].guard.expect("a guarded collapse");
    assert!(model.graph.node(guard).constant);
    let (r, k) = (model.parameter("r").unwrap(), model.parameter("k").unwrap());
    for (resistance, count, holds) in [(0.0, 1, true), (1.0e3, 1, false), (0.0, 0, false)] {
        let mut overrides = vec![None; model.parameters.len()];
        overrides[r] = Some(Value::Real(resistance));
        overrides[k] = Some(Value::Integer(count));
        let values = model.parameter_values(300.0, &overrides).unwrap();
        // Every node is evaluated, so every voltage input needs a value.
        let probes = vec![0.0; model.voltages.len()];
        let inputs = Inputs::new(&probes, &values, 300.0);
        let values = model.graph.evaluate(&inputs).unwrap();
        assert_eq!(
            !values[guard.index()].is_zero(),
            holds,
            "r = {resistance}, k = {count}"
        );
    }
}

#[test]
fn a_flow_read_cycle_requires_an_implicit_equation() {
    for (analog, read) in [
        ("I(a) <+ I(a) + 1.0;", "I(a) + 1.0"),
        ("begin I(a) <+ I(b); I(b) <+ I(a); end", "I(b);"),
        (
            "begin if (I(a) > 0.0) I(a) <+ 1.0; else I(a) <+ -1.0; end",
            "I(a) > 0.0",
        ),
    ] {
        let source = module("branch (p, n) a; branch (p, n) b;", analog);
        one_at(
            &source,
            read,
            "error[implicit_equation]: this flow read creates a circular branch dependency, which requires an implicit equation",
        );
    }
}

#[test]
fn a_potential_source_has_an_unknown_flow() {
    let lowered = |items: &str, analog: &str| {
        let source = module(items, analog);
        let tree = parse(&[], &source).unwrap();
        Lowerer::new()
            .lower(&tree)
            .unwrap_or_else(|diagnostics| panic!("{source}\n{diagnostics}"))
            .remove(0)
    };
    // A nonzero contribution, to a net or to ground, alone or beside a
    // zero one, is an unknown and collapses nothing.
    for analog in [
        "V(p, n) <+ 1.0;",
        "potential(p, n) <+ 1.0;",
        "V(p) <+ 1.0;",
        "begin V(p, n) <+ 0.0; V(p, n) <+ 1.0; end",
        "begin if (V(p) > 0.0) V(p, n) <+ 1.0; else V(p, n) <+ 0.0; end",
    ] {
        let model = lowered("", analog);
        assert_eq!(model.unknowns.len(), 1, "{analog}");
        assert_eq!(model.unknowns[0].potential, Potential::Always, "{analog}");
        assert!(model.collapses.is_empty(), "{analog}");
    }
    // A short whose flow is read, before or after it, is an unknown too.
    for analog in [
        "begin V(p, n) <+ 0.0; x = I(p, n); end",
        "begin x = I(n, p); V(p, n) <+ 0.0; end",
    ] {
        let model = lowered("real x; ", analog);
        assert_eq!(model.unknowns.len(), 1, "{analog}");
        assert!(model.collapses.is_empty(), "{analog}");
    }
    // A parameter switches the source type per instance, and a later flow
    // contribution ends a potential source.
    let model = lowered(
        "parameter integer enable = 0; branch (p, n) b;",
        "begin I(p, n) <+ I(b); I(b) <+ 1.0; if (enable) V(b) <+ 0.0; end",
    );
    assert!(matches!(model.unknowns[0].potential, Potential::When(_)));
    let model = lowered("real x; ", "begin V(p, n) <+ 1.0; I(p, n) <+ 1.0; end");
    assert!(model.unknowns.is_empty() && model.flows[0].is_some());
}

#[test]
fn a_switch_of_source_type_cannot_depend_on_the_solution() {
    for analog in [
        "if (V(p) > 0.0) V(p, n) <+ 1.0; else I(p, n) <+ 1.0;",
        "if (V(p) > 0.0) V(p, n) <+ 1.0;",
        "begin V(p, n) <+ 1.0; if (V(p) > 0.0) I(p, n) <+ 1.0; end",
    ] {
        let source = module("", analog);
        one_at(&source, "V(p) > 0.0", SWITCHED);
    }
}

/// `ddx` holds every probe but the one it names, a branch flow included
/// (LRM 4.5.6): the reference gives 0, not 1 mS, for the first of these and
/// 2 mS for the second. The graph has no node for the flow itself, so both
/// are refused rather than differentiated through the branch equation.
#[test]
fn a_ddx_of_an_expression_that_reads_a_flow_is_refused() {
    for expression in ["ddx(I(src), V(p))", "ddx(2m * V(p) + I(src), V(p))"] {
        let source = module(
            "branch (p, n) src;",
            &format!("begin I(p, n) <+ {expression}; I(src) <+ 1m * V(p); end"),
        );
        one_at(
            &source,
            expression,
            "error[unsupported_operation]: ddx of an expression that reads a branch flow is not supported: the flow is a probe of its own, which the branch equation that stands for it in the graph does not keep apart (LRM 4.5.6)",
        );
    }
}

/// A flow read in a loop body reads a contribution written before the loop.
/// One written after it would have to be moved into the loop's nodes.
#[test]
fn a_loop_cannot_read_a_flow_contributed_after_it() {
    let source = module(
        "branch (p, n) src; real x, i;",
        "begin x = 0.0; i = 0.0;
         while (i < 2.0) begin x = x + I(src); i = i + 1.0; end
         I(p, n) <+ x; I(src) <+ 1m * V(p); end",
    );
    let diagnostic = one(&source);
    assert!(
        diagnostic.contains("a flow read in or through this loop"),
        "{diagnostic}"
    );
}

#[test]
fn later_flow_cannot_cancel_a_short_during_simulation() {
    let source = module(
        "electrical k;",
        "begin V(p, n) <+ 0.0; if (V(k) > 0.0) I(p, n) <+ V(p, n) / 1k; end",
    );
    let diagnostic = one(&source);
    assert!(
        diagnostic.contains("error[implicit_equation]"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("the branch changes between a short and a flow"),
        "{diagnostic}"
    );
}

#[test]
fn a_potential_contribution_cannot_touch_an_input_port() {
    let source = module("", "V(p, n) <+ 0.0;").replace("inout p, n;", "input p; inout n;");
    one_at(
        &source,
        "V(p, n) <+ 0.0",
        "error[invalid_branch]: a contribution cannot touch the input port 'p'",
    );
}

#[test]
fn aliases_are_reserved_in_nested_scopes() {
    for declaration in [
        "real duplicate;",
        "parameter real duplicate = 1;",
        "begin : duplicate ; end",
    ] {
        let source = module(
            "parameter real original = 1; aliasparam duplicate = original; ",
            &format!("begin : outer begin : inner {declaration} end end"),
        );
        assert_eq!(one(&source), format!(
            "{}: error[duplicate_symbol]: 'duplicate' is an alias, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
            at_nth(&source, "duplicate", 1)));
    }
}

#[test]
fn an_assignment_without_a_graph_value_keeps_both_conditional_paths() {
    // A ddx lowers, so the assignment takes one of a real remainder, which
    // has no derivative and so no graph value.
    for condition in ["x", "x + 1", "ddx(V(p)*V(p), V(p))"] {
        let source = module(
            "real x, y; ",
            &format!(
                "begin x = ddx(V(p) % 1.0, V(p)); if ({condition}) ; else y = 1; I(p,n) <+ y; end"
            ),
        );
        let found = failures(&source);
        assert!(
            found.contains(&format!("{}: {DDX_REMAINDER}", at(&source, "V(p) % 1.0"))),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|d| d.contains("'y' may read a value retained")),
            "{found:?}"
        );
        assert!(
            !found
                .iter()
                .any(|d| d.contains("'x' may read a value retained")),
            "{found:?}"
        );
    }
}

#[test]
fn the_multiplier_is_constant_through_a_variable_until_a_condition_selects_it() {
    // A lowered ddx is a real, so the shift is refused for its type alone.
    let source = module(
        "real x; ",
        "begin x = ddx(V(p), V(p)); I(p,n) <+ x << 1; end",
    );
    assert_eq!(
        failures(&source),
        [format!(
            "{}: {}",
            at(&source, "x <<"),
            INTEGER_OPERANDS.replace("{}", "<<")
        )]
    );
    // An unchanged instance parameter stays constant across a varying test.
    lowers(&module(
        "real x; ",
        "begin x = $mfactor; if (V(p)) ; if (x) I(p,n) <+ ddt(V(p)); end",
    ));
    // Selecting between two such values on a voltage makes the result varying.
    let source = module(
        "real x; ",
        "begin x = $mfactor; if (V(p)) x = $mfactor + 1; if (x) I(p,n) <+ ddt(V(p)); end",
    );
    one_at(&source, "ddt(", DDT_IN_CONDITIONAL);
}

#[test]
fn the_multiplier_is_not_a_constant_expression() {
    let source = module(
        "parameter k = ($mfactor > 0) ? 1 : 2; parameter shifted = k << 1; ",
        "I(p,n) <+ (shifted << 1) * V(p,n);",
    );
    assert_eq!(
        failures(&source),
        [format!(
            "{}: {}",
            at(&source, "$mfactor"),
            CONSTANT.replacen("{}", "a parameter default", 1).replacen(
                "{}",
                "$mfactor is not one",
                1
            )
        )]
    );
}

#[test]
fn a_while_loop_carries_control_and_data_dependencies_out_of_the_body() {
    for body in [
        "while (V(p) > 0 && flag == 0) flag = 1;",
        "while (flag == 0) flag = V(p) > 0;",
        "while (flag == 0) begin flag = next; next = V(p) > 0; end",
    ] {
        let source = module(
            "integer flag, next; ",
            &format!("begin flag = 0; next = 0; {body} if (flag) I(n) <+ ddt(V(n)); end"),
        );
        one_at(&source, "ddt(", DDT_IN_CONDITIONAL);
    }

    for body in [
        "while (0) flag = V(p) > 0;",
        "while (flag == 0) flag = 1;",
        "while (V(p) > 0) ;",
    ] {
        let source = module(
            "integer flag; ",
            &format!("begin flag = 0; {body} if (flag) I(n) <+ ddt(V(n)); end"),
        );
        lowers(&source);
    }
}

#[test]
fn a_while_loop_that_can_be_skipped_does_not_definitely_assign_a_variable() {
    let source = module("real x; ", "begin while (V(p)) x = 1; I(p,n) <+ x; end");
    assert_eq!(
        one(&source),
        format!(
            "{}: error[unsupported_operation]: 'x' may read a value retained from a previous analog evaluation (LRM 3.2, 5.3.2)",
            after(&source, "<+ x", 3)
        )
    );
    // A first test that is a literal true runs the body, which assigns on
    // every path: the read after the loop is defined.
    let source = module(
        "real x; integer flag; ",
        "begin flag = 1; while (flag) begin x = 1; flag = 0; end I(p,n) <+ x; end",
    );
    lowers(&source);
}

#[test]
fn a_deferred_operand_does_not_hide_an_independent_operand() {
    for expression in [
        "flicker_noise(ddx(V(p) % 1.0, V(p)), undeclared)",
        "max(ddx(V(p) % 1.0, V(p)), undeclared)",
        "ddx(V(p) % 1.0, V(p)) + undeclared",
        "ddx(V(p) % 1.0, V(p)) ? undeclared : 2",
    ] {
        let source = module("", &format!("I(p,n) <+ {expression};"));
        let found = failures(&source);
        assert!(
            found.contains(&format!("{}: {DDX_REMAINDER}", at(&source, "V(p) % 1.0"))),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|d| d.contains("'undeclared' is not declared")),
            "{found:?}"
        );
    }
    // The noise sources and the instance inputs lower and leave nothing;
    // a name in a noise argument still resolves.
    lowers(&module(
        "parameter real r = 1.0; ",
        "I(p,n) <+ white_noise(1) + flicker_noise(1, 2) + $mfactor * $param_given(r);",
    ));
    let source = module("", "I(p,n) <+ white_noise($mfactor + undeclared);");
    one_at(
        &source,
        "undeclared",
        "error[unknown_symbol]: 'undeclared' is not declared",
    );
}
#[test]
fn the_while_condition_is_inside_the_loop() {
    const DDT_IN_LOOP: &str =
        "error[unsupported_operation]: ddt cannot stand in a 'while' loop (LRM 4.5.15, 5.9)";
    let source = module("real x; ", "while (ddt(V(p,n))) x = 0;");
    assert_eq!(
        failures(&source),
        [format!("{}: {DDT_IN_LOOP}", at(&source, "ddt("))]
    );
    let source = module("", "while (1) I(p,n) <+ ddt(missing);");
    assert_eq!(failures(&source), [
        format!("{}: error[unsupported_operation]: a contribution cannot stand in a 'while' loop (LRM 5.9)", at(&source, "I(p,n)")),
        format!("{}: {DDT_IN_LOOP}", at(&source, "ddt(")),
        format!("{}: error[unknown_symbol]: 'missing' is not declared", at(&source, "missing")),
    ]);
}

#[test]
fn a_diagnostic_keeps_each_macro_invocation_chain() {
    let source = format!("{ELECTRICAL}`define INNER $xposition\n`define OUTER `INNER\nmodule m(p); inout p; electrical p; analog I(p) <+ `OUTER + `OUTER; endmodule");
    let mut expected = vec![format!("{}: {POSITION}", at(&source, "$xposition"))];
    for n in 0..2 {
        expected.push(format!(
            "while expanding macro `INNER invoked at {}",
            at(&source, "`INNER")
        ));
        expected.push(format!(
            "expanded from macro `OUTER invoked at {}",
            at_nth(&source, "`OUTER", n)
        ));
    }
    assert_eq!(one(&source), expected.join("\n  "));
}

#[test]
fn a_potential_sources_flow_cannot_switch_a_source_type() {
    // The flow of `b` is an unknown of the circuit, so a condition on it
    // changes during the simulation as one on a potential does.
    let source = module(
        "electrical k;",
        "begin V(k) <+ 1.0;
         if (I(k) > 0.0) V(p, n) <+ 1.0; else I(p, n) <+ V(p, n); end",
    );
    let diagnostic = one(&source);
    assert!(
        diagnostic.contains("the branch changes between a potential and a flow source"),
        "{diagnostic}"
    );
}
