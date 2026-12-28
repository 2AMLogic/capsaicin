//! Compiled with the freshly emitted devices by the integration test.
pub use capsaicin_verilog_a_devices::support;

pub mod angle;
pub mod binding;
pub mod charged_slope;
pub mod charges;
pub mod conditional;
pub mod derivative;
pub mod divided;
pub mod guarded;
pub mod junction;
pub mod logarithm;
pub mod normalized;
pub mod powerlaw;
pub mod product;
pub mod radial;
pub mod slopes;
pub mod transfer;
pub mod transconductance;
pub mod varactor;

use capsaicin::newton::{Block, Charges, Linearized};
use capsaicin::transient::{ChargeHistory, Rule, Trial};
use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::{Config, FsProvider, Lowerer, Model, Parser, Preprocessor};
use support::{Argument, BindError, Constants};

fn model(name: &str) -> Model {
    let source = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file("fixtures/models.va")
        .unwrap();
    let tree = Parser::default().parse(source).unwrap();
    Lowerer::new()
        .lower(&tree)
        .unwrap()
        .into_iter()
        .find(|m| m.name == name)
        .unwrap()
}

fn compare(
    model: &mut Model,
    block: &dyn Block,
    lanes: &[&[f64]],
    parameters: &[Vec<Value>],
    constants: Constants,
) {
    compare_to(model, block, lanes, parameters, constants, 0.0);
}

/// `actual` against `expected`, exactly at a zero tolerance, or within
/// the relative `tolerance`.
fn within(tolerance: f64, actual: f64, expected: f64, what: &str) {
    if tolerance == 0.0 {
        assert_eq!(actual, expected, "{what}");
    } else {
        assert!(
            (actual - expected).abs() <= tolerance * expected.abs().max(f64::MIN_POSITIVE),
            "{what}: {actual:e} here, {expected:e} in the graph"
        );
    }
}

/// [`compare`] with the currents exact and the conductances within the
/// relative `tolerance`: a second derivative, as a `ddx` feeding a flow
/// gives, is plain arithmetic over the graph's exact sums.
fn compare_to(
    model: &mut Model,
    block: &dyn Block,
    lanes: &[&[f64]],
    parameters: &[Vec<Value>],
    constants: Constants,
    tolerance: f64,
) {
    let terminals = block.terminals();
    let voltages: Vec<_> = (0..terminals)
        .flat_map(|port| lanes.iter().map(move |v| v[port]))
        .collect();
    let mut out = Linearized::new(terminals, lanes.len());
    block.evaluate(&voltages, 0.0, &mut out);
    let mut charges = Charges::new(terminals, lanes.len());
    block.evaluate_charge(&voltages, &mut charges);
    for (lane, v) in lanes.iter().enumerate() {
        let potential = |net| v[model.ports.iter().position(|&p| p == net).unwrap()];
        let probes: Vec<_> = model
            .voltages
            .iter()
            .map(|probe| potential(probe.plus) - potential(probe.minus.unwrap()))
            .collect();
        let mut inputs = Inputs::new(&probes, &parameters[lane], 300.0);
        inputs.constants.boltzmann = constants.boltzmann;
        inputs.constants.charge = constants.charge;
        let reference = model.jacobian(&inputs);
        // The Jacobian fails on an operating point that is not finite, on
        // a charge that is not and on a derivative that is not; the block
        // marks the lane in the output that carries each.
        assert_eq!(
            out.is_finite(lane) && charges.is_finite(lane),
            reference.is_ok(),
            "{} lane {lane}: {reference:?}",
            model.name
        );
        if let Ok(reference) = reference {
            for (i, &net) in model.ports.iter().enumerate() {
                let expected = reference.point.currents[net]
                    .as_ref()
                    .map_or(0.0, Value::to_real);
                assert_eq!(
                    out.current(i, lane),
                    expected,
                    "{} current {i}, lane {lane}",
                    model.name
                );
                for (j, &other) in model.ports.iter().enumerate() {
                    within(
                        tolerance,
                        out.conductance(i, j, lane),
                        reference.conductance[net][other],
                        &format!("{} slope {i},{j}, lane {lane}", model.name),
                    );
                }
                // The charge and the capacitances, which the graph holds as
                // an exact sum where the block uses plain arithmetic.
                let charge = |flow: &Option<capsaicin_verilog_a::diff::FlowJacobian>| {
                    flow.as_ref().map_or(0.0, |flow| flow.charge_value)
                };
                let scale = charge(&reference.currents[net]).abs().max(f64::MIN_POSITIVE);
                assert!(
                    (charges.charge(i, lane) - charge(&reference.currents[net])).abs()
                        <= 1e-12 * scale,
                    "{} charge {i}, lane {lane}: {} against {}",
                    model.name,
                    charges.charge(i, lane),
                    charge(&reference.currents[net])
                );
                for (j, &other) in model.ports.iter().enumerate() {
                    let expected = reference.capacitance[net][other];
                    within(
                        tolerance.max(1e-12),
                        charges.capacitance(i, j, lane),
                        expected,
                        &format!("{} capacitance {i},{j}, lane {lane}", model.name),
                    );
                }
            }
        }
    }
}

#[test]
fn selected_arm_and_thermal_argument_have_the_graphs_derivatives() {
    use transfer::{TransferProbe, TransferProbeInstance};
    let instance = TransferProbeInstance::bind(300.0, &[]).unwrap();
    let mut block = TransferProbe::from_instances(&[instance.clone(), instance]).unwrap();
    let mut reference = model("transfer{probe}");
    for constants in [Constants::LRM, Constants::CODATA_2018] {
        block.constants = constants;
        compare(
            &mut reference,
            &block,
            &[&[1.0, 0.0, 1.0], &[-1.0, 0.0, -1.0]],
            &[vec![], vec![]],
            constants,
        );
    }
}

#[test]
#[should_panic(expected = "transfer{probe}: 2 instances, 1 lanes bound")]
fn the_lane_diagnostic_prints_the_original_module_name() {
    let instance = transfer::TransferProbeInstance::bind(300.0, &[]).unwrap();
    let block = transfer::TransferProbe::from_instances(&[instance]).unwrap();
    block.evaluate(&[0.0; 6], 0.0, &mut Linearized::new(3, 2));
}

#[test]
fn signed_terminal_currents_and_conductances_keep_the_residual() {
    let mut reference = model("junction");
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    for (large, small) in [(1.0e16, 1.0), (1.0e308, 1.0e308)] {
        let values = [Some(Value::Real(large)), Some(Value::Real(small))];
        parameters.push(reference.parameter_values(300.0, &values).unwrap());
        instances.push(
            junction::JunctionInstance::bind(
                300.0,
                &[("main_gain", large.into()), ("residual_gain", small.into())],
            )
            .unwrap(),
        );
    }
    let block = junction::Junction::from_instances(&instances).unwrap();
    compare(
        &mut reference,
        &block,
        &[&[1.0, 0.0, 0.0, 0.0][..]; 2],
        &parameters,
        Constants::LRM,
    );
}

#[test]
fn gmin_stamps_can_cancel_across_branches() {
    let instance = junction::JunctionInstance::bind(
        300.0,
        &[
            ("main_gain", 0.0.into()),
            ("residual_gain", (-1e-16).into()),
        ],
    )
    .unwrap();
    let block = junction::Junction::from_instances(&[instance]).unwrap();
    let mut out = Linearized::new(4, 1);
    block.evaluate(&[0.0, -1e16, 1e16, -1.0], 1.0, &mut out);
    // One ampere from the model; the three shunts contribute +1e16, -1e16 and +1.
    assert_eq!(out.current(0, 0), 2.0);
}

#[test]
fn only_errors_on_executed_paths_invalidate_the_lane() {
    let mut reference = model("guarded");
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    let mut lanes: Vec<&[f64]> = Vec::new();
    for mode in 0..=7 {
        for bias in [&[-1.0, 0.0], &[1.0, 0.0], &[0.0, 0.0]] {
            lanes.push(bias);
            instances
                .push(guarded::GuardedInstance::bind(300.0, &[("mode", mode.into())]).unwrap());
            parameters.push(
                reference
                    .parameter_values(300.0, &[Some(Value::Integer(mode))])
                    .unwrap(),
            );
        }
    }
    let block = guarded::Guarded::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
}

#[test]
fn all_constructors_use_derived_parameters_and_their_ranges() {
    use binding::{Binding, BindingColumns, BindingInstance};
    let mut reference = model("binding");
    let instance = BindingInstance::bind(300.0, &[]).unwrap();
    assert_eq!(instance.k, 3);
    assert_eq!(instance.temperature, 300.0);
    assert_eq!(instance.temperature_, 4.0);
    let params = reference.parameter_values(300.0, &[]).unwrap();
    let block = Binding::from_instances(&[instance]).unwrap();
    compare(
        &mut reference,
        &block,
        &[&[1.0, 0.0]],
        &[params],
        Constants::LRM,
    );
    let columns = |scale, gain| BindingColumns {
        scale: vec![scale],
        gain: vec![gain],
        k: vec![3],
        temperature: vec![300.0],
        temperature_: vec![4.0],
    };
    assert_eq!(
        Binding::new(columns(0.0, 0.5)).unwrap_err(),
        BindError::out_of_range("binding", "weight", 0.0.into())
    );
    assert_eq!(
        BindingInstance::bind(300.0, &[("scale", 0.0.into())]).unwrap_err(),
        BindError::out_of_range("binding", "weight", 0.0.into())
    );
    assert_eq!(
        Binding::new(columns(2.7, 2.0)).unwrap_err(),
        BindError::out_of_range("binding", "gain", 2.0.into())
    );
    assert_eq!(
        BindingInstance::bind(300.0, &[("limit", 100.0.into())]).unwrap_err(),
        BindError::local("binding", "limit")
    );
    let mut changed = BindingInstance::bind(300.0, &[]).unwrap();
    changed.scale = 0.0;
    assert_eq!(
        Binding::from_instances(&[changed]).unwrap_err(),
        BindError::out_of_range("binding", "weight", 0.0.into())
    );
    // An explicit integer override skips the unrepresentable default.
    let valid = BindingInstance::bind(
        300.0,
        &[("scale", 1e30.into()), ("k", Argument::Integer(7))],
    )
    .unwrap();
    assert_eq!(valid.k, 7);
    assert_eq!(
        BindingInstance::bind(300.0, &[("scale", 1e30.into())]).unwrap_err(),
        BindError::no_default("binding", "k")
    );
}

#[test]
fn a_varactor_lane_recovers_when_its_invalid_history_is_no_longer_needed() {
    use varactor::{Varactor, VaractorInstance};

    let instance = VaractorInstance::bind(300.0, &[]).unwrap();
    let block = Varactor::from_instances(&[instance.clone(), instance]).unwrap();
    for rule in [Rule::BackwardEuler, Rule::Trapezoidal, Rule::Gear2] {
        let mut history = ChargeHistory::new(2, 2, rule);
        let mut trial = Trial::new(2, 2);
        for (k, voltage) in [1.0, -1.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
            history.linearize(&block, k as f64, &[voltage, 1.0, 0.0, 0.0], 0.0, &mut trial);
            assert!(trial.is_finite(1));
            assert_eq!(trial.current(0, 1), 1e-9);
            // At 3 s Gear-2 still needs the charge at 1 s. Trapezoidal
            // still needs the derivative at 2 s and propagates it.
            let recovered = k == 0 || k >= 3 && rule == Rule::BackwardEuler
                || k >= 4 && rule == Rule::Gear2;
            assert_eq!(trial.is_finite(0), recovered, "{rule:?} at {k} s");
            if recovered {
                assert_eq!(trial.derivative(0, 0), 0.0);
                assert_eq!(trial.current(0, 0), 1e-9);
            }
            history.accept(&trial);
        }
    }
}

/// A charge that is not linear in the voltage: its value and its
/// derivative are the graph's at positive biases; at zero volts the
/// derivative is infinite, below zero the charge leaves its domain, and
/// the lane is marked in each output the graph fails on. Tolerance: 1e-12
/// relative, as the block's plain arithmetic differs from the graph's
/// exact sums by rounding only.
#[test]
fn a_nonlinear_charge_matches_the_graph_and_marks_its_failures() {
    use varactor::{Varactor, VaractorInstance};
    let mut reference = model("varactor");
    let biases: [[f64; 2]; 7] = [
        [1.0, 0.0],
        [0.25, 0.0],
        [4.0, 0.0],
        [0.5, 0.5],
        [0.0, 0.0],
        [-1.0, 0.0],
        [0.5, 0.6],
    ];
    for cap in [1.0e-12, 3.3e-9] {
        let instances: Vec<_> = biases
            .iter()
            .map(|_| VaractorInstance::bind(300.0, &[("cap", cap.into())]).unwrap())
            .collect();
        let parameters: Vec<_> = biases
            .iter()
            .map(|_| {
                reference
                    .parameter_values(300.0, &[Some(Value::Real(cap))])
                    .unwrap()
            })
            .collect();
        let block = Varactor::from_instances(&instances).unwrap();
        assert!(block.has_charge());
        let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
        compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    }
    // Where the failures are, and which output carries each.
    let block = Varactor::from_instances(&[VaractorInstance::bind(300.0, &[]).unwrap()]).unwrap();
    let mut out = Linearized::new(2, 1);
    let mut charges = Charges::new(2, 1);
    block.evaluate(&[0.0, 0.0], 0.0, &mut out);
    block.evaluate_charge(&[0.0, 0.0], &mut charges);
    assert!(out.is_finite(0), "the direct current at zero volts is finite");
    assert_eq!(charges.charge(0, 0), 0.0, "the charge at zero volts is zero");
    assert!(charges.capacitance(0, 0, 0).is_infinite());
    assert!(!charges.is_finite(0), "the capacitance at zero volts is not");
    block.evaluate(&[-1.0, 0.0], 0.0, &mut out);
    block.evaluate_charge(&[-1.0, 0.0], &mut charges);
    assert!(!out.is_finite(0), "the charge's domain is read at the operating point");
    assert!(!charges.is_finite(0));
}

#[test]
fn splitting_a_flow_keeps_its_operating_point_errors() {
    use conditional::{Conditional, ConditionalInstance};
    use divided::{Divided, DividedInstance};
    let biases: [[f64; 2]; 3] = [[1.0, 0.0], [-1.0, 0.0], [0.25, 0.0]];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();

    let mut reference = model("conditional");
    for enabled in [0, 1] {
        let instance =
            ConditionalInstance::bind(300.0, &[("enabled", enabled.into())]).unwrap();
        let block = Conditional::from_instances(&vec![instance; 3]).unwrap();
        let parameters = vec![
            reference
                .parameter_values(300.0, &[Some(Value::Integer(enabled))])
                .unwrap();
            3
        ];
        compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
        let mut out = Linearized::new(2, 1);
        block.evaluate(&[-1.0, 0.0], 0.0, &mut out);
        assert!(!out.is_finite(0), "enabled = {enabled}");
    }

    let mut reference = model("divided");
    for divisor in [0.0, 2.0] {
        let instance = DividedInstance::bind(300.0, &[("divisor", divisor.into())]).unwrap();
        let block = Divided::from_instances(&vec![instance; 3]).unwrap();
        let parameters = vec![
            reference
                .parameter_values(300.0, &[Some(Value::Real(divisor))])
                .unwrap();
            3
        ];
        compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
        let mut out = Linearized::new(2, 1);
        block.evaluate(&[1.0, 0.0], 0.0, &mut out);
        assert_eq!(out.is_finite(0), divisor != 0.0);
    }
}

#[test]
fn a_module_named_like_an_output_type_compiles() {
    let instance = charges::ChargesInstance::bind(300.0, &[]).unwrap();
    let block = charges::Charges::from_instances(&[instance]).unwrap();
    assert!(block.has_charge());
    let mut out = Charges::new(2, 1);
    block.evaluate_charge(&[2.0, 0.0], &mut out);
    assert_eq!(out.charge(0, 0), 2.0);
    assert_eq!(out.charge(1, 0), -2.0);
}

#[test]
fn a_hypot_charge_is_singular_at_the_origin_as_the_graph_is() {
    use radial::{Radial, RadialInstance};
    let instance = RadialInstance::bind(300.0, &[]).unwrap();
    let block = Radial::from_instances(&vec![instance; 3]).unwrap();
    let mut reference = model("radial");
    let parameters = vec![reference.parameter_values(300.0, &[None]).unwrap(); 3];
    let lanes: [&[f64]; 3] = [&[0.0, 0.0], &[1.0, 0.0], &[-1.0, 0.0]];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Charges::new(2, 3);
    block.evaluate_charge(&[0.0, 1.0, -1.0, 0.0, 0.0, 0.0], &mut out);
    assert!(!out.is_finite(0));
    assert_eq!(out.capacitance(0, 0, 1), 1e-12);
    assert_eq!(out.capacitance(0, 0, 2), -1e-12);
}

#[test]
fn a_hypot_charge_keeps_its_capacitance_across_voltage_scales() {
    use radial::{Radial, RadialInstance};
    let mut reference = model("radial");
    let scales = [1e-200, 1.0, 1e200];
    let instances = scales.map(|s| RadialInstance::bind(300.0, &[("s", s.into())]).unwrap());
    let parameters = scales.map(|s| {
        reference
            .parameter_values(300.0, &[None, Some(Value::Real(s))])
            .unwrap()
    });
    let block = Radial::from_instances(&instances).unwrap();
    let lanes: [&[f64]; 3] = [&[1.0, 0.0]; 3];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);

    let mut history = ChargeHistory::new(2, 3, Rule::BackwardEuler);
    let mut trial = Trial::new(2, 3);
    let v = [1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    history.linearize(&block, 0.0, &v, 0.0, &mut trial);
    history.accept(&trial);
    history.linearize(&block, 1e-9, &v, 0.0, &mut trial);
    for (lane, scale) in scales.iter().enumerate() {
        assert!(trial.is_finite(lane), "s = {scale}");
        assert!(
            (trial.conductance(0, 0, lane) - 1e-3).abs() <= 1e-15,
            "s = {scale}"
        );
    }
}

#[test]
fn atan2_at_the_origin_is_singular_only_for_a_varying_argument() {
    use angle::{Angle, AngleInstance};
    let mut reference = model("angle");
    let bounds = [0.0, -1.0];
    let instances =
        bounds.map(|lower| AngleInstance::bind(300.0, &[("lower", lower.into())]).unwrap());
    let parameters = bounds.map(|lower| {
        reference
            .parameter_values(300.0, &[Some(Value::Real(lower))])
            .unwrap()
    });
    let block = Angle::from_instances(&instances).unwrap();
    // Both calls evaluate atan2(0, 0). The first lane is clamped and the
    // second follows the voltage through zero.
    let lanes: [&[f64]; 2] = [&[-1.0, 0.0], &[0.0, 0.0]];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut history = ChargeHistory::new(2, 2, Rule::BackwardEuler);
    let mut trial = Trial::new(2, 2);
    let v = [-1.0, 0.0, 0.0, 0.0];
    history.linearize(&block, 0.0, &v, 0.0, &mut trial);
    history.accept(&trial);
    history.linearize(&block, 1e-9, &v, 0.0, &mut trial);
    assert!(trial.is_finite(0));
    assert_eq!(trial.conductance(0, 0, 0), 0.0);
    assert_eq!(trial.charges().charge(0, 1), 0.0);
    assert!(trial.charges().capacitance(0, 0, 1).is_nan());
    assert!(!trial.is_finite(1));
}

#[test]
fn atan2_with_a_varying_ordinate_keeps_the_branch_cut_and_finite_slopes() {
    use angle::{Angle, AngleInstance};
    let mut reference = model("angle");
    let axes = [-1.0, 1e-200, 1e200];
    let instances = axes.map(|axis| {
        AngleInstance::bind(300.0, &[("lower", (-1.0).into()), ("axis", axis.into())]).unwrap()
    });
    let parameters = axes.map(|axis| {
        reference
            .parameter_values(300.0, &[Some(Value::Real(-1.0)), Some(Value::Real(axis))])
            .unwrap()
    });
    let block = Angle::from_instances(&instances).unwrap();
    let lanes: [&[f64]; 3] = [&[0.0, 0.0]; 3];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Charges::new(2, 3);
    block.evaluate_charge(&[0.0; 6], &mut out);
    assert!(!out.is_finite(0));
    for lane in [1, 2] {
        let expected = 1e-12 / axes[lane];
        assert!((out.capacitance(0, 0, lane) - expected).abs() <= 1e-12 * expected);
    }
}

/// Compare every terminal charge and capacitance with the graph, then check
/// the backward Euler stamp independently against the analytic derivative.
fn check_charge_stamp<const N: usize>(
    name: &str,
    block: &dyn Block,
    biases: [f64; N],
    capacitances: [f64; N],
) {
    let lanes = biases.map(|v| [v, 0.0]);
    compare(
        &mut model(name),
        block,
        &lanes.each_ref().map(|v| v.as_slice()),
        &vec![vec![]; N],
        Constants::LRM,
    );

    let mut v = biases.to_vec();
    v.resize(2 * N, 0.0);
    let mut history = ChargeHistory::new(2, N, Rule::BackwardEuler);
    let mut trial = Trial::new(2, N);
    history.linearize(block, 0.0, &v, 0.0, &mut trial);
    history.accept(&trial);
    let step = 1e-9;
    history.linearize(block, step, &v, 0.0, &mut trial);
    for (lane, capacitance) in capacitances.into_iter().enumerate() {
        assert!(trial.is_finite(lane), "{name} at {} V", biases[lane]);
        let expected = capacitance / step;
        let actual = trial.conductance(0, 0, lane);
        assert!(
            (actual - expected).abs() <= 1e-12 * expected.abs(),
            "{name} at {} V: {actual} S, expected {expected} S",
            biases[lane]
        );
    }
}

#[test]
fn normalized_charge_keeps_its_slope_at_both_ends_of_the_voltage_sweep() {
    use normalized::{Normalized, NormalizedInstance};
    let biases = [-10.0, 0.0, 10.0];
    let instances = biases.map(|_| NormalizedInstance::bind(300.0, &[]).unwrap());
    let block = Normalized::from_instances(&instances).unwrap();
    let capacitances = biases.map(|v| {
        let odds = f64::exp(-0.1 * v);
        1e-13 * odds / (1.0 + odds).powi(2)
    });
    check_charge_stamp("normalized", &block, biases, capacitances);
}

#[test]
fn product_charge_cancels_two_overflowing_terms() {
    let instance = product::ProductInstance::bind(300.0, &[]).unwrap();
    let block = product::Product::from_instances(&[instance]).unwrap();
    check_charge_stamp("product", &block, [0.0], [0.0]);
}

#[test]
fn power_charge_keeps_a_finite_total_derivative() {
    let instance = powerlaw::PowerlawInstance::bind(300.0, &[]).unwrap();
    let block = powerlaw::Powerlaw::from_instances(&[instance]).unwrap();
    let v = 17.6;
    check_charge_stamp("powerlaw", &block, [v], [0.4e-12 * f64::exp(0.4 * v)]);
}

#[test]
fn logarithmic_charge_keeps_a_finite_total_derivative() {
    let instance = logarithm::LogarithmInstance::bind(300.0, &[]).unwrap();
    let block = logarithm::Logarithm::from_instances(&[instance]).unwrap();
    check_charge_stamp(
        "logarithm",
        &block,
        [0.0],
        [2e-12 / std::f64::consts::LN_10],
    );
}

/// The relative tolerance of a conductance or a capacitance that is a
/// second derivative: the block's plain arithmetic over the graph's exact
/// sums differs by rounding only.
const TOLERANCE: f64 = 1e-12;

/// A `ddx` feeding a contribution (LRM 4.5.6): the current is the
/// derivative and the conductance a second derivative, each the graph's;
/// a ddx of a ddt gives the charge its derivative; and the functions of
/// LRM 4.3 under a ddx, with the ties of min, max and abs, agree too.
#[test]
fn a_ddx_feeding_a_contribution_has_the_graphs_values_and_jacobian() {
    use charged_slope::{ChargedSlope, ChargedSlopeInstance};
    use derivative::{Derivative, DerivativeInstance};
    use slopes::{Slopes, SlopesInstance};
    use transconductance::{Transconductance, TransconductanceInstance};

    let mut reference = model("derivative");
    let biases: [[f64; 2]; 4] = [[1.0, 0.0], [-0.5, 0.2], [0.0, 0.0], [3.0, -1.0]];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let instance = DerivativeInstance::bind(300.0, &[]).unwrap();
    let block = Derivative::from_instances(&vec![instance; 4]).unwrap();
    let parameters = vec![reference.parameter_values(300.0, &[]).unwrap(); 4];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, 1);
    block.evaluate(&[1.0, 0.0], 0.0, &mut out);
    assert_eq!(out.current(0, 0), 3.0, "3 v^2 at 1 V");
    assert_eq!(out.conductance(0, 0, 0), 6.0, "6 v at 1 V");

    let mut reference = model("transconductance");
    let biases: [[f64; 2]; 3] = [[0.0, 0.0], [0.025, 0.0], [-0.4, 0.1]];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let instance = TransconductanceInstance::bind(300.0, &[]).unwrap();
    let mut block = Transconductance::from_instances(&vec![instance; 3]).unwrap();
    let parameters = vec![reference.parameter_values(300.0, &[]).unwrap(); 3];
    for constants in [Constants::LRM, Constants::CODATA_2018] {
        block.constants = constants;
        compare_to(&mut reference, &block, &lanes, &parameters, constants, TOLERANCE);
    }

    let mut reference = model("charged_slope");
    let biases: [[f64; 2]; 3] = [[1.0, 0.0], [-2.0, 0.5], [0.0, 0.0]];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let instance = ChargedSlopeInstance::bind(300.0, &[]).unwrap();
    let block = ChargedSlope::from_instances(&vec![instance; 3]).unwrap();
    assert!(block.has_charge());
    let parameters = vec![reference.parameter_values(300.0, &[]).unwrap(); 3];
    compare_to(&mut reference, &block, &lanes, &parameters, Constants::LRM, TOLERANCE);
    // ddx(v^3, V(n)) is -3 v^2, the resistive part at 1 V; the charge
    // 2 c v, with capacitance 2 c.
    let mut out = Linearized::new(2, 1);
    let mut charges = Charges::new(2, 1);
    block.evaluate(&[1.0, 0.0], 0.0, &mut out);
    block.evaluate_charge(&[1.0, 0.0], &mut charges);
    assert_eq!(out.current(0, 0), -3.0);
    assert_eq!(charges.charge(0, 0), 2.0e-12);
    assert_eq!(charges.capacitance(0, 0, 0), 2.0e-12);

    let mut reference = model("slopes");
    // v is 1.5, 2.5 and 3.5: the tie of abs at 2.5, and of min and max at
    // 3.0 beside it.
    let biases: [[f64; 2]; 5] = [
        [-1.0, 0.0],
        [0.0, 0.0],
        [0.5, 0.0],
        [0.75, 0.0],
        [1.0, -0.25],
    ];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let instance = SlopesInstance::bind(300.0, &[]).unwrap();
    let block = Slopes::from_instances(&vec![instance; 5]).unwrap();
    let parameters = vec![reference.parameter_values(300.0, &[]).unwrap(); 5];
    compare_to(&mut reference, &block, &lanes, &parameters, Constants::LRM, TOLERANCE);
}
