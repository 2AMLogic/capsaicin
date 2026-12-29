//! `@(initial_step)` (LRM 5.10.2) through the lowering: its statement runs
//! at every evaluation, and what would differ between the first evaluation
//! and a later one is refused. Every module here is written for this
//! repository.

mod common;

use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::{Diagnostics, Lowerer, Model};

/// The disciplines of the smoke models, as `disciplines.va` declares them.
const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";

fn lower(body: &str) -> Result<Vec<Model>, Diagnostics> {
    Lowerer::new().lower(&common::tree(&format!(
        "{ELECTRICAL}module m(p, n);\n  inout p, n;\n  electrical p, n;\n  \
         parameter real r = 4.0;\n  real g, x;\n{body}\nendmodule\n"
    )))
}

#[test]
fn the_statement_of_initial_step_runs_at_every_evaluation() {
    let model = lower(
        "analog begin
           @(initial_step) begin : initialize
             real scale;
             scale = 1.0;
             if (r > 1.0) g = scale / r; else g = scale;
             x = $temperature - 300.0;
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
    ] {
        let diagnostics = lower(body).expect_err(body).to_string();
        assert!(diagnostics.contains(message), "{body}: {diagnostics}");
    }
}
