//! `while` loops (LRM 5.9.1) through the lowering and the interpreter: the
//! graph node a loop becomes, its value at an operating point over zero,
//! one and several iterations, the loop-carried value after exit, the
//! iteration bound, and the derivative through a loop against a finite
//! difference. The emitted block of the same modules is held to the graph
//! in `capsaicin-verilog-a-devices/tests/compiled.rs`. Every module here is
//! written for this repository.

mod common;

use capsaicin_verilog_a::graph::{Inputs, NodeId, NodeKind, Value, MAX_LOOP_ITERATIONS};
use capsaicin_verilog_a::{EvalError, FlowSplitError, JacobianError, Lowerer, Model, Type};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

/// The module `m(p, n)` of `electrical` nets with `body`, lowered.
fn module(body: &str) -> Model {
    let models = Lowerer::new()
        .lower(&common::tree(&format!(
            "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n{body}\nendmodule\n"
        )))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    assert_eq!(models.len(), 1, "one module per tree");
    models.into_iter().next().unwrap()
}

/// `sum += v + i`, `i` times over, with `i` counting to `count`: the loop
/// of these tests, with `count` a parameter and `v` the branch voltage.
const SUM: &str = "analog begin : evaluate \
    real acc, i, v; \
    v = V(p, n); \
    acc = 0.0; \
    i = 0.0; \
    while (i < count) begin \
      acc = acc + v + i; \
      i = i + 1.0; \
    end \
    I(p, n) <+ acc; \
  end";

fn real(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Real(x)) => *x,
        other => panic!("a real, found {other:?}"),
    }
}

/// The flow out of `p` and the value of every node at `volts`, with `count`
/// at `count`.
fn point(model: &Model, volts: f64, count: f64) -> (f64, Vec<Value>) {
    let parameters = model
        .parameter_values(300.0, &[Some(Value::Real(count))])
        .unwrap_or_else(|error| panic!("{error}"));
    let probes = [volts];
    let inputs = Inputs::new(&probes, &parameters, 300.0);
    let flow = real(model.operating_point(&inputs).unwrap().currents[0].as_ref());
    (flow, model.graph.evaluate(&inputs).unwrap())
}

/// The value of the node of `kind` that reads the loop's result.
fn result_of(model: &Model, values: &[Value], index: usize) -> Value {
    let id = model
        .graph
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(at, node)| match &node.kind {
            NodeKind::LoopResult { index: of, .. } if *of == index => Some(NodeId::from_index(at)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a result of carried variable {index}"));
    values[id.index()].clone()
}

/// The loop node of the model, and its results in the order of the carried
/// variables.
fn the_loop(model: &Model) -> (NodeId, &capsaicin_verilog_a::Loop) {
    let (at, node) = model
        .graph
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(at, node)| match &node.kind {
            NodeKind::Loop(this) => Some((NodeId::from_index(at), this)),
            _ => None,
        })
        .expect("a loop");
    (at, node)
}

/// `sum(v, n) = n * v + n * (n - 1) / 2`, as the loop adds `v + i` for
/// `i` from `0` to `n - 1`.
fn hand_sum(volts: f64, iterations: f64) -> f64 {
    iterations * volts + iterations * (iterations - 1.0) / 2.0
}

#[test]
fn the_graph_has_a_placeholder_a_loop_and_a_result() {
    let model = module(&format!("parameter real count = 3.0; {SUM}"));
    let (id, this) = the_loop(&model);
    assert_eq!(this.carried.len(), 2, "acc and i are carried");
    let (acc, i) = (&this.carried[0], &this.carried[1]);
    for carried in [acc, i] {
        assert!(matches!(
            model.graph.node(carried.placeholder).kind,
            NodeKind::Carried { .. }
        ));
        assert!(carried.placeholder.index() < this.condition.index());
        assert!(this.condition.index() < carried.updated.index());
        assert!(carried.updated.index() < id.index());
        assert_eq!(model.graph.node(carried.placeholder).ty, Type::Real);
    }
    assert_eq!(model.graph.node(acc.initial).kind, NodeKind::Real(0.0));
    assert_eq!(model.graph.node(i.initial).kind, NodeKind::Real(0.0));
    assert_eq!(this.checks.len(), 2, "the two assignments of the body");
    assert_eq!(model.graph.node(id).ty, Type::Integer);
    assert!(!model.graph.node(id).constant, "the body reads the voltage");
    // Two results follow the loop, one per carried variable.
    let results: Vec<_> = model
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::LoopResult { of, index } => Some((*of, *index)),
            _ => None,
        })
        .collect();
    assert_eq!(results, [(id, 0), (id, 1)]);
    assert!(model.contributions[0].value.index() > id.index());
    assert_eq!(
        model.graph.to_string(),
        model.graph.to_string(),
        "the graph prints"
    );
}

/// Zero, one and several iterations, each against the hand-computed sum,
/// with the loop-carried values after exit: `i` counts to `count`, and the
/// first test false leaves `acc` at its entry value.
#[test]
fn zero_one_and_several_iterations_match_the_hand_computed_sum() {
    let model = module(&format!("parameter real count = 3.0; {SUM}"));
    let (id, _) = the_loop(&model);
    for volts in [-1.5, 0.0, 0.25, 2.0] {
        // The last count is not an integer: the test `i < count` runs the
        // body while `i` is below it, so `count` of 7.5 runs eight times.
        for count in [0.0, 1.0, 2.0, 3.0, 7.5, 40.0] {
            let (flow, values) = point(&model, volts, count);
            let iterations = count.ceil();
            let expected = hand_sum(volts, iterations);
            assert!(
                (flow - expected).abs() <= 1e-12 * expected.abs().max(1.0),
                "{volts} V, {count} iterations: {flow} is not {expected}"
            );
            assert_eq!(
                result_of(&model, &values, 1),
                Value::Real(iterations),
                "i after the loop counts the iterations, at {count}"
            );
            assert_eq!(values[id.index()], Value::Integer(iterations as i32));
            if count == 0.0 {
                assert_eq!(result_of(&model, &values, 0), Value::Real(0.0));
            }
        }
    }
}

/// The condition reads the carried value: each test sees the value the
/// previous iteration left, and the loop exits on the first false one.
#[test]
fn subsequent_tests_read_the_updated_value() {
    let model = module(
        "analog begin : evaluate \
          real x, steps; \
          x = abs(V(p, n)) + 8.0; \
          steps = 0.0; \
          while (x > 1.0) begin \
            x = x / 2.0; \
            steps = steps + 1.0; \
          end \
          I(p, n) <+ x + 100.0 * steps; \
        end",
    );
    // 8 + v halves until it is at most 1: three steps below 8, four from
    // 8 up to 16, so that at -8 V, 16 V halves to 1 in four.
    for (volts, x, steps) in [(0.0, 1.0, 3.0), (7.0, 0.9375, 4.0), (-8.0, 1.0, 4.0)] {
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        let probes = [volts];
        let inputs = Inputs::new(&probes, &parameters, 300.0);
        let point = model.operating_point(&inputs).unwrap();
        assert_eq!(
            real(point.flows[0].as_ref()),
            x + 100.0 * steps,
            "{volts} V"
        );
        let values = model.graph.evaluate(&inputs).unwrap();
        assert_eq!(result_of(&model, &values, 0), Value::Real(x), "{volts} V");
        assert_eq!(
            result_of(&model, &values, 1),
            Value::Real(steps),
            "{volts} V"
        );
    }
}

/// A first test that is a literal false runs nothing, and a literal true
/// runs until the bound.
#[test]
fn a_literal_condition_decides_the_first_test() {
    let model = module(
        "analog begin : evaluate \
          real acc, i; \
          acc = 5.0; \
          i = 0.0; \
          while (0) begin acc = acc + V(p, n); i = i + 1.0; end \
          I(p, n) <+ acc + i; \
        end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let inputs = Inputs::new(&[3.0], &parameters, 300.0);
    assert_eq!(
        model.operating_point(&inputs).unwrap().flows[0],
        Some(Value::Real(5.0))
    );
    // No result is read: the variables keep their entry values.
    assert!(!model
        .graph
        .nodes()
        .iter()
        .any(|node| matches!(node.kind, NodeKind::LoopResult { .. })));

    let model = module(
        "analog begin : evaluate \
          real i; \
          i = 0.0; \
          while (1) i = i + 1.0; \
          I(p, n) <+ i; \
        end",
    );
    let (id, _) = the_loop(&model);
    let inputs = Inputs::new(&[3.0], &[], 300.0);
    assert_eq!(
        model.operating_point(&inputs),
        Err(EvalError::IterationBound {
            node: id,
            span: model.graph.node(id).site.start
        })
    );
}

/// A loop that finishes at the bound is fine, and one that needs one more
/// iteration is an evaluation failure at the loop.
#[test]
fn the_iteration_bound() {
    let bound = MAX_LOOP_ITERATIONS as f64;
    let model = module(
        "parameter real count = 0.0; \
         analog begin : evaluate \
           real i; \
           i = 0.0; \
           while (i < count) i = i + 1.0; \
           I(p, n) <+ i; \
         end",
    );
    let at = |count: f64| {
        let parameters = model
            .parameter_values(300.0, &[Some(Value::Real(count))])
            .unwrap();
        model.operating_point(&Inputs::new(&[0.0], &parameters, 300.0))
    };
    assert_eq!(at(bound).unwrap().flows[0], Some(Value::Real(bound)));
    let (id, _) = the_loop(&model);
    assert_eq!(
        at(bound + 1.0),
        Err(EvalError::IterationBound {
            node: id,
            span: model.graph.node(id).site.start
        })
    );
    // The error names the loop in the source.
    let error = at(bound + 1.0).unwrap_err();
    assert!(
        error.to_string().starts_with(&format!(
            "the 'while' loop at {id} was still running after {MAX_LOOP_ITERATIONS} iterations"
        )),
        "{error}"
    );
}

/// A statement the loop's path does not reach is not run: a loop that
/// would never exit is fine behind a false condition, and a body in error
/// is an error only when an iteration reaches it.
#[test]
fn only_reached_statements_run() {
    let mut model = module(
        "parameter integer mode = 0; \
         analog begin : evaluate \
           real i; \
           i = 0.0; \
           if (mode == 1) while (1) i = i + 1.0; \
           I(p, n) <+ i + 1.0; \
         end",
    );
    for (mode, expected) in [(0, 1.0), (2, 1.0)] {
        let parameters = model
            .parameter_values(300.0, &[Some(Value::Integer(mode))])
            .unwrap();
        let inputs = Inputs::new(&[0.0], &parameters, 300.0);
        assert_eq!(
            model.operating_point(&inputs).unwrap().flows[0],
            Some(Value::Real(expected))
        );
        assert!(model.jacobian(&inputs).is_ok());
    }
    let parameters = model
        .parameter_values(300.0, &[Some(Value::Integer(1))])
        .unwrap();
    assert!(matches!(
        model.jacobian(&Inputs::new(&[0.0], &parameters, 300.0)),
        Err(JacobianError::Evaluation(EvalError::IterationBound { .. }))
    ));

    // The third iteration leaves the domain of the square root: the body
    // adds `sqrt(1 - i)`, fine at i = 0 and 1, and not at 2.
    let model = module(
        "parameter real count = 0.0; \
         analog begin : evaluate \
           real acc, i; \
           acc = 0.0; \
           i = 0.0; \
           while (i < count) begin acc = acc + sqrt(1.0 - i); i = i + 1.0; end \
           I(p, n) <+ acc; \
         end",
    );
    let at = |count: f64| {
        let parameters = model
            .parameter_values(300.0, &[Some(Value::Real(count))])
            .unwrap();
        model.operating_point(&Inputs::new(&[0.0], &parameters, 300.0))
    };
    assert_eq!(at(0.0).unwrap().flows[0], Some(Value::Real(0.0)));
    assert_eq!(at(2.0).unwrap().flows[0], Some(Value::Real(1.0)));
    assert!(matches!(at(3.0), Err(EvalError::Domain(_))));
    assert!(matches!(at(4.0), Err(EvalError::Domain(_))));
}

/// A variable the body declares is local to the loop, and a read of it
/// before an assignment in the body may need the value a previous
/// evaluation retained: refused, as the same read outside a loop is.
#[test]
fn a_variable_declared_in_the_body_is_not_carried() {
    let source = format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  \
         analog begin : evaluate \
           real i, last; \
           i = 0.0; \
           last = -1.0; \
           while (i < 3.0) begin : body \
             real t = 10.0; \
             t = t + i; \
             last = t; \
             i = i + 1.0; \
           end \
           I(p, n) <+ last; \
         end\nendmodule\n"
    );
    let tree = common::tree(&source);
    let diagnostics = Lowerer::new().lower(&tree).unwrap_err().to_string();
    // `t = t + i` only passes the old value on; `last = t` observes it.
    let (line, column) = common::line_column(&source, "last = t", 0);
    assert_eq!(
        diagnostics,
        format!(
            "<string>:{line}:{}: error[unsupported_operation]: 't' may read a value retained from a previous analog evaluation (LRM 3.2, 5.3.2)",
            column + 7
        )
    );
}

/// A loop in a loop: the inner one starts again from the current value of
/// the outer one's variables at each of its iterations.
#[test]
fn a_loop_in_a_loop() {
    let model = module(
        "parameter real size = 3.0; \
         analog begin : evaluate \
           real acc, i, j; \
           acc = 0.0; \
           i = 0.0; \
           j = 0.0; \
           while (i < size) begin \
             j = 0.0; \
             while (j < size) begin \
               acc = acc + 1.0; \
               j = j + 1.0; \
             end \
             i = i + 1.0; \
           end \
           I(p, n) <+ acc + 1000.0 * i + 100.0 * j; \
         end",
    );
    // The inner loop leaves j at size each time, and the outer leaves i there.
    for size in [0.0, 1.0, 2.0, 4.0] {
        let (flow, _) = point(&model, 0.0, size);
        assert_eq!(flow, size * size + 1000.0 * size + 100.0 * size, "{size}");
    }
    let loops = model
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Loop(_)))
        .count();
    assert_eq!(loops, 2);
}

/// The loop of a parameter-scaling block, as a compact model writes one: a
/// counter counts to a parameter's value, and each iteration adds a term
/// that reads the voltage and the counter.
#[test]
fn a_scaling_loop_under_a_conditional() {
    let model = module(
        "parameter real fingers = 4.0, pitch = 0.2; \
         parameter integer stress = 1; \
         analog begin : evaluate \
           real sum, k, v; \
           v = V(p, n); \
           sum = 0.0; \
           k = 0.0; \
           if ((stress == 1) && (fingers > 0.5)) begin \
             while (k < (fingers - 0.5)) begin \
               sum = sum + 1.0 / (pitch + v + k * (pitch + v)); \
               k = k + 1.0; \
             end \
           end \
           I(p, n) <+ sum; \
         end",
    );
    let terms = |fingers: f64, stress: i32, volts: f64| {
        let mut sum = 0.0;
        if stress == 1 {
            let mut k = 0.0;
            while k < fingers - 0.5 {
                sum += 1.0 / (0.2 + volts + k * (0.2 + volts));
                k += 1.0;
            }
        }
        sum
    };
    for (fingers, stress, volts) in [
        (0.0, 1, 0.0),
        (1.0, 1, 0.1),
        (1.0, 0, 0.1),
        (4.0, 1, 0.3),
        (10.0, 1, -0.1),
        (4.0, 2, 0.3),
    ] {
        let parameters = model
            .parameter_values(
                300.0,
                &[
                    Some(Value::Real(fingers)),
                    None,
                    Some(Value::Integer(stress)),
                ],
            )
            .unwrap();
        let probes = [volts];
        let inputs = Inputs::new(&probes, &parameters, 300.0);
        let flow = real(model.operating_point(&inputs).unwrap().flows[0].as_ref());
        let expected = terms(fingers, stress, volts);
        assert!(
            (flow - expected).abs() <= 1e-12 * expected.abs().max(1.0),
            "{fingers} fingers, stress {stress}, {volts} V: {flow} is not {expected}"
        );
    }
}

/// The derivative through a loop is the chain rule over the iterations
/// that ran: exact against the hand-derived slope, and within a central
/// difference where the step leaves the count of iterations unchanged.
#[test]
fn the_derivative_through_a_loop_matches_a_finite_difference() {
    let mut model = module(&format!("parameter real count = 4.0; {SUM}"));
    // d(sum)/dv = count, and the current out of n is its negation.
    let mut jacobian = |volts: f64, count: f64| {
        let parameters = model
            .parameter_values(300.0, &[Some(Value::Real(count))])
            .unwrap();
        model
            .jacobian(&Inputs::new(&[volts], &parameters, 300.0))
            .unwrap()
    };
    for count in [1.0, 2.0, 5.0, 12.0] {
        let found = jacobian(0.5, count);
        assert_eq!(found.conductance[0], [count, -count], "{count} iterations");
        assert_eq!(found.capacitance[0], [0.0, 0.0]);
        conserved(&found.conductance);
        let h = 1e-6;
        let (plus, minus) = (jacobian(0.5 + h, count), jacobian(0.5 - h, count));
        let slope = (real(plus.point.currents[0].as_ref())
            - real(minus.point.currents[0].as_ref()))
            / (2.0 * h);
        assert!(
            (slope - found.conductance[0][0]).abs() <= 1e-6 * count,
            "{slope} against {}",
            found.conductance[0][0]
        );
    }
}

/// A carried value that depends on the voltage keeps its derivative through
/// the iterations it was updated in: halving `v` three times leaves `v / 8`
/// with slope `1 / 8`, where the step changes neither the count of
/// iterations nor which they are.
#[test]
fn a_voltage_dependent_carried_value_keeps_its_slope() {
    let mut model = module(
        "analog begin : evaluate \
          real x, steps; \
          x = V(p, n) + 8.0; \
          steps = 0.0; \
          while (x > 1.0) begin \
            x = x / 2.0; \
            steps = steps + 1.0; \
          end \
          I(p, n) <+ x; \
        end",
    );
    let mut at = |volts: f64| {
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        let probes = [volts];
        let inputs = Inputs::new(&probes, &parameters, 300.0);
        let flow = real(model.operating_point(&inputs).unwrap().flows[0].as_ref());
        let slope = model.jacobian(&inputs).unwrap().conductance[0][0];
        (flow, slope)
    };
    // From 8 + v the loop halves while above 1: three steps up to 8,
    // four from 8 to 16, so that 11 halves to 11 / 16 and 15 to 15 / 16.
    let (flow, slope) = at(0.0);
    assert_eq!((flow, slope), (1.0, 0.125));
    let (flow, slope) = at(3.0);
    assert!((flow - 11.0 / 16.0).abs() <= 1e-15 && slope == 0.0625);
    let h = 1e-6;
    let difference = (at(3.0 + h).0 - at(3.0 - h).0) / (2.0 * h);
    assert!(
        (difference - slope).abs() <= 1e-9,
        "{difference} against {slope}"
    );
    let (flow, slope) = at(8.0);
    assert!((flow - 1.0).abs() <= 1e-15 && slope == 0.0625);
    let (flow, slope) = at(7.0);
    assert!((flow - 0.9375).abs() <= 1e-15 && slope == 0.0625);
}

/// Every column of the matrix sums to zero over the nets, and every row.
fn conserved(matrix: &[Vec<f64>]) {
    let largest = matrix.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let limit = 1e-12 * largest;
    for column in 0..matrix[0].len() {
        let sum: f64 = matrix.iter().map(|row| row[column]).sum();
        assert!(sum.abs() <= limit, "column {column} sums to {sum}");
    }
    for (row, entries) in matrix.iter().enumerate() {
        let sum: f64 = entries.iter().sum();
        assert!(sum.abs() <= limit, "row {row} sums to {sum}");
    }
}

/// A loop that reads a `ddt` has no split, as any other use of one outside
/// the charge of a flow: the flow keeps its operating point, where `ddt`
/// is zero, and the error names the loop's result.
#[test]
fn a_loop_that_reads_ddt_cannot_be_split() {
    let mut model = module(
        "parameter real count = 3.0; \
         analog begin : evaluate \
           real acc, i, q; \
           q = ddt(V(p, n)); \
           acc = 0.0; \
           i = 0.0; \
           while (i < count) begin acc = acc + q; i = i + 1.0; end \
           I(p, n) <+ acc; \
         end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let inputs = Inputs::new(&[1.0], &parameters, 300.0);
    assert_eq!(
        model.operating_point(&inputs).unwrap().flows[0],
        Some(Value::Real(0.0)),
        "ddt is zero at an operating point"
    );
    let (id, _) = the_loop(&model);
    let result = model
        .graph
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(at, node)| match &node.kind {
            NodeKind::LoopResult { of, index } if *of == id && *index == 0 => {
                Some(NodeId::from_index(at))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(
        model.jacobian(&inputs),
        Err(JacobianError::Split(FlowSplitError {
            flow: model.flows[0].unwrap(),
            at: result,
            span: model.graph.node(result).site.start,
        }))
    );
}

/// The inspection of every node runs the loop and then shows the body at
/// the exit test: the carried variables at the values they leave with, the
/// condition false, and the count of iterations in the loop's node.
#[test]
fn inspecting_every_node_runs_the_loop() {
    let model = module(&format!("parameter real count = 3.0; {SUM}"));
    let (id, this) = the_loop(&model);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let inputs = Inputs::new(&[1.0], &parameters, 300.0);
    let values = model.graph.evaluate(&inputs).unwrap();
    assert_eq!(values[id.index()], Value::Integer(3));
    assert_eq!(values[this.condition.index()], Value::Integer(0));
    for (index, carried) in this.carried.iter().enumerate() {
        assert_eq!(
            values[carried.placeholder.index()],
            result_of(&model, &values, index),
            "the placeholder holds the exit value"
        );
    }
    // acc after three iterations of v + i at 1 V is 6, and one more from
    // i = 3 would make 10: the body is shown at the exit test.
    assert_eq!(result_of(&model, &values, 0), Value::Real(6.0));
    assert_eq!(values[this.carried[0].updated.index()], Value::Real(10.0));
    // Along the voltage the result has the slope of three iterations, and
    // the body at the exit test the slope a fourth would have.
    let tangents = model.graph.tangents(&inputs, &[1.0]).unwrap();
    assert_eq!(tangents.value(id), &Value::Integer(3));
    let result = model
        .graph
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(at, node)| match &node.kind {
            NodeKind::LoopResult { index: 0, .. } => Some(NodeId::from_index(at)),
            _ => None,
        })
        .unwrap();
    assert_eq!(tangents.slope(result), 3.0);
    assert_eq!(tangents.slope(this.carried[0].updated), 4.0);
    assert_eq!(tangents.slope(id), 0.0);
}

/// The test and the body can be any statement: an `if` inside the body
/// merges the arms, and the carried variable is the value the selected
/// arm leaves.
#[test]
fn an_if_inside_the_body_assigns_on_its_selected_arm() {
    let model = module(
        "parameter real count = 5.0; \
         analog begin : evaluate \
           real acc, i; \
           acc = 0.0; \
           i = 0.0; \
           while (i < count) begin \
             if (V(p, n) > 0.5) acc = acc + 1.0; \
             else acc = acc + 10.0; \
             i = i + 1.0; \
           end \
           I(p, n) <+ acc; \
         end",
    );
    for (volts, expected) in [(1.0, 5.0), (0.5, 50.0), (0.0, 50.0), (-1.0, 50.0)] {
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        let probes = [volts];
        let inputs = Inputs::new(&probes, &parameters, 300.0);
        assert_eq!(
            model.operating_point(&inputs).unwrap().flows[0],
            Some(Value::Real(expected)),
            "{volts} V"
        );
    }
}
