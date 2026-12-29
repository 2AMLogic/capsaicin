//! The lowering of `case` (LRM 5.8.3), held to the `if`/`else` chain it
//! stands for: the same values and derivatives of what its arms assign, and
//! the same refusals. Every module here was written for this repository.

mod common;

use capsaicin_verilog_a::graph::{EvalError, Inputs, Value};
use capsaicin_verilog_a::{Jacobian, Lowerer, Model};

/// A module `m(p, n)` of `electrical` nets with `body`.
fn source(body: &str) -> String {
    format!(
        "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\n\
         nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\n\
         discipline electrical; potential Voltage; flow Current; enddiscipline\n\
         module m(p, n);\n  inout p, n;\n  electrical p, n;\n{body}\nendmodule\n"
    )
}

fn lowered(body: &str) -> Result<Model, Vec<String>> {
    Lowerer::new()
        .lower(&common::tree(&source(body)))
        .map(|mut models| models.remove(0))
        .map_err(|diagnostics| {
            diagnostics
                .iter()
                // The two spellings put the problem at different columns.
                .map(|d| d.to_string())
                .map(|d| d[d.find("error[").expect("an error")..].to_string())
                .collect()
        })
}

fn module(body: &str) -> Model {
    lowered(body).unwrap_or_else(|diagnostics| panic!("{body}\n{diagnostics:#?}"))
}

/// The Jacobian at `bias` volts across the module, with the first parameter
/// overridden.
fn jacobian(model: &mut Model, bias: f64, first: Option<i32>) -> Jacobian {
    let parameters = model
        .parameter_values(300.0, &[first.map(Value::Integer)])
        .unwrap_or_else(|error| panic!("{error}"));
    model
        .jacobian(&Inputs::new(&[bias, 0.0], &parameters, 300.0))
        .unwrap_or_else(|error| panic!("{error}"))
}

/// The current from `p` to `n` and its derivative with respect to the
/// potential of `p`.
fn current(jacobian: &Jacobian) -> (f64, f64) {
    let Some(Value::Real(flow)) = jacobian.point.flows[0] else {
        panic!("a real flow: {:?}", jacobian.point.flows);
    };
    (flow, jacobian.conductance[0][0])
}

/// Both bodies lower, and agree in every value and derivative at each bias
/// and each value of the first parameter.
fn agree(case: &str, chain: &str, biases: &[f64], firsts: &[Option<i32>]) {
    assert!(!biases.is_empty(), "supply at least one bias");
    assert!(!firsts.is_empty(), "use None for default parameters");
    let (mut case, mut chain) = (module(case), module(chain));
    for &bias in biases {
        for &first in firsts {
            assert_eq!(
                jacobian(&mut case, bias, first),
                jacobian(&mut chain, bias, first),
                "at {bias} V with {first:?}"
            );
        }
    }
}

/// Both bodies are refused with the same messages.
fn refused_alike(case: &str, chain: &str, expected: &str) {
    let case = lowered(case).expect_err("refused");
    assert_eq!(case, lowered(chain).expect_err("refused"));
    assert!(
        case.iter().any(|d| d.contains(expected)),
        "{expected}: {case:#?}"
    );
}

/// Several expressions in an item, an expression two items share, and a
/// `default` written between them.
const SELECTED: &str = "parameter integer mode = 0; real x, y;
    analog begin
        case (mode)
            0, 1: begin x = 2.0 * V(p, n); y = V(p, n) * V(p, n); end
            default begin x = 7.0 * V(p, n); y = 0.0; end
            1, 2: begin x = 3.0 * V(p, n); y = exp(V(p, n)); end
        endcase
        I(p, n) <+ x + y;
    end";
const SELECTED_CHAIN: &str = "parameter integer mode = 0; real x, y;
    analog begin
        if (mode == 0 || mode == 1) begin x = 2.0 * V(p, n); y = V(p, n) * V(p, n); end
        else if (mode == 1 || mode == 2) begin x = 3.0 * V(p, n); y = exp(V(p, n)); end
        else begin x = 7.0 * V(p, n); y = 0.0; end
        I(p, n) <+ x + y;
    end";

#[test]
fn a_parameter_selects_the_first_matching_item_and_else_the_default() {
    agree(
        SELECTED,
        SELECTED_CHAIN,
        &[-0.5, 0.0, 0.75],
        &[None, Some(1), Some(2), Some(3), Some(-1)],
    );
    let mut model = module(SELECTED);
    let v = 0.5;
    let first = (2.0 * v + v * v, 2.0 + 2.0 * v);
    assert_eq!(current(&jacobian(&mut model, v, Some(0))), first);
    // 1 is in two items.
    assert_eq!(current(&jacobian(&mut model, v, Some(1))), first);
    assert_eq!(
        current(&jacobian(&mut model, v, Some(2))),
        (3.0 * v + v.exp(), 3.0 + v.exp())
    );
    assert_eq!(current(&jacobian(&mut model, v, Some(9))), (3.5, 7.0));
}

#[test]
fn a_bias_selects_the_item_at_every_evaluation() {
    // A real selector, and an integer variable computed from the bias.
    let case = "real x, y; integer region;
        analog begin
            x = V(p, n);
            case (V(p, n))
                0.0, 0.5: x = 4.0 * V(p, n);
                1.0: x = V(p, n) * V(p, n);
            endcase
            region = V(p, n) > 0.25;
            region = region + (V(p, n) > 0.75);
            case (region)
                0: y = V(p, n);
                1: y = 5.0 * V(p, n);
                default: y = V(p, n) * V(p, n) * V(p, n);
            endcase
            I(p, n) <+ x + y;
        end";
    let chain = "real x, y; integer region;
        analog begin
            x = V(p, n);
            if (V(p, n) == 0.0 || V(p, n) == 0.5) x = 4.0 * V(p, n);
            else if (V(p, n) == 1.0) x = V(p, n) * V(p, n);
            region = V(p, n) > 0.25;
            region = region + (V(p, n) > 0.75);
            if (region == 0) y = V(p, n);
            else if (region == 1) y = 5.0 * V(p, n);
            else y = V(p, n) * V(p, n) * V(p, n);
            I(p, n) <+ x + y;
        end";
    agree(case, chain, &[0.0, 0.1, 0.5, 0.9, 1.0, 2.0], &[None]);
    let mut model = module(case);
    assert_eq!(current(&jacobian(&mut model, 0.0, None)), (0.0, 5.0));
    assert_eq!(current(&jacobian(&mut model, 0.5, None)), (4.5, 9.0));
    assert_eq!(current(&jacobian(&mut model, 1.0, None)), (2.0, 5.0));
    assert_eq!(current(&jacobian(&mut model, 2.0, None)), (10.0, 13.0));
}

#[test]
fn a_match_skips_later_expressions_even_with_an_analog_operator() {
    let model = module(
        "real x;
         analog begin
             case (1)
                 ddx(V(p, n) * V(p, n), V(p)), 1 / 0: x = 42;
                 default: x = 0;
             endcase
             I(p, n) <+ x;
         end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let point = |v: f64| model.operating_point(&Inputs::new(&[v, 0.0], &parameters, 300.0));
    assert_eq!(point(0.5).unwrap().flows[0], Some(Value::Real(42.0)));
    assert!(matches!(point(0.0), Err(EvalError::DivideByZero(_))));
}

#[test]
fn an_analog_operator_still_requires_both_operands_within_a_case_expression() {
    let model = module(
        "analog case (1)
             (1 || (ddx(V(p), V(p)) + 1 / 0)), 7: I(p, n) <+ 42;
         endcase",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    assert!(matches!(
        model.operating_point(&Inputs::new(&[0.5, 0.0], &parameters, 300.0)),
        Err(EvalError::DivideByZero(_))
    ));
}

#[test]
fn nothing_runs_where_no_item_matches_and_there_is_no_default() {
    let case = "parameter integer mode = 0; real x;
        analog begin
            x = V(p, n);
            case (mode) 1: x = 2.0 * V(p, n); 2: x = 3.0 * V(p, n); endcase
            I(p, n) <+ x;
        end";
    let chain = "parameter integer mode = 0; real x;
        analog begin
            x = V(p, n);
            if (mode == 1) x = 2.0 * V(p, n); else if (mode == 2) x = 3.0 * V(p, n);
            I(p, n) <+ x;
        end";
    agree(case, chain, &[0.5], &[None, Some(1), Some(2), Some(3)]);
    let mut model = module(case);
    assert_eq!(current(&jacobian(&mut model, 0.5, None)), (0.5, 1.0));
}

#[test]
fn a_case_of_only_a_default_runs_it() {
    agree(
        "real x; analog begin case (V(p, n)) default: x = 2.0 * V(p, n); endcase
            I(p, n) <+ x; end",
        "real x; analog begin x = 2.0 * V(p, n); I(p, n) <+ x; end",
        &[0.5],
        &[None],
    );
}

#[test]
fn a_variable_assigned_only_inside_the_items_is_refused_at_a_read() {
    let retained = "'x' may read a value retained";
    // A selector that can change, without a `default`.
    refused_alike(
        "integer mode; real x;
         analog begin mode = V(p, n); case (mode) 0: x = 1.0; 1: x = 2.0; endcase I(p, n) <+ x; end",
        "integer mode; real x;
         analog begin mode = V(p, n); if (mode == 0) x = 1.0; else if (mode == 1) x = 2.0;
             I(p, n) <+ x; end",
        retained,
    );
    // With one, where an arm does not assign it.
    refused_alike(
        "integer mode; real x;
         analog begin mode = V(p, n); case (mode) 0: x = 1.0; 1: ; default: x = 3.0; endcase
             I(p, n) <+ x; end",
        "integer mode; real x;
         analog begin mode = V(p, n); if (mode == 0) x = 1.0; else if (mode == 1) ; else x = 3.0;
             I(p, n) <+ x; end",
        retained,
    );
    module(
        "integer mode; real x;
         analog begin mode = V(p, n); case (mode) 0: x = 1.0; default: x = 3.0; endcase
             I(p, n) <+ x; end",
    );
}

#[test]
fn a_parameter_selector_that_matches_no_item_leaves_the_declared_value() {
    // No evaluation of such an instance assigns the variable (LRM 3.2).
    let body = "parameter integer mode = 0; real x;
         analog begin case (mode) 0: x = 1.0; 1: x = 2.0; endcase I(p, n) <+ x; end";
    let mut model = module(body);
    for (mode, value) in [(0, 1.0), (1, 2.0), (2, 0.0)] {
        assert_eq!(
            current(&jacobian(&mut model, 0.5, Some(mode))),
            (value, 0.0)
        );
    }
}

#[test]
fn a_parameter_selector_admits_what_a_static_if_admits() {
    agree(
        "parameter integer mode = 0;
         analog case (mode)
             0: I(p, n) <+ ddt(1e-12 * V(p, n)) + V(p, n);
             default: I(p, n) <+ 2.0 * V(p, n);
         endcase",
        "parameter integer mode = 0;
         analog if (mode == 0) I(p, n) <+ ddt(1e-12 * V(p, n)) + V(p, n);
             else I(p, n) <+ 2.0 * V(p, n);",
        &[0.5],
        &[None, Some(1)],
    );
    module(
        "parameter integer mode = 0;
         analog case (mode) 1, 2: V(p, n) <+ 0.0; default: I(p, n) <+ V(p, n); endcase",
    );
}

#[test]
fn a_varying_selector_refuses_what_a_varying_if_refuses() {
    refused_alike(
        "analog case (V(p, n)) 0.0: I(p, n) <+ ddt(V(p, n)); endcase",
        "analog if (V(p, n) == 0.0) I(p, n) <+ ddt(V(p, n));",
        "ddt cannot stand in a conditional statement",
    );
    refused_alike(
        "analog case (V(p, n)) 0.0: V(p, n) <+ 0.0; default: I(p, n) <+ V(p, n); endcase",
        "analog if (V(p, n) == 0.0) V(p, n) <+ 0.0; else I(p, n) <+ V(p, n);",
        "a collapse must be decided when the instance binds",
    );
    // A varying expression of an item restricts its arm and those after it.
    refused_alike(
        "parameter integer mode = 0;
         analog case (mode) V(p, n): ; 0: I(p, n) <+ ddt(V(p, n)); endcase",
        "parameter integer mode = 0;
         analog if (mode == V(p, n)) ; else if (mode == 0) I(p, n) <+ ddt(V(p, n));",
        "ddt cannot stand in a conditional statement",
    );
}

#[test]
fn a_truth_value_and_an_integer_do_not_mix_in_a_case() {
    refused_alike(
        "integer k; analog begin k = 2; case (V(p, n) > 0.0) k: ; endcase end",
        "integer k; analog begin k = 2; if ((V(p, n) > 0.0) == k) ; end",
        "convert the first through an integer variable or parameter",
    );
}
