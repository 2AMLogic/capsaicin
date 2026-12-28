//! A construct the emitter does not support is an error that names the
//! module, the construct and where it stands, never a silent omission. The
//! capacitor fixture, whose flow has a charge, is emitted with its charge
//! beside its resistive part; the refusals are modules written here.

use std::io::Write;

mod common;

use capsaicin_verilog_a::graph::{NodeId, NodeKind, MAX_LOOP_ITERATIONS};
use capsaicin_verilog_a::{Config, EmitError, Lowerer, MemProvider, Model, Parser, Preprocessor};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

/// The module `m(p, n)` of `electrical` nets with `items` and the analog
/// block `analog`, lowered.
fn lowered(items: &str, analog: &str) -> Model {
    let mut files = MemProvider::new();
    files.add("disciplines.va", ELECTRICAL);
    let stream = Preprocessor::new(Config::default(), Box::new(files))
        .preprocess_str(
            "m.va",
            &format!(
                "`include \"disciplines.va\"\nmodule m(p, n);\n  inout p, n;\n  electrical p, n;\n{items}\n  analog begin\n{analog}\n  end\nendmodule\n"
            ),
        )
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    let tree = Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    let mut models = Lowerer::new()
        .lower(&tree)
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
    assert_eq!(models.len(), 1);
    models.pop().unwrap()
}

/// The emitter's error for the module, as it prints.
fn refusal(items: &str, analog: &str) -> EmitError {
    let mut model = lowered(items, analog);
    match capsaicin_verilog_a::emit(&mut model, "m.va") {
        Ok(text) => panic!("emitted, refused nothing:\n{text}"),
        Err(error) => error,
    }
}

/// The loop node of a lowered module.
fn loop_node(model: &Model) -> NodeId {
    model
        .graph
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(index, node)| match &node.kind {
            NodeKind::Loop(_) => Some(NodeId::from_index(index)),
            _ => None,
        })
        .expect("a loop")
}

/// A `while` loop is a Rust `loop` over the carried locals: the test of
/// the condition and the iteration bound are `if`s that break out of it,
/// the body's statements are checked inside it, and the locals take their
/// updated values before the next iteration.
#[test]
fn a_while_loop_is_emitted_as_a_rust_loop() {
    let mut model = lowered(
        "parameter real count = 3.0; ",
        "begin : evaluate real acc, i; acc = 0.0; i = 0.0; \
         while (i < count) begin acc = acc + V(p, n); i = i + 1.0; end \
         I(p, n) <+ acc; end",
    );
    let text = rustfmt(&capsaicin_verilog_a::emit(&mut model, "m.va").unwrap());
    let id = loop_node(&model);
    let at = |what: &str| {
        text.find(what)
            .unwrap_or_else(|| panic!("{what:?} in\n{text}"))
    };
    let locals = at("let mut c");
    let opened = at("loop {");
    let bound = at(&format!("if count_{id} >= {MAX_LOOP_ITERATIONS} {{"));
    let carried = at(&format!("count_{id} += 1;"));
    let count = at(&format!("let {id}: i32 = count_{id};"));
    assert!(locals < opened && opened < bound && bound < carried && carried < count);
    // A lane that runs past the bound is marked invalid, as the block's
    // other errors do, through the flag of the loop's node: declared
    // before the loop, set at the bound, and read by the lane's check.
    assert!(text.contains(&format!("bad_{id} = true;")), "{text}");
    assert!(
        text.matches(&format!("bad_{id}")).count() >= 3,
        "declared, set and read: {text}"
    );
    assert!(
        text.contains("support::invalidate_lane(out, lane);"),
        "{text}"
    );
}

#[test]
fn a_resistive_module_named_charges_keeps_its_exported_names() {
    let mut model = lowered("", "I(p,n) <+ V(p,n);");
    model.name = "charges".into();
    let text = capsaicin_verilog_a::emit(&mut model, "charges.va").unwrap();
    for name in ["Charges", "ChargesInstance", "ChargesColumns"] {
        assert!(text.contains(&format!("pub struct {name} {{")), "{text}");
    }
}

#[test]
fn the_capacitor_is_emitted_with_its_charge_beside_its_resistive_part() {
    let mut models = common::lower(common::CAPACITOR).unwrap();
    assert_eq!(models.len(), 1);
    let text = capsaicin_verilog_a::emit(&mut models[0], common::CAPACITOR).unwrap();
    assert!(text.contains("impl Block for SmokeCapacitor {"), "{text}");
    assert!(text.contains("fn has_charge(&self) -> bool {"), "{text}");
    assert!(
        text.contains(
            "fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {"
        ),
        "{text}"
    );
    // The charge out of p is c * (v_p - v_n) and out of n its negation,
    // each with its derivative and each under the multiplier of the
    // instance; the leak stays in `evaluate`.
    assert!(text.contains("out.set_charge(0, lane, n15);"), "{text}");
    assert!(text.contains("out.set_charge(1, lane, n17);"), "{text}");
    assert!(text.contains("let n7: f64 = n1 * n6;"), "{text}");
    assert!(
        text.contains("out.set_current(0, lane, n12 + gmin * n9 * n6);"),
        "{text}"
    );
    assert!(rustfmt(&text).contains("impl Block for SmokeCapacitor {"));
    // The resistor and the diode carry no charge and have no charge evaluation.
    for (fixture, name) in [
        (common::DIODE, "SmokeDiode"),
        (common::RESISTOR, "SmokeResistor"),
    ] {
        let mut models = common::lower(fixture).unwrap();
        let text = capsaicin_verilog_a::emit(&mut models[0], fixture).unwrap();
        assert!(
            text.contains(&format!("impl Block for {name} {{")),
            "{text}"
        );
        assert!(!text.contains("evaluate_charge"), "{text}");
        assert!(!text.contains("Charges"), "{text}");
    }
}

#[test]
fn a_voltage_only_internal_endpoint_is_diagnosed_at_the_probe() {
    for probe in ["V(x, n)", "V(p, x)"] {
        let mut model = lowered("electrical x;", &format!("I(p, n) <+ {probe};"));
        let internal = model.net("x").unwrap();
        let site_of_probe = model
            .voltages
            .iter()
            .find(|v| v.plus == internal || v.minus == Some(internal))
            .unwrap()
            .site
            .clone();
        let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
        let EmitError::Unsupported { module, what, site } = error else {
            panic!("{error}");
        };
        assert_eq!(module, "m");
        assert!(what.contains("voltage endpoint 'x'"), "{what}");
        assert_eq!(site, site_of_probe);
    }
}

#[test]
fn an_internal_net_that_carries_a_current_is_refused() {
    let error = refusal(
        "electrical internal;",
        "I(p, internal) <+ V(p, internal) / 1.0k;",
    );
    let EmitError::Unsupported { module, what, .. } = &error else {
        panic!("{error}")
    };
    assert_eq!(module, "m");
    assert!(
        what.contains("'internal'") && what.contains("not a port"),
        "{what}"
    );
    assert!(error.site().is_some());
}

#[test]
fn integer_division_remainder_and_power_are_refused() {
    for (expression, operator) in [
        ("V(p, n) * (1 / 2)", "division"),
        ("V(p, n) * (1 % 2)", "remainder"),
        ("V(p, n) * (1 ** (-1))", "'**'"),
    ] {
        let error = refusal("", &format!("I(p, n) <+ {expression};"));
        let EmitError::Unsupported { what, site, .. } = &error else {
            panic!("{expression}: {error}")
        };
        assert!(what.contains(operator), "{expression}: {what}");
        let graph = lowered("", &format!("I(p, n) <+ {expression};")).graph;
        let operators = graph
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Binary(_, _, _)))
            .map(|node| node.site.clone())
            .collect::<Vec<_>>();
        assert!(
            operators.contains(site),
            "{expression}: the site {site:?} is an operator's: {operators:?}"
        );
    }
}

#[test]
fn the_real_remainder_is_refused() {
    let error = refusal("", "I(p, n) <+ (V(p, n) % 1.0);");
    let EmitError::Unsupported { what, .. } = &error else {
        panic!("{error}")
    };
    assert!(what.contains("real remainder"), "{what}");
    assert_eq!(
        error.to_string(),
        "m: the real remainder '%': its derivative at a wrap needs the graph, which the emitted code does not carry (source file 0, byte 103)"
    );
}

#[test]
fn a_varying_real_converted_to_an_integer_is_refused() {
    let error = refusal(
        "",
        "begin : evaluate\n      integer k;\n      k = V(p, n) * 1.0;\n      I(p, n) <+ k;\n    end",
    );
    let EmitError::Unsupported { what, .. } = &error else {
        panic!("{error}")
    };
    assert!(what.contains("converted to an integer"), "{what}");
}

#[test]
fn a_module_with_no_port_is_refused() {
    let mut files = MemProvider::new();
    files.add("disciplines.va", ELECTRICAL);
    let stream = Preprocessor::new(Config::default(), Box::new(files))
        .preprocess_str(
            "bare.va",
            &format!("{ELECTRICAL}module bare; analog begin end endmodule\n"),
        )
        .unwrap();
    let tree = Parser::default().parse(stream).unwrap();
    let mut models = Lowerer::new().lower(&tree).unwrap();
    let error = capsaicin_verilog_a::emit(&mut models[0], "bare.va").unwrap_err();
    assert!(error.to_string().contains("no port"), "{error}");
}

#[test]
fn a_split_that_fails_is_reported_as_one() {
    for analog in [
        "I(p, n) <+ V(p, n) * ddt(V(p, n));",
        "I(p, n) <+ ddt(V(p, n)) * ddt(2.0 * V(p, n));",
        "I(p, n) <+ ddt(ddt(V(p, n)));",
        "I(p, n) <+ exp(ddt(V(p, n)));",
    ] {
        let error = refusal("", analog);
        assert!(matches!(error, EmitError::Split(_)), "{analog}: {error}");
        assert!(error.site().is_some(), "{analog}");
    }
}

/// A `ddt` that no flow reads has no charge to be: the emitter refuses the
/// value it would otherwise have to write, and names the `ddt`.
#[test]
fn a_ddt_no_flow_reads_is_refused() {
    for expression in ["V(p, n) * ddt(V(p, n))", "ddt(c)", "ddt(ddt(c))"] {
        let analog = format!(
            "begin : evaluate
              real unused;
              unused = {expression};
              I(p, n) <+ V(p, n);
            end"
        );
        let mut model = lowered("parameter real c = 1.0;", &analog);
        let ddt_site = model
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Ddt(_)))
            .expect("the ddt")
            .site
            .clone();
        let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
        let EmitError::Unsupported { module, what, site } = error else {
            panic!("{error}")
        };
        assert_eq!(module, "m");
        assert!(
            what.contains("`ddt` reaches a value no flow reads"),
            "{what}"
        );
        assert_eq!(site, ddt_site, "{expression}");
    }
}

#[test]
fn a_cached_split_does_not_make_a_disconnected_ddt_emittable() {
    let mut model = lowered("parameter real c = 1.0;", "I(p, n) <+ ddt(c);");
    let source = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    assert!(source.contains("fn evaluate_charge("));

    // Editing a root leaves its decomposition cached on the graph.
    model.flows.fill(None);
    model.currents.fill(None);
    let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
    assert!(matches!(error, EmitError::Unsupported { .. }));
    assert!(error
        .to_string()
        .contains("`ddt` reaches a value no flow reads"));
}

/// `text` through the toolchain's `rustfmt`.
fn rustfmt(text: &str) -> String {
    let mut child = std::process::Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

/// A supported construct of each kind the smoke models do not use: the
/// emitter writes it, as Rust the toolchain's `rustfmt` parses, and nothing
/// is refused.
#[test]
fn the_remaining_constructs_are_emitted() {
    let text = capsaicin_verilog_a::emit(
        &mut lowered(
            "parameter real c = 1.0; parameter integer k = 2; parameter real d = 1.0 from (0.0:c);",
            "begin : evaluate\n      real x;\n      x = max(min(V(p, n), c), -c) + pow(abs(V(p, n)), 2.0);\n      if (k > 1) I(p, n) <+ x;\n      else I(p, n) <+ d * atan2(x, c);\n    end",
        ),
        "m.va",
    )
    .unwrap();
    assert!(text.contains("impl Block for M {"), "{text}");
    assert!(text.contains("support::max_slope("), "{text}");
    assert!(text.contains("support::min_slope("), "{text}");
    assert!(text.contains("support::power_slope("), "{text}");
    assert!(text.contains("support::atan2_slope("), "{text}");
    assert!(text.contains("support::choose("), "{text}");
    assert!(
        text.contains("let high: f64 = p0;"),
        "a bound that reads a parameter: {text}"
    );
    assert!(rustfmt(&text).contains("impl Block for M {"));
}

/// A derivative is declared when, and only when, a declared expression
/// reads it. A select reads the value of its condition and the derivatives
/// of its arms: the condition's derivative, nonzero as it is, is declared
/// for no net, and the arm's for each port.
#[test]
fn only_the_derivatives_a_declared_expression_reads_are_declared() {
    let mut model = lowered(
        "",
        "begin : evaluate\n      real c, x;\n      c = V(p, n) + 1.0;\n      x = exp(V(p, n));\n      I(p, n) <+ c ? x : 0.0;\n    end",
    );
    let (condition, then) = (0..model.graph.len())
        .map(NodeId::from_index)
        .find_map(|id| match &model.graph.node(id).kind {
            NodeKind::Select {
                condition, then, ..
            } => Some((condition.index(), then.index())),
            _ => None,
        })
        .expect("the conditional contribution");
    let text = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    for net in 0..model.nets.len() {
        assert!(
            !text.contains(&format!("let d{net}_n{condition} = ")),
            "no declared expression reads the condition's derivative: {text}"
        );
    }
    for &net in &model.ports {
        assert!(
            text.contains(&format!("let d{net}_n{then} = ")),
            "the select reads the arm's derivative: {text}"
        );
    }
}

/// `evaluate` holds `ddt` at zero, so an error that a `ddt` decides, by
/// guarding it or by being its argument, has no emitted form.
#[test]
fn an_error_a_ddt_decides_is_refused() {
    for statement in [
        "if (V(p, n) > 0.5) checked = sqrt(d - 0.5);",
        "checked = ln(d + 1.0);",
        "checked = d ** 0.5;",
        "checked = pow(2.0, d);",
        "if (d > 0.5) checked = sqrt(V(p, n));",
        "checked = d > 0.5 ? sqrt(V(p, n)) : 0.0;",
        "checked = (d > 0.5) && (sqrt(V(p, n)) > 0.0);",
    ] {
        let analog = format!(
            "begin : evaluate
              real d, checked;
              d = ddt(V(p, n));
              {statement}
              I(p, n) <+ d;
            end"
        );
        let mut model = lowered("", &analog);
        let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
        let EmitError::Unsupported { what, .. } = &error else {
            panic!("{statement}: {error}")
        };
        assert!(
            what.contains("`ddt` decides whether"),
            "{statement}: {what}"
        );
    }
}

/// A `ddt` value that no error depends on, and an error that no `ddt`
/// decides, both emit.
#[test]
fn a_ddt_that_decides_no_error_is_emitted() {
    let analog = "begin : evaluate
          real d, checked;
          d = ddt(V(p, n));
          checked = 2.0 * d;
          if (d > 0.5) checked = V(p, n);
          if (V(p, n) > 0.5) checked = sqrt(V(p, n));
          I(p, n) <+ d;
        end";
    let mut model = lowered("", analog);
    let source = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    assert!(source.contains("fn evaluate_charge("));
}
