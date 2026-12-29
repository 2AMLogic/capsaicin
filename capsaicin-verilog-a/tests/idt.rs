//! The lowering of the time-integral operator `idt` (LRM 4.5.4): the five
//! forms, their tolerances, and the diagnostics of a wrong argument or a
//! forbidden place (LRM 4.5.15).

mod common;

use capsaicin_verilog_a::graph::{Inputs, NodeKind, Value};
use capsaicin_verilog_a::{Lowerer, Model};
use common::parse;

const DISCIPLINES: &str = "nature Charge; units = \"C\"; access = Q; abstol = 1e-14; endnature\n\
     nature Fine : Charge; endnature\n\
     nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\n\
     nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\n\
     discipline electrical; potential Voltage; flow Current; enddiscipline\n";

fn module(body: &str) -> String {
    format!(
        "{DISCIPLINES}module m(p, n); inout p, n; electrical p, n;\n\
         parameter real a = 2.0; parameter integer on = 1; real x; integer i;\n\
         {body}\nendmodule\n"
    )
}

fn lower(body: &str) -> Result<Model, String> {
    let source = module(body);
    let tree = parse(&[], &source).map_err(|diagnostics| diagnostics.to_string())?;
    Lowerer::new()
        .lower(&tree)
        .map(|mut models| models.pop().unwrap())
        .map_err(|diagnostics| diagnostics.to_string())
}

fn model(body: &str) -> Model {
    lower(body).unwrap_or_else(|diagnostics| panic!("{body}: {diagnostics}"))
}

/// The value of the tolerance node of the first integral.
fn tolerance(model: &Model) -> Option<f64> {
    let node = model.integrals[0].tolerance?;
    match model.graph.node(node).kind {
        NodeKind::Real(value) => Some(value),
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn the_five_forms_lower_and_emit() {
    for (arguments, initial, reset, abstol) in [
        ("V(p, n)", false, false, None),
        ("V(p, n), a * V(p, n)", true, false, None),
        ("V(p, n), 1, V(p, n) > 0.5", true, true, None),
        ("V(p, n), 0, on, 1n", true, true, Some(1e-9)),
        ("i, 0, 0, Charge", true, true, Some(1e-14)),
        ("V(p, n), 0, 0, Fine", true, true, Some(1e-14)),
    ] {
        let body = format!("analog I(p, n) <+ idt({arguments});");
        let mut lowered = model(&body);
        assert_eq!(lowered.integrals.len(), 1, "{arguments}");
        let integral = &lowered.integrals[0];
        assert_eq!(integral.initial.is_some(), initial, "{arguments}");
        assert_eq!(integral.reset.is_some(), reset, "{arguments}");
        assert_eq!(tolerance(&lowered), abstol, "{arguments}");
        assert_eq!(lowered.nets[integral.net].name, "idt#0");
        let text = capsaicin_verilog_a::emit(&mut lowered, "m.va")
            .unwrap_or_else(|error| panic!("{arguments}: {error}"));
        assert!(text.contains("fn evaluate_dynamic("), "{arguments}");
        assert!(text.contains("out.set_integral("), "{arguments}");
    }
}

/// A tolerance that reads a parameter is checked by each instance.
#[test]
fn a_tolerance_can_read_a_parameter() {
    let mut lowered = model("analog I(p, n) <+ idt(V(p, n), 0, 0, a * 1n);");
    let text = capsaicin_verilog_a::emit(&mut lowered, "m.va").unwrap();
    assert!(text.contains("tolerance: Some("), "{text}");
}

/// The interpreter gives the operating point: `y - ic` with an initial
/// condition, the integrand driven to zero without one.
#[test]
fn the_operating_point_residual_is_the_dc_equation() {
    for (arguments, residual) in [("V(p, n), 0.25", 0.75 - 0.25), ("V(p, n)", -3.0)] {
        let lowered = model(&format!("analog I(p, n) <+ idt({arguments});"));
        let integral = &lowered.integrals[0];
        let NodeKind::Input(_) = lowered.graph.node(integral.value).kind else {
            panic!("the value is an input");
        };
        // V(p, n) = 3 and y = 0.75.
        let parameters = lowered.parameter_values(300.0, &[None, None]).unwrap();
        let values = lowered
            .graph
            .evaluate(&Inputs::new(&[3.0, 0.75], &parameters, 300.0))
            .unwrap();
        let current = lowered.currents[integral.net].unwrap();
        assert_eq!(
            values[current.index()],
            Value::Real(residual),
            "{arguments}"
        );
    }
}

#[test]
fn each_occurrence_has_its_own_state() {
    let lowered = model("analog I(p, n) <+ idt(V(p, n), 0) + idt(idt(V(p, n), 1), 2);");
    let names: Vec<_> = lowered
        .integrals
        .iter()
        .map(|integral| lowered.nets[integral.net].name.as_str())
        .collect();
    assert_eq!(names, ["idt#0", "idt#1", "idt#2"]);
}

/// A constant condition is allowed (LRM 4.5.15), and the integral is zero
/// where it is false.
#[test]
fn a_constant_condition_guards_the_equation() {
    let mut lowered = model("analog if (on) I(p, n) <+ idt(V(p, n));");
    assert!(lowered.integrals[0].guard.is_some());
    capsaicin_verilog_a::emit(&mut lowered, "m.va").unwrap();
}

/// LRM 4.5.14: a tolerance that reads an input is sampled by the analysis,
/// and nothing about its value is decided at compile time.
#[test]
fn a_tolerance_that_reads_an_input_lowers_and_emits() {
    for tolerance in ["$temperature * 1p", "1p * (1 + V(p, n) * V(p, n))"] {
        let mut lowered = model(&format!("analog I(p, n) <+ idt(1, 0, 0, {tolerance});"));
        capsaicin_verilog_a::emit(&mut lowered, "m.va").unwrap();
    }
}

/// A read of a branch flow has its value only once the module is read.
#[test]
fn a_tolerance_can_read_a_branch_flow() {
    let mut lowered =
        model("branch (p, n) s; analog begin I(s) <+ 1p; V(p) <+ idt(0, 1, 0, I(s)); end");
    capsaicin_verilog_a::emit(&mut lowered, "m.va").unwrap();
}

#[test]
fn wrong_arguments_and_places_are_diagnosed() {
    let contribution = |call: &str| format!("analog I(p, n) <+ {call};");
    for (body, message) in [
        (contribution("idt()"), "idt takes 1 to 4 arguments, 0 given"),
        (
            contribution("idt(1, 2, 3, 4, 5)"),
            "idt takes 1 to 4 arguments, 5 given",
        ),
        (contribution("idt(1, 0, 0, sqrt(-1))"), "the abstol of idt"),
        (contribution("idt(\"s\")"), "error"),
        (contribution("idt(1, \"s\")"), "error"),
        (contribution("idt(1, 0, \"s\")"), "error"),
        (
            contribution("idt(1, 0, 0, 0.0)"),
            "must be positive and finite, 0 given",
        ),
        (
            contribution("idt(1, 0, 0, -1n)"),
            "must be positive and finite",
        ),
        (
            contribution("idt(1, 0, 0, Missing)"),
            "neither a declared nature nor a declared value",
        ),
        (
            contribution("idt(ddt(V(p, n)))"),
            "that reads ddt is not supported",
        ),
        (
            "analog if (V(p, n) > 0) x = idt(1); ".to_owned(),
            "conditional statement",
        ),
        (
            "analog x = V(p, n) > 0 ? idt(1) : 0.0;".to_owned(),
            "conditional statement",
        ),
        (
            "analog begin i = 0; while (i < V(p, n)) begin x = idt(1); i = i + 1; end end"
                .to_owned(),
            "'while' loop",
        ),
        (
            "analog function real f; input u; real u; f = idt(u); endfunction analog x = f(1.0);"
                .to_owned(),
            "cannot stand in an analog function",
        ),
        (
            "parameter real b = idt(1.0); analog x = b;".to_owned(),
            "idt is an analog operator",
        ),
        ("analog @(initial_step) x = idt(1);".to_owned(), "error"),
    ] {
        let found = lower(&body).expect_err(&body);
        assert!(found.contains(message), "{body}: {found}");
        assert!(found.starts_with("<string>:"), "{body}: {found}");
    }
}

/// A derived nature takes the nearest `abstol` of its declared parents, a
/// discipline's override of the aspect it derives from included.
#[test]
fn a_nature_argument_inherits_the_nearest_abstol() {
    let natures = "nature Tight : Current; abstol = 1e-18; endnature\n\
         nature Child : Tight; endnature\n\
         discipline rail; potential Voltage; flow Current; flow.abstol = 1e-16; enddiscipline\n\
         nature Derived : rail.flow; endnature\n\
         nature Again : Derived; endnature\n";
    for (nature, abstol) in [
        ("Child", 1e-18),
        ("Derived", 1e-16),
        ("Again", 1e-16),
        ("Current", 1e-12),
    ] {
        let source = format!(
            "{DISCIPLINES}{natures}module m(p, n); inout p, n; electrical p, n;\n\
             analog I(p, n) <+ idt(V(p, n), 0, 0, {nature});\nendmodule\n"
        );
        let tree = parse(&[], &source).unwrap();
        let model = Lowerer::new().lower(&tree).unwrap().pop().unwrap();
        assert_eq!(tolerance(&model), Some(abstol), "{nature}");
    }
}

/// A tolerance with no value fails the model only where its statement is
/// known to run.
#[test]
fn a_tolerance_that_may_not_run_is_left_to_the_analysis() {
    for condition in ["0", "on"] {
        model(&format!(
            "analog if ({condition}) I(p, n) <+ idt(0, 1, 0, sqrt(-1.0));"
        ));
    }
    let found = lower("analog if (1) I(p, n) <+ idt(0, 1, 0, sqrt(-1.0));").unwrap_err();
    assert!(found.contains("the abstol of idt"), "{found}");
}
