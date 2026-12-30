//! The transient analysis on circuits with a known solution.
//!
//! Closed-form checks on an RC, an RL, a series RLC and a coupled inductor
//! pair, the error falling with the tolerance, the order of convergence at
//! fixed steps, the typed error of a step that cannot meet the tolerance,
//! the counts and the allocation of a step, a caller's cut, and two runs
//! giving the same bits.

use capsaicin::mna::{Assembly, Circuit};
use capsaicin::transient::{
    InitialConditions, Method, Sources, Tran, TranError, TranResult, TransientAnalysis, Waveform,
};
use std::f64::consts::PI;

#[path = "transient/clamped.rs"]
mod clamped;
mod counting;
#[path = "transient/deck.rs"]
mod transient;
use counting::counted;
use transient::deck;

/// A step of `v1` volts at `delay`, rising and falling in `edge`.
fn step(v1: f64, delay: f64, edge: f64) -> Waveform {
    Waveform::pulse(
        0.0,
        v1,
        Some(delay),
        Some(edge),
        Some(edge),
        Some(1.0),
        Some(2.0),
        1.0,
        2.0,
    )
    .unwrap()
}

fn rc_circuit() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .capacitor("c1", "out", "0", 1e-9);
    circuit
}

/// The RC low-pass: `v(out)` of a 1 V step at 10 us, one time constant
/// 10 us, integrated to 50 us.
fn rc_run(
    method: Method,
    reltol: f64,
    breakpoints: bool,
    edge: f64,
) -> Result<TranResult, TranError> {
    let assembly = rc_circuit().assemble().unwrap();
    let mut tran = Tran::new(0.1e-6, 50e-6);
    tran.method = method;
    tran.reltol = reltol;
    tran.vntol = 1e-6 * reltol / 1e-3;
    tran.abstol = 1e-12 * reltol / 1e-3;
    tran.breakpoints = breakpoints;
    let sources = Sources::new([("v1", step(1.0, 10e-6, edge))]);
    TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())?.run()
}

/// The RC low-pass with no step ceiling: the error test alone sizes the
/// steps.
fn rc_loose(method: Method, reltol: f64) -> TranResult {
    let assembly = rc_circuit().assemble().unwrap();
    let mut tran = Tran::new(50e-6, 50e-6);
    tran.tmax = Some(50e-6);
    tran.method = method;
    tran.reltol = reltol;
    tran.vntol = 1e-6 * reltol / 1e-3;
    tran.abstol = 1e-12 * reltol / 1e-3;
    let sources = Sources::new([("v1", step(1.0, 10e-6, EDGE))]);
    TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
        .unwrap()
        .run()
        .unwrap()
}

/// The time of the largest error of a signal.
fn worst_at(result: &TranResult, signal: &str, exact: impl Fn(f64) -> f64) -> f64 {
    result
        .times()
        .iter()
        .zip(result.signal(signal).unwrap())
        .map(|(&t, x)| ((x - exact(t)).abs(), t))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0.0, |(_, t)| t)
}

/// The largest error of a signal against `exact` over the points.
fn error(result: &TranResult, signal: &str, exact: impl Fn(f64) -> f64) -> f64 {
    result
        .times()
        .iter()
        .zip(result.signal(signal).unwrap())
        .map(|(&t, x)| (x - exact(t)).abs())
        .fold(0.0, f64::max)
}

const EDGE: f64 = 1e-9;

/// Average the unit-step response over a linear ramp of duration EDGE.
fn ramp_response(t: f64, tau: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let width = t.min(EDGE);
    (width + tau * (-(t - width) / tau).exp() * (-width / tau).exp_m1()) / EDGE
}

fn rc_exact(t: f64) -> f64 {
    ramp_response(t - 10e-6, 10e3 * 1e-9)
}

#[test]
fn rc_charge_follows_the_exponential() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = rc_run(method, 1e-3, true, EDGE).unwrap();
        let e = error(&result, "v(out)", rc_exact);
        assert!(e < 2e-5, "{method:?}: {e:e}");
        assert_eq!(result.times()[0], 0.0);
        assert_eq!(result.times()[result.times().len() - 1], 50e-6);
        assert_eq!(result.times().len(), result.accepted() + 1);
        assert!(result.times().windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn halving_the_tolerance_reduces_the_error() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        let loose = error(&rc_loose(method, 1e-2), "v(out)", rc_exact);
        let tight = error(&rc_loose(method, 0.5e-2), "v(out)", rc_exact);
        let tighter = error(&rc_loose(method, 0.25e-2), "v(out)", rc_exact);
        assert!(tight < 0.7 * loose, "{method:?}: {loose:e} then {tight:e}");
        assert!(
            tighter < 0.7 * tight,
            "{method:?}: {tight:e} then {tighter:e}"
        );
    }
}

/// Check the adaptive controller separately from convergence at a fixed
/// ceiling. Give the integrator room to choose the step on both runs.
fn check_refinement(
    assembly: &Assembly,
    sources: &Sources,
    mut tran: Tran,
    signal: &str,
    exact: impl Fn(f64) -> f64,
) {
    tran.tmax = Some(tran.tstop);
    let mut measure = |tol| {
        tran.reltol = tol;
        tran.vntol = 1e-3 * tol;
        tran.abstol = 1e-9 * tol;
        let result = TransientAnalysis::new(
            assembly,
            tran.clone(),
            sources,
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
        error(&result, signal, &exact)
    };
    let loose = measure(1e-4);
    let tight = measure(5e-5);
    assert!(
        tight < loose,
        "{:?} {signal}: {loose:e} then {tight:e}",
        tran.method
    );
}

#[test]
fn rl_current_follows_the_exponential() {
    let (r, l): (f64, f64) = (10.0, 1e-3);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "a", r)
        .inductor("l1", "a", "0", l);
    let assembly = circuit.assemble().unwrap();
    let sources = Sources::new([("v1", step(1.0, 0.0, EDGE))]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(1e-6, 500e-6);
        tran.method = method;
        let result = TransientAnalysis::new(
            &assembly,
            tran.clone(),
            &sources,
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
        let current = |t| ramp_response(t, l / r) / r;
        let e = error(&result, "i(l1)", current);
        assert!(e < 2e-5, "{method:?}: {e:e}");
        check_refinement(&assembly, &sources, tran, "i(l1)", current);
    }
}

#[test]
fn series_rlc_ring_down_follows_the_closed_form() {
    let (r, l, c): (f64, f64, f64) = (1.0, 1e-3, 1e-9);
    let alpha = r / (2.0 * l);
    let damped = (1.0 / (l * c) - alpha * alpha).sqrt();
    let voltage = |t: f64| {
        1.0 - (-alpha * t).exp() * ((damped * t).cos() + alpha / damped * (damped * t).sin())
    };
    let current = |t: f64| (-alpha * t).exp() * (damped * t).sin() / (l * damped);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "a", r)
        .inductor("l1", "a", "b", l)
        .capacitor("c1", "b", "0", c);
    let assembly = circuit.assemble().unwrap();
    // Apply an ideal step to a circuit at rest. Over 300 radians the
    // phase error accumulates, so check its reduction under refinement.
    let sources = Sources::default();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-9, 300e-6);
        tran.method = method;
        tran.uic = true;
        let run = |h| {
            let mut tran = tran.clone();
            tran.tstep = h;
            TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
                .unwrap()
                .run()
                .unwrap()
        };
        let coarse = run(10e-9);
        let result = run(5e-9);
        check_refinement(&assembly, &sources, tran, "v(b)", voltage);
        let e_v = error(&result, "v(b)", voltage);
        let e_i = error(&result, "i(l1)", current);
        let reduction = error(&coarse, "v(b)", voltage) / e_v;
        assert!((3.5..4.5).contains(&reduction), "{method:?}: {reduction}");
        assert!(
            e_v < 5e-3,
            "{method:?}: {e_v:e} at {:?}",
            worst_at(&result, "v(b)", voltage)
        );
        assert!(
            e_i < 3e-6,
            "{method:?}: {e_i:e} at {:?}",
            worst_at(&result, "i(l1)", current)
        );
    }
}

#[test]
fn coupled_inductor_pair_follows_the_closed_form() {
    let (l1, l2, k, r): (f64, f64, f64, f64) = (1e-3, 2e-3, 0.9, 10.0);
    let mutual = k * (l1 * l2).sqrt();
    let effective = l1 - mutual * mutual / l2;
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "a", r)
        .inductor("l1", "a", "0", l1)
        .inductor("l2", "b", "0", l2)
        .voltage_source("v2", "b", "0", 0.0)
        .coupling("k1", "l1", "l2", k);
    let assembly = circuit.assemble().unwrap();
    let sources = Sources::new([("v1", step(1.0, 0.0, EDGE))]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-9, 200e-6);
        tran.method = method;
        // The shorted secondary conserves flux. Its DC current would
        // be indeterminate, so set both initial currents to zero.
        tran.uic = true;
        let result = TransientAnalysis::new(
            &assembly,
            tran.clone(),
            &sources,
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
        let primary = |t| ramp_response(t, effective / r) / r;
        let e1 = error(&result, "i(l1)", primary);
        let e2 = error(&result, "i(l2)", |t| -mutual / l2 * primary(t));
        assert!(e1.max(e2) < 1e-6, "{method:?}: {e1:e} {e2:e}");
        check_refinement(&assembly, &sources, tran, "i(l1)", primary);
    }
}

/// The RC low-pass driven by a 10 kHz sine from rest, with every step the
/// ceiling `h`: the largest error of `v(out)` against the exact response.
fn sine_error(method: Method, h: f64) -> f64 {
    let (r, c): (f64, f64) = (10e3, 1e-9);
    let tau = r * c;
    let omega = 2.0 * PI * 1e4;
    let assembly = rc_circuit().assemble().unwrap();
    // A common interval and a ceiling below even the first proposal.
    let mut tran = Tran::new(2.0_f64.powi(-13), 2.0_f64.powi(-13));
    tran.tmax = Some(h);
    tran.method = method;
    tran.reltol = 1e3;
    let sources = Sources::new([(
        "v1",
        Waveform::sin(0.0, 1.0, Some(1e4), None, None, None, 1.0).unwrap(),
    )]);
    let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(result.rejected(), 0, "the loose tolerance never rejects");
    for pair in result.times().windows(2) {
        assert_eq!(pair[1] - pair[0], h);
    }
    error(&result, "v(out)", |t| {
        ((omega * t).sin() - omega * tau * (omega * t).cos() + omega * tau * (-t / tau).exp())
            / (1.0 + (omega * tau) * (omega * tau))
    })
}

#[test]
fn the_order_of_convergence_is_two_at_fixed_steps() {
    let h = 2.0_f64.powi(-22);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let (coarse, medium, fine) = (
            sine_error(method, 2.0 * h),
            sine_error(method, h),
            sine_error(method, 0.5 * h),
        );
        let order = |a: f64, b: f64| (a / b).log2();
        assert!(
            (order(coarse, medium) - 2.0).abs() < 0.3,
            "{method:?}: {coarse:e} {medium:e}"
        );
        assert!(
            (order(medium, fine) - 2.0).abs() < 0.3,
            "{method:?}: {medium:e} {fine:e}"
        );
    }
}

#[test]
fn a_step_that_cannot_meet_the_tolerance_is_a_typed_error() {
    let error = match rc_run(Method::Trapezoidal, 1e-3, false, 1e-18) {
        Err(error) => error,
        Ok(_) => panic!("an edge of 1e-18 s without a breakpoint cannot be resolved"),
    };
    let (time, worst) = match &error {
        TranError::StepTooSmall { time, worst, .. } => (*time, worst),
        other => panic!("{other:?}"),
    };
    assert!((time - 10e-6).abs() < 1e-9, "{error}");
    assert!(worst == "v(out)" || worst == "i(v1)", "{error}");
    assert!(error.to_string().contains("v(") || error.to_string().contains("i("));
}

#[test]
fn a_step_lands_on_a_time_the_caller_names() {
    let assembly = rc_circuit().assemble().unwrap();
    let tran = Tran::new(0.1e-6, 50e-6);
    let sources = Sources::new([("v1", step(1.0, 10e-6, EDGE))]);
    let mut analysis =
        TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default()).unwrap();
    analysis.step().unwrap();
    analysis.cut_at(33.123e-6);
    let result = analysis.run().unwrap();
    assert!(result.times().contains(&33.123e-6), "{:?}", result.times());
    analysis.cut_at(0.0);
    assert_eq!(analysis.step().unwrap(), None);
}

#[test]
fn two_runs_give_identical_bits() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        let a = rc_run(method, 1e-3, false, 1e-9).unwrap();
        let b = rc_run(method, 1e-3, false, 1e-9).unwrap();
        let bits = |result: &TranResult| {
            result
                .times()
                .iter()
                .chain(result.values())
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        };
        assert_eq!(bits(&a), bits(&b));
        assert!(a.rejected() > 0, "the run exercises a rejection");
    }
}

#[test]
fn a_step_allocates_nothing_after_the_first() {
    for name in [
        "rc-step-tran",
        "rlc-ringdown-tran",
        "opamp-macro-tran",
        "coupled-inductors-tran",
        "wave-exp",
        "rc-uic-tran",
        "rc-ic-tran",
        "narrow-pulse-tran",
    ] {
        let Some(text) = transient::text(name) else {
            continue;
        };
        let deck = deck(&text);
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = deck.tran.clone();
            tran.method = method;
            let mut analysis =
                TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial).unwrap();
            analysis.step().unwrap();
            analysis.step().unwrap();
            let (points, count) = counted(|| {
                let mut n = 0;
                while analysis.step().unwrap().is_some() {
                    n += 1;
                }
                n
            });
            assert_eq!(count, 0, "{name} {method:?}: a step allocated");
            assert!(points > 10);
        }
    }
}

fn initial_nodes(nodes: &[(&str, f64)]) -> InitialConditions {
    InitialConditions {
        nodes: nodes
            .iter()
            .map(|&(name, value)| (name.to_owned(), value))
            .collect(),
        ..InitialConditions::default()
    }
}

#[test]
fn the_first_step_of_a_charged_capacitor_meets_the_tolerance() {
    let mut circuit = Circuit::new();
    circuit
        .resistor("r1", "out", "0", 1e3)
        .capacitor("c1", "out", "0", 10e-12);
    let assembly = circuit.assemble().unwrap();
    let exact = |t: f64| (-t / 10e-9).exp();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut previous = f64::INFINITY;
        for reltol in [1e-3, 1e-4, 1e-5, 1e-6] {
            let mut tran = Tran::new(1e-6, 50e-6);
            tran.method = method;
            tran.reltol = reltol;
            tran.vntol = 1e-6 * reltol / 1e-3;
            let result = TransientAnalysis::new(
                &assembly,
                tran,
                &Sources::default(),
                &initial_nodes(&[("out", 1.0)]),
            )
            .unwrap()
            .run()
            .unwrap();
            let t = result.times()[1];
            let first = (result.point(1)[0] - exact(t)).abs();
            assert!(first < reltol, "{method:?} {reltol}: {first:e} at {t:e}");
            let whole = error(&result, "v(out)", exact);
            assert!(whole < previous, "{method:?} {reltol}: {whole:e}");
            previous = whole;
        }
    }
}

#[test]
fn an_explicit_capacitor_ic_holds_with_a_conflicting_uic_node_voltage() {
    let deck = deck(
        "Explicit capacitor voltage at startup\n\
         R1 out 0 1k\nC1 out 0 10p ic=1\n.ic v(out)=1e16\n\
         .tran 10p 10n uic\n.end\n",
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = deck.tran.clone();
        tran.method = method;
        let mut analysis =
            TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial).unwrap();
        assert_eq!(analysis.step().unwrap().unwrap().values[0], 1e16);
        let point = analysis.step().unwrap().unwrap();
        let v = point.values[0];
        assert!(
            (v - (-point.time / 10e-9).exp()).abs() < 1e-3,
            "{method:?}: {v:e}"
        );
    }
}

#[test]
fn an_initial_condition_on_a_node_a_branch_already_ties_is_redundant() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .voltage_source("v2", "up", "in", 1.0)
        .resistor("r1", "up", "0", 1e3)
        .inductor("l1", "a", "0", 1e-3)
        .resistor("r2", "in", "a", 1e3);
    let assembly = circuit.assemble().unwrap();
    // Consistent, contradicting, and tied to one another.
    let initial = initial_nodes(&[("in", 1.0), ("up", 5.0), ("a", 3.0)]);
    let result = TransientAnalysis::new(
        &assembly,
        Tran::new(1e-9, 10e-9),
        &Sources::default(),
        &initial,
    )
    .unwrap()
    .run()
    .unwrap();
    for (name, value) in [("v(in)", 1.0), ("v(up)", 2.0), ("v(a)", 0.0)] {
        for x in result.signal(name).unwrap() {
            assert!((x - value).abs() < 1e-9, "{name}: {x}");
        }
    }
}

/// `v(a)` of a source `waveform` driving 1 kohm, at each of `times`.
fn driven(waveform: Waveform, tstop: f64, times: &[f64]) -> Vec<f64> {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "a", "0", 0.0)
        .resistor("r1", "a", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    let mut analysis = TransientAnalysis::new(
        &assembly,
        Tran::new(tstop / 50.0, tstop),
        &Sources::new([("v1", waveform)]),
        &InitialConditions::default(),
    )
    .unwrap();
    times
        .iter()
        .map(|&time| {
            analysis.cut_at(time);
            loop {
                let point = analysis.step().unwrap().expect("a point at the time");
                if point.time >= time {
                    assert_eq!(point.time, time);
                    break point.values[0];
                }
            }
        })
        .collect()
}

#[test]
fn a_pulse_as_wide_as_its_period_restarts_at_every_later_boundary() {
    let pulse = || {
        Waveform::pulse(
            0.0,
            1.0,
            Some(0.0),
            Some(0.25),
            Some(0.25),
            Some(3.0),
            Some(1.0),
            0.1,
            3.5,
        )
        .unwrap()
    };
    assert_eq!(driven(pulse(), 3.5, &[1.0, 2.0, 3.0]), [1.0, 0.0, 0.0]);

    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-4);
    let assembly = circuit.assemble().unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(0.1, 3.5);
        tran.method = method;
        let result = TransientAnalysis::new(
            &assembly,
            tran,
            &Sources::new([("v1", pulse())]),
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
        assert_eq!(result.times().last(), Some(&3.5));
    }
}

#[test]
fn a_pwl_takes_one_point_and_a_step_at_a_repeated_time() {
    let constant = Waveform::pwl(vec![(1e-9, 2.0)]).unwrap();
    assert_eq!(driven(constant, 2e-9, &[0.5e-9, 1e-9, 2e-9]), [2.0; 3]);
    let step = Waveform::pwl(vec![(0.0, 0.0), (1e-9, 0.0), (1e-9, 1.0), (2e-9, 1.0)]).unwrap();
    let times = [0.5e-9, 1e-9, 1e-9_f64.next_up(), 2e-9];
    assert_eq!(driven(step, 2e-9, &times), [0.0, 0.0, 1.0, 1.0]);
    assert!(Waveform::pwl(Vec::new()).is_err());
    assert!(Waveform::pwl(vec![(1.0, 0.0), (0.0, 0.0)]).is_err());
}

#[test]
fn a_change_of_pivots_allocates_nothing() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "a", 1e3)
        .inductor("l1", "a", "b", 1e-6)
        .capacitor("c1", "b", "0", 10e-12);
    let assembly = circuit.assemble().unwrap();
    let mut tran = Tran::new(1e-6, 50e-6);
    tran.uic = true;
    let mut analysis = TransientAnalysis::new(
        &assembly,
        tran,
        &Sources::default(),
        &InitialConditions::default(),
    )
    .unwrap();
    analysis.step().unwrap();
    analysis.step().unwrap();
    let ((), count) = counted(|| while analysis.step().unwrap().is_some() {});
    assert_eq!(count, 0, "a step allocated");
}

#[test]
fn initial_conditions_on_both_ends_of_an_inductor_do_not_depend_on_their_order() {
    let mut circuit = Circuit::new();
    circuit
        .inductor("l1", "a", "b", 1e-3)
        .resistor("r1", "a", "0", 1e3)
        .capacitor("c1", "a", "0", 1e-9)
        .resistor("r2", "b", "0", 1e3)
        .capacitor("c2", "b", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    for order in [[("a", 1.0), ("b", 1.0)], [("b", 1.0), ("a", 1.0)]] {
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = Tran::new(10e-9, 5e-6);
            tran.method = method;
            let result = TransientAnalysis::new(
                &assembly,
                tran,
                &Sources::default(),
                &initial_nodes(&order),
            )
            .unwrap()
            .run()
            .unwrap();
            // By symmetry no current flows, and each side discharges alone.
            for current in result.signal("i(l1)").unwrap() {
                assert!(current.abs() < 1e-9, "{method:?}: {current:e}");
            }
            let last = result.times().len() - 1;
            for name in ["v(a)", "v(b)"] {
                let v = result.signal(name).unwrap()[last];
                assert!((v - (-5.0_f64).exp()).abs() < 1e-4, "{method:?}: {v}");
            }
        }
    }
}

/// A `PULSE` whose period cuts its high plateau short.
fn cut_short(tstop: f64) -> Waveform {
    Waveform::pulse(
        0.0,
        1.0,
        Some(0.0),
        Some(0.25e-9),
        Some(0.25e-9),
        Some(3e-9),
        Some(1e-9),
        0.1e-9,
        tstop,
    )
    .unwrap()
}

#[test]
fn a_nanosecond_period_restarts_at_a_decimal_stop_time() {
    assert_eq!(driven(cut_short(5e-9), 5e-9, &[5e-9]), [0.0]);
}

#[test]
fn a_jump_through_a_series_capacitor_keeps_its_charge() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "a", 1e3)
        .capacitor("c1", "a", "b", 10e-12)
        .resistor("r2", "b", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(0.1e-9, 6e-9);
        tran.method = method;
        let result = TransientAnalysis::new(
            &assembly,
            tran,
            &Sources::new([("v1", cut_short(6e-9))]),
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
        assert_eq!(result.times().last(), Some(&6e-9));
        let [input, a, b] = ["v(in)", "v(a)", "v(b)"].map(|name| result.signal(name).unwrap());
        // The two resistors carry one current: v(in) - v(a) = v(b).
        let mut jumps = 0;
        for k in 1..input.len() {
            assert!((input[k] - a[k] - b[k]).abs() < 1e-6, "{method:?}");
            if (input[k] - input[k - 1]).abs() > 0.5 {
                // The capacitor hardly moves in the one step to the jump.
                assert!(((a[k] - b[k]) - (a[k - 1] - b[k - 1])).abs() < 0.05);
                jumps += 1;
            }
        }
        assert!(jumps >= 4, "{method:?}: {jumps} jumps");
        // The exact response of the 20 ns time constant after six periods.
        // ngspice 47 takes coarser steps here and ends at -0.1086 V.
        let end = *b.last().unwrap();
        assert!((end + 0.113_728).abs() < 1e-3, "{method:?}: {end}");
    }
}

#[test]
fn a_change_of_pivots_past_four_times_the_first_fill_allocates_nothing() {
    for nodes in [45, 1025] {
        repivot_ring(nodes);
    }
}

fn repivot_ring(nodes: usize) {
    let mut text = String::from("Repivot allocation regression\n");
    for i in 0..nodes {
        text += &format!("R{i} n{i} 0 1k\nC{i} n{i} 0 10n\n");
    }
    for i in 0..nodes {
        text += &format!("G{i} n{i} 0 n{} 0 1\n", (i + 1) % nodes);
        if i > 0 {
            text += &format!("Gx{i} n0 0 n{i} 0 0.02\n");
        }
    }
    text += ".tran 100n 400u 0 100u uic\n.end\n";
    let deck = deck(&text);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = deck.tran.clone();
        tran.method = method;
        let mut analysis =
            TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial).unwrap();
        analysis.step().unwrap();
        analysis.step().unwrap();
        let ((), count) = counted(|| while analysis.step().unwrap().is_some() {});
        assert_eq!(count, 0, "{nodes} {method:?}: a step allocated");
    }
}

#[test]
fn a_jump_leaves_a_capacitor_voltage_continuous_at_every_ceiling() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-12);
    let assembly = circuit.assemble().unwrap();
    let pulse = Waveform::pulse(
        0.0,
        1.0,
        Some(0.0),
        Some(0.25e-3),
        Some(0.25e-3),
        Some(3e-3),
        Some(1e-3),
        100e-6,
        2e-3,
    )
    .unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        for ceiling in [1e-3, 100e-6] {
            let mut tran = Tran::new(100e-6, 2e-3);
            tran.tmax = Some(ceiling);
            tran.method = method;
            let result = TransientAnalysis::new(
                &assembly,
                tran,
                &Sources::new([("v1", pulse.clone())]),
                &InitialConditions::default(),
            )
            .unwrap()
            .run()
            .unwrap();
            let end = *result.signal("v(out)").unwrap().last().unwrap();
            assert!((end - 1.0).abs() < 1e-3, "{method:?} {ceiling}: {end}");
        }
    }
}

#[test]
fn an_initial_condition_a_transresistance_does_not_fix_holds() {
    let deck = deck(
        "Capacitor with a transresistance load\n\
         Vs a b 0\nH1 b 0 Vs 1000\nR1 a 0 1k\nC1 a 0 1n\n\
         .ic v(a)=1\n.tran 1n 1u\n.end\n",
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = deck.tran.clone();
        tran.method = method;
        let result = TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial)
            .unwrap()
            .run()
            .unwrap();
        let v = result.signal("v(a)").unwrap();
        assert!((v[0] - 1.0).abs() < 1e-9, "{method:?}: {}", v[0]);
        let end = *v.last().unwrap();
        assert!((end - (-2.0_f64).exp()).abs() < 1e-3, "{method:?}: {end}");
    }
}

#[test]
fn a_jump_on_a_long_time_constant_reaches_the_end() {
    let deck = deck(
        "Series capacitor with large resistors\n\
         V1 in 0 PULSE(0 1 0 .25n .25n 3n 1n)\n\
         R1 in a 1G\nC1 a b 100n\nR2 b 0 1G\n\
         .tran .1n 2n 0 .1n\n.end\n",
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = deck.tran.clone();
        tran.method = method;
        let result = TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial)
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(result.times().last(), Some(&2e-9));
    }
}

#[test]
fn a_jump_across_a_capacitor_loop_divides_the_charge() {
    // The second deck states the rise and fall times as the literals a
    // decimal parser can hand over in place of `.25n`: a rounding apart
    // from the first, the run used to take fifteen rejections at a corner.
    for (text, fraction) in [
        (
            "Capacitive divider across a source\n\
         V1 in 0 PULSE(0 1 0 .25n .25n 3n 1n)\n\
         C1 in out 1u\nC2 out 0 3u\nR1 out 0 1G\n\
         .tran .1n 3n\n.end\n",
            0.25,
        ),
        (
            "Capacitive divider across a source\n\
         V1 in 0 PULSE(0 1 0 2.4999999999999996e-10 2.4999999999999996e-10 3n 1n)\n\
         C1 in out 1u\nC2 out 0 3u\nR1 out 0 1G\n\
         .tran 1e-10 3n\n.end\n",
            0.25,
        ),
        (
            "Capacitive divider with a larger load capacitor\n\
         V1 in 0 PULSE(0 1 0 .25n .25n 3n 1n)\n\
         C1 in out 1u\nC2 out 0 10u\nR1 out 0 1G\n\
         .tran .1n 3n\n.end\n",
            1.0 / 11.0,
        ),
        (
            "Capacitive divider across a controlled source\n\
         Iin 0 ctrl PULSE(0 1 0 .25n .25n 3n 1n)\nRctrl ctrl 0 1\nE1 in 0 ctrl 0 1\n\
         C1 in out 1u\nC2 out 0 3u\nR1 out 0 1G\n\
         .tran .1n 3n\n.end\n",
            0.25,
        ),
    ] {
        let deck = deck(text);
        let input = deck.assembly.node_unknown("in").unwrap() as usize;
        let output = deck.assembly.node_unknown("out").unwrap() as usize;
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = deck.tran.clone();
            tran.method = method;
            let mut analysis =
                TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial).unwrap();
            let mut points = 0;
            while let Some(point) = analysis.step().unwrap() {
                points += 1;
                assert!(points < 400, "{method:?} at {:e}: {text}", point.time);
                let (input, output) = (point.values[input], point.values[output]);
                assert!(
                    (output - fraction * input).abs() < 1e-6,
                    "{method:?}: {input} {output}"
                );
            }
            assert_eq!(analysis.integration().time(), deck.tran.tstop);
        }
    }
}

#[test]
fn a_resistive_current_is_not_taken_for_a_jump_at_a_corner() {
    // At the end of the fall the 1 pF steps the source current by 10 uA.
    // The current of the 1 mohm resistor is continuous; in the second deck
    // the capacitor is apart and the source current has no step at all.
    for load in ["C1 in 0 1p\n", "C1 x 0 1p\nRx x 0 1k\n"] {
        let deck = deck(&format!(
            "Resistive load on a source with a finite falling edge\n\
             V1 in 0 PULSE(1m 0 1 100p 100p 2 3)\nR1 in 0 1m\n{load}\
             .tran 10m 1.01\n.end\n"
        ));
        let branch = deck.assembly.branch_unknown("v1").unwrap() as usize;
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = deck.tran.clone();
            tran.method = method;
            let mut analysis =
                TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial).unwrap();
            let (mut points, mut last) = (0, f64::NAN);
            while let Some(point) = analysis.step().unwrap() {
                points += 1;
                assert!(points < 400, "{method:?} at {:e}: {load}", point.time);
                last = point.values[branch];
            }
            assert_eq!(analysis.integration().time(), deck.tran.tstop);
            assert!(last.abs() < 1e-9, "{method:?}: {last:e}");
        }
    }
}

#[test]
fn a_charged_capacitor_elsewhere_does_not_relax_a_current() {
    // Caux does not set the current of Vsense: not on a branch that shares
    // only ground with it, on the far side of the ammeter at a fixed rail,
    // or between two rails on the same side of the ammeter.
    let apart = ("0", "Vaux aux 0 1\nCaux aux 0", "1m");
    let rail = ("rail", "Vrail rail 0 1\nCaux rail 0", "1m");
    let split = (
        "0",
        "Vplus p sense 0.5\nVminus m sense -0.5\nCaux p m",
        "1u",
    );
    // Both ends of Caux at 1 V: a shorted capacitor, and a passive branch
    // hanging at the ammeter. Its voltage is common to both terminals.
    let shorted = (
        "rail",
        "Vrail rail 0 1\nRbias rail 0 1k\nCaux sense rail",
        "200n",
    );
    let hanging = (
        "rail",
        "Vrail rail 0 1\nRaux aux sense 1\nCaux aux sense",
        "100n",
    );
    // A biased branch hanging at the ammeter: its net current is zero.
    let biased = (
        "0",
        "Iaux sense aux 1m\nRaux aux sense 1k\nCaux aux sense",
        "100n",
    );
    // I1 = 10 nA sin(w t) into 1 ohm across 1 nF, from rest.
    let (tau, w) = (1e-9, 2.0 * PI * 1e9);
    let wt = w * tau;
    let exact = |t: f64| {
        10e-9 / (1.0 + wt * wt) * ((w * t).sin() - wt * (w * t).cos() + wt * (-t / tau).exp())
    };
    // A bypass capacitor directly across the supply behind the ammeter.
    let bypass = ("rail", "Vrail rail 0 1\nCdec sense 0", "100n");
    for (far, held, large) in [apart, rail, split, shorted, hanging, biased, bypass] {
        for farads in ["1f", large] {
            let deck = deck(&format!(
                "RC current with a DC branch\n\
                 I1 0 out SIN(0 10n 1G)\nC1 out 0 1n\nR1 out sense 1\n\
                 Vsense sense {far} 0\n{held} {farads}\n.tran 10p 100n 0 2n\n.end\n"
            ));
            let result =
                TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial)
                    .unwrap()
                    .run()
                    .unwrap();
            let worst = error(&result, "i(vsense)", exact);
            assert!(worst < 5e-11, "{far} {farads}: {worst:e}");
        }
    }
}

#[test]
fn a_sine_sampled_symmetrically_about_its_minimum_is_still_checked() {
    // From 1 to 3 ns the source passes 3, 2 and 1 V, so subdividing that
    // step sees no error in the current of the capacitor.
    let deck = deck(
        "Capacitor and resistor on a sinusoidal source\n\
         Vdrive in 0 SIN(2 1 250meg 0 0 0)\nC1 in 0 1p\nR1 in 0 1k\n\
         .tran 100n 100n 0 10n\n.end\n",
    );
    let w = 2.0 * PI * 250e6;
    let exact = |t: f64| -(2.0 + (w * t).sin()) / 1e3 - 1e-12 * w * (w * t).cos();
    let source = deck.assembly.branch_unknown("vdrive").unwrap() as usize;
    let mut analysis =
        TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial).unwrap();
    while let Some(point) = analysis.step().unwrap() {
        if point.time > 4.5e-9 {
            break;
        }
        // The first step, 1 ns long, has no predictor and no state to
        // check.
        if point.time > 1e-9 {
            let i = point.values[source];
            assert!(
                (i - exact(point.time)).abs() < 1e-4,
                "{:e}: {i:e}",
                point.time
            );
        }
    }
    assert!(analysis.integration().time() > 4.5e-9);
    // The whole run stays bounded. Trapezoidal ringing on a capacitor
    // across a source cuts the step, and a rejection damps it.
    let mut steps = analysis.integration().accepted();
    while analysis.step().unwrap().is_some() {
        steps += 1;
        assert!(steps < 50_000, "{:e}", analysis.integration().time());
    }
}

#[test]
fn a_smooth_startup_current_keeps_its_value_in_the_history() {
    // tau di/dt = I(t) - i, from the operating point.
    let (amplitude, phase) = (100e-9, -34.5 * PI / 180.0);
    let (w, tau) = (2.0 * PI * 480e6, 4e-9);
    let lag = (w * tau).atan();
    let gain = amplitude / (1.0 + (w * tau).powi(2)).sqrt();
    let steady = |t: f64| gain * (w * t + phase - lag).sin();
    let start = amplitude * phase.sin() - steady(0.0);
    let exact = |t: f64| steady(t) + start * (-t / tau).exp();
    let deck = deck(
        "Ammeter on a smooth RC load\n\
         I1 0 out SIN(0 100n 480meg 0 0 -34.5)\n\
         R1 out sense 1\nVsense sense 0 0\nC1 out 0 4n\n\
         .tran 100n 100n 0 10n\n.end\n",
    );
    let result = TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial)
        .unwrap()
        .run()
        .unwrap();
    let current = result.signal("i(vsense)").unwrap();
    // Every accepted point after the first step, through 4 ns: the second
    // step is the first with a predictor.
    let mut checked = 0;
    for (&t, &i) in result.times().iter().zip(&current).skip(2) {
        if t > 4e-9 {
            break;
        }
        assert!((i - exact(t)).abs() < 2e-9, "{t:e}: {i:e} {:e}", exact(t));
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn a_smooth_current_that_outruns_the_first_step_keeps_its_value() {
    // The first step, 1 ns of a 3.2 ns period, moves the current by the
    // same amount in its first half and in none of its second.
    let (amplitude, phase) = (100e-9, -157.31 * PI / 180.0);
    let (w, tau) = (2.0 * PI * 316.92e6, 0.5e-9);
    let lag = (w * tau).atan();
    let gain = amplitude / (1.0 + (w * tau).powi(2)).sqrt();
    let steady = |t: f64| gain * (w * t + phase - lag).sin();
    let start = amplitude * phase.sin() - steady(0.0);
    let exact = |t: f64| steady(t) + start * (-t / tau).exp();
    let deck = deck(
        "Smooth RC current\n\
         I1 0 out SIN(0 100n 316.92meg 0 0 -157.31)\n\
         R1 out sense 1\nVsense sense 0 0\nC1 out 0 0.5n\n\
         .tran 100n 100n 0 10n\n.end\n",
    );
    let result = TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial)
        .unwrap()
        .run()
        .unwrap();
    let current = result.signal("i(vsense)").unwrap();
    let mut checked = 0;
    for (&t, &i) in result.times().iter().zip(&current).skip(2) {
        if t > 4e-9 {
            break;
        }
        // Early on, the voltage tolerance allows about 20 nA of error through
        // the ohm; by 2.7 ns the run has settled onto the current.
        let bound = if t < 2.7e-9 { 2.5e-8 } else { 2e-9 };
        assert!((i - exact(t)).abs() < bound, "{t:e}: {i:e} {:e}", exact(t));
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn a_smooth_current_stays_in_the_error_check() {
    // tau di/dt = I(t) - i, from the operating point.
    let (offset, amplitude, phase) = (0.5918011e-3, 1e-3, -168.18234 * PI / 180.0);
    let (w, tau) = (2.0 * PI * 250e6, 0.1e-3 * 10e-6);
    let lag = (w * tau).atan();
    let gain = amplitude / (1.0 + (w * tau).powi(2)).sqrt();
    let steady = |t: f64| offset + gain * (w * t + phase - lag).sin();
    let start = offset + amplitude * phase.sin() - steady(0.0);
    let exact = |t: f64| steady(t) + start * (-t / tau).exp();

    // A large correction from a smooth current near zero must still be
    // checked. The 4 ms ceiling made the former probe span a full period.
    // Vaux adds a real corner at startup while the sense current is smooth.
    for (card, through, other_source) in [
        (".tran 100n 100n", 100e-9, ""),
        (".tran 100n 100u 0 50u", 100e-9, ""),
        (".tran 100n 4m 0 4m", 4e-9, ""),
        (".tran 100n 4m 0 4m", 4e-9, "Vaux aux 0 PWL(0 0 100n 1)\n"),
    ] {
        let deck = deck(&format!(
            "Smooth sinusoid and passive RC\n\
             I1 0 out SIN(0.5918011m 1m 250meg 0 0 -168.18234)\n\
             R1 out sense 0.1m\nVsense sense 0 0\nC1 out 0 10u\n{other_source}{card}\n.end\n"
        ));
        let sense = deck.assembly.branch_unknown("vsense").unwrap() as usize;
        let mut analysis =
            TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial)
                .unwrap();
        while let Some(point) = analysis.step().unwrap() {
            if point.time > through {
                break;
            }
            let error = (point.values[sense] - exact(point.time)).abs();
            assert!(error < 5e-6, "{card} at {:e}: {error:e}", point.time);
        }
        assert!(analysis.integration().time() >= through);
    }
}

#[test]
fn sine_startup_uses_the_instantaneous_capacitor_current() {
    let deck = deck(include_str!("transient_decks/sine-capacitor-startup.sp"));
    let reference = capsaicin_diff::raw::read_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/transient_decks/sine-capacitor-startup.raw"),
    )
    .unwrap();
    let mut analysis =
        TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial).unwrap();
    let branch = deck.assembly.branch_unknown("v1").unwrap() as usize;
    let last = reference.n_points - 1;
    let t = reference.scale().get(last).re;
    assert!((t - 3e-9).abs() < 1e-23);
    let pinned = reference.signal("i(v1)").unwrap().get(last).re;
    let omega = 2.0 * PI * 250e6;
    let exact = -10e-15 * omega * (omega * t + 63.43494882292201_f64.to_radians()).cos();
    let mut previous = (0.0, 0.0);
    while let Some(point) = analysis.step().unwrap() {
        let i = point.values[branch];
        if point.time >= t {
            let fraction = (t - previous.0) / (point.time - previous.0);
            let current = previous.1 + fraction * (i - previous.1);
            assert!((current - exact).abs() < 1e-7, "{current:e} vs {exact:e}");
            assert!((current - pinned).abs() < 1e-7, "{current:e} vs {pinned:e}");
            return;
        }
        previous = (point.time, i);
    }
    panic!("run ended before {t:e}");
}

#[test]
fn cancelling_capacitor_currents_do_not_relax_the_load_current() {
    let deck = deck(include_str!(
        "transient_decks/balanced-capacitor-currents.sp"
    ));
    // The two ramps supply equal and opposite currents through Cp and Cm.
    // Vsense measures only the sinusoid filtered by the 1 ohm, 1 nF load.
    let (tau, w) = (1e-9, 2.0 * PI * 1e9);
    let wt = w * tau;
    let exact = |t: f64| {
        10e-9 / (1.0 + wt * wt) * ((w * t).sin() - wt * (w * t).cos() + wt * (-t / tau).exp())
    };
    let stop = deck.tran.tstop;
    let result = TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial)
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(result.times().last(), Some(&stop));
    let worst = error(&result, "i(vsense)", exact);
    assert!(worst < 1e-10, "{worst:e}");
}

/// The linear decks whose accepted times, solution values and counts are
/// held to the bits they had when the nonlinear path was added: the
/// circuit end of a block leaves a circuit without blocks on its own path.
const LINEAR_BASELINE: [(&str, Option<f64>); 6] = [
    ("rc-step-tran", None),
    ("rlc-ringdown-tran", None),
    ("rc-uic-tran", None),
    ("wave-pulse", None),
    ("coupled-inductors-tran", Some(1.25)),
    ("narrow-pulse-tran", None),
];

/// FNV-1a over every bit of a run: the accepted times, the solution
/// values, and the accepted and rejected counts.
fn fingerprint(result: &TranResult) -> u64 {
    fn fnv(hash: u64, word: u64) -> u64 {
        (hash ^ word).wrapping_mul(0x100000001b3)
    }
    let mut hash = 0xcbf29ce484222325;
    for word in result
        .times()
        .iter()
        .chain(result.values())
        .map(|v| v.to_bits())
        .chain([result.accepted() as u64, result.rejected() as u64])
    {
        hash = fnv(hash, word);
    }
    hash
}

/// The decks of [`LINEAR_BASELINE`] as the oracle test runs them, with
/// the ceiling of the coupled inductor deck limited for sampling.
fn baseline_run(name: &str, growth: Option<f64>, method: Method) -> TranResult {
    let text = transient::text(name).unwrap();
    let deck = deck(&text);
    let mut tran = deck.tran;
    tran.method = method;
    if let Some(growth) = growth {
        tran.max_growth = growth;
    }
    TransientAnalysis::new(&deck.assembly, tran, &deck.sources, &deck.initial)
        .unwrap()
        .run()
        .unwrap()
}

/// The committed fingerprints, measured on `main` at `6739d1f` before a
/// circuit with blocks had a transient path (2026-12-28): `(trapezoidal,
/// Gear-2)` per deck, in the order of [`LINEAR_BASELINE`].
const LINEAR_FINGERPRINTS: [[u64; 2]; 6] = [
    [0x37bb692c65b8d926, 0x3f835454fa78f4da],
    [0xa9d62b8d27b76b3e, 0xcaeb49297aceecb4],
    [0x83671b01b80aaa31, 0xd464d1793225122c],
    [0x24a060f06e820833, 0x24a060f06e820833],
    [0x44fcea57028868ff, 0x2a8c53f2b5612a81],
    [0x8caf713d527cc768, 0x96cc32fb6d7caeeb],
];

#[test]
fn linear_runs_keep_the_bits_of_the_circuit_without_blocks() {
    let print = std::env::var_os("CAPSAICIN_TRAN_PRINT_FINGERPRINTS").is_some();
    for (k, (name, growth)) in LINEAR_BASELINE.iter().enumerate() {
        let methods = [Method::Trapezoidal, Method::Gear2];
        let mut seen = [0; 2];
        for (m, method) in methods.into_iter().enumerate() {
            let result = baseline_run(name, *growth, method);
            seen[m] = fingerprint(&result);
        }
        if print {
            eprintln!("{name}: [{:#x}, {:#x}],", seen[0], seen[1]);
        } else {
            assert_eq!(seen, LINEAR_FINGERPRINTS[k], "{name}: the bits moved");
        }
    }
}
