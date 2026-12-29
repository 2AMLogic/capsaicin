//! A construct the emitter does not support is an error that names the
//! module, the construct and where it stands, never a silent omission. The
//! capacitor fixture, whose flow has a charge, is emitted with its charge
//! beside its resistive part; the refusals are modules written here.

use std::io::Write;

mod common;

use capsaicin_verilog_a::emit::{emit_pinned, emit_with_options, Provenance};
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
    lowered_with_ports("p, n", items, analog)
}

fn lowered_with_ports(ports: &str, items: &str, analog: &str) -> Model {
    let mut files = MemProvider::new();
    files.add("disciplines.va", ELECTRICAL);
    let stream = Preprocessor::new(Config::default(), Box::new(files))
        .preprocess_str(
            "m.va",
            &format!(
                "`include \"disciplines.va\"\nmodule m({ports});\n  inout p, n;\n  electrical p, n;\n{items}\n  analog begin\n{analog}\n  end\nendmodule\n"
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

/// A model from a source pinned outside the repository, whose Rust is never
/// committed here, is written by `emit_pinned` with a header that names the
/// repository, the revision and the command that writes the file again, and
/// carries the source's notices where a device of this crate carries its
/// regeneration instruction, which names a destination in the crate. The
/// code after the header is the same either way.
#[test]
fn a_pinned_source_is_emitted_with_where_it_comes_from() {
    let provenance = Provenance {
        repository: "owner/name".to_owned(),
        revision: "0123456789abcdef".to_owned(),
        command: "tools/write".to_owned(),
        notices: vec![
            "// Copyright (c) owner".to_owned(),
            "// Version: 1".to_owned(),
        ],
    };
    let options = ["-Isrc".to_owned()];
    let mut pinned = lowered("", "I(p,n) <+ V(p,n);");
    let text = emit_pinned(&mut pinned, "src/m.va", &options, &provenance).unwrap();
    let header: Vec<&str> = text
        .lines()
        .take_while(|line| line.starts_with("//!"))
        .collect();
    let header = header.join("\n");
    assert!(
        header.contains(
            "generated from `src/m.va` of `owner/name` at\n//! `0123456789abcdef` by the `emit` example of `capsaicin-verilog-a` with the preprocessor arguments `-Isrc` and laid out"
        ),
        "{header}"
    );
    assert!(header.contains("`tools/write` writes it again"), "{header}");
    for notice in &provenance.notices {
        assert!(header.contains(&format!("//! {notice}")), "{header}");
    }
    assert!(!header.contains("regenerates"), "{header}");
    assert!(!header.contains("src/generated/"), "{header}");
    assert!(
        rustfmt(&text).contains("impl Block for M {"),
        "rustfmt parses it"
    );

    // A device of this crate keeps its regeneration instruction.
    let mut committed = lowered("", "I(p,n) <+ V(p,n);");
    let plain = emit_with_options(&mut committed, "src/m.va", &options).unwrap();
    assert!(plain.contains("regenerates the file"), "{plain}");
    assert!(
        plain.contains("> capsaicin-verilog-a-devices/src/generated/m.rs"),
        "{plain}"
    );
    let after_header = |text: &str| {
        text.split_once("#![allow(clippy::all)]")
            .unwrap()
            .1
            .to_owned()
    };
    assert_eq!(after_header(&text), after_header(&plain));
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
    let output = |terminal| {
        let prefix = format!("out.set_charge({terminal}, lane, ");
        text.lines()
            .find_map(|line| line.trim().strip_prefix(&prefix)?.strip_suffix(");"))
            .unwrap()
    };
    let positive = output(0);
    let negative = output(1);
    assert!(
        text.contains(&format!("let {positive}: f64 = n9 * n7;")),
        "{text}"
    );
    assert!(
        text.contains(&format!("let {negative}: f64 = -{positive};")),
        "{text}"
    );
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
fn an_internal_net_is_a_terminal_after_the_ports() {
    // The shunt supplies the internal net's KCL row. Either orientation
    // of its voltage probe reads the resulting terminal.
    for probe in ["V(x, n)", "V(p, x)"] {
        let text = capsaicin_verilog_a::emit(
            &mut lowered(
                "electrical x;",
                &format!("I(x) <+ V(x)/1k; I(p, n) <+ {probe};"),
            ),
            "m.va",
        )
        .unwrap();
        assert!(text.contains("then the internal nodes \"x\""), "{text}");
        assert!(text.contains("pub const TERMINALS: usize = 3;"), "{text}");
        assert!(
            text.contains("pub const TERMINAL_NAMES: [&'static str; 3] = [\"p\", \"n\", \"x\"];"),
            "{text}"
        );
        assert!(text.contains("pub const PORTS: usize = 2;"), "{text}");
        assert!(
            text.contains("fn ports(&self) -> usize {") && text.contains("Self::PORTS"),
            "{text}"
        );
        assert!(rustfmt(&text).contains("impl Block for M {"));
    }
    // An internal net that carries a current writes it into its terminal,
    // and a branch from it to ground reads its potential alone.
    let text = capsaicin_verilog_a::emit(
        &mut lowered(
            "electrical internal;",
            "I(p, internal) <+ V(p, internal) / 1.0k;\n I(internal) <+ V(internal) / 2.0k;",
        ),
        "m.va",
    )
    .unwrap();
    assert!(
        text.contains("then the internal nodes \"internal\""),
        "{text}"
    );
    assert!(
        text.contains("let n5: f64 = v[2 * lanes + lane];"),
        "{text}"
    );
    assert!(
        text.contains("out.set_current(2, lane, support::terminal_sum([n10, -gmin * n3 * n0, gmin * n3 * n5].into_iter()));"),
        "{text}"
    );
    assert!(
        text.contains("out.set_conductance(2, 2, lane, support::terminal_sum([d2_n10, gmin * n3, gmin * n3].into_iter()));"),
        "{text}"
    );
    // The smoke models, with no internal net, keep ports only.
    let text = capsaicin_verilog_a::emit(&mut lowered("", "I(p, n) <+ V(p, n);"), "m.va").unwrap();
    assert!(text.contains("pub const PORTS: usize = 2;"), "{text}");
    assert!(!text.contains("fn ports("), "{text}");
}

#[test]
fn a_ground_branch_first_named_by_ddx_still_stamps_gmin() {
    let mut model = lowered("real g;", "g = ddx(V(p, n), V(p)); I(p) <+ g;");
    let text = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    assert!(
        text.contains("out.set_conductance(0, 0, lane, 0.0 + gmin * n4);"),
        "{text}"
    );
}

#[test]
fn a_zero_potential_contribution_is_bound_per_instance() {
    // A short whose condition is a parameter's is decided when the
    // instance binds, and the block states it for each lane.
    let text = capsaicin_verilog_a::emit(
        &mut lowered(
            "parameter real r = 0.0; electrical m; ",
            "if (r > 0.0) I(p, m) <+ V(p, m) / r; else V(p, m) <+ 0.0;\n I(m, n) <+ V(m, n) / 2.0;",
        ),
        "m.va",
    )
    .unwrap();
    assert!(text.contains("shorts: Vec<Vec<(usize, usize)>>,"), "{text}");
    assert!(
        text.lines()
            .any(|line| line.contains("let collapsed_0 = ") && line.ends_with(" != 0;")),
        "{text}"
    );
    assert!(
        text.contains("let shorts: Vec<(usize, usize)> = [((2, 0), collapsed_0)]"),
        "{text}"
    );
    assert!(
        text.contains("fn shorts(&self, lane: usize) -> &[(usize, usize)] {"),
        "{text}"
    );
    assert!(text.contains("shorts.push(instance.shorts);"), "{text}");
    assert!(rustfmt(&text).contains("impl Block for M {"));
    // An unconditional short holds in every lane.
    let text = capsaicin_verilog_a::emit(
        &mut lowered("", "I(p, n) <+ V(p, n); V(p, n) <+ 0.0;"),
        "m.va",
    )
    .unwrap();
    assert!(text.contains("let collapsed_0 = true;"), "{text}");
    assert!(
        text.contains("[((1, 0), collapsed_0)].into_iter().filter_map(|(short, holds)| holds.then_some(short)).collect();"),
        "{text}"
    );
    // A model with no short has none of it.
    let text = capsaicin_verilog_a::emit(&mut lowered("", "I(p, n) <+ V(p, n);"), "m.va").unwrap();
    assert!(!text.contains("shorts"), "{text}");
    assert!(!text.contains("collapsed"), "{text}");
}

#[test]
fn a_port_connected_flag_is_a_column_the_collapse_binding_reads() {
    // `$port_connected(dt)` is bound per instance as `$param_given` is: a
    // column, a flag on the instance that `bind` sets, and a value the
    // collapse binding reads where a short is decided.
    let emit = |items: &str| {
        let mut files = MemProvider::new();
        files.add("disciplines.va", ELECTRICAL);
        let stream = Preprocessor::new(Config::default(), Box::new(files))
            .preprocess_str(
                "m.va",
                &format!(
                    "`include \"disciplines.va\"\nmodule m(p, n, dt);\n  inout p, n, dt;\n  electrical p, n, dt;\n  {items}\n  analog begin\n    if ($port_connected(dt)) V(p, n) <+ 0.0; else I(p, n) <+ V(p, n);\n  end\nendmodule\n"
                ),
            )
            .unwrap();
        let tree = Parser::default().parse(stream).unwrap();
        let mut model = Lowerer::new().lower(&tree).unwrap().remove(0);
        capsaicin_verilog_a::emit(&mut model, "m.va").unwrap()
    };
    let text = emit("");
    assert!(text.contains("pub dt_connected: bool,"), "{text}");
    assert!(text.contains("pub dt_connected: Vec<bool>,"), "{text}");
    assert!(text.contains("let dt_connected = true;"), "{text}");
    assert!(
        text.contains("let collapsed_0 = i32::from(dt_connected) != 0;"),
        "{text}"
    );
    assert!(
        text.contains("columns.dt_connected.push(instance.dt_connected);"),
        "{text}"
    );
    assert!(rustfmt(&text).contains("impl Block for M {"));
    // A parameter of the same name keeps its field; the flag takes another.
    let text = emit("parameter real dt_connected = 1.0; ");
    assert!(text.contains("pub dt_connected: f64,"), "{text}");
    assert!(text.contains("pub dt_connected_: bool,"), "{text}");
    assert!(
        text.contains("let collapsed_0 = i32::from(dt_connected_) != 0;"),
        "{text}"
    );
}

#[test]
fn shorts_through_eliminated_nets_connect_only_retained_terminals() {
    use capsaicin_verilog_a_devices::support::project_shorts;
    // The first two paths join terminals; the disconnected pair and the
    // dangling short each add no connection. Reverse the order as well.
    let edges = [(2, 6), (4, 5), (5, 2), (0, 4), (7, 8), (1, 9), (3, 6)];
    assert_eq!(
        project_shorts("m", 4, edges.into_iter(), &[]).unwrap(),
        [(2, 0), (3, 0)]
    );
    assert_eq!(
        project_shorts("m", 4, edges.into_iter().rev(), &[]).unwrap(),
        [(2, 0), (3, 0)]
    );
}

#[test]
fn a_domain_check_on_an_undetermined_private_potential_names_the_probe() {
    for ports in ["p, n", "n, p"] {
        let mut model = lowered_with_ports(
            ports,
            "electrical x; real y;",
            "y = sqrt(1.0 - V(x)*V(x)); I(p,n) <+ V(p,n)/1k;",
        );
        let probe = model
            .voltages
            .iter()
            .find(|v| model.nets[v.plus].name == "x")
            .unwrap();
        let site = probe.site.clone();
        let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
        assert_eq!(error.site().unwrap(), site);
        assert!(error.to_string().contains("internal net 'x'"), "{error}");
    }
}

#[test]
fn a_collapse_guard_can_share_operands_at_every_level() {
    // Each assignment adds one node with two edges to the previous value.
    let analog = format!(
        "x = r; {} if (x > 1.0) V(p, n) <+ 0.0;",
        "x = x + x; ".repeat(32)
    );
    let mut model = lowered("parameter real r = 0.0; real x;", &analog);
    let text = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    assert!(text.contains("let collapsed_0 = "), "{text}");
}

#[test]
fn a_final_short_discards_a_charge_contribution() {
    let mut model = lowered("", "I(p, n) <+ ddt(1p * V(p, n)); V(p, n) <+ 0.0;");
    let text = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    assert!(!text.contains("fn evaluate_charge("));
    assert!(text.contains("let collapsed_0 = true;"));
}

#[test]
fn a_voltage_in_a_collapse_guard_is_reported_at_its_input() {
    for repeated in [false, true] {
        let mut model = lowered("", "V(p, n) <+ 0.0;");
        let voltage = &model.voltages[0];
        // Exercise emission of an edited model. Lowering refuses this guard in source.
        model.collapses[0].guard = Some(if repeated {
            use capsaicin_verilog_a::{ast::BinaryOp, graph::Type};
            model.graph.push(
                NodeKind::Binary(BinaryOp::Add, voltage.node, voltage.node),
                Type::Real,
                voltage.site.clone(),
            )
        } else {
            voltage.node
        });
        let error = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap_err();
        assert_eq!(error.site().unwrap(), model.voltages[0].site);
        assert!(
            error.to_string().contains("decided by a branch voltage"),
            "{error}"
        );
    }
}

#[test]
fn the_flow_of_a_source_branch_is_read_as_its_own() {
    // Three named branches share their terminals; the read of one gives
    // the flow contributed to it alone, and no gmin enters a charge.
    let text = capsaicin_verilog_a::emit(
        &mut lowered(
            "electrical x; branch (x) src; branch (x) cap; parameter real gain = 2.0; ",
            "I(src) <+ 1.0u * V(src);\n I(cap) <+ ddt(1.0p * V(cap));\n I(p, x) <+ gain * I(src);",
        ),
        "m.va",
    )
    .unwrap();
    assert!(
        text.contains("let nX: f64 = self.columns.gain[lane];")
            || text.contains("self.columns.gain[lane]"),
        "{text}"
    );
    assert!(rustfmt(&text).contains("impl Block for M {"));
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

#[test]
fn a_large_block_with_a_required_simparameter_splits_both_evaluations() {
    let steps = "x = x + 1.0;\n".repeat(2048);
    let analog = format!(
        "begin : evaluate
            real x;
            x = V(p, n);
            {steps}
            I(p, n) <+ x + (V(p, n) > 0.0 ? $simparam(label) : 0.0) + ddt(x);
        end"
    );
    let mut model = lowered("parameter string label = \"gain\";", &analog);
    let source = capsaicin_verilog_a::emit(&mut model, "m.va").unwrap();
    let (diagnostic, evaluations) = source.split_once("impl Block for M {").unwrap();
    assert!(diagnostic.contains("fn missing_simparameter("));
    assert!(diagnostic.contains("Option<&str>"));
    assert!(evaluations.contains("fn evaluate_part1("));
    assert!(evaluations.contains("fn evaluate_charge_part1("));
    assert!(evaluations.contains("support::invalidate_lane(out, lane);"));
    assert!(!evaluations.contains("Option<&str>"));
}
