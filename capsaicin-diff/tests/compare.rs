//! Comparator tests: alignment, tolerance semantics and error reporting.

mod common;

use std::f64::consts::PI;

use capsaicin_diff::compare::{self, CompareError, CompareOptions, Tolerance, XScale};
use capsaicin_diff::raw;
use capsaicin_diff::Complex;
use common::{
    perturbed, perturbed_complex, plot, synthetic, synthetic_complex, values, SINGLE_PLOT_FIXTURES,
};

fn default_options() -> CompareOptions {
    CompareOptions::default()
}

fn result<'a>(c: &'a compare::Comparison, name: &str) -> &'a compare::SignalResult {
    c.signals
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no result for {name}"))
}

#[test]
fn every_fixture_compares_with_itself() {
    for (name, _, _) in SINGLE_PLOT_FIXTURES {
        let p = plot(name);
        let c =
            compare::compare(&p, &p, &default_options()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(c.passed(), "{name}");
        assert!(
            c.only_in_reference.is_empty() && c.only_in_actual.is_empty(),
            "{name}"
        );
        for s in &c.signals {
            assert_eq!(s.max_abs, 0.0, "{name}: {}", s.name);
            assert_eq!(s.max_rel, 0.0, "{name}: {}", s.name);
            assert_eq!(s.n_failed, 0, "{name}: {}", s.name);
            assert!(s.worst.is_none(), "{name}: {}", s.name);
        }
    }
}

#[test]
fn ac_compares_with_itself_on_a_logarithmic_axis() {
    let p = plot("ac.raw");
    let o = CompareOptions {
        xscale: XScale::Log,
        ..default_options()
    };
    let c = compare::compare(&p, &p, &o).unwrap();
    assert!(c.passed());
    assert_eq!(c.n_samples, p.n_points);
    let f = values(&p, "frequency");
    assert_eq!(c.range, (f[0].re, f[4].re));
}

#[test]
fn the_scale_is_reported_but_not_compared() {
    let p = plot("tran.raw");
    let c = compare::compare(&p, &p, &default_options()).unwrap();
    assert_eq!(c.x_name, "time");
    assert_eq!(c.n_samples, p.n_points);
    assert_eq!(c.range.0, 0.0);
    assert!((c.range.1 - 1.0e-5).abs() < 1e-18);
    let names: Vec<_> = c.signals.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["v(in)", "v(out)", "i(v1)"]);
}

#[test]
fn perturbed_transient_fails_and_names_the_signal() {
    let reference = plot("tran.raw");
    let path = perturbed("tran.raw", 2, 40, 1.0e-2);
    let actual = raw::read_file(&path).unwrap();
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    let failed: Vec<&str> = c.failed().map(|s| s.name.as_str()).collect();
    assert_eq!(failed, ["v(out)"]);
    assert!(result(&c, "v(in)").passed());
    assert!(result(&c, "i(v1)").passed());
    let out = result(&c, "v(out)");
    assert!((out.max_abs - 1.0e-2).abs() < 1e-12);
    assert_eq!(out.n_failed, 1, "one grid sample is off");
    let worst = out.worst.as_ref().unwrap();
    assert_eq!(worst.x, values(&reference, "time")[40].re);
    assert!((worst.abs - 1.0e-2).abs() < 1e-12);
    assert_eq!(
        worst.limit,
        1.0e-6 + 1.0e-3 * values(&reference, "v(out)")[40].magnitude()
    );
    assert_eq!(out.tol, Tolerance::new(1.0e-6, 1.0e-3));
}

#[test]
fn perturbing_the_imaginary_part_fails_the_complex_signal() {
    let reference = plot("ac.raw");
    let path = perturbed_complex("ac.raw", 2, 3, 0.0, 1.0e-2);
    let actual = raw::read_file(&path).unwrap();
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    let failed: Vec<&str> = c.failed().map(|s| s.name.as_str()).collect();
    assert_eq!(failed, ["v(out)"]);
    assert!((result(&c, "v(out)").max_abs - 1.0e-2).abs() < 1e-12);
}

#[test]
fn tolerance_pair_has_the_error_implied_by_reltol() {
    // The default and the tightened run of one deck differ by an error that
    // stays below the looser run's reltol and above a tenth of it.
    let tight = plot("diode_dc_reltol_1e-9.raw");
    for (loose, reltol) in [
        ("diode_dc.raw", 1.0e-3),
        ("diode_dc_reltol_1e-5.raw", 1.0e-5),
    ] {
        let loose_plot = plot(loose);
        let c = compare::compare(&tight, &loose_plot, &default_options()).unwrap();
        let out = result(&c, "v(out)");
        assert!(out.max_rel < reltol, "{loose}: max_rel {}", out.max_rel);
        assert!(
            out.max_rel > reltol / 10.0,
            "{loose}: max_rel {}",
            out.max_rel
        );
        assert!(out.max_abs > 0.0, "{loose}: the runs differ");
        assert_eq!(c.n_samples, 21, "{loose}: both sweeps share one grid");
        let at_reltol = CompareOptions {
            default: Tolerance::new(1.0e-12, reltol),
            ..default_options()
        };
        assert!(
            compare::compare(&tight, &loose_plot, &at_reltol)
                .unwrap()
                .passed(),
            "{loose} at rtol {reltol}"
        );
        let below = CompareOptions {
            default: Tolerance::new(1.0e-12, reltol / 10.0),
            ..default_options()
        };
        assert!(
            !compare::compare(&tight, &loose_plot, &below)
                .unwrap()
                .passed(),
            "{loose} at rtol {}",
            reltol / 10.0
        );
    }
    // Tightening by two decades shrinks the error by more than a decade.
    let default = compare::compare(&tight, &plot("diode_dc.raw"), &default_options()).unwrap();
    let mid = compare::compare(
        &tight,
        &plot("diode_dc_reltol_1e-5.raw"),
        &default_options(),
    )
    .unwrap();
    assert!(result(&default, "v(out)").max_rel > 10.0 * result(&mid, "v(out)").max_rel);
}

#[test]
fn transient_runs_on_different_grids_agree_within_interpolation_error() {
    // Default and tightened reltol make ngspice choose different time steps
    // (209 against 266 points), so the runs meet on the union of both grids.
    // Where the grids differ, a straight line between two samples misses by
    // the chord error of the coarser grid, which bounds the disagreement more
    // than the solver tolerance does. Early in the run, where the output is
    // still below a millivolt, that miss is a tenth of the signal; relative
    // to full scale the runs agree to within 0.2 %, and not to within 0.01 %.
    let reference = plot("sine_tran.raw");
    let actual = plot("sine_tran_reltol_1e-6.raw");
    assert_ne!(
        reference.n_points, actual.n_points,
        "the runs chose different steps"
    );
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert_eq!(c.range.0, 0.0);
    assert!(
        c.n_samples > reference.n_points && c.n_samples <= reference.n_points + actual.n_points
    );
    for s in &c.signals {
        let full_scale = values(&reference, &s.name)
            .iter()
            .map(|v| v.magnitude())
            .fold(0.0, f64::max);
        assert!(
            s.max_abs > 0.0 && s.max_abs <= 2.0e-3 * full_scale,
            "{}: max_abs {} against full scale {full_scale}",
            s.name,
            s.max_abs
        );
    }
    assert!(
        result(&c, "v(out)").max_rel > 0.1,
        "the relative miss early in the run"
    );
    let within = CompareOptions {
        default: Tolerance::new(2.0e-3, 0.0),
        ..default_options()
    };
    assert!(compare::compare(&reference, &actual, &within)
        .unwrap()
        .passed());
    let tighter = CompareOptions {
        default: Tolerance::new(1.0e-4, 0.0),
        ..default_options()
    };
    assert!(!compare::compare(&reference, &actual, &tighter)
        .unwrap()
        .passed());
}

#[test]
fn descending_and_ascending_sweeps_compare_equal() {
    let up = plot("dc.raw");
    let down = plot("dc_descending.raw");
    let c = compare::compare(&up, &down, &default_options()).unwrap();
    assert!(c.passed());
    assert_eq!(c.range, (0.0, 5.0));
    assert_eq!(c.n_samples, 6);
    assert!(c.signals.iter().all(|s| s.max_abs == 0.0));
}

#[test]
fn linear_signals_align_exactly_across_different_grids() {
    let x: Vec<f64> = (0..=10).map(|i| 2.0 * i as f64).collect();
    let fine: Vec<f64> = (0..=40).map(|i| 0.5 * i as f64).collect();
    let line = |x: &[f64]| x.iter().map(|v| 3.0 * v + 1.0).collect();
    let reference = synthetic("coarse", &x, &[("line", line(&x))]);
    let actual = synthetic("fine", &fine, &[("line", line(&fine))]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(c.passed());
    assert_eq!(result(&c, "line").max_abs, 0.0);
    assert_eq!(c.n_samples, 41, "the union of both grids");
}

#[test]
fn curvature_on_a_coarse_grid_shows_as_error() {
    let coarse: Vec<f64> = (0..=10).map(|i| i as f64).collect();
    let fine: Vec<f64> = (0..=100).map(|i| i as f64 / 10.0).collect();
    let square = |x: &[f64]| x.iter().map(|v| v * v).collect();
    let reference = synthetic("coarse", &coarse, &[("sq", square(&coarse))]);
    let actual = synthetic("fine", &fine, &[("sq", square(&fine))]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    let sq = result(&c, "sq");
    // Linear interpolation of x^2 across a unit step misses by at most 1/4.
    assert!((sq.max_abs - 0.25).abs() < 1e-9, "max_abs {}", sq.max_abs);
    // Every half-integer misses by the same 0.25, and the smallest reference
    // magnitude has the tightest limit: that sample exceeds by the largest
    // factor and is reported as the worst.
    assert_eq!(sq.worst.as_ref().unwrap().x, 0.1);
    let relaxed = CompareOptions {
        default: Tolerance::new(0.3, 0.0),
        ..default_options()
    };
    assert!(compare::compare(&reference, &actual, &relaxed)
        .unwrap()
        .passed());
}

#[test]
fn overlap_is_the_intersection_of_both_ranges() {
    let a: Vec<f64> = (0..=10).map(|i| i as f64).collect();
    let b: Vec<f64> = (4..=16).map(|i| i as f64 / 2.0).collect();
    let reference = synthetic("a", &a, &[("s", a.clone())]);
    let actual = synthetic("b", &b, &[("s", b.clone())]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert_eq!(c.range, (2.0, 8.0));
    let mut expected: Vec<f64> = a
        .iter()
        .chain(&b)
        .copied()
        .filter(|x| (2.0..=8.0).contains(x))
        .collect();
    expected.sort_by(f64::total_cmp);
    expected.dedup();
    assert_eq!(
        c.n_samples,
        expected.len(),
        "the union of both grids on the overlap"
    );
    assert!(c.passed(), "the identity agrees with itself on the overlap");
}

#[test]
fn no_overlap_is_an_error() {
    let a: Vec<f64> = (0..=10).map(|i| i as f64).collect();
    let b: Vec<f64> = (11..=20).map(|i| i as f64).collect();
    let reference = synthetic("a", &a, &[("s", a.clone())]);
    let actual = synthetic("b", &b, &[("s", b.clone())]);
    assert!(matches!(
        compare::compare(&reference, &actual, &default_options()),
        Err(CompareError::NoOverlap { .. })
    ));
}

#[test]
fn single_point_plots_compare_without_alignment() {
    let p = plot("op.raw");
    let c = compare::compare(&p, &p, &default_options()).unwrap();
    assert!(c.passed());
    assert_eq!(c.n_samples, 1);
    assert_eq!(c.range, (5.0, 5.0));
    // With one point the first variable is a signal like any other: a
    // 0.1 V shift of it fails, when the default tolerance allows 5 mV.
    let names: Vec<_> = c.signals.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["v(in)", "v(out)", "i(v1)"]);
    let path = perturbed("op.raw", 0, 0, 0.1);
    let actual = raw::read_file(&path).unwrap();
    let c = compare::compare(&p, &actual, &default_options()).unwrap();
    let failed: Vec<&str> = c.failed().map(|s| s.name.as_str()).collect();
    assert_eq!(failed, ["v(in)"]);
}

#[test]
fn single_point_against_many_points_is_an_error() {
    let one = [1.0];
    let many = [0.0, 1.0, 2.0];
    let reference = synthetic("one", &one, &[("s", one.to_vec())]);
    let actual = synthetic("many", &many, &[("s", many.to_vec())]);
    assert!(matches!(
        compare::compare(&reference, &actual, &default_options()),
        Err(CompareError::CannotAlign {
            reference_points: 1,
            actual_points: 3
        })
    ));
    assert!(matches!(
        compare::compare(&actual, &reference, &default_options()),
        Err(CompareError::CannotAlign {
            reference_points: 3,
            actual_points: 1
        })
    ));
}

#[test]
fn absolute_tolerance_lets_a_zero_crossing_pass() {
    let x: Vec<f64> = (0..=10).map(|i| i as f64 - 5.0).collect();
    let reference = synthetic("ref", &x, &[("s", x.clone())]);
    let shifted: Vec<f64> = x.iter().map(|v| v + 1.0e-4).collect();
    let actual = synthetic("act", &x, &[("s", shifted)]);
    let with_floor = CompareOptions {
        default: Tolerance::new(1.0e-3, 1.0e-3),
        ..default_options()
    };
    let c = compare::compare(&reference, &actual, &with_floor).unwrap();
    assert!(
        c.passed(),
        "the floor covers the shift where the signal is zero"
    );
    assert_eq!(
        result(&c, "s").max_rel,
        f64::INFINITY,
        "relative error at the zero crossing"
    );
    let without_floor = CompareOptions {
        default: Tolerance::new(1.0e-6, 1.0e-3),
        ..default_options()
    };
    let c = compare::compare(&reference, &actual, &without_floor).unwrap();
    assert!(!c.passed());
    assert_eq!(result(&c, "s").n_failed, 1, "only the zero sample fails");
    assert_eq!(result(&c, "s").worst.as_ref().unwrap().x, 0.0);
}

#[test]
fn per_signal_tolerance_overrides_the_default() {
    let reference = plot("tran.raw");
    let actual = raw::read_file(perturbed("tran.raw", 2, 40, 1.0e-2)).unwrap();
    let o = CompareOptions {
        per_signal: vec![("v(out)".to_string(), Tolerance::new(1.0, 1.0))],
        ..default_options()
    };
    let c = compare::compare(&reference, &actual, &o).unwrap();
    assert!(c.passed());
    assert_eq!(result(&c, "v(out)").tol, Tolerance::new(1.0, 1.0));
    assert_eq!(result(&c, "v(in)").tol, Tolerance::new(1.0e-6, 1.0e-3));
    // The override is per signal: the same shift elsewhere still fails.
    let actual = raw::read_file(perturbed("tran.raw", 1, 40, 1.0e-2)).unwrap();
    let c = compare::compare(&reference, &actual, &o).unwrap();
    let failed: Vec<&str> = c.failed().map(|s| s.name.as_str()).collect();
    assert_eq!(failed, ["v(in)"]);
}

#[test]
fn unmatched_signals_fail_and_are_listed() {
    let x: Vec<f64> = (0..=4).map(|i| i as f64).collect();
    let reference = synthetic("ref", &x, &[("a", x.clone()), ("ref_only", x.clone())]);
    let actual = synthetic("act", &x, &[("a", x.clone()), ("act_only", x.clone())]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    assert_eq!(c.only_in_reference, ["ref_only"]);
    assert_eq!(c.only_in_actual, ["act_only"]);
    assert!(
        c.signals.iter().all(|s| s.passed()),
        "the common signal matches"
    );
}

#[test]
fn signals_option_restricts_the_comparison() {
    let x: Vec<f64> = (0..=4).map(|i| i as f64).collect();
    let reference = synthetic("ref", &x, &[("a", x.clone()), ("ref_only", x.clone())]);
    let actual = synthetic("act", &x, &[("a", x.clone()), ("act_only", x.clone())]);
    let o = CompareOptions {
        signals: Some(vec!["a".to_string()]),
        ..default_options()
    };
    let c = compare::compare(&reference, &actual, &o).unwrap();
    assert!(c.passed());
    assert_eq!(c.signals.len(), 1);
    assert!(c.only_in_reference.is_empty() && c.only_in_actual.is_empty());
    let o = CompareOptions {
        signals: Some(vec!["a".to_string(), "missing".to_string()]),
        ..default_options()
    };
    assert!(matches!(
        compare::compare(&reference, &actual, &o),
        Err(CompareError::MissingSignal { name, .. }) if name == "missing"
    ));
}

#[test]
fn kind_mismatch_is_an_error() {
    let x: Vec<f64> = (0..4).map(|i| i as f64).collect();
    let reference = synthetic("ref", &x, &[("s", x.clone())]);
    let actual = synthetic_complex(
        "act",
        &x,
        &[("s", x.iter().map(|v| Complex::new(*v, 0.0)).collect())],
    );
    assert!(matches!(
        compare::compare(&reference, &actual, &default_options()),
        Err(CompareError::KindMismatch { name, .. }) if name == "s"
    ));
}

#[test]
fn scale_name_mismatch_is_an_error() {
    let tran = plot("tran.raw");
    let ac = plot("ac.raw");
    assert!(matches!(
        compare::compare(&tran, &ac, &default_options()),
        Err(CompareError::ScaleMismatch { reference, actual })
            if reference == "time" && actual == "frequency"
    ));
}

#[test]
fn x_option_selects_another_variable() {
    let up = plot("dc.raw");
    let down = plot("dc_descending.raw");
    let o = CompareOptions {
        x: Some("v(out)".to_string()),
        ..default_options()
    };
    let c = compare::compare(&up, &down, &o).unwrap();
    assert_eq!(c.x_name, "v(out)");
    assert!(c.passed());
    let names: Vec<_> = c.signals.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["v(v-sweep)", "v(in)", "i(v1)"]);
    let o = CompareOptions {
        x: Some("absent".to_string()),
        ..default_options()
    };
    assert!(matches!(
        compare::compare(&up, &down, &o),
        Err(CompareError::MissingSignal { name, .. }) if name == "absent"
    ));
}

#[test]
fn non_monotonic_scale_is_an_error() {
    let x = [0.0, 1.0, 0.5, 2.0];
    let reference = synthetic("ref", &x, &[("s", x.to_vec())]);
    let actual = synthetic("act", &x, &[("s", x.to_vec())]);
    assert!(matches!(
        compare::compare(&reference, &actual, &default_options()),
        Err(CompareError::InvalidScale { .. })
    ));
    let dup = [0.0, 1.0, 1.0, 2.0];
    let reference = synthetic("ref", &dup, &[("s", dup.to_vec())]);
    assert!(matches!(
        compare::compare(&reference, &reference, &default_options()),
        Err(CompareError::InvalidScale { .. })
    ));
}

#[test]
fn non_finite_scale_is_an_error() {
    let x = [0.0, f64::NAN, 2.0];
    let reference = synthetic("ref", &x, &[("s", x.to_vec())]);
    assert!(matches!(
        compare::compare(&reference, &reference, &default_options()),
        Err(CompareError::InvalidScale { .. })
    ));
}

#[test]
fn logarithmic_axis_requires_positive_x() {
    let x = [-2.0, -1.0, 1.0, 2.0];
    let reference = synthetic("ref", &x, &[("s", x.to_vec())]);
    let o = CompareOptions {
        xscale: XScale::Log,
        ..default_options()
    };
    assert!(matches!(
        compare::compare(&reference, &reference, &o),
        Err(CompareError::InvalidScale { .. })
    ));
}

#[test]
fn logarithmic_axis_interpolates_in_log_x() {
    // A signal that is linear in ln x is interpolated exactly on a
    // logarithmic axis, whatever the grid density, but not on a linear one.
    let coarse: Vec<f64> = (0..=5).map(|i| 10f64.powf(i as f64)).collect();
    let fine: Vec<f64> = (0..=15).map(|i| 10f64.powf(i as f64 / 3.0)).collect();
    let law = |x: &[f64]| x.iter().map(|v| 2.0 + 3.0 * v.ln()).collect();
    let reference = synthetic("coarse", &coarse, &[("p", law(&coarse))]);
    let actual = synthetic("fine", &fine, &[("p", law(&fine))]);
    let log = CompareOptions {
        xscale: XScale::Log,
        ..default_options()
    };
    let c = compare::compare(&reference, &actual, &log).unwrap();
    assert!(c.passed());
    assert!(result(&c, "p").max_abs < 1e-12);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    assert!(result(&c, "p").max_abs > 1.0);
}

#[test]
fn negative_tolerance_is_an_error() {
    let p = plot("op.raw");
    let o = CompareOptions {
        default: Tolerance::new(-1.0, 1.0e-3),
        ..default_options()
    };
    assert!(matches!(
        compare::compare(&p, &p, &o),
        Err(CompareError::BadTolerance { .. })
    ));
}

#[test]
fn nan_in_the_actual_fails_the_signal() {
    let x: Vec<f64> = (0..=4).map(|i| i as f64).collect();
    let reference = synthetic("ref", &x, &[("s", x.clone())]);
    let mut bad = x.clone();
    bad[2] = f64::NAN;
    let actual = synthetic("act", &x, &[("s", bad)]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    assert!(!c.passed());
    let s = result(&c, "s");
    assert_eq!(s.n_failed, 1);
    assert!(s.max_abs.is_nan());
    assert_eq!(s.worst.as_ref().unwrap().x, 2.0);
}

#[test]
fn a_sine_compared_across_grids_stays_within_its_interpolation_error() {
    // Sample the same sine on two grids; the finer one is the reference, and
    // the coarser one is interpolated onto the union. The miss is bounded by
    // the chord error of the coarser grid, h^2 * max|y''| / 8.
    let f = 1.0e3;
    let coarse: Vec<f64> = (0..=100).map(|i| i as f64 * 2.0e-6).collect();
    let fine: Vec<f64> = (0..=2000).map(|i| i as f64 * 1.0e-7).collect();
    let sine = |x: &[f64]| x.iter().map(|t| (2.0 * PI * f * t).sin()).collect();
    let reference = synthetic("fine", &fine, &[("s", sine(&fine))]);
    let actual = synthetic("coarse", &coarse, &[("s", sine(&coarse))]);
    let c = compare::compare(&reference, &actual, &default_options()).unwrap();
    let s = result(&c, "s");
    let bound = (2.0e-6f64).powi(2) * (2.0 * PI * f).powi(2) / 8.0;
    assert!(
        s.max_abs > 0.0 && s.max_abs <= bound,
        "max_abs {} bound {bound}",
        s.max_abs
    );
    assert!(
        c.passed(),
        "the chord error sits well inside the default tolerance"
    );
    let exact = CompareOptions {
        default: Tolerance::new(1.0e-9, 1.0e-9),
        ..default_options()
    };
    assert!(!compare::compare(&reference, &actual, &exact)
        .unwrap()
        .passed());
}
