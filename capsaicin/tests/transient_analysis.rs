//! The transient analysis on circuits with a known solution.
//!
//! Closed-form checks on an RC, an RL, a series RLC and a coupled inductor
//! pair, the error falling with the tolerance, the order of convergence at
//! fixed steps, the typed error of a step that cannot meet the tolerance,
//! the counts and the allocation of a step, a caller's cut, and two runs
//! giving the same bits.

use capsaicin::mna::Circuit;
use capsaicin::transient::{
    InitialConditions, Method, Sources, TransientAnalysis, Tran, TranError, TranResult, Waveform,
};
use std::f64::consts::PI;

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
fn rc_run(method: Method, reltol: f64, breakpoints: bool, edge: f64) -> Result<TranResult, TranError> {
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

fn rc(method: Method, reltol: f64, breakpoints: bool) -> TranResult {
    rc_run(method, reltol, breakpoints, 1e-9).unwrap()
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
    let sources = Sources::new([("v1", step(1.0, 10e-6, 1e-9))]);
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

const TAU: f64 = 10e3 * 1e-9;

fn rc_exact(t: f64) -> f64 {
    if t < 10e-6 {
        0.0
    } else {
        1.0 - (-(t - 10e-6) / TAU).exp()
    }
}

#[test]
fn rc_charge_follows_the_exponential() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = rc(method, 1e-3, true);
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
        assert!(tighter < 0.7 * tight, "{method:?}: {tight:e} then {tighter:e}");
    }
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
    let sources = Sources::new([("v1", step(1.0, 0.0, 1e-9))]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(1e-6, 500e-6);
        tran.method = method;
        let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
            .unwrap()
            .run()
            .unwrap();
        let e = error(&result, "i(l1)", |t| (1.0 - (-t * r / l).exp()) / r);
        assert!(e < 2e-5, "{method:?}: {e:e}");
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
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "a", r)
        .inductor("l1", "a", "b", l)
        .capacitor("c1", "b", "0", c);
    let assembly = circuit.assemble().unwrap();
    let sources = Sources::new([("v1", step(1.0, 0.0, 1e-9))]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-9, 300e-6);
        tran.method = method;
        let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
            .unwrap()
            .run()
            .unwrap();
        let e_v = error(&result, "v(b)", voltage);
        let e_i = error(&result, "i(l1)", current);
        assert!(e_v < 5e-3, "{method:?}: {e_v:e} at {:?}", worst_at(&result, "v(b)", voltage));
        assert!(e_i < 3e-6, "{method:?}: {e_i:e} at {:?}", worst_at(&result, "i(l1)", current));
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
        .inductor("l2", "b", "c", l2)
        .voltage_source("v2", "c", "0", 0.0)
        .coupling("k1", "l1", "l2", k);
    let assembly = circuit.assemble().unwrap();
    let sources = Sources::new([("v1", step(1.0, 0.0, 1e-9))]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-9, 200e-6);
        tran.method = method;
        let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
            .unwrap()
            .run()
            .unwrap();
        let i1 = result.signal("i(l1)").unwrap();
        let i2 = result.signal("i(l2)").unwrap();
        let e = result
            .times()
            .iter()
            .zip(&i1)
            .zip(&i2)
            .map(|((&t, &a), &b)| {
                let exact = (1.0 - (-t * r / effective).exp()) / r;
                (a - exact).abs().max((b + mutual / l2 * exact).abs())
            })
            .fold(0.0, f64::max);
        let worst = result
            .times()
            .iter()
            .zip(&i1)
            .zip(&i2)
            .map(|((&t, &a), &b)| ((a - (1.0 - (-t * r / effective).exp()) / r).abs().max((b + mutual / l2 * (1.0 - (-t * r / effective).exp()) / r).abs()), t))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        assert!(e < 1e-6, "{method:?}: {e:e} at {worst:?} last i1={} i2={} exact={}", i1[i1.len() - 1], i2[i2.len() - 1], (1.0 - (-result.times()[result.times().len() - 1] * r / effective).exp()) / r);
    }
}

/// The RC low-pass driven by a 10 kHz sine from rest, with every step the
/// ceiling `h`: the largest error of `v(out)` against the exact response.
fn sine_error(method: Method, h: f64) -> f64 {
    let (r, c): (f64, f64) = (10e3, 1e-9);
    let tau = r * c;
    let omega = 2.0 * PI * 1e4;
    let assembly = rc_circuit().assemble().unwrap();
    let mut tran = Tran::new(h, 1000.0 * h);
    tran.tmax = Some(h);
    tran.method = method;
    tran.reltol = 1e3;
    let sources = Sources::new([("v1", Waveform::sin(0.0, 1.0, Some(1e4), None, None, None, 1.0).unwrap())]);
    let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(result.rejected(), 0, "the loose tolerance never rejects");
    error(&result, "v(out)", |t| {
        ((omega * t).sin() - omega * tau * (omega * t).cos() + omega * tau * (-t / tau).exp())
            / (1.0 + (omega * tau) * (omega * tau))
    })
}

#[test]
fn the_order_of_convergence_is_two_at_fixed_steps() {
    let h = 2e-7;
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
        TranError::StepTooSmall { time, worst, .. } | TranError::TooManyRejections { time, worst } => {
            (*time, worst)
        }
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
    let sources = Sources::new([("v1", step(1.0, 10e-6, 1e-9))]);
    let mut analysis = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default()).unwrap();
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
    for text in [
        include_str!("../../corpus/decks/generic/rc-step-tran.spice"),
        include_str!("../../corpus/decks/generic/rlc-ringdown-tran.spice"),
        include_str!("transient_decks/coupled-inductors-tran.sp"),
        include_str!("transient_decks/wave-exp.sp"),
    ] {
        let deck = deck(text);
        let mut analysis =
            TransientAnalysis::new(&deck.assembly, deck.tran, &deck.sources, &deck.initial).unwrap();
        analysis.step().unwrap();
        analysis.step().unwrap();
        let (points, count) = counted(|| {
            let mut n = 0;
            while analysis.step().unwrap().is_some() {
                n += 1;
            }
            n
        });
        assert_eq!(count, 0, "{}: a step allocated", text.lines().next().unwrap());
        assert!(points > 10);
    }
}
