//! `@(initial_step)` (LRM 5.10.2) through the lowering: its statement runs
//! at every evaluation, and what would differ between the first evaluation
//! and a later one is refused. Every module here is written for this
//! repository.

mod common;

use capsaicin_verilog_a::graph::{Inputs, Simparam, Value};
use capsaicin_verilog_a::{Diagnostics, Lowerer, Model, SyntaxTree};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

fn lower(body: &str) -> Result<Vec<Model>, Diagnostics> {
    Lowerer::new().lower(&tree(body))
}

fn tree(body: &str) -> SyntaxTree {
    common::tree(&format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  \
         parameter real r = 4.0;\n  real g, x;\n{body}\nendmodule\n"
    ))
}

#[test]
fn the_statement_of_initial_step_runs_at_every_evaluation() {
    let model = lower(
        "analog begin
           x = 1.0;
           @(initial_step) begin : initialize
             real x;
             x = $temperature - 299.0;
             x = x / 2.0;
             if (r > 1.0) g = x / r; else g = x;
           end
           I(p, n) <+ g * V(p, n) + x;
         end",
    )
    .unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
    .remove(0);
    let parameters = model
        .parameter_values(301.0, &[None])
        .unwrap_or_else(|error| panic!("{error}"));
    for volts in [2.0, 6.0] {
        let probes = [volts];
        let inputs = Inputs::new(&probes, &parameters, 301.0);
        let currents = model.operating_point(&inputs).unwrap().currents;
        assert_eq!(currents[0], Some(Value::Real(volts / 4.0 + 1.0)));
    }
}

#[test]
fn what_could_differ_at_a_later_evaluation_is_refused() {
    for (body, message) in [
        (
            "analog @(initial_step) x = V(p, n);",
            "reading a signal is not supported under '@(initial_step)'",
        ),
        (
            "analog begin g = V(p, n); @(initial_step) x = g; end",
            "reading 'g', whose value can change during the simulation,",
        ),
        (
            "analog @(initial_step) I(p, n) <+ 1.0;",
            "a contribution is not supported under '@(initial_step)'",
        ),
        (
            "analog @(initial_step) x = ddt(r);",
            "ddt is not supported under '@(initial_step)'",
        ),
        (
            "analog @(initial_step) x = idt(r);",
            "idt is not supported under '@(initial_step)'",
        ),
        (
            "analog if (V(p, n) > 0.0) @(initial_step) x = 1.0;",
            "in a loop or in a conditional statement",
        ),
        (
            "analog @(initial_step) $stop(0);",
            "a system task is not supported under '@(initial_step)'",
        ),
        (
            "analog @(initial_step) @(initial_step) x = 1.0;",
            "a nested '@(initial_step)' is not supported",
        ),
    ] {
        let diagnostics = lower(body).expect_err(body).to_string();
        assert!(diagnostics.contains(message), "{body}: {diagnostics}");
    }
}

#[test]
fn competing_writes_to_the_same_variable_are_refused() {
    for body in [
        "analog begin x = 2; @(initial_step) x = 1; I(p, n) <+ x; end",
        "analog @(initial_step) x = 1; analog begin I(p, n) <+ x; x = 2; end",
        "analog begin @(initial_step) x = 1; I(p, n) <+ x; @(initial_step) x = 2; end",
    ] {
        let diagnostics = lower(body).expect_err(body).to_string();
        assert!(
            diagnostics.contains("error[unsupported_operation]")
                && diagnostics.contains("'x' has competing writes involving '@(initial_step)'"),
            "{body}: {diagnostics}"
        );
    }
}

#[test]
fn direct_simparam_reads_are_refused_in_initial_step_expressions() {
    for body in [
        r#"analog begin @(initial_step) x = $simparam("gmin"); I(p, n) <+ x; end"#,
        r#"analog @(initial_step) x = 2.0 * $simparam("gmin", 1e-12);"#,
        r#"analog @(initial_step) if ($simparam("gmin") > 0.0) x = 1;"#,
    ] {
        let diagnostics = lower(body).expect_err(body).to_string();
        assert!(
            diagnostics.contains("error[unsupported_operation]")
                && diagnostics
                    .contains("'$simparam', whose result can change during the simulation"),
            "{body}: {diagnostics}"
        );
    }
}

#[test]
fn initial_simparams_are_independent_of_the_live_inputs() {
    let mut gmin = Simparam {
        name: "gmin".into(),
        value: 2.0,
    };
    let source = tree(
        r#"analog begin
             @(initial_step)
               if ($simparam("gmin") > 1.0) x = $simparam("gmin", 1.0);
             I(p, n) <+ x;
             I(n) <+ $simparam("gmin");
           end"#,
    );
    let model = Lowerer::new()
        .lower_with_initial_simparams(&source, std::slice::from_ref(&gmin))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"))
        .remove(0);
    let parameters = model.parameter_values(300.0, &[None]).unwrap();
    for value in [0.5, 3.0] {
        gmin.value = value;
        let mut inputs = Inputs::new(&[0.0; 2], &parameters, 300.0);
        inputs.simparams = std::slice::from_ref(&gmin);
        let currents = model.operating_point(&inputs).unwrap().currents;
        assert_eq!(currents[0], Some(Value::Real(2.0)));
        assert_eq!(currents[1], Some(Value::Real(value - 2.0)));
    }
}

#[test]
fn a_parameter_default_in_an_initial_event_is_resolved_at_binding() {
    let probe = |value| Simparam {
        name: "probe".into(),
        value,
    };
    // The event is on the whole named block or on the assignment alone.
    for body in [
        r#"analog begin
             @(initial_step) begin : init
               localparam real a = $simparam("probe", 3.0);
               x = a + $simparam("probe");
             end
             I(p, n) <+ x;
           end"#,
        r#"analog begin
             begin : init
               localparam real a = $simparam("probe", 3.0);
               @(initial_step) x = a + $simparam("probe");
             end
             I(p, n) <+ x;
           end"#,
    ] {
        let model = Lowerer::new()
            .lower_with_initial_simparams(&tree(body), &[probe(2.0)])
            .unwrap_or_else(|diagnostics| panic!("{body}: {diagnostics}"))
            .remove(0);
        for (binding, current) in [(vec![probe(5.0)], 7.0), (vec![], 5.0)] {
            let parameters = model
                .parameter_values_with(300.0, &[None, None], &binding)
                .unwrap_or_else(|error| panic!("{body}: {error}"));
            let inputs = Inputs::new(&[0.0; 2], &parameters, 300.0);
            let currents = model.operating_point(&inputs).unwrap().currents;
            assert_eq!(currents[0], Some(Value::Real(current)), "{body}");
        }
    }
}
