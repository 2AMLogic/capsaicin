use super::charge::{ChargeHistory, Rule, Trial};
use super::waveform::Waveform;
use super::{companion, Coefficients, InitialConditions, Method, Sources, Tran, TransientAnalysis};
use crate::mna::Circuit;
use crate::newton::{Block, Charges, Linearized};

const H: f64 = 1e-6;

#[test]
fn a_failed_repivot_discards_the_factors_before_the_next_solve() {
    let mut circuit = Circuit::new();
    circuit.resistor("r", "a", "0", 2.0);
    let assembly = circuit.assemble().unwrap();
    let mut analysis = TransientAnalysis::new(
        &assembly,
        Tran::new(H, H),
        &Sources::default(),
        &InitialConditions::default(),
    )
    .unwrap();
    assert!(analysis.numeric.is_some());

    analysis.matrix.clear();
    assert_eq!(
        analysis.solve(H),
        Err(super::TranError::Singular { time: H })
    );
    assert!(analysis.numeric.is_none());

    assembly.stamp_dc_passives(&mut analysis.matrix);
    analysis.matrix.add_rhs(0, 3.0);
    analysis.solve(H).unwrap();
    assert_eq!(analysis.solved, [6.0]);
}

#[test]
fn an_ic_can_supply_the_only_dc_constraint_on_a_capacitor() {
    let mut circuit = Circuit::new();
    circuit.capacitor("c1", "stored", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let initial = InitialConditions {
        nodes: vec![("stored".into(), 2.0)],
        elements: vec![],
    };
    let result = TransientAnalysis::new(
        &assembly,
        Tran::new(H, 50.0 * H),
        &Sources::default(),
        &initial,
    )
    .unwrap()
    .run()
    .unwrap();
    assert!(result.values().iter().all(|v| (v - 2.0).abs() < 1e-12));
}

#[test]
fn a_restart_can_reach_the_very_next_floating_point_time() {
    let mut circuit = Circuit::new();
    circuit.voltage_source("v", "a", "0", 0.0);
    let assembly = circuit.assemble().unwrap();
    let sources = Sources::new([("v", Waveform::pwl(vec![(0.0, 0.0), (H, 1.0)]).unwrap())]);
    let mut analysis = TransientAnalysis::new(
        &assembly,
        Tran::new(H, H.next_up()),
        &sources,
        &InitialConditions::default(),
    )
    .unwrap();
    let result = analysis.run().unwrap();
    assert!(result.times().ends_with(&[H, H.next_up()]));
    assert_eq!(analysis.integration().restarts(), 1);
}

#[test]
fn backward_euler_is_the_first_order_step() {
    let c = Coefficients::new(Method::Trapezoidal, 1, H, H, H);
    assert_eq!(c.a0, 1.0 / H);
    assert_eq!(c.a1, -1.0 / H);
    assert_eq!(c.a2, 0.0);
    assert_eq!(c.kappa, 0.0);
    let gear = Coefficients::new(Method::Gear2, 1, H, H, H);
    assert_eq!(gear, c);
}

#[test]
fn trapezoidal_rule_at_uniform_step() {
    let c = Coefficients::new(Method::Trapezoidal, 2, H, H, H);
    assert!((c.a0 - 2.0 / H).abs() < 1e-9);
    assert!((c.a1 + 2.0 / H).abs() < 1e-9);
    assert_eq!(c.a2, 0.0);
    assert_eq!(c.kappa, 1.0);
}

#[test]
fn gear2_reduces_to_3_2_minus_2_and_a_half_at_uniform_step() {
    let c = Coefficients::new(Method::Gear2, 2, H, H, H);
    assert!((c.a0 * H - 1.5).abs() < 1e-12);
    assert!((c.a1 * H + 2.0).abs() < 1e-12);
    assert!((c.a2 * H - 0.5).abs() < 1e-12);
    assert_eq!(c.kappa, 0.0);
}

#[test]
fn gear2_coefficients_sum_to_zero_on_a_constant() {
    for ratio in [0.25, 0.5, 2.0, 4.0] {
        let h1 = H / ratio;
        let c = Coefficients::new(Method::Gear2, 2, H, h1, h1);
        assert!((c.a0 + c.a1 + c.a2).abs() < 1e-9, "ratio {ratio}");
    }
}

/// The charge form the device path shares is the one the linear analysis
/// integrates by, step for step.
#[test]
fn the_shared_companion_is_the_linear_analysis_coefficients() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        for (h, h1) in [(H, H), (H, 0.3 * H), (0.7 * H, 1.9 * H)] {
            for order in [1, 2] {
                let c = Coefficients::new(method, order, h, h1, h);
                assert_eq!(companion(method, order, h, h1), [c.a0, c.a1, c.a2, c.kappa]);
            }
        }
    }
}

/// A linear capacitor per lane, with no resistive part.
struct Capacitors(Vec<f64>);

impl Block for Capacitors {
    fn terminals(&self) -> usize {
        2
    }
    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
    }
    fn has_charge(&self) -> bool {
        true
    }
    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        out.clear();
        for (lane, c) in self.0.iter().enumerate() {
            let voltage = v[lane] - v[out.lanes() + lane];
            out.set_charge(0, lane, c * voltage);
            out.set_charge(1, lane, -c * voltage);
            out.set_capacitance(0, 0, lane, *c);
            out.set_capacitance(0, 1, lane, -c);
            out.set_capacitance(1, 0, lane, -c);
            out.set_capacitance(1, 1, lane, *c);
        }
    }
}

fn step(history: &mut ChargeHistory, block: &dyn Block, time: f64, v: &[f64], trial: &mut Trial) {
    history.linearize(block, time, v, 0.0, trial);
    history.accept(trial);
}

/// A ramp of 1 V per microsecond charges 1 pF with 1 mA. Every rule gives
/// it, on steps of any length, and the initial point has no current.
#[test]
fn every_rule_integrates_a_ramp_of_charge_exactly() {
    let block = Capacitors(vec![1e-12]);
    for rule in [Rule::BackwardEuler, Rule::Trapezoidal, Rule::Gear2] {
        let mut history = ChargeHistory::new(2, 1, rule);
        let mut trial = Trial::new(2, 1);
        let mut time = 0.0;
        for k in 0..=5 {
            step(&mut history, &block, time, &[time * 1e6, 0.0], &mut trial);
            let expected = if k == 0 { 0.0 } else { 1e-6 };
            assert!(
                (trial.derivative(0, 0) - expected).abs() < 1e-20,
                "{rule:?}"
            );
            assert!((trial.current(0, 0) - expected).abs() < 1e-20);
            assert_eq!(trial.current(1, 0), -trial.current(0, 0));
            assert!(trial.is_finite(0));
            assert_eq!(history.accepted_time(), Some(time));
            time += if k % 2 == 0 { H } else { 0.3 * H };
        }
        assert_eq!(history.accepted_steps(), 5);
        assert_eq!(
            history.order(),
            if rule == Rule::BackwardEuler { 1 } else { 2 }
        );
    }
}

#[test]
fn gear2_keeps_a_constant_charge_finite_after_a_large_step_increase() {
    let block = Capacitors(vec![1e-12]);
    let mut history = ChargeHistory::new(2, 1, Rule::Gear2);
    let mut trial = Trial::new(2, 1);
    for time in [0.0, 1e-160, 2e-160, 1.0] {
        step(&mut history, &block, time, &[1.0, 0.0], &mut trial);
        assert!(trial.is_finite(0));
        assert_eq!(trial.current(0, 0), 0.0);
    }
    let [a0, a1, a2, _] = companion(Method::Gear2, 2, 1.0, 1e-160);
    assert_eq!(a0, 2.0);
    assert_eq!(a1, -1e160);
    assert_eq!(a2, 1e160);
}

/// The order rises from one to two after two accepted steps and falls back
/// at a restart; the trials of a time point leave the history as it was.
#[test]
fn trials_read_the_history_and_only_accept_writes_it() {
    let block = Capacitors(vec![1e-12, 2e-12]);
    let mut history = ChargeHistory::new(2, 2, Rule::Trapezoidal);
    let mut trial = Trial::new(2, 2);
    assert_eq!(history.order(), 1);
    assert_eq!(history.accepted_time(), None);
    assert_eq!(history.accepted_charge(0, 0), None);
    step(&mut history, &block, 0.0, &[0.0; 4], &mut trial);
    assert_eq!(trial.derivative(0, 0), 0.0);
    step(&mut history, &block, H, &[1.0, 0.5, 0.0, 0.0], &mut trial);
    assert_eq!(history.order(), 1);
    step(
        &mut history,
        &block,
        2.0 * H,
        &[2.0, 1.0, 0.0, 0.0],
        &mut trial,
    );
    assert_eq!(history.order(), 2);
    let before = history.clone();
    // A rejected large step, then two trials at the same time: none is
    // accepted, and each sees the same history.
    history.linearize(&block, 4.0 * H, &[4.0, 2.0, 0.0, 0.0], 0.0, &mut trial);
    let large = trial.derivative(0, 0);
    let mut first = Trial::new(2, 2);
    history.linearize(&block, 3.0 * H, &[3.0, 1.5, 0.0, 0.0], 0.0, &mut first);
    history.linearize(&block, 3.0 * H, &[3.0, 1.5, 0.0, 0.0], 0.0, &mut trial);
    assert_eq!(trial, first);
    assert_eq!(history, before);
    // The same step, taken directly: the current is the ramp's, and the
    // rejected trial has left no trace in it.
    let direct = {
        let fresh = before.clone();
        let mut other = Trial::new(2, 2);
        fresh.linearize(&block, 3.0 * H, &[3.0, 1.5, 0.0, 0.0], 0.0, &mut other);
        assert_eq!(fresh, before);
        other
    };
    assert_eq!(trial, direct);
    assert!((large - 1e-6).abs() < 1e-20, "{large:e}");
    history.accept(&trial);
    assert_eq!(history.accepted_time(), Some(3.0 * H));
    assert_eq!(history.accepted_charge(1, 1), Some(-2e-12 * 1.5));
    history.restart();
    assert_eq!(history.order(), 1);
    assert_eq!(history.accepted_steps(), 0);
}

#[test]
fn error_factors_at_uniform_step_are_the_milne_constants() {
    let first = Coefficients::new(Method::Trapezoidal, 1, H, H, H);
    let trap = Coefficients::new(Method::Trapezoidal, 2, H, H, H);
    let gear = Coefficients::new(Method::Gear2, 2, H, H, H);
    assert!((first.error_factor - 1.0 / 3.0).abs() < 1e-12);
    assert!((trap.error_factor - 1.0 / 13.0).abs() < 1e-12);
    assert!((gear.error_factor - 2.0 / 11.0).abs() < 1e-12);
}

fn pulse() -> Waveform {
    Waveform::pulse(0.0, 1.0, None, None, None, None, None, 1e-9, 100e-9).unwrap()
}

#[test]
fn pulse_defaults_come_from_tstep_and_tstop() {
    let Waveform::Pulse {
        td,
        tr,
        tf,
        pw,
        per,
        ..
    } = pulse()
    else {
        panic!("a pulse");
    };
    assert_eq!((td, tr, tf, pw, per), (0.0, 1e-9, 1e-9, 100e-9, 100e-9));
    let step = pulse();
    assert_eq!(step.value(0.0), 0.0);
    assert_eq!(step.value(0.5e-9), 0.5);
    assert_eq!(step.value(1e-9), 1.0);
    assert_eq!(step.next_breakpoint(0.0), Some(1e-9));
    // The default width extends past the period. The next period
    // starts before that nominal falling edge.
    assert_eq!(step.next_breakpoint(1e-9), Some(100e-9));
    assert!(step
        .next_breakpoint(100e-9)
        .is_some_and(|t| (t - 101e-9).abs() < 1e-15));
    assert_eq!(step.value(100e-9), 1.0);
}

#[test]
fn a_periodic_pulse_reports_each_period() {
    let pulse = Waveform::pulse(
        0.0,
        1.0,
        Some(10e-9),
        Some(1e-9),
        Some(1e-9),
        Some(20e-9),
        Some(100e-9),
        1e-9,
        1e-6,
    )
    .unwrap();
    assert_eq!(pulse.value(15e-9), 1.0);
    assert!((pulse.value(31.5e-9) - 0.5).abs() < 1e-12);
    assert_eq!(pulse.value(115e-9), 1.0);
    assert_eq!(pulse.next_breakpoint(0.0), Some(10e-9));
    let near = |a: f64, b: f64| (a - b).abs() < 1e-15;
    assert!(pulse.next_breakpoint(10e-9).is_some_and(|t| near(t, 11e-9)));
    assert!(pulse.next_breakpoint(31e-9).is_some_and(|t| near(t, 32e-9)));
    assert!(pulse
        .next_breakpoint(32e-9)
        .is_some_and(|t| near(t, 110e-9)));
}

#[test]
fn sin_holds_its_phase_value_before_the_delay() {
    let sine = Waveform::sin(
        1.0,
        2.0,
        Some(1e7),
        Some(20e-9),
        Some(5e6),
        Some(90.0),
        100e-9,
    )
    .unwrap();
    assert!((sine.value(0.0) - 3.0).abs() < 1e-12);
    assert!((sine.value(20e-9) - 3.0).abs() < 1e-12);
    let phase = std::f64::consts::PI / 2.0;
    let expected = 1.0
        + 2.0 * (-12.5e-9_f64 * 5e6).exp() * (std::f64::consts::TAU * 1e7 * 12.5e-9 + phase).sin();
    assert!((sine.value(32.5e-9) - expected).abs() < 1e-12);
    assert_eq!(sine.next_breakpoint(0.0), Some(20e-9));
    assert_eq!(sine.next_breakpoint(20e-9), None);
}

#[test]
fn sin_default_frequency_is_one_over_tstop() {
    let sine = Waveform::sin(0.0, 1.0, None, None, None, None, 100e-9).unwrap();
    assert!((sine.value(25e-9) - 1.0).abs() < 1e-12);
}

#[test]
fn exp_defaults_and_corners() {
    let exp = Waveform::exp(0.0, 1.0, None, None, None, None, 1e-9).unwrap();
    assert!(
        matches!(exp, Waveform::Exp { td1, tau1, td2, tau2, .. } if td1 == 1e-9 && tau1 == 1e-9 && td2 == 2e-9 && tau2 == 1e-9)
    );
    let expected = |t: f64| {
        let rise = 1.0 - (-(t - 1e-9) / 1e-9).exp();
        if t < 2e-9 {
            rise
        } else {
            rise - (1.0 - (-(t - 2e-9) / 1e-9).exp())
        }
    };
    assert!((exp.value(1.28e-9) - expected(1.28e-9)).abs() < 1e-12);
    assert!((exp.value(3.28e-9) - expected(3.28e-9)).abs() < 1e-12);
    assert_eq!(exp.value(0.5e-9), 0.0);
    assert_eq!(exp.next_breakpoint(0.0), Some(1e-9));
    assert_eq!(exp.next_breakpoint(1e-9), Some(2e-9));
    assert_eq!(exp.next_breakpoint(2e-9), None);
}

#[test]
fn pwl_interpolates_and_holds_its_ends() {
    let pwl = Waveform::pwl(vec![(0.0, 0.0), (10e-9, 1.0), (20e-9, 1.0), (30e-9, 0.0)]).unwrap();
    assert_eq!(pwl.value(5e-9), 0.5);
    assert_eq!(pwl.value(15e-9), 1.0);
    assert_eq!(pwl.value(25e-9), 0.5);
    assert_eq!(pwl.value(40e-9), 0.0);
    assert_eq!(pwl.next_breakpoint(0.0), Some(10e-9));
    assert_eq!(pwl.next_breakpoint(10e-9), Some(20e-9));
    assert_eq!(pwl.next_breakpoint(30e-9), None);
}

#[test]
fn slopes_select_the_segments_on_each_side_of_a_corner() {
    let pulse = Waveform::pulse(
        0.0,
        2.0,
        Some(0.5),
        Some(0.25),
        Some(0.5),
        Some(0.25),
        Some(0.75),
        1.0,
        2.0,
    )
    .unwrap();
    let slopes = |waveform: &Waveform, t| (waveform.slope(t, false), waveform.slope(t, true));
    assert_eq!(slopes(&pulse, 0.5), (0.0, 8.0));
    assert_eq!(slopes(&pulse, 0.75), (8.0, 0.0));
    assert_eq!(slopes(&pulse, 1.0), (0.0, -4.0));
    // The period truncates the fall, including at the first boundary.
    assert_eq!(slopes(&pulse, 1.25), (-4.0, 8.0));
    assert_eq!(slopes(&pulse, 2.0), (-4.0, 8.0));

    let pwl = Waveform::pwl(vec![(0.0, 0.0), (1.0, 2.0), (1.0, 4.0), (2.0, 3.0)]).unwrap();
    assert_eq!(slopes(&pwl, 0.0), (0.0, 2.0));
    assert_eq!(slopes(&pwl, 1.0), (2.0, -1.0));
    assert_eq!(slopes(&pwl, 2.0), (-1.0, 0.0));
}

#[test]
fn analytic_slopes_include_the_sine_damping_and_exponential_delays() {
    let sine = Waveform::sin(1.0, 2.0, Some(3.0), Some(1.0), Some(5.0), Some(90.0), 2.0).unwrap();
    assert_eq!(sine.slope(1.0, false), 0.0);
    assert!((sine.slope(1.0, true) + 10.0).abs() < 1e-12);
    assert_eq!(sine.slope(1.5, false), sine.slope(1.5, true));

    let exp = Waveform::exp(1.0, 3.0, Some(1.0), Some(0.5), Some(2.0), Some(0.25), 1.0).unwrap();
    assert_eq!(exp.slope(1.0, false), 0.0);
    assert_eq!(exp.slope(1.0, true), 4.0);
    assert!((exp.slope(2.0, false) - 4.0 * (-2.0_f64).exp()).abs() < 1e-15);
    assert!((exp.slope(2.0, true) - exp.slope(2.0, false) + 8.0).abs() < 1e-15);
}

#[test]
fn bad_waveforms_are_refused() {
    let error = Waveform::pwl(vec![(1.0, 0.0), (0.0, 1.0)]).unwrap_err();
    assert_eq!(
        error,
        super::TranError::BadWaveform {
            waveform: "PWL",
            reason: "times that do not decrease"
        }
    );
    assert!(Waveform::pulse(0.0, 1.0, None, None, None, None, None, 0.0, 1.0).is_err());
    assert!(Waveform::pwl(Vec::new()).is_err());
    assert!(Waveform::sin(0.0, 1.0, Some(f64::NAN), None, None, None, 1.0).is_err());
    assert!(Waveform::sin(0.0, f64::INFINITY, None, None, None, None, 1.0).is_err());
    assert!(Waveform::pulse(0.0, 1.0, None, Some(-H), None, None, None, H, 1.0).is_err());
    assert!(Waveform::exp(0.0, 1.0, None, None, None, Some(-H), H).is_err());
}

#[test]
fn the_analysis_visits_every_corner_and_restarts_there() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "a", "0", 0.0)
        .current_source("i1", "0", "a", 0.0);
    let assembly = circuit.assemble().unwrap();
    let pulse = Waveform::pulse(
        0.0,
        1.0,
        Some(1.0),
        Some(0.25),
        Some(0.25),
        Some(0.5),
        Some(3.0),
        1.0,
        6.0,
    )
    .unwrap();
    let pwl = Waveform::pwl(vec![(0.0, 0.0), (1.25, 1.0), (3.0, 0.0)]).unwrap();
    let sources = Sources::new([("v1", pulse), ("i1", pwl)]);
    let mut analysis = TransientAnalysis::new(
        &assembly,
        Tran::new(1.0, 6.0),
        &sources,
        &InitialConditions::default(),
    )
    .unwrap();
    let mut restarts = Vec::new();
    while let Some(point) = analysis.step().unwrap() {
        let time = point.time;
        if time > 0.0 && analysis.integration().depth == 0 {
            restarts.push(time);
        }
    }
    assert_eq!(restarts, [1.0, 1.25, 1.75, 2.0, 3.0, 4.0, 4.25, 4.75, 5.0]);
    assert_eq!(analysis.integration().restarts(), restarts.len());
}

#[test]
fn a_step_that_ends_a_rounding_short_of_a_corner_lands_on_it() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let delay = 1e-9;
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(0.0, 1.0, Some(delay), None, None, None, None, 1e-12, 10e-9).unwrap(),
    )]);
    let mut analysis = TransientAnalysis::new(
        &assembly,
        Tran::new(1e-12, 10e-9),
        &sources,
        &InitialConditions::default(),
    )
    .unwrap();
    analysis.step().unwrap();
    // The endpoint rounds to just below the delay, where the next
    // breakpoint would already be a rounding after the time.
    analysis.state.step = delay.next_down();
    let point = analysis.step().unwrap().unwrap();
    assert_eq!(point.time, delay);
    assert_eq!(analysis.integration().restarts(), 1);
}

#[test]
fn a_source_current_at_round_off_does_not_cut_the_step() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .capacitor("c1", "in", "out", 1e-6)
        .capacitor("c2", "out", "0", 3e-6)
        .resistor("r1", "out", "0", 1e9);
    let assembly = circuit.assemble().unwrap();
    let tran = Tran::new(1e-10, 3e-9);
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            0.0,
            1.0,
            None,
            Some(0.25e-9),
            Some(0.25e-9),
            Some(3e-9),
            Some(1e-9),
            tran.tstep,
            tran.tstop,
        )
        .unwrap(),
    )]);
    let result = TransientAnalysis::new(
        &assembly,
        tran.clone(),
        &sources,
        &InitialConditions::default(),
    )
    .unwrap()
    .run()
    .unwrap();
    // The divider has essentially no source current on the plateau.
    // Subtracting absolute-voltage companion terms used to produce
    // round-off that grew as the step shrank. The run should reach its
    // step ceiling here.
    let plateau = |t: &f64| (0.4e-9..1e-9).contains(t);
    let times = result
        .times()
        .iter()
        .filter(|t| plateau(t))
        .collect::<Vec<_>>();
    assert!(times.len() > 8);
    for pair in times.windows(2) {
        assert!(
            (pair[1] - pair[0] - tran.max_step()).abs() < 1e-15,
            "{:e} {:e}",
            pair[0],
            pair[1]
        );
    }
}

/// The output of the RC low-pass of the module example: a 1 V step in
/// 1 ns, one time constant 10 us, seen for 100 ns.
fn rc_step(method: Method, breakpoints: bool) -> Vec<f64> {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .capacitor("c1", "out", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let mut tran = Tran::new(1e-9, 100e-9);
    tran.method = method;
    tran.breakpoints = breakpoints;
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            0.0, 1.0, None, None, None, None, None, tran.tstep, tran.tstop,
        )
        .unwrap(),
    )]);
    let result = TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default())
        .unwrap()
        .run()
        .unwrap();
    result.signal("v(out)").unwrap()
}

#[test]
fn an_rc_step_charges_toward_one_volt() {
    for method in [Method::Trapezoidal, Method::Gear2] {
        let out = rc_step(method, true);
        let last = out[out.len() - 1];
        assert!((last - 0.0099).abs() < 2e-4, "{method:?}: {last}");
    }
}

#[test]
fn a_waveform_for_an_unknown_source_is_refused() {
    let mut circuit = Circuit::new();
    circuit.voltage_source("v1", "in", "0", 0.0);
    let assembly = circuit.assemble().unwrap();
    let tran = Tran::new(1e-9, 1e-6);
    let sources = Sources::new([(
        "v2",
        Waveform::sin(0.0, 1.0, None, None, None, None, tran.tstop).unwrap(),
    )]);
    assert_eq!(
        TransientAnalysis::new(&assembly, tran, &sources, &InitialConditions::default()).err(),
        Some(super::TranError::UnknownSource {
            source: "v2".to_owned()
        })
    );
}

/// At 1 s a 1e-16 s companion duration rounds away. Keep the node at
/// rest until the last pre-jump point, then lower the ceiling there so
/// this test reaches that condition without a million stationary steps.
#[test]
fn a_jump_uses_the_same_sub_ulp_duration_for_built_in_and_block_charge() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "in", "0", 0.0)
        .capacitor("c1", "in", "mid", 1e-9)
        .nonlinear("c2", ["mid", "0"])
        .resistor("r", "mid", "0", 1e6);
    let assembly = circuit.assemble().unwrap();
    let t = 1.0_f64;
    let jump = Waveform::pwl(vec![(0.0, 0.0), (t.next_down(), 0.0), (t, 1.0)]).unwrap();
    let block = Capacitors(vec![3e-9]);
    let mut run = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(0.1, 1.01),
        &Sources::new([("v", jump)]),
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap();
    while run.step().unwrap().unwrap().time < t.next_down() {}
    run.max_step = 1e-6;
    assert_eq!(t + run.max_step * super::JUMP_STEP, t);
    let mid = assembly.node_unknown("mid").unwrap() as usize;
    let point = run.step().unwrap().unwrap();
    assert_eq!(point.time, t);
    // Series capacitors divide the voltage in inverse proportion to C.
    assert!((point.values[mid] - 0.25).abs() < 1e-12);
    assert_eq!(run.groups[0].history.accepted_time(), Some(t));
    assert!((run.groups[0].history.accepted_charge(0, 0).unwrap() - 0.75e-9).abs() < 1e-20);
}

/// A step with no predictor solves two half steps, and with blocks a
/// restart prediction too, before the whole step is committed. No later
/// step reads that current (the next one is backward Euler), so it does
/// not show in a result and is checked here.
#[test]
fn an_unpredicted_step_commits_the_current_of_the_whole_step() {
    const C: f64 = 1e-9;
    let block = Capacitors(vec![C]);
    let lanes: &[usize] = &[0];
    // A corner at 2 us and a jump at 5 us.
    let drive = Waveform::pwl(vec![
        (0.0, 0.0),
        (2.0 * H, 1.0),
        (5.0 * H, 1.0),
        (5.0 * H, 2.0),
        (10.0 * H, 2.0),
    ])
    .unwrap();
    // With `uic` the first step starts from absolute voltages.
    for (uic, blocks) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "in", "0", 0.0)
            .resistor("r1", "in", "out", 1e3)
            .capacitor("c1", "out", "0", C);
        let placed: &[(&dyn Block, &[usize])] = if blocks {
            circuit.nonlinear("q1", ["out", "0"]);
            &[(&block, lanes)]
        } else {
            &[]
        };
        let assembly = circuit.assemble().unwrap();
        let initial = InitialConditions {
            nodes: if uic {
                vec![("out".into(), 0.5)]
            } else {
                vec![]
            },
            elements: vec![],
        };
        let mut tran = Tran::new(0.1 * H, 10.0 * H);
        tran.uic = uic;
        let sources = Sources::new([("v1", drive.clone())]);
        let mut analysis =
            TransientAnalysis::with_blocks(&assembly, tran, &sources, &initial, placed).unwrap();
        analysis.step().unwrap();
        let mut checked = 0;
        loop {
            let (t, v, depth) = (
                analysis.state.time,
                analysis.state.capacitor_voltage[0],
                analysis.state.depth,
            );
            if analysis.step().unwrap().is_none() {
                break;
            }
            let s = &analysis.state;
            // The current at a jump is that of the jump's own solve.
            if depth > 0 || s.time == 5.0 * H {
                continue;
            }
            let expected = C * (s.capacitor_voltage[0] - v) / (s.time - t);
            let current = s.capacitor_current[0];
            assert!(
                (current - expected).abs() <= 1e-6 * expected.abs() + 1e-12,
                "uic {uic}, blocks {blocks}, t {:e}: {current:e} not {expected:e}",
                s.time
            );
            checked += 1;
        }
        assert!(checked >= 3, "uic {uic}, blocks {blocks}: {checked}");
    }
}
