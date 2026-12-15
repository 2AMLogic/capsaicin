use capsaicin_profile::accounting::Accounting;
use capsaicin_profile::phases::{derive, External, Note, Phases};

fn accounting() -> Accounting {
    Accounting {
        elapsed_s: 1.0,
        netlist_loading_s: 0.01,
        netlist_prep_s: 0.02,
        netlist_parsing_s: 0.015,
        total_analysis_s: 0.80,
        transient_analysis_s: 0.70,
        ac_analysis_s: 0.05,
        matrix_load_s: 0.40,
        transient_load_s: 0.35,
        ac_load_s: 0.02,
        matrix_sync_s: 0.0,
        transient_sync_s: 0.0,
        ac_sync_s: 0.0,
        matrix_reorder_s: 0.001,
        matrix_factor_s: 0.10,
        transient_factor_s: 0.09,
        ac_factor_s: 0.005,
        matrix_solve_s: 0.08,
        transient_solve_s: 0.07,
        ac_solve_s: 0.005,
        transient_trunc_s: 0.10,
        ..Accounting::default()
    }
}

fn external(wall_s: f64, transient_start_s: Option<f64>) -> External {
    External {
        wall_s,
        transient_start_s,
        control_section: false,
        ac_present: true,
        rows_before_transient: 1,
        rows_after_transient: 1,
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} != {b}");
}

#[test]
fn transient_phases_come_from_the_accounting_timers() {
    let phases = derive(&accounting(), &external(1.05, Some(0.13)));

    close(phases.parse, 0.03);
    close(phases.setup, 0.009);
    close(phases.load, 0.40);
    close(phases.sync, 0.0);
    close(phases.reorder, 0.001);
    close(phases.factor, 0.10);
    close(phases.solve, 0.08);
    close(phases.truncation, 0.10);
    close(phases.analysis_other, 0.11);
    close(phases.output.unwrap(), 0.17);
    close(phases.other, 0.05);
}

#[test]
fn transient_phases_partition_the_wall_time() {
    let phases = derive(&accounting(), &external(1.05, Some(0.13)));

    close(phases.sum(), 1.05);
    close(phases.coverage(1.05), 1.0 - 0.05 / 1.05);
    assert!(phases.notes.is_empty(), "{:?}", phases.notes);
}

#[test]
fn output_starts_after_the_transient_and_ac_jobs() {
    let phases = derive(&accounting(), &external(2.0, Some(0.08)));

    close(phases.output.unwrap(), 2.0 - 0.08 - 0.70 - 0.05);
    close(phases.other, 0.08 - 0.05 - 0.03);
}

#[test]
fn without_a_transient_marker_startup_and_output_stay_together_in_other() {
    let phases = derive(&accounting(), &external(1.05, None));

    assert!(phases.output.is_none());
    close(phases.other, 1.05 - 0.03 - 0.80);
    close(phases.sum(), 1.05);
    assert!(phases.notes.contains(&Note::NoTransientMarker));
    assert!(!phases.within_tolerance(1.05, 0.05));
}

#[test]
fn a_control_section_deck_does_not_use_the_transient_marker() {
    let mut ext = external(1.05, Some(0.13));
    ext.control_section = true;
    let phases = derive(&accounting(), &ext);

    assert!(phases.output.is_none());
    close(phases.other, 1.05 - 0.03 - 0.80);
    assert!(phases.notes.contains(&Note::ControlSection));
}

#[test]
fn coverage_is_the_share_of_wall_time_outside_other() {
    let phases = derive(&accounting(), &external(1.05, Some(0.13)));

    assert!(phases.within_tolerance(1.05, 0.05));
    assert!(!Phases::within_tolerance(
        &Phases {
            other: 0.06,
            ..phases.clone()
        },
        1.05,
        0.05
    ));
}

#[test]
fn a_negative_other_value_is_reported_not_hidden() {
    let phases = derive(&accounting(), &external(1.05, Some(0.05)));

    close(phases.other, 0.05 - 0.05 - 0.03);
    assert!(phases.notes.contains(&Note::NegativeOther));
    assert!(phases.coverage(1.05) <= 1.0);
}

#[test]
fn a_negative_setup_value_is_reported() {
    let mut acc = accounting();
    acc.total_analysis_s = 0.74;
    let phases = derive(&acc, &external(1.05, Some(0.13)));

    assert!(phases.setup < 0.0);
    assert!(phases.notes.contains(&Note::NegativeSetup));
}

#[test]
fn extra_analyses_around_the_transient_are_named() {
    let mut ext = external(1.05, Some(0.13));
    ext.rows_before_transient = 2;
    ext.rows_after_transient = 3;
    let phases = derive(&accounting(), &ext);

    assert!(phases.notes.contains(&Note::DcOpAnalysesBeforeTransient(1)));
    assert!(phases.notes.contains(&Note::AnalysesAfterTransient(2)));
    close(phases.sum(), 1.05);
}

#[test]
fn the_ac_analysis_counts_as_an_analysis_before_the_transient() {
    let mut ext = external(1.05, Some(0.13));
    ext.ac_present = false;
    ext.rows_before_transient = 0;
    let phases = derive(&accounting(), &ext);

    assert!(!phases
        .notes
        .iter()
        .any(|n| matches!(n, Note::DcOpAnalysesBeforeTransient(_))));
}

#[test]
fn output_below_the_marker_jitter_moves_into_other() {
    let phases = derive(&accounting(), &external(0.80, Some(0.13)));

    close(phases.output.unwrap(), 0.0);
    close(phases.other, 0.05 - 0.08);
    close(phases.sum(), 0.80);
    assert_eq!(phases.notes, vec![Note::NegativeOther]);
}

#[test]
fn an_ac_only_deck_has_no_transient_share() {
    let mut acc = accounting();
    acc.transient_analysis_s = 0.0;
    acc.transient_load_s = 0.0;
    acc.transient_factor_s = 0.0;
    acc.transient_solve_s = 0.0;
    acc.transient_trunc_s = 0.0;
    acc.matrix_load_s = 0.02;
    acc.matrix_factor_s = 0.005;
    acc.matrix_solve_s = 0.005;
    acc.total_analysis_s = 0.06;
    let mut ext = external(0.2, None);
    ext.rows_before_transient = 1;
    ext.rows_after_transient = 0;
    let phases = derive(&acc, &ext);

    close(phases.setup, 0.06 - 0.05 - 0.001);
    close(phases.analysis_other, 0.05 - (0.02 + 0.005 + 0.005));
    close(phases.sum(), 0.2);
}
