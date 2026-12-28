//! The generated devices in a circuit over time:
//! [`TransientAnalysis::with_blocks`](capsaicin::transient::TransientAnalysis::with_blocks)
//! places the generated diode and the generated capacitor as the blocks of
//! a circuit, starts at the nonlinear operating point and solves each
//! trial time point by the Newton iteration, the block's charge through
//! the companion of the step.
//!
//! The diode clamps a pulse, from its operating point to the final time
//! with the corners of the pulse on the grid; the capacitor stands in for
//! the linear capacitor and leakage conductance it is.

use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{OperatingPoint, Options as NewtonOptions};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_verilog_a_devices::generated::smoke_capacitor::{
    SmokeCapacitor, SmokeCapacitorInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_diode::{SmokeDiode, SmokeDiodeInstance};
use capsaicin_verilog_a_devices::Argument;

/// The temperature the fixtures are bound at: 27 °C.
const KELVIN: f64 = 300.15;
/// The gmin the operating point's defaults place across a block.
const GMIN: f64 = 1e-12;

/// The generated diode of one instance with `is` and `n`.
fn diode(is: f64, n: f64) -> SmokeDiode {
    let instance = SmokeDiodeInstance::bind(
        KELVIN,
        &[("is", Argument::from(is)), ("n", Argument::from(n))],
    )
    .unwrap();
    SmokeDiode::from_instances(&[instance]).unwrap()
}

/// The generated capacitor of one instance with `c` and `leak`.
fn capacitor(c: f64, leak: f64) -> SmokeCapacitor {
    let instance = SmokeCapacitorInstance::bind(
        KELVIN,
        &[("c", Argument::from(c)), ("leak", Argument::from(leak))],
    )
    .unwrap();
    SmokeCapacitor::from_instances(&[instance]).unwrap()
}

trait With {
    fn with(self, method: Method) -> Tran;
}

impl With for Tran {
    fn with(self, method: Method) -> Tran {
        Tran { method, ..self }
    }
}

/// The pulse-driven diode clamp of `capsaicin`'s oracle decks: `v1`
/// pulses from -5 V to 5 V, `r1` and `r2` divide it, `d1` clamps `out`
/// to the ground and `c1` loads it.
fn clamp() -> (Assembly, Sources) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", -5.0)
        .resistor("r1", "in", "out", 1e3);
    circuit
        .resistor("r2", "out", "0", 10e3)
        .capacitor("c1", "out", "0", 1e-9)
        .nonlinear("d1", ["out", "0"]);
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            -5.0,
            5.0,
            Some(5e-6),
            Some(1e-6),
            Some(1e-6),
            Some(10e-6),
            Some(30e-6),
            0.5e-6,
            40e-6,
        )
        .unwrap(),
    )]);
    (circuit.assemble().unwrap(), sources)
}

fn clamp_tran(method: Method) -> Tran {
    Tran {
        method,
        tmax: Some(25e-9),
        ..Tran::new(0.5e-6, 40e-6)
    }
}

/// The corners of the clamp's pulse below its stop time, as the waveform
/// schedules them.
fn clamp_corners() -> Vec<f64> {
    let pulse = Waveform::pulse(
        -5.0,
        5.0,
        Some(5e-6),
        Some(1e-6),
        Some(1e-6),
        Some(10e-6),
        Some(30e-6),
        0.5e-6,
        40e-6,
    )
    .unwrap();
    let mut corners = Vec::new();
    let mut after = 0.0;
    while let Some(corner) = pulse.next_breakpoint(after) {
        if corner >= 40e-6 {
            break;
        }
        corners.push(corner);
        after = corner;
    }
    corners
}

/// The generated diode in the clamp: the run starts at the operating
/// point the block's own placement gives, lands on every corner of the
/// pulse, reaches the final time, and clamps the output while the pulse
/// is high.
#[test]
fn the_generated_diode_clamps_a_pulse_from_its_operating_point() {
    let (assembly, sources) = clamp();
    let diode = diode(1e-14, 1.0);
    let mut operating_point = OperatingPoint::new(&assembly, &NewtonOptions::default());
    operating_point.block(&diode, &[0]).unwrap();
    assert!(operating_point.solve().is_ok());
    let operating = operating_point.solution().to_vec();
    // -5 V over the divider, the diode reverse-biased: its gmin moves the
    // divider by 4e-9 V.
    assert!((operating[1] - (-5.0 * 10e3 / 11e3)).abs() < 1e-8);

    let corners = clamp_corners();
    assert_eq!(corners.len(), 6, "{corners:?}");
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            clamp_tran(method),
            &sources,
            &InitialConditions::default(),
            &[(&diode, &[0])],
        )
        .unwrap();
        let first = analysis.step().unwrap().unwrap();
        assert_eq!(first.time, 0.0);
        for (ours, theirs) in first.values.iter().zip(&operating) {
            assert!(
                (ours - theirs).abs() <= 1e-12 * theirs.abs().max(1.0),
                "{method:?}: {ours:e} against {theirs:e}"
            );
        }
        let result = analysis.run().unwrap();
        for corner in &corners {
            assert!(
                result
                    .times()
                    .iter()
                    .any(|t| (t - corner).abs() <= 4.0 * f64::EPSILON * corner),
                "{method:?}: {corner:e} missing from the grid"
            );
        }
        assert_eq!(result.times().last(), Some(&40e-6));
        let out = result.signal("v(out)").unwrap();
        let (high, low) = (6e-6, 16e-6);
        let clamped = result
            .times()
            .iter()
            .zip(&out)
            .filter(|(t, _)| **t > high && **t < low)
            .map(|(_, v)| *v)
            .fold(f64::NEG_INFINITY, f64::max);
        // About 4.4 mA through the junction: `a ln(i / is)`, 0.75 V.
        assert!(
            (0.65..0.85).contains(&clamped),
            "{method:?}: the output rises to {clamped}"
        );
        // Between the pulses, at 20 us, the output is back at the divider.
        let k = result.times().iter().rposition(|t| *t <= 20e-6).unwrap();
        assert!(
            out[k] < -4.0,
            "{method:?}: {} at {:e}",
            out[k],
            result.times()[k]
        );
        // The second pulse, at the final time, is clamped too.
        assert!((0.65..0.85).contains(&out[result.times().len() - 1]));
        assert!(out.iter().all(|v| v.is_finite()));
    }
}

/// The generated capacitor in a lowpass agrees with the linear capacitor
/// of its capacitance and the resistor of its leakage conductance and
/// gmin, at every time the two grids share: the corners of the pulse and
/// the final time.
#[test]
fn the_generated_capacitor_agrees_with_the_linear_capacitor_and_its_leak() {
    const FARADS: f64 = 1e-9;
    const LEAK: f64 = 1e-9;
    let mut with_block = Circuit::new();
    with_block
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .nonlinear("c1", ["out", "0"]);
    let with_block = with_block.assemble().unwrap();
    let mut linear = Circuit::new();
    linear
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .capacitor("c1", "out", "0", FARADS)
        .resistor("gleak", "out", "0", 1.0 / (LEAK + GMIN));
    let linear = linear.assemble().unwrap();
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            0.0,
            1.0,
            Some(1e-6),
            Some(1e-7),
            Some(1e-7),
            Some(1e-6),
            Some(3e-6),
            1e-8,
            5e-6,
        )
        .unwrap(),
    )]);
    let theirs = |method| {
        TransientAnalysis::new(
            &linear,
            Tran::new(1e-8, 5e-6).with(method),
            &sources,
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap()
    };
    // The card's tolerance, `reltol |v| + vntol`, and a margin.
    let within = |x: f64, y: f64| (x - y).abs() <= 2.0 * (1e-6 + 1e-3 * y.abs());
    for method in [Method::Trapezoidal, Method::Gear2] {
        let block = capacitor(FARADS, LEAK);
        let ours = TransientAnalysis::with_blocks(
            &with_block,
            Tran::new(1e-8, 5e-6).with(method),
            &sources,
            &InitialConditions::default(),
            &[(&block, &[0])],
        )
        .unwrap()
        .run()
        .unwrap();
        let reference = theirs(method);
        let out = 1;
        let (last, reference_last) = (ours.times().len() - 1, reference.times().len() - 1);
        assert_eq!(ours.times()[last], reference.times()[reference_last]);
        let mut shared = 0;
        for p in 0..=last {
            let Some(q) = reference.times().iter().position(|t| *t == ours.times()[p]) else {
                continue;
            };
            shared += 1;
            let (a, b) = (ours.point(p)[out], reference.point(q)[out]);
            assert!(
                within(a, b),
                "{method:?} at {:e}: {a} against {b}",
                ours.times()[p]
            );
        }
        assert!(shared >= 7, "{method:?}: {shared} shared times");
        let lands_on = |times: &[f64], t: f64| {
            times
                .iter()
                .any(|x| (x - t).abs() <= 4.0 * f64::EPSILON * t)
        };
        for corner in [1e-6, 1.1e-6, 2.1e-6, 2.2e-6, 4e-6, 4.1e-6] {
            assert!(lands_on(ours.times(), corner), "{method:?}: {corner:e}");
        }
        // Microseconds high into a time constant of ten: the output
        // stays well under the input, and is not nothing.
        let out_signal = ours.signal("v(out)").unwrap();
        let peak = out_signal.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!((0.1..0.3).contains(&peak), "{method:?}: {peak}");
    }
}
