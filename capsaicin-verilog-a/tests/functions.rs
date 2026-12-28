//! User-defined analog functions (LRM 4.7) through the parser, the lowering
//! and the interpreter: values and derivatives against the hand-inlined
//! expression and central differences, the privacy of each call's names, and
//! the diagnostics. The emitted block of a function call is held to the
//! graph and to ngspice in `capsaicin-verilog-a-devices`. Every module here
//! is written for this repository.

mod common;

use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::{DiagnosticKind, EvalError, Lowerer, Model};

const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

fn source(body: &str) -> String {
    format!("{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n{body}\nendmodule\n")
}

fn module(body: &str) -> Model {
    Lowerer::new()
        .lower(&common::tree(&source(body)))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
        .remove(0)
}

/// The flow out of `p` and its derivative with respect to the branch
/// voltage, at `volts`.
fn flow(body: &str, volts: f64) -> (f64, f64) {
    let mut model = module(body);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let probes = [volts];
    let jacobian = model
        .jacobian(&Inputs::new(&probes, &parameters, 300.0))
        .unwrap_or_else(|error| panic!("{error}"));
    let point = model
        .operating_point(&Inputs::new(&probes, &parameters, 300.0))
        .unwrap();
    let Some(Value::Real(current)) = point.currents[0] else {
        panic!("a current");
    };
    (current, jacobian.conductance[0][0])
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
        "{actual} is not {expected}"
    );
}

/// An exponential clamped to a tangent above 2 and to a floor below -2.
const CLAMPED: &str = "
  analog function real clamped;
    input x, limit;
    real x, limit;
    begin
      if (x > limit)
        clamped = exp(limit) * (1.0 + x - limit);
      else if (x < -limit)
        clamped = 1.0e-3;
      else
        clamped = exp(x);
    end
  endfunction
  analog I(p, n) <+ clamped(2.0 * V(p, n), 2.0) + 0.5 * clamped(V(p, n), 2.0);
";

const INLINED: &str = "
  analog begin : b
    real a, c;
    if (2.0 * V(p, n) > 2.0) a = exp(2.0) * (1.0 + 2.0 * V(p, n) - 2.0);
    else if (2.0 * V(p, n) < -2.0) a = 1.0e-3;
    else a = exp(2.0 * V(p, n));
    if (V(p, n) > 2.0) c = exp(2.0) * (1.0 + V(p, n) - 2.0);
    else if (V(p, n) < -2.0) c = 1.0e-3;
    else c = exp(V(p, n));
    I(p, n) <+ a + 0.5 * c;
  end
";

#[test]
fn a_call_matches_the_inlined_expression_in_every_branch() {
    // Both arguments clamped high, one high, neither, one low, both low.
    for volts in [3.0, 1.5, 0.3, -1.5, -3.0] {
        let (value, derivative) = flow(CLAMPED, volts);
        let (expected, slope) = flow(INLINED, volts);
        near(value, expected, 1e-14);
        near(derivative, slope, 1e-14);
        let h = 1e-6;
        let difference = (flow(CLAMPED, volts + h).0 - flow(CLAMPED, volts - h).0) / (2.0 * h);
        near(derivative, difference, 1e-6);
    }
}

#[test]
fn ddx_differentiates_through_a_call() {
    let body = "
      analog function real square; input x; real x; square = x * x; endfunction
      analog I(p, n) <+ ddx(square(V(p)), V(p));
    ";
    let model = module(body);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let probes = vec![0.75; model.voltages.len()];
    let point = model
        .operating_point(&Inputs::new(&probes, &parameters, 300.0))
        .unwrap();
    assert_eq!(point.currents[0], Some(Value::Real(1.5)));
}

#[test]
fn each_call_has_its_own_arguments_locals_and_return_value() {
    // `count` and the return value add to what they start with, which is
    // zero at every call, and `x` is assigned in the body without changing
    // the caller's `v`.
    let body = "
      analog function real twice;
        input x; real x; real count;
        begin
          count = count + 1.0;
          x = x * 2.0;
          twice = twice + x * count;
        end
      endfunction
      analog begin : b
        real v, first, second;
        v = V(p, n);
        first = twice(v);
        second = twice(10.0 * v);
        I(p, n) <+ first + 100.0 * second + 10000.0 * v;
      end
    ";
    near(flow(body, 0.25).0, 0.5 + 500.0 + 2500.0, 1e-14);
}

#[test]
fn a_function_reads_parameters_loops_converts_and_calls_another() {
    let body = "
      parameter real gain = 3.0;
      analog function integer whole; input x; real x; whole = x; endfunction
      analog function real scaled;
        input x, n; real x; integer n;
        integer i;
        begin
          i = 0;
          while (i < n) begin
            scaled = scaled + gain * x;
            i = i + 1;
          end
        end
      endfunction
      analog function real outer_one;
        input x; real x;
        outer_one = later(x) + scaled(x, whole(2.4));
      endfunction
      analog function real later; input x; real x; later = x; endfunction
      analog I(p, n) <+ outer_one(V(p, n));
    ";
    let (value, derivative) = flow(body, 0.5);
    near(value, 0.5 + 2.0 * 3.0 * 0.5, 1e-14);
    near(derivative, 7.0, 1e-14);
}

#[test]
fn a_function_in_an_untaken_operand_does_not_check_its_statements() {
    let body = "
      analog function integer inverse;
        input d; integer d;
        inverse = 12 / d;
      endfunction
      analog begin : b
        integer d, x, y;
        d = V(p, n);
        x = (d != 0) ? inverse(d) : 7;
        y = d != 0 && inverse(d) > 0;
        I(p, n) <+ x + 100 * y;
      end
    ";
    near(flow(body, 0.0).0, 7.0, 1e-14);
    near(flow(body, 4.0).0, 103.0, 1e-14);
}

/// The diagnostics of `body`, as kind and message.
fn refused(body: &str) -> Vec<(DiagnosticKind, String)> {
    let diagnostics = Lowerer::new()
        .lower(&common::tree(&source(body)))
        .expect_err("diagnostics");
    let printed = diagnostics.to_string();
    assert!(printed.contains("<string>:"), "a location: {printed}");
    diagnostics
        .iter()
        .map(|d| (d.kind, d.message.clone()))
        .collect()
}

#[track_caller]
fn one(body: &str, kind: DiagnosticKind, message: &str) {
    let found = refused(body);
    assert!(
        found.len() == 1 && found[0].0 == kind && found[0].1.contains(message),
        "{found:?}"
    );
}

/// A function `f` of one real argument with `statement` as its body, and a
/// call of it.
fn with_body(statement: &str) -> String {
    format!(
        "real outside; analog function real f; input x; real x; {statement} endfunction\n\
         analog I(p, n) <+ f(V(p, n));"
    )
}

#[test]
fn recursion_is_refused() {
    one(
        &with_body("f = f(x);"),
        DiagnosticKind::UnsupportedOperation,
        "calls itself (f -> f)",
    );
    let found = refused(
        "analog function real g; input x; real x; g = h(x); endfunction
         analog function real h; input x; real x; h = g(x); endfunction",
    );
    assert!(
        found
            .iter()
            .all(|(_, message)| message.contains("recursion is not permitted")),
        "{found:?}"
    );
    assert!(found[0].1.contains("g -> h -> g"), "{found:?}");
}

#[test]
fn an_unknown_function_and_a_wrong_argument_count_are_refused() {
    one(
        "analog I(p, n) <+ nothing(1.0);",
        DiagnosticKind::UnknownSymbol,
        "'nothing'",
    );
    one(
        &with_body("f = nothing(x);"),
        DiagnosticKind::UnknownSymbol,
        "'nothing' is not a declared function",
    );
    one(
        "analog function real f; input x; real x; f = x; endfunction
         analog I(p, n) <+ f(1.0, 2.0);",
        DiagnosticKind::InvalidType,
        "takes 1 argument, 2 given",
    );
}

#[test]
fn what_an_analog_function_cannot_hold_is_refused_even_when_it_is_not_called() {
    for (statement, message) in [
        ("f = ddt(x);", "'ddt' cannot stand in an analog function"),
        (
            "f = ddx(x, V(p));",
            "'ddx' cannot stand in an analog function",
        ),
        (
            "f = white_noise(x);",
            "'white_noise' cannot stand in an analog function",
        ),
        ("I(p, n) <+ x;", "a contribution cannot stand"),
        ("f = V(p, n);", "cannot use an access function"),
        ("begin : named f = x; end", "a named block cannot stand"),
        ("f = outside;", "'outside' is not declared in the function"),
        ("outside = x;", "'outside' is not declared"),
    ] {
        let body = format!(
            "real outside; analog function real f; input x; real x; {statement} endfunction"
        );
        let found = refused(&body);
        assert!(
            found.len() == 1 && found[0].1.contains(message),
            "{statement}: {found:?}"
        );
    }
}

#[test]
fn a_bad_declaration_is_refused() {
    one(
        "analog function real f; input x; f = 1.0; endfunction",
        DiagnosticKind::InvalidDeclaration,
        "has no 'real' or 'integer' declaration",
    );
    one(
        "analog function real f; real x; f = 1.0; endfunction",
        DiagnosticKind::InvalidDeclaration,
        "declares no argument",
    );
    one(
        "analog function real f; input x; real x; parameter real k = 1.0; f = x; endfunction",
        DiagnosticKind::UnsupportedOperation,
        "a parameter declared in an analog function",
    );
    one(
        "analog function real f; (* units = 3 *) input x; real x; f = x; endfunction",
        DiagnosticKind::InvalidType,
        "units",
    );
    one(
        "parameter real gain = 1.0; aliasparam g = gain;
         analog function real f; input g; real g; f = g; endfunction",
        DiagnosticKind::DuplicateSymbol,
        "alias",
    );
    one(
        "analog function real f; input x; real x; f = x; endfunction
         parameter real k = f(1.0);",
        DiagnosticKind::InvalidDeclaration,
        "not supported there",
    );
}

#[test]
fn the_nearest_binding_of_a_name_decides_what_is_called() {
    let body = "
      analog function real V; input x; real x; V = x + 1.0; endfunction
      analog I(p, n) <+ V(2.0);
    ";
    near(flow(body, 0.0).0, 3.0, 1e-14);
    one(
        "analog function real f; input x; real x; f = x; endfunction
         analog begin : b real f; f = 1.0; I(p, n) <+ f(2.0); end",
        DiagnosticKind::UnknownSymbol,
        "hides the analog function",
    );
}

#[test]
fn a_literal_argument_takes_the_type_of_its_formal() {
    let body = "
      analog function real same; input x; real x; same = x; endfunction
      analog I(p, n) <+ same(8'hff) + same(10000000000);
    ";
    near(flow(body, 0.0).0, 10_000_000_255.0, 1e-14);
}

/// `pred(x)` is `x >= 0`, and its body leaves its domain below zero.
const PRED: &str = "
  analog function integer pred;
    input x; integer x;
    real t;
    begin
      t = sqrt(x);
      pred = (x >= 0);
    end
  endfunction
";

/// Whether the model has no operating point at `volts`.
fn fails(body: &str, volts: f64) -> bool {
    let model = module(&format!("{PRED}{body}"));
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let probes = vec![volts; model.voltages.len()];
    model
        .operating_point(&Inputs::new(&probes, &parameters, 300.0))
        .is_err()
}

#[test]
fn a_loop_predicate_executes_its_function_at_every_test() {
    let body = "
      analog begin : b
        integer i;
        i = V(p, n);
        while (pred(i)) i = i - 1;
        I(p, n) <+ i;
      end
    ";
    // The exit test, then a first test that is already false.
    assert!(fails(body, 1.0));
    assert!(fails(body, -1.0));
}

#[test]
fn an_operation_with_an_analog_operator_executes_every_call() {
    for expression in [
        "1 ? ddt(V(p, n)) : pred(-1)",
        "1 ? ddx(V(p), V(p)) : pred(-1)",
        "(ddt(V(p, n)) != 0) && pred(-1)",
        "(ddt(V(p, n)) == 0) || pred(-1)",
    ] {
        let body = format!("analog I(p, n) <+ {expression};");
        assert!(fails(&body, 0.0), "{expression}");
    }
    assert!(!fails("analog I(p, n) <+ 1 ? V(p, n) : pred(-1);", 0.0));
}

#[test]
fn a_call_in_a_noise_power_in_a_loop_leaves_nothing_behind() {
    let body = "
      analog function real same; input x; real x; same = sqrt(x); endfunction
      analog begin : b
        integer i; real a;
        i = 0;
        a = 0.0;
        while (i < 2) begin
          a = a + white_noise(same(-1.0)) + 1.0;
          i = i + 1;
        end
        I(p, n) <+ a;
      end
    ";
    near(flow(body, 0.0).0, 2.0, 1e-14);
}

#[test]
fn formal_initializers_are_checked_as_declarations_only() {
    // Arguments follow the input list, even when their type declarations
    // have a different order and also declare an initialized local.
    let body = "
      parameter real k = -1.0;
      analog function real f;
        input count, x;
        real x = sqrt(k), scale = 2.0;
        integer count = 1 / 0;
        f = x * scale + count;
      endfunction
      analog I(p, n) <+ f(3.6, V(p, n));";
    assert_eq!(flow(body, 0.5), (5.0, 2.0));

    // Even an unread formal requires its actual to be evaluated.
    assert!(fails(
        "analog function real f; input x; real x = 1; f = 7; endfunction
         analog I(p, n) <+ f(sqrt(V(p, n)));",
        -1.0,
    ));

    one(
        "analog function real f; input x; real x = missing; f = x; endfunction",
        DiagnosticKind::UnknownSymbol,
        "'missing'",
    );
    one(
        "analog function real f; input x; real x = $temperature; f = x; endfunction",
        DiagnosticKind::InvalidDeclaration,
        "constant expression",
    );
}

#[test]
fn a_local_initializer_is_checked_only_where_the_function_is_called() {
    let body = "
      parameter real k = -1.0;
      analog function real apply_scale;
        input x; real x;
        real scale = sqrt(k);
        apply_scale = x * scale;
      endfunction
      analog I(p, n) <+ (V(p, n) < 0) ? apply_scale(V(p, n)) : 42.0;
    ";
    near(flow(body, 1.0).0, 42.0, 1e-14);
    assert!(fails(body, -1.0));
}

#[test]
fn a_call_in_a_message_argument_checks_nothing() {
    for body in [
        "analog begin $strobe(\"v=%d\", pred(-1)); I(p, n) <+ 42.0; end",
        "analog begin : b
           integer i;
           i = 0;
           while (i < 2) begin $warning(\"v=%d\", pred(-1)); i = i + 1; end
           I(p, n) <+ 21.0 * i;
         end",
    ] {
        assert!(!fails(body, 0.0), "{body}");
        near(flow(&format!("{PRED}{body}"), 0.0).0, 42.0, 1e-14);
    }
}

#[test]
fn an_analog_operator_in_a_noise_power_keeps_an_operation_short_circuit() {
    for expression in [
        "1 ? white_noise(ddx(V(p), V(p))) : pred(-1)",
        "(white_noise(ddx(V(p), V(p))) != 0) && pred(-1)",
        "(flicker_noise(ddt(V(p)), 1.0) == 0) || pred(-1)",
    ] {
        let body = format!("analog I(p, n) <+ {expression};");
        assert!(!fails(&body, 0.0), "{expression}");
    }
}

#[test]
fn a_control_task_reached_from_a_loop_predicate_ends_the_evaluation() {
    let body = "
      analog function integer below;
        input x; real x;
        begin
          if (x > 1.5) $finish;
          below = x < 2.0;
        end
      endfunction
      analog begin : b
        real i;
        i = V(p, n);
        while (below(i)) i = i + 1.0;
        I(p, n) <+ i;
      end
    ";
    let model = module(body);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [0.0, 3.0] {
        let probes = vec![volts; model.voltages.len()];
        let found = model.operating_point(&Inputs::new(&probes, &parameters, 300.0));
        assert!(
            matches!(found, Err(EvalError::Control { .. })),
            "{volts}: {found:?}"
        );
    }
}

#[test]
fn a_call_in_a_case_value_is_checked_only_when_the_value_is_reached() {
    let body = |values: &str| {
        format!(
            "  analog function real rooted;
    input x;
    real x;
    rooted = sqrt(x);
  endfunction
  analog begin : b
    real y;
    case (1.0)
      {values}: y = 42.0;
      default: y = 0.0;
    endcase
    I(p, n) <+ y;
  end"
        )
    };
    // A later value of the matching item, and of a later item.
    assert_eq!(flow(&body("1.0, rooted(-1.0)"), 1.0).0, 42.0);
    assert_eq!(flow(&body("1.0: y = 42.0; rooted(-1.0)"), 1.0).0, 42.0);
    // Reached, since nothing before it matched.
    assert!(fails(&body("2.0, rooted(-1.0)"), 1.0));
    assert!(fails(&body("rooted(-1.0), 1.0"), 1.0));
}

#[test]
fn a_function_body_may_hold_a_case() {
    let body = "
  analog function real pick;
    input x;
    real x;
    case (x > 0.0)
      1: pick = 2.0 * x;
      default: pick = -x;
    endcase
  endfunction
  analog I(p, n) <+ pick(V(p, n));";
    assert_eq!(flow(body, 1.0), (2.0, 2.0));
    assert_eq!(flow(body, -1.0), (1.0, -1.0));
}
