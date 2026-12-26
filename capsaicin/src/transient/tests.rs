use super::waveform::Waveform;
use super::{Coefficients, InitialConditions, Method, Sources, Tran, TransientAnalysis};
use crate::mna::Circuit;

const H: f64 = 1e-6;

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
