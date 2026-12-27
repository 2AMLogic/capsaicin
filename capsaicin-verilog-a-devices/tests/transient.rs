//! The device path of the generated capacitor: `ChargeHistory` turns the
//! block's resistive part and its charge, with the history of the accepted
//! points, into the terminal current over a prescribed voltage waveform,
//! as `docs/transient.md`, "The device path", states it.
//!
//! The rule is each of the three: backward Euler, the trapezoidal rule and
//! Gear-2. The initial history is the charge at the initial voltages with
//! a zero derivative, an operating point. Only an accepted trial advances
//! the history: the trials of a time point, repeated or rejected, read it
//! and leave it as it was. The tolerances are written beside each check.

mod common;

use capsaicin::newton::Block;
use capsaicin::transient::{ChargeHistory, Rule, Trial};
use capsaicin_verilog_a_devices::generated::smoke_capacitor::{
    SmokeCapacitor, SmokeCapacitorInstance,
};
use capsaicin_verilog_a_devices::Argument;

const RULES: [Rule; 3] = [Rule::BackwardEuler, Rule::Trapezoidal, Rule::Gear2];

/// One instance of the capacitor: its capacitance in farads, its leak in
/// siemens and its temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lane {
    c: f64,
    leak: f64,
    temperature: f64,
}

impl Lane {
    fn new(c: f64, leak: f64) -> Self {
        Self {
            c,
            leak,
            temperature: 300.15,
        }
    }
}

fn block(lanes: &[Lane]) -> SmokeCapacitor {
    let instances: Vec<_> = lanes
        .iter()
        .map(|lane| {
            SmokeCapacitorInstance::bind(
                lane.temperature,
                &[
                    ("c", Argument::from(lane.c)),
                    ("leak", Argument::from(lane.leak)),
                ],
            )
            .unwrap()
        })
        .collect();
    SmokeCapacitor::from_instances(&instances).unwrap()
}

/// The `a0` of a step `h` after a step `h1` under `rule` at `order`, from
/// the table of `docs/transient.md`, "Companion equations".
fn a0(rule: Rule, order: usize, h: f64, h1: f64) -> f64 {
    match (rule, order) {
        (_, 1) => 1.0 / h,
        (Rule::Trapezoidal, _) => 2.0 / h,
        (Rule::Gear2, _) => (1.0 + 2.0 * h / h1) / ((1.0 + h / h1) * h),
        (Rule::BackwardEuler, _) => unreachable!("backward Euler stays at order one"),
    }
}

/// Runs `lanes` instances over the voltages `voltage(lane, terminal, k)` at
/// the times `times`, by `rule`, and gives the trial of every point in
/// order. The path restarts after the accepted point at each time in
/// `restarts`: the step that leaves such a point, a corner, is the first of
/// the two backward Euler steps.
fn run(
    lanes: &[Lane],
    rule: Rule,
    times: &[f64],
    restarts: &[f64],
    voltage: impl Fn(usize, usize, usize) -> f64,
) -> (ChargeHistory, Vec<Trial>) {
    let block = block(lanes);
    let mut history = ChargeHistory::new(block.terminals(), lanes.len(), rule);
    let mut trial = Trial::new(block.terminals(), lanes.len());
    let mut points = Vec::with_capacity(times.len());
    for (k, &time) in times.iter().enumerate() {
        let v = common::voltages(lanes.len(), 2, |lane, terminal| voltage(lane, terminal, k));
        history.linearize(&block, time, &v, 0.0, &mut trial);
        points.push(trial.clone());
        history.accept(&trial);
        if restarts.contains(&time) {
            history.restart();
        }
    }
    (history, points)
}

/// The first point is an operating point: `dq/dt` is zero whatever the
/// charge, the conductance is the leak alone, and what is accepted is the
/// charge at the initial voltage with a zero derivative.
#[test]
fn the_initial_point_is_an_operating_point() {
    let lanes = [Lane::new(1.0e-12, 1.0e-9), Lane::new(2.2e-9, 0.0)];
    let block = block(&lanes);
    for rule in RULES {
        let history = ChargeHistory::new(2, 2, rule);
        let mut trial = Trial::new(2, 2);
        assert_eq!(history.order(), 1);
        assert_eq!(history.accepted_time(), None);
        let v = [0.8, 0.3, 1.1, -0.2];
        history.linearize(&block, 1.0e-9, &v, 0.0, &mut trial);
        for lane in 0..2 {
            let voltage = v[lane] - v[2 + lane];
            assert_eq!(trial.derivative(0, lane), 0.0, "{rule:?}");
            assert_eq!(trial.derivative(1, lane), 0.0);
            assert_eq!(trial.current(0, lane), lanes[lane].leak * voltage);
            assert_eq!(trial.conductance(0, 0, lane), lanes[lane].leak);
            assert_eq!(trial.conductance(0, 1, lane), -lanes[lane].leak);
            assert_eq!(trial.charges().charge(0, lane), lanes[lane].c * voltage);
            assert_eq!(trial.charges().capacitance(0, 0, lane), lanes[lane].c);
        }
        assert!(trial.is_finite(0) && trial.is_finite(1));
        let mut history = history;
        history.accept(&trial);
        for lane in 0..2 {
            let voltage = v[lane] - v[2 + lane];
            assert_eq!(
                history.accepted_charge(0, lane),
                Some(lanes[lane].c * voltage)
            );
            assert_eq!(history.accepted_derivative(0, lane), Some(0.0));
        }
        assert_eq!(history.accepted_time(), Some(1.0e-9));
        assert_eq!(
            history.accepted_steps(),
            0,
            "the initial point is not a step"
        );
    }
}

/// A ramp charges the capacitor with `c` times the slope: the current
/// into `p` is `leak v + c s`, `dq/dt` is `c s`, and the conductance is
/// `leak + a0 c` for the `a0` of the rule and the order. The order is one
/// for two steps, then two. Tolerance: 1e-13 relative of `c s`, the
/// rounding of `a0 q + a1 q_n`; the largest deviation measured is 3e-16
/// (2026-12-27).
#[test]
fn a_ramp_charges_the_capacitor_with_c_times_the_slope() {
    let lanes = [Lane::new(1.0e-12, 1.0e-9), Lane::new(3.3e-9, 0.0)];
    let (h, slope, v0) = (1.0e-9, 2.0e8, 0.25);
    for rule in RULES {
        let times: Vec<f64> = (0..=6).map(|k| k as f64 * h).collect();
        let (history, points) = run(&lanes, rule, &times, &[], |lane, terminal, k| {
            let v = match lane {
                0 => v0 + slope * times[k],
                _ => -(slope / 4.0) * times[k],
            };
            if terminal == 0 {
                v + 0.37
            } else {
                0.37 - k as f64 * 1.0e-3
            }
        });
        for (k, trial) in points.iter().enumerate() {
            for (lane, instance) in lanes.iter().enumerate() {
                // `n` moves too, by -1 mV a step.
                let s = if lane == 0 { slope } else { -slope / 4.0 } + 1.0e-3 / h;
                let expected = if k == 0 { 0.0 } else { instance.c * s };
                let voltage = trial.charges().charge(0, lane) / instance.c;
                let order = if rule == Rule::BackwardEuler || k <= 2 {
                    1
                } else {
                    2
                };
                assert!(
                    (trial.derivative(0, lane) - expected).abs() <= 1e-13 * expected.abs(),
                    "{rule:?} step {k} lane {lane}: dq/dt {} against {expected:e}",
                    trial.derivative(0, lane)
                );
                assert!(
                    (trial.current(0, lane) - (lanes[lane].leak * voltage + expected)).abs()
                        <= 1e-13 * expected.abs() + 1e-22
                );
                assert_eq!(trial.derivative(1, lane), -trial.derivative(0, lane));
                // The initial point has no companion: no `a0 c`.
                let a0 = if k == 0 { 0.0 } else { a0(rule, order, h, h) };
                assert!(
                    (trial.conductance(0, 0, lane) - (instance.leak + a0 * instance.c)).abs()
                        <= 1e-13 * (a0 * instance.c).abs().max(instance.leak),
                    "{rule:?} step {k}: the conductance carries a0 c"
                );
            }
        }
        assert_eq!(
            history.order(),
            if rule == Rule::BackwardEuler { 1 } else { 2 }
        );
    }
}

/// The orders of the rules, on the polynomial voltage `v = A (t/T)^n`
/// over one lane: the charge is `c v`, its derivative
/// `n c A t^(n-1) / T^n`. Every rule takes two backward Euler steps first.
///
/// - On a quadratic voltage (`n = 2`) backward Euler is off by exactly
///   `-c A h / T²` at every step: a difference over a step gives the slope
///   at the middle of the step. Gear-2 is exact from its third step on, as
///   `(3/2, -2, 1/2) / h` is on a quadratic charge. The trapezoidal rule
///   carries the error of its backward Euler start with it, alternating in
///   sign: each step negates the error of the one before, so the error has
///   the magnitude `c A h / T²` of the start at every later step. The three
///   are checked to 1e-12 of the largest derivative, `2 c A / T`: the
///   rounding the trapezoidal rule's recursion accumulates, which never
///   dies out, is 2.5e-14 of it over 40 steps and 1.2e-13 over 80
///   (2026-12-27), and the others' is below 1e-16.
/// - On a cubic one (`n = 3`) the start error is of order `h²` and the
///   largest error of backward Euler halves with the step, while that of
///   the trapezoidal rule and of Gear-2 quarters: the ratios lie within a
///   tenth of 2 and of 4; measured (2026-12-27) 1.99, 4.00 and 4.00.
#[test]
fn the_rules_have_their_orders() {
    let lane = Lane::new(1.0e-12, 0.0);
    let (amplitude, period) = (1.0, 1.0e-6);
    let voltage = |t: f64, n: i32| amplitude * (t / period).powi(n);
    let exact = |t: f64, n: i32| lane.c * amplitude * f64::from(n) * t.powi(n - 1) / period.powi(n);
    let times = |steps: usize| -> Vec<f64> {
        (0..=steps)
            .map(|k| period * k as f64 / steps as f64)
            .collect()
    };
    for steps in [40usize, 80] {
        let h = period / steps as f64;
        let times = times(steps);
        let start = lane.c * amplitude * h / period.powi(2);
        let rounding = 1e-12 * 2.0 * lane.c * amplitude / period;
        for rule in RULES {
            let (_, points) = run(
                std::slice::from_ref(&lane),
                rule,
                &times,
                &[],
                |_, terminal, k| {
                    if terminal == 0 {
                        voltage(times[k], 2)
                    } else {
                        0.5
                    }
                },
            );
            for (k, trial) in points.iter().enumerate().skip(2) {
                let error = trial.derivative(0, 0) - exact(times[k], 2);
                match rule {
                    Rule::BackwardEuler => {
                        assert!((error + start).abs() < rounding, "{rule:?} {k}: {error:e}");
                    }
                    Rule::Trapezoidal => {
                        let alternating = if k % 2 == 0 { -start } else { start };
                        assert!(
                            (error - alternating).abs() < rounding,
                            "{rule:?} {k}: {error:e} against {alternating:e}"
                        );
                    }
                    // The third step is Gear-2's first: the second is
                    // still backward Euler.
                    Rule::Gear2 if k >= 3 => {
                        assert!(error.abs() < rounding, "{rule:?} {k}: {error:e}");
                    }
                    Rule::Gear2 => {}
                }
            }
        }
    }
    let mut worst = [[0.0_f64; 3]; 2];
    for (index, steps) in [40usize, 80].into_iter().enumerate() {
        let times = times(steps);
        for (r, rule) in RULES.into_iter().enumerate() {
            let (_, points) = run(
                std::slice::from_ref(&lane),
                rule,
                &times,
                &[],
                |_, terminal, k| {
                    if terminal == 0 {
                        voltage(times[k], 3)
                    } else {
                        0.0
                    }
                },
            );
            for (k, trial) in points.iter().enumerate().skip(2) {
                worst[index][r] =
                    worst[index][r].max((trial.derivative(0, 0) - exact(times[k], 3)).abs());
            }
        }
    }
    for r in 0..3 {
        let ratio = worst[0][r] / worst[1][r];
        let expected = if r == 0 { 2.0 } else { 4.0 };
        assert!(
            (ratio - expected).abs() < 0.1 * expected,
            "{:?}: the error ratio {ratio} is not {expected}",
            RULES[r]
        );
    }
}

/// Repeated or rejected trials leave the accepted history unchanged: a
/// history is equal, as a value, after a rejected step of another length
/// and two trials at one time; each of those trials equals the one a fresh
/// history gives at the same point; and the step taken afterwards is the
/// same as the one a history that never saw the rejected trials takes.
#[test]
fn repeated_or_rejected_trials_leave_the_accepted_history_unchanged() {
    let lanes = [Lane::new(1.0e-12, 1.0e-9), Lane::new(2.0e-12, 1.0e-6)];
    let block = block(&lanes);
    let (h, slope) = (1.0e-9, 1.0e8);
    let voltage = |k: usize, lane: usize, terminal: usize| -> f64 {
        let v = (lane + 1) as f64 * slope * h * k as f64 + lane as f64 * 0.1;
        if terminal == 0 {
            v
        } else {
            -0.05 * f64::from(k as i32)
        }
    };
    for rule in RULES {
        let mut history = ChargeHistory::new(2, 2, rule);
        let mut trial = Trial::new(2, 2);
        for k in 0..=3 {
            history.linearize(
                &block,
                h * k as f64,
                &common::voltages(2, 2, |lane, terminal| voltage(k, lane, terminal)),
                0.0,
                &mut trial,
            );
            history.accept(&trial);
        }
        let before = history.clone();
        // A rejected step of three lengths, then the proposed step twice.
        let rejected = common::voltages(2, 2, |lane, terminal| voltage(6, lane, terminal));
        history.linearize(&block, 6.0 * h, &rejected, 0.0, &mut trial);
        let large = trial.clone();
        let proposed = common::voltages(2, 2, |lane, terminal| voltage(4, lane, terminal));
        let mut first = Trial::new(2, 2);
        history.linearize(&block, 4.0 * h, &proposed, 0.0, &mut first);
        history.linearize(&block, 4.0 * h, &proposed, 0.0, &mut trial);
        assert_eq!(trial, first, "{rule:?}: the same trial twice");
        assert_eq!(
            history, before,
            "{rule:?}: the accepted history is unchanged"
        );
        // The accepted point is still the ramp's fourth: its current is
        // `c` times the slope of `p` over `n`, under every rule.
        for (lane, instance) in lanes.iter().enumerate() {
            let expected = instance.c * ((lane + 1) as f64 * slope + 0.05 / h);
            let accepted = history.accepted_derivative(0, lane).unwrap();
            assert!(
                (accepted - expected).abs() < 1e-13 * expected.abs(),
                "{rule:?}"
            );
            assert_eq!(history.accepted_time(), Some(3.0 * h));
        }
        // A fresh history, fed the same accepted points only, gives the
        // same trial at 4h; and after accepting, both agree.
        let mut fresh = before.clone();
        let mut direct = Trial::new(2, 2);
        fresh.linearize(&block, 4.0 * h, &proposed, 0.0, &mut direct);
        assert_eq!(trial, direct, "{rule:?}");
        history.accept(&trial);
        fresh.accept(&trial);
        assert_eq!(history, fresh);
        assert_ne!(large, trial, "the rejected step had another current");
        assert!(large.time() > trial.time());
        // A trial that does not advance time is refused.
        let stalled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            history.linearize(&block, 4.0 * h, &proposed, 0.0, &mut trial);
        }));
        assert!(
            stalled.is_err(),
            "{rule:?}: a trial at the accepted time panics"
        );
    }
}

/// The net terminal charge and the net terminal current are zero at every
/// evaluated point of a run: the charge into `p` is the charge out of `n`,
/// and the currents, resistive and from the charge, cancel between the
/// terminals.
#[test]
fn net_terminal_charge_and_current_are_zero_at_every_evaluated_point() {
    let lanes = [
        Lane::new(1.0e-12, 1.0e-9),
        Lane::new(3.3e-9, 2.5e-6),
        Lane::new(1.0e-15, 0.0),
    ];
    let (h, frequency) = (1.0e-9, 3.0e8);
    let times: Vec<f64> = (0..=40).map(|k| k as f64 * h).collect();
    for rule in RULES {
        let (_, points) = run(&lanes, rule, &times, &[20.0 * h], |lane, terminal, k| {
            let t = times[k];
            let v = (lane + 1) as f64 * 0.7 * (2.0 * std::f64::consts::PI * frequency * t).sin()
                + 0.1 * t / h;
            if terminal == 0 {
                v
            } else {
                -0.3
            }
        });
        for trial in &points {
            for lane in 0..lanes.len() {
                let net_charge = trial.charges().charge(0, lane) + trial.charges().charge(1, lane);
                let net_current = trial.current(0, lane) + trial.current(1, lane);
                assert_eq!(net_charge, 0.0, "{rule:?}");
                assert_eq!(net_current, 0.0, "{rule:?}: {}", trial.current(0, lane));
                for terminal in 0..2 {
                    assert_eq!(
                        trial.charges().capacitance(terminal, 0, lane)
                            + trial.charges().capacitance(terminal, 1, lane),
                        0.0
                    );
                    assert_eq!(
                        trial.conductance(terminal, 0, lane) + trial.conductance(terminal, 1, lane),
                        0.0
                    );
                }
                assert!(trial.is_finite(lane));
            }
        }
    }
}

/// Instances with different capacitances and different voltage histories
/// in one block equal the same instances evaluated alone, to the bit, in
/// the current, the conductance, `dq/dt` and the charge, under every rule
/// and at the lane counts 1, 2, 3, 5, 8 and 13. The path groups lanes in
/// no fixed width, so a partially occupied last group of any width up to 8
/// is covered.
#[test]
fn instances_with_different_histories_in_one_block_equal_their_solo_runs() {
    let all = [
        Lane::new(1.0e-12, 1.0e-9),
        Lane::new(3.3e-9, 0.0),
        Lane::new(4.7e-11, 2.5e-6),
        Lane::new(1.0e-15, 1.0e-3),
        Lane::new(2.2e-12, 0.0),
        Lane::new(1.0e-10, 1.0e-12),
        Lane::new(6.8e-9, 5.0e-5),
    ];
    let (h, frequency) = (1.0e-9, 2.5e8);
    let mut times = Vec::new();
    let mut time = 0.0;
    // Steps of two lengths, so Gear-2 sees a changing ratio.
    for k in 0..30 {
        times.push(time);
        time += if k % 3 == 0 { h } else { 0.4 * h };
    }
    let waveform = |lane: usize, terminal: usize, k: usize| -> f64 {
        let t = times[k];
        let v = (lane + 1) as f64
            * 0.5
            * (2.0 * std::f64::consts::PI * frequency * (lane + 1) as f64 * t).sin()
            + lane as f64 * 1.0e7 * t
            + (lane % 3) as f64 * 0.2;
        if terminal == 0 {
            v
        } else {
            -0.1 * f64::from(lane as i32)
        }
    };
    for rule in RULES {
        for lanes in [1usize, 2, 3, 5, 8, 13] {
            let picked: Vec<Lane> = (0..lanes).map(|k| all[k % all.len()]).collect();
            let (_, together) = run(&picked, rule, &times, [times[10]].as_slice(), waveform);
            for (index, lane) in picked.iter().enumerate() {
                let (_, alone) = run(
                    std::slice::from_ref(lane),
                    rule,
                    &times,
                    &[times[10]],
                    |l, terminal, k| {
                        assert_eq!(l, 0);
                        waveform(index, terminal, k)
                    },
                );
                for (k, (mixed, solo)) in together.iter().zip(&alone).enumerate() {
                    let context = format!("{rule:?}, {lanes} lanes, lane {index}, step {k}");
                    assert_eq!(
                        mixed.derivative(0, index).to_bits(),
                        solo.derivative(0, 0).to_bits(),
                        "{context}: dq/dt"
                    );
                    assert_eq!(
                        mixed.current(0, index).to_bits(),
                        solo.current(0, 0).to_bits(),
                        "{context}: current"
                    );
                    assert_eq!(
                        mixed.current(1, index).to_bits(),
                        solo.current(1, 0).to_bits(),
                        "{context}"
                    );
                    assert_eq!(
                        mixed.charges().charge(0, index).to_bits(),
                        solo.charges().charge(0, 0).to_bits(),
                        "{context}: charge"
                    );
                    for other in 0..2 {
                        assert_eq!(
                            mixed.conductance(0, other, index),
                            solo.conductance(0, other, 0),
                            "{context}"
                        );
                        assert_eq!(
                            mixed.charges().capacitance(0, other, index),
                            solo.charges().capacitance(0, other, 0),
                            "{context}"
                        );
                    }
                }
            }
        }
    }
}

/// A restart takes backward Euler from the last accepted point: at the
/// corner where a voltage starts to ramp, the trapezoidal rule without a
/// restart averages the derivative before the corner, zero, with the one
/// after, and gives twice the slope's current; with a restart it gives
/// `c s`, and so does the second step after it, before order two returns.
#[test]
fn a_restart_takes_backward_euler_from_the_last_accepted_point() {
    let lane = Lane::new(1.0e-12, 0.0);
    let (h, slope) = (1.0e-9, 1.0e8);
    let v = |k: usize| {
        if k <= 2 {
            0.0
        } else {
            slope * h * (k - 2) as f64
        }
    };
    let times: Vec<f64> = (0..=6).map(|k| k as f64 * h).collect();
    let (_, plain) = run(
        std::slice::from_ref(&lane),
        Rule::Trapezoidal,
        &times,
        &[],
        |_, terminal, k| {
            if terminal == 0 {
                v(k)
            } else {
                0.0
            }
        },
    );
    assert_eq!(plain[2].derivative(0, 0), 0.0);
    let twice = 2.0 * lane.c * slope;
    assert!((plain[3].derivative(0, 0) - twice).abs() < 1e-12 * twice);
    let (_, restarted) = run(
        std::slice::from_ref(&lane),
        Rule::Trapezoidal,
        &times,
        &[times[2]],
        |_, terminal, k| {
            if terminal == 0 {
                v(k)
            } else {
                0.0
            }
        },
    );
    let expected = lane.c * slope;
    for (k, trial) in restarted.iter().enumerate().skip(3) {
        assert!(
            (trial.derivative(0, 0) - expected).abs() < 1e-12 * expected,
            "step {k}"
        );
    }
    // The restart leaves the accepted point and lowers the order.
    let block = block(std::slice::from_ref(&lane));
    let mut history = ChargeHistory::new(2, 1, Rule::Trapezoidal);
    let mut trial = Trial::new(2, 1);
    for (k, &time) in times.iter().enumerate().take(4) {
        history.linearize(&block, time, &[v(k), 0.0], 0.0, &mut trial);
        history.accept(&trial);
    }
    assert_eq!(history.order(), 2);
    let before = history.clone();
    history.restart();
    assert_eq!(history.order(), 1);
    assert_eq!(history.accepted_steps(), 0);
    assert_eq!(history.accepted_time(), before.accepted_time());
    assert_eq!(history.accepted_charge(0, 0), before.accepted_charge(0, 0));
}

/// A lane whose charge overflows is detectable through the trial and
/// changes no other lane: its current is not finite, and the lanes beside
/// it keep the current of their solo runs.
#[test]
fn a_lane_whose_charge_overflows_is_detectable_through_the_path() {
    let lanes = [
        Lane::new(1.0e-12, 0.0),
        Lane::new(1.0e308, 0.0),
        Lane::new(2.0e-12, 1.0e-9),
    ];
    let (h, slope) = (1.0e-9, 1.0e9);
    let times: Vec<f64> = (0..=4).map(|k| k as f64 * h).collect();
    let waveform = |lane: usize, terminal: usize, k: usize| -> f64 {
        let v = slope * h * (k + 1) as f64 * (lane + 1) as f64;
        if terminal == 0 {
            v
        } else {
            0.0
        }
    };
    let (_, points) = run(&lanes, Rule::Trapezoidal, &times, &[], waveform);
    for (k, trial) in points.iter().enumerate() {
        assert!(!trial.is_finite(1), "step {k}");
        assert!(!trial.charges().is_finite(1));
        for lane in [0usize, 2] {
            assert!(trial.is_finite(lane), "step {k}, lane {lane}");
        }
    }
    for lane in [0usize, 2] {
        let (_, alone) = run(
            std::slice::from_ref(&lanes[lane]),
            Rule::Trapezoidal,
            &times,
            &[],
            |l, terminal, k| {
                assert_eq!(l, 0);
                waveform(lane, terminal, k)
            },
        );
        for (k, (mixed, solo)) in points.iter().zip(&alone).enumerate() {
            assert_eq!(
                mixed.current(0, lane),
                solo.current(0, 0),
                "step {k}, lane {lane}"
            );
            assert_eq!(mixed.derivative(0, lane), solo.derivative(0, 0));
        }
    }
}

#[test]
fn the_path_refuses_a_mismatched_voltage_vector_trial_or_time() {
    let two_lanes = block(&[Lane::new(1.0e-12, 0.0), Lane::new(1.0e-12, 0.0)]);
    let mut history = ChargeHistory::new(2, 2, Rule::Gear2);
    let refused = |what: &str, call: &mut dyn FnMut()| {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call));
        assert!(result.is_err(), "{what} is refused");
    };
    let mut trial = Trial::new(2, 2);
    refused("a short voltage vector", &mut || {
        history.linearize(&two_lanes, 0.0, &[0.0; 3], 0.0, &mut trial)
    });
    let mut short = Trial::new(2, 1);
    refused("a trial with one lane", &mut || {
        history.linearize(&two_lanes, 0.0, &[0.0; 4], 0.0, &mut short)
    });
    refused("accepting a trial of another shape", &mut || {
        history.accept(&short)
    });
    history.linearize(&two_lanes, 0.0, &[0.0; 4], 0.0, &mut trial);
    history.accept(&trial);
    refused("a trial at the accepted time", &mut || {
        history.linearize(&two_lanes, 0.0, &[0.0; 4], 0.0, &mut trial)
    });
    refused("a trial before the accepted time", &mut || {
        history.linearize(&two_lanes, -1.0, &[0.0; 4], 0.0, &mut trial)
    });
    assert_eq!(
        history.accepted_time(),
        Some(0.0),
        "no refused call changed it"
    );
}

#[test]
#[should_panic(expected = "smoke_capacitor: 2 instances, 1 lanes bound")]
fn a_block_with_too_few_bound_instances_rejects_the_trial() {
    let one_lane = block(&[Lane::new(1.0e-12, 0.0)]);
    let history = ChargeHistory::new(2, 2, Rule::BackwardEuler);
    history.linearize(&one_lane, 0.0, &[0.0; 4], 0.0, &mut Trial::new(2, 2));
}

#[test]
fn a_history_can_evaluate_a_prefix_of_the_bound_instances() {
    let two_lanes = block(&[Lane::new(1.0e-12, 0.0), Lane::new(3.0e-12, 0.0)]);
    let mut history = ChargeHistory::new(2, 1, Rule::BackwardEuler);
    let mut trial = Trial::new(2, 1);
    history.linearize(&two_lanes, 0.0, &[3.0, 1.0], 0.0, &mut trial);
    history.accept(&trial);
    assert_eq!(history.accepted_charge(0, 0), Some(2.0e-12));
    assert_eq!(history.accepted_charge(1, 0), Some(-2.0e-12));
}

/// A constant waveform draws no current from the charge, exactly, at any
/// bias and under unequal steps: the companion reads charge differences.
#[test]
fn a_biased_plateau_draws_exactly_no_current_under_unequal_steps() {
    let lanes = [Lane::new(1.0e-6, 0.0), Lane::new(3.3e-9, 0.0)];
    let times = [0.0, 1e-12, 2e-12, 4e-12, 7e-12, 1.7e-11, 1.8e-11];
    for rule in RULES {
        let (_, points) = run(&lanes, rule, &times, &[], |lane, terminal, _| {
            if terminal == 0 {
                1.0 + 0.7 * lane as f64
            } else {
                0.0
            }
        });
        for (k, trial) in points.iter().enumerate() {
            for lane in 0..2 {
                assert_eq!(trial.derivative(0, lane), 0.0, "{rule:?} point {k}");
                assert_eq!(trial.current(0, lane), 0.0, "{rule:?} point {k}");
            }
        }
    }
}

/// An accept or a restart makes every earlier trial stale, and a time that
/// is not finite gives no trial.
#[test]
fn stale_trials_and_non_finite_times_are_refused() {
    let block = block(&[Lane::new(1.0, 0.0)]);
    let refused = |call: &mut dyn FnMut()| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).is_err()
    };
    let mut history = ChargeHistory::new(2, 1, Rule::Trapezoidal);
    let mut trial = Trial::new(2, 1);
    assert!(refused(&mut || history.accept(&trial)), "never linearized");
    history.linearize(&block, 0.0, &[0.0, 0.0], 0.0, &mut trial);
    history.accept(&trial);
    assert!(refused(&mut || history.accept(&trial)), "accepted twice");

    let mut later = Trial::new(2, 1);
    history.linearize(&block, 2.0, &[4.0, 0.0], 0.0, &mut later);
    history.linearize(&block, 1.0, &[1.0, 0.0], 0.0, &mut trial);
    history.accept(&trial);
    let before = history.clone();
    assert!(refused(&mut || history.accept(&later)), "before an accept");

    history.linearize(&block, 2.0, &[4.0, 0.0], 0.0, &mut later);
    history.restart();
    assert!(refused(&mut || history.accept(&later)), "before a restart");

    for time in [f64::INFINITY, f64::NAN] {
        assert!(
            refused(&mut || history.linearize(&block, time, &[0.0, 0.0], 0.0, &mut trial)),
            "{time}"
        );
    }
    assert_eq!(history.accepted_time(), before.accepted_time());
    let first = ChargeHistory::new(2, 1, Rule::Gear2);
    assert!(
        refused(&mut || first.linearize(&block, f64::INFINITY, &[0.0, 0.0], 0.0, &mut trial)),
        "the initial point too"
    );
}

#[test]
fn trials_from_independent_or_diverged_histories_are_refused() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let block = block(&[Lane::new(1.0, 0.0)]);
    for clone_history in [false, true] {
        let mut left = ChargeHistory::new(2, 1, Rule::Trapezoidal);
        let mut trial = Trial::new(2, 1);
        left.linearize(&block, 0.0, &[0.0, 0.0], 0.0, &mut trial);
        left.accept(&trial);
        let mut right = if clone_history {
            left.clone()
        } else {
            let mut history = ChargeHistory::new(2, 1, Rule::Trapezoidal);
            assert!(catch_unwind(AssertUnwindSafe(|| history.accept(&trial))).is_err());
            history.linearize(&block, 0.0, &[10.0, 0.0], 0.0, &mut trial);
            history.accept(&trial);
            history
        };
        for time in [1.0, 2.0] {
            left.linearize(&block, time, &[0.0, 0.0], 0.0, &mut trial);
            left.accept(&trial);
            right.linearize(&block, time, &[10.0, 0.0], 0.0, &mut trial);
            right.accept(&trial);
        }

        let mut direct = Trial::new(2, 1);
        left.linearize(&block, 3.0, &[1.0, 0.0], 0.0, &mut trial);
        right.linearize(&block, 3.0, &[1.0, 0.0], 0.0, &mut direct);
        assert_eq!(trial.derivative(0, 0), 2.0);
        assert_eq!(direct.derivative(0, 0), -18.0);
        let before = right.clone();
        assert!(
            catch_unwind(AssertUnwindSafe(|| right.accept(&trial))).is_err(),
            "a trial from another accepted state is refused (cloned: {clone_history})"
        );
        assert_eq!(right, before);
        right.accept(&direct);
        assert_eq!(right.accepted_derivative(0, 0), Some(-18.0));
    }
}

#[test]
fn a_failed_linearization_invalidates_the_reused_trial() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let unbound = block(&[]);
    let capacitor = block(&[Lane::new(1.0, 0.0)]);
    let mut history = ChargeHistory::new(2, 1, Rule::BackwardEuler);
    let mut trial = Trial::new(2, 1);
    history.linearize(&capacitor, 10.0, &[0.0, 0.0], 0.0, &mut trial);
    history.accept(&trial);
    let before = history.clone();

    // Both the step validation and the generated evaluator can panic.
    for (device, time) in [(&capacitor, 8.0), (&unbound, 11.0)] {
        history.linearize(&capacitor, 11.0, &[1.0, 0.0], 0.0, &mut trial);
        assert!(trial.is_finite(0));
        assert!(catch_unwind(AssertUnwindSafe(|| {
            history.linearize(device, time, &[1.0, 0.0], 0.0, &mut trial);
        }))
        .is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| history.accept(&trial))).is_err());
        assert!(!trial.is_finite(0));
        assert_eq!(history, before);
    }

    history.linearize(&capacitor, 11.0, &[1.0, 0.0], 0.0, &mut trial);
    assert!(trial.is_finite(0));
    history.accept(&trial);
    assert_eq!(history.accepted_time(), Some(11.0));
    assert_eq!(history.accepted_derivative(0, 0), Some(1.0));
}
