//! Which reads of an assigned variable lower, and which are refused because
//! they can see the value of an earlier analog evaluation (LRM 3.2, 5.3.2).
//! Every module here was written for this repository. The oracle comparison
//! of the accepted forms is `retention.sp` in `capsaicin-verilog-a-devices`.

mod common;

use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::Lowerer;

/// A module `m(p, n)` with `items` and the statements of its analog block.
fn source(items: &str, analog: &str) -> String {
    format!(
        "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\n\
         nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\n\
         discipline electrical; potential Voltage; flow Current; enddiscipline\n\
         module m(p, n);\n  inout p, n;\n  electrical p, n;\n  {items}\n  \
         analog begin\n{analog}\n  end\nendmodule\n"
    )
}

/// The current at 2 V with the first parameter at `first`.
fn current(items: &str, analog: &str, first: i32) -> f64 {
    let models = Lowerer::new()
        .lower(&common::tree(&source(items, analog)))
        .unwrap_or_else(|diagnostics| panic!("{analog}\n{diagnostics}"));
    let model = &models[0];
    let parameters = model
        .parameter_values(300.0, &[Some(Value::Integer(first))])
        .unwrap();
    let point = model
        .operating_point(&Inputs::new(&[2.0, 0.0], &parameters, 300.0))
        .unwrap();
    match point.flows[0] {
        Some(Value::Real(flow)) => flow,
        ref other => panic!("a real flow: {other:?}"),
    }
}

fn refused(items: &str, analog: &str, name: &str) {
    let diagnostics = Lowerer::new()
        .lower(&common::tree(&source(items, analog)))
        .expect_err(analog)
        .to_string();
    let expected = format!("'{name}' may read a value retained from a previous analog evaluation");
    assert!(
        diagnostics.lines().count() == 1 && diagnostics.contains(&expected),
        "{analog}\n{diagnostics}"
    );
}

const ITEMS: &str = "parameter integer mode = 0; real x = 0.5, y; integer flag, other;";

#[test]
fn a_read_assigned_on_every_path_that_reaches_it_lowers() {
    for analog in [
        // The same condition, written twice.
        "if (V(p,n) > 1.0) y = 3.0; if (V(p,n) > 1.0) I(p,n) <+ y;",
        // A condition that implies the write's.
        "if (V(p,n) > 1.0 || V(p,n) < 0.0) y = 3.0;
         if (V(p,n) > 1.0) I(p,n) <+ y;",
        // The test through a variable, and its negation.
        "flag = V(p,n) > 1.0; if (flag != 0) y = 3.0; if (!(flag == 0)) I(p,n) <+ y;",
        "if (V(p,n) < 1.0) ; else y = 3.0; if (!(V(p,n) < 1.0)) I(p,n) <+ y;",
        // A flag that a voltage selects.
        "flag = 0; if (V(p,n) > 1.0) begin flag = 1; y = 3.0; end if (flag) I(p,n) <+ y;",
        // A lazy operand is read only where its condition holds.
        "if (V(p,n) > 0.0) y = 3.0; I(p,n) <+ (V(p,n) > 0.0 ? y : 3.0);",
        "if (V(p,n) > 0.0) y = 3.0; I(p,n) <+ (!(V(p,n) > 0.0) ? 0.0 : y);",
        "if (V(p,n) > 0.0) y = 3.0; if (V(p,n) > 0.0 && y > 0.0) I(p,n) <+ y;",
        "if (!(V(p,n) <= 0.0)) y = 3.0; if (V(p,n) <= 0.0 || y > 0.0) ; I(p,n) <+ 3.0;",
        // A selector over both values of a truth value.
        "flag = V(p,n) > 0.0; case (flag) 0: y = 4.0; 1: y = 3.0; endcase I(p,n) <+ y;",
        "flag = 0; if (V(p,n) > 0.0) flag = 1; if (flag == 1) y = 3.0; if (flag != 1) y = 4.0; I(p,n) <+ y;",
        // A stronger bound implies a weaker one of the same direction.
        "if (V(p,n) > 1.0) y = 3.0; if (V(p,n) > 1.5) I(p,n) <+ y;",
        "if (V(p,n) >= 1.0) y = 3.0; if (1.0 < V(p,n)) I(p,n) <+ y;",
        "flag = V(p,n); if (V(n,p) < -1.0) y = 3.0; if (V(p,n) > 1.5) I(p,n) <+ y;",
        "if (V(p,n) < 4) y = 3.0; if (V(p,n) <= 3) I(p,n) <+ y;",
        // A varying case covering what the read selects.
        "flag = V(p,n); case (flag) 1, 2: y = 3.0; endcase case (flag) 2: I(p,n) <+ y; endcase",
    ] {
        assert_eq!(current(ITEMS, analog, 0), 3.0, "{analog}");
    }
}

#[test]
fn a_path_of_the_instance_that_never_assigns_reads_the_declared_value() {
    // Each with the values at modes 0 and 1.
    for (analog, values) in [
        ("if (mode != 0) x = 3.0; I(p,n) <+ x;", [0.5, 3.0]),
        ("if (mode != 0) y = 3.0; I(p,n) <+ y;", [0.0, 3.0]),
        // The write is under a voltage, on a path the instance may not have.
        (
            "if (mode != 0) begin if (V(p,n) > 0.0) y = 3.0; else y = 4.0; end I(p,n) <+ y;",
            [0.0, 3.0],
        ),
        ("if ($param_given(mode)) x = 3.0; I(p,n) <+ x;", [0.5, 0.5]),
        // The read comes first, on a path that excludes the later write.
        (
            "y = 1.0; if (mode != 0) y = x; if (mode == 0) x = 3.0; I(p,n) <+ y;",
            [1.0, 0.5],
        ),
        // A loop whose first test the instance decides.
        (
            "flag = 0; while (flag < mode) begin y = 3.0; flag = flag + 1; end I(p,n) <+ y;",
            [0.0, 3.0],
        ),
        // A guard constant through a variable: the dead arm neither writes
        // nor reads.
        (
            "flag = 1; if (!flag) x = y; else x = 3.0; if (!flag) y = x; I(p,n) <+ x;",
            [3.0, 3.0],
        ),
    ] {
        for (mode, value) in values.into_iter().enumerate() {
            assert_eq!(
                current(ITEMS, analog, mode as i32),
                value,
                "{analog} {mode}"
            );
        }
    }
}

#[test]
fn a_read_that_can_see_an_earlier_evaluation_is_refused() {
    for (analog, name) in [
        // Before a later write of the same evaluation.
        ("y = x; x = V(p,n); I(p,n) <+ y;", "x"),
        // On a parameter path that goes on to write: it accumulates.
        ("if (mode != 0) x = 1.0; if (mode == 0) x = 2.0 * x; I(p,n) <+ x;", "x"),
        // Written when something that changes between evaluations holds.
        ("if (V(p,n) > 1.0) x = 3.0; I(p,n) <+ x;", "x"),
        ("if ($temperature > 300.0) x = 3.0; I(p,n) <+ x;", "x"),
        ("if ($vt > 0.03) x = 3.0; I(p,n) <+ x;", "x"),
        ("if ($simparam(\"gmin\", 0.0) > 0.0) x = 3.0; I(p,n) <+ x;", "x"),
        ("other = $temperature; case (other) 300: x = 3.0; endcase I(p,n) <+ x;", "x"),
        // A weaker bound than the write's, or one of the other direction.
        ("if (V(p,n) > 1.0) y = 3.0; if (V(p,n) > 0.0) I(p,n) <+ y;", "y"),
        ("if (V(p,n) > 1.0) y = 3.0; if (V(p,n) >= 1.0) I(p,n) <+ y;", "y"),
        ("if (V(p,n) > 1.0) y = 3.0; if (V(p,n) < 2.0) I(p,n) <+ y;", "y"),
        // A lazy operand read where the write's condition can fail.
        ("if (V(p,n) > 0.0) x = 1.0; I(p,n) <+ (V(p,n) > 0.0 ? 0.0 : x);", "x"),
        ("if (V(p,n) > 0.0) x = 1.0; if (V(p,n) > 0.0 || x > 0.0) I(p,n) <+ 1.0;", "x"),
        // A selector that misses a value.
        ("flag = V(p,n) > 0.0; case (flag) 1: y = 3.0; endcase I(p,n) <+ y;", "y"),
        ("other = V(p,n); case (other) 0: y = 4.0; 1: y = 3.0; endcase I(p,n) <+ y;", "y"),
        // `$vt` takes its constants from each evaluation.
        ("if ($vt(300.0) > 0.025852005) x = 2.0; I(p,n) <+ x;", "x"),
        // The same text, of a variable that changed in between.
        ("y = V(p,n); if (y > 1.0) x = 3.0; y = 2.0 * y; if (y > 1.0) I(p,n) <+ x;", "x"),
        // A parameter decides one test and a voltage the other.
        ("if (mode != 0 && V(p,n) > 1.0) x = 3.0; if (mode != 0) I(p,n) <+ x;", "x"),
        // A loop whose length a voltage decides.
        ("flag = 0; while (flag < V(p,n)) begin x = 3.0; flag = flag + 1; end I(p,n) <+ x;", "x"),
        // Inside a loop, before the write of the same pass.
        ("y = 0.0; flag = 0; while (flag < 2) begin if (flag == 0) y = x; x = 1.0; flag = flag + 1; end I(p,n) <+ y;", "x"),
    ] {
        refused(ITEMS, analog, name);
    }
}

#[test]
fn every_read_of_one_branch_flow_is_one_value() {
    let items = "electrical q; real y;";
    for analog in [
        "I(p,n) <+ V(p,n); if (I(p,n) > 0.0) y = 3.0; if (I(p,n) > 0.0) I(q,n) <+ y;",
        "I(p,n) <+ V(p,n); if (I(p,n) > 0.0) y = 3.0; if (I(n,p) < 0.0) I(q,n) <+ y;",
        "I(p,n) <+ V(p,n); if (I(p,n) != 0.0) y = 3.0; if (I(n,p) != 0.0) I(q,n) <+ y;",
    ] {
        Lowerer::new()
            .lower(&common::tree(&source(items, analog)))
            .unwrap_or_else(|diagnostics| panic!("{analog}\n{diagnostics}"));
    }
    refused(
        items,
        "I(p,n) <+ V(p,n); if (I(p,n) > 0.0) y = 3.0; if (I(n,p) > 0.0) I(q,n) <+ y;",
        "y",
    );
    refused(
        items,
        "I(p,n) <+ V(p,n); if (I(p,n) > 0.0) y = 3.0; I(q,n) <+ y;",
        "y",
    );
}

#[test]
fn a_long_chain_of_conditions_does_not_exhaust_the_stack() {
    let mut analog = String::from("flag = V(p,n) > 0.0;\n");
    analog += &"flag = !flag;\n".repeat(50_000);
    analog += "if (flag) y = 3.0; if (flag) I(p,n) <+ y;";
    Lowerer::new()
        .lower(&common::tree(&source(ITEMS, &analog)))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
}

#[test]
fn discarded_attributes_do_not_change_reachability() {
    for attribute in ["", "(* foo = (1 ? 2 : 3) *)"] {
        refused(
            "real x;",
            &format!("{attribute} if (V(p,n)) x = 2.0; I(p,n) <+ x;"),
            "x",
        );
    }
}

#[test]
fn a_case_can_cover_all_legal_integer_parameter_values() {
    for (range, items) in [
        ("from [0:2]", "0: x = 1; 1, 2: x = 2;"),
        ("from (-1:1] from [3:4) exclude 1", "0.0: x = 1; 3: x = 3;"),
    ] {
        let parameters = format!("parameter integer mode = 0 {range}; real x;");
        let analog = format!(
            "if (V(p,n) > 0) begin case (mode) {items} endcase end else x = 4; I(p,n) <+ x;"
        );
        assert_eq!(current(&parameters, &analog, 0), 1.0);
        let analog = analog.replacen("> 0", "< 0", 1);
        assert_eq!(current(&parameters, &analog, 0), 4.0);
    }
    for parameters in [
        "parameter integer mode = 0 from [0:2]; real x;",
        "parameter integer high = 2, mode = 0 from [0:high]; real x;",
    ] {
        refused(
            parameters,
            "if (V(p,n) > 0) begin case (mode) 0: x = 1; 1: x = 2; endcase end
             else x = 4; I(p,n) <+ x;",
            "x",
        );
    }
}

#[test]
fn equal_and_not_equal_are_complementary() {
    for value in ["V(p,n)", "(V(p,n) - 2.0) / (V(p,n) - 2.0)"] {
        let analog = format!("x = {value}; if (x == 1.0) y = 1; if (1.0 != x) y = 2; I(p,n) <+ y;");
        assert_eq!(current(ITEMS, &analog, 0), 2.0);
    }
    let analog = "if (mode == 1) I(p,n) <+ x; if (mode != 1) x = 2;";
    assert_eq!(current(ITEMS, analog, 1), 0.5);
    refused(
        ITEMS,
        "if (V(p,n) == 1.0) y = 1; if (V(p,n) != 2.0) y = 2; I(p,n) <+ y;",
        "y",
    );
}

#[test]
fn a_case_skips_later_values_with_analog_operators_after_a_match() {
    for first in [0, 1] {
        let analog = format!(
            "if (V(p,n) > 0) x = 1;
             case (0.0)
               {first}.0, x + ddx(V(p), V(p)): y = 1;
               default: y = 2;
             endcase
             I(p,n) <+ y;"
        );
        if first == 0 {
            assert_eq!(current(ITEMS, &analog, 0), 1.0);
        } else {
            refused(ITEMS, &analog, "x");
        }
    }
    // Once the second value is reached, its conditional has eager operands.
    refused(
        ITEMS,
        "if (V(p,n) > 0) x = 1;
         case (0.0)
           1.0, (V(p,n) > 0 ? x : ddx(V(p), V(p))): y = 1;
           default: y = 2;
         endcase
         I(p,n) <+ y;",
        "x",
    );
}

#[test]
fn later_loop_tests_follow_assignments_in_the_body() {
    assert_eq!(
        current(
            ITEMS,
            "flag = 0; while (flag == 0 || y > 0.0) begin y = -1; flag = flag + 1; end
             I(p,n) <+ y;",
            0,
        ),
        -1.0
    );
    assert_eq!(
        current(
            ITEMS,
            "flag = 0; while (flag == 0 || (V(p,n) > 0 && y > 0.0)) begin
               if (V(p,n) > 0) y = -1; flag = flag + 1;
             end I(p,n) <+ 1.0;",
            0,
        ),
        1.0
    );
    // A condition on a carried value can be true at the test even when it
    // was false during the preceding execution of the body.
    refused(
        ITEMS,
        "flag = 0; while (flag == 0 || y > 0.0) begin
           if (flag != 0 || V(p,n) > 0) y = -1; flag = flag + 1;
         end I(p,n) <+ 1.0;",
        "y",
    );
}

#[test]
fn the_flow_of_a_potential_source_differs_between_evaluations() {
    for analog in [
        "if (I(p,n) > 0.0) y = 3.0; V(p,n) <+ y;",
        "if (I(n,p) > 0.0) y = 3.0; V(p,n) <+ y;",
        // An accumulated value that a potential contribution observes.
        "y = y + 1.0; V(p,n) <+ y;",
        "flag = I(p,n) > 0.0; if (flag) y = 3.0; V(p,n) <+ y;",
    ] {
        refused(ITEMS, analog, "y");
    }
    // One evaluation reads one flow, so the same test covers the read.
    Lowerer::new()
        .lower(&common::tree(&source(
            ITEMS,
            "V(p,n) <+ 1.0; if (I(p,n) > 0.0) y = 3.0; if (I(p,n) > 0.0) V(p,n) <+ y;",
        )))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
}

/// BSIM-CMG's `CDSCDR_i` and `VSAT1R_i`: assigned under one parameter,
/// scaled in place under another and read only under the first.
#[test]
fn an_accumulated_value_that_nothing_observes_lowers() {
    let analog = "if (mode != 0) y = V(p,n);
         if (other != 0) y = (y * 3.0);
         if (mode != 0) y = y + 1.0;
         if (mode != 0) I(p,n) <+ y; else I(p,n) <+ 5.0;";
    let items = "parameter integer mode = 0; parameter integer other = 1; real y;";
    assert_eq!(current(items, analog, 0), 5.0);
    assert_eq!(current(items, analog, 1), 7.0);
    for analog in [
        // Never read.
        "y = y + V(p,n); I(p,n) <+ 3.0;",
        "y = -y * 2.0 - 1.0; I(p,n) <+ 3.0;",
        // Accumulated on a path that the read never stands on.
        "if (mode != 0) y = y * 2.0; if (mode == 0) begin y = 3.0; I(p,n) <+ y; end else I(p,n) <+ 3.0;",
        // Assigned afresh before the read.
        "y = y + 1.0; y = 3.0; I(p,n) <+ y;",
        // Accumulated in a loop and never read.
        "flag = 0; while (flag < 3) begin y = y + 1.0; flag = flag + 1; end I(p,n) <+ 3.0;",
    ] {
        assert_eq!(current(ITEMS, analog, 0), 3.0, "{analog}");
    }
}

#[test]
fn an_accumulated_value_that_is_observed_is_refused() {
    for analog in [
        // A contribution, directly or through another variable.
        "if (mode == 0) y = y * 2.0; I(p,n) <+ y;",
        "y = y + 1.0; x = y; I(p,n) <+ x;",
        "if (V(p,n) > 0.0) y = V(p,n); y = y * 2.0; I(p,n) <+ y;",
        // Passed on by a second update, then read.
        "y = y + 1.0; y = y * 2.0; I(p,n) <+ y;",
        // A condition.
        "y = y + 1.0; if (y > 2.0) I(p,n) <+ 1.0;",
        // An output, and a check.
        "y = y + 1.0; $strobe(\"%g\", y);",
        "y = y + 1.0; x = sqrt(y);",
        // An update that can raise an error or decide something.
        "y = sqrt(y); I(p,n) <+ 3.0;",
        "y = 1.0 / y; I(p,n) <+ 3.0;",
        "y = y > 0.0 ? 1.0 : 2.0; I(p,n) <+ 3.0;",
        // Accumulated in a loop.
        "flag = 0; while (flag < 3) begin y = y + 1.0; flag = flag + 1; end I(p,n) <+ y;",
    ] {
        refused(ITEMS, analog, "y");
    }
    // An integer converted from the retained value can be out of range.
    refused(
        ITEMS,
        "other = other + 1; if (mode != 0) I(p,n) <+ other;",
        "other",
    );
    refused(ITEMS, "other = other * 2.0; I(p,n) <+ 3.0;", "other");
}
