//! A construct the emitter does not support is an error that names the
//! module, the construct and where it stands, never a silent omission. The
//! capacitor fixture, whose flow has a charge, is refused until #281; the
//! other refusals are modules written here.

use std::io::Write;

mod common;

use capsaicin_verilog_a::graph::NodeKind;
use capsaicin_verilog_a::{
    Config, EmitError, FsProvider, Lowerer, MemProvider, Model, Parser, Preprocessor,
};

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

#[test]
fn the_capacitor_is_refused_until_its_charge_can_be_emitted() {
    let mut models = common::lower(common::CAPACITOR).unwrap();
    assert_eq!(models.len(), 1);
    let error = capsaicin_verilog_a::emit(&mut models[0], common::CAPACITOR).unwrap_err();
    assert!(
        matches!(&error, EmitError::Charge { module, net, .. } if module == "smoke_capacitor" && net == "p")
    );
    assert_eq!(
        error.to_string(),
        "smoke_capacitor: the current out of net 'p' has a charge, and the emitter evaluates the operating point only: charges wait for #281 (source file 0, byte 416)"
    );
    let site = error.site().expect("the charge has a site");
    let stream = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(common::repo_root().join(common::CAPACITOR))
        .unwrap();
    let tree = Parser::default().parse(stream).unwrap();
    // The argument `c` is the caller's text, so the site is where it stands
    // at the contribution, column 41 of line 14.
    assert!(
        tree.position(&site).ends_with("capacitor.va:14:41"),
        "{}",
        tree.position(&site)
    );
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
    let error = refusal("", "I(p, n) <+ V(p, n) * ddt(V(p, n));");
    assert!(matches!(error, EmitError::Split(_)), "{error}");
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
