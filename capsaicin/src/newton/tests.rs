//! The parts of the Newton iteration that are pure arithmetic: the voltage
//! limiters, the convergence tolerance and the schedules of the stepping
//! aids. Every value below was worked out by hand before the code ran.

use std::sync::Arc;

use crate::mna::{Matrix, Pattern};

use super::block::Limiter;
use super::limiting::{critical_voltage, fet, junction, thermal_voltage};
use super::schedule::{GminSchedule, SourceSchedule};
use super::solver::{DenseLu, LinearSolver, Singular};
use super::tolerance::within;

const VT: f64 = 0.025;

/// `a` is `b` to twelve digits.
fn near(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 1e-12
}

#[test]
fn thermal_voltage_at_room_temperature() {
    // k T / q at 300.15 K with k = 1.380649e-23 J/K and q = 1.602176634e-19 C.
    assert!((thermal_voltage(300.15) - 0.0258649258).abs() < 5e-11);
}

#[test]
fn critical_voltage_is_where_the_exponential_carries_vt_over_root_two() {
    let vt = thermal_voltage(300.15);
    let saturation = 1e-14;
    let vcrit = critical_voltage(vt, saturation);
    // 0.73029 V for a junction of 1e-14 A, worked out by hand.
    assert!((vcrit - 0.73029).abs() < 1e-5, "{vcrit}");
    // At the critical voltage the ideal exponential carries v_t / sqrt(2).
    let carried = saturation * (vcrit / vt).exp();
    assert!((carried - vt / 2f64.sqrt()).abs() < 1e-15);
    // A larger saturation current lowers it; a larger v_t raises it.
    assert!(critical_voltage(vt, 1e-12) < vcrit);
    assert!(critical_voltage(2.0 * vt, saturation) > vcrit);
}

#[test]
fn a_junction_within_two_thermal_voltages_is_not_limited() {
    let (vt, vcrit) = (VT, 0.73);
    assert_eq!(junction(0.75, 0.71, vt, vcrit), 0.75);
    // Just over two thermal voltages the step is limited.
    let limited = junction(0.75, 0.695, vt, vcrit);
    assert!(
        (limited - (0.695 + 0.025 * 3.2f64.ln())).abs() < 1e-15,
        "{limited}"
    );
    // A step that stays below the critical voltage is accepted however
    // large it is.
    assert_eq!(junction(0.70, 0.10, vt, vcrit), 0.70);
    assert_eq!(junction(0.73, 0.0, vt, vcrit), 0.73);
}

#[test]
fn a_falling_junction_voltage_is_never_limited() {
    let (vt, vcrit) = (VT, 0.73);
    assert_eq!(junction(0.80, 0.95, vt, vcrit), 0.80);
    assert_eq!(junction(-0.5, 0.90, vt, vcrit), -0.5);
    assert_eq!(junction(-20.0, 0.10, vt, vcrit), -20.0);
}

#[test]
fn a_rising_junction_voltage_takes_the_logarithmic_step() {
    let (vt, vcrit) = (VT, 0.73);
    // From zero: v_t ln(1 + 5 / v_t) = 0.025 ln 201.
    let from_zero = junction(5.0, 0.0, vt, vcrit);
    assert!(
        (from_zero - 0.025 * 201f64.ln()).abs() < 1e-15,
        "{from_zero}"
    );
    // From reverse bias the reference is zero, not the old voltage.
    assert_eq!(junction(5.0, -0.2, vt, vcrit), from_zero);
    // From forward bias: 0.534 + 0.025 ln(1 + 3.276 / 0.025).
    let from_forward = junction(3.81, 0.534, vt, vcrit);
    assert!(
        (from_forward - (0.534 + 0.025 * (1.0 + 3.276 / 0.025f64).ln())).abs() < 1e-15,
        "{from_forward}"
    );
    // The limited voltage lies between the old and the new one.
    assert!(from_forward > 0.534 && from_forward < 3.81);
}

#[test]
fn the_logarithmic_step_is_where_the_exponential_carries_the_implied_current() {
    // The tangent at v_old predicts the current i(v_old) (1 + (v_new - v_old) / v_t)
    // at v_new. The limited voltage is where the exponential itself carries
    // that current.
    let vt = 0.025865;
    let saturation = 1e-14;
    let vcrit = critical_voltage(vt, saturation);
    let cases = [
        (0.0, 5.0),
        (0.1, 1.0),
        (0.3, 1.0),
        (0.5, 1.0),
        (0.6, 1.0),
        (0.7, 0.8),
        (0.7, 1.0),
        (0.7, 5.0),
        (0.7, 100.0),
    ];
    for (old, new) in cases {
        {
            let limited = junction(new, old, vt, vcrit);
            assert!(limited < new, "old {old}, new {new}: not limited");
            let implied = saturation * (old / vt).exp() * (1.0 + (new - old) / vt);
            let carried = saturation * (limited / vt).exp();
            let error = (carried - implied).abs() / implied.abs();
            assert!(
                error < 1e-12,
                "old {old}, new {new}: relative error {error}"
            );
        }
    }
}

#[test]
fn a_huge_junction_step_stays_finite() {
    let limited = junction(1e300, 0.0, VT, 0.73);
    assert!(limited.is_finite());
    assert!(
        (limited - 0.025 * (4.0e301f64).ln()).abs() < 1e-12,
        "{limited}"
    );
}

#[test]
fn only_junctions_that_rewrite_one_terminal_are_limited_together() {
    let on_drain = Limiter::junction(3, 0, vec![0.026], vec![0.73]);
    let on_source = Limiter::junction(3, 2, vec![0.026], vec![0.73]);
    let source_from_drain = Limiter::junction(2, 0, vec![0.026], vec![0.73]);
    let fet = Limiter::fet(3, 2, vec![0.0]);
    assert!(on_drain.limited_with(&on_source));
    assert!(on_source.limited_with(&on_drain));
    // The same two terminals with the source as the positive one rewrite
    // another terminal.
    assert!(!on_drain.limited_with(&source_from_drain));
    // A FET's bound is two-sided, so no FET limiter is limited with another.
    assert!(!fet.limited_with(&Limiter::fet(3, 0, vec![0.0])));
    assert!(!on_drain.limited_with(&fet));
}

#[test]
fn a_fet_voltage_within_its_bound_is_not_limited() {
    // v_old = 3 V on a 1 V threshold: overdrive 2 V, bound 2 * 2 + 2 = 6 V.
    assert_eq!(fet(5.0, 3.0, 1.0), 5.0);
    assert_eq!(fet(8.9, 3.0, 1.0), 8.9);
    assert_eq!(fet(1.5, 3.0, 1.0), 1.5);
    // Off by 0.5 V: overdrive 0.5 V, bound 3 V.
    assert_eq!(fet(-2.4, 0.5, 1.0), -2.4);
    assert_eq!(fet(0.99, 0.5, 1.0), 0.99);
}

#[test]
fn a_fet_voltage_is_clamped_to_its_bound_within_one_region() {
    assert_eq!(fet(9.5, 3.0, 1.0), 9.0);
    assert_eq!(fet(-3.5, 0.5, 1.0), -2.5);
}

#[test]
fn a_fet_voltage_crossing_the_reference_takes_the_smaller_bound() {
    // Turning on from 0.5 V: overdrive 0.5 V, the crossing bound is 0.5 + 2 = 2.5 V.
    assert_eq!(fet(3.0, 0.5, 1.0), 3.0);
    assert_eq!(fet(3.5, 0.5, 1.0), 3.0);
    // Turning off from 4 V: overdrive 3 V, the crossing bound is 5 V.
    assert_eq!(fet(-1.5, 4.0, 1.0), -1.0);
    assert_eq!(fet(2.0, 4.0, 1.0), 2.0);
    // At the reference itself both bounds are 2 V.
    assert_eq!(fet(3.5, 1.0, 1.0), 3.0);
    assert_eq!(fet(-1.5, 1.0, 1.0), -1.0);
}

#[test]
fn a_drain_source_voltage_is_bounded_about_zero() {
    // v_ds with reference 0, on by 0.5 V: 2 * 0.5 + 2 = 3 V.
    assert_eq!(fet(2.9, 0.5, 0.0), 2.9);
    assert_eq!(fet(3.6, 0.5, 0.0), 3.5);
    // Reversed by 3 V and staying there: 2 * 3 + 2 = 8 V.
    assert_eq!(fet(-4.0, -3.0, 0.0), -4.0);
    assert_eq!(fet(-11.5, -3.0, 0.0), -11.0);
    // Crossing zero: the smaller bound, 3 + 2 = 5 V.
    assert_eq!(fet(1.9, -3.0, 0.0), 1.9);
    assert_eq!(fet(2.5, -3.0, 0.0), 2.0);
}

#[test]
fn a_tolerance_is_relative_to_the_larger_magnitude_plus_an_absolute_floor() {
    assert!(within(1.001, 1.0, 1e-3, 0.0));
    assert!(!within(1.002, 1.0, 1e-3, 0.0));
    assert!(within(5e-7, 0.0, 1e-3, 1e-6));
    assert!(!within(2e-6, 0.0, 1e-3, 1e-6));
    // The larger magnitude of the two sets the scale, and only magnitudes
    // enter: the same step passes at 2 V that fails at 1 V.
    assert!(within(2.002, 2.0, 1e-3, 0.0));
    assert!(!within(1.002, 0.998, 1e-3, 0.0));
    assert!(within(-1.001, -1.0, 1e-3, 0.0));
    // A value that is not a number never passes.
    assert!(!within(f64::NAN, 0.0, 1e-3, 1e-6));
    assert!(!within(f64::INFINITY, f64::INFINITY, 1e-3, 1e-6));
    for infinite in [f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!within(infinite, 1.0, 1e-3, 1e-12));
        assert!(!within(1.0, infinite, 1e-3, 1e-12));
    }
    assert!(!within(1.0, 0.0, f64::INFINITY, 0.0));
    assert!(!within(1.0, 0.0, 0.0, f64::INFINITY));
}

#[test]
fn large_gmin_schedules_make_finite_progress() {
    let mut schedule = GminSchedule::new(1e-12, 310);
    assert!(near(schedule.next().unwrap(), 1e298));
    for _ in 0..310 {
        let before = schedule.next().unwrap();
        schedule.advance();
        assert!(schedule.next().unwrap() < before);
    }
    assert_eq!(schedule.next(), Some(1e-12));
    schedule.advance();
    assert_eq!(schedule.next(), None);
    assert_eq!(GminSchedule::new(1.0, usize::MAX).next(), None);
}

#[test]
fn a_small_gmin_reduction_still_advances_at_subnormal_precision() {
    let smallest = f64::from_bits(1);
    let mut schedule = GminSchedule::new(smallest, 1);
    schedule.advance();
    for _ in 0..8 {
        assert!(schedule.retreat());
    }
    for bits in (1..10).rev() {
        assert_eq!(schedule.next(), Some(f64::from_bits(bits)));
        schedule.advance();
    }
    assert_eq!(schedule.next(), None);
}

#[test]
fn gmin_stepping_starts_decades_above_the_final_gmin() {
    let mut schedule = GminSchedule::new(1e-12, 3);
    let mut tried = Vec::new();
    while let Some(gmin) = schedule.next() {
        tried.push(gmin);
        schedule.advance();
    }
    let expected = [1e-9, 1e-10, 1e-11, 1e-12];
    for (got, want) in tried.iter().zip(expected) {
        assert!((got / want - 1.0).abs() < 1e-12, "{tried:?}");
    }
    assert_eq!(tried.len(), expected.len());
    assert_eq!(schedule.steps(), 3);
}

#[test]
fn a_failed_gmin_step_reduces_the_factor() {
    let mut schedule = GminSchedule::new(1e-12, 3);
    assert!(near(schedule.next().unwrap(), 1e-9));
    schedule.advance();
    assert!(near(schedule.next().unwrap(), 1e-10));
    // The step to 1e-10 fails: the factor becomes sqrt(10), and the retry
    // is 1e-9 / sqrt(10).
    assert!(schedule.retreat());
    let retry = schedule.next().unwrap();
    assert!(near(retry, 1e-9 / 10f64.sqrt()), "{retry}");
    schedule.advance();
    // The next step keeps the reduced factor: 1e-9 / 10.
    assert!(near(schedule.next().unwrap(), 1e-10));
}

#[test]
fn gmin_stepping_gives_up_when_the_factor_reaches_one() {
    let mut schedule = GminSchedule::new(1e-12, 1);
    schedule.next();
    schedule.advance();
    let mut retreats = 0;
    while schedule.retreat() {
        retreats += 1;
    }
    // 10 -> 3.16 -> 1.78 -> 1.33 -> 1.15 -> 1.07 -> 1.037 -> 1.018 ->
    // 1.009 -> 1.0045 -> 1.0022 -> 1.0011; the next, 1.00056, is too
    // close to one.
    assert_eq!(retreats, 11);
}

#[test]
fn a_failed_first_gmin_solve_cannot_retreat() {
    let mut schedule = GminSchedule::new(1e-12, 3);
    assert!(near(schedule.next().unwrap(), 1e-9));
    assert!(!schedule.retreat());
}

#[test]
fn source_stepping_ramps_from_zero_to_one() {
    let mut schedule = SourceSchedule::new(4);
    let mut tried = Vec::new();
    while let Some(alpha) = schedule.next() {
        tried.push(alpha);
        schedule.advance();
    }
    assert_eq!(tried, [0.0, 0.25, 0.5, 0.75, 1.0]);
}

#[test]
fn a_failed_source_step_halves_the_raise() {
    let mut schedule = SourceSchedule::new(4);
    assert_eq!(schedule.next(), Some(0.0));
    schedule.advance();
    assert_eq!(schedule.next(), Some(0.25));
    schedule.advance();
    assert_eq!(schedule.next(), Some(0.5));
    // The step to 0.5 fails twice: 0.375, then 0.3125.
    assert!(schedule.retreat());
    assert_eq!(schedule.next(), Some(0.375));
    assert!(schedule.retreat());
    assert_eq!(schedule.next(), Some(0.3125));
    schedule.advance();
    // The raise stays at its reduced value.
    assert_eq!(schedule.next(), Some(0.375));
}

#[test]
fn source_stepping_gives_up_when_the_raise_is_too_small() {
    let mut schedule = SourceSchedule::new(1);
    schedule.next();
    schedule.advance();
    let mut retreats = 0;
    while schedule.retreat() {
        retreats += 1;
    }
    // 1 -> 0.5 -> ... -> 1.9e-6: nineteen halvings; the twentieth would
    // fall below the floor.
    assert_eq!(retreats, 19);
}

#[test]
fn a_zero_step_source_schedule_is_invalid_and_cannot_retreat() {
    let mut schedule = SourceSchedule::new(0);
    assert!(!schedule.is_valid());
    schedule.advance();
    assert!(!schedule.retreat());
    assert!(SourceSchedule::new(1).is_valid());
}

#[test]
fn a_failed_first_source_step_cannot_retreat() {
    let mut schedule = SourceSchedule::new(4);
    assert_eq!(schedule.next(), Some(0.0));
    assert!(!schedule.retreat());
}

#[test]
fn a_dense_solve_does_not_depend_on_the_one_before() {
    let pattern = Arc::new(Pattern::from_entries(2, [(0, 0), (0, 1), (1, 0), (1, 1)]));
    let mut system = Matrix::<f64>::zeros(Arc::clone(&pattern));
    let mut solver = DenseLu::new(2);
    let mut out = [0.0, 0.0];
    let slot = |row: usize, col: usize| pattern.slot(row as u32, col as u32).unwrap();

    // [[0, 1], [1, 0]] x = [3, 7] needs a row swap: x = [7, 3].
    system.clear();
    system.add(slot(0, 1), 1.0);
    system.add(slot(1, 0), 1.0);
    system.add_rhs(0, 3.0);
    system.add_rhs(1, 7.0);
    solver.solve(&system, &[3.0, 7.0], &mut out).unwrap();
    assert_eq!(out, [7.0, 3.0]);

    // [[2, 0], [0, 4]] x = [2, 8] needs none: x = [1, 2].
    system.clear();
    system.add(slot(0, 0), 2.0);
    system.add(slot(1, 1), 4.0);
    solver.solve(&system, &[2.0, 8.0], &mut out).unwrap();
    assert_eq!(out, [1.0, 2.0]);

    // The permuted system again.
    system.clear();
    system.add(slot(0, 1), 1.0);
    system.add(slot(1, 0), 1.0);
    solver.solve(&system, &[-1.0, 4.0], &mut out).unwrap();
    assert_eq!(out, [4.0, -1.0]);
}

#[test]
fn a_dense_solve_solves_a_pivoted_three_by_three() {
    // [[0, 0, 1], [0, 2, 1], [3, 1, 2]] x = [6, 4, 5]: x_3 = 6,
    // 2 x_2 = 4 - 6 and 3 x_1 = 5 + 1 - 12, so x = [-2, -1, 6].
    let entries = (0..3).flat_map(|r| (0..3).map(move |c| (r, c)));
    let pattern = Arc::new(Pattern::from_entries(3, entries));
    let mut system = Matrix::<f64>::zeros(Arc::clone(&pattern));
    for (row, values) in [[0.0, 0.0, 1.0], [0.0, 2.0, 1.0], [3.0, 1.0, 2.0]]
        .iter()
        .enumerate()
    {
        for (col, value) in values.iter().enumerate() {
            system.add(pattern.slot(row as u32, col as u32).unwrap(), *value);
        }
    }
    let mut out = [0.0; 3];
    DenseLu::new(3)
        .solve(&system, &[6.0, 4.0, 5.0], &mut out)
        .unwrap();
    for (got, want) in out.iter().zip([-2.0, -1.0, 6.0]) {
        assert!((got - want).abs() < 1e-14, "{out:?}");
    }
}

#[test]
fn a_dense_solve_reports_a_singular_column() {
    let pattern = Arc::new(Pattern::from_entries(
        3,
        (0..3).flat_map(|r| (0..3).map(move |c| (r, c))),
    ));
    let mut system = Matrix::<f64>::zeros(Arc::clone(&pattern));
    for (row, value) in [3.0, 4.0, 0.0].iter().enumerate() {
        system.add(pattern.slot(row as u32, row as u32).unwrap(), *value);
    }
    let mut out = [0.0; 3];
    // Columns 0 and 1 are pivoted first; the third has nothing left.
    assert_eq!(
        DenseLu::new(3).solve(&system, &[1.0, 1.0, 1.0], &mut out),
        Err(Singular { unknown: 2 })
    );
    // A zero matrix has no pivot in its first column.
    system.clear();
    assert_eq!(
        DenseLu::new(3).solve(&system, &[1.0, 1.0, 1.0], &mut out),
        Err(Singular { unknown: 0 })
    );
    // An empty system is solved by the empty solution.
    let empty = Matrix::<f64>::zeros(Arc::new(Pattern::from_entries(0, [])));
    assert_eq!(DenseLu::new(0).solve(&empty, &[], &mut []), Ok(()));
}

/// The bulk of a p-channel FET is the cathode of both its junctions: the
/// limiter raises it, the mirror of what it does to an n-channel bulk.
#[test]
fn a_reversed_junction_set_takes_the_highest_request() {
    let (vt, vcrit) = (0.025, 0.7);
    for sign in [1.0, -1.0] {
        let on = |negative| Limiter::PolarJunction {
            positive: 0,
            negative,
            sign: vec![sign],
            vt: vec![vt],
            vcrit: vec![vcrit],
        };
        // Junction voltages of 5 V and 4 V proposed from 0 V: both are
        // limited to vt ln(1 + v / vt), and the second ends lower.
        let mut present = [sign * 5.0, 0.0, sign * 1.0];
        assert!(super::limiting::apply_limiters(
            &[on(1), on(2)],
            1,
            &mut present,
            &[0.0; 3],
        ));
        let first = junction(5.0, 0.0, vt, vcrit);
        let second = 1.0 + junction(4.0, 0.0, vt, vcrit);
        assert_eq!(present[0], sign * first.min(second));
    }
}

#[test]
fn polar_junctions_of_opposite_signs_are_not_one_set() {
    let on = |sign| Limiter::PolarJunction {
        positive: 3,
        negative: 0,
        sign: vec![sign],
        vt: vec![0.026],
        vcrit: vec![0.73],
    };
    assert!(on(-1.0).limited_with(&on(-1.0)));
    assert!(!on(-1.0).limited_with(&on(1.0)));
}
