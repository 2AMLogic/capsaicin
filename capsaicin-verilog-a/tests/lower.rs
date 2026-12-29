//! The lowering stage over the smoke-test models on disk and over short
//! modules written here: names resolve against the declarations, the graph
//! has the typed shape of the analog block, and its values at several
//! biases and parameter values are the hand-derived ones. Every file under
//! `tests/fixtures/smoke/` was written for this repository.

mod common;

use std::path::{Path, PathBuf};

use capsaicin_verilog_a::ast::RangeKeyword;
use capsaicin_verilog_a::graph::{
    Constants, ControlTask, EvalError, Function, Input, Inputs, NodeId, NodeKind, SimparamName,
    Type, Value,
};
use capsaicin_verilog_a::lower::{Bound, Model, ParameterDefault, ParameterError, RangeBound};
use capsaicin_verilog_a::{Config, FsProvider, Lowerer, Parser, Preprocessor, SyntaxTree};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
nature Voltage; units = \"V\"; access = V; idt_nature = Flux; abstol = 1e-6; endnature
nature Current; units = \"A\"; access = I; idt_nature = Charge; abstol = 1e-12; endnature
nature Flux; units = \"Wb\"; access = Phi; abstol = 1e-9; endnature
nature Charge; units = \"coul\"; access = Q; abstol = 1e-14; endnature
discipline electrical; potential Voltage; flow Current; enddiscipline
";

/// Boltzmann's constant, in J/K, and the elementary charge, in C: the `k`
/// and `q` of `$vt`. They are the NIST 1998 values that Annex D.2 of the
/// Verilog-AMS LRM 2.4.0 selects for `P_K` and `P_Q` when no
/// `PHYSICAL_CONSTANTS_*` macro is defined, which is what
/// [`Constants::default`] uses.
const K: f64 = 1.3806503e-23;
const Q: f64 = 1.602176462e-19;

fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/smoke")
        .join(relative)
}

/// Parses a smoke-test fixture on disk.
fn parse_fixture(relative: &str) -> SyntaxTree {
    let stream = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(fixture(relative))
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"))
}

/// The one module of a lowered tree.
fn one_model(tree: &SyntaxTree) -> Model {
    let models = Lowerer::new()
        .lower(tree)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    assert_eq!(models.len(), 1, "one module per tree");
    models.into_iter().next().unwrap()
}

fn lower_fixture(relative: &str) -> Model {
    one_model(&parse_fixture(relative))
}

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

/// The value of every node at `voltages`, with the model's parameters at
/// their defaults and `$temperature` at `temperature`.
fn values(model: &Model, voltages: &[f64], temperature: f64) -> Vec<Value> {
    let parameters = model
        .parameter_values(temperature, &[])
        .unwrap_or_else(|error| panic!("{error}"));
    model
        .graph
        .evaluate(&Inputs::new(voltages, &parameters, temperature))
        .unwrap_or_else(|error| panic!("{error}"))
}

fn real(value: &Value) -> f64 {
    match value {
        Value::Real(x) => *x,
        other => panic!("a real, found {other:?}"),
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
        "{actual} is not {expected}"
    );
}

/// The node of the one contribution of a model, under the multiplier the
/// simulator applies to it (LRM 6.3.6).
fn contributed(model: &Model) -> NodeId {
    assert_eq!(model.contributions.len(), 1, "{:#?}", model.contributions);
    unscaled(model, model.contributions[0].value)
}

/// The contribution under the multiplier the simulator applies to every
/// contribution to a flow (LRM 6.3.6): the expression the source wrote.
fn unscaled(model: &Model, node: NodeId) -> NodeId {
    match model.graph.node(node).kind {
        NodeKind::Binary(capsaicin_verilog_a::ast::BinaryOp::Multiply, factor, value)
            if matches!(
                model.graph.node(factor).kind,
                NodeKind::Input(Input::Mfactor)
            ) =>
        {
            value
        }
        _ => panic!("a contribution is multiplied by $mfactor"),
    }
}

fn shape(model: &Model, node: NodeId) -> String {
    let mut text = String::new();
    write_shape(model, node, &mut text);
    text
}

fn write_shape(model: &Model, node: NodeId, text: &mut String) {
    let node = model.graph.node(node);
    match &node.kind {
        NodeKind::Input(Input::Voltage(index)) => text.push_str(&format!("V{index}")),
        NodeKind::Input(Input::Parameter(index)) => text.push_str(&model.parameters[*index].name),
        NodeKind::Input(Input::Temperature) => text.push_str("$temperature"),
        NodeKind::Input(Input::Mfactor) => text.push_str("$mfactor"),
        NodeKind::Input(Input::Dynamic) => text.push_str("(dynamic)"),
        NodeKind::Input(Input::Flow(index)) => text.push_str(&format!("I{index}")),
        NodeKind::Input(Input::Given(index)) => {
            text.push_str(&format!("(given {})", model.parameters[*index].name))
        }
        NodeKind::Input(Input::Connected(index)) => text.push_str(&format!(
            "($port_connected {})",
            model.nets[model.ports[*index]].name
        )),
        NodeKind::Integer(i) => text.push_str(&format!("{i}")),
        NodeKind::Real(x) => text.push_str(&format!("{x:?}")),
        NodeKind::Unary(op, a) => {
            text.push_str(&format!("({} ", op.symbol()));
            write_shape(model, *a, text);
            text.push(')');
        }
        NodeKind::Binary(op, a, b) => {
            text.push_str(&format!("({} ", op.symbol()));
            write_shape(model, *a, text);
            text.push(' ');
            write_shape(model, *b, text);
            text.push(')');
        }
        NodeKind::Simparam { name, fallback } => {
            let named = match name {
                SimparamName::Literal(name) => format!("($simparam {name:?}"),
                SimparamName::Parameter(index) => {
                    format!("($simparam {}", model.parameters[*index].name)
                }
            };
            text.push_str(&named);
            if let Some(fallback) = fallback {
                text.push(' ');
                write_shape(model, *fallback, text);
            }
            text.push(')');
        }
        NodeKind::SimparamAbsent { name } => text.push_str(&format!("($simparam_absent {name:?})")),
        NodeKind::ToReal(a) => {
            text.push_str("(to_real ");
            write_shape(model, *a, text);
            text.push(')');
        }
        NodeKind::ToInteger(a) => {
            text.push_str("(to_integer ");
            write_shape(model, *a, text);
            text.push(')');
        }
        NodeKind::NetSum(terms) => {
            text.push_str("(net_sum");
            for term in terms {
                text.push(' ');
                write_shape(model, *term, text);
            }
            text.push(')');
        }
        NodeKind::Call(function, args) => {
            text.push_str(&format!("({}", function.name()));
            for a in args {
                text.push(' ');
                write_shape(model, *a, text);
            }
            text.push(')');
        }
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } => {
            text.push_str("(?: ");
            write_shape(model, *condition, text);
            text.push(' ');
            write_shape(model, *then, text);
            text.push(' ');
            write_shape(model, *otherwise, text);
            text.push(')');
        }
        NodeKind::Ddt(a) => {
            text.push_str("(ddt ");
            write_shape(model, *a, text);
            text.push(')');
        }
        NodeKind::Carried { index } => text.push_str(&format!("(carried {index})")),
        NodeKind::Loop(this) => {
            text.push_str("(while ");
            write_shape(model, this.condition, text);
            for carried in &this.carried {
                text.push(' ');
                write_shape(model, carried.updated, text);
            }
            text.push(')');
        }
        NodeKind::LoopResult { of, index } => {
            text.push_str(&format!("(after {of} {index})"));
        }
    }
}

#[test]
fn the_resistor_capacitor_and_diode_lower_with_no_diagnostic() {
    for (fixture, name, nets, voltages, parameters) in [
        ("resistor.va", "smoke_resistor", 2, 1, 4),
        ("capacitor.va", "smoke_capacitor", 2, 1, 2),
        ("diode.va", "smoke_diode", 2, 1, 2),
    ] {
        let model = lower_fixture(fixture);
        assert_eq!(model.name, name);
        assert_eq!(model.nets.len(), nets, "{fixture}");
        assert_eq!(model.ports.len(), nets, "{fixture}: every net is a port");
        assert_eq!(
            model.voltages.len(),
            voltages,
            "{fixture}: one branch voltage"
        );
        assert_eq!(model.parameters.len(), parameters, "{fixture}");
        // The inputs are explicit: every leaf is a branch voltage, a
        // parameter or the temperature.
        for node in model.graph.nodes() {
            if let NodeKind::Input(input) = &node.kind {
                match input {
                    Input::Voltage(index) => assert!(*index < model.voltages.len()),
                    Input::Parameter(index) | Input::Given(index) => {
                        assert!(*index < model.parameters.len())
                    }
                    Input::Flow(index) => assert!(*index < model.unknowns.len()),
                    Input::Temperature | Input::Mfactor | Input::Dynamic => {}
                    Input::Connected(index) => assert!(*index < model.ports.len()),
                }
            }
        }
        let inputs: Vec<_> = model
            .graph
            .nodes()
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Input(input) => Some(*input),
                _ => None,
            })
            .collect();
        assert!(inputs.iter().any(|i| matches!(i, Input::Voltage(_))));
        assert!(!inputs.is_empty());
    }
}

/// The resistor of `resistor.va`:
/// `I(res) <+ v / (count * r * (1.0 + tc1 * ($temperature - 273.15)))` with
/// `v = V(res)`. By hand, at the defaults `count = 1` and `tc1 = 0` it is
/// `V / r`; with `count` resistors in series and a first-order temperature
/// coefficient it is `V / (count * r * (1 + tc1 * (T - 273.15)))`.
#[test]
fn the_resistor_graph_is_the_voltage_over_the_series_resistance() {
    let model = lower_fixture("resistor.va");
    assert_eq!(
        model
            .nets
            .iter()
            .map(|n| n.name.as_str())
            .collect::<Vec<_>>(),
        ["p", "n"]
    );
    assert!(model
        .nets
        .iter()
        .all(|n| n.direction == Some(capsaicin_verilog_a::ast::Direction::Inout)));
    assert_eq!(model.voltages[0].plus, model.net("p").unwrap());
    assert_eq!(model.voltages[0].minus, Some(model.net("n").unwrap()));
    assert_eq!(
        model
            .branches
            .iter()
            .map(|b| b.name.as_deref())
            .collect::<Vec<_>>(),
        [Some("res")]
    );
    assert_eq!(model.branch("res").unwrap(), 0);
    assert_eq!(model.contributions.len(), 1);
    let flow = unscaled(&model, model.flows[model.branch("res").unwrap()].unwrap());
    assert_eq!(
        shape(&model, flow),
        "(/ V0 (* (* (to_real count) r) (+ 1.0 (* tc1 (- $temperature 273.15)))))"
    );
    // The current out of p is the flow of res, and out of n its negation.
    let current_n = model.currents[model.net("n").unwrap()].unwrap();
    assert!(matches!(
        model.graph.node(current_n).kind,
        NodeKind::Unary(capsaicin_verilog_a::ast::UnaryOp::Minus, _)
    ));
    let r = model.parameter("r").unwrap();
    let count = model.parameter("count").unwrap();
    assert_eq!(model.parameters[r].ty, Type::Real);
    assert_eq!(model.parameters[count].ty, Type::Integer);
    for (volts, resistance, series, tc1, temperature) in [
        (1.0, 1.0e3, 1.0, 0.0, 300.0),
        (-0.5, 1.0e3, 1.0, 0.0, 273.15),
        (2.0, 50.0, 3.0, 0.0, 300.0),
        (1.5, 1.0e3, 2.0, 0.01, 373.15),
        (0.0, 1.0e3, 1.0, 0.0, 300.0),
    ] {
        let parameters = [
            Value::Real(resistance),
            Value::Real(tc1),
            Value::Integer(series as i32),
            Value::String("smoke_resistor".to_string()),
        ];
        let values = model
            .graph
            .evaluate(&Inputs::new(&[volts], &parameters, temperature))
            .unwrap();
        let expected = volts / (series * resistance * (1.0 + tc1 * (temperature - 273.15)));
        close(real(&values[flow.index()]), expected);
        close(real(&values[model.currents[0].unwrap().index()]), expected);
        close(real(&values[model.currents[1].unwrap().index()]), -expected);
    }
    // The default value of every parameter is its own input at the defaults.
    let defaults = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(defaults[model.parameter("r").unwrap()], Value::Real(1000.0));
    assert_eq!(defaults[count], Value::Integer(1));
    assert_eq!(
        defaults[model.parameter("model_name").unwrap()],
        Value::String("smoke_resistor".to_string())
    );
}

/// The diode of `diode.va`: `vd = V(a, c)`, `id = is * (exp(vd / (n *
/// $vt)) - 1.0)`, `I(jd) <+ id`, with `$vt = k * T / q`.
#[test]
fn the_diode_graph_is_the_exponential_with_n_and_the_thermal_voltage() {
    let model = lower_fixture("diode.va");
    assert_eq!(model.branch("jd").unwrap(), 0);
    assert_eq!(
        shape(&model, unscaled(&model, model.flows[0].unwrap())),
        "(* is (- (exp (/ V0 (* n ($vt $temperature)))) 1.0))"
    );
    assert_eq!(
        Constants::default(),
        Constants {
            boltzmann: K,
            charge: Q,
        }
    );
    for (volts, saturation, emission, temperature) in [
        (0.6, 1.0e-14, 1.0, 300.0),
        (-0.2, 1.0e-14, 1.0, 300.0),
        (0.5, 1.0e-12, 2.0, 350.0),
        (0.0, 1.0e-14, 1.0, 273.15),
        (0.3, 1.0e-15, 1.5, 400.0),
    ] {
        let parameters = [Value::Real(saturation), Value::Real(emission)];
        let values = model
            .graph
            .evaluate(&Inputs::new(&[volts], &parameters, temperature))
            .unwrap();
        let vt = K * temperature / Q;
        let expected = saturation * ((volts / (emission * vt)).exp() - 1.0);
        let flow = model.flows[0].unwrap();
        close(real(&values[flow.index()]), expected);
        close(
            real(&values[model.currents[model.net("a").unwrap()].unwrap().index()]),
            expected,
        );
    }
    // `$vt` at 300 K by hand: k * 300 / q.
    let parameters = [Value::Real(1.0e-14), Value::Real(1.0)];
    let values = model
        .graph
        .evaluate(&Inputs::new(&[0.0], &parameters, 300.0))
        .unwrap();
    let vt = model
        .graph
        .nodes()
        .iter()
        .position(|node| matches!(&node.kind, NodeKind::Call(Function::Vt, _)))
        .unwrap();
    assert!(shape(&model, model.flows[0].unwrap()).contains("($vt $temperature)"));
    close(real(&values[vt]), 0.025852026903638286);
    // Another selection of the constants, as an oracle build would carry.
    let spice = Constants {
        boltzmann: 1.3806226e-23,
        charge: 1.6021918e-19,
    };
    let inputs = Inputs {
        constants: spice,
        ..Inputs::new(&[0.0], &parameters, 300.0)
    };
    let values = model.graph.evaluate(&inputs).unwrap();
    close(real(&values[vt]), 1.3806226e-23 * 300.0 / 1.6021918e-19);
}

/// The capacitor of `capacitor.va`: two contributions to `I(p, n)`, the
/// first `ddt(c * V(p, n))` through a macro and the second `leak * V(p, n)`.
#[test]
fn the_capacitor_charge_is_inside_ddt_and_the_leak_stays_outside() {
    let model = lower_fixture("capacitor.va");
    assert!(model.branches.iter().all(|b| b.name.is_none()));
    assert_eq!(model.branches.len(), 1);
    assert_eq!(model.contributions.len(), 2);
    assert_eq!(
        shape(&model, unscaled(&model, model.contributions[0].value)),
        "(ddt (* c V0))"
    );
    assert_eq!(
        shape(&model, unscaled(&model, model.contributions[1].value)),
        "(* leak V0)",
        "the leak is outside ddt"
    );
    // The charge is the operand of ddt.
    let NodeKind::Ddt(charge) = model
        .graph
        .node(unscaled(&model, model.contributions[0].value))
        .kind
    else {
        panic!("the first contribution is a ddt");
    };
    assert_eq!(shape(&model, charge), "(* c V0)");
    assert!(matches!(
        model.graph.node(charge).kind,
        NodeKind::Binary(capsaicin_verilog_a::ast::BinaryOp::Multiply, _, _)
    ));
    // At an operating point ddt is zero, so the flow is the leak alone.
    let parameters = [Value::Real(1.0e-12), Value::Real(1.0e-3)];
    let values = model
        .graph
        .evaluate(&Inputs::new(&[2.0], &parameters, 300.0))
        .unwrap();
    close(real(&values[charge.index()]), 2.0e-12);
    close(real(&values[model.contributions[0].value.index()]), 0.0);
    close(real(&values[model.flows[0].unwrap().index()]), 2.0e-3);
    let site = &model.contributions[0].site;
    let tree = parse_fixture("capacitor.va");
    assert_eq!(
        tree.position(site),
        {
            let path = tree
                .sources
                .files()
                .iter()
                .find(|file| file.path.ends_with("capacitor.va"))
                .unwrap()
                .path
                .clone();
            let (line, column) = common::line_column(
                &std::fs::read_to_string(fixture("capacitor.va")).unwrap(),
                "I(p, n) <+ `SMOKE",
                0,
            );
            capsaicin_verilog_a::Location { path, line, column }
        }
        .to_string()
    );
}

/// `tc1` and `count` of the resistor keep their ranges, and `count` is an
/// integer parameter with an excluded value.
#[test]
fn the_parameters_keep_their_identities_types_and_ranges() {
    let model = lower_fixture("resistor.va");
    let names: Vec<&str> = model.parameters.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["r", "tc1", "count", "model_name"]);
    for parameter in &model.parameters {
        assert_eq!(
            parameter.keyword,
            capsaicin_verilog_a::ast::ParameterKeyword::Parameter
        );
        assert!(parameter.site.start.start > 0);
    }
    let r = &model.parameters[0];
    assert_eq!(r.ty, Type::Real);
    assert_eq!(r.ranges.len(), 1);
    let RangeBound::Interval(interval) = &r.ranges[0].bound else {
        panic!("from (0.0:inf)");
    };
    assert_eq!(r.ranges[0].keyword, RangeKeyword::From);
    assert!(!interval.low_included && !interval.high_included);
    assert_eq!(interval.high, Bound::Inf);
    assert!(matches!(interval.low, Bound::Value(_)));
    let count = &model.parameters[2];
    assert_eq!(count.ty, Type::Integer);
    assert_eq!(count.ranges.len(), 2);
    let RangeBound::Interval(half_open) = &count.ranges[0].bound else {
        panic!("from [1:inf)");
    };
    assert!(half_open.low_included && !half_open.high_included);
    assert_eq!(half_open.high, Bound::Inf);
    assert!(matches!(count.ranges[1].bound, RangeBound::Single(_)));
    assert_eq!(count.ranges[1].keyword, RangeKeyword::Exclude);
    assert_eq!(
        model.parameters[3].default,
        ParameterDefault::Text("smoke_resistor".to_string())
    );
    assert_eq!(model.parameters[3].ty, Type::String);
    assert_eq!(model.parameters[3].input, None);
    // A default that is checked against its range: 2 is excluded from count.
    assert_eq!(
        model.parameter_values(300.0, &[None, None, Some(Value::Integer(2)), None]),
        Err(ParameterError::OutOfRange {
            parameter: 2,
            value: Value::Integer(2)
        })
    );
    assert_eq!(
        model.parameter_values(300.0, &[Some(Value::Real(-1.0)), None, None, None]),
        Err(ParameterError::OutOfRange {
            parameter: 0,
            value: Value::Real(-1.0)
        })
    );
    assert!(model
        .parameter_values(300.0, &[Some(Value::Real(1.0)), None, None, None])
        .is_ok());
    // An integer value for a real parameter is converted; a real for an
    // integer parameter is rounded; a string is not a number.
    assert_eq!(
        model
            .parameter_values(300.0, &[Some(Value::Integer(2)), None, None, None])
            .unwrap()[0],
        Value::Real(2.0)
    );
    assert_eq!(
        model
            .parameter_values(300.0, &[None, None, Some(Value::Real(3.5)), None])
            .unwrap()[2],
        Value::Integer(4)
    );
    assert_eq!(
        model.parameter_values(300.0, &[None, None, None, Some(Value::Integer(1))]),
        Err(ParameterError::Type {
            parameter: 3,
            value: Value::Integer(1)
        })
    );
}

/// A default reads the parameters declared before it, as inputs; an
/// override of one of them reaches the default that reads it (LRM 3.4).
#[test]
fn a_parameter_default_reads_an_earlier_parameter_and_an_override_reaches_it() {
    let model = module(
        "  parameter real a = 1.0;\n  parameter real b = 2.0 * a + 1.0;\n  parameter integer k = 3;\n  localparam real half = b / 2.0;\n  analog I(p, n) <+ b / a + k;\n",
    );
    let a = model.parameter("a").unwrap();
    let b = model.parameter("b").unwrap();
    let half = model.parameter("half").unwrap();
    let default = |index: usize| match &model.parameters[index].default {
        ParameterDefault::Number(node) => *node,
        other => panic!("expected a lowered numeric default, got {other:?}"),
    };
    assert_eq!(shape(&model, default(b)), "(+ (* 2.0 a) 1.0)");
    assert_eq!(shape(&model, default(half)), "(/ b 2.0)");
    assert_eq!(
        shape(&model, contributed(&model)),
        "(+ (/ b a) (to_real k))"
    );
    assert_eq!(
        model.parameters[half].keyword,
        capsaicin_verilog_a::ast::ParameterKeyword::Localparam
    );
    let defaults = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(defaults[b], Value::Real(3.0));
    assert_eq!(defaults[half], Value::Real(1.5));
    let overrides = [Some(Value::Real(5.0)), None, None, None];
    let values = model.parameter_values(300.0, &overrides).unwrap();
    assert_eq!(values[a], Value::Real(5.0));
    assert_eq!(values[b], Value::Real(11.0));
    assert_eq!(values[half], Value::Real(5.5));
    let values = model
        .graph
        .evaluate(&Inputs::new(&[0.0], &values, 300.0))
        .unwrap();
    close(real(&values[contributed(&model).index()]), 5.2);
    assert_eq!(
        model.parameter_values(300.0, &[None, None, None, Some(Value::Real(1.0))]),
        Err(ParameterError::NotOverridable(half))
    );
}

/// The access function names come from the natures a discipline binds, not
/// from the spelling `V` and `I` (LRM 4.4, 5.5.1): the generic `potential`
/// and `flow` work whatever the names are.
#[test]
fn access_functions_come_from_the_natures_and_disciplines_not_the_spelling() {
    let disciplines = "nature Potential; units = \"V\"; access = vol; abstol = 1e-6; endnature\nnature Flow; units = \"A\"; access = cur; abstol = 1e-12; endnature\ndiscipline electrical; potential Potential; flow Flow; enddiscipline\n";
    let tree = common::tree(&format!(
        "{disciplines}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  analog begin\n    cur(p, n) <+ vol(p, n);\n    I(p, n) <+ 2.0;\n  end\nendmodule\n"
    ));
    let diagnostics = Lowerer::new().lower(&tree).unwrap_err();
    assert_eq!(
        diagnostics.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["<string>:9:5: error[unknown_symbol]: 'I' is neither an access function of the discipline 'electrical' (vol for the potential and cur for the flow) nor a supported function"]
    );
    let tree = common::tree(&format!(
        "{disciplines}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  analog begin\n    cur(p, n) <+ vol(p, n);\n    cur(p, n) <+ potential(p, n) * 2.0;\n  end\nendmodule\n"
    ));
    let model = one_model(&tree);
    assert_eq!(model.contributions.len(), 2);
    let values = values(&model, &[0.25], 300.0);
    close(real(&values[model.flows[0].unwrap().index()]), 0.75);
}

/// Each contribution has the value of the variable at its statement.
#[test]
fn assignments_lower_in_statement_order() {
    let model = module(
        "  real x;\n  analog begin\n    x = 1.0;\n    I(p, n) <+ x;\n    x = x + V(p, n);\n    I(p, n) <+ x;\n    x = 3.0;\n  end\n",
    );
    assert_eq!(model.contributions.len(), 2);
    assert_eq!(
        shape(&model, unscaled(&model, model.contributions[0].value)),
        "1.0"
    );
    assert_eq!(
        shape(&model, unscaled(&model, model.contributions[1].value)),
        "(+ 1.0 V0)"
    );
    let values = values(&model, &[10.0], 300.0);
    close(real(&values[model.contributions[0].value.index()]), 1.0);
    close(real(&values[model.contributions[1].value.index()]), 11.0);
    close(real(&values[model.currents[0].unwrap().index()]), 12.0);
}

/// A branch is directed from its first terminal to its second (LRM
/// 5.6.1.1): `V(c, a)` is `-V(a, c)`, a contribution to the reversed pair
/// is the negation of its flow, and contributions add (LRM 5.6.1.2).
#[test]
fn branch_direction_holds_for_voltages_and_for_contributions() {
    let model = four_nets(
        "  real v, w;\n  analog begin\n    v = V(c, a);\n    w = V(a, c);\n    I(n, p) <+ 1.0;\n    I(p, n) <+ 2.0;\n    I(p, n) <+ 3.0;\n  end\n",
    );
    let a = model.net("a").unwrap();
    let c = model.net("c").unwrap();
    let p = model.net("p").unwrap();
    let n = model.net("n").unwrap();
    assert_eq!(
        model
            .voltages
            .iter()
            .map(|v| (v.plus, v.minus))
            .collect::<Vec<_>>(),
        [(c, Some(a)), (n, Some(p))],
        "each pair takes the direction of its first reference"
    );
    let nodes = model.graph.nodes();
    assert_eq!(
        nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Input(Input::Voltage(_))))
            .count(),
        2,
        "two voltages, (c, a) and (n, p)"
    );
    let negations = nodes
        .iter()
        .filter(|node| {
            matches!(
                &node.kind,
                NodeKind::Unary(capsaicin_verilog_a::ast::UnaryOp::Minus, operand)
                    if *operand == model.voltages[0].node
            )
        })
        .count();
    assert_eq!(negations, 1, "V(a, c) is the one negation of V(c, a)");
    // Reading V(c, a) makes an unnamed branch for that pair too (LRM 5.4.1).
    assert_eq!(
        model.branches.len(),
        2,
        "the unnamed branches (c, a) and (n, p)"
    );
    let np = model
        .branches
        .iter()
        .position(|b| (b.plus, b.minus) == (n, Some(p)))
        .unwrap();
    assert_eq!(model.flows[0], None, "nothing flows through (c, a)");
    assert_eq!(
        model
            .contributions
            .iter()
            .map(|c| shape(&model, unscaled(&model, c.value)))
            .collect::<Vec<_>>(),
        ["1.0", "(- 2.0)", "(- 3.0)"]
    );
    let values = values(&model, &[0.0, 0.0], 300.0);
    let flow = model.flows[np].unwrap();
    close(real(&values[flow.index()]), -4.0);
    close(real(&values[model.currents[p].unwrap().index()]), 4.0);
    close(real(&values[model.currents[n].unwrap().index()]), -4.0);
    assert_eq!(model.currents[a], None);
    assert_eq!(model.currents[c], None);
}

/// A named branch and the terminal pair over the same nets read the same
/// voltage, and their contributions both leave the first net and enter the
/// second.
#[test]
fn a_named_branch_and_its_terminal_pair_give_the_same_voltage_and_currents() {
    let model = module(
        "  branch (p, n) b;\n  real v, w;\n  analog begin\n    v = V(b);\n    w = V(p, n);\n    I(b) <+ 1.0;\n    I(p, n) <+ 2.0;\n  end\n",
    );
    assert_eq!(model.voltages.len(), 1);
    assert_eq!(
        model
            .graph
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Input(Input::Voltage(_))))
            .count(),
        1,
        "V(b) and V(p, n) are one input"
    );
    assert_eq!(
        model.voltage_of(model.branch("b").unwrap()),
        Some((model.voltages[0].node, false))
    );
    assert_eq!(
        model
            .branches
            .iter()
            .map(|b| b.name.as_deref())
            .collect::<Vec<_>>(),
        [Some("b"), None]
    );
    let values = values(&model, &[0.5], 300.0);
    close(real(&values[model.flows[0].unwrap().index()]), 1.0);
    close(real(&values[model.flows[1].unwrap().index()]), 2.0);
    close(real(&values[model.currents[0].unwrap().index()]), 3.0);
    close(real(&values[model.currents[1].unwrap().index()]), -3.0);
    close(real(&values[model.voltages[0].node.index()]), 0.5);
}

/// Integer and real arithmetic stay apart (LRM 4.2.1.3): `7 / 2` is the
/// integer 3 and `7 / 2.0` is the real 3.5, with the conversion explicit.
#[test]
fn integer_division_does_not_become_real_division() {
    let model = module(
        "  parameter integer a = 7, b = 2;\n  analog begin\n    I(p, n) <+ a / b;\n    I(p, n) <+ a / 2.0;\n  end\n",
    );
    let quotient = match model
        .graph
        .node(unscaled(&model, model.contributions[0].value))
        .kind
    {
        NodeKind::ToReal(operand) => {
            assert_eq!(model.graph.node(operand).ty, Type::Integer);
            operand
        }
        _ => panic!("the integer quotient is converted to a real for the flow"),
    };
    assert_eq!(shape(&model, quotient), "(/ a b)");
    assert_eq!(
        shape(&model, unscaled(&model, model.contributions[1].value)),
        "(/ (to_real a) 2.0)"
    );
    let values = values(&model, &[0.0], 300.0);
    assert_eq!(values[quotient.index()], Value::Integer(3));
    close(real(&values[model.flows[0].unwrap().index()]), 6.5);
}

/// The arms of an `if` are merged with a select on its condition: each
/// contribution and each variable assigned in an arm takes the arm's value.
#[test]
fn an_if_merges_the_contributions_and_variables_of_its_arms() {
    let model = module(
        "  analog begin : evaluate\n    real x;\n    x = 0.0;\n    if (V(p, n) > 0.5) begin\n      I(p, n) <+ 1.0;\n      x = 1.0;\n    end else if (V(p, n) < -0.5) begin\n      I(p, n) <+ 5.0;\n    end else begin\n      x = 2.0;\n    end\n    I(p, n) <+ x;\n  end\n",
    );
    assert_eq!(
        model.contributions.len(),
        2,
        "the merged contribution, then the last one"
    );
    assert!(matches!(
        model.graph.node(model.contributions[0].value).kind,
        NodeKind::Select { .. }
    ));
    for (volts, expected) in [(1.0, 2.0), (-1.0, 5.0), (0.0, 2.0)] {
        let values = values(&model, &[volts], 300.0);
        close(real(&values[model.flows[0].unwrap().index()]), expected);
    }
    // Without an else, the arm that is not taken contributes nothing.
    let model = module("  analog if (V(p, n) > 0.5) I(p, n) <+ 1.0;\n");
    for (volts, expected) in [(1.0, 1.0), (0.0, 0.0)] {
        let values = values(&model, &[volts], 300.0);
        close(real(&values[model.flows[0].unwrap().index()]), expected);
    }
}

#[test]
fn the_conditional_operator_is_a_select() {
    let model = module("  analog I(p, n) <+ V(p, n) > 0.0 ? 1.0 : 2.0;\n");
    assert!(matches!(
        model.graph.node(contributed(&model)).kind,
        NodeKind::Select { .. }
    ));
    for (volts, expected) in [(1.0, 1.0), (-1.0, 2.0)] {
        let values = values(&model, &[volts], 300.0);
        close(real(&values[contributed(&model).index()]), expected);
    }
}

/// An analog operator may stand in a conditional whose condition cannot
/// change during the simulation, and not in another (LRM 4.5.15).
#[test]
fn ddt_in_a_conditional_needs_a_condition_that_cannot_change() {
    let model = module(
        "  parameter integer integrate = 1;\n  analog if (integrate) I(p, n) <+ ddt(V(p, n));\n",
    );
    // The multiplier of the instance scales the contribution inside the arm.
    let flow = model.flows[0].unwrap();
    assert!(matches!(
        model.graph.node(flow).kind,
        NodeKind::Select { .. }
    ));
    assert_eq!(
        shape(&model, flow),
        "(?: integrate (* $mfactor (ddt V0)) 0.0)"
    );
    let tree = common::tree(&format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  analog begin : evaluate\n    real x;\n    x = V(p, n) > 0.5;\n    if (x) I(p, n) <+ ddt(V(p, n));\n  end\nendmodule\n"
    ));
    assert!(Lowerer::new().lower(&tree).is_err());
}

#[test]
fn the_mathematical_functions_evaluate() {
    let model = module(
        "  analog I(p, n) <+ ln(exp(1.0)) + log(100.0) + sqrt(4.0) + pow(2.0, 3.0) + min(1, 2) + max(1.0, 2) + abs(-1.0) + floor(1.5) + ceil(1.2) + sin(0.0) + cos(0.0) + tan(0.0) + atan2(1.0, 1.0) * 4.0 + hypot(3.0, 4.0) + tanh(0.0) + floor(1.5) - ceil(1.2) - 1.0;\n",
    );
    let values = values(&model, &[0.0], 300.0);
    let flow = model.flows[0].unwrap();
    close(real(&values[flow.index()]), 24.0 + std::f64::consts::PI);
    let min = model
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Call(Function::Min, _)))
        .unwrap();
    assert_eq!(
        min.ty,
        Type::Integer,
        "min of two integers is an integer (LRM 4.3.1)"
    );
    assert!(model.graph.nodes().iter().any(|node| matches!(
        &node.kind,
        NodeKind::Call(Function::Max, args) if args.iter().all(|a| model.graph.node(*a).ty == Type::Real)
    )));
}

#[test]
fn a_parameter_of_another_numeric_type_is_converted_and_an_untyped_one_follows_its_default() {
    let model = module(
        "  parameter real r = 1;\n  parameter integer k = 2.6;\n  parameter untyped = 2.5;\n  parameter whole = 4;\n  analog I(p, n) <+ r + k + untyped + whole;\n",
    );
    let defaults = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(defaults[model.parameter("r").unwrap()], Value::Real(1.0));
    assert_eq!(defaults[model.parameter("k").unwrap()], Value::Integer(3));
    assert_eq!(
        defaults[model.parameter("untyped").unwrap()],
        Value::Real(2.5)
    );
    assert_eq!(
        defaults[model.parameter("whole").unwrap()],
        Value::Integer(4)
    );
    assert_eq!(
        model.parameters[model.parameter("untyped").unwrap()].ty,
        Type::Real
    );
    assert_eq!(
        model.parameters[model.parameter("whole").unwrap()].ty,
        Type::Integer
    );
}

#[test]
fn read_only_variables_start_at_zero_and_assignments_follow_the_declared_type() {
    let model = module(
        "  real x;\n  integer zero_code, i;\n  analog begin\n    I(p, n) <+ x + zero_code;\n    i = 2.5;\n    I(p, n) <+ i;\n  end\n",
    );
    let values = values(&model, &[1.0], 300.0);
    close(real(&values[model.contributions[0].value.index()]), 0.0);
    close(real(&values[model.contributions[1].value.index()]), 3.0);
}

#[test]
fn a_derived_nature_inherits_its_access_function_and_a_net_is_of_its_discipline() {
    let tree = common::tree(&format!(
        "{ELECTRICAL}nature PosRail : Voltage;\n  abstol = 1e-9;\nendnature\ndiscipline rail; potential PosRail; flow Current; enddiscipline\nmodule m(p, n);\n  inout p, n;\n  rail p, n;\n  analog I(p, n) <+ V(p, n);\nendmodule\n"
    ));
    let model = one_model(&tree);
    assert_eq!(model.nets[0].discipline.as_deref(), Some("rail"));
    assert_eq!(shape(&model, contributed(&model)), "V0");
}

#[test]
fn a_tolerance_can_be_any_numeric_constant_expression() {
    for value in ["abs(-1e-6)", "~0 + 2", "1.0 > 0.0 ? pow(10, -6) : 1 % 0"] {
        let model = one_model(&common::tree(&format!(
            "{ELECTRICAL}nature PosRail : Voltage;\n  abstol = {value};\nendnature\ndiscipline rail; potential PosRail; flow Current; potential.abstol = {value}; enddiscipline\nmodule m(p, n);\n  inout p, n;\n  rail p, n;\n  analog I(p, n) <+ V(p, n);\nendmodule\n"
        )));
        assert_eq!(shape(&model, contributed(&model)), "V0", "{value}");
    }
}

#[test]
fn ports_of_the_header_resolve_and_strobe_has_no_effect() {
    let tree = common::tree(&format!(
        "{ELECTRICAL}module m(inout electrical p, n);\n  parameter real r = 1.0k;\n  analog begin\n    $strobe(\"v = %g\", V(p, n));\n    I(p, n) <+ V(p, n) / r;\n  end\nendmodule\n"
    ));
    let model = one_model(&tree);
    assert_eq!(model.ports.len(), 2);
    assert_eq!(model.nets[0].discipline.as_deref(), Some("electrical"));
    assert_eq!(
        model.nets[0].direction,
        Some(capsaicin_verilog_a::ast::Direction::Inout)
    );
    assert_eq!(model.contributions.len(), 1);
    let values = values(&model, &[10.0], 300.0);
    close(real(&values[model.flows[0].unwrap().index()]), 0.01);
}

#[test]
fn a_module_with_no_analog_block_lowers_to_an_empty_graph_of_inputs() {
    let tree = common::tree(&format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  parameter real c = 1.0p;\nendmodule\n"
    ));
    let model = one_model(&tree);
    assert!(model.contributions.is_empty());
    assert!(model.voltages.is_empty());
    assert_eq!(model.parameters.len(), 1);
    assert!(model.graph.nodes().iter().all(|node| matches!(
        node.kind,
        NodeKind::Input(Input::Parameter(_)) | NodeKind::Real(_)
    )));
}

#[test]
fn a_based_constant_and_an_integer_literal_have_their_values() {
    let model = module(
        "  parameter integer mask = 4'hF;\n  parameter integer negative = 'sh 8000_0000;\n  parameter integer signed_byte = 8'shFF;\n  parameter integer big = 2_147_483_647;\n  analog I(p, n) <+ mask + negative + signed_byte + big;\n",
    );
    let defaults = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(
        defaults[model.parameter("mask").unwrap()],
        Value::Integer(15)
    );
    assert_eq!(
        defaults[model.parameter("negative").unwrap()],
        Value::Integer(i32::MIN)
    );
    assert_eq!(
        defaults[model.parameter("signed_byte").unwrap()],
        Value::Integer(-1)
    );
    assert_eq!(
        defaults[model.parameter("big").unwrap()],
        Value::Integer(i32::MAX)
    );
}

#[test]
fn binding_reads_only_required_defaults_and_bounds() {
    let model = module(
        "parameter integer a = 5, b = a & 1, c = 1 / 0 from [b:a];
         integer k;
         analog begin
            k = V(p,n);
            I(p,n) <+ k + c;
         end",
    );
    let parameters = model
        .parameter_values(300.0, &[None, None, Some(Value::Integer(3))])
        .unwrap();
    assert_eq!(
        parameters,
        [Value::Integer(5), Value::Integer(1), Value::Integer(3)]
    );
    assert!(matches!(
        model.parameter_values(
            300.0,
            &[Some(Value::Integer(1)), None, Some(Value::Integer(3))]
        ),
        Err(ParameterError::InvalidRange { parameter: 2 })
    ));
    assert!(matches!(
        model.parameter_values(300.0, &[None, None, Some(Value::Integer(9))]),
        Err(ParameterError::OutOfRange { parameter: 2, .. })
    ));
    let point = model
        .operating_point(&Inputs::new(&[2.0], &parameters, 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(5.0))]);
    assert!(matches!(
        model.parameter_values(300.0, &[]),
        Err(ParameterError::Evaluation(EvalError::DivideByZero(_)))
    ));
}

#[test]
fn analog_conversions_wait_for_the_operating_point() {
    let model = module(
        "parameter real scale = 2.0; integer k;
        analog begin k = V(p,n); I(p,n) <+ scale * k; end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(parameters, [Value::Real(2.0)]);
    assert!(matches!(
        model.operating_point(&Inputs::new(&[1e20], &parameters, 300.0)),
        Err(EvalError::RealOutOfRange(_))
    ));
}

#[test]
fn string_defaults_follow_overrides_through_other_defaults() {
    for defaults in [
        r#"a = "old", b = a, c = b"#,
        r#"a = ("old"), b = ((a)), c = (b)"#,
    ] {
        let model = module(&format!("parameter string {defaults};"));
        let new = Value::String("new".into());
        assert_eq!(
            model.parameter_values(300.0, &[Some(new.clone())]).unwrap(),
            vec![new; 3]
        );
    }
}

#[test]
fn allowed_ranges_form_a_union_with_exclusions() {
    let model = module("parameter integer k = 2 from [1:3] from [5:7] exclude 6 exclude (0:2);");
    for k in 0..=8 {
        let result = model.parameter_values(300.0, &[Some(Value::Integer(k))]);
        if matches!(k, 2 | 3 | 5 | 7) {
            assert_eq!(result.unwrap(), [Value::Integer(k)]);
        } else {
            assert!(
                matches!(result, Err(ParameterError::OutOfRange { .. })),
                "k = {k}"
            );
        }
    }
}

#[test]
fn a_select_reads_only_the_active_arm_at_an_operating_point() {
    for statement in [
        "if (k == 1) I(p,n) <+ 3; else I(p,n) <+ 1 / (k - 1);",
        "I(p,n) <+ (k == 1) ? 3 : 1 / (k - 1);",
        "I(p,n) <+ (k != 1) ? 1 / (k - 1) : 3;",
    ] {
        let model = module(&format!(
            "integer k; analog begin k = V(p,n); {statement} end"
        ));
        for (voltage, expected) in [(1.0, 3.0), (2.0, 1.0)] {
            let point = model
                .operating_point(&Inputs::new(&[voltage], &[], 300.0))
                .unwrap();
            assert_eq!(point.flows, [Some(Value::Real(expected))]);
            assert_eq!(
                point.currents,
                [Some(Value::Real(expected)), Some(Value::Real(-expected))]
            );
        }
    }
    let model = module("analog I(p,n) <+ V(p,n) ? 1 / 0 : 1;");
    let zero = Inputs::new(&[0.0], &[], 300.0);
    assert_eq!(
        model.operating_point(&zero).unwrap().flows,
        [Some(Value::Real(1.0))]
    );
    assert!(matches!(
        model.graph.evaluate(&zero),
        Err(EvalError::DivideByZero(_))
    ));
    assert!(matches!(
        model.operating_point(&Inputs::new(&[1.0], &[], 300.0)),
        Err(EvalError::DivideByZero(_))
    ));
}

#[test]
fn integer_results_keep_their_type_for_the_next_operator() {
    for (expression, expected) in [
        ("abs(-7) / 2", 3),
        ("(1.0 < 2.0) / 2", 0),
        ("(1.0 == 1.0) / 2", 0),
        ("(1.0 && 2.0) & 1", 1),
        ("(0.0 || 0.5) / 2", 0),
        ("-2 >> 1", i32::MAX),
        ("1 << 32", 0),
        ("-1 >> 32", 0),
        ("1 << (-1)", 0),
        ("2 ** (-1)", 0),
        ("(-1) ** (-3)", -1),
        ("32'sh80000000 / (-1)", i32::MIN),
        ("32'sh80000000 % (-1)", 0),
    ] {
        let model = module(&format!("analog I(p,n) <+ {expression};"));
        let nodes = values(&model, &[0.0], 300.0);
        for (node, value) in model.graph.nodes().iter().zip(&nodes) {
            assert_eq!(node.ty, value.ty(), "{expression}: {node:?}");
        }
        assert_eq!(
            nodes[contributed(&model).index()],
            Value::Real(f64::from(expected)),
            "{expression}"
        );
    }
}

#[test]
fn a_long_else_if_chain_selects_the_first_matching_arm() {
    let chain = "if (0) I(p,n) <+ 1; else ".repeat(5000);
    let model = module(&format!(
        "analog {chain}if (1) I(p,n) <+ 2; else I(p,n) <+ 3;"
    ));
    let point = model
        .operating_point(&Inputs::new(&[0.0], &[], 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(2.0))]);
}

#[test]
fn an_override_cannot_change_the_type_of_an_untyped_parameter() {
    let model = module("parameter gain = 1; parameter real half = gain / 2;");
    assert!(matches!(
        model.parameter_values(300.0, &[Some(Value::Real(2.5))]),
        Err(ParameterError::TypeChange { parameter: 0, .. })
    ));
    assert_eq!(
        model
            .parameter_values(300.0, &[Some(Value::Integer(5))])
            .unwrap(),
        [Value::Integer(5), Value::Real(2.0)]
    );
}

#[test]
fn logical_operators_read_the_right_operand_only_when_it_decides() {
    let model = module(
        "integer k; analog begin k = V(p,n);
         I(p,n) <+ (k != 0 && 10 / k > 1) + 2 * (k == 0 || 10 / k > 1); end",
    );
    for (voltage, expected) in [(0.0, 2.0), (2.0, 3.0), (20.0, 0.0)] {
        let point = model
            .operating_point(&Inputs::new(&[voltage], &[], 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(expected))], "{voltage}");
    }
    let defaults =
        module("parameter integer k = 0, a = k != 0 && 10 / k > 1, o = k == 0 || 10 / k > 1;");
    assert_eq!(
        defaults.parameter_values(300.0, &[]).unwrap(),
        [0, 0, 1].map(Value::Integer)
    );
    let required = module("parameter integer k = 0, a = k == 0 && 10 / k > 1;");
    assert!(matches!(
        required.parameter_values(300.0, &[]),
        Err(ParameterError::Evaluation(EvalError::DivideByZero(_)))
    ));
}

#[test]
fn a_parameter_of_a_named_block_is_private() {
    let model = module("analog begin : evaluate parameter real gain = 2.0; I(p,n) <+ gain; end");
    assert_eq!(model.parameter("gain"), None);
    assert!(matches!(
        model.parameter_values(300.0, &[Some(Value::Real(17.0))]),
        Err(ParameterError::NotOverridable(0))
    ));
}

#[test]
fn arguments_outside_a_domain_are_errors() {
    for expression in [
        "3.0 % 0.0",
        "asin(2.0)",
        "acos(-2.0)",
        "ln(0.0)",
        "log(-1.0)",
        "sqrt(-1.0)",
        "acosh(0.5)",
        "atanh(1.0)",
        "pow(-8.0, 0.5)",
        "pow(0.0, 0.0)",
        "pow(0.0, -1.0)",
        "0.0 ** (-1.0)",
    ] {
        let model = module(&format!("analog I(p,n) <+ {expression};"));
        assert!(
            matches!(
                model.operating_point(&Inputs::new(&[0.0], &[], 300.0)),
                Err(EvalError::Domain(_))
            ),
            "{expression}"
        );
    }
}

#[test]
fn zero_base_pow_accepts_positive_exponents_and_power_accepts_zero() {
    let model = module("analog I(p,n) <+ pow(0.0, 0.5) + (0.0 ** 0.0);");
    let point = model
        .operating_point(&Inputs::new(&[], &[], 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(1.0))]);
}

#[test]
fn a_reversed_or_empty_interval_is_an_error() {
    for range in ["exclude [10.0:2.0]", "from [1.0:1.0]"] {
        let model = module(&format!("parameter real r = 1.0 {range};"));
        assert!(
            matches!(
                model.parameter_values(300.0, &[]),
                Err(ParameterError::InvalidRange { parameter: 0 })
            ),
            "{range}"
        );
    }
}

#[test]
fn disciplines_with_the_same_natures_are_compatible() {
    one_model(&common::tree(&format!(
        "{ELECTRICAL}discipline other; potential Voltage; flow Current; enddiscipline
module m(p, n); inout p, n; electrical p; other n; analog I(p,n) <+ V(p,n); endmodule\n"
    )));
}

#[test]
fn wide_decimal_and_based_literals_agree_in_real_defaults_and_flows() {
    let model = module(
        "parameter real a = 4_294_967_296, b = 64'sh0000000100000000;
         parameter real rounded = 340282366920938463463374607431768211457;
         parameter integer low = 340282366920938463463374607431768211457;
         analog begin
             I(p,n) <+ a - b;
             I(p) <+ (4294967296);
             I(n) <+ 64'sh0000000100000000;
         end",
    );
    let wide = Value::Real(4_294_967_296.0);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    // 2^128 + 1 rounds to 2^128 as a real and truncates to 1 as an integer.
    assert_eq!(
        parameters,
        [
            wide.clone(),
            wide.clone(),
            Value::Real(2.0_f64.powi(128)),
            Value::Integer(1)
        ]
    );
    let point = model
        .operating_point(&Inputs::new(&[], &parameters, 300.0))
        .unwrap();
    assert_eq!(
        point.flows,
        [Some(Value::Real(0.0)), Some(wide.clone()), Some(wide)]
    );
}

#[test]
fn directly_assigned_literals_extend_to_the_declared_type() {
    let model = module(
        "parameter integer mask = (4'h1f);
         parameter real wide = 64'sh0000000100000000, negative = 64'shffffffff00000000,
                        unsigned_max = 32'hffffffff, decimal = 'sd2147483648, padded = 'sh0ffffffff;
         parameter integer truncated = 64'sh12345678ffffffff;
         real r = 4'shf;
         analog begin : b integer i = 8'hff; r = 8'sh80; I(p,n) <+ mask + r + i; end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(
        parameters,
        [
            Value::Integer(15),
            Value::Real(4_294_967_296.0),
            Value::Real(-4_294_967_296.0),
            Value::Real(4_294_967_295.0),
            Value::Real(2_147_483_648.0),
            Value::Real(4_294_967_295.0),
            Value::Integer(-1),
        ]
    );
    let point = model
        .operating_point(&Inputs::new(&[], &parameters, 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(142.0))]);
}

#[test]
fn a_branch_uses_shared_aspects_and_compares_inherited_units() {
    let tree = common::tree(&format!(
        "{ELECTRICAL}nature OtherVoltage; units = \"V\"; access = OtherV; abstol = 1e-6; endnature
         nature SenseVoltage : OtherVoltage; endnature
         discipline other; potential SenseVoltage; flow Current; enddiscipline
         discipline sense; potential Voltage; enddiscipline
         module m(p,n,s); inout p,n; output s; electrical p; other n; sense s;
         branch (n,p) b;
         analog I(p,n) <+ potential(b) + V(s,p);
         endmodule"
    ));
    let model = one_model(&tree);
    let point = model
        .operating_point(&Inputs::new(&[2.0, 3.0], &[], 300.0))
        .unwrap();
    assert_eq!(
        point.currents,
        [Some(Value::Real(5.0)), Some(Value::Real(-5.0)), None]
    );
}

#[test]
fn logical_and_conditional_expressions_containing_ddt_evaluate_all_operands() {
    // The `+ 0` keeps the comparison an integer beside the integer arm.
    let with_ddt = "((abs(ddt(V(p,n))) + (1 / 0) > 0.0) + 0)";
    for expression in [
        format!("0 && {with_ddt}"),
        format!("1 || {with_ddt}"),
        format!("0 ? {with_ddt} : 7"),
        format!("1 ? 7 : {with_ddt}"),
        // An analog operator on the deciding side still requires the other side.
        "(ddt(V(p,n)) != 0) && (1 / 0)".to_string(),
        "(ddt(V(p,n)) == 0) || (1 / 0)".to_string(),
        "ddt(V(p,n)) ? (1 / 0) : 7".to_string(),
        "1 ? ddt(V(p,n)) : (1 / 0)".to_string(),
    ] {
        let model = module(&format!("analog I(p,n) <+ {expression};"));
        assert!(
            matches!(
                model.operating_point(&Inputs::new(&[1.0], &[], 300.0)),
                Err(EvalError::DivideByZero(_))
            ),
            "{expression}"
        );
    }

    // A procedural if still executes only its selected statement. Reading
    // a previously assigned value also introduces no operator into a guard.
    let model = module(
        "real d; analog begin
             d = ddt(V(p,n));
             if (0) I(p,n) <+ ddt(V(p,n)) + 1 / 0;
             I(p,n) <+ d && (1 / 0);
         end",
    );
    let point = model
        .operating_point(&Inputs::new(&[1.0], &[], 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(0.0))]);
}

#[test]
fn block_variables_accept_constant_initialisers_and_procedural_signal_assignments() {
    let model = module(
        "parameter real offset = 2;
         analog begin : b real offset_at_start = offset; real g; I(p,n) <+ offset_at_start; g = V(p,n); I(p,n) <+ g; end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let point = model
        .operating_point(&Inputs::new(&[3.0], &parameters, 300.0))
        .unwrap();
    assert_eq!(point.flows, [Some(Value::Real(5.0))]);
}

#[test]
fn flow_only_branches_have_no_voltage_input() {
    let model = one_model(&common::tree(&format!(
        "{ELECTRICAL}discipline signal; flow Current; enddiscipline
         module m(p,s); inout p; output s; electrical p; signal s;
         branch (s,p) b; analog begin flow(b) <+ 2.0; I(p,s) <+ 3.0; end endmodule"
    )));
    assert!(model.voltages.is_empty());
    assert_eq!(model.voltage_of(model.branch("b").unwrap()), None);
    let inputs = Inputs::new(&[], &[], 300.0);
    model.graph.evaluate(&inputs).unwrap();
    assert_eq!(
        model.operating_point(&inputs).unwrap().currents,
        [Some(Value::Real(1.0)), Some(Value::Real(-1.0))]
    );
}

#[test]
fn selected_contributions_add_to_the_incoming_flow_in_statement_order() {
    let model = module(
        "analog begin
            I(p,n) <+ 1.0e16;
            if (V(p,n) > 0) begin
                if (1) I(n,p) <+ 1.0e16;
                I(p,n) <+ 1.0;
            end else if (V(p,n) < 0) begin
                I(p,n) <+ -1.0e16;
                I(p,n) <+ 2.0;
            end
            I(p,n) <+ 3.0;
         end",
    );
    for (voltage, expected) in [(1.0, 4.0), (-1.0, 5.0), (0.0, 1.0e16 + 3.0)] {
        let point = model
            .operating_point(&Inputs::new(&[voltage], &[], 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(expected))]);
        assert_eq!(
            point.currents,
            [Some(Value::Real(expected)), Some(Value::Real(-expected))]
        );
    }
}

#[test]
fn operating_point_checks_executed_statements_even_if_their_values_are_unused() {
    for body in [
        "x = 1 % k; I(p,n) <+ 0 && x;",
        "x = 1 % k; x = 0;",
        "if (1 % k) ;",
        "if (1) begin if (0) ; else if (1 % k) ; end",
    ] {
        let model = module(&format!(
            "parameter integer k = 0; integer x; analog begin {body} end"
        ));
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        assert!(
            matches!(
                model.operating_point(&Inputs::new(&[0.0], &parameters, 300.0)),
                Err(EvalError::DivideByZero(_))
            ),
            "{body}"
        );
    }
    let model = module(
        "parameter integer k = 0; integer x;
         analog begin
             if (V(p,n) > 0) begin
                 if (1) x = 1 % k;
             end else if (1) ; else if (1 % k) ;
             I(p,n) <+ 0 && (1 % k);
         end",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    assert_eq!(
        model
            .operating_point(&Inputs::new(&[0.0], &parameters, 300.0))
            .unwrap()
            .flows,
        [Some(Value::Real(0.0))]
    );
    assert!(matches!(
        model.operating_point(&Inputs::new(&[1.0], &parameters, 300.0)),
        Err(EvalError::DivideByZero(_))
    ));
}

#[test]
fn real_modulus_uses_the_specified_quotient_rounding() {
    for (expression, expected) in [
        ("1.0 % 0.1", 0.0),
        ("-1.0 % 0.1", 0.0),
        ("1.0 % -0.1", 0.0),
        ("10 % 3.75", 2.5),
        ("-10.0 % 3", -1.0),
    ] {
        let model = module(&format!("analog I(p,n) <+ {expression};"));
        let point = model
            .operating_point(&Inputs::new(&[0.0], &[], 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(expected))], "{expression}");
    }
}

#[test]
fn a_variable_can_be_read_after_every_arm_assigns_it() {
    let model = module(
        "analog begin : sample
             real value;
             if (V(p,n)>0.0) value = 1.0;
             else if (V(p,n)<0.0) value = -1.0;
             else value = 0.0;
             begin : inner
                 real value = 2.0;
                 I(p,n) <+ value;
             end
             I(p,n) <+ value;
         end",
    );
    for (voltage, expected) in [(1.0, 3.0), (-1.0, 1.0), (0.0, 2.0)] {
        let point = model
            .operating_point(&Inputs::new(&[voltage], &[], 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(expected))]);
    }
}

fn flows(model: &Model, voltages: &[f64]) -> Result<Vec<Option<Value>>, EvalError> {
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    model
        .operating_point(&Inputs::new(voltages, &parameters, 300.0))
        .map(|point| point.flows)
}

#[test]
fn nonfinite_branch_contributions_and_sums_fail_at_the_operating_point() {
    let diode = lower_fixture("diode.va");
    let expected = 1e-14 * (0.6 / (K * 300.0 / Q)).exp_m1();
    close(
        real(flows(&diode, &[0.6]).unwrap()[0].as_ref().unwrap()),
        expected,
    );
    assert_eq!(
        flows(&diode, &[20.0]),
        Err(EvalError::NonFiniteFlow {
            node: diode.flows[0].unwrap(),
            span: diode.contributions[0].site.start,
        })
    );

    let guarded = module("analog if (V(p,n) > 0.0) I(p,n) <+ 3.0; else I(p,n) <+ V(p,n)/V(p,n);");
    assert_eq!(flows(&guarded, &[1.0]), Ok(vec![Some(Value::Real(3.0))]));
    assert!(matches!(
        flows(&guarded, &[0.0]),
        Err(EvalError::NonFiniteFlow { .. })
    ));

    let sum = module("analog begin I(p,n) <+ 1e308; if (V(p,n) > 0.0) I(p,n) <+ 1e308; end");
    assert_eq!(flows(&sum, &[0.0]), Ok(vec![Some(Value::Real(1e308))]));
    let Err(EvalError::NonFiniteFlow { node, span }) = flows(&sum, &[1.0]) else {
        panic!("finite contributions overflow the accumulated flow");
    };
    let update = sum.graph.node(node);
    assert!(matches!(
        update.kind,
        NodeKind::Binary(capsaicin_verilog_a::ast::BinaryOp::Add, ..)
    ));
    assert_eq!(span, update.site.start);

    let terminal = four_nets("analog begin I(a,p) <+ 1e308; I(a,n) <+ 1e308; end");
    assert!(matches!(
        flows(&terminal, &[]),
        Err(EvalError::NonFiniteFlow { .. })
    ));
}

#[test]
fn real_min_and_max_select_operands_like_strict_comparisons() {
    for (function, op) in [("min", "<"), ("max", ">")] {
        for (args, expected) in [(("1.0", "q"), 0.0), (("q", "1.0"), 1.0)] {
            let (x, y) = args;
            let model = module(&format!(
                "real q; analog begin
                    q = V(p,n) / V(p,n);
                    I(p,n) <+ 10 * ({function}({x},{y}) == 1.0);
                    I(p,n) <+ (({x} {op} {y} ? {x} : {y}) == 1.0);
                 end",
            ));
            assert_eq!(
                flows(&model, &[0.0]),
                Ok(vec![Some(Value::Real(11.0 * expected))])
            );
        }
        for (y, expected_negative) in [("-0.0", true), ("0.0", false)] {
            let model = module(&format!("analog I(p,n) <+ {function}(-({y}), {y});"));
            let flow = flows(&model, &[]).unwrap().pop().flatten().unwrap();
            assert_eq!(real(&flow).is_sign_negative(), expected_negative);
        }
    }
}

#[test]
fn grouped_units_and_related_natures_resolve_before_the_module() {
    let model = one_model(&common::tree(
        r#"nature Sense : signal.potential; ddt_nature = DerivedRate; endnature
           discipline signal; potential Voltage; flow Current;
               potential.ddt_nature = DerivedRate; enddiscipline
           nature Voltage; units = (("V")); access = V; abstol = 1e-6;
               ddt_nature = Rate; maxval = abs(-10.0); label = ("supply"); endnature
           nature Current; units = "A"; access = I; abstol = 1e-12; endnature
           nature DerivedRate : Rate; endnature
           nature Rate; units = "V/s"; access = dV; abstol = 1e-6; endnature
           discipline electrical; potential Sense; flow Current; enddiscipline
           module m(p,n); inout p,n; electrical p,n;
               analog I(p,n) <+ V(p,n); endmodule"#,
    ));
    assert_eq!(flows(&model, &[2.0]), Ok(vec![Some(Value::Real(2.0))]));
}

#[test]
fn a_scaled_literal_rounds_once() {
    let model = module(
        "parameter real r = 1.001k from [1001:1002], s = 1.001e3;
         analog I(p,n) <+ (r == s) ? 1.0 : 9.0;",
    );
    assert_eq!(
        model.parameter_values(300.0, &[]).unwrap(),
        [Value::Real(1001.0), Value::Real(1001.0)]
    );
    assert_eq!(flows(&model, &[0.0]), Ok(vec![Some(Value::Real(1.0))]));
}

#[test]
fn a_reached_derivative_evaluates_its_argument() {
    let parameter = "parameter integer k = 0;";
    for analog in [
        "analog I(p,n) <+ ddt(1 % k);",
        "analog if (V(p,n) == 0.0) I(p,n) <+ 0.0; else I(p,n) <+ 1.0; analog I(p,n) <+ ddt(1 % k);",
    ] {
        let model = module(&format!("{parameter} {analog}"));
        assert!(
            matches!(flows(&model, &[0.0]), Err(EvalError::DivideByZero(_))),
            "{analog}"
        );
    }
    let skipped = module(&format!("{parameter} analog if (k) I(p,n) <+ ddt(1 % k);"));
    assert_eq!(flows(&skipped, &[0.0]), Ok(vec![Some(Value::Real(0.0))]));
}

#[test]
fn a_port_branch_has_no_voltage() {
    let model = module("branch (<p>) through_port; branch (p) to_ground;");
    let port = model.branch("through_port").unwrap();
    let ground = model.branch("to_ground").unwrap();
    assert_eq!(model.voltage_of(port), None);
    assert!(model.voltage_of(ground).is_some());
    assert!(module("branch (<p>) through_port;").voltages.is_empty());
}

#[test]
fn an_overwritten_initialiser_is_still_evaluated() {
    for body in [
        "real q = 1 % k; analog begin q = 3; I(p,n) <+ q; end",
        "analog begin : b real q = 1 % k; q = 3; I(p,n) <+ q; end",
        "analog if (k) begin : b real q = 1 % k; q = 3; I(p,n) <+ q; end",
    ] {
        let model = module(&format!("parameter integer k = 0; {body}"));
        assert!(
            matches!(flows(&model, &[0.0]), Err(EvalError::DivideByZero(_))),
            "{body}"
        );
    }
}

#[test]
fn atan2_is_zero_at_the_origin() {
    for arguments in ["0.0, 0.0", "0.0, -0.0", "-0.0, 0.0", "-0.0, -0.0"] {
        let model = module(&format!("analog I(p,n) <+ atan2({arguments});"));
        assert_eq!(
            flows(&model, &[0.0]),
            Ok(vec![Some(Value::Real(0.0))]),
            "{arguments}"
        );
    }
}

#[test]
fn block_names_may_repeat_at_different_levels() {
    let model = module(
        "analog begin : a
             begin : a real q = 1.0; I(p,n) <+ q; end
             begin : b begin : a real q = 2.0; I(p,n) <+ q; end end
         end",
    );
    assert_eq!(flows(&model, &[0.0]), Ok(vec![Some(Value::Real(3.0))]));
}

#[test]
fn a_conditional_chooses_between_truth_values_and_converted_ones() {
    for (expression, expected) in [
        ("b ? (b < c) : 0", 1.0),
        ("b ? 1 : (b > c)", 1.0),
        ("flag ? -1 : flag", -1.0),
        ("b ? -1 : (b < c) + 0", -1.0),
        ("b ? -1.5 : (b < c)", -1.5),
    ] {
        let model = module(&format!(
            "parameter integer b=1, c=2; parameter integer flag=b<c;
             analog I(p,n) <+ {expression};"
        ));
        let values = model.parameter_values(300.0, &[]).unwrap();
        let point = model
            .operating_point(&Inputs::new(&[1.0], &values, 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(expected))], "{expression}");
    }
}

#[test]
fn an_alias_resolves_to_its_parameter_whichever_is_declared_first() {
    let model = module(concat!(
        "  aliasparam early = late;\n",
        "  parameter real dtemp = 0.0;\n",
        "  aliasparam trise = dtemp;\n",
        "  localparam integer k = 3;\n",
        "  aliasparam kk = k;\n",
        "  aliasparam rise = dtemp;\n",
        "  parameter string name = \"a\";\n",
        "  aliasparam title = name;\n",
        "  parameter real late = 1.0;\n",
        "  analog I(p, n) <+ dtemp + late;\n",
    ));
    let index = |name: &str| model.parameter(name).unwrap_or_else(|| panic!("{name}"));
    let local = model
        .parameters
        .iter()
        .position(|parameter| parameter.name == "k")
        .unwrap();
    let text = model
        .parameters
        .iter()
        .position(|parameter| parameter.name == "name")
        .unwrap();
    let aliases: Vec<(&str, usize, &str)> = model
        .aliases
        .iter()
        .map(|alias| {
            (
                alias.name.as_str(),
                alias.parameter,
                model.parameters[alias.parameter].name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        aliases,
        [
            ("early", index("late"), "late"),
            ("trise", index("dtemp"), "dtemp"),
            ("kk", local, "k"),
            ("rise", index("dtemp"), "dtemp"),
            ("title", text, "name"),
        ],
        "in declaration order; several may name one parameter; either order of declaration resolves"
    );
    for (alias, parameter, _) in aliases {
        assert_eq!(model.alias(alias), Some(parameter));
    }
    assert_eq!(model.alias("dtemp"), None, "a parameter is not an alias");
    assert_eq!(model.alias("nope"), None);
    // The equations read the parameter by its original name, as before.
    let flow = model.flows[model.branches.len() - 1].unwrap();
    assert_eq!(real(&values(&model, &[1.0], 300.0)[flow.index()]), 1.0);
}

/// A flow read sees the branch's complete equation for the evaluation,
/// signed as the branch is directed and independent of parallel branches.
/// Tolerance: 1e-12 relative.
#[test]
fn a_flow_read_finds_its_branchs_retained_flow_alone() {
    let model = module(
        "branch (p, n) sense; branch (p, n) other;\nanalog begin\n  I(p, n) <+ V(p, n);\n  I(sense) <+ -2.0 * V(sense);\n  I(other) <+ 3.0;\n  I(n, p) <+ 5.0 * I(sense);\nend\n",
    );
    // The named branches come in the order of their declarations, then
    // the unnamed one at its first reference.
    let (sense, other, unnamed) = (
        model.branch("sense").unwrap(),
        model.branch("other").unwrap(),
        2,
    );
    assert_eq!(model.branches[unnamed].name, None);
    assert_eq!(
        [sense, other, unnamed].map(|k| model.branches[k].plus),
        [0, 0, 0],
        "all three run from p"
    );
    let point = model
        .operating_point(&Inputs::new(&[0.5], &[], 300.0))
        .unwrap();
    let flow = |branch: usize| point.flows[branch].as_ref().map(real);
    assert_eq!(flow(sense), Some(-1.0), "the read sees -2.0 V");
    assert_eq!(flow(other), Some(3.0));
    // The unnamed branch takes V(p, n) and the read, against its direction:
    // 5 * (-2.0 * 0.5) leaves it, so 5.0 enters.
    close(flow(unnamed).unwrap(), 0.5 + 5.0);
    close(real(point.currents[0].as_ref().unwrap()), 5.5 - 1.0 + 3.0);
    close(real(point.currents[1].as_ref().unwrap()), -7.5);

    // A forward read takes the same value as the later read.
    let model =
        module("branch (p, n) b;\nanalog begin\n  I(p, n) <+ 5.0 * I(b);\n  I(b) <+ 2.0;\nend\n");
    let point = model
        .operating_point(&Inputs::new(&[0.5], &[], 300.0))
        .unwrap();
    // The named branch b is the first, the unnamed one between p and n
    // the second.
    assert_eq!(point.flows[1].as_ref().map(real), Some(10.0));
    assert_eq!(point.flows[0].as_ref().map(real), Some(2.0));
    let model =
        module("branch (p, n) b;\nanalog begin\n  I(b) <+ 2.0;\n  I(p, n) <+ 5.0 * I(b);\nend\n");
    let point = model
        .operating_point(&Inputs::new(&[0.5], &[], 300.0))
        .unwrap();
    assert_eq!(point.flows[1].as_ref().map(real), Some(10.0));

    // A read of a branch with a charge carries the charge into the reading
    // flow, which the split separates as it does the branch's own.
    let model = module(
        "branch (p, n) b; parameter real c = 1.0p;\nanalog begin\n  I(b) <+ ddt(c * V(b)) + V(b);\n  I(p, n) <+ 2.0 * I(b);\nend\n",
    );
    let mut model = model;
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let inputs = Inputs::new(&[0.25], &parameters, 300.0);
    let jacobian = model.jacobian(&inputs).unwrap();
    let out_of_p = jacobian.currents[0].as_ref().unwrap();
    // Out of p: the unnamed branch carries 2 (c V + V), against its own
    // direction the branch b carries c V + V; both read V(p, n).
    close(out_of_p.charge_value, 3.0 * 1.0e-12 * 0.25);
    close(out_of_p.resistive[0], 3.0);
    close(out_of_p.charge[0], 3.0 * 1.0e-12);
}

#[test]
fn an_unnamed_flow_source_can_be_read_before_its_contribution() {
    let model = module(
        "electrical a, b;
         analog begin
           I(p, n) <+ I(a, b);
           I(b, a) <+ 1.0;
           I(p) <+ I(a, b);
         end",
    );
    let point = model
        .operating_point(&Inputs::new(&[0.0; 3], &[], 300.0))
        .unwrap();
    // The first reference directs each unnamed branch. Both reads from
    // a to b see the reversed contribution from b to a.
    let flows: Vec<_> = point
        .flows
        .iter()
        .map(|f| real(f.as_ref().unwrap()))
        .collect();
    assert_eq!(flows, [-1.0, -1.0, -1.0]);
}

#[test]
fn a_forward_flow_read_resolves_through_a_condition() {
    let model = module(
        "branch (p, n) control;
         branch (p, n) source;
         analog begin
           I(p, n) <+ I(source);
           if (I(control) > 0.0)
             I(source) <+ 2.0 * V(p, n);
           else
             I(source) <+ 3.0 * V(p, n);
           I(control) <+ V(p, n);
         end",
    );
    for (voltage, expected) in [(0.5, 1.0), (-0.5, -1.5)] {
        let mut inputs = Inputs::new(std::slice::from_ref(&voltage), &[], 300.0);
        inputs.mfactor = 3.0;
        let point = model.operating_point(&inputs).unwrap();
        assert_eq!(point.flows[2], Some(Value::Real(3.0 * expected)));
    }
}

/// A loop body reads a contribution written before it, and a read ahead of
/// a loop pulls the contribution that the loop computes forward, with the
/// whole loop.
#[test]
fn flow_reads_resolve_in_a_loop_and_ahead_of_one() {
    let model = module(
        "branch (p, n) seed; branch (p, n) late; branch (p, n) out; real x, i;
         analog begin
           I(seed) <+ 2.0 * V(p, n);
           I(out) <+ I(late);
           x = 0.0; i = 0.0;
           while (i < 3.0) begin x = x + I(seed); i = i + 1.0; end
           I(late) <+ x;
         end",
    );
    for voltage in [0.5, -0.25] {
        let flows = flows(&model, &[voltage]).unwrap();
        let flows: Vec<_> = flows.iter().flatten().map(real).collect();
        assert_eq!(flows, [2.0 * voltage, 6.0 * voltage, 6.0 * voltage]);
    }
}

#[test]
fn switching_source_type_discards_the_earlier_value() {
    let model = module(
        "analog begin
           I(p, n) <+ 2.0;
           V(p, n) <+ 0.0;
           I(n, p) <+ 3.0;
         end",
    );
    assert!(model.collapses.is_empty());
    assert_eq!(flows(&model, &[0.0]).unwrap(), [Some(Value::Real(-3.0))]);
    let model = module("analog begin I(p, n) <+ 2.0; V(p, n) <+ 0.0; end");
    assert_eq!(model.collapses.len(), 1);
    assert_eq!(flows(&model, &[0.0]).unwrap(), [None]);
}

#[test]
fn a_read_of_a_noise_sources_flow_is_zero_at_an_operating_point() {
    let model = module(
        "branch (p, n) noise;
         analog begin
           I(noise) <+ white_noise(V(p, n));
           I(p, n) <+ 1.0 + I(noise);
         end",
    );
    let point = model
        .operating_point(&Inputs::new(&[2.0], &[], 300.0))
        .unwrap();
    assert_eq!(
        point.flows[model.branch("noise").unwrap()],
        Some(Value::Real(0.0))
    );
    assert_eq!(point.currents[0], Some(Value::Real(1.0)));
}

/// `$param_given` is an input of the graph (LRM 9.19): 0 when the instance
/// keeps the parameter's default, 1 when it overrides it, even with a value
/// equal to the default; and a `localparam` is never overridden.
#[test]
fn param_given_reads_whether_the_instance_overrides_a_parameter() {
    let model = module(
        "  parameter real r = 1.0e3; localparam real l = 2.0; parameter string s = \"a\"; \
         analog I(p, n) <+ ($param_given(r) + $param_given(l) + $param_given(s)) * V(p, n);\n",
    );
    // A module that contributes a flow reads $mfactor: the scaling of 6.3.6.
    assert!(model.mfactor.is_some());
    let contribution = unscaled(&model, model.contributions[0].value);
    assert_eq!(
        shape(&model, contribution),
        "(* (to_real (+ (+ (given r) 0) (given s))) V0)"
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let flow = model.flows[0].unwrap();
    let at = |given: &[bool]| {
        real(
            &model
                .graph
                .evaluate(&Inputs {
                    given,
                    ..Inputs::new(&[0.5], &parameters, 300.0)
                })
                .unwrap()[flow.index()],
        )
    };
    assert_eq!(
        at(&[]),
        0.0,
        "nothing overridden: $param_given is 0 for each"
    );
    // The override equals the default: still given.
    assert_eq!(at(&[true, false, false]), 0.5);
    assert_eq!(
        at(&[true, true, true]),
        1.0,
        "a localparam is never overridden"
    );
    // An override equal to the default reaches the parameter's value and
    // the flag alike.
    let overrides = vec![
        Some(Value::Real(1.0e3)),
        None,
        Some(Value::String("a".to_owned())),
    ];
    let values = model.parameter_values(300.0, &overrides).unwrap();
    assert_eq!(values[0], Value::Real(1.0e3));
    let given: Vec<bool> = overrides.iter().map(Option::is_some).collect();
    let inputs = Inputs {
        given: &given,
        ..Inputs::new(&[0.25], &values, 300.0)
    };
    assert_eq!(
        model.operating_point(&inputs).unwrap().currents[model.net("p").unwrap()],
        Some(Value::Real(0.5))
    );
}

/// A noise source returns zero at an operating point (LRM 4.6.4), whatever
/// its power and exponent read, and its arguments leave no node.
#[test]
fn a_noise_source_is_zero_and_leaves_no_node() {
    let model = module(
        "  parameter real k = 1.0; \
         analog I(p, n) <+ V(p, n) / 1.0e3 + white_noise(4.0 * k * $temperature * V(p, n), \"thermal\") \
           + flicker_noise(k * V(p, n) * V(p, n), 1.0, \"flicker\");\n",
    );
    assert_eq!(
        shape(&model, model.flows[0].unwrap()),
        "(* $mfactor (+ (+ (/ V0 1000.0) 0.0) 0.0))"
    );
    assert!(
        !model
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Input(Input::Temperature))),
        "the power's $temperature was resolved and dropped"
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let inputs = Inputs::new(&[0.7], &parameters, 300.0);
    let values = model.graph.evaluate(&inputs).unwrap();
    let flow = model.flows[0].unwrap();
    assert_eq!(real(&values[flow.index()]), 0.7e-3);
    assert_eq!(
        model.mfactor,
        Some(
            model
                .graph
                .nodes()
                .iter()
                .position(|node| matches!(node.kind, NodeKind::Input(Input::Mfactor)))
                .map(NodeId::from_index)
                .unwrap()
        )
    );
}

/// The voltage inputs of `model` in their order, from the potentials of
/// its four nets `a, c, p, n`.
fn probes(model: &Model, potentials: [f64; 4]) -> Vec<f64> {
    model
        .voltages
        .iter()
        .map(|v| potentials[v.plus] - v.minus.map_or(0.0, |minus| potentials[minus]))
        .collect()
}

/// The flow of `I(p, n) <+ ddx(expression, probe)` at the potentials of
/// `a, c, p, n`, through `Model::operating_point`.
fn ddx_flow(expression: &str, probe: &str, potentials: [f64; 4]) -> f64 {
    let model = four_nets(&format!("analog I(p, n) <+ ddx({expression}, {probe});"));
    let voltages = probes(&model, potentials);
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let point = model
        .operating_point(&Inputs::new(&voltages, &parameters, 300.0))
        .unwrap();
    real(point.flows[0].as_ref().unwrap())
}

/// `ddx(expr, V(a))` is the partial derivative of `expr` with respect to
/// the potential of `a`, every other net held fixed (LRM 4.5.6), as
/// ordinary nodes of the graph. Tolerance: exact for the linear cases,
/// one part in a million for the functions.
#[test]
fn ddx_lowers_to_the_symbolic_derivative_of_its_expression() {
    // A branch voltage rises with its first terminal and falls with its
    // second; a net it does not read leaves it alone.
    for potentials in [
        [1.0, -2.0, 0.5, -0.75],
        [0.25, -3.0, 1.5, 0.5],
        [2.0, 1.0, 7.0, -2.0],
    ] {
        let (a, c, p, n) = (potentials[0], potentials[1], potentials[2], potentials[3]);
        assert_eq!(ddx_flow("V(p, n)", "V(p)", potentials), 1.0);
        assert_eq!(ddx_flow("V(p, n)", "V(n)", potentials), -1.0);
        assert_eq!(ddx_flow("V(p, n)", "V(a)", potentials), 0.0);
        assert_eq!(ddx_flow("V(a, c) + 7.0", "V(p)", potentials), 0.0);
        assert_eq!(ddx_flow("2.0 * 3.0", "V(p)", potentials), 0.0);
        // A scale, a sum and a product of the branches the probe touches.
        assert_eq!(ddx_flow("3.0 * V(p, n)", "V(p)", potentials), 3.0);
        assert_eq!(ddx_flow("V(p, n) - V(n, p)", "V(p)", potentials), 2.0);
        // d/dVp [V(a, p) V(p, c) + V(p, n)] is -V(p, c) + V(a, p) + 1.
        let expected = -(p - c) + (a - p) + 1.0;
        assert_eq!(
            ddx_flow("V(a, p) * V(p, c) + V(p, n)", "V(p)", potentials),
            expected
        );
        // The nonlinear functions, by their hand-derived derivatives, to
        // rounding.
        let v = p - n;
        close(
            ddx_flow("sqrt(V(p, n))", "V(p)", potentials),
            1.0 / (2.0 * v.sqrt()),
        );
        close(
            ddx_flow("exp(2.0 * V(p, n))", "V(n)", potentials),
            -2.0 * (2.0 * v).exp(),
        );
        close(
            ddx_flow("ln(V(p, n) * V(p, n) + 1.0)", "V(p)", potentials),
            2.0 * v / (v * v + 1.0),
        );
        close(ddx_flow("sin(V(p, n))", "V(p)", potentials), v.cos());
        close(
            ddx_flow("pow(V(p, n), 3.0)", "V(n)", potentials),
            -3.0 * v * v,
        );
        close(ddx_flow("V(p, n) ** 2", "V(p)", potentials), 2.0 * v);
        close(ddx_flow("abs(V(p, n))", "V(p)", potentials), v.signum());
        close(ddx_flow("min(V(p, n), V(n, p))", "V(p)", potentials), -1.0);
        close(ddx_flow("max(V(p, n), V(n, p))", "V(p)", potentials), 1.0);
        close(
            ddx_flow("hypot(V(p, n), 3.0)", "V(p)", potentials),
            v / v.hypot(3.0),
        );
        close(
            ddx_flow("atan2(V(p, n), 2.0)", "V(n)", potentials),
            -2.0 / (v * v + 4.0),
        );
        close(
            ddx_flow("tanh(V(p, n))", "V(p)", potentials),
            1.0 - v.tanh() * v.tanh(),
        );
    }
    // The graph holds ordinary nodes: a literal, folded, where the
    // derivative is a constant, and the product rule where it is not.
    let model = four_nets("analog I(p, n) <+ ddx(V(a, c) * 2.0, V(a));");
    let node = contributed(&model);
    assert_eq!(shape(&model, node), "2.0");
    assert!(model.graph.node(node).constant);
    // The contribution's branch is the first voltage, V0 = V(p, n).
    let model = four_nets("analog I(p, n) <+ ddx(V(a, c) * V(a, p), V(a));");
    assert_eq!(
        shape(&model, contributed(&model)),
        "(+ (* 1.0 V2) (* 1.0 V1))"
    );
    let model = four_nets("analog I(p, n) <+ ddx(abs(V(a, c)), V(a));");
    assert_eq!(
        shape(&model, contributed(&model)),
        "(?: (> V1 0.0) 1.0 -1.0)"
    );
    let model = four_nets("analog I(p, n) <+ ddx(sqrt(V(a, c)), V(c));");
    assert_eq!(
        shape(&model, contributed(&model)),
        "(/ -1.0 (* 2.0 (sqrt V1)))"
    );
    // A derivative that is identically zero keeps it under a square root,
    // as the forward mode does: 1.0 - 1.0 is folded to no node.
    let model = four_nets("analog I(p, n) <+ ddx(sqrt(V(a, c) - V(a, c)), V(a));");
    assert_eq!(shape(&model, contributed(&model)), "0.0");
    let point = model
        .operating_point(&Inputs::new(&[0.0, 0.0], &[], 300.0))
        .unwrap();
    assert_eq!(point.flows[0], Some(Value::Real(0.0)));
    // The probe names a net to ground without giving it a voltage input.
    // The graph still reads just the two branch voltages.
    let to_ground = |model: &Model| {
        model
            .branches
            .iter()
            .position(|b| {
                b.name.is_none() && b.plus == model.net("a").unwrap() && b.minus.is_none()
            })
            .unwrap()
    };
    let model = four_nets("analog I(p, n) <+ ddx(V(a, c), V(a));");
    assert_eq!(
        model.voltages.len(),
        2,
        "V(p, n) of the contribution and V(a, c) alone"
    );
    assert!(model.voltages.iter().all(|v| v.minus.is_some()));
    assert_eq!(model.branches[to_ground(&model)].voltage, None);
    // The first read of that branch's potential gives it one, after the
    // voltages that came before.
    let model = four_nets(
        "analog begin : evaluate real g; g = ddx(V(a, c), V(a)); I(p, n) <+ g + V(a); end",
    );
    assert_eq!(model.voltages.len(), 3);
    assert_eq!(
        (model.voltages[2].plus, model.voltages[2].minus),
        (model.net("a").unwrap(), None)
    );
    assert_eq!(model.branches[to_ground(&model)].voltage, Some(2));
    let point = model
        .operating_point(&Inputs::new(&[0.0, 0.5, 1.25], &[], 300.0))
        .unwrap();
    // The current out of p is the flow of its only branch: 1 + 1.25.
    let p = model.net("p").unwrap();
    assert_eq!(point.currents[p], Some(Value::Real(2.25)));
    // A named branch to ground is a probe too. Its declaration, not the
    // ddx, gives it a voltage input, which the derivative does not read:
    // d/dVa [V(p, n) V(a, c)] is V(p, n).
    let model =
        four_nets("branch (a) source; analog I(p, n) <+ ddx(V(p, n) * V(a, c), V(source));");
    assert_eq!(model.voltages.len(), 3);
    assert_eq!(
        (model.voltages[0].plus, model.voltages[0].minus),
        (model.net("a").unwrap(), None)
    );
    let point = model
        .operating_point(&Inputs::new(&[2.0, 0.75, 2.0], &[], 300.0))
        .unwrap();
    let p = model.net("p").unwrap();
    assert_eq!(point.currents[p], Some(Value::Real(0.75)));
    // A ddx is an analog operator for the evaluation of a conditional
    // expression around it: both arms are evaluated (LRM 4.2.3), so the
    // error a short-circuit would skip is reported; without it, the
    // selected arm alone is read.
    let skipped = "ln(-abs(V(p, n)))";
    let model = module(&format!(
        "analog I(p, n) <+ V(p, n) > 0.5 ? 1.0 : {skipped} + ddx(V(p, n), V(p));"
    ));
    let inputs = Inputs::new(&[1.0], &[], 300.0);
    assert!(model.operating_point(&inputs).is_err());
    let model = module(&format!(
        "analog I(p, n) <+ V(p, n) > 0.5 ? 1.0 : {skipped} + V(p, n);"
    ));
    assert_eq!(
        model.operating_point(&inputs).unwrap().flows,
        [Some(Value::Real(1.0))]
    );
}

/// The module `r(p, n, dt)` with an optional third port, as R3_CMC declares
/// its thermal node: `body` stands in its analog block.
fn optional_port(body: &str) -> Model {
    one_model(&common::tree(&format!(
        "{ELECTRICAL}module r(p, n, dt);\n  inout p, n, dt;\n  electrical p, n, dt;\n  parameter real c = 1.0e-12;\n  analog begin\n{body}\n  end\nendmodule\n"
    )))
}

/// `$port_connected(dt)` is an instance input, fixed at elaboration (LRM
/// 9.19): 1 when the instance connects the port and 0 when it does not,
/// the same for a lane that connects it to a net nothing else touches.
#[test]
fn port_connected_reads_whether_the_instance_connects_the_port() {
    let model = optional_port(
        "    if ($port_connected(dt)) I(p, n) <+ 2.0 * V(p, n); else I(p, n) <+ V(p, n);",
    );
    let dt = model
        .ports
        .iter()
        .position(|&net| net == model.net("dt").unwrap());
    assert_eq!(dt, Some(2), "the third port");
    let inputs = model
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match node.kind {
            NodeKind::Input(input @ Input::Connected(_)) => Some(input),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        inputs,
        [Input::Connected(2)],
        "one node, for the port's place"
    );
    assert!(model.graph.to_string().contains("($port_connected 2)"));
    // The current out of p at V(p, n) = 1 V, for each way the instance
    // binds dt: the branch flow runs from p to n.
    let at = |connected: &[bool]| {
        let point = model
            .operating_point(&Inputs {
                connected,
                ..Inputs::new(&[1.0, 0.0, 0.0], &[], 300.0)
            })
            .unwrap();
        point.currents[model.net("p").unwrap()].clone()
    };
    assert_eq!(
        at(&[]),
        Some(Value::Real(2.0)),
        "a port the inputs do not name counts as connected"
    );
    assert_eq!(at(&[true, true, true]), Some(Value::Real(2.0)));
    assert_eq!(at(&[true, true, false]), Some(Value::Real(1.0)));
    // The input cannot change during a simulation, so the derivative is
    // the selected branch's, and it may guard an analog operator (4.5.15).
    let model = optional_port(
        "    if ($port_connected(dt)) I(p, n) <+ ddt(c * V(p, n)); else I(p, n) <+ V(p, n) / 1.0e3;",
    );
    let parameters = model.parameter_values(300.0, &[]).unwrap();
    let conductance = |connected: &[bool]| {
        let jacobian = model
            .clone()
            .jacobian(&Inputs {
                connected,
                ..Inputs::new(&[0.5, 0.0, 0.0], &parameters, 300.0)
            })
            .unwrap();
        jacobian.currents[model.net("p").unwrap()]
            .as_ref()
            .unwrap()
            .charge[model.net("p").unwrap()]
    };
    close(conductance(&[]), 1.0e-12);
    close(conductance(&[true, true, false]), 0.0);
    // The form R3_CMC writes: the condition of an `if` over an empty
    // statement, which keeps the input and changes nothing.
    let model = optional_port("    if ($port_connected(dt));\n    I(p, n) <+ V(p, n);");
    assert!(model.graph.to_string().contains("($port_connected 2)"));
    assert_eq!(model.contributions.len(), 1);
    assert_eq!(
        model
            .operating_point(&Inputs::new(&[1.0, 0.0, 0.0], &[], 300.0))
            .unwrap()
            .currents[model.net("p").unwrap()],
        Some(Value::Real(1.0))
    );
}

/// The simulation control tasks (LRM 9.7). `$warning` and `$error` are
/// non-fatal: reached or not, they change no value or derivative.
/// `$finish`, `$fatal` and `$stop` end or suspend the simulation: a
/// reached one ends the evaluation with the task named, and one under a
/// false condition does not.
#[test]
fn the_simulation_control_tasks_change_nothing_and_a_reached_one_ends_the_evaluation() {
    let model = module(
        "  parameter real r = 0.5;\n\
         \x20   analog begin\n\
         \x20     if (r > 0.0) begin $warning(\"w\"); $error(\"e\"); end\n\
         \x20     if (r > 1.0 && r < 2.0) $finish;\n\
         \x20     if (r > 2.0 && r < 3.0) $fatal(1, \"f\");\n\
         \x20     if (r > 3.0 && r < 4.0) $stop(0);\n\
         \x20     I(p, n) <+ V(p, n) / r;\n\
         \x20   end",
    );
    assert_eq!(model.contributions.len(), 1);
    // The severity tasks leave no check; each control task is one, with
    // the task and the node of its argument.
    let controls: Vec<_> = model.controls().collect();
    assert_eq!(controls.len(), 3, "one check per control task");
    assert_eq!(
        controls
            .iter()
            .map(|(control, _)| control.task)
            .collect::<Vec<_>>(),
        [ControlTask::Finish, ControlTask::Fatal, ControlTask::Stop]
    );
    // The plain model the tasks stand in, and the inputs at each value of
    // r the conditions select on.
    let plain = module("  parameter real r = 0.5; analog I(p, n) <+ V(p, n) / r;");
    let values = |r: f64| {
        model
            .parameter_values(300.0, &[Some(Value::Real(r))])
            .unwrap()
    };
    // The severity tasks change nothing whether their condition is false
    // (r < 0) or true (0 < r < 1): the point equals the plain model's, and
    // so does the derivative. The control tasks are false at both.
    for r in [-0.5, 0.5] {
        let values = values(r);
        let inputs = Inputs::new(&[0.25], &values, 300.0);
        assert_eq!(
            model.operating_point(&inputs).unwrap(),
            plain.operating_point(&inputs).unwrap()
        );
        let jacobian = model.clone().jacobian(&inputs).unwrap();
        let p = model.net("p").unwrap();
        close(jacobian.currents[p].as_ref().unwrap().resistive[p], 1.0 / r);
    }
    // A control task under a true condition ends the evaluation, naming
    // the task and its argument; under a false one it does not.
    for (r, task) in [
        (1.5, ControlTask::Finish),
        (2.5, ControlTask::Fatal),
        (3.5, ControlTask::Stop),
    ] {
        let (control, value) = controls
            .iter()
            .copied()
            .find(|(control, _)| control.task == task)
            .unwrap();
        let values = values(r);
        let inputs = Inputs::new(&[0.25], &values, 300.0);
        assert_eq!(
            model.operating_point(&inputs),
            Err(EvalError::Control {
                task,
                node: value,
                span: control.span,
            }),
            "{task} at r = {r}"
        );
        assert!(plain.operating_point(&inputs).is_ok());
    }
    // The argument is read for its errors, under the task's condition.
    let model = module(
        "  integer z = 0;\n\
         \x20   analog begin\n\
         \x20     if (V(p, n) > 0.5) $finish(1 / z);\n\
         \x20     I(p, n) <+ V(p, n);\n\
         \x20   end",
    );
    let (_, argument) = model.controls().next().unwrap();
    assert!(
        argument.index() < model.graph.len(),
        "the argument is a node of the graph"
    );
    assert_eq!(
        model
            .operating_point(&Inputs::new(&[0.25, 0.0], &[], 300.0))
            .unwrap()
            .flows,
        [Some(Value::Real(0.25))],
        "a false condition does not read the argument"
    );
    assert!(matches!(
        model.operating_point(&Inputs::new(&[0.75, 0.0], &[], 300.0)),
        Err(EvalError::DivideByZero(_))
    ));
    // A task in a loop body ends the evaluation where the loop reaches it.
    let model = module(
        "  analog begin : evaluate \
           real i; \
           i = 0.0; \
           while (i < 3.0) begin i = i + 1.0; if (i == 2.0) $finish; end \
           I(p, n) <+ i * V(p, n); \
         end",
    );
    assert_eq!(model.controls().count(), 0, "the check belongs to the loop");
    assert!(matches!(
        model.operating_point(&Inputs::new(&[1.0, 0.0], &[], 300.0)),
        Err(EvalError::Control {
            task: ControlTask::Finish,
            ..
        })
    ));
}
