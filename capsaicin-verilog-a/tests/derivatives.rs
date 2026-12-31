//! The derivatives of the smoke-test models on disk and of short modules
//! written here, through `Model::split_flows` and `Model::jacobian`: the
//! resistive part and the charge of each flow, their derivatives with
//! respect to the voltage inputs and to the potential of each net, checked
//! against hand-derived values and against central differences, with the
//! tolerances written in each test. Every file under `tests/fixtures/smoke/`
//! was written for this repository.

mod common;

use capsaicin_verilog_a::graph::{Inputs, NodeId, NodeKind, Simparam, Value};
use capsaicin_verilog_a::{
    EvalError, FlowSplitError, Function, Jacobian, JacobianError, Model, Type, UnaryOp,
};
use common::model::{conserved, lower_fixture, one_model};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

/// Boltzmann's constant, in J/K, and the elementary charge, in C: the `k`
/// and `q` of `$vt`, the NIST 1998 values of Annex D.2 that
/// `Constants::default` uses.
const K: f64 = 1.3806503e-23;
const Q: f64 = 1.602176462e-19;

/// The module `m(p, n)` of `electrical` nets with `body`, lowered.
fn module(body: &str) -> Model {
    one_model(&common::tree(&format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n{body}\nendmodule\n"
    )))
}

/// The module `m(a, c, p, n)` with four nets, for branches that cross.
fn four_nets(body: &str) -> Model {
    one_model(&common::tree(&format!(
        "{ELECTRICAL}module m(a, c, p, n);\n  inout a, c, p, n;\n  electrical a, c, p, n;\n{body}\nendmodule\n"
    )))
}

/// The parameters of the resistor in the order it declares them.
fn resistor_values(resistance: f64, tc1: f64, series: i32) -> Vec<Value> {
    vec![
        Value::Real(resistance),
        Value::Real(tc1),
        Value::Integer(series),
        Value::String("smoke_resistor".to_string()),
    ]
}

/// The Jacobian of `model` with the parameters at their defaults.
fn jacobian_at(
    model: &mut Model,
    voltages: &[f64],
    temperature: f64,
) -> capsaicin_verilog_a::Jacobian {
    let parameters = model
        .parameter_values(temperature, &[])
        .unwrap_or_else(|error| panic!("{error}"));
    model
        .jacobian(&Inputs::new(voltages, &parameters, temperature))
        .unwrap_or_else(|error| panic!("{error}"))
}

fn real(value: &Value) -> f64 {
    match value {
        Value::Real(x) => *x,
        other => panic!("a real, found {other:?}"),
    }
}

/// The flow of the one branch of a model at `voltages`, with the given
/// parameters.
fn flow(model: &Model, voltages: &[f64], parameters: &[Value], temperature: f64) -> f64 {
    real(
        model
            .operating_point(&Inputs::new(voltages, parameters, temperature))
            .unwrap_or_else(|error| panic!("{error}"))
            .flows[0]
            .as_ref()
            .unwrap(),
    )
}

/// The central difference of the flow with a step that keeps six digits.
fn difference(
    model: &Model,
    voltages: &[f64],
    parameters: &[Value],
    temperature: f64,
    k: usize,
) -> f64 {
    let h = 1e-6 * voltages[k].abs().max(1.0);
    let at = |delta: f64| {
        let mut voltages = voltages.to_vec();
        voltages[k] += delta;
        flow(model, &voltages, parameters, temperature)
    };
    (at(h) - at(-h)) / (2.0 * h)
}

/// Within one part in a million of the expected value, the error a central
/// difference with a step of one millionth of the voltage carries.
fn near(actual: f64, expected: f64) {
    near_at(actual, expected, "")
}

fn near_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1e-6 * expected.abs().max(1e-9),
        "{what}: {actual} is not {expected}"
    );
}

/// Equal to the last digit: an analytic derivative against the graph's.
/// The tolerance is relative to the expected value, so an expected zero
/// admits only zero.
fn exact(actual: f64, expected: f64) {
    exact_at(actual, expected, "")
}

fn exact_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1e-12 * expected.abs(),
        "{what}: {actual} is not {expected}"
    );
}

fn zero(actual: f64) {
    assert!(actual == 0.0, "{actual} is not zero");
}

/// The resistive derivative and the charge derivative of the current out of
/// the net called `name`.
fn current(
    jacobian: &capsaicin_verilog_a::Jacobian,
    model: &Model,
    name: &str,
) -> (Vec<f64>, Vec<f64>) {
    let current = jacobian.currents[model.net(name).unwrap()]
        .as_ref()
        .unwrap();
    (current.resistive.clone(), current.charge.clone())
}

/// The shape of a node over the inputs, as `V0`, `(* c V0)`.
fn shape(model: &Model, node: NodeId) -> String {
    match &model.graph.node(node).kind {
        NodeKind::Input(input) => match input {
            capsaicin_verilog_a::Input::Voltage(index) => format!("V{index}"),
            capsaicin_verilog_a::Input::Parameter(index) => model.parameters[*index].name.clone(),
            capsaicin_verilog_a::Input::Temperature => "$temperature".to_string(),
            capsaicin_verilog_a::Input::Mfactor => "$mfactor".to_string(),
            capsaicin_verilog_a::Input::Dynamic => "(dynamic)".to_string(),
            capsaicin_verilog_a::Input::Flow(index) => format!("I{index}"),
            capsaicin_verilog_a::Input::Given(index) => {
                format!("(given {})", model.parameters[*index].name)
            }
            capsaicin_verilog_a::Input::Connected(index) => {
                format!("($port_connected {})", model.nets[model.ports[*index]].name)
            }
        },
        NodeKind::Integer(i) => i.to_string(),
        NodeKind::Real(x) => format!("{x:?}"),
        NodeKind::Unary(op, a) => format!("({} {})", op.symbol(), shape(model, *a)),
        NodeKind::Binary(op, a, b) => format!(
            "({} {} {})",
            op.symbol(),
            shape(model, *a),
            shape(model, *b)
        ),
        NodeKind::ToReal(a) => format!("(to_real {})", shape(model, *a)),
        NodeKind::ToInteger(a) => format!("(to_integer {})", shape(model, *a)),
        NodeKind::NetSum(terms) => format!(
            "(net_sum {})",
            terms
                .iter()
                .map(|&a| shape(model, a))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        NodeKind::Call(function, args) => format!(
            "({} {})",
            function.name(),
            args.iter()
                .map(|a| shape(model, *a))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } => format!(
            "(?: {} {} {})",
            shape(model, *condition),
            shape(model, *then),
            shape(model, *otherwise)
        ),
        NodeKind::Ddt(a) => format!("(ddt {})", shape(model, *a)),
        NodeKind::Carried { index } => format!("(carried {index})"),
        NodeKind::Loop(this) => format!(
            "(while {})",
            std::iter::once(this.condition)
                .chain(this.carried.iter().map(|carried| carried.updated))
                .map(|node| shape(model, node))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        NodeKind::LoopResult { of, index } => format!("(after {of} {index})"),
        NodeKind::SimparamAbsent { name } => format!("($simparam_absent {name:?})"),
        NodeKind::Simparam { name, fallback } => format!(
            "($simparam {}{})",
            match name {
                capsaicin_verilog_a::graph::SimparamName::Literal(name) => format!("{name:?}"),
                capsaicin_verilog_a::graph::SimparamName::Parameter(index) =>
                    model.parameters[*index].name.clone(),
            },
            fallback
                .map(|fallback| format!(" {}", shape(model, fallback)))
                .unwrap_or_default()
        ),
    }
}

/// `V / r`: the resistor of `resistor.va` is `v / (count * r * (1 + tc1 *
/// ($temperature - 273.15)))`, so its derivative with respect to the branch
/// voltage is the series conductance, at every bias, and nothing else
/// moves it. Tolerance: exact for the analytic value, one part in a
/// million against the difference.
#[test]
fn the_resistor_jacobian_is_the_series_conductance_at_every_bias() {
    let mut model = lower_fixture("resistor.va");
    let branch = model.branch("res").unwrap();
    for (volts, resistance, tc1, series, temperature) in [
        (1.0, 1.0e3, 0.0, 1, 300.0),
        (-0.5, 1.0e3, 0.0, 1, 273.15),
        (2.0, 50.0, 0.0, 3, 300.0),
        (1.5, 1.0e3, 0.01, 2, 373.15),
        (0.0, 1.0e3, 0.0, 1, 300.0),
        (-3.3, 2.2e6, -0.05, 7, 400.0),
    ] {
        let parameters = resistor_values(resistance, tc1, series);
        let voltages = [volts];
        let conductance =
            1.0 / (f64::from(series) * resistance * (1.0 + tc1 * (temperature - 273.15)));
        let jacobian = model
            .jacobian(&Inputs::new(&voltages, &parameters, temperature))
            .unwrap_or_else(|error| panic!("{error}"));
        let flow = jacobian.flows[branch].as_ref().unwrap();
        exact(flow.resistive[0], conductance);
        assert_eq!(flow.charge.len(), 1);
        zero(flow.charge[0]);
        exact(
            jacobian.conductance[model.net("p").unwrap()][0],
            conductance,
        );
        exact(
            jacobian.conductance[model.net("p").unwrap()][1],
            -conductance,
        );
        exact(
            jacobian.conductance[model.net("n").unwrap()][0],
            -conductance,
        );
        exact(
            jacobian.conductance[model.net("n").unwrap()][1],
            conductance,
        );
        for row in &jacobian.capacitance {
            assert!(
                row.iter().all(|entry| *entry == 0.0),
                "a resistor has no charge"
            );
        }
        near(
            flow.resistive[0],
            difference(&model, &voltages, &parameters, temperature, 0),
        );
        conserved(&jacobian.conductance);
        conserved(&jacobian.capacitance);
        // The operating point comes with the derivatives, and the parts are
        // the flow itself: the resistor reads no ddt.
        let expected =
            volts / (f64::from(series) * resistance * (1.0 + tc1 * (temperature - 273.15)));
        exact(
            real(jacobian.point.flows[branch].as_ref().unwrap()),
            expected,
        );
        let parts = model.flow_parts[branch].unwrap();
        assert_eq!(parts.resistive, model.flows[branch]);
        assert_eq!(parts.charge, None);
    }
}

/// `is * (exp(vd / (n * vt)) - 1)`: the diode of `diode.va` has the
/// derivative `is / (n * vt) * exp(vd / (n * vt))`, with `vt = k * T / q`.
/// Tolerance: 1e-12 relative to the analytic slope, including in reverse
/// bias, and 1e-6 relative to the central difference where it resolves
/// the change in current.
#[test]
fn the_diode_jacobian_is_the_slope_of_the_exponential() {
    let mut model = lower_fixture("diode.va");
    let branch = model.branch("jd").unwrap();
    for (volts, saturation, emission, temperature) in [
        (0.6, 1.0e-14, 1.0, 300.0),
        (-0.2, 1.0e-14, 1.0, 300.0),
        (0.5, 1.0e-12, 2.0, 350.0),
        (0.0, 1.0e-14, 1.0, 273.15),
        (0.3, 1.0e-15, 1.5, 400.0),
        (-1.5, 1.0e-14, 1.0, 300.0),
    ] {
        let parameters = [Value::Real(saturation), Value::Real(emission)];
        let voltages = [volts];
        let vt = K * temperature / Q;
        let slope = saturation / (emission * vt) * (volts / (emission * vt)).exp();
        let jacobian = model
            .jacobian(&Inputs::new(&voltages, &parameters, temperature))
            .unwrap_or_else(|error| panic!("{error}"));
        let flow = jacobian.flows[branch].as_ref().unwrap();
        exact(flow.resistive[0], slope);
        // At -1.5 V both samples round to -is. The exponential still
        // gives a nonzero slope, checked above against the analytic value.
        if volts != -1.5 {
            let sampled = difference(&model, &voltages, &parameters, temperature, 0);
            assert!((flow.resistive[0] - sampled).abs() <= 1e-6 * sampled.abs());
        }
        zero(flow.charge[0]);
        let (out_a, out_c) = current(&jacobian, &model, "a");
        let (out_c2, _) = current(&jacobian, &model, "c");
        exact(out_a[0], slope);
        exact(out_c2[0], -slope);
        zero(out_c[0]);
        conserved(&jacobian.conductance);
        conserved(&jacobian.capacitance);
    }
    // Where the current is not finite, the Jacobian is not either, and
    // says so the way the operating point does.
    let parameters = [Value::Real(1.0e-14), Value::Real(1.0)];
    let span = model.contributions[0].site.start;
    assert_eq!(
        model.jacobian(&Inputs::new(&[20.0], &parameters, 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteFlow {
            node: model.flows[branch].unwrap(),
            span,
        }))
    );
}

/// The capacitor of `capacitor.va` is `ddt(c * V) + leak * V`: its charge
/// is `c * V`, with derivative `c`, and its resistive part `leak * V`, with
/// derivative `leak`. The flow node is the sum the lowering made, and the
/// parts are its operands. Tolerance: exact.
#[test]
fn the_capacitor_is_a_charge_and_a_leak() {
    let mut model = lower_fixture("capacitor.va");
    assert_eq!(model.flow_parts.len(), 0, "nothing is split until asked");
    model.split_flows().unwrap();
    let parts = model.flow_parts[0].unwrap();
    // Each part carries the multiplier of the instance (LRM 6.3.6).
    assert_eq!(
        shape(&model, parts.resistive.unwrap()),
        "(* $mfactor (* leak V0))"
    );
    assert_eq!(
        shape(&model, parts.charge.unwrap()),
        "(* $mfactor (* c V0))"
    );
    assert_eq!(model.current_parts.len(), model.nets.len());
    for (capacitance, leak, volts) in [
        (1.0e-12, 1.0e-3, 2.0),
        (3.3e-9, 0.0, -1.5),
        (1.0e-15, 2.5e-6, 0.0),
        (4.7e-11, 1.0e-1, 0.25),
    ] {
        let parameters = [Value::Real(capacitance), Value::Real(leak)];
        let voltages = [volts];
        let jacobian = model
            .jacobian(&Inputs::new(&voltages, &parameters, 300.0))
            .unwrap_or_else(|error| panic!("{error}"));
        let flow = jacobian.flows[0].as_ref().unwrap();
        assert_eq!(flow.resistive[0], leak);
        assert_eq!(flow.charge[0], capacitance);
        let (out_p, charge_p) = current(&jacobian, &model, "p");
        let (out_n, charge_n) = current(&jacobian, &model, "n");
        exact(out_p[0], leak);
        exact(out_n[0], -leak);
        exact(charge_p[0], capacitance);
        exact(charge_n[0], -capacitance);
        conserved(&jacobian.conductance);
        conserved(&jacobian.capacitance);
        // The values: the charge is c * V, the resistive current leak * V,
        // and at the operating point ddt is zero.
        let inputs = Inputs::new(&voltages, &parameters, 300.0);
        let values = model.graph.evaluate(&inputs).unwrap();
        exact(
            real(&values[parts.charge.unwrap().index()]),
            capacitance * volts,
        );
        exact(
            real(&values[parts.resistive.unwrap().index()]),
            leak * volts,
        );
        exact(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            leak * volts,
        );
        near(
            flow.resistive[0],
            difference(&model, &voltages, &parameters, 300.0, 0),
        );
    }
}

/// The same charge reached through a variable, a subtraction, a constant
/// scale, a division and a contribution against the branch: the capacitance
/// out of p is `k * c` for a scale or sign `k`, and nothing is resistive.
/// Tolerance: exact.
#[test]
fn a_charge_reached_through_a_variable_a_sign_or_a_scale_is_the_same_charge() {
    for (body, k, charge_shape) in [
        (
            "real q; q = c * V(p, n); I(p, n) <+ ddt(q);",
            1.0,
            Some("(* c V0)"),
        ),
        (
            "I(p, n) <+ 0.0 - ddt(c * V(p, n));",
            -1.0,
            Some("(- (* c V0))"),
        ),
        (
            "I(p, n) <+ 2.0 * ddt(c * V(p, n));",
            2.0,
            Some("(* 2.0 (* c V0))"),
        ),
        (
            "I(p, n) <+ ddt(c * V(p, n)) / 4.0;",
            0.25,
            Some("(/ (* c V0) 4.0)"),
        ),
        ("I(n, p) <+ ddt(c * V(p, n));", -1.0, Some("(* c (- V0))")),
        (
            "real q; q = 3.0; I(p, n) <+ q * ddt(c * V(p, n)) - 5.0 * ddt(2.0 * c * V(p, n));",
            -7.0,
            None,
        ),
    ] {
        let mut model = module(&format!(
            "parameter real c = 2.0e-12; analog begin : evaluate\n{body}\nend"
        ));
        model.split_flows().unwrap();
        let parts = model.flow_parts[0].unwrap();
        assert!(
            parts
                .resistive
                .map(|node| shape(&model, node))
                .is_none_or(|shape| shape == "(* $mfactor 0.0)"),
            "{body}: {:?}",
            parts.resistive.map(|node| shape(&model, node))
        );
        if let Some(expected) = charge_shape {
            assert_eq!(
                shape(&model, parts.charge.unwrap()),
                format!("(* $mfactor {expected})"),
                "{body}"
            );
        }
        let parameters = [Value::Real(2.0e-12)];
        let jacobian = model
            .jacobian(&Inputs::new(&[0.9], &parameters, 300.0))
            .unwrap_or_else(|error| panic!("{body}: {error}"));
        exact(jacobian.flows[0].as_ref().unwrap().charge[0], k * 2.0e-12);
        zero(jacobian.flows[0].as_ref().unwrap().resistive[0]);
        // The net the branch runs from carries the charge, the net it runs
        // to its negation.
        let charge_out = |net: &str| current(&jacobian, &model, net).1[0];
        let (from, to) = if model.branches[0].plus == model.net("p").unwrap() {
            ("p", "n")
        } else {
            ("n", "p")
        };
        exact(charge_out(from), k * 2.0e-12);
        exact(charge_out(to), -k * 2.0e-12);
        conserved(&jacobian.capacitance);
        assert_eq!(
            jacobian.point.flows[0],
            Some(Value::Real(0.0)),
            "ddt is zero at the operating point"
        );
    }
    // A resistor beside the capacitor keeps its own part.
    let mut model = module(
        "parameter real c = 1.0p, r = 1.0k;
         analog begin I(p, n) <+ ddt(c * V(p, n)); I(p, n) <+ V(p, n) / r; end",
    );
    let jacobian = jacobian_at(&mut model, &[0.3], 300.0);
    exact(jacobian.flows[0].as_ref().unwrap().resistive[0], 1.0e-3);
    exact(jacobian.flows[0].as_ref().unwrap().charge[0], 1.0e-12);
}

/// A `ddt` multiplied by a voltage, two `ddt` multiplied, a `ddt` of a
/// `ddt` and a function of a `ddt` have no resistive part and charge: the
/// split is an error that names the flow and the node, and the model keeps
/// its operating point.
#[test]
fn a_flow_that_cannot_be_split_is_an_error_and_keeps_its_operating_point() {
    for (body, at_shape) in [
        (
            "I(p, n) <+ V(p, n) * ddt(c * V(p, n));",
            "(* V0 (ddt (* c V0)))",
        ),
        (
            "I(p, n) <+ ddt(V(p, n)) * ddt(2.0 * V(p, n));",
            "(* (ddt V0) (ddt (* 2.0 V0)))",
        ),
        ("I(p, n) <+ ddt(ddt(V(p, n)));", "(ddt (ddt V0))"),
        ("I(p, n) <+ abs(ddt(V(p, n)));", "(abs (ddt V0))"),
        (
            "I(p, n) <+ exp(ddt(V(p, n)) * 0.0);",
            "(exp (* (ddt V0) 0.0))",
        ),
        (
            "I(p, n) <+ (ddt(V(p, n)) > 0.0) ? V(p, n) : 1.0;",
            "(?: (> (ddt V0) 0.0) V0 1.0)",
        ),
    ] {
        let mut model = module(&format!("parameter real c = 1.0p; analog {body}"));
        let flow = model.flows[0].unwrap();
        let at = (0..model.graph.len())
            .map(NodeId::from_index)
            .find(|id| shape(&model, *id) == at_shape)
            .unwrap_or_else(|| panic!("{body}: no node {at_shape}"));
        let span = model.graph.node(at).site.start;
        let expected = FlowSplitError { flow, at, span };
        assert_eq!(model.split_flows(), Err(expected), "{body}");
        assert_eq!(
            model.jacobian(&Inputs::new(&[0.7], &[Value::Real(1.0e-12)], 300.0)),
            Err(JacobianError::Split(expected)),
            "{body}"
        );
        assert!(model.flow_parts.is_empty() && model.current_parts.is_empty());
        let point = model
            .operating_point(&Inputs::new(&[0.7], &[Value::Real(1.0e-12)], 300.0))
            .unwrap_or_else(|error| panic!("{body}: {error}"));
        assert!(real(point.flows[0].as_ref().unwrap()).is_finite(), "{body}");
    }
}

/// At the switching point a derivative follows the arm the value takes,
/// and an arm that is not selected, with a singularity or an argument out
/// of its domain, is not differentiated, as `operating_point` does not
/// evaluate it. Tolerance: exact.
#[test]
fn a_derivative_follows_the_selected_arm_at_the_switching_point() {
    // The logarithm of a negative voltage: selected only for V < 0.
    let mut model = module(
        "analog if (V(p, n) > 0.0) I(p, n) <+ V(p, n) * V(p, n); else I(p, n) <+ ln(-V(p, n));",
    );
    for (volts, expected, point) in [
        (1.0, 2.0, 1.0),
        (0.5, 1.0, 0.25),
        (-0.5, -2.0, 0.5f64.ln()),
        (-2.0, -0.5, 2.0f64.ln()),
    ] {
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        exact(jacobian.flows[0].as_ref().unwrap().resistive[0], expected);
        near(
            jacobian.flows[0].as_ref().unwrap().resistive[0],
            difference(&model, &[volts], &[], 300.0, 0),
        );
        exact(real(jacobian.point.flows[0].as_ref().unwrap()), point);
    }
    // The square root of zero is singular: it is selected at V = 0 by `>=`
    // and refused, and skipped by `>`.
    let mut selected = module("analog I(p, n) <+ (V(p, n) >= 0.0) ? sqrt(V(p, n)) : 1.0;");
    selected.split_flows().unwrap();
    let part = selected.flow_parts[0].unwrap().resistive.unwrap();
    let span = selected.graph.node(part).site.start;
    assert_eq!(
        selected.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
            node: part,
            span
        }))
    );
    exact(
        jacobian_at(&mut selected, &[0.25], 300.0).flows[0]
            .as_ref()
            .unwrap()
            .resistive[0],
        1.0,
    );
    let mut skipped = module("analog I(p, n) <+ (V(p, n) > 0.0) ? sqrt(V(p, n)) : 1.0;");
    let jacobian = jacobian_at(&mut skipped, &[0.0], 300.0);
    exact(jacobian.flows[0].as_ref().unwrap().resistive[0], 0.0);
    exact(real(jacobian.point.flows[0].as_ref().unwrap()), 1.0);
    // A division that the condition keeps away from zero.
    let mut inverse = module("analog I(p, n) <+ (V(p, n) > 0.5) ? 1.0 / V(p, n) : V(p, n);");
    for (volts, expected, point) in [
        (0.0, 1.0, 0.0),
        (0.5, 1.0, 0.5),
        (0.7, -1.0 / 0.49, 1.0 / 0.7),
    ] {
        let jacobian = jacobian_at(&mut inverse, &[volts], 300.0);
        near(jacobian.flows[0].as_ref().unwrap().resistive[0], expected);
        near(real(jacobian.point.flows[0].as_ref().unwrap()), point);
    }
    // A flow that is not finite where it is selected is refused as at an
    // operating point, and skipped where it is not.
    let mut guarded =
        module("analog if (V(p, n) > 0.0) I(p, n) <+ 3.0; else I(p, n) <+ V(p, n) / V(p, n);");
    assert!(matches!(
        guarded.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteFlow { .. }))
    ));
    let jacobian = jacobian_at(&mut guarded, &[1.0], 300.0);
    exact(jacobian.flows[0].as_ref().unwrap().resistive[0], 0.0);
    exact(real(jacobian.point.flows[0].as_ref().unwrap()), 3.0);
    // A constant condition, as the lowering requires for ddt, selects once
    // and both charges are kept.
    let mut integrated = module("parameter integer integrate = 1; parameter real c = 1.0p; analog I(p, n) <+ (integrate) ? ddt(c * V(p, n)) : 0.0;");
    let jacobian = jacobian_at(&mut integrated, &[0.0], 300.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().charge[0], 1.0e-12);
    let mut off = module("parameter integer integrate = 0; parameter real c = 1.0p; analog I(p, n) <+ (integrate) ? ddt(c * V(p, n)) : 0.0;");
    let jacobian = jacobian_at(&mut off, &[0.0], 300.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().charge[0], 0.0);
}

/// `abs`, `min` and `max` at the discontinuity are their equivalences of
/// LRM 4.3.1: `(x > 0) ? x : -x`, `(x < y) ? x : y` and `(x > y) ? x : y`,
/// so at zero and on a tie the derivative is the negation's or the second
/// operand's. Tolerance: exact.
#[test]
fn abs_min_and_max_at_the_discontinuity_take_the_second_operand() {
    let mut model = module("analog I(p, n) <+ abs(V(p, n));");
    for (volts, expected) in [(0.0, -1.0), (0.5, 1.0), (-0.5, -1.0)] {
        exact(
            jacobian_at(&mut model, &[volts], 300.0).flows[0]
                .as_ref()
                .unwrap()
                .resistive[0],
            expected,
        );
    }
    let mut model =
        module("analog I(p, n) <+ min(V(p, n), 0.5 * V(p, n)) + max(V(p, n), 0.5 * V(p, n));");
    for (volts, expected) in [(0.0, 1.0), (0.2, 1.5), (-0.2, 1.5)] {
        exact(
            jacobian_at(&mut model, &[volts], 300.0).flows[0]
                .as_ref()
                .unwrap()
                .resistive[0],
            expected,
        );
    }
    let mut model = module("analog I(p, n) <+ min(V(p, n), 0.5) + max(V(p, n), -0.5);");
    for (volts, expected) in [(0.5, 1.0), (-0.5, 1.0), (0.7, 1.0), (-0.7, 1.0), (0.0, 2.0)] {
        exact_at(
            jacobian_at(&mut model, &[volts], 300.0).flows[0]
                .as_ref()
                .unwrap()
                .resistive[0],
            expected,
            &format!("at {volts}"),
        );
    }
}

/// Integer and truth-valued results, `floor` and `ceil` have derivative
/// zero, and an integer parameter scales a voltage as a constant. Tolerance:
/// exact.
#[test]
fn integer_truth_and_step_results_have_derivative_zero() {
    let mut model = module("analog I(p, n) <+ (V(p, n) > 0.5) ? V(p, n) : 2.0 * V(p, n) + floor(V(p, n)) + 1.0 * (V(p, n) == 0.0) + ceil(V(p, n));");
    for (volts, expected) in [(0.3, 2.0), (0.7, 1.0)] {
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        exact(jacobian.flows[0].as_ref().unwrap().resistive[0], expected);
    }
    let mut model =
        module("parameter integer count = 3; analog I(p, n) <+ count * V(p, n) + V(p, n) * count;");
    exact(
        jacobian_at(&mut model, &[0.7], 300.0).flows[0]
            .as_ref()
            .unwrap()
            .resistive[0],
        6.0,
    );
    let mut model =
        module("analog begin : rounded integer k; k = V(p, n); I(p, n) <+ k + 0.5 * k; end");
    zero(
        jacobian_at(&mut model, &[0.7], 300.0).flows[0]
            .as_ref()
            .unwrap()
            .resistive[0],
    );
}

/// A derivative that is not finite is refused at the part of the flow, and
/// a subexpression that reads no voltage keeps derivative zero at a
/// singular point. Tolerance: exact.
#[test]
fn a_singular_derivative_is_refused_and_a_constant_one_is_zero() {
    for expression in [
        "sqrt(V(p, n))",
        "pow(V(p, n), 0.5)",
        "sqrt(sqrt(V(p, n)))",
        "acosh(abs(V(p, n)) + 1.0)",
        "atan2(V(p,n), 0.0)",
        "hypot(V(p,n), 0.0)",
    ] {
        let mut model = module(&format!("analog I(p, n) <+ {expression};"));
        let flow = model.flows[0].unwrap();
        let span = model.graph.node(flow).site.start;
        assert_eq!(
            model.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
            Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
                node: flow,
                span
            })),
            "{expression}"
        );
    }
    for (expression, volts, expected) in [
        ("sqrt(d) * V(p, n)", 0.7, 0.0),
        ("pow(d, 0.5) + V(p, n)", 0.7, 1.0),
        ("hypot(d, d) + V(p, n)", 0.7, 1.0),
        ("pow(V(p, n), 2.0)", 0.0, 0.0),
        ("pow(V(p, n), 1.0)", 0.0, 1.0),
        ("pow(d, V(p, n))", 0.7, 0.0),
        ("1.0 / (V(p, n) * V(p, n) + 1.0)", 0.0, 0.0),
        ("sqrt(V(p, n) - V(p, n)) + V(p, n)", 0.7, 1.0),
    ] {
        let mut model = module(&format!(
            "parameter real d = 0.0; analog I(p, n) <+ {expression};"
        ));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        exact_at(
            jacobian.flows[0].as_ref().unwrap().resistive[0],
            expected,
            expression,
        );
    }
}

/// The central difference of the current out of `net` with respect to the
/// potential of `moved`: every voltage input measured from `moved` rises by
/// the step, and every one measured to it falls.
fn difference_potential(model: &Model, voltages: &[f64], moved: usize, net: usize) -> f64 {
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let h = 1e-6;
    let at = |sign: f64| {
        let voltages: Vec<f64> = voltages
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let voltage = &model.voltages[k];
                v + sign
                    * h
                    * (f64::from(voltage.plus == moved) - f64::from(voltage.minus == Some(moved)))
            })
            .collect();
        real(
            model
                .operating_point(&Inputs::new(&voltages, &parameters, 300.0))
                .unwrap_or_else(|error| panic!("{error}"))
                .currents[net]
                .as_ref()
                .unwrap(),
        )
    };
    (at(1.0) - at(-1.0)) / (2.0 * h)
}

/// Each column of the terminal Jacobian sums to zero, and each row: the
/// currents out of a model sum to zero, and a common shift `h` of every
/// potential changes none, which is to say that the derivative along that
/// shift, the sum of a row, is zero. Both hold when no branch goes to
/// ground (a grounded branch then carries the difference). Crossing branches
/// over three nets, with a charge. Tolerance: one part in a million against
/// the difference of each net current with respect to each potential, an
/// exact zero for the sums.
#[test]
fn the_terminal_jacobian_conserves_current_and_ignores_a_common_shift() {
    let mut model = four_nets(
        "parameter real cap = 1.0p;
         analog begin
           I(a, p) <+ V(a, p);
           I(p, n) <+ 2.0 * V(p, n) * V(p, n) + ddt(cap * V(p, n));
           I(a, n) <+ 3.0 * V(a, n);
         end",
    );
    let (a, p, n) = (
        model.net("a").unwrap(),
        model.net("p").unwrap(),
        model.net("n").unwrap(),
    );
    let c = model.net("c").unwrap();
    assert!(
        model.branches.iter().all(|b| b.minus.is_some()),
        "no branch to ground"
    );
    for voltages in [[0.7, 1.5, -2.0], [-0.3, 0.0, 0.2], [2.0, -1.0, 0.5]] {
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        conserved(&jacobian.conductance);
        conserved(&jacobian.capacitance);
        // Net c has no branch: nothing touches it.
        assert!(jacobian.currents[c].is_none());
        assert!(model.current_parts[c].is_none());
        // The current out of p: V(a, p) arrives, and 2 V(p, n)^2 and the
        // charge leave. With respect to the voltage inputs.
        let (out_p, charge_p) = current(&jacobian, &model, "p");
        exact(out_p[0], -1.0);
        exact(out_p[1], 4.0 * voltages[1]);
        zero(out_p[2]);
        zero(charge_p[0]);
        exact(charge_p[1], 1.0e-12);
        // With respect to the potentials: V(a, p) is the potential of a
        // less that of p, and V(p, n) that of p less that of n.
        exact(jacobian.conductance[p][a], -1.0);
        exact(jacobian.conductance[p][p], 1.0 + 4.0 * voltages[1]);
        exact(jacobian.conductance[p][n], -4.0 * voltages[1]);
        exact(jacobian.capacitance[p][p], 1.0e-12);
        exact(jacobian.capacitance[p][n], -1.0e-12);
        zero(jacobian.capacitance[a][p]);
        // Against the difference of each net current with respect to each
        // potential.
        for net in [a, p, n] {
            for moved in [a, p, n] {
                near_at(
                    jacobian.conductance[net][moved],
                    difference_potential(&model, &voltages, moved, net),
                    &format!("net {net} with respect to {moved} at {voltages:?}"),
                );
            }
        }
    }
}

#[test]
fn terminal_matrices_retain_the_residual_in_either_voltage_read_order() {
    for reads in [
        "x = V(p,a); y = V(n,p); z = V(p,c);",
        "x = V(p,a); z = V(p,c); y = V(n,p);",
    ] {
        // Moving p changes x and z equally and y with the opposite sign.
        let mut model = four_nets(&format!(
            "real x,y,z,t; analog begin {reads}
               t = (x-z) - 1e-17*y;
               I(p,n) <+ t + ddt(t);
             end"
        ));
        let p = model.net("p").unwrap();
        let n = model.net("n").unwrap();
        let voltages = [0.0; 3];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        exact(difference_potential(&model, &voltages, p, p), 1e-17);
        for matrix in [&jacobian.conductance, &jacobian.capacitance] {
            assert_eq!(matrix[p][p], 1e-17, "{reads}");
            assert_eq!(matrix[n][p], -1e-17, "{reads}");
        }
    }
}

#[test]
fn parallel_branch_derivatives_retain_the_residual_in_either_declaration_order() {
    for order in ["a,b,c", "a,c,b"] {
        let mut model = module(&format!(
            "branch (p,n) {order};
             real v, f;
             analog begin
               v = V(p,n);
               f = v*(1.0-(v/1e-6)*(v/1e-6));
               I(a) <+ f + ddt(f);
               I(b) <+ 1e-17*v + ddt(1e-17*v);
               I(c) <+ -f - ddt(f);
             end"
        ));
        let p = model.net("p").unwrap();
        let n = model.net("n").unwrap();
        // Away from the zeros of f, its value also nearly swamps the leak.
        let bias = 1e-7;
        let at_bias = jacobian_at(&mut model, &[bias], 300.0);
        for (net, sign) in [(p, 1.0), (n, -1.0)] {
            let residual = sign * (1e-17 * bias);
            assert_eq!(
                real(at_bias.point.currents[net].as_ref().unwrap()),
                residual
            );
            assert_eq!(
                at_bias.currents[net].as_ref().unwrap().charge_value,
                residual
            );
        }

        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        for (net, slope) in [(p, 1e-17), (n, -1e-17)] {
            exact(difference_potential(&model, &[0.0], p, net), slope);
            let current = jacobian.currents[net].as_ref().unwrap();
            assert_eq!(current.resistive, [slope], "{order}");
            assert_eq!(current.charge, [slope], "{order}");
            for matrix in [&jacobian.conductance, &jacobian.capacitance] {
                assert_eq!(matrix[net][p], slope, "{order}");
                assert_eq!(matrix[net][n], -slope, "{order}");
            }
        }
    }
}

#[test]
fn terminal_entries_round_after_both_branch_and_voltage_incidence() {
    let mut model = four_nets(
        "branch (p,n) bc, leak;
         real x,y;
         analog begin
           x = V(p,a);
           y = V(p,c);
           I(bc) <+ (x-y) + ddt(x-y);
           I(leak) <+ 1e-17*x + ddt(2e-17*x);
         end",
    );
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    let voltages = vec![0.0; model.voltages.len()];
    let jacobian = jacobian_at(&mut model, &voltages, 300.0);
    // The individual input derivatives round to +1 and -1. Moving p
    // changes both voltages equally, so only the small branch responds.
    let current = jacobian.currents[p].as_ref().unwrap();
    assert_eq!(current.resistive, [0.0, 1.0, -1.0]);
    assert_eq!(current.charge, [0.0, 1.0, -1.0]);
    exact(difference_potential(&model, &voltages, p, p), 1e-17);
    for (net, sign) in [(p, 1.0), (n, -1.0)] {
        assert_eq!(jacobian.conductance[net][p], sign * 1e-17);
        assert_eq!(jacobian.capacitance[net][p], sign * 2e-17);
    }
}

#[test]
fn moving_a_terminal_differentiates_both_probes_within_one_branch() {
    let mut model = four_nets(
        "real x, y, f;
         analog begin
           x = V(p,n);
           y = V(p,c);
           f = 1e6*(x-y) + 1e-12*x;
           I(p,n) <+ f + ddt(1e-9*f);
         end",
    );
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    let at = jacobian_at(&mut model, &[0.0, 0.0], 300.0);
    // Raising p alone raises both probes. The large term cancels before
    // the small one is added, for both the current and the charge.
    let h = 1e-6;
    let plus = jacobian_at(&mut model, &[h, h], 300.0);
    let minus = jacobian_at(&mut model, &[-h, -h], 300.0);
    for (net, sign) in [(p, 1.0), (n, -1.0)] {
        let current = |j: &Jacobian| real(j.point.currents[net].as_ref().unwrap());
        let charge = |j: &Jacobian| j.currents[net].as_ref().unwrap().charge_value;
        let g = (current(&plus) - current(&minus)) / (2.0 * h);
        let c = (charge(&plus) - charge(&minus)) / (2.0 * h);
        exact(g, sign * 1e-12);
        exact(c, sign * 1e-21);
        exact(at.conductance[net][p], g);
        exact(at.capacitance[net][p], c);
    }
}

#[test]
fn a_leak_survives_the_cancellation_of_two_branches() {
    // The large term of each branch cancels between them. `scale` also puts
    // it through a constant product and quotient on one side.
    for (scale, unscale) in [("", ""), ("3.0*", "/3.0")] {
        let mut model = four_nets(&format!(
            "real x, y, f, g;
             analog begin
               x = V(p,a);
               y = V(p,c);
               f = 1e-6*tanh(1e12*x);
               g = {scale}(f + 1e-12*y){unscale};
               I(p,a) <+ g + ddt(1e-9*g);
               I(p,c) <+ -f - ddt(1e-9*f);
             end"
        ));
        let p = model.net("p").unwrap();
        let voltages = vec![0.0; model.voltages.len()];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        // The sampled currents carry the rounding of the large term.
        let sampled = difference_potential(&model, &voltages, p, p);
        assert!((sampled - 1e-12).abs() <= 1e-15, "{scale}: {sampled}");
        assert_eq!(jacobian.conductance[p][p], 1e-12, "{scale}");
        exact(jacobian.capacitance[p][p], 1e-21);
        // A common shift of every potential changes nothing.
        for matrix in [&jacobian.conductance, &jacobian.capacitance] {
            let row = &matrix[p];
            let sum: f64 = row.iter().sum();
            assert!(sum.abs() <= 1e-12 * row[p].abs(), "{scale}: {row:?}");
        }
    }
}

#[test]
fn editing_the_roots_refreshes_the_split_and_jacobian() {
    let mut model = module("analog I(p,n) <+ 2.0*V(p,n) + ddt(3.0*V(p,n));");
    let initial = jacobian_at(&mut model, &[1.0], 300.0);
    assert_eq!(initial.flows[0].as_ref().unwrap().resistive, [2.0]);
    assert_eq!(initial.flows[0].as_ref().unwrap().charge, [3.0]);

    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    let v = model.voltages[0].node;
    let minus_v = model.graph.push(
        NodeKind::Unary(UnaryOp::Minus, v),
        Type::Real,
        model.site.clone(),
    );
    model.flows[0] = Some(v);
    model.currents[p] = Some(v);
    model.currents[n] = Some(minus_v);
    model.split_flows().unwrap();
    assert_eq!(model.flow_parts[0].unwrap().resistive, Some(v));
    assert_eq!(model.current_parts[n].unwrap().resistive, Some(minus_v));
    let jacobian = jacobian_at(&mut model, &[1.0], 300.0);
    assert_eq!(real(jacobian.point.flows[0].as_ref().unwrap()), 1.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive, [1.0]);
    for (net, sign) in [(p, 1.0), (n, -1.0)] {
        let current = jacobian.currents[net].as_ref().unwrap();
        assert_eq!(current.resistive, [sign]);
        assert_eq!(current.charge_value, 0.0);
        assert_eq!(current.charge, [0.0]);
        assert_eq!(jacobian.conductance[net][p], sign);
        assert_eq!(jacobian.capacitance[net][p], 0.0);
    }
}

#[test]
fn replacing_the_graph_refreshes_parts_even_when_the_root_ids_match() {
    let mut model = module("analog I(p,n) <+ 2.0*V(p,n) + ddt(3.0*V(p,n));");
    let mut replacement = module("analog I(p,n) <+ ddt(2.0*V(p,n)) + 3.0*V(p,n);");
    let original = jacobian_at(&mut model, &[1.0], 300.0);
    let expected = jacobian_at(&mut replacement, &[1.0], 300.0);
    assert_eq!(model.flows, replacement.flows);
    assert_eq!(model.currents, replacement.currents);
    assert_eq!(model.graph.len(), replacement.graph.len());
    assert_ne!(original, expected);
    model.graph = replacement.graph;
    assert_eq!(jacobian_at(&mut model, &[1.0], 300.0), expected);
}

#[test]
fn a_failed_resplit_rolls_back_and_the_edited_model_can_retry() {
    let mut model = module("analog I(p,n) <+ V(p,n);");
    model.split_flows().unwrap();
    let site = model.site.clone();
    let v = model.voltages[0].node;
    let mut push = |kind| model.graph.push(kind, Type::Real, site.clone());
    let ddt = push(NodeKind::Ddt(v));
    let negative = push(NodeKind::Unary(UnaryOp::Minus, ddt));
    let bad = push(NodeKind::Call(Function::Abs, vec![ddt]));
    let len = model.graph.len();
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    model.flows[0] = Some(negative);
    model.currents[p] = Some(negative);
    model.currents[n] = Some(bad);
    assert_eq!(model.split_flows().unwrap_err().at, bad);
    assert_eq!(model.graph.len(), len);
    assert!(model.flow_parts.is_empty() && model.current_parts.is_empty());

    model.currents[n] = Some(ddt);
    let jacobian = jacobian_at(&mut model, &[1.0], 300.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().charge_value, -1.0);
    assert_eq!(jacobian.capacitance[p][p], -1.0);
    assert_eq!(jacobian.capacitance[n][p], 1.0);
    let len = model.graph.len();
    model.split_flows().unwrap();
    assert_eq!(model.graph.len(), len);
}

/// A model with no analog block has no flow to split: the parts and the
/// matrices are empty, and splitting is harmless.
#[test]
fn a_model_with_no_analog_block_has_a_jacobian_of_nothing() {
    let mut model = module("");
    assert!(model.flows.is_empty());
    assert_eq!(model.currents, [None, None]);
    model.split_flows().unwrap();
    assert!(model.flow_parts.is_empty());
    assert_eq!(model.current_parts, [None, None]);
    let jacobian = jacobian_at(&mut model, &[], 300.0);
    assert_eq!(jacobian.conductance, [vec![0.0; 2], vec![0.0; 2]]);
    assert_eq!(jacobian.capacitance, [vec![0.0; 2], vec![0.0; 2]]);
    assert_eq!(
        jacobian.flows,
        Vec::<Option<capsaicin_verilog_a::FlowJacobian>>::new()
    );
    assert_eq!(jacobian.currents, [None, None]);
}

/// `x ** 0` is one for every `x`, so its derivative in the base is zero at
/// zero too, while `0 ** y` jumps from one to zero at `y = 0` and is
/// refused. Tolerance: exact.
#[test]
fn zero_powers_follow_the_operand_that_varies() {
    let mut constant = module("analog I(p, n) <+ V(p, n) ** 0.0;");
    for volts in [-1.0, 0.0, 1.0] {
        let jacobian = jacobian_at(&mut constant, &[volts], 300.0);
        assert_eq!(real(jacobian.point.flows[0].as_ref().unwrap()), 1.0);
        assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive[0], 0.0);
    }
    let mut jump = module("analog I(p, n) <+ 0.0 ** V(p, n);");
    let node = jump.flows[0].unwrap();
    let span = jump.graph.node(node).site.start;
    assert_eq!(
        jump.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
            node,
            span
        }))
    );
    let jacobian = jacobian_at(&mut jump, &[1.0], 300.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive[0], 0.0);
}

/// A charge that is not finite is refused at the charge, although the
/// operating point, where `ddt` is zero, has a value; an arm that is not
/// selected is not read. A model with no voltage input is checked too.
#[test]
fn a_charge_that_is_not_finite_is_refused() {
    for body in [
        "analog I(p, n) <+ ddt(V(p, n) + (0.0 / 0.0));",
        "analog I(p, n) <+ ddt(1.0 / 0.0);",
        "analog I(p, n) <+ 1.0e300 * ddt(1.0e300 * V(p, n));",
    ] {
        let mut model = module(body);
        let voltages = vec![1.0; model.voltages.len()];
        model.split_flows().unwrap();
        let node = model.flow_parts[0].unwrap().charge.unwrap();
        let span = model.graph.node(node).site.start;
        let inputs = Inputs::new(&voltages, &[], 300.0);
        assert!(model.operating_point(&inputs).is_ok(), "{body}");
        assert_eq!(
            model.jacobian(&inputs),
            Err(JacobianError::Evaluation(EvalError::NonFiniteCharge {
                node,
                span
            })),
            "{body}"
        );
    }
    let mut unselected = module(
        "parameter integer on = 0; analog I(p, n) <+ on ? ddt(V(p, n) + (0.0 / 0.0)) : 0.0;",
    );
    let jacobian = jacobian_at(&mut unselected, &[1.0], 300.0);
    assert_eq!(jacobian.flows[0].as_ref().unwrap().charge[0], 0.0);
}

#[test]
fn jacobian_returns_the_selected_charge_and_its_slope() {
    let mut model = module(
        "real v,q; analog begin
           v = V(p,n);
           if (v > 0.0) q = 1e-12*v; else q = 1e-12*sqrt(-v);
           I(p,n) <+ ddt(q);
         end",
    );
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    for (bias, charge, slope) in [(4.0, 4e-12, 1e-12), (-4.0, 2e-12, -2.5e-13)] {
        let jacobian = jacobian_at(&mut model, &[bias], 300.0);
        let flow = jacobian.flows[0].as_ref().unwrap();
        assert_eq!(flow.charge_value, charge);
        assert_eq!(flow.charge, [slope]);
        for (net, sign) in [(p, 1.0), (n, -1.0)] {
            let current = jacobian.currents[net].as_ref().unwrap();
            assert_eq!(current.charge_value, sign * charge);
            assert_eq!(current.charge, [sign * slope]);
        }
    }
}

/// Derivatives whose textbook formula squares, inverts or cancels its
/// argument out of range, against their analytic values. Tolerance: one
/// part in a billion.
#[test]
fn a_representable_slope_survives_extreme_arguments() {
    let e = std::f64::consts::E;
    let sech = |x: f64| 1.0 / x.cosh();
    for (expression, volts, expected) in [
        ("atan2(1.0e-200 * V(p, n), 1.0e-200)", 1.0, 0.5),
        ("atan2(1.0e200, 1.0e200 * V(p, n))", 1.0, -0.5),
        ("atan(1.0e200 * V(p, n))", 1.0, 1.0e-200),
        ("asinh(1.0e200 * V(p, n))", 1.0, 1.0),
        ("acosh(1.0e200 * V(p, n))", 1.0, 1.0),
        (
            "hypot(1.0e200 * V(p, n), 1.0e200) / 1.0e200",
            1.0,
            std::f64::consts::FRAC_1_SQRT_2,
        ),
        ("ln(exp(-720.0 * V(p, n)))", 1.0, -720.0),
        ("log(exp(-720.0 * V(p, n))) * ln(10.0)", 1.0, -720.0),
        (
            "pow(exp(-720.0 * V(p, n)), 0.001)",
            1.0,
            -0.72 * e.powf(-0.72),
        ),
        (
            "1.0e18 * tanh(V(p, n))",
            20.0,
            1.0e18 * sech(20.0) * sech(20.0),
        ),
    ] {
        let mut model = module(&format!("analog I(p, n) <+ {expression};"));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        let actual = jacobian.flows[0].as_ref().unwrap().resistive[0];
        assert!(
            (actual - expected).abs() <= 1e-9 * expected.abs(),
            "{expression}: {actual} is not {expected}"
        );
    }
}

/// A guarded resistive contribution leaves the charge already on the flow
/// unconditional, in either statement order. Tolerance: exact.
#[test]
fn a_guarded_leak_keeps_the_unconditional_charge() {
    let charge = "I(p, n) <+ ddt(1.0p * V(p, n));";
    let leak = "if (V(p, n) > 0.0) I(p, n) <+ 1.0m * V(p, n);";
    for body in [
        format!("{charge} {leak}"),
        format!("{leak} {charge}"),
        format!("{charge} {leak} {leak}"),
    ] {
        let leaks = body.matches("if").count() as f64;
        let mut model = module(&format!("analog begin {body} end"));
        for (volts, conductance) in [(-1.0, 0.0), (1.0, leaks * 1.0e-3)] {
            let jacobian = jacobian_at(&mut model, &[volts], 300.0);
            let flow = jacobian.flows[0].as_ref().unwrap();
            assert_eq!(flow.charge, [1.0e-12], "{body} at {volts}");
            assert_eq!(flow.resistive, [conductance], "{body} at {volts}");
        }
    }
}

/// Both arms carry the same charge, even when the scale is written twice.
/// Check the selected leak and the terminal capacitance exactly.
#[test]
fn complementary_arms_keep_the_common_charge() {
    for (body, capacitance, at_zero) in [
        (
            "if (v > 0.0) I(p,n) <+ z + v; else I(p,n) <+ z - v;",
            1e-12,
            -1.0,
        ),
        ("I(p,n) <+ (v > 0.0) ? z + v : z - v;", 1e-12, -1.0),
        ("I(p,n) <+ (v > 0.0) ? 2.0*z + v : 2.0*z - v;", 2e-12, -1.0),
        (
            "if (v > 0.0) I(p,n) <+ 2.0*z + v; else I(p,n) <+ 2.0*z - v;",
            2e-12,
            -1.0,
        ),
        (
            "if (v > 0.0) I(p,n) <+ z + v; else if (v < 0.0) I(p,n) <+ z - v; else I(p,n) <+ z;",
            1e-12,
            0.0,
        ),
    ] {
        let mut model = module(&format!(
            "real v, z; analog begin v = V(p,n); z = ddt(1.0p * v); {body} end"
        ));
        for (volts, conductance) in [(-1.0, -1.0), (0.0, at_zero), (1.0, 1.0)] {
            let jacobian = jacobian_at(&mut model, &[volts], 300.0);
            assert_eq!(jacobian.conductance[0][0], conductance, "{body} at {volts}");
            assert_eq!(real(jacobian.point.flows[0].as_ref().unwrap()), volts.abs());
            assert_eq!(jacobian.capacitance[0][0], capacitance, "{body} at {volts}");
        }
    }
}

/// A charge that a voltage switches, through a variable or a guarded
/// contribution, is still refused, and the graph is left as it was.
#[test]
fn a_voltage_gated_charge_is_refused() {
    for body in [
        "x = ddt(V(p, n)); if (V(p, n) > 0.0) x = 0.0; I(p, n) <+ x;",
        "x = ddt(V(p, n)); if (V(p, n) > 0.0) I(p, n) <+ x;",
        "x = ddt(V(p,n)); if (V(p,n) > 0.0) I(p,n) <+ x; else I(p,n) <+ 1.0;",
        "x = ddt(V(p,n)); I(p,n) <+ (V(p,n) > 0.0) ? 2.0*x : 3.0*x;",
        "I(p, n) <+ ddt(V(p, n)); x = ddt(V(p, n)); if (V(p, n) > 0.0) I(p, n) <+ x;",
    ] {
        let mut model = module(&format!("real x; analog begin {body} end"));
        let len = model.graph.len();
        assert!(model.split_flows().is_err(), "{body}");
        assert_eq!(model.graph.len(), len, "{body}");
    }
}

/// A quotient whose `q * b'` overflows, and a power whose `y - 1` rounds
/// to an even number, against their analytic slopes.
#[test]
fn extreme_quotients_and_powers_keep_their_slopes() {
    for (expression, volts, expected) in [
        ("1.0e308 / (1.0e308 * V(p, n))", 0.5, -4.0),
        ("V(p, n) ** 1.0e16", -1.0, -1.0e16),
        ("pow(V(p, n), 1.0e16)", -1.0, -1.0e16),
        ("V(p, n) ** -1.0e16", -1.0, 1.0e16),
    ] {
        let mut model = module(&format!("analog I(p, n) <+ {expression};"));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        let actual = jacobian.flows[0].as_ref().unwrap().resistive[0];
        assert!(
            (actual - expected).abs() <= 1e-9 * expected.abs(),
            "{expression}: {actual} is not {expected}"
        );
    }
}

/// The two products in the quotient rule cancel exactly in the first
/// case. In the second, k = 2^27 and k² - (k+1)(k-1) is exactly one.
#[test]
fn quotient_retains_the_residual_after_cancellation() {
    for (expression, volts, expected) in [
        ("v / (49.0*v)", 2.0_f64.powi(-57), 0.0),
        ("v / (49.0*v)", f64::from_bits(1), 0.0),
        ("(k+1.0+k*k*v)/(1.0+(k-1.0)*v)", 0.0, 1.0),
        ("(1e200*v)/(1e200*v)", 1.0, 0.0),
    ] {
        let mut model = module(&format!(
            "real k, v; analog begin k = 134217728.0; v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        assert_eq!(jacobian.conductance[0][0], expected, "{expression}");
    }
}

/// Analytic slopes at zero, within 1e-12 relative error. The product
/// cancels exactly. Each derivative has an intermediate outside binary64.
#[test]
fn derivative_terms_cancel_or_scale_before_overflow() {
    for (expression, expected) in [
        ("atan2(1e308*(0.5+v), 1e308*(0.5-v))", 2.0),
        ("(2.0+1e308*v)*(2.0-1e308*v)", 0.0),
        ("(1.25+1.6e308*v)/(0.625+9e307*v)", -3.2e307),
        ("log(0.5+1e308*v)/1e308", 2.0 / std::f64::consts::LN_10),
        ("pow(0.1,308.0+1e308*v)", -std::f64::consts::LN_10),
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        exact_at(jacobian.conductance[0][0], expected, expression);
    }
}

#[test]
fn atan2_rejects_a_crossing_of_the_negative_real_axis() {
    let mut model = module("analog I(p,n) <+ atan2(V(p,n), -1.0);");
    let node = model.flows[0].unwrap();
    assert_eq!(
        model.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
            node,
            span: model.graph.node(node).site.start,
        }))
    );
    for volts in [-1e-6, 1e-6] {
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        exact(jacobian.conductance[0][0], -1.0 / (1.0 + volts * volts));
    }
    let mut constant = module("analog I(p,n) <+ atan2(0.0, V(p,n));");
    let jacobian = jacobian_at(&mut constant, &[-1.0], 300.0);
    zero(jacobian.conductance[0][0]);
}

/// One term of the atan2 or quotient numerator is zero and the other is
/// far below one, as is the squared divisor.
#[test]
fn a_zero_product_does_not_set_the_scale_of_the_other_term() {
    for (expression, expected) in [
        ("atan2(1e-200*v, 1e-200+v)", 1.0),
        ("atan2(1e-200+v, 1e-200*v)", -1.0),
        ("v / (1e-20+1e308*v)", 1e20),
        ("(1e-200*v) / (1e-200+v)", 1.0),
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        let actual = jacobian.conductance[0][0];
        assert!(
            (actual - expected).abs() <= 1e-12 * f64::abs(expected),
            "{expression}: {actual} is not {expected}"
        );
    }
}

/// Smooth points of the remainder. With k = 2^27 the truncated quotient is
/// k + 1 and the slope is k² - (k+1)(k-1), exactly one.
#[test]
fn the_remainder_keeps_its_slope_between_discontinuities() {
    for (expression, volts, expected) in [
        ("(k+1.5+k*k*v) % (1.0+(k-1.0)*v)", 0.0, 1.0),
        ("(5.0*v) % (3.0+v)", 1.0, 4.0),
    ] {
        let mut model = module(&format!(
            "real k, v; analog begin k = 134217728.0; v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        assert_eq!(jacobian.conductance[0][0], expected, "{expression}");
    }
}

#[test]
fn a_real_remainder_is_singular_where_the_quotient_crosses_a_wrap() {
    for (expression, volts) in [
        ("v % 1.0", 1.0),
        ("v % 1.0", -2.0),
        ("1.0 % v", -0.5),
        ("(1e308 + 1e-308*v) % 1e308", 0.0),
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let inputs = Inputs::new(std::slice::from_ref(&volts), &[], 300.0);
        let node = model.flows[0].unwrap();
        assert_eq!(
            model.operating_point(&inputs).unwrap().flows[0],
            Some(Value::Real(0.0))
        );
        assert_eq!(
            model.jacobian(&inputs),
            Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
                node,
                span: model.graph.node(node).site.start,
            })),
            "{expression} at {volts}"
        );
    }
}

#[test]
fn real_remainders_are_smooth_at_zero_and_at_constant_ratios() {
    for (expression, volts, expected) in [
        ("v % 1.0", 0.0, 1.0),
        ("v % 1.0", 1.0 - 1e-6, 1.0),
        ("v % 1.0", 1.0 + 1e-6, 1.0),
        ("v % v", 1.0, 0.0),
        ("(2.0*v) % (-v)", -1.0, 0.0),
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let jacobian = jacobian_at(&mut model, &[volts], 300.0);
        assert_eq!(
            jacobian.conductance[0][0], expected,
            "{expression} at {volts}"
        );
    }
}

#[test]
fn a_leak_survives_cancellation_through_a_nonlinear_rule() {
    // Each rule has a local factor of exactly one at zero, so the large
    // term it produces cancels `x`, whose slope 1/3 has two components.
    for large in [
        "tanh(x)",
        "sin(x)",
        "sinh(x)",
        "asinh(x)",
        "atan(x)",
        "exp(x) - 1.0",
        "ln(1.0 + x)",
        "x * (1.0 + x)",
        "x / (1.0 + x)",
        "pow(1.0 + x, 1.0) - 1.0",
        // Both operands vary and the partial in the exponent is zero.
        "pow(1.0 + x, 1.0 + x) - 1.0",
        "(1.0 + x) ** (1.0 + x) - 1.0",
        "atan2(x, 1.0)",
        "hypot(x + 3.0, 4.0) * 5.0 / 3.0",
    ] {
        let mut model = module(&format!(
            "real x, y;
             analog begin
               x = V(p,n) / 3.0;
               y = 1e5 * (({large}) - x) + 1e-12 * V(p,n);
               I(p,n) <+ y + ddt(1e-9 * y);
             end"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        let p = model.net("p").unwrap();
        // The last rule's factor 3/5 is not a binary64 number.
        if large.starts_with("hypot") {
            exact_at(jacobian.conductance[p][p], 1e-12, large);
        } else {
            assert_eq!(jacobian.conductance[p][p], 1e-12, "{large}");
        }
        exact_at(jacobian.capacitance[p][p], 1e-21, large);
    }
}

#[test]
fn a_reversed_contribution_carries_the_same_charge() {
    for otherwise in [
        "I(n,p) <+ -x",
        "I(p,n) <+ x",
        "I(n,p) <+ -x + 0.0",
        "I(n,p) <+ 0.0 - x",
    ] {
        let mut model = module(&format!(
            "real x;
             analog begin
               x = ddt(1e-12 * V(p,n));
               if (V(p,n) > 0.0) I(p,n) <+ x;
               else {otherwise};
             end"
        ));
        for volts in [-1.0, 0.0, 1.0] {
            let jacobian = jacobian_at(&mut model, &[volts], 300.0);
            let p = model.net("p").unwrap();
            assert_eq!(jacobian.capacitance[p][p], 1e-12, "{otherwise} {volts}");
        }
    }
    // The opposite charge, and no charge, are still gated by the voltage.
    for otherwise in ["I(n,p) <+ x", "I(p,n) <+ -x", "I(n,p) <+ 0.0"] {
        let mut model = module(&format!(
            "real x;
             analog begin
               x = ddt(1e-12 * V(p,n));
               if (V(p,n) > 0.0) I(p,n) <+ x;
               else {otherwise};
             end"
        ));
        assert!(model.split_flows().is_err(), "{otherwise}");
    }
}

#[test]
fn a_constant_ratio_of_a_remainder_is_not_a_wrap() {
    for scale in [3.0, 5.0, 7.0, 49.0] {
        let mut model = module(&format!("analog I(p,n) <+ ({scale:?}*V(p,n)) % V(p,n);"));
        let mut zeros = 0;
        for volts in [0.1, 0.599999, 0.6, 0.600001, 0.7] {
            let jacobian = jacobian_at(&mut model, &[volts], 300.0);
            // Where the quotient rounds below `scale`, the value itself has
            // wrapped, and the slope follows the value.
            if real(jacobian.point.flows[0].as_ref().unwrap()) == 0.0 {
                let slope = jacobian.flows[0].as_ref().unwrap().resistive[0];
                assert_eq!(slope, 0.0, "{scale} at {volts}");
                zeros += 1;
            }
        }
        assert!(zeros >= 3, "{scale}: {zeros}");
    }
}

#[test]
fn a_ratio_held_by_a_division_is_not_a_wrap() {
    for divisor in [3.0, 5.0, 7.0, 49.0] {
        let mut model = module(&format!(
            "analog I(p,n) <+ V(p,n) % (V(p,n) / {divisor:?});"
        ));
        let mut zeros = 0;
        for volts in [0.1, 0.599999, 0.6, 0.600001, 1.0, 3.0] {
            let jacobian = jacobian_at(&mut model, &[volts], 300.0);
            if real(jacobian.point.flows[0].as_ref().unwrap()) == 0.0 {
                let slope = jacobian.flows[0].as_ref().unwrap().resistive[0];
                // Zero, or the residue of v - q * (v / divisor) where the
                // ratio itself rounds off the integer.
                assert!(slope.abs() < 1e-30, "{slope} for {divisor} at {volts}");
                zeros += 1;
            }
        }
        assert!(zeros >= 3, "{divisor}: {zeros}");
    }
}

#[test]
fn a_shared_large_slope_cannot_hide_a_remainder_wrap() {
    let mut model = module(
        "real v, x;
         analog begin
           v = V(p,n);
           x = 1.0 + 1e-3*tanh(1e35*v);
           I(p,n) <+ (x + v) % x;
         end",
    );
    // The ratio is 1 + v/x, with slope one at zero. The two sides
    // approach different limits even though x' is about 1e32.
    assert!(flow(&model, &[-1e-6], &[], 300.0) > 0.99);
    assert_eq!(flow(&model, &[0.0], &[], 300.0), 0.0);
    assert!(flow(&model, &[1e-6], &[], 300.0) < 1e-5);
    let node = model.flows[0].unwrap();
    assert_eq!(
        model.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
            node,
            span: model.graph.node(node).site.start,
        }))
    );
}

#[test]
fn a_remainder_of_the_same_singular_expression_is_zero() {
    for expression in [
        "x % x",
        "x % (1.0 + sqrt(abs(v)))",
        "(-x) % x",
        "(x * 3.0) % x",
        "x % (x / 3.0)",
    ] {
        let mut model = module(&format!(
            "real v, x, r;
             analog begin
               v = V(p,n);
               x = 1.0 + sqrt(abs(v));
               r = {expression};
               I(p,n) <+ r + ddt(r);
             end"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        let p = model.net("p").unwrap();
        assert_eq!(jacobian.conductance[p][p], 0.0, "{expression}");
        assert_eq!(jacobian.capacitance[p][p], 0.0, "{expression}");
    }
}

#[test]
fn equivalent_arctangents_cancel_in_both_terminal_matrices() {
    let mut model = module(
        "real v, y;
         analog begin
           v = V(p,n);
           y = 1e5*(atan(v) - atan2(v,1.0)) + 1e-12*(v - 1.0);
           I(p,n) <+ y + ddt(1e-9*y);
         end",
    );
    // Both angle slopes are exactly 1/2 at one volt.
    let jacobian = jacobian_at(&mut model, &[1.0], 300.0);
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    assert_eq!(jacobian.conductance[p], [1e-12, -1e-12]);
    assert_eq!(jacobian.conductance[n], [-1e-12, 1e-12]);
    exact(jacobian.capacitance[p][p], 1e-21);
    exact(jacobian.capacitance[p][n], -1e-21);
    exact(jacobian.capacitance[n][p], -1e-21);
    exact(jacobian.capacitance[n][n], 1e-21);
}

#[test]
fn a_small_change_of_a_remainder_ratio_is_still_a_wrap() {
    let mut model = module("analog I(p,n) <+ (3.0*V(p,n) + 1e-20*V(p,n)) % V(p,n);");
    let node = model.flows[0].unwrap();
    assert_eq!(
        model.jacobian(&Inputs::new(&[0.5], &[], 300.0)),
        Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
            node,
            span: model.graph.node(node).site.start,
        }))
    );
}

/// Just above zero the current is sqrt(v) - v, so no finite slope exists at
/// the wrap. An infinite residual is not a residue of rounding.
#[test]
fn a_singular_remainder_at_a_wrap_is_not_a_constant_ratio() {
    for expression in [
        "(1.0 + sqrt(abs(v))) % (1.0 + v)",
        "(1.0 + v) % (1.0 + sqrt(abs(v)))",
        // The scale is one here but varies with voltage.
        "((1.0 + v) * (1.0 + sqrt(abs(v)))) % (1.0 + sqrt(abs(v)))",
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        let node = model.flows[0].unwrap();
        assert_eq!(
            model.jacobian(&Inputs::new(&[0.0], &[], 300.0)),
            Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
                node,
                span: model.graph.node(node).site.start,
            })),
            "{expression}"
        );
    }
}

/// With a truncated quotient of zero the current is the numerator, and a
/// singular slope of the divisor has no part in it.
#[test]
fn a_remainder_below_its_divisor_ignores_the_divisor_slope() {
    for (expression, expected) in [
        ("(0.5 + v) % (1.0 + sqrt(abs(v)))", 1.0),
        ("(2.0*v - 0.5) % (1.0 + sqrt(abs(v)))", 2.0),
        ("v % (1.0 + sqrt(abs(v)))", 1.0),
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression} + ddt({expression}); end"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        let p = model.net("p").unwrap();
        assert_eq!(jacobian.conductance[p][p], expected, "{expression}");
        assert_eq!(jacobian.capacitance[p][p], expected, "{expression}");
    }
}

/// The inputs of one instance: its parameters and whether it overrides
/// them, its multiplier and the simulation parameters (LRM 6.3.6, 9.15,
/// 9.18, 9.19).
fn instance<'a>(
    voltages: &'a [f64],
    parameters: &'a [Value],
    given: &'a [bool],
    mfactor: f64,
    simparams: &'a [Simparam],
) -> Inputs<'a> {
    Inputs {
        given,
        mfactor,
        simparams,
        ..Inputs::new(voltages, parameters, 300.0)
    }
}

/// A nonlinear resistor beside a nonlinear charge: the current is
/// `v |v| / r` and the charge `c v²`, so both derivatives vary with the
/// bias, away from the kink of `abs` at zero.
const SCALED: &str = "  parameter real r = 1.0e3, c = 1.0e-12; \
     analog begin I(p, n) <+ V(p, n) * abs(V(p, n)) / r; I(p, n) <+ ddt(c * V(p, n) * V(p, n)); end\n";

/// The current out of p and the charge out of p at `v`, as the Jacobian
/// reports them, with the derivative of each.
fn parts(model: &mut Model, inputs: &Inputs<'_>) -> (f64, f64, f64, f64) {
    let jacobian = model.jacobian(inputs).unwrap();
    let p = model.net("p").unwrap();
    let current = jacobian.currents[p].as_ref().unwrap();
    let value = real(jacobian.point.currents[p].as_ref().unwrap());
    (
        value,
        current.resistive[0],
        current.charge_value,
        current.charge[0],
    )
}

/// The multiplier of the instance scales the current, the charge and both
/// of their voltage derivatives, exactly once (LRM 6.3.6): a model that
/// does not read `$mfactor` and one that reads it in a condition are scaled
/// alike, and the derivatives agree with finite differences. Tolerance: one
/// part in a million for the differences, exact for the ratios.
#[test]
fn the_multiplier_scales_current_charge_and_their_derivatives_once() {
    // The same model that does not read $mfactor, at multipliers 1 and 3.
    let mut plain = module(SCALED);
    let parameters = plain.parameter_values(300.0, &[]).unwrap();
    let (v1, g1, q1, c1) = parts(&mut plain, &instance(&[0.7], &parameters, &[], 1.0, &[]));
    let (v3, g3, q3, c3) = parts(&mut plain, &instance(&[0.7], &parameters, &[], 3.0, &[]));
    for (one, three) in [(v1, v3), (g1, g3), (q1, q3), (c1, c3)] {
        exact(three, 3.0 * one);
    }
    // The finite differences of the current and of the charge at m = 3,
    // away from the kink of abs at zero volts.
    let at = |v: f64| {
        let mut model = module(SCALED);
        parts(&mut model, &instance(&[v], &parameters, &[], 3.0, &[]))
    };
    let h = 1e-6;
    let (plus, minus) = (at(0.7 + h), at(0.7 - h));
    near((plus.0 - minus.0) / (2.0 * h), g3);
    near((plus.2 - minus.2) / (2.0 * h), c3);
    // A model that reads $mfactor in a condition: the multiplier selects
    // the arm, and the arm's contribution is scaled on top of that.
    let reading = module(
        "  parameter real r = 1.0e3, c = 1.0e-12; \
         analog begin \
           if ($mfactor > 1.0) begin I(p, n) <+ V(p, n) / r; I(p, n) <+ ddt(c * V(p, n) * V(p, n)); end \
           else begin I(p, n) <+ 2.0 * V(p, n) / r; I(p, n) <+ ddt(3.0 * c * V(p, n) * V(p, n)); end \
         end\n",
    );
    let mut reading = reading;
    let (v, g, q, c) = parts(&mut reading, &instance(&[0.7], &parameters, &[], 3.0, &[]));
    eprintln!("DBG v={v} g={g} q={q} c={c} params={parameters:?}");
    for node in reading.graph.nodes() {
        eprintln!("DBG {node:?}");
    }
    exact(v, 3.0 * 0.7e-3);
    exact(g, 3.0e-3);
    exact(q, 3.0 * 1.0e-12 * 0.49);
    exact(c, 3.0 * 2.0 * 1.0e-12 * 0.7);
    let (v, g, q, c) = parts(&mut reading, &instance(&[0.7], &parameters, &[], 1.0, &[]));
    exact(v, 2.0 * 0.7e-3);
    exact(g, 2.0e-3);
    exact(q, 3.0 * 1.0e-12 * 0.49);
    exact(c, 3.0 * 2.0 * 1.0e-12 * 0.7);
    // The default multiplier is one.
    let jacobian = jacobian_at(&mut reading, &[0.7], 300.0);
    exact(
        real(
            jacobian.point.currents[reading.net("p").unwrap()]
                .as_ref()
                .unwrap(),
        ),
        2.0 * 0.7e-3,
    );
    // A model that scales by $mfactor itself is scaled twice, as the LRM's
    // badres is: nothing detects the double scaling.
    let mut badres = module("  analog I(p, n) <+ V(p, n) / 1.0e3 * $mfactor;\n");
    let (v, g, _, _) = parts(&mut badres, &instance(&[0.7], &[], &[], 3.0, &[]));
    exact(v, 9.0 * 0.7e-3);
    exact(g, 9.0e-3);
}

/// `$simparam` reads the simulator, or its fallback when the simulator
/// supplies no value; a call with no fallback and no value has no operating
/// point, and the error names the simulation parameter (LRM 9.15). The
/// derivative follows the value: a supplied parameter is constant, a
/// fallback keeps its own derivative, and both agree with finite
/// differences. Tolerance: one part in a million for the differences.
#[test]
fn a_simparameter_reads_the_simulator_or_its_fallback() {
    const BODY: &str = "  parameter real r = 1.0e3; parameter string name = \"gain\"; \
         analog I(p, n) <+ $simparam(\"gain\", 1.0) * V(p, n) / r + $simparam(name, 5.0e-3) \
           + $simparam(\"absent\", V(p, n) / r);\n";
    // The flow at `v` and its derivative, with `name` overridden to
    // `offset` when `renamed`, and the simulation parameters supplied.
    let at = |v: f64, renamed: bool, simparams: &[Simparam]| -> (f64, f64) {
        let mut model = module(BODY);
        let overrides = vec![None, renamed.then(|| Value::String("offset".to_owned()))];
        let parameters = model.parameter_values(300.0, &overrides).unwrap();
        let jacobian = model
            .jacobian(&instance(
                &[v],
                &parameters,
                &[false, renamed],
                1.0,
                simparams,
            ))
            .unwrap();
        let flow = jacobian.flows[0].as_ref().unwrap();
        (
            real(jacobian.point.flows[0].as_ref().unwrap()),
            flow.resistive[0],
        )
    };
    let sim = |name: &str, value: f64| Simparam {
        name: name.to_owned(),
        value,
    };
    // Nothing supplied: the three fallbacks, the last one varying, so the
    // derivative counts the first and the last.
    let (v, g) = at(0.7, false, &[]);
    near(v, 1.0 * 0.7e-3 + 5.0e-3 + 0.7e-3);
    near(g, 2.0e-3);
    // A supplied value wins, with a fallback: "gain" by its literal and by
    // the string parameter, which both name it.
    let (v, g) = at(0.7, false, &[sim("gain", 2.0)]);
    near(v, 2.0 * 0.7e-3 + 2.0 + 0.7e-3);
    near(g, 3.0e-3);
    // The string parameter overridden to another name the simulator
    // supplies, and the last call's parameter supplied: nothing varies.
    let (v, g) = at(
        0.7,
        true,
        &[sim("gain", 2.0), sim("offset", 7.0), sim("absent", 1.0e-6)],
    );
    near(v, 2.0 * 0.7e-3 + 7.0 + 1.0e-6);
    near(g, 2.0e-3);
    // The finite differences of the first and the last case.
    for (renamed, simparams, expected) in [
        (false, vec![], 2.0e-3),
        (
            true,
            vec![sim("gain", 2.0), sim("offset", 7.0), sim("absent", 1.0e-6)],
            2.0e-3,
        ),
    ] {
        let h = 1e-6;
        let (plus, _) = at(0.7 + h, renamed, &simparams);
        let (minus, _) = at(0.7 - h, renamed, &simparams);
        near((plus - minus) / (2.0 * h), expected);
    }
    // A call with no fallback and no value has no operating point, and the
    // error names the simulation parameter: by its literal, and by the
    // string parameter it was overridden to.
    let mut model = module(
        "  parameter string name = \"gmin\"; \
         analog I(p, n) <+ V(p, n) / 1.0e3 + $simparam(\"gmin\") + $simparam(name);\n",
    );
    let missing = |model: &mut Model, name: &str, renamed: bool, simparams: &[Simparam]| {
        let overrides = vec![renamed.then(|| Value::String(name.to_owned()))];
        let parameters = model.parameter_values(300.0, &overrides).unwrap();
        model
            .operating_point(&instance(&[0.7], &parameters, &[renamed], 1.0, simparams))
            .map(|point| real(point.flows[0].as_ref().unwrap()))
    };
    let error = missing(&mut model, "other", false, &[]).unwrap_err();
    assert!(
        matches!(&error, EvalError::MissingSimparam { name, .. } if name == "gmin"),
        "{error}"
    );
    assert!(error.to_string().contains("'gmin'"), "{error}");
    // The string parameter overridden to a name that is not supplied: the
    // error names that name, though the literal one is supplied.
    let error = missing(&mut model, "other", true, &[sim("gmin", 1.0e-12)]).unwrap_err();
    assert!(
        matches!(&error, EvalError::MissingSimparam { name, .. } if name == "other"),
        "{error}"
    );
    // Both supplied: the operating point.
    let v = missing(
        &mut model,
        "other",
        true,
        &[sim("gmin", 1.0e-12), sim("other", 2.0)],
    )
    .unwrap();
    near(v, 0.7e-3 + 1.0e-12 + 2.0);
}

/// A noise source contributes nothing to the values or to the derivatives
/// at an operating point, whatever its bias-dependent power (LRM 4.6.4):
/// the Jacobian of a model with noise sources is the one without them,
/// entry for entry. Tolerance: exact.
#[test]
fn a_noise_source_contributes_no_value_and_no_derivative() {
    let quiet = "  parameter real r = 1.0e3, c = 1.0e-12; \
         analog begin I(p, n) <+ V(p, n) / r + ddt(c * V(p, n) * V(p, n)); end\n";
    let noisy = "  parameter real r = 1.0e3, c = 1.0e-12; \
         analog begin \
           I(p, n) <+ V(p, n) / r + white_noise(4.0e-23 * $temperature * V(p, n) / r, \"thermal\"); \
           I(p, n) <+ ddt(c * V(p, n) * V(p, n)) + flicker_noise(V(p, n) * abs(V(p, n)) * 1.0e-9, 1.0, \"flicker\"); \
         end\n";
    for mfactor in [1.0, 4.0] {
        let mut quiet = module(quiet);
        let mut noisy = module(noisy);
        let parameters = quiet.parameter_values(300.0, &[]).unwrap();
        let inputs = instance(&[0.7], &parameters, &[], mfactor, &[]);
        let a = quiet.jacobian(&inputs).unwrap();
        let b = noisy.jacobian(&inputs).unwrap();
        assert_eq!(a.point, b.point);
        assert_eq!(a.flows, b.flows);
        assert_eq!(a.currents, b.currents);
        assert_eq!(a.conductance, b.conductance);
        assert_eq!(a.capacitance, b.capacitance);
        exact(b.conductance[0][0], mfactor * 1.0e-3);
        exact(b.capacitance[0][0], mfactor * 2.0 * 1.0e-12 * 0.7);
    }
}

/// A `ddx` feeding a contribution is differentiated again by the Jacobian,
/// which is then a second derivative of the expression: the derivative
/// stage reads the derivative subgraph like any other node. Tolerance: one
/// part in a million against the central difference.
#[test]
fn a_ddx_feeding_a_contribution_has_the_jacobian_of_a_second_derivative() {
    // d/dV(p) of v^2 is 2 v, whose derivative in v is 2.
    let mut model = module("analog I(p,n) <+ ddx(V(p,n) * V(p,n), V(p));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [1.0, -0.5, 0.75] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        let flow = jacobian.flows[0].as_ref().unwrap();
        near(real(jacobian.point.flows[0].as_ref().unwrap()), 2.0 * volts);
        near(flow.resistive[0], 2.0);
        zero(flow.charge[0]);
        near(difference(&model, &voltages, &parameters, 300.0, 0), 2.0);
        let (p, n) = (model.net("p").unwrap(), model.net("n").unwrap());
        assert_eq!(jacobian.conductance[p], [2.0, -2.0]);
        assert_eq!(jacobian.conductance[n], [-2.0, 2.0]);
        conserved(&jacobian.conductance);
    }
    // Through the other terminal: d/dV(n) of v^3 is -3 v^2, whose
    // derivative in v is -6 v.
    let mut model = module("analog I(p,n) <+ ddx(V(p,n) ** 3, V(n));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [0.5, -1.25, 2.0] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        near(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            -3.0 * volts * volts,
        );
        near(
            jacobian.flows[0].as_ref().unwrap().resistive[0],
            -6.0 * volts,
        );
        near(
            difference(&model, &voltages, &parameters, 300.0, 0),
            -6.0 * volts,
        );
    }
    // A ddx result feeding a later variable and a product: g is the
    // conductance of a diode, and the flow reads it beside the current.
    let mut model = module(concat!(
        "parameter real is = 1.0u;",
        "analog begin : evaluate",
        "  real v, i, g;",
        "  v = V(p,n);",
        "  i = is * (exp(v / $vt) - 1.0);",
        "  g = ddx(i, V(p));",
        "  I(p,n) <+ i + 0.5 * g * v;",
        "end"
    ));
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let vt = K * 300.0 / Q;
    let is = 1.0e-6;
    for volts in [0.02, -0.1, 0.4] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        let current = is * ((volts / vt).exp() - 1.0);
        let conductance = is / vt * (volts / vt).exp();
        // i + 0.5 g v, and its derivative g + 0.5 (g' v + g).
        near(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            current + 0.5 * conductance * volts,
        );
        near(
            jacobian.flows[0].as_ref().unwrap().resistive[0],
            conductance + 0.5 * (conductance / vt * volts + conductance),
        );
        near(
            difference(&model, &voltages, &parameters, 300.0, 0),
            conductance + 0.5 * (conductance / vt * volts + conductance),
        );
    }
}

/// A nested `ddx` is one order further, and a `ddx` inside a conditional
/// takes the arm the condition selects. Tolerance: one part in a million
/// against the central difference.
#[test]
fn a_nested_ddx_and_a_ddx_in_a_conditional_agree_with_finite_differences() {
    // d/dV(n) of d/dV(p) v^3 is -6 v, whose derivative in v is -6.
    let mut model = module("analog I(p,n) <+ ddx(ddx(V(p,n) ** 3, V(p)), V(n));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [0.8, -0.3] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        near(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            -6.0 * volts,
        );
        near(jacobian.flows[0].as_ref().unwrap().resistive[0], -6.0);
        near(difference(&model, &voltages, &parameters, 300.0, 0), -6.0);
    }
    // The same probe twice: d/dV(p) of d/dV(p) v^3 is 6 v.
    let mut model = module("analog I(p,n) <+ ddx(ddx(V(p,n) ** 3, V(p)), V(p));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [0.8, -0.3] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        near(real(jacobian.point.flows[0].as_ref().unwrap()), 6.0 * volts);
        near(jacobian.flows[0].as_ref().unwrap().resistive[0], 6.0);
        near(difference(&model, &voltages, &parameters, 300.0, 0), 6.0);
    }
    // In a conditional whose condition varies, where ddt may not stand
    // (LRM 4.5.15): the selected arm's derivative, with its Jacobian.
    let mut model = module(concat!(
        "analog if (V(p,n) > 0.5) I(p,n) <+ ddx(V(p,n) ** 2, V(p));",
        " else I(p,n) <+ ddx(V(p,n) * 3.0, V(n));"
    ));
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for (volts, value, slope) in [(1.0, 2.0, 2.0), (0.25, -3.0, 0.0), (-1.0, -3.0, 0.0)] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        near(real(jacobian.point.flows[0].as_ref().unwrap()), value);
        near(jacobian.flows[0].as_ref().unwrap().resistive[0], slope);
        near(difference(&model, &voltages, &parameters, 300.0, 0), slope);
    }
    // The conditional operator with a ddx in each arm. Both arms are
    // evaluated (LRM 4.2.3), so each must be in its domain at every bias.
    let mut model =
        module("analog I(p,n) <+ V(p,n) > 0.5 ? ddx(V(p,n) ** 2, V(p)) : ddx(abs(V(p,n)), V(p));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for (volts, value) in [(2.0, 4.0), (-2.0, -1.0)] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        near(real(jacobian.point.flows[0].as_ref().unwrap()), value);
        near(
            difference(&model, &voltages, &parameters, 300.0, 0),
            jacobian.flows[0].as_ref().unwrap().resistive[0],
        );
    }
}

/// The derivative of `ddt(q)` with respect to a potential is the `ddt` of
/// the derivative of `q`: the flow keeps that derivative as its charge,
/// with its capacitance, and the graph still refuses tangents as any
/// graph with a `ddt` does. Nothing is evaluated with `ddt` at zero in a
/// charge. Tolerance: one part in a million for the charge.
#[test]
fn a_ddx_of_a_ddt_keeps_the_charge() {
    let mut model = module(concat!(
        "parameter real c = 1.0p;",
        "analog I(p,n) <+ ddx(ddt(c * V(p,n) * V(p,n)), V(p));"
    ));
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    for volts in [1.0, -2.0, 0.0] {
        let voltages = [volts];
        let jacobian = jacobian_at(&mut model, &voltages, 300.0);
        let flow = jacobian.flows[0].as_ref().unwrap();
        // ddt(2 c v): zero at the operating point, charged 2 c v, and
        // d/dv of 2 c v is 2 c.
        zero(real(jacobian.point.flows[0].as_ref().unwrap()));
        zero(flow.resistive[0]);
        near(flow.charge_value, 2.0e-12 * volts);
        near(flow.charge[0], 2.0e-12);
        let (p, n) = (model.net("p").unwrap(), model.net("n").unwrap());
        assert_eq!(jacobian.capacitance[p], [2.0e-12, -2.0e-12]);
        assert_eq!(jacobian.capacitance[n], [-2.0e-12, 2.0e-12]);
        conserved(&jacobian.capacitance);
    }
    let error = model
        .graph
        .tangents(&Inputs::new(&[1.0], &parameters, 300.0), &[1.0])
        .unwrap_err();
    assert!(matches!(error, EvalError::Ddt(_)), "{error}");
    // The time derivative of a ddx is the same charge.
    let mut model = module(concat!(
        "parameter real c = 1.0p;",
        "analog I(p,n) <+ ddt(ddx(c * V(p,n) * V(p,n), V(p)));"
    ));
    let jacobian = jacobian_at(&mut model, &[1.5], 300.0);
    near(jacobian.flows[0].as_ref().unwrap().charge_value, 3.0e-12);
}

/// A derivative that is not finite is reported, never stamped: a singular
/// ddx value fails the operating point, and a finite ddx value whose
/// Jacobian is not finite fails the Jacobian.
#[test]
fn a_nonfinite_ddx_value_or_jacobian_is_an_error() {
    // d/dV(p) of sqrt(v) is 1 / (2 sqrt(v)): infinite at zero volts.
    let model = module("analog I(p,n) <+ ddx(sqrt(V(p,n)), V(p));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let error = model
        .operating_point(&Inputs::new(&[0.0], &parameters, 300.0))
        .unwrap_err();
    assert!(matches!(error, EvalError::NonFiniteFlow { .. }), "{error}");
    // d/dV(p) of v^(4/3) is (4/3) v^(1/3): zero at zero volts, and its
    // derivative in v, (4/9) v^(-2/3), is infinite there.
    let mut model = module("analog I(p,n) <+ ddx(V(p,n) ** (4.0 / 3.0), V(p));");
    let voltages = [0.0];
    let point = model
        .operating_point(&Inputs::new(&voltages, &parameters, 300.0))
        .unwrap();
    zero(real(point.flows[0].as_ref().unwrap()));
    let error = model
        .jacobian(&Inputs::new(&voltages, &parameters, 300.0))
        .unwrap_err();
    assert!(
        matches!(
            error,
            JacobianError::Evaluation(EvalError::NonFiniteDerivative { .. })
        ),
        "{error}"
    );
    // Away from the singular point the same flow has its Jacobian.
    let jacobian = jacobian_at(&mut model, &[1.0], 300.0);
    near(real(jacobian.point.flows[0].as_ref().unwrap()), 4.0 / 3.0);
    near(jacobian.flows[0].as_ref().unwrap().resistive[0], 4.0 / 9.0);
}

#[test]
fn ddx_of_power_uses_the_bound_exponent_slope_at_zero_base() {
    for expression in ["pow(0.0, k * V(p,n))", "0.0 ** (k * V(p,n))"] {
        let mut model = module(&format!(
            "parameter real k = 0.0; analog I(p,n) <+ ddx({expression}, V(p));"
        ));
        for voltage in [0.0, 1e-9] {
            let jacobian = jacobian_at(&mut model, &[voltage], 300.0);
            assert_eq!(jacobian.point.flows[0], Some(Value::Real(0.0)));
            assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive, [0.0]);
        }
        let parameters = model
            .parameter_values(300.0, &[Some(Value::Real(1.0))])
            .unwrap();
        assert!(matches!(
            model.operating_point(&Inputs::new(&[0.0], &parameters, 300.0)),
            Err(EvalError::Domain(_))
        ));
        let jacobian = model
            .jacobian(&Inputs::new(&[1e-9], &parameters, 300.0))
            .unwrap();
        assert_eq!(jacobian.point.flows[0], Some(Value::Real(0.0)));
        assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive, [0.0]);
    }
}

#[test]
fn a_bound_zero_gain_drops_the_singular_exponent_derivative() {
    for (expression, current) in [
        ("pow(b, k * sqrt(abs(V(p,n))))", 1.0),
        ("ddx(pow(b, k * sqrt(abs(V(p,n)))), V(p))", 0.0),
    ] {
        let mut model = module(&format!(
            "parameter real b = 0, k = 0; analog I(p,n) <+ {expression};"
        ));
        for voltage in [-1e-9, 0.0, 1e-9] {
            let jacobian = jacobian_at(&mut model, &[voltage], 300.0);
            assert_eq!(jacobian.point.flows[0], Some(Value::Real(current)));
            assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive, [0.0]);
        }
    }
}

#[test]
fn a_zero_base_power_of_a_square_carries_no_current_through_its_zero() {
    for expression in [
        "v * pow(0.0, v*v)",
        "ddx(v * pow(0.0, v*v), V(p))",
        "(0.0 ** pow(v, 2)) * v",
        "ddx((0.0 ** (v ** 2)) * v, V(p))",
    ] {
        let mut model = module(&format!(
            "real v; analog begin v = V(p,n); I(p,n) <+ {expression}; end"
        ));
        for voltage in [-1e-9, 0.0, 1e-9] {
            let jacobian = jacobian_at(&mut model, &[voltage], 300.0);
            assert_eq!(jacobian.point.flows[0], Some(Value::Real(0.0)));
            assert_eq!(jacobian.flows[0].as_ref().unwrap().resistive, [0.0]);
        }
    }
}

#[test]
fn a_nonzero_bound_base_keeps_the_product_rule_at_zero() {
    let mut model = module(
        "parameter real b = 2; real v; analog begin v = V(p,n); I(p,n) <+ v * pow(b,v*v); end",
    );
    let j = jacobian_at(&mut model, &[0.0], 300.0);
    assert_eq!(j.point.flows[0], Some(Value::Real(0.0)));
    assert_eq!(j.flows[0].as_ref().unwrap().resistive, [1.0]);
}

#[test]
fn ddx_of_power_keeps_the_curvature_of_a_stationary_exponent() {
    let mut model = module("analog I(p,n) <+ ddx(pow(2.0, V(p,n) * V(p,n)), V(p));");
    let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
    assert_eq!(jacobian.point.flows[0], Some(Value::Real(0.0)));
    near(
        jacobian.flows[0].as_ref().unwrap().resistive[0],
        2.0 * std::f64::consts::LN_2,
    );
}

#[test]
fn a_zero_coefficient_on_another_net_keeps_the_mixed_derivative() {
    let mut model = four_nets("analog I(a,c) <+ ddx(pow(2.0, V(p,n) * V(a,c)), V(p));");
    let j = jacobian_at(&mut model, &[0.0, 0.0], 300.0);
    let a = model.net("a").unwrap();
    near(j.conductance[a][a], std::f64::consts::LN_2);
}

/// The conventions of the forward mode at a singular point hold for the
/// symbolic derivative: a subexpression that reads no voltage input has
/// derivative zero, `pow` follows the real power operator, and `abs`, `min` and
/// `max` take the arm the value takes. Tolerance: exact.
#[test]
fn a_ddx_keeps_the_conventions_of_the_forward_mode() {
    // sqrt(c) for a parameter c that is zero has derivative zero, so the
    // flow is the constant 1 with no Jacobian.
    let mut model = module("parameter real c = 0.0; analog I(p,n) <+ ddx(sqrt(c) + V(p,n), V(p));");
    let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
    assert_eq!(real(jacobian.point.flows[0].as_ref().unwrap()), 1.0);
    assert_eq!(jacobian.conductance[model.net("p").unwrap()], [0.0, 0.0]);
    // pow(0, 2.0) has derivative zero and pow(0, 1.0) derivative one at
    // zero; x ** 0 is one for every x, so a zero exponent, a parameter
    // included, leaves no derivative, at zero volts too. The Jacobian of
    // each flow is the derivative of that derivative.
    for (expression, value, slope) in [
        ("pow(V(p,n), 2.0)", 0.0, 2.0),
        ("pow(V(p,n), 1.0)", 1.0, 0.0),
        ("V(p,n) ** 0.0", 0.0, 0.0),
        ("V(p,n) ** e", 0.0, 0.0),
        ("pow(V(p,n), e)", 0.0, 0.0),
    ] {
        let mut model = module(&format!(
            "parameter real e = 0.0; analog I(p,n) <+ ddx({expression}, V(p));"
        ));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        let flow = jacobian.flows[0].as_ref().unwrap();
        assert_eq!(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            value,
            "{expression}"
        );
        assert_eq!(flow.resistive[0], slope, "{expression}");
    }
    // A varying exponent at a zero base: the power is zero for every
    // positive exponent, so its derivative in the exponent is zero, not
    // 0 * ln(0); the base term is that of abs at zero, the negation.
    let mut model = module("analog I(p,n) <+ ddx(pow(abs(V(p,n)), V(p,n) + 1.0), V(p));");
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let voltages = [0.0];
    let point = model
        .operating_point(&Inputs::new(&voltages, &parameters, 300.0))
        .unwrap();
    assert_eq!(real(point.flows[0].as_ref().unwrap()), -1.0);
    // The second derivative there meets 0 ** y, which jumps from one to
    // zero at y = 0 as y varies: not finite.
    let error = model
        .jacobian(&Inputs::new(&voltages, &parameters, 300.0))
        .unwrap_err();
    assert!(
        matches!(
            error,
            JacobianError::Evaluation(EvalError::NonFiniteDerivative { .. })
        ),
        "{error}"
    );
    // At a zero base and a zero exponent the derivative itself reads
    // ln(0): no value.
    let model = module("analog I(p,n) <+ ddx(pow(abs(V(p,n)), V(p,n)), V(p));");
    assert!(model
        .operating_point(&Inputs::new(&voltages, &parameters, 300.0))
        .is_err());
    // abs, min and max at zero and on a tie: the second operand's.
    for (expression, expected) in [
        ("abs(V(p,n))", -1.0),
        ("min(V(p,n), 0.0)", 0.0),
        ("max(0.0, V(p,n))", 1.0),
    ] {
        let mut model = module(&format!("analog I(p,n) <+ ddx({expression}, V(p));"));
        let jacobian = jacobian_at(&mut model, &[0.0], 300.0);
        assert_eq!(
            real(jacobian.point.flows[0].as_ref().unwrap()),
            expected,
            "{expression}"
        );
    }
}
