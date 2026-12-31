//! The transient analysis on circuits with device blocks, on circuits with
//! a known solution.
//!
//! The initial point against the nonlinear operating point, a block with
//! a charge against the linear capacitor and conductance it stands for,
//! the accepted time grid on the corners of a pulse, the rejection of a
//! trial point the Newton iteration cannot solve and the typed error of
//! one it never can, the step after a rejection against a run that takes
//! the shorter step from the same state, the charge of a block in the
//! error estimate, the order of convergence at fixed steps on the
//! closed-form discharge of a capacitor through a diode, a source that
//! jumps at a breakpoint, and the allocation of a step.

use std::cell::Cell;
use std::f64::consts::TAU;

use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{
    Block, Charges, Linearized, OperatingPoint, Options as NewtonOptions, Reason, SetupError,
    SolveError,
};
use capsaicin::transient::{
    InitialConditions, Method, Sources, Tran, TranError, TranResult, TransientAnalysis, Waveform,
};
use common::{Charge, Diode, Polynomial, Shockley, Window, KELVIN, SHOCKLEY_A, SHOCKLEY_IS};

mod common;
mod counting;
use counting::counted;

/// The pulse-driven diode clamp of the oracle decks: `v1` pulses from
/// -5 V to 5 V, `r1` and `r2` divide it, `d1` clamps `out` to the ground
/// and `c1` loads it.
fn clamp() -> (Assembly, Diode, Sources) {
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
    (
        circuit.assemble().unwrap(),
        Diode::new(vec![1e-14], vec![1.0], KELVIN, true),
        sources,
    )
}

fn clamp_tran(method: Method) -> Tran {
    Tran {
        method,
        tmax: Some(25e-9),
        ..Tran::new(0.5e-6, 40e-6)
    }
}

/// The corners of the clamp's pulse below its stop time, as the
/// controller schedules them.
fn clamp_corners() -> Vec<f64> {
    let mut corners = Vec::new();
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

/// The initial point is the operating point of `newton`: the same
/// iteration with its stepping aids, placed over the same blocks.
#[test]
fn the_initial_point_is_the_nonlinear_operating_point() {
    let (assembly, diode, sources) = clamp();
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

        let mut operating_point = OperatingPoint::new(&assembly, &NewtonOptions::default());
        operating_point.block(&diode, &[0]).unwrap();
        let converged = operating_point.solve().unwrap();
        assert_eq!(converged.path, capsaicin::newton::Path::Direct);
        for (ours, theirs) in first.values.iter().zip(operating_point.solution()) {
            assert!(
                (ours - theirs).abs() <= 1e-12 * theirs.abs().max(1.0),
                "{method:?}: {ours:e} against {theirs:e}"
            );
        }
        // -5 V over the divider, the diode reverse-biased by 4.55 V. The
        // block's gmin of 1e-12 S across 10 kΩ moves the divider by
        // 4e-9 V.
        assert!((first.values[1] - (-5.0 * 10e3 / 11e3)).abs() < 1e-8);
    }
}

/// A block whose charge is `c v` behaves as the linear capacitor of `c`
/// farads, with its gmin as a leakage conductance: both grids hold the
/// corners of the pulse, and the solutions agree at every time they
/// share to the Newton tolerance.
///
/// The grids need not coincide elsewhere: the iteration stops within
/// `vntol` of the solution, and right after a corner, where the
/// correction the error estimate weighs is of that size, the estimate
/// carries the iteration's own error.
#[test]
fn a_linear_charge_block_agrees_with_the_linear_capacitor() {
    let mut with_block = Circuit::new();
    with_block
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .nonlinear("c1", ["out", "0"]);
    let with_block = with_block.assemble().unwrap();
    let conductance = 1e-12;
    let mut linear = Circuit::new();
    linear
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 10e3)
        .capacitor("c1", "out", "0", 1e-9)
        .resistor("gleak", "out", "0", 1.0 / conductance);
    let linear = linear.assemble().unwrap();
    let block = Charge { c: 1e-9, k: 0.0 };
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
    // The card's tolerance, `reltol |v| + vntol`, and a margin.
    let within = |x: f64, y: f64| (x - y).abs() <= 2.0 * (1e-6 + 1e-3 * y.abs());
    for method in [Method::Trapezoidal, Method::Gear2] {
        let theirs = TransientAnalysis::new(
            &linear,
            Tran::new(1e-8, 5e-6).with(method),
            &sources,
            &InitialConditions::default(),
        )
        .unwrap()
        .run()
        .unwrap();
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
        let (out, v1) = (
            theirs.names().iter().position(|n| n == "v(out)").unwrap(),
            1,
        );
        let mut shared = 0;
        for p in 0..ours.times().len() {
            let Some(q) = theirs.times().iter().position(|t| *t == ours.times()[p]) else {
                continue;
            };
            shared += 1;
            let a = &ours.point(p)[..2];
            let b = &theirs.point(q)[..2];
            assert!(
                within(a[out], b[out]),
                "{method:?} at {:e}: {:?} against {:?}",
                ours.times()[p],
                a,
                b
            );
            assert!(within(a[v1], b[v1]));
        }
        // The corners, the final time and the first points.
        assert!(shared >= 12, "{method:?}: {shared} shared times");
        let lands_on = |times: &[f64], t: f64| {
            times
                .iter()
                .any(|x| (x - t).abs() <= 4.0 * f64::EPSILON * t)
        };
        for corner in [1e-6, 1.1e-6, 2.1e-6, 2.2e-6, 4e-6, 4.1e-6, 5e-6] {
            assert!(lands_on(ours.times(), corner), "{method:?}: {corner:e}");
            assert!(lands_on(theirs.times(), corner), "{method:?}: {corner:e}");
        }
        let (last, theirs_last) = (ours.times().len() - 1, theirs.times().len() - 1);
        assert_eq!(theirs.times()[theirs_last], ours.times()[last]);
        assert!(within(
            ours.point(last)[out],
            theirs.point(theirs_last)[out]
        ));
    }
}

trait With {
    fn with(self, method: Method) -> Tran;
}

impl With for Tran {
    fn with(self, method: Method) -> Tran {
        Tran { method, ..self }
    }
}

/// The accepted time grid holds every corner of the pulse exactly, as
/// the controller cuts the step to land on it: the start and the end of
/// the rise and of the fall, in each of the two periods before `tstop`.
#[test]
fn the_time_grid_lands_on_the_corners_of_a_pulse() {
    let (assembly, diode, sources) = clamp();
    let corners = clamp_corners();
    let nominal = [5e-6, 6e-6, 16e-6, 17e-6, 35e-6, 36e-6];
    assert_eq!(corners.len(), nominal.len(), "{corners:?}");
    for (corner, wanted) in corners.iter().zip(nominal) {
        assert!(
            (corner - wanted).abs() < 1e-15,
            "{corner:e} is not {wanted:e}"
        );
    }
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = TransientAnalysis::with_blocks(
            &assembly,
            clamp_tran(method),
            &sources,
            &InitialConditions::default(),
            &[(&diode, &[0])],
        )
        .unwrap()
        .run()
        .unwrap();
        for corner in &corners {
            assert!(
                result.times().contains(corner),
                "{method:?}: {corner:e} missing from the grid"
            );
        }
        assert!(
            result.rejected() > 0,
            "{method:?}: the edges exercise a rejection"
        );
        assert_eq!(result.times().last(), Some(&40e-6));
    }
}

/// The clamp circuit with the diode replaced by a block that is a number
/// only up to `limit` volts, so a trial point whose first iterate reaches
/// past it fails the iteration.
fn window(limit: f64) -> (Assembly, Window, Sources) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .nonlinear("n1", ["in", "0"]);
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            0.0,
            4.0,
            Some(1e-6),
            Some(1e-6),
            Some(1e-6),
            Some(1e-6),
            Some(4e-6),
            1e-7,
            5e-6,
        )
        .unwrap(),
    )]);
    (
        circuit.assemble().unwrap(),
        Window {
            g: 1.0,
            b: 0.5,
            limit,
        },
        sources,
    )
}

/// A two-terminal block `g v + b v^3` that, while armed, is not a number
/// at its first evaluation past `trip` volts and disarms there: the first
/// trial point whose iterate reaches past `trip` fails the iteration,
/// and every trial after it sees the device it is.
#[derive(Debug, Clone)]
struct Trip {
    g: f64,
    b: f64,
    trip: f64,
    armed: Cell<bool>,
}

impl Block for Trip {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let (current, conductance) = if voltage.abs() > self.trip && self.armed.replace(false) {
                (f64::NAN, f64::NAN)
            } else {
                (
                    self.g * voltage + self.b * voltage.powi(3),
                    self.g + 3.0 * self.b * voltage * voltage,
                )
            };
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            out.set_conductance(0, 0, lane, conductance);
            out.set_conductance(0, 1, lane, -conductance);
            out.set_conductance(1, 0, lane, -conductance);
            out.set_conductance(1, 1, lane, conductance);
        }
    }
}

/// The RC lowpass of the retry test: `v1` pulses from 0 to 2 V, `r1`
/// and `c1` filter it, and the block loads the output.
fn lowpass(trip: f64, armed: bool) -> (Assembly, Trip, Sources) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-9)
        .nonlinear("n1", ["out", "0"]);
    let sources = Sources::new([(
        "v1",
        Waveform::pulse(
            0.0,
            2.0,
            Some(2e-6),
            Some(1e-6),
            Some(1e-6),
            Some(5e-6),
            Some(20e-6),
            0.5e-6,
            20e-6,
        )
        .unwrap(),
    )]);
    (
        circuit.assemble().unwrap(),
        Trip {
            g: 1e-3,
            b: 0.1,
            trip,
            armed: Cell::new(armed),
        },
        sources,
    )
}

/// A trial point the iteration cannot solve is rejected and a shorter
/// retry succeeds; the point it then accepts is the one a run taking the
/// shorter step from the same accepted state accepts, bit for bit, and
/// so is every point after it.
///
/// The trip wire fires in the first trial past the first corner of the
/// pulse, whose iterate is the first to leave the zero the output held:
/// that step and its retry run at order one without a predictor, as the
/// cut step of the second run does, so the comparison is of like steps.
#[test]
fn a_failed_trial_is_retried_with_a_shorter_step() {
    let (assembly, block, sources) = lowpass(1e-8, true);
    let tran = Tran::new(0.5e-6, 20e-6);
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        tran.clone(),
        &sources,
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap();
    let mut points = Vec::new();
    let mut retry = None;
    let mut previous = 0;
    while let Some(point) = analysis.step().unwrap() {
        let (time, values) = (point.time, point.values.to_vec());
        let rejected = analysis.integration().rejected();
        if rejected > previous && retry.is_none() {
            retry = Some((previous_time(&points), time, rejected - previous));
        }
        previous = rejected;
        points.push((time, values));
    }
    assert!(previous >= 1, "no trial was rejected");
    let (before, after, tripped) = retry.expect("a rejection after the first point");
    assert_eq!(before, 2e-6, "the rejection is at the first corner");
    assert!(tripped >= 1 && after < 3e-6 && after > before);

    // The same run, never tripped, cut to land on the retry's time from
    // the same accepted state.
    let (_, quiet, _) = lowpass(1e-8, false);
    let mut cut = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &sources,
        &InitialConditions::default(),
        &[(&quiet, &[0])],
    )
    .unwrap();
    let mut cut_points = Vec::new();
    while let Some(point) = cut.step().unwrap() {
        cut_points.push((point.time, point.values.to_vec()));
        if point.time == before {
            cut.cut_at(after);
        }
    }
    // The trip wire's step is the cut run's too; every other rejection of
    // the first run is the cut run's.
    assert_eq!(cut.integration().rejected() + tripped, previous);
    let k = points.iter().position(|(t, _)| *t == after).unwrap();
    let m = cut_points.iter().position(|(t, _)| *t == after).unwrap();
    assert_eq!(
        points[k..],
        cut_points[m..],
        "the retry and the cut step differ"
    );
    assert_eq!(points[k - 1], cut_points[m - 1], "the states before differ");
    assert!(cut_points[m..].len() > 5);
}

fn previous_time(points: &[(f64, Vec<f64>)]) -> f64 {
    points.last().map_or(0.0, |(t, _)| *t)
}

/// The error of a construction or a run that must fail.
fn refused<T>(result: Result<T, TranError>) -> TranError {
    result.err().expect("it succeeds")
}

/// A block the iteration can never solve past the initial point ends the
/// analysis with the typed error once fifteen trials in a row have failed
/// at one time.
#[test]
fn a_trial_that_never_converges_is_a_typed_error() {
    let (assembly, block, sources) = window(0.0);
    let error = refused(
        TransientAnalysis::with_blocks(
            &assembly,
            Tran::new(1e-7, 5e-6),
            &sources,
            &InitialConditions::default(),
            &[(&block, &[0])],
        )
        .unwrap()
        .run(),
    );
    match error {
        TranError::NonConvergence { time, reason } => {
            // The source holds zero up to its first corner; the step after
            // it is the first that leaves the only voltage the block has.
            assert!(time >= 1e-6, "{error}");
            assert_eq!(reason, Reason::NonFinite { instance: Some(0) }, "{error}");
        }
        other => panic!("{other:?}"),
    }
    assert!(error.to_string().contains("did not converge"), "{error}");
}

/// A source that jumps at a breakpoint, a `PWL` step, is solved as the
/// limit of a step of no length past it for a circuit with blocks too,
/// as a linear circuit is: the point published at the jump holds the
/// values from before it, the waveform's value at that time, the source
/// takes the step at the next point, and the capacitor holds its voltage
/// across the jump while it charges from there.
#[test]
fn a_source_jump_holds_the_states_of_a_circuit_with_blocks() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", -5.0)
        .resistor("r1", "in", "out", 1e3);
    circuit
        .resistor("r2", "out", "0", 10e3)
        .capacitor("c1", "out", "0", 1e-9)
        .nonlinear("d1", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Diode::new(vec![1e-14], vec![1.0], KELVIN, true);
    let step = Waveform::pwl(vec![
        (0.0, -5.0),
        (5e-6, -5.0),
        (5e-6, 5.0),
        (20e-6, 5.0),
        (20e-6, -5.0),
        (40e-6, -5.0),
    ])
    .unwrap();
    let sources = Sources::new([("v1", step)]);
    let names: Vec<String> = (0..assembly.dimension())
        .map(|k| assembly.unknown_name(k))
        .collect();
    let (input, out, v1) = (
        names.iter().position(|n| n == "v(in)").unwrap(),
        names.iter().position(|n| n == "v(out)").unwrap(),
        names.iter().position(|n| n == "i(v1)").unwrap(),
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = TransientAnalysis::with_blocks(
            &assembly,
            clamp_tran(method),
            &sources,
            &InitialConditions::default(),
            &[(&diode, &[0])],
        )
        .unwrap()
        .run()
        .unwrap();
        let times = result.times();
        for (jump, (before_level, after_level)) in [(5e-6, (-5.0, 5.0)), (20e-6, (5.0, -5.0))] {
            let k = times
                .iter()
                .position(|t| *t == jump)
                .expect("the jump is landed on");
            let (before, at, after) = (result.point(k - 1), result.point(k), result.point(k + 1));
            // The point at the jump is the one before it, in every
            // unknown; the source steps at the next point.
            assert_eq!(at[input], before_level, "{method:?} at {jump:e}");
            assert!((at[v1] - before[v1]).abs() < 1e-9, "{method:?} at {jump:e}");
            assert!(
                (at[out] - before[out]).abs() < 1e-12,
                "{method:?} at {jump:e}"
            );
            assert_eq!(after[input], after_level, "{method:?} past {jump:e}");
            assert!(
                (after[v1] - at[v1]).abs() > 5e-3,
                "{method:?} past {jump:e}: {} then {}",
                at[v1],
                after[v1]
            );
            // The capacitor holds its voltage: the step after the jump
            // moves it by what one step of the ceiling charges, not by
            // the 9 V the divider would.
            assert!(
                (after[out] - at[out]).abs() < 0.1,
                "{method:?} past {jump:e}: {} then {}",
                at[out],
                after[out]
            );
        }
        // The diode clamps the charge-up after the first jump, and the
        // divider discharges after the second.
        let signal = result.signal("v(out)").unwrap();
        let high = signal
            .iter()
            .zip(times)
            .filter(|(_, t)| **t > 12e-6 && **t < 20e-6)
            .map(|(v, _)| *v)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!((0.65..0.85).contains(&high), "{method:?}: {high}");
        assert!(
            *signal.last().unwrap() < -4.0,
            "{method:?}: {}",
            signal.last().unwrap()
        );
        assert_eq!(times.last(), Some(&40e-6));
        assert!(signal.iter().all(|v| v.is_finite()));
    }
}

/// A circuit with an instance in no block, a block that does not fit its
/// instance, or an `.ic` node without `uic` is refused with the error of
/// the operating point's setup or of the card.
#[test]
fn an_unplaced_instance_or_a_misplaced_block_is_refused() {
    let (assembly, _, sources) = clamp();
    let error = refused(TransientAnalysis::with_blocks(
        &assembly,
        clamp_tran(Method::Trapezoidal),
        &sources,
        &InitialConditions::default(),
        &[],
    ));
    assert_eq!(error, TranError::Nonlinear);

    let (_, diode, _) = clamp();
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .nonlinear("m1", ["in", "0", "0"]);
    let assembly = circuit.assemble().unwrap();
    let error = refused(TransientAnalysis::with_blocks(
        &assembly,
        clamp_tran(Method::Trapezoidal),
        &Sources::default(),
        &InitialConditions::default(),
        &[(&diode, &[0])],
    ));
    assert_eq!(
        error,
        TranError::OperatingPoint(SolveError::Setup(SetupError::TerminalCount {
            instance: 0,
            block: 2
        }))
    );

    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .nonlinear("d1", ["in", "0"])
        .nonlinear("d2", ["in", "0"]);
    let assembly = circuit.assemble().unwrap();
    let error = refused(TransientAnalysis::with_blocks(
        &assembly,
        clamp_tran(Method::Trapezoidal),
        &Sources::default(),
        &InitialConditions::default(),
        &[(&diode, &[0])],
    ));
    assert_eq!(
        error,
        TranError::OperatingPoint(SolveError::Setup(SetupError::UnplacedInstances(vec![
            "d2".to_owned()
        ])))
    );

    let (assembly, diode, sources) = clamp();
    let error = refused(TransientAnalysis::with_blocks(
        &assembly,
        clamp_tran(Method::Trapezoidal),
        &sources,
        &InitialConditions {
            nodes: vec![("out".to_owned(), 0.0)],
            ..InitialConditions::default()
        },
        &[(&diode, &[0])],
    ));
    assert!(matches!(error, TranError::BadTran { .. }), "{error:?}");
}

/// A capacitor of `c` farads up to `knee` volts and of `above` farads
/// beyond: a charge with a kink. A current that charges it at a constant
/// rate gives a voltage whose slope changes at the knee, at a time no
/// source has a corner. With `above = c` it is the linear capacitor.
#[derive(Debug, Clone, Copy)]
struct Knee {
    c: f64,
    above: f64,
    knee: f64,
}

impl Block for Knee {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            out.set_current(0, lane, gmin * voltage);
            out.set_current(1, lane, -gmin * voltage);
            out.set_conductance(0, 0, lane, gmin);
            out.set_conductance(0, 1, lane, -gmin);
            out.set_conductance(1, 0, lane, -gmin);
            out.set_conductance(1, 1, lane, gmin);
        }
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let (charge, capacitance) = if voltage <= self.knee {
                (self.c * voltage, self.c)
            } else {
                (
                    self.c * self.knee + self.above * (voltage - self.knee),
                    self.above,
                )
            };
            out.set_charge(0, lane, charge);
            out.set_charge(1, lane, -charge);
            out.set_capacitance(0, 0, lane, capacitance);
            out.set_capacitance(0, 1, lane, -capacitance);
            out.set_capacitance(1, 0, lane, -capacitance);
            out.set_capacitance(1, 1, lane, capacitance);
        }
    }
}

/// The error estimate covers every unknown, a block's nodes with the
/// rest: the voltage of a block whose charge is nonlinear forces retries
/// that the same circuit with a linear charge takes without one, while
/// the linear elements are exact for the predictor. Two current sources
/// rise in 100 ns and hold: `v(c)`, across the linear capacitor, is a
/// ramp, `v(b)` stays at zero, and `v(a)` is a ramp too while the block's
/// charge is linear. With the capacitance a fiftieth of its low-voltage
/// value past 0.2 V, `v(a)` steepens fiftyfold at 10.05 us, partway
/// through a step of the ceiling, where the predictor overshoots.
#[test]
fn a_nonlinear_charge_drives_the_error_estimate() {
    const AMPERE: f64 = 2e-5;
    const RISE: f64 = 1e-7;
    const TSTOP: f64 = 25e-6;
    const KNEE: f64 = 0.2;
    fn run(above: f64, method: Method) -> TranResult {
        let mut circuit = Circuit::new();
        circuit
            .current_source("i1", "0", "a", 0.0)
            .voltage_source("v1", "in", "0", 0.0)
            .resistor("r1", "in", "b", 1e3)
            .current_source("i2", "0", "c", 0.0)
            .capacitor("c1", "c", "0", 1e-9)
            // The DC path of `c`: a node a current source and a capacitor
            // share has no operating point without one. A teraohm is a
            // time constant of a second, flat over the run.
            .resistor("r2", "c", "0", 1e12)
            .nonlinear("cq1", ["a", "0"]);
        let assembly = circuit.assemble().unwrap();
        let current = Waveform::pwl(vec![(0.0, 0.0), (RISE, AMPERE), (TSTOP, AMPERE)]).unwrap();
        let sources = Sources::new([("i1", current.clone()), ("i2", current.clone())]);
        TransientAnalysis::with_blocks(
            &assembly,
            Tran::new(1e-7, TSTOP).with(method),
            &sources,
            &InitialConditions::default(),
            &[(
                &Knee {
                    c: 1e-9,
                    above,
                    knee: KNEE,
                },
                &[0],
            )],
        )
        .unwrap()
        .run()
        .unwrap()
    }
    // The charge delivered by `t`, and `v(a)` it gives: the knee, then
    // the smaller capacitance.
    let charge = |t: f64| AMPERE * (t - 0.5 * RISE).max(0.0);
    let voltage = |above: f64, q: f64| {
        if q <= 1e-9 * KNEE {
            q / 1e-9
        } else {
            KNEE + (q - 1e-9 * KNEE) / above
        }
    };
    for method in [Method::Trapezoidal, Method::Gear2] {
        // Linear: every response is a ramp or a step, exact for the
        // predictor, so no step is above the tolerance.
        let linear = run(1e-9, method);
        assert_eq!(linear.rejected(), 0, "{method:?}");
        // Nonlinear: `v(a)` steepens at the knee, and the predictor,
        // run through the ramp before it, overshoots.
        let nonlinear = run(2e-11, method);
        assert!(
            nonlinear.rejected() >= 2,
            "{method:?}: {} trials were rejected",
            nonlinear.rejected()
        );
        assert!(nonlinear.times().len() > linear.times().len(), "{method:?}");
        let (a, c) = (
            nonlinear.signal("v(a)").unwrap(),
            nonlinear.signal("v(c)").unwrap(),
        );
        let last = nonlinear.times().len() - 1;
        let exact = voltage(2e-11, charge(nonlinear.times()[last]));
        assert!(
            (a[last] - exact).abs() < 1e-3 * exact,
            "{method:?}: {} against {exact}",
            a[last]
        );
        assert!((nonlinear.times()[last] - TSTOP).abs() < 1e-15);
        // The linear element was not what rejected the steps: past the
        // rise, `v(c)` is its ramp within the tolerance.
        for (t, v) in nonlinear
            .times()
            .iter()
            .zip(&c)
            .filter(|(t, _)| **t >= 1e-6)
        {
            let ramp = charge(*t) / 1e-9;
            assert!(
                (v - ramp).abs() < 1e-6 + 1e-3 * ramp,
                "{method:?}: {v} at {t:e}"
            );
        }
        // The retries are around the knee, at `charge = c KNEE`: the
        // steps shorter than half the ceiling, past the startup and
        // before the final cut, lie there.
        let knee_time = 0.5 * RISE + 1e-9 * KNEE / AMPERE;
        let retries: Vec<f64> = nonlinear
            .times()
            .windows(2)
            .filter(|w| w[1] > 1e-6 && w[1] < TSTOP && w[1] - w[0] < 0.5 * 1e-7)
            .map(|w| w[1])
            .collect();
        assert!(!retries.is_empty(), "{method:?}");
        assert!(
            retries.iter().all(|t| (*t - knee_time).abs() < 5e-6),
            "{method:?}: the knee is at {knee_time:e}; {retries:?}"
        );
    }
}

/// A capacitor discharging through an ideal Shockley diode,
/// `C dV/dt = -I_s (exp(V/a) - 1)`, has
/// `V(t) = -a ln(1 - (1 - exp(-V0/a)) exp(-I_s t/(C a)))`. At fixed
/// steps the error of both methods falls fourfold under halving.
#[test]
fn the_discharge_through_a_diode_converges_at_second_order() {
    // Three thermal volts: the discharge is slow enough for the first
    // fixed step to meet its check. From many more, as a half volt is, the
    // voltage falls as `a ln(tau / t)`, which no step of a fixed size
    // resolves at its start, and the first one is cut.
    let (c, v0) = (1e-9, 3.0 * SHOCKLEY_A);
    let tau = SHOCKLEY_A * c / SHOCKLEY_IS;
    let exact =
        |t: f64| -SHOCKLEY_A * (1.0 - (1.0 - (-v0 / SHOCKLEY_A).exp()) * (-t / tau).exp()).ln();
    let mut circuit = Circuit::new();
    circuit
        .capacitor("c1", "out", "0", c)
        .nonlinear("d1", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Shockley {
        is: SHOCKLEY_IS,
        a: SHOCKLEY_A,
    };
    let initial = InitialConditions {
        nodes: vec![("out".to_owned(), v0)],
        ..InitialConditions::default()
    };
    let tstop = 5.0 * tau;
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut previous = None;
        for tstep in [tstop / 20.0, tstop / 40.0, tstop / 80.0] {
            let mut tran = Tran::new(tstep, tstop).with(method);
            tran.uic = true;
            // The ceiling and the first step: 1% of `tstep`, never grown.
            tran.max_growth = 1.0;
            let mut analysis = TransientAnalysis::with_blocks(
                &assembly,
                tran,
                &Sources::default(),
                &initial,
                &[(&diode, &[0])],
            )
            .unwrap();
            let result = analysis.run().unwrap();
            let times = result.times();
            let h = times[1] - times[0];
            // Verified fixed steps: every step is the first one, to the
            // rounding of the time, and none was rejected.
            assert_eq!(result.rejected(), 0, "{method:?}");
            // All but the last, which the final time cuts.
            for pair in times.windows(2).take(times.len() - 2) {
                assert!((pair[1] - pair[0] - h).abs() <= 2.0 * f64::EPSILON * tstop);
            }
            assert_eq!(times.last(), Some(&tstop));
            assert!(
                (result.point(0)[0] - v0).abs() < 1e-15,
                "the discharge starts at V0"
            );
            let worst = result
                .times()
                .iter()
                .zip(result.signal("v(out)").unwrap())
                .map(|(t, v)| (v - exact(*t)).abs())
                .fold(0.0, f64::max);
            if let Some((before, before_h)) = previous {
                let ratio = before / worst;
                assert!(
                    (3.0..=6.0).contains(&ratio),
                    "{method:?}: halving {before_h:e} to {h:e} reduced the error {worst:e} by {ratio}"
                );
            }
            previous = Some((worst, h));
        }
    }
}

/// A step of a nonlinear circuit with a charge allocates nothing after
/// the first accepted integration step, on the default solver.
#[test]
fn a_step_allocates_nothing_after_the_first() {
    let (assembly, _, sources) = clamp();
    let mut charged = Circuit::new();
    charged
        .voltage_source("v1", "in", "0", 2.0)
        .resistor("r1", "in", "out", 10e3)
        .resistor("r2", "out", "0", 1e6)
        .nonlinear("cq1", ["out", "0"]);
    let charged = charged.assemble().unwrap();
    let charge = Charge { c: 1e-9, k: 1.0 };
    let pulse = Sources::new([(
        "v1",
        Waveform::pulse(
            2.0,
            4.0,
            Some(5e-6),
            Some(10e-6),
            Some(10e-6),
            Some(20e-6),
            Some(80e-6),
            1e-6,
            80e-6,
        )
        .unwrap(),
    )]);
    type Blocks = Vec<Box<dyn capsaicin::newton::Block>>;
    for method in [Method::Trapezoidal, Method::Gear2] {
        let diode = Diode::new(vec![1e-14], vec![1.0], KELVIN, true);
        // The block records where it was evaluated; the recording is the
        // test's, not the loop's, and its storage is provided up front.
        diode.evaluated.borrow_mut().reserve(1 << 20);
        let circuits: [(&Assembly, Blocks, &Sources, Tran); 2] = [
            (
                &assembly,
                vec![Box::new(diode)],
                &sources,
                clamp_tran(method),
            ),
            (
                &charged,
                vec![Box::new(charge)],
                &pulse,
                Tran::new(1e-6, 80e-6).with(method),
            ),
        ];
        for (assembly, blocks, sources, tran) in circuits {
            let placed: Vec<(&dyn capsaicin::newton::Block, &[usize])> =
                vec![(blocks[0].as_ref(), &[0])];
            let mut analysis = TransientAnalysis::with_blocks(
                assembly,
                tran,
                sources,
                &InitialConditions::default(),
                &placed,
            )
            .unwrap();
            analysis.step().unwrap();
            analysis.step().unwrap();
            let (points, count) = counted(|| {
                let mut n = 0;
                while analysis.step().unwrap().is_some() {
                    n += 1;
                }
                n
            });
            assert_eq!(count, 0, "{method:?}: a step allocated");
            assert!(points > 10);
        }
    }
}

/// A charged block must start in equilibrium with the time-zero values of
/// both kinds of independent source. The unmodulated bias keeps its DC value.
#[test]
fn startup_seeds_charge_at_the_time_zero_source_values() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "in", "0", -2.0)
        .resistor("r", "in", "out", 1e3)
        .current_source("i", "0", "out", 0.0)
        .current_source("bias", "0", "out", 0.5e-3)
        .nonlinear("c", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let constant = |v| Waveform::pwl(vec![(0.0, v), (1e-3, v)]).unwrap();
    let sources = Sources::new([("v", constant(1.0)), ("i", constant(1e-3))]);
    let block = Charge { c: 1e-9, k: 0.0 };
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(1e-5, 1e-3),
        &sources,
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap();
    let out = assembly.node_unknown("out").unwrap() as usize;
    let input = assembly.node_unknown("in").unwrap() as usize;
    let expected = 2.5 / (1.0 + 1e3 * NewtonOptions::default().gmin);
    for _ in 0..3 {
        let point = analysis.step().unwrap().unwrap();
        assert!((point.values[input] - 1.0).abs() < 1e-12);
        assert!((point.values[out] - expected).abs() < 1e-12);
    }
}

/// The cubic of the Newton source-stepping test cycles at the full
/// time-zero drive. The continuation must scale the waveform up to 2 A.
#[test]
fn source_stepping_reaches_the_time_zero_drive() {
    let mut circuit = Circuit::new();
    circuit
        .current_source("i", "out", "0", 0.0)
        .nonlinear("n", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(-2.0, 1.0).with_gmin();
    let drive = Waveform::pwl(vec![(0.0, 2.0), (1.0, 2.0)]).unwrap();
    let mut run = TransientAnalysis::with_blocks(
        &assembly,
        Tran::new(1e-6, 1e-3),
        &Sources::new([("i", drive)]),
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap();
    let v = run.step().unwrap().unwrap().values[0];
    assert!(
        (v.powi(3) - 2.0 * v + 2.0).abs() < 1e-9,
        "initial voltage {v}"
    );
}

/// A 1 V UIC discharge starts with a proposed step of one time constant.
/// Check both accepted backward Euler steps from their published predecessors.
#[test]
fn a_charge_only_start_checks_the_error_and_commits_the_whole_step() {
    let capacitor = Charge { c: 1e-9, k: 0.0 };
    let mut circuit = Circuit::new();
    circuit.resistor("r", "out", "0", 1e3);
    let mut linear = circuit.clone();
    linear.capacitor("c", "out", "0", capacitor.c).resistor(
        "leak",
        "out",
        "0",
        1.0 / NewtonOptions::default().gmin,
    );
    circuit.nonlinear("c", ["out", "0"]);
    let (assembly, linear) = (circuit.assemble().unwrap(), linear.assemble().unwrap());
    let tau = capacitor.c / (1e-3 + NewtonOptions::default().gmin);
    let initial = InitialConditions {
        nodes: vec![("out".into(), 1.0)],
        ..Default::default()
    };
    // A constant in the terminal charge is no part of the device.
    for (method, offset) in [
        (Method::Trapezoidal, 0.0),
        (Method::Trapezoidal, 1e-9),
        (Method::Gear2, 0.0),
        (Method::Gear2, -1e-6),
    ] {
        let block = Offset(capacitor, offset);
        // 1 V scaled down to 1 mV: the offset dwarfs the charge.
        let tran = Tran {
            method,
            uic: true,
            ..Tran::new(100e-6, 1e-3)
        };
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            tran.clone(),
            &Sources::default(),
            &initial,
            &[(&block, &[0])],
        )
        .unwrap();
        let mut reference =
            TransientAnalysis::new(&linear, tran.clone(), &Sources::default(), &initial).unwrap();
        reference.step().unwrap();
        let initial = analysis.step().unwrap().unwrap();
        let (mut t, mut v) = (initial.time, initial.values[0]);
        for step in 1..=2 {
            let point = analysis.step().unwrap().unwrap();
            let expected = v / (1.0 + (point.time - t) / tau);
            (t, v) = (point.time, point.values[0]);
            assert!(
                (v - expected).abs() < 1e-9,
                "at {t:e}: {v} vs BE {expected}"
            );
            if step == 1 {
                let first = reference.step().unwrap().unwrap();
                assert!((t - first.time).abs() < 1e-10 * t);
                assert!((v - first.values[0]).abs() < 1e-9);
                assert!(analysis.integration().rejected() > 0);
                assert!((v - (-t / tau).exp()).abs() < tran.reltol);
            }
        }
    }
}

/// At a corner the source begins a current ramp into an RC load. The
/// block capacitor and its linear equivalent should both cut the first
/// post-corner proposal to the same backward Euler step.
#[test]
fn a_charge_only_restart_matches_the_linear_capacitor() {
    const CORNER: f64 = 200e-6;
    let block = Charge { c: 1e-9, k: 0.0 };
    let mut circuit = Circuit::new();
    circuit
        .current_source("i", "0", "out", 0.0)
        .resistor("r", "out", "0", 1e3);
    let mut linear = circuit.clone();
    linear.capacitor("c", "out", "0", block.c).resistor(
        "leak",
        "out",
        "0",
        1.0 / NewtonOptions::default().gmin,
    );
    circuit.nonlinear("c", ["out", "0"]);
    let (assembly, linear) = (circuit.assemble().unwrap(), linear.assemble().unwrap());
    let ramp = Waveform::pwl(vec![(0.0, 0.0), (CORNER, 0.0), (300e-6, 1e-3)]).unwrap();
    let sources = Sources::new([("i", ramp)]);
    let first_after_corner = |mut run: TransientAnalysis<'_>| {
        while run.step().unwrap().unwrap().time < CORNER {}
        assert_eq!(run.integration().time(), CORNER);
        let rejected = run.integration().rejected();
        let point = run.step().unwrap().unwrap();
        let endpoint = (point.time, point.values[0]);
        assert!(run.integration().rejected() > rejected);
        endpoint
    };
    let tran = Tran::new(100e-6, 1e-3);
    let initial = InitialConditions::default();
    let (time, voltage) = first_after_corner(
        TransientAnalysis::new(&linear, tran.clone(), &sources, &initial).unwrap(),
    );
    for offset in [0.0, 1e-9, -1e-6] {
        let block = Offset(block, offset);
        let (block_time, block_voltage) = first_after_corner(
            TransientAnalysis::with_blocks(
                &assembly,
                tran.clone(),
                &sources,
                &initial,
                &[(&block, &[0])],
            )
            .unwrap(),
        );
        assert!((time - block_time).abs() < 1e-9 * time);
        assert!((voltage - block_voltage).abs() < 1e-9);
    }
}

#[test]
fn retrying_a_failed_jump_preserves_the_accepted_history() {
    // Equal capacitances from the source to `out` and from `out` to the
    // ground halve the jump, whatever the resistor does later. Fail each
    // evaluation of the step that crosses the jump in turn.
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "in", "0", 0.0)
        .resistor("r", "out", "0", 1e3)
        .capacitor("c", "in", "out", 5e-15)
        .nonlinear("cq", ["out", "0"])
        .nonlinear("fuse", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let cap = Charge { c: 5e-15, k: 0.0 };
    let jump = Waveform::pwl(vec![(0.0, 0.0), (1.0_f64.next_down(), 0.0), (1.0, 1.0)]).unwrap();
    let sources = Sources::new([("v", jump)]);
    let tran = Tran {
        tmax: Some(0.1),
        ..Tran::new(0.1, 1.01)
    };
    let out = assembly.node_unknown("out").unwrap() as usize;
    // Returns whether a pass of the jump failed at the evaluation `fail`,
    // the evaluations the step takes, and the two points from the jump on.
    let run = |fail: Option<usize>| {
        let fuse = Fuse::default();
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            tran.clone(),
            &sources,
            &InitialConditions::default(),
            &[(&cap, &[0]), (&fuse, &[1])],
        )
        .unwrap();
        while analysis.step().unwrap().unwrap().time < 1.0_f64.next_down() {}
        let start = fuse.evaluations.get();
        fuse.fail.set(fail.map(|k| start + k));
        let before = analysis.integration().clone();
        let failed = match analysis.step() {
            Ok(_) => false,
            // The step onto the jump is at the floor of the time, so it is
            // not retried: it reports the time it was taken from.
            Err(TranError::NonConvergence { time, .. }) if time < 1.0 => return None,
            Err(error) => {
                assert_eq!(
                    error,
                    TranError::NonConvergence {
                        time: 1.0,
                        reason: Reason::NonFinite { instance: Some(1) },
                    }
                );
                assert_eq!(&before, analysis.integration());
                analysis.step().unwrap();
                true
            }
        };
        let evaluations = fuse.evaluations.get() - start;
        assert_eq!(analysis.integration().time(), 1.0);
        let next = analysis.step().unwrap().unwrap();
        Some((failed, evaluations, next.time, next.values.to_vec()))
    };
    let quiet = run(None).unwrap();
    let mut failures = 0;
    for k in 0..quiet.1 {
        if let Some(tripped @ (true, ..)) = run(Some(k)) {
            failures += 1;
            assert_eq!((tripped.2, &tripped.3), (quiet.2, &quiet.3), "at {k}");
        }
    }
    // At least one solve and one current check for the initial jump,
    // its refinement and the final pass without the impulse.
    assert!(failures >= 6, "{failures} of {} evaluations", quiet.1);
    let fuse = Fuse::default();
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &sources,
        &InitialConditions::default(),
        &[(&cap, &[0]), (&fuse, &[1])],
    )
    .unwrap();
    let at = loop {
        let point = analysis.step().unwrap().unwrap();
        if point.time == 1.0 {
            break point.values[out];
        }
    };
    assert!((at - 0.5).abs() < 1e-8, "{at}");
}

/// A resistive drive cannot move a capacitor within one rounding of the
/// time, so its voltage is held across the jump.
#[test]
fn a_jump_behind_a_resistor_holds_the_charge() {
    // The drive supplies at most 1 mA during the one-ULP edge.
    let supplied = (1.0 - 1.0_f64.next_down()) / 1e3;
    let jump = Waveform::pwl(vec![(0.0, 0.0), (1.0_f64.next_down(), 0.0), (1.0, 1.0)]).unwrap();
    let sources = Sources::new([("v", jump)]);
    let linear = Charge { c: 1e-14, k: 0.0 };
    for method in [Method::Trapezoidal, Method::Gear2] {
        let tran = Tran {
            method,
            tmax: Some(0.1),
            ..Tran::new(0.1, 1.01)
        };
        let at_jump = |block: &dyn Block, separate: bool| {
            let mut circuit = Circuit::new();
            circuit
                .voltage_source("v", "in", "0", 0.0)
                .resistor("r", "in", "out", 1e3)
                .nonlinear("cq", ["out", "0"]);
            if separate {
                circuit
                    .capacitor("c", "other", "0", 100e-6)
                    .resistor("load", "other", "0", 1e3);
            }
            let assembly = circuit.assemble().unwrap();
            let out = assembly.node_unknown("out").unwrap() as usize;
            let mut analysis = TransientAnalysis::with_blocks(
                &assembly,
                tran.clone(),
                &sources,
                &InitialConditions::default(),
                &[(block, &[0])],
            )
            .unwrap();
            loop {
                let point = analysis.step().unwrap().unwrap();
                if point.time == 1.0 {
                    return point.values[out];
                }
            }
        };
        for separate in [false, true] {
            let v = at_jump(&linear, separate);
            assert!(linear.c * v.abs() <= supplied, "{method:?}: {v:e}");
            let v = at_jump(&QuadraticCharge, separate);
            assert!(1e-12 * v * v <= supplied, "{method:?}: {v:e}");
            assert!(v.abs() <= tran.vntol, "{method:?}: {v:e}");
        }
    }
}

/// A charge with zero differential capacitance at the starting point.
struct QuadraticCharge;

impl Block for QuadraticCharge {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, _out: &mut Linearized) {}

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let voltage = v[0] - v[1];
        let charge = 1e-12 * voltage * voltage.abs();
        let capacitance = 2e-12 * voltage.abs();
        out.set_charge(0, 0, charge);
        out.set_charge(1, 0, -charge);
        out.set_capacitance(0, 0, 0, capacitance);
        out.set_capacitance(0, 1, 0, -capacitance);
        out.set_capacitance(1, 0, 0, -capacitance);
        out.set_capacitance(1, 1, 0, capacitance);
    }
}

#[test]
fn a_small_ramp_on_a_large_capacitor_keeps_its_trapezoidal_current() {
    let h = 2.0_f64.powi(-30);
    let rise = 2.0_f64.powi(-48);
    let stop = 128.0 * h;
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "a", "0", 1.0)
        .capacitor("c", "a", "0", 1e-3)
        .nonlinear("g", ["b", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Window {
        g: 1e-3,
        b: 0.0,
        limit: 2.0,
    };
    let ramp = Waveform::pwl(vec![(0.0, 1.0), (stop, 1.0 + 128.0 * rise)]).unwrap();
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        Tran {
            tmax: Some(h),
            max_growth: 1.0,
            ..Tran::new(100.0 * h, stop)
        },
        &Sources::new([("v", ramp)]),
        &InitialConditions::default(),
        &[(&block, &[0])],
    )
    .unwrap();
    let branch = assembly.dimension() - 1;
    assert_eq!(assembly.unknown_name(branch), "i(v)");
    let expected = -1e-3 * rise / h;
    analysis.step().unwrap().unwrap();
    for k in 1..=128 {
        let point = analysis.step().unwrap().unwrap();
        assert_eq!(point.time, k as f64 * h);
        assert_eq!(point.values[branch], expected, "at step {k}");
    }
    assert_eq!(analysis.integration().rejected(), 0);
}

#[test]
fn a_cut_just_after_a_resistive_ramp_starts_needs_no_current_step() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "a", "0", 0.0)
        .nonlinear("g", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Window {
        g: 1e-3,
        b: 0.0,
        limit: 2.0,
    };
    let ramp = Waveform::pwl(vec![(0.0, 0.0), (1.0, 0.0), (1.000001, 1.0)]).unwrap();
    let sources = Sources::new([("v", ramp)]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            Tran::new(0.01, 1.000002).with(method),
            &sources,
            &InitialConditions::default(),
            &[(&block, &[0])],
        )
        .unwrap();
        while analysis.step().unwrap().unwrap().time < 1.0 {}
        let cut = 1.0_f64.next_up();
        analysis.cut_at(cut);
        assert_eq!(analysis.step().unwrap().unwrap().time, cut);
        let result = analysis.run().unwrap();
        assert_eq!(result.times().last(), Some(&1.000002));
        assert_eq!(analysis.integration().rejected(), 0);
    }
}

#[test]
fn a_failed_half_step_reports_the_device_at_the_time_floor() {
    struct Gap;
    impl Block for Gap {
        fn terminals(&self) -> usize {
            2
        }

        fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
            if (1.00005..1.00015).contains(&v[0]) {
                out.set_current(0, 0, f64::NAN);
            } else {
                Window {
                    g: 1e-3,
                    b: 0.0,
                    limit: 2.0,
                }
                .evaluate(v, gmin, out);
            }
        }
    }
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "a", "0", 1.0)
        .nonlinear("g", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let end = 1.0_f64.next_up().next_up();
    let ramp = Waveform::pwl(vec![(0.0, 1.0), (1.0, 1.0), (end, 1.0002)]).unwrap();
    let sources = Sources::new([("v", ramp)]);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            Tran::new(0.01, 1.01).with(method),
            &sources,
            &InitialConditions::default(),
            &[(&Gap, &[0])],
        )
        .unwrap();
        while analysis.step().unwrap().unwrap().time < 1.0 {}
        assert_eq!(
            refused(analysis.step()),
            TranError::NonConvergence {
                time: 1.0,
                reason: Reason::NonFinite { instance: Some(0) },
            }
        );
        assert_eq!(analysis.integration().time(), 1.0);
    }
}

#[test]
fn a_singular_trial_names_the_floating_node_in_assembly_order() {
    let mut circuit = Circuit::new();
    circuit
        .nonlinear("open", ["x", "a"])
        .voltage_source("v", "a", "0", 1.0);
    let assembly = circuit.assemble().unwrap();
    let open = Window {
        g: 0.0,
        b: 0.0,
        limit: 2.0,
    };
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        Tran {
            uic: true,
            ..Tran::new(1e-6, 1e-3)
        },
        &Sources::default(),
        &InitialConditions::default(),
        &[(&open, &[0])],
    )
    .unwrap();
    analysis.step().unwrap().unwrap();
    assert_eq!(
        refused(analysis.step()),
        TranError::NonConvergence {
            time: 0.0,
            reason: Reason::Singular {
                unknown: assembly.node_unknown("x").unwrap() as usize
            },
        }
    );
}

/// The large companion of a jump on one branch leaves the static current of
/// another branch alone.
#[test]
fn a_jump_keeps_the_current_of_an_independent_branch() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "a", "0", 1.0)
        .resistor("r1", "a", "0", 1e3)
        .capacitor("c1", "a", "0", 1e-6)
        .voltage_source("v2", "b", "0", 0.0)
        .nonlinear("g", ["b", "0"]);
    let assembly = circuit.assemble().unwrap();
    let conductance = Window {
        g: 1e-3,
        b: 0.0,
        limit: 2.0,
    };
    let jump = Waveform::pwl(vec![(0.0, 0.0), (1e-9_f64.next_down(), 0.0), (1e-9, 1.0)]).unwrap();
    let sources = Sources::new([("v2", jump)]);
    let branch = assembly.dimension() - 2;
    assert_eq!(assembly.unknown_name(branch), "i(v1)");
    for method in [Method::Trapezoidal, Method::Gear2] {
        let result = TransientAnalysis::with_blocks(
            &assembly,
            Tran {
                method,
                tmax: Some(1e-10),
                ..Tran::new(1e-10, 2e-9)
            },
            &sources,
            &InitialConditions::default(),
            &[(&conductance, &[0])],
        )
        .unwrap()
        .run()
        .unwrap();
        for k in 0..result.times().len() {
            let current = result.point(k)[branch];
            assert!(
                (current + 1e-3).abs() < 1e-9,
                "{method:?} at {:e}: {current:e}",
                result.times()[k]
            );
        }
    }
}

/// The current of a voltage source after a ramp ends is that of the flat
/// segment, not of the ramp.
#[test]
fn a_completed_voltage_ramp_runs_to_the_stop_time() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "a", "0", -1.0)
        .capacitor("c1", "a", "0", 1e-9)
        .nonlinear("g", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let conductance = Window {
        g: 1e-3,
        b: 0.0,
        limit: 2.0,
    };
    let ramp = Waveform::pwl(vec![(1.0, -1.0), (1.00000001, 0.0)]).unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut analysis = TransientAnalysis::with_blocks(
            &assembly,
            Tran {
                method,
                ..Tran::new(0.01, 1.00000002)
            },
            &Sources::new([("v1", ramp.clone())]),
            &InitialConditions::default(),
            &[(&conductance, &[0])],
        )
        .unwrap();
        let result = analysis.run().unwrap();
        assert_eq!(*result.times().last().unwrap(), 1.00000002);
        let current = result.point(result.times().len() - 1)[1];
        assert!(current.abs() < 1e-9, "{method:?}: {current:e}");
    }
}

/// A charge that is not a number at the initial solution fails the
/// initialization and names its instance.
#[test]
fn a_nonfinite_initial_charge_is_refused() {
    let mut circuit = Circuit::new();
    circuit
        .resistor("r", "out", "0", 1e3)
        .nonlinear("cq", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Offset(Charge { c: 1e-9, k: 0.0 }, f64::NAN);
    for uic in [false, true] {
        let analysis = TransientAnalysis::with_blocks(
            &assembly,
            Tran {
                uic,
                ..Tran::new(1e-6, 1e-3)
            },
            &Sources::default(),
            &InitialConditions::default(),
            &[(&block, &[0])],
        );
        assert_eq!(
            analysis.err(),
            Some(TranError::NonConvergence {
                time: 0.0,
                reason: Reason::NonFinite { instance: Some(0) },
            })
        );
    }
}

/// A charge block with a constant added to the charge of terminal 0 and
/// taken from that of terminal 1.
#[derive(Debug, Clone, Copy)]
struct Offset(Charge, f64);

impl Block for Offset {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        self.0.evaluate(v, gmin, out);
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        self.0.evaluate_charge(v, out);
        for lane in 0..out.lanes() {
            out.set_charge(0, lane, out.charge(0, lane) + self.1);
            out.set_charge(1, lane, out.charge(1, lane) - self.1);
        }
    }
}

/// An open circuit that counts its evaluations and is not a number at the
/// one numbered `fail`.
#[derive(Debug, Default)]
struct Fuse {
    evaluations: Cell<usize>,
    fail: Cell<Option<usize>>,
}

impl Block for Fuse {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        let n = self.evaluations.replace(self.evaluations.get() + 1);
        if self.fail.get() == Some(n) {
            out.set_current(0, 0, f64::NAN);
        }
    }
}

#[test]
fn a_small_cubic_current_still_requires_a_settled_voltage_update() {
    let mut circuit = Circuit::new();
    circuit.nonlinear("cubic", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let cubic = Window {
        g: 0.0,
        b: 1e-12,
        limit: 2.0,
    };
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        Tran {
            uic: true,
            ..Tran::new(1e-6, 1e-3)
        },
        &Sources::default(),
        &InitialConditions {
            nodes: vec![("out".into(), 1.0)],
            ..Default::default()
        },
        &[(&cubic, &[0])],
    )
    .unwrap();
    assert_eq!(analysis.step().unwrap().unwrap().values[0], 1.0);
    assert_eq!(
        refused(analysis.step()),
        TranError::NonConvergence {
            time: 0.0,
            reason: Reason::IterationLimit,
        }
    );
}

/// A first-order lag, `v(n) + tau dv(n)/dt = f(v(g))` with `f` the
/// logistic function, stated on a node `n` with 1 S to the ground and
/// `tau` farads: the form of the inversion-charge delay of a varactor
/// model.
struct Lag {
    tau: f64,
}

impl Block for Lag {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let f = 1.0 / (1.0 + (-v[0]).exp());
        out.set_current(1, 0, v[1] - f);
        out.set_conductance(1, 0, 0, -f * (1.0 - f));
        out.set_conductance(1, 1, 0, 1.0);
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        out.set_charge(1, 0, self.tau * v[1]);
        out.set_capacitance(1, 1, 0, self.tau);
    }
}

/// A time constant far above the step puts `tau / h`, above 1e9 S, on the
/// node: one rounding of its voltage then moves its current by far more
/// than `abstol`. The current test has to allow for that. Cutting the
/// step only raises the conductance, so without the allowance the run
/// rejects trials, shrinks its step and fails or crawls.
#[test]
fn a_long_time_constant_converges_within_the_rounding_of_its_voltage() {
    let (from, to, stop) = (-2.0, 2.0, 200e-9);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "g", "0", from)
        .nonlinear("lag", ["g", "n"]);
    let assembly = circuit.assemble().unwrap();
    let lag = Lag { tau: 0.3 };
    let tran = Tran {
        method: Method::Gear2,
        tmax: Some(0.2e-9),
        reltol: 1e-4,
        vntol: 1e-8,
        abstol: 1e-12,
        ..Tran::new(0.2e-9, stop)
    };
    let sources = Sources::new([("v1", Waveform::pwl(vec![(0.0, from), (stop, to)]).unwrap())]);
    let mut analysis = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &sources,
        &InitialConditions::default(),
        &[(&lag, &[0])],
    )
    .unwrap();

    // The ceiling gives about 1000 steps; the bound stops a crawl.
    let mut last = 0.0;
    for _ in 0..1100 {
        let Some(point) = analysis.step().unwrap() else {
            break;
        };
        last = point.time;
    }
    assert_eq!(last, stop, "the run did not reach its stop time");
    assert_eq!(analysis.integration().rejected(), 0);
}

/// Two inputs with opposite conductances and an output at a node `x` whose
/// current has no root: its magnitude is at least 200 pA.
struct NoRoot;

impl Block for NoRoot {
    fn terminals(&self) -> usize {
        4
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let x = v[2] - 1.0;
        out.set_current(2, 0, 1e6 * (v[0] - v[1]) + 1e-3 * x * x + 2e-10);
        out.set_conductance(2, 0, 0, 1e6);
        out.set_conductance(2, 1, 0, -1e6);
        out.set_conductance(2, 2, 0, 2e-3 * x);
    }
}

/// The rounding allowance of the current test must not grow with inputs
/// whose rounding cannot reach the current: here it would accept a circuit
/// with no solution.
#[test]
fn large_opposite_conductances_do_not_hide_a_missing_solution() {
    for separate in [false, true] {
        let mut circuit = Circuit::new();
        circuit.voltage_source("v1", "p", "0", 1.0);
        let n = if separate {
            circuit.voltage_source("v2", "q", "0", 1.0);
            "q"
        } else {
            "p"
        };
        circuit.nonlinear("none", ["p", n, "x", "0"]);
        let assembly = circuit.assemble().unwrap();
        let block = NoRoot;
        let mut point = OperatingPoint::new(&assembly, &NewtonOptions::default());
        point.block(&block, &[0]).unwrap();
        let result = point.solve();
        assert!(result.is_err(), "separate = {separate}");
    }
}

/// `1e308 (v(p) - v(n))` amperes into `n`.
struct Huge;

impl Block for Huge {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.set_current(1, 0, 1e308 * (v[0] - v[1]));
        out.set_conductance(1, 0, 0, 1e308);
        out.set_conductance(1, 1, 0, -1e308);
    }
}

/// The rounding allowance stays finite beside the largest conductances.
#[test]
fn a_huge_conductance_still_converges_at_an_exact_solution() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "p", "0", 1.0)
        .nonlinear("huge", ["p", "n"]);
    let assembly = circuit.assemble().unwrap();
    let block = Huge;
    let mut point = OperatingPoint::new(&assembly, &NewtonOptions::default());
    point.block(&block, &[0]).unwrap();
    point.solve().unwrap();
}

/// An unrelated MOSFET must leave the ammeter's current in the error norm.
/// The RC output voltage is too small for the voltage tolerance to resolve.
#[test]
fn a_grounded_mosfet_preserves_current_error_control() {
    let mut params = Params::with_polarity(Polarity::Nmos);
    params.set("toxe", 4e-9);
    params.set("cjd", -1e-3);
    let card = Dc::new(params, Polarity::Nmos, 27.0);
    let block = MosfetBlock::new([(&card, &Instance::default())]).unwrap();
    let mut circuit = Circuit::new();
    circuit.nonlinear("m1", block.connections(0, ["0"; 4], "m1"));
    check_ammeter(circuit, &block, None);
}

#[test]
fn a_capacitance_crossing_preserves_an_independent_ammeter() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 0.0)
        .nonlinear("c2", ["in", "0"]);
    let ramp = Waveform::pwl(vec![(0.0, 0.0), (100e-9, 2.0)]).unwrap();
    check_ammeter(circuit, &Stepped, Some(ramp));
}

/// A MOSFET whose gate source returns to the ammeter's own return node
/// supplies its whole charge current locally: none of it passes the
/// ammeter, which keeps its error control.
#[test]
fn a_mosfet_with_a_local_return_preserves_current_error_control() {
    check_mosfet_return(None);
}

/// A small leakage path lets a fraction of the gate current bypass the
/// ammeter and cannot relax step control by the full MOSFET current.
#[test]
fn a_mosfet_with_a_leaky_return_preserves_current_error_control() {
    check_mosfet_return(Some(100e6));
}

fn check_mosfet_return(leak: Option<f64>) {
    let mut params = Params::with_polarity(Polarity::Nmos);
    for (name, value) in [
        ("toxe", 4e-9),
        ("toxm", 4e-9),
        ("toxp", 4e-9),
        ("paramchk", 0.0),
        ("vth0", 0.4),
        ("u0", 0.04),
    ] {
        params.set(name, value);
    }
    let card = Dc::new(params, Polarity::Nmos, 27.0);
    let instance = Instance {
        w: 10e-6,
        l: 1e-6,
        m: 300.0,
        ..Default::default()
    };
    let block = MosfetBlock::new([(&card, &instance)]).unwrap();
    let ramp_stop = 20e-9;
    let slope = (0.9 - 0.2) / ramp_stop;
    let stop = if leak.is_some() { ramp_stop } else { 100e-9 };
    let mut voltages = vec![0.0; block.terminals()];
    let mut charges = Charges::new(block.terminals(), 1);
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "gate", "sense", 0.0)
            .resistor("rret", "ret", "sense", 1.0)
            .nonlinear(
                "m1",
                block.connections(0, ["ret", "gate", "ret", "ret"], "m1"),
            );
        if let Some(leak) = leak {
            circuit.resistor("rleak", "ret", "0", leak);
        }
        let ramp = Waveform::pwl(vec![(0.0, 0.2), (ramp_stop, 0.9)]).unwrap();
        let mut tran = Tran::new(10e-12, stop);
        tran.method = method;
        let bypass = |t| match leak {
            // Rret / (Rret + Rleak) of the gate current bypasses the
            // ammeter. At 100 MΩ, evaluating the capacitance at the ramp
            // voltage resolves this correction below 1 pA.
            Some(leak) if t > 0.0 => {
                voltages[1] = 0.2 + slope * t;
                block.evaluate_charge(&voltages, &mut charges);
                charges.capacitance(1, 1, 0) * slope / (1.0 + leak)
            }
            _ => 0.0,
        };
        let worst = ammeter_error(circuit, &block, Some(ramp), tran, bypass);
        assert!(
            worst < 5e-11,
            "{method:?}, bypass {leak:?}: ammeter error {worst:e} A"
        );
    }
}

fn check_ammeter(circuit: Circuit, block: &dyn Block, ramp: Option<Waveform>) {
    let worst = ammeter_error(circuit, block, ramp, Tran::new(10e-12, 100e-9), |_| 0.0);
    assert!(worst < 5e-11, "ammeter error {worst:e} A");
}

fn ammeter_error(
    mut circuit: Circuit,
    block: &dyn Block,
    ramp: Option<Waveform>,
    mut tran: Tran,
    mut bypass: impl FnMut(f64) -> f64,
) -> f64 {
    circuit
        .current_source("i1", "0", "out", 0.0)
        .capacitor("c1", "out", "0", 1e-9)
        .resistor("r1", "out", "sense", 1.0)
        .voltage_source("vsense", "sense", "0", 0.0);
    let assembly = circuit.assemble().unwrap();
    let stop = tran.tstop;
    tran.tmax = Some(2e-9);
    let sine = Waveform::sin(0.0, 10e-9, Some(1e9), None, None, None, stop).unwrap();
    let sources = Sources::new([("i1", sine)].into_iter().chain(ramp.map(|w| ("v1", w))));
    let result = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &sources,
        &Default::default(),
        &[(block, &[0])],
    )
    .unwrap()
    .run()
    .unwrap();
    assert_eq!(result.times().last(), Some(&stop));
    let (tau, w) = (1e-9, TAU * 1e9);
    let wt = w * tau;
    result
        .times()
        .iter()
        .zip(result.signal("i(vsense)").unwrap())
        .map(|(&t, measured)| {
            let rc = 10e-9 / (1.0 + wt * wt)
                * ((w * t).sin() - wt * (w * t).cos() + wt * (-t / tau).exp());
            (measured - (rc - bypass(t))).abs()
        })
        .fold(0.0, f64::max)
}

/// A capacitance that steps from 1 pF to 2 pF at 1 V, as a junction's steps
/// at zero bias: the charge is continuous and its derivative is not.
struct Stepped;

impl Block for Stepped {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn capacitance_may_jump(&self) -> bool {
        true
    }

    fn capacitance_crossing(&self, before: &[f64], after: &[f64]) -> bool {
        let lanes = before.len() / 2;
        let below = |v: &[f64], lane: usize| v[lane] - v[lanes + lane] < 1.0;
        (0..lanes).any(|lane| below(before, lane) != below(after, lane))
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let c = if voltage < 1.0 { 1e-12 } else { 2e-12 };
            let charge = c * voltage - if voltage < 1.0 { 0.0 } else { 1e-12 };
            for (row, column, sign) in [(0, 0, 1.0), (0, 1, -1.0), (1, 0, -1.0), (1, 1, 1.0)] {
                out.set_capacitance(row, column, lane, sign * c);
            }
            out.set_charge(0, lane, charge);
            out.set_charge(1, lane, -charge);
        }
    }
}

/// A ramp across a block whose capacitance steps: the current of the source
/// steps with it, however short the time step, so a step control that
/// weighs that current against its prediction never gets past the point.
#[test]
fn a_capacitance_step_across_a_source_does_not_stall_the_step_control() {
    // 1 V/us, so the capacitance steps at 1 us.
    let ramp = Waveform::pulse(
        0.0,
        2.0,
        Some(0.0),
        Some(2e-6),
        Some(1e-6),
        Some(1e-6),
        Some(10e-6),
        1e-8,
        2e-6,
    )
    .unwrap();
    let sources = Sources::new([("v1", ramp)]);
    // Probe 1 observes in series and by controlled copies, probe 2 by the
    // difference of the two opposite terminal currents.
    for (method, probe) in [Method::Trapezoidal, Method::Gear2]
        .into_iter()
        .flat_map(|method| [0, 1, 2].map(|probe| (method, probe)))
    {
        let mut circuit = Circuit::new();
        circuit.voltage_source("v1", "in", "0", 0.0);
        // An ideal ammeter in series carries the same step of current.
        if probe == 1 {
            circuit.voltage_source("vsense", "in", "cap", 0.0);
        }
        match probe {
            0 => circuit.nonlinear("c1", ["in", "0"]),
            1 => circuit.nonlinear("c1", ["cap", "0"]),
            _ => circuit
                .nonlinear("c1", ["in", "ret"])
                .voltage_source("v2", "ret", "0", 0.0)
                .cccs("fp", "copy", "0", "v1", 1.0)
                .cccs("fn", "copy", "0", "v2", -1.0)
                .voltage_source("vcopy", "copy", "0", 0.0),
        };
        // A controlled copy of the current steps too, and draws nothing.
        if probe == 1 {
            circuit
                .cccs("fcopy", "copy", "0", "v1", 1000.0)
                .voltage_source("vcopy", "copy", "0", 0.0)
                // A voltage copy: the step reaches an algebraic voltage.
                .ccvs("hcopy", "hout", "0", "v1", 1e6);
        }
        let assembly = circuit.assemble().unwrap();
        let mut tran = Tran::new(1e-8, 2e-6);
        tran.method = method;
        let blocks: [(&dyn Block, &[usize]); 1] = [(&Stepped, &[0])];
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &blocks)
                .unwrap()
                .run()
                .unwrap();
        let current = result.signal("i(v1)").unwrap();
        // The charge the source delivered: 1 pC below the step, 2 pC above.
        let delivered: f64 = result
            .times()
            .windows(2)
            .zip(current.windows(2))
            .map(|(t, i)| -0.5 * (t[1] - t[0]) * (i[0] + i[1]))
            .sum();
        assert!(
            (delivered - 3e-12).abs() < 3e-14,
            "{method:?}, probe {probe}: {delivered}"
        );
    }
}

/// The ammeter in series with the capacitance itself, on a smooth
/// waveform: a block's charge must not loosen the error control of the
/// current that supplies it.
#[test]
fn a_smooth_charge_current_keeps_its_error_control() {
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "out", 0.0)
        .resistor("r1", "out", "0", 1.0)
        .voltage_source("vsense", "out", "sense", 0.0)
        .nonlinear("c1", ["sense", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Charge { c: 1e-9, k: 0.0 };
    let (tau, w) = (1e-9, TAU * 1e9);
    let wt = w * tau;
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-12, 100e-9);
        tran.tmax = Some(2e-9);
        tran.method = method;
        let sine = Waveform::sin(0.0, 10e-9, Some(1e9), None, None, None, tran.tstop).unwrap();
        let sources = Sources::new([("i1", sine)]);
        let blocks: [(&dyn Block, &[usize]); 1] = [(&block, &[0])];
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &blocks)
                .unwrap()
                .run()
                .unwrap();
        let worst = result
            .times()
            .iter()
            .zip(result.signal("i(vsense)").unwrap())
            .map(|(&t, measured)| {
                let resistor = 10e-9 / (1.0 + wt * wt)
                    * ((w * t).sin() - wt * (w * t).cos() + wt * (-t / tau).exp());
                (measured - (10e-9 * (w * t).sin() - resistor)).abs()
            })
            .fold(0.0, f64::max);
        assert!(worst < 2e-10, "{method:?}: ammeter error {worst:e} A");
    }
}

/// The transient's current test must not accept the circuit with no
/// solution either, whether it starts from `uic` values or not.
#[test]
fn large_opposite_conductances_do_not_hide_a_missing_transient_solution() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "p", "0", 1.0)
        .nonlinear("none", ["p", "p", "x", "0"]);
    let assembly = circuit.assemble().unwrap();
    let initial = InitialConditions {
        nodes: vec![("p".into(), 1.0), ("x".into(), 1.0005)],
        ..Default::default()
    };
    for uic in [false, true] {
        let mut tran = Tran::new(1e-9, 10e-9);
        tran.uic = uic;
        let blocks: [(&dyn Block, &[usize]); 1] = [(&NoRoot, &[0])];
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &Sources::default(), &initial, &blocks)
                .and_then(|mut analysis| analysis.run());
        assert!(result.is_err(), "uic = {uic}");
    }
}

/// A MOSFET gate at a bias that does not move its capacitance: the current
/// that supplies it keeps the ordinary error control, although the block
/// declares that its capacitance can jump.
#[test]
fn a_smooth_mosfet_gate_current_keeps_its_error_control() {
    check_gate_ammeter(false);
}

/// A second MOSFET with no electrical path to the first, its capacitance
/// moving, earns the first one's current no allowance.
#[test]
fn an_unrelated_moving_capacitance_keeps_the_gate_current_error_control() {
    check_gate_ammeter(true);
}

fn check_gate_ammeter(neighbour: bool) {
    let mut params = Params::with_polarity(Polarity::Nmos);
    params.set("toxe", 4e-9);
    let card = Dc::new(params, Polarity::Nmos, 27.0);
    let instance = Instance {
        w: 10e-6,
        l: 1e-6,
        m: 300.0,
        ..Default::default()
    };
    let block = MosfetBlock::new([(&card, &instance)]).unwrap();
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "out", 0.0)
        .resistor("r1", "out", "0", 100.0)
        .voltage_source("vsense", "out", "gate", 0.0)
        .nonlinear("m1", block.connections(0, ["0", "gate", "0", "0"], "m1"));
    let small = Instance {
        w: 0.5e-6,
        l: 0.5e-6,
        ..Default::default()
    };
    let other = MosfetBlock::new([(&card, &small)]).unwrap();
    if neighbour {
        circuit
            .voltage_source("v2", "g2", "0", 0.1)
            .nonlinear("m2", other.connections(0, ["0", "g2", "0", "0"], "m2"));
    }
    let assembly = circuit.assemble().unwrap();
    let mut charges = Charges::new(block.terminals(), 1);
    block.evaluate_charge(&vec![0.0; block.terminals()], &mut charges);
    let c = charges.capacitance(1, 1, 0);
    let w = TAU * 1e9;
    let tau = 100.0 * c;
    let wt = w * tau;
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-12, 100e-9);
        tran.tmax = Some(2e-9);
        tran.method = method;
        let sine = Waveform::sin(0.0, 10e-9, Some(1e9), None, None, None, tran.tstop).unwrap();
        let mut drives = vec![("i1", sine)];
        if neighbour {
            let ramp = Waveform::pwl(vec![(0.0, 0.1), (100e-9, 0.2)]).unwrap();
            drives.push(("v2", ramp));
        }
        let sources = Sources::new(drives);
        let mut blocks: Vec<(&dyn Block, &[usize])> = vec![(&block, &[0])];
        if neighbour {
            blocks.push((&other, &[1]));
        }
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &blocks)
                .unwrap()
                .run()
                .unwrap();
        let worst = result
            .times()
            .iter()
            .zip(result.signal("i(vsense)").unwrap())
            .map(|(&t, measured)| {
                let resistor = 10e-9 / (1.0 + wt * wt)
                    * ((w * t).sin() - wt * (w * t).cos() + wt * (-t / tau).exp());
                (measured - (10e-9 * (w * t).sin() - resistor)).abs()
            })
            .fold(0.0, f64::max);
        assert!(
            worst < 2e-10,
            "{method:?}: ammeter error {worst:e} A, C = {c:e}"
        );
    }
}

/// A [`MosfetBlock`] that does not declare its capacitance jumps.
struct NoJump<'a>(&'a MosfetBlock);

impl Block for NoJump<'_> {
    fn terminals(&self) -> usize {
        self.0.terminals()
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        self.0.evaluate(v, gmin, out);
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        self.0.evaluate_charge(v, out);
    }
}

/// A gate driven where its capacitance moves smoothly with bias: the
/// current that supplies it is resolved as it is when the block declares
/// no jump. Moving every node of the circuit together changes nothing of
/// that.
#[test]
fn a_varying_mosfet_gate_current_keeps_its_error_control() {
    let mut params = Params::with_polarity(Polarity::Nmos);
    for (name, value) in [
        ("toxe", 4e-9),
        ("toxm", 4e-9),
        ("toxp", 4e-9),
        ("paramchk", 0.0),
        ("vth0", 0.4),
        ("u0", 0.04),
    ] {
        params.set(name, value);
    }
    let card = Dc::new(params, Polarity::Nmos, 27.0);
    let instance = Instance {
        w: 10e-6,
        l: 1e-6,
        m: 300.0,
        ..Default::default()
    };
    let block = MosfetBlock::new([(&card, &instance)]).unwrap();
    let smooth = NoJump(&block);
    let methods = [Method::Trapezoidal, Method::Gear2];
    for (cm, method) in ["0", "cm"]
        .into_iter()
        .flat_map(|cm| methods.map(|method| (cm, method)))
    {
        let mut circuit = Circuit::new();
        if cm != "0" {
            circuit.voltage_source("vcm", cm, "0", 0.0);
        }
        circuit
            .voltage_source("vb", "bias", cm, 0.4)
            .current_source("i1", cm, "out", 0.0)
            .resistor("r1", "out", "bias", 100.0)
            .voltage_source("vsense", "out", "gate", 0.0)
            .nonlinear("m1", block.connections(0, [cm, "gate", cm, cm], "m1"));
        let assembly = circuit.assemble().unwrap();
        let run = |block: &dyn Block, tmax: f64| {
            let mut tran = Tran::new(10e-12, 20e-9);
            tran.tmax = Some(tmax);
            tran.method = method;
            let sine = Waveform::sin(0.0, 1e-6, Some(1e9), None, None, None, tran.tstop).unwrap();
            let mut sources = vec![("i1", sine)];
            if cm != "0" {
                let ramp = [(0.0, 0.0), (5e-9, 0.0), (5.7e-9, 0.5), (20e-9, 0.5)];
                sources.push(("vcm", Waveform::pwl(ramp.to_vec()).unwrap()));
            }
            let sources = Sources::new(sources);
            let blocks: [(&dyn Block, &[usize]); 1] = [(block, &[0])];
            let result = TransientAnalysis::with_blocks(
                &assembly,
                tran,
                &sources,
                &Default::default(),
                &blocks,
            )
            .unwrap()
            .run()
            .unwrap();
            let current = result.signal("i(vsense)").unwrap().to_vec();
            (result.times().to_vec(), current)
        };
        let (fine_t, fine_i) = run(&smooth, 1e-12);
        let worst = |(times, current): (Vec<f64>, Vec<f64>)| {
            times
                .iter()
                .zip(current)
                .map(|(&t, measured)| {
                    let at = fine_t
                        .partition_point(|&s| s < t)
                        .clamp(1, fine_t.len() - 1);
                    let w = (t - fine_t[at - 1]) / (fine_t[at] - fine_t[at - 1]);
                    (measured - (fine_i[at - 1] + w * (fine_i[at] - fine_i[at - 1]))).abs()
                })
                .fold(0.0, f64::max)
        };
        let (ordinary, jumping) = (worst(run(&smooth, 2e-9)), worst(run(&block, 2e-9)));
        assert!(
            jumping < 5e-9,
            "{method:?}, reference {cm}: ammeter error {jumping:e} A, {ordinary:e} A without the jump"
        );
    }
}

/// Two drains ramped through zero bias in opposite directions, and a
/// probe of the difference of their currents. The junction steps of the
/// two devices add in the probe: an allowance that let their drives cancel
/// there would stop the run.
#[test]
fn a_differential_probe_of_complementary_drains_does_not_stop_the_run() {
    let device = |polarity: Polarity, vth0: f64| {
        let mut params = Params::with_polarity(polarity);
        for (name, value) in [
            ("toxe", 4e-9),
            ("toxm", 4e-9),
            ("toxp", 4e-9),
            ("paramchk", 0.0),
            ("vth0", vth0),
            ("u0", 0.04),
            ("cjd", 1e-3),
            ("cjswd", 1e-9),
            ("cjswgd", 0.1e-9),
            ("permod", 1.0),
        ] {
            params.set(name, value);
        }
        Dc::new(params, polarity, 27.0)
    };
    let n = device(Polarity::Nmos, 0.4);
    let p = device(Polarity::Pmos, -0.4);
    let instance = Instance {
        w: 2e-6,
        l: 0.2e-6,
        ad: 4e-12,
        pd: 0.0,
        ..Default::default()
    };
    let block = MosfetBlock::new([(&n, &instance), (&p, &instance)]).unwrap();
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vn", "dn", "0", 0.0)
        .voltage_source("vp", "dp", "0", 0.0)
        .nonlinear("mn", block.connections(0, ["dn", "0", "0", "0"], "mn"))
        .nonlinear("mp", block.connections(1, ["dp", "0", "0", "0"], "mp"))
        .cccs("fn", "copy", "0", "vn", 1.0)
        .cccs("fp", "copy", "0", "vp", -1.0)
        .voltage_source("vcopy", "copy", "0", 0.0);
    let assembly = circuit.assemble().unwrap();
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(10e-12, 2e-9);
        tran.method = method;
        let ramp = |from: f64| {
            Waveform::pulse(
                from,
                -from,
                Some(0.0),
                Some(2e-9),
                Some(1e-9),
                Some(1e-9),
                Some(10e-9),
                tran.tstep,
                tran.tstop,
            )
            .unwrap()
        };
        let sources = Sources::new([("vn", ramp(-10e-3)), ("vp", ramp(10e-3))]);
        let blocks: [(&dyn Block, &[usize]); 1] = [(&block, &[0, 1])];
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &blocks)
                .and_then(|mut analysis| analysis.run());
        assert!(result.is_ok(), "{method:?}: {:?}", result.err());
    }
}

/// [`NoRoot`] with a charge between its two inputs, returned through the
/// output: zero whenever the inputs are tied.
struct NoRootWithCharge;

impl Block for NoRootWithCharge {
    fn terminals(&self) -> usize {
        4
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        NoRoot.evaluate(v, gmin, out);
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let c = 1e-6;
        let charge = c * (v[0] - v[1]);
        out.set_charge(2, 0, charge);
        out.set_charge(3, 0, -charge);
        for (row, sign) in [(2, 1.0), (3, -1.0)] {
            out.set_capacitance(row, 0, 0, sign * c);
            out.set_capacitance(row, 1, 0, -sign * c);
        }
    }
}

/// Capacitances that cancel on a tied node, or sit at zero volts, earn no
/// rounding allowance.
#[test]
fn a_tied_charge_does_not_hide_a_missing_transient_solution() {
    // Tied at 1 V, then each input on its own source: at 0 V nothing of
    // the charge can round.
    // Or tied by a 0 V source, as two nodes at one potential.
    for (bias, second) in [(1.0, "p"), (0.0, "0"), (1.0, "q")] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "p", "0", bias)
            .nonlinear("none", ["p", second, "x", "0"]);
        if second == "q" {
            circuit.voltage_source("vq", "q", "p", 0.0);
        }
        let assembly = circuit.assemble().unwrap();
        let mut initial = InitialConditions {
            nodes: vec![("p".into(), bias), ("x".into(), 1.0005)],
            ..Default::default()
        };
        if second == "q" {
            initial.nodes.push(("q".into(), bias));
        }
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = Tran::new(1e-9, 10e-9);
            tran.uic = true;
            tran.method = method;
            let blocks: [(&dyn Block, &[usize]); 1] = [(&NoRootWithCharge, &[0])];
            let result = TransientAnalysis::with_blocks(
                &assembly,
                tran,
                &Sources::default(),
                &initial,
                &blocks,
            )
            .and_then(|mut analysis| analysis.run());
            assert!(result.is_err(), "{method:?}, bias {bias}");
        }
    }
}

/// A node with a strictly positive conduction current and a charge
/// controlled by a separate voltage. The offset represents an internal bias.
struct NoRootWithControlCharge {
    bias: f64,
}

impl Block for NoRootWithControlCharge {
    fn terminals(&self) -> usize {
        3
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let x = v[1] - v[2] - 1.0;
        let current = 1e-3 * x * x + 2e-10;
        let slope = 2e-3 * x;
        for (row, sign) in [(1, 1.0), (2, -1.0)] {
            out.set_current(row, 0, sign * current);
            out.set_conductance(row, 1, 0, sign * slope);
            out.set_conductance(row, 2, 0, -sign * slope);
        }
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn charge_voltage_scale(&self) -> f64 {
        self.bias
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let c = 1e-6;
        let charge = c * (self.bias + v[0] - v[2]);
        for (row, sign) in [(1, 1.0), (2, -1.0)] {
            out.set_charge(row, 0, sign * charge);
            out.set_capacitance(row, 0, 0, sign * c);
            out.set_capacitance(row, 2, 0, -sign * c);
        }
    }
}

/// A fixed control voltage stores a charge that never moves, even when
/// the charge comes entirely from an internal bias.
#[test]
fn a_held_control_charge_does_not_hide_a_missing_transient_solution() {
    for (bias, control) in [(0.0, 1.0), (1.0, 0.0)] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "p", "0", control)
            .nonlinear("none", ["p", "x", "0"]);
        let assembly = circuit.assemble().unwrap();
        let initial = InitialConditions {
            nodes: vec![("p".into(), control), ("x".into(), 1.0005)],
            ..Default::default()
        };
        for method in [Method::Trapezoidal, Method::Gear2] {
            let mut tran = Tran::new(1e-9, 10e-9);
            tran.uic = true;
            tran.method = method;
            let block = NoRootWithControlCharge { bias };
            let result = TransientAnalysis::with_blocks(
                &assembly,
                tran,
                &Sources::default(),
                &initial,
                &[(&block, &[0])],
            )
            .and_then(|mut analysis| analysis.run());
            assert!(
                matches!(
                    result,
                    Err(TranError::NonConvergence {
                        time: 0.0,
                        reason: Reason::IterationLimit
                    })
                ),
                "{method:?}, internal bias {bias}: {:?}",
                result.err()
            );
        }
    }
}

/// [`NoRoot`] with charges that never change, however large.
struct NoRootWithOffset;

impl Block for NoRootWithOffset {
    fn terminals(&self) -> usize {
        4
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        NoRoot.evaluate(v, gmin, out);
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, _v: &[f64], out: &mut Charges) {
        out.set_charge(2, 0, 1e-6);
        out.set_charge(3, 0, -1e-6);
    }
}

/// A constant charge carries no current and earns no rounding allowance.
#[test]
fn a_constant_charge_offset_does_not_hide_a_missing_transient_solution() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "p", "0", 1.0)
        .nonlinear("none", ["p", "p", "x", "0"]);
    let assembly = circuit.assemble().unwrap();
    let initial = InitialConditions {
        nodes: vec![("p".into(), 1.0), ("x".into(), 1.0005)],
        ..Default::default()
    };
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = Tran::new(1e-9, 10e-9);
        tran.uic = true;
        tran.method = method;
        let blocks: [(&dyn Block, &[usize]); 1] = [(&NoRootWithOffset, &[0])];
        let result =
            TransientAnalysis::with_blocks(&assembly, tran, &Sources::default(), &initial, &blocks)
                .and_then(|mut analysis| analysis.run());
        assert!(result.is_err(), "{method:?}");
    }
}

/// A conductance that cannot be evaluated at zero volts, as a compiled
/// model whose card meets `pow(0, 0)` there.
struct NotAtZero;

impl Block for NotAtZero {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            // NaN at zero volts, exactly one elsewhere.
            let one = if voltage == 0.0 { f64::NAN } else { 1.0 };
            out.set_current(0, lane, 1e-3 * voltage * one);
            out.set_current(1, lane, -1e-3 * voltage * one);
            for (row, column, sign) in [(0, 0, 1.0), (0, 1, -1.0), (1, 0, -1.0), (1, 1, 1.0)] {
                out.set_conductance(row, column, lane, sign * 1e-3 * one);
            }
        }
    }
}

#[test]
fn nodeset_starts_the_operating_point_without_holding_the_node() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "out", 1e3)
        .nonlinear("d1", ["out", "0"]);
    let assembly = circuit.assemble().unwrap();
    let (tran, sources) = (Tran::new(1e-9, 10e-9), Sources::default());
    let initial = InitialConditions::default();
    let run = |nodeset: &[(&str, f64)]| {
        TransientAnalysis::with_blocks_and_nodeset(
            &assembly,
            tran.clone(),
            &sources,
            &initial,
            nodeset,
            &[(&NotAtZero, &[0])],
        )
        .and_then(|mut analysis| analysis.run())
    };

    assert!(matches!(run(&[]), Err(TranError::OperatingPoint(_))));
    // The divider sets the node to 0.5 V, whatever the guess was.
    let result = run(&[("in", 1.0), ("out", 0.9)]).unwrap();
    for &out in &result.signal("v(out)").unwrap() {
        assert!((out - 0.5).abs() < 1e-9, "{out}");
    }
    assert_eq!(
        run(&[("nowhere", 1.0)]).unwrap_err(),
        TranError::UnknownNode {
            node: "nowhere".to_owned()
        }
    );
    assert!(matches!(
        run(&[("out", f64::NAN)]),
        Err(TranError::BadTran { .. })
    ));
}

/// A capacitor to an otherwise floating node, which makes the DC system
/// singular and starts the run through the charge-based fallback.
struct Floating;

impl Block for Floating {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
    }

    fn gmin_only_while_stepping(&self) -> bool {
        true
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let charge = 1e-12 * (v[0] - v[1]);
        for (row, sign) in [(0, 1.0), (1, -1.0)] {
            out.set_charge(row, 0, sign * charge);
            out.set_capacitance(row, 0, 0, sign * 1e-12);
            out.set_capacitance(row, 1, 0, -sign * 1e-12);
        }
    }
}

#[test]
fn nodeset_survives_the_charge_based_startup() {
    let run = |assembly: &Assembly, nodeset: &[(&str, f64)], device: &dyn Block| {
        TransientAnalysis::with_blocks_and_nodeset(
            assembly,
            Tran::new(1e-9, 10e-9),
            &Sources::default(),
            &InitialConditions::default(),
            nodeset,
            &[(device, &[0]), (&Floating, &[1])],
        )
        .and_then(|mut analysis| analysis.run())
        .unwrap()
    };

    // i = 1e-3 (v^3 - v) has operating points at -1, 0 and 1 V.
    let bistable = Polynomial::new(-1e-3, 1e-3);
    let mut circuit = Circuit::new();
    circuit
        .nonlinear("d1", ["out", "0"])
        .nonlinear("cf", ["out", "float"]);
    let assembly = circuit.assemble().unwrap();
    for guess in [1.0, -1.0] {
        let result = run(&assembly, &[("out", guess), ("float", guess)], &bistable);
        for &out in &result.signal("v(out)").unwrap() {
            assert!((out - guess).abs() < 1e-6, "{out}");
        }
    }

    // A block that is not finite at zero bias, started away from it.
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "out", 1e3)
        .nonlinear("d1", ["out", "0"])
        .nonlinear("cf", ["out", "float"]);
    let assembly = circuit.assemble().unwrap();
    let result = run(&assembly, &[("in", 1.0), ("out", 0.9)], &NotAtZero);
    for &out in &result.signal("v(out)").unwrap() {
        assert!((out - 0.5).abs() < 1e-6, "{out}");
    }
}
