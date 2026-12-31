//! Compiled with the freshly emitted devices by the integration test.
pub use capsaicin_verilog_a_devices::support;

#[cfg(test)]
mod counting;

pub mod angle;
pub mod binding;
pub mod bypass;
pub mod case_search;
pub mod charged;
pub mod charged_slope;
pub mod charges;
pub mod collide;
pub mod connected;
pub mod controlled;
pub mod conditional;
pub mod derivative;
pub mod divided;
pub mod fallbacks;
pub mod flow_reads;
pub mod given;
pub mod guarded;
pub mod halver;
pub mod hoisted;
pub mod junction;
pub mod logarithm;
pub mod local_short;
pub mod off_short;
pub mod checked_short;
pub mod guarded_check;
pub mod mixed_check;
pub mod loop_check;
pub mod thermal_probe;
pub mod count_check;
pub mod carried_probe;
pub mod discarded_sum;
pub mod body_only;
pub mod boxed;
pub mod called;
pub mod formal_initializer;
pub mod local_lifetime;
pub mod discarded_loop_read;
pub mod discarded_read;
pub mod loop_inputs;
pub mod loop_flow;
pub mod declared_loop_flow;
pub mod multiplied;
pub mod nested;
pub mod noise_first;
pub mod noisy;
pub mod normalized;
pub mod parallel;
pub mod eager_check;
pub mod local_check;
pub mod powerlaw;
pub mod power_at_origin;
pub mod zero_power;
pub mod zero_power_ddx;
pub mod predicate_check;
pub mod product;
pub mod radial;
pub mod required;
pub mod retention;
pub mod scaled_slope;
pub mod simparam_defaults;
pub mod simparam_edited;
pub mod simparam_named;
pub mod simparam_required;
pub mod simulated;
pub mod sense;
pub mod series;
pub mod slopes;
pub mod switch_back;
pub mod summer;
pub mod transconductance;
pub mod transfer;
pub mod varactor;

use capsaicin::mna::Circuit;
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options, SetupError};
use capsaicin::transient::{ChargeHistory, Rule, Trial};
use capsaicin_verilog_a::graph::{Inputs, Simparam, Value, MAX_LOOP_ITERATIONS};
use capsaicin_verilog_a::{
    Config, FsProvider, Lowerer, Model, ParameterError, Parser, Preprocessor,
};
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

/// The nets of the block's terminals, in its order: the ports, then each
/// internal net the equations touch, as the emitter numbers them.
fn terminals(model: &Model) -> Vec<usize> {
    let touched = |net: usize| {
        model.currents[net].is_some()
            || model
                .voltages
                .iter()
                .any(|v| v.plus == net || v.minus == Some(net))
    };
    model
        .ports
        .iter()
        .copied()
        .chain((0..model.nets.len()).filter(|net| {
            !model.ports.contains(net) && touched(*net)
        }))
        .collect()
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
    compare_within(
        model,
        block,
        lanes,
        &parameters
            .iter()
            .map(|values| Bound {
                values: values.clone(),
                given: vec![],
                connected: vec![],
                mfactor: 1.0,
            })
            .collect::<Vec<_>>(),
        &[],
        constants,
        tolerance,
    );
}

/// How one lane is bound: the value of each parameter, which of them the
/// instance overrides, as `$param_given` reads it, and its multiplier.
struct Bound {
    values: Vec<Value>,
    given: Vec<bool>,
    /// Whether each port is connected, as `$port_connected` reads it.
    connected: Vec<bool>,
    mfactor: f64,
}

/// [`compare_within`] with the conductances exact.
fn compare_bound(
    model: &mut Model,
    block: &dyn Block,
    lanes: &[&[f64]],
    bound: &[Bound],
    simparams: &[Simparam],
    constants: Constants,
) {
    compare_within(model, block, lanes, bound, simparams, constants, 0.0);
}

/// The graph of `model` against the block over the lanes, each with its
/// `bound`: the currents, the conductances, the charges and the
/// capacitances, and whether the lane is finite. `simparams` are the
/// simulation parameters the block carries, which the caller sets on it.
fn compare_within(
    model: &mut Model,
    block: &dyn Block,
    lanes: &[&[f64]],
    bound: &[Bound],
    simparams: &[Simparam],
    constants: Constants,
    tolerance: f64,
) {
    let terminals = terminals(model);
    assert_eq!(terminals.len(), block.terminals(), "{}", model.name);
    let count = terminals.len();
    let voltages: Vec<_> = (0..count)
        .flat_map(|terminal| lanes.iter().map(move |v| v[terminal]))
        .collect();
    let mut out = Linearized::new(count, lanes.len());
    block.evaluate(&voltages, 0.0, &mut out);
    let mut charges = Charges::new(count, lanes.len());
    block.evaluate_charge(&voltages, &mut charges);
    for (lane, v) in lanes.iter().enumerate() {
        let potential = |net| v[terminals.iter().position(|&t| t == net).unwrap()];
        let probes: Vec<_> = model
            .voltages
            .iter()
            .map(|probe| potential(probe.plus) - probe.minus.map_or(0.0, potential))
            .collect();
        let mut inputs = Inputs::new(&probes, &bound[lane].values, 300.0);
        inputs.constants.boltzmann = constants.boltzmann;
        inputs.constants.charge = constants.charge;
        inputs.given = &bound[lane].given;
        inputs.connected = &bound[lane].connected;
        inputs.mfactor = bound[lane].mfactor;
        inputs.simparams = simparams;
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
            for (i, &net) in terminals.iter().enumerate() {
                let expected = reference.point.currents[net]
                    .as_ref()
                    .map_or(0.0, Value::to_real);
                assert_eq!(
                    out.current(i, lane),
                    expected,
                    "{} current {i}, lane {lane}",
                    model.name
                );
                for (j, &other) in terminals.iter().enumerate() {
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
                let scale = charge(&reference.currents[net])
                    .abs()
                    .max(f64::MIN_POSITIVE);
                assert!(
                    (charges.charge(i, lane) - charge(&reference.currents[net])).abs()
                        <= 1e-12 * scale,
                    "{} charge {i}, lane {lane}: {} against {}",
                    model.name,
                    charges.charge(i, lane),
                    charge(&reference.currents[net])
                );
                for (j, &other) in terminals.iter().enumerate() {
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
fn split_current_and_charge_evaluate_without_allocating() {
    let instance = boxed::BoxInstance::bind(300.0, &[]).unwrap();
    let block = boxed::Box::from_instances(&[instance]).unwrap();
    // Each worker shares the block and supplies its own voltage and outputs.
    std::thread::scope(|scope| {
        for bias in [-1.0, 1.0] {
            let block = &block;
            scope.spawn(move || {
                let mut out = Linearized::new(2, 1);
                let mut charges = Charges::new(2, 1);
                for voltage in [bias, 2.0 * bias] {
                    let v = [voltage, 0.0];
                    let (_, current_allocs) =
                        counting::counted(|| block.evaluate(&v, 0.0, &mut out));
                    let (_, charge_allocs) =
                        counting::counted(|| block.evaluate_charge(&v, &mut charges));
                    assert_eq!((current_allocs, charge_allocs), (0, 0));
                    assert_eq!(out.current(0, 0), 2048.0 + voltage);
                    assert_eq!(charges.charge(0, 0), 2048.0 + voltage);
                    assert_eq!(out.conductance(0, 0, 0), 1.0);
                    assert_eq!(charges.capacitance(0, 0, 0), 1.0);
                }
            });
        }
    });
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
fn zero_to_zero_has_a_value_and_only_the_fixed_exponent_has_a_slope() {
    use zero_power::{ZeroPower, ZeroPowerInstance};

    let lanes: [&[f64]; 2] = [&[0.0, 0.0], &[0.0, 0.0]];
    let mut reference = model("zero_power");
    let instances = [0, 1].map(|vary: i32| {
        ZeroPowerInstance::bind(300.0, &[("vary_exponent", vary.into())]).unwrap()
    });
    let block = ZeroPower::from_instances(&instances).unwrap();
    let parameters = [0, 1].map(|vary| {
        reference
            .parameter_values(300.0, &[None, Some(Value::Integer(vary))])
            .unwrap()
    });
    for values in &parameters {
        let point = reference
            .operating_point(&Inputs::new(&[0.0], values, 300.0))
            .unwrap();
        assert_eq!(point.flows, [Some(Value::Real(1.0))]);
    }
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, 2);
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    assert!(out.is_finite(0));
    assert_eq!(out.current(0, 0), 1.0);
    assert_eq!(out.conductance(0, 0, 0), 0.0);
    assert_eq!(out.current(0, 1), 1.0);
    assert!(out.conductance(0, 0, 1).is_nan());
    assert!(!out.is_finite(1));
}

#[test]
fn zero_base_ddx_uses_bound_exponent_slopes() {
    use zero_power_ddx::{ZeroPowerDdx, ZeroPowerDdxInstance};

    let lanes: [&[f64]; 4] = [&[0.0, 0.0], &[1e-9, 0.0], &[0.0, 0.0], &[1e-9, 0.0]];
    let gains = [0.0, 0.0, 1.0, 1.0];
    let instances =
        gains.map(|k: f64| ZeroPowerDdxInstance::bind(300.0, &[("k", k.into())]).unwrap());
    let block = ZeroPowerDdx::from_instances(&instances).unwrap();
    let mut reference = model("zero_power_ddx");
    let parameters = gains.map(|k| {
        reference
            .parameter_values(300.0, &[Some(Value::Real(k))])
            .unwrap()
    });
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);

    let mut out = Linearized::new(2, lanes.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for lane in [0, 1, 3] {
        assert!(out.is_finite(lane));
        assert_eq!(out.current(0, lane), 0.0);
        assert_eq!(out.conductance(0, 0, lane), 0.0);
    }
    assert!(!out.is_finite(2));
}

#[test]
fn bound_and_stationary_exponents_give_distinct_device_stamps() {
    use power_at_origin::{PowerAtOrigin, PowerAtOriginInstance};
    let mut reference = model("power_at_origin");
    // At zero bias the bare square exponent varies even though its tangent
    // vanishes. In the product the zero multiplier removes that jump.
    let cases = [
        (0, 0.0, 0.0, Some(1.0)),
        (1, 0.0, 0.0, Some(0.0)),
        (0, 1.0, 0.0, None),
        (1, 1.0, 0.0, None),
        (2, 0.0, -1e-9, Some(0.0)),
        (2, 0.0, 0.0, Some(0.0)),
        (2, 0.0, 1e-9, Some(0.0)),
        (3, 0.0, 0.0, Some(0.0)),
        (4, 0.0, 0.0, None),
        (5, 0.0, 0.0, None),
        (6, 0.0, 0.0, None),
        (6, 0.0, 1e-9, Some(0.0)),
    ];
    let volts = cases.map(|(_, _, v, _)| [v, 0.0]);
    let lanes = volts.each_ref().map(|v| v.as_slice());
    let instances = cases.map(|(mode, k, _, _)| {
        PowerAtOriginInstance::bind(300.0, &[("mode", mode.into()), ("k", k.into())]).unwrap()
    });
    let parameters = cases.map(|(mode, k, _, _)| {
        reference
            .parameter_values(300.0, &[None, Some(Value::Real(k)), Some(Value::Integer(mode))])
            .unwrap()
    });
    let block = PowerAtOrigin::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, lanes.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (_, _, _, expected)) in cases.into_iter().enumerate() {
        assert_eq!(out.is_finite(lane), expected.is_some(), "lane {lane}");
        if let Some(current) = expected {
            assert_eq!(out.current(0, lane), current);
            assert_eq!(out.conductance(0, 0, lane), 0.0);
        }
    }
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

/// The lanes a function's statements invalidate are those the graph fails:
/// in a loop predicate at the first or a later test, and in the unselected
/// arm beside an analog operator.
#[test]
fn a_functions_errors_follow_the_evaluation_of_its_call() {
    let lanes: [&[f64]; 4] = [&[3.0, 0.0], &[2.0, 0.0], &[-1.0, 0.0], &[-2.0, 0.0]];
    let parameters = |name: &str| vec![model(name).parameter_values(300.0, &[]).unwrap(); 4];

    let instances: Vec<_> = (0..4)
        .map(|_| predicate_check::PredicateCheckInstance::bind(300.0, &[]).unwrap())
        .collect();
    let block = predicate_check::PredicateCheck::from_instances(&instances).unwrap();
    compare(
        &mut model("predicate_check"),
        &block,
        &lanes,
        &parameters("predicate_check"),
        Constants::LRM,
    );
    let mut out = Linearized::new(2, 4);
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    let finite = [0, 1, 2, 3].map(|lane| out.is_finite(lane));
    assert_eq!(finite, [true, false, true, false]);

    let instances: Vec<_> = (0..4)
        .map(|_| eager_check::EagerCheckInstance::bind(300.0, &[]).unwrap())
        .collect();
    let block = eager_check::EagerCheck::from_instances(&instances).unwrap();
    compare(
        &mut model("eager_check"),
        &block,
        &lanes,
        &parameters("eager_check"),
        Constants::LRM,
    );
    let mut out = Linearized::new(2, 4);
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    let finite = [0, 1, 2, 3].map(|lane| out.is_finite(lane));
    assert_eq!(finite, [true, true, false, false]);

    // The call is skipped at a positive voltage and selected at a negative
    // one, where the local's initialiser leaves its domain.
    let instances: Vec<_> = (0..4)
        .map(|_| local_check::LocalCheckInstance::bind(300.0, &[]).unwrap())
        .collect();
    let block = local_check::LocalCheck::from_instances(&instances).unwrap();
    compare(
        &mut model("local_check"),
        &block,
        &lanes,
        &parameters("local_check"),
        Constants::LRM,
    );
    let mut out = Linearized::new(2, 4);
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    let finite = [0, 1, 2, 3].map(|lane| out.is_finite(lane));
    assert_eq!(finite, [true, true, false, false]);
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
        mfactor: vec![1.0],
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
            let recovered =
                k == 0 || k >= 3 && rule == Rule::BackwardEuler || k >= 4 && rule == Rule::Gear2;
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
    assert!(
        out.is_finite(0),
        "the direct current at zero volts is finite"
    );
    assert_eq!(
        charges.charge(0, 0),
        0.0,
        "the charge at zero volts is zero"
    );
    assert!(charges.capacitance(0, 0, 0).is_infinite());
    assert!(
        !charges.is_finite(0),
        "the capacitance at zero volts is not"
    );
    block.evaluate(&[-1.0, 0.0], 0.0, &mut out);
    block.evaluate_charge(&[-1.0, 0.0], &mut charges);
    assert!(
        !out.is_finite(0),
        "the charge's domain is read at the operating point"
    );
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
        let instance = ConditionalInstance::bind(300.0, &[("enabled", enabled.into())]).unwrap();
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

/// The override equals the default. Only the lane with both the override
/// and the larger multiplier shorts p to m. The ground shunt at m scales
/// with the multiplier, just like the current through the branch.
#[test]
fn a_short_uses_the_bound_override_and_multiplier() {
    use bypass::{Bypass, BypassInstance};
    let bind = |args: &[(&str, Argument)]| BypassInstance::bind(300.0, args).unwrap();
    let block = Bypass::from_instances(&[
        bind(&[("$mfactor", 2.0.into())]),
        bind(&[("r", 2.0.into())]),
        bind(&[("r", 2.0.into()), ("$mfactor", 2.0.into())]),
    ])
    .unwrap();
    assert!(block.shorts(0).is_empty());
    assert!(block.shorts(1).is_empty());
    assert_eq!(block.shorts(2), &[(2, 0)]);

    // V(p) = 3, V(m) = 1 for the resistive lanes and 3 for the short.
    let mut out = Linearized::new(3, 3);
    block.evaluate(&[3.0, 3.0, 3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 3.0], 0.25, &mut out);
    for (lane, multiplier) in [2.0, 1.0, 2.0].into_iter().enumerate() {
        let ground = 1.25 * multiplier;
        let voltage = if lane == 2 { 3.0 } else { 1.0 };
        assert_eq!(out.current(0, lane) + out.current(2, lane), ground * voltage);
        assert_eq!(out.conductance(2, 2, lane) + out.conductance(2, 0, lane), ground);
    }
    assert_eq!(out.current(0, 0), 3.0);
    assert_eq!(out.current(0, 1), 1.5);
    assert_eq!(out.current(0, 2), 0.0);
}

#[test]
fn flow_reads_match_the_oracle_at_every_statement_position_and_multiplier() {
    use flow_reads::{FlowReads, FlowReadsInstance};
    let rows: Vec<[f64; 4]> = include_str!("../fixtures/flow_reads.expected")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            line.split_whitespace()
                .map(|value| value.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 2);
    let instances: Vec<_> = rows.iter().map(|row| {
        FlowReadsInstance::bind(300.0, &[("mult", row[0].into())]).unwrap()
    }).collect();
    let block = FlowReads::from_instances(&instances).unwrap();
    assert_eq!(FlowReads::TERMINAL_NAMES, ["early", "middle", "late", "q"]);
    let mut out = Linearized::new(4, 2);
    block.evaluate(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0], 0.0, &mut out);
    for (lane, &[multiplier, early, middle, late]) in rows.iter().enumerate() {
        for (terminal, expected) in [early, middle, late].into_iter().enumerate() {
            let actual = out.current(terminal, lane);
            assert!(
                (actual - expected).abs() <= 1e-12 * expected.abs(),
                "mult={multiplier} at {}: {actual:e} against ngspice {expected:e}",
                FlowReads::TERMINAL_NAMES[terminal],
            );
        }
    }
}

/// Every row in the graph and in the block against ngspice (retention.sp).
#[test]
fn a_variable_assigned_under_related_conditions_matches_the_oracle() {
    use retention::{Retention, RetentionInstance};
    let source = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file("fixtures/retention.va")
        .unwrap();
    let mut model = Lowerer::new()
        .lower(&Parser::default().parse(source).unwrap())
        .unwrap()
        .remove(0);
    let mut rows = 0;
    for line in include_str!("../fixtures/retention.expected")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let row: Vec<f64> = line.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let [mode, bias, current, conductance] = row[..] else {
            panic!("four columns: {line}");
        };
        let mode = mode as i32;
        let instance = RetentionInstance::bind(300.0, &[("mode", mode.into())]).unwrap();
        let block = Retention::from_instances(&[instance]).unwrap();
        let mut out = Linearized::new(2, 1);
        block.evaluate(&[bias, 0.0], 0.0, &mut out);
        within(1e-12, out.current(0, 0), current, line);
        within(1e-12, out.conductance(0, 0, 0), conductance, line);

        let parameters = model
            .parameter_values(300.0, &[Some(Value::Integer(mode))])
            .unwrap();
        let jacobian = model
            .jacobian(&Inputs::new(&[bias, 0.0], &parameters, 300.0))
            .unwrap();
        let Some(Value::Real(flow)) = jacobian.point.flows[0] else {
            panic!("a real flow");
        };
        within(1e-12, flow, current, line);
        within(1e-12, jacobian.conductance[0][0], conductance, line);
        rows += 1;
    }
    assert_eq!(rows, 9);
}

/// Currents from ngspice 47 and OpenVAF-r (loop_flow.sp), at k = 1 V.
#[test]
fn a_forward_flow_and_an_independent_loop_share_a_voltage() {
    let instance = loop_flow::LoopFlowInstance::bind(300.0, &[]).unwrap();
    let implicit = loop_flow::LoopFlow::from_instances(&[instance]).unwrap();
    let instance = declared_loop_flow::DeclaredLoopFlowInstance::bind(300.0, &[]).unwrap();
    let declared = declared_loop_flow::DeclaredLoopFlow::from_instances(&[instance]).unwrap();
    let bias = [0.0, 0.0, 1.0, 0.0];
    for (name, block) in [("loop_flow", &implicit as &dyn Block), ("declared_loop_flow", &declared)] {
        compare(&mut model(name), block, &[&bias], &[vec![]], Constants::LRM);
        let mut out = Linearized::new(4, 1);
        block.evaluate(&bias, 0.0, &mut out);
        for (terminal, expected) in [1e-3, 1e-3, 0.0, 2e-3].into_iter().enumerate() {
            assert!((out.current(terminal, 0) - expected).abs() <= 1e-15);
            assert!((out.conductance(terminal, 2, 0) - expected).abs() <= 1e-15);
        }
    }
}

#[test]
fn the_last_source_type_wins_and_unused_branches_add_no_terminal() {
    use switch_back::{SwitchBack, SwitchBackInstance};
    let resistive = SwitchBackInstance::bind(300.0, &[]).unwrap();
    let shorted = SwitchBackInstance::bind(300.0, &[("shorts", 1.into())]).unwrap();
    assert_eq!(shorted.shorts, 1);
    let block = SwitchBack::from_instances(&[resistive, shorted]).unwrap();
    assert_eq!(SwitchBack::TERMINAL_NAMES, ["p", "n"]);
    assert!(block.shorts(0).is_empty());
    assert_eq!(block.shorts(1), &[(1, 0)]);

    let mut circuit = Circuit::new();
    circuit.voltage_source("drive", "supply", "0", 1.0)
        .resistor("load", "supply", "p", 1e3)
        .nonlinear("device", ["p", "0"]);
    let assembly = circuit.assemble().unwrap();
    let options = Options { gmin: 0.0, ..Options::default() };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[assembly.nonlinear.find("device").unwrap()]).unwrap();
    op.solve().unwrap();
    assert!((op.node_voltage("p").unwrap() - 0.5).abs() <= 1e-12);
    assert!((op.branch_current("drive").unwrap() + 0.5e-3).abs() <= 1e-15);
}

#[test]
fn a_localparam_can_be_called_shorts_and_a_short_can_supply_a_terminal() {
    use local_short::{LocalShort, LocalShortInstance};
    let instance = LocalShortInstance::bind(300.0, &[]).unwrap();
    let block = LocalShort::from_instances(&[instance]).unwrap();
    assert_eq!(LocalShort::TERMINAL_NAMES, ["p", "n", "y"]);
    assert_eq!(block.shorts(0), &[(2, 0)]);
}

/// Both settings of the private short and an unobserved voltage read
/// leave a two-terminal resistor, with no matrix row for the unused net.
#[test]
fn a_private_node_no_equation_holds_costs_no_unknown() {
    use discarded_read::{DiscardedRead, DiscardedReadInstance};
    use off_short::{OffShort, OffShortInstance};
    let off = OffShortInstance::bind(300.0, &[]).unwrap();
    let on = OffShortInstance::bind(300.0, &[("ena", 1.into())]).unwrap();
    let shorts = OffShort::from_instances(&[off, on]).unwrap();
    let read = DiscardedReadInstance::bind(300.0, &[]).unwrap();
    let read = DiscardedRead::from_instances(&[read]).unwrap();
    assert_eq!(OffShort::TERMINAL_NAMES, ["o", "q"]);
    assert_eq!(DiscardedRead::TERMINAL_NAMES, ["o", "q"]);
    assert!(shorts.shorts(0).is_empty() && shorts.shorts(1).is_empty());
    assert!(read.shorts(0).is_empty());
    // The discarded arithmetic needs no potential for x. Its guard still
    // executes and rejects a negative voltage at q.
    let mut out = Linearized::new(2, 1);
    read.evaluate(&[0.0, -1.0], 0.0, &mut out);
    assert!(out.current(1, 0).is_nan());

    let mut circuit = Circuit::new();
    for (source, instance) in [("v1", "off"), ("v2", "on"), ("v3", "read")] {
        circuit.voltage_source(source, source, "0", 2.0)
            .nonlinear(instance, ["0", source]);
    }
    let assembly = circuit.assemble().unwrap();
    let options = Options { gmin: 0.0, ..Options::default() };
    let mut op = OperatingPoint::new(&assembly, &options);
    let instance = |name| assembly.nonlinear.find(name).unwrap();
    op.block(&shorts, &[instance("off"), instance("on")]).unwrap();
    op.block(&read, &[instance("read")]).unwrap();
    op.solve().unwrap();
    for source in ["v1", "v2", "v3"] {
        assert!((op.branch_current(source).unwrap() + 2e-3).abs() <= 1e-15);
    }
}

#[test]
fn an_observed_short_endpoint_uses_its_actual_connection_in_each_lane() {
    use checked_short::{CheckedShort, CheckedShortInstance};
    let source = include_str!("../fixtures/models.va");
    let offset = source.find("V(x)*V(x)").unwrap() + "V(".len();
    assert!(matches!(CheckedShortInstance::bind(300.0, &[]),
        Err(BindError::UndeterminedPotential { module: "checked_short", net: "x", byte, .. })
            if byte as usize == offset));

    let connected = CheckedShortInstance::bind(300.0, &[("connected", 1.into())]).unwrap();
    let block = CheckedShort::from_instances(&[connected]).unwrap();
    assert_eq!(CheckedShort::TERMINAL_NAMES, ["n", "p", "x"]);
    assert_eq!(block.shorts(0), &[(2, 1)]);
    let mut out = Linearized::new(3, 1);
    block.evaluate(&[0.0, 0.5, 0.5], 0.0, &mut out);
    assert!((out.current(1, 0) - 0.5e-3).abs() <= 1e-15);
    block.evaluate(&[0.0, 2.0, 2.0], 0.0, &mut out);
    assert!(out.current(1, 0).is_nan());
}

/// A read under a disabled condition needs no connection for its private net,
/// and the lane that skips it solves beside the lane that takes it, at zero
/// gmin with no unknown for x. Tolerance: 1e-15 A on each source current.
#[test]
fn a_disabled_check_needs_no_connection() {
    use guarded_check::{GuardedCheck, GuardedCheckInstance};
    let bind = |en: i32| GuardedCheckInstance::bind(300.0, &[("en", en.into())]).unwrap();
    let block = GuardedCheck::from_instances(&[bind(0), bind(1)]).unwrap();
    assert_eq!(GuardedCheck::TERMINAL_NAMES, ["p", "n", "x"]);
    // The domain check runs in the enabled lane alone.
    let mut out = Linearized::new(3, 2);
    block.evaluate(&[-1.0, -1.0, 0.0, 0.0, -1.0, -1.0], 0.0, &mut out);
    assert!((out.current(0, 0) + 1e-3).abs() <= 1e-15);
    assert!(out.current(0, 1).is_nan());

    solve_probe_lanes(&block);
}

#[test]
fn mixed_and_loop_guards_preserve_the_instance_condition() {
    use loop_check::{LoopCheck, LoopCheckInstance};
    use mixed_check::{MixedCheck, MixedCheckInstance};
    let on = [("en", 1.into())];
    let disconnected = [("en", 1.into()), ("connected", 0.into())];
    assert!(matches!(
        MixedCheckInstance::bind(300.0, &disconnected),
        Err(BindError::UndeterminedPotential { net: "x", .. })
    ));
    assert!(matches!(
        LoopCheckInstance::bind(300.0, &disconnected),
        Err(BindError::UndeterminedPotential { net: "x", .. })
    ));
    // With zero iterations the enabled check inside the loop is unreachable.
    let skipped = [("en", 1.into()), ("connected", 0.into()), ("skip", 1.into())];
    LoopCheckInstance::bind(300.0, &skipped).unwrap();
    let mixed = MixedCheck::from_instances(&[
        MixedCheckInstance::bind(300.0, &[]).unwrap(),
        MixedCheckInstance::bind(300.0, &on).unwrap(),
    ])
    .unwrap();
    let in_loop = LoopCheck::from_instances(&[
        LoopCheckInstance::bind(300.0, &[]).unwrap(),
        LoopCheckInstance::bind(300.0, &on).unwrap(),
    ])
    .unwrap();
    solve_probe_lanes(&mixed);
    solve_probe_lanes(&in_loop);
}

#[test]
fn a_counted_loop_needs_the_private_voltage_only_if_it_enters() {
    use count_check::{CountCheck, CountCheckInstance};
    let bind = |start: i32, count: i32, connected: i32| {
        CountCheckInstance::bind(300.0, &[
            ("start", start.into()), ("count", count.into()), ("connected", connected.into()),
        ])
    };
    let block = CountCheck::from_instances(&[bind(0, 0, 1).unwrap(), bind(0, 2, 1).unwrap()]).unwrap();
    solve_probe_lanes(&block);

    let source = include_str!("../fixtures/probe_guards.va");
    let probe = source.find("sqrt(V(x,n))").unwrap() + "sqrt(V(".len();
    bind(2, 2, 0).unwrap();
    for disconnected in [bind(0, 2, 0), bind(-1, 0, 1)] {
        assert!(matches!(disconnected,
            Err(BindError::UndeterminedPotential { net: "x", byte, .. }) if byte as usize == probe));
    }
    let mut out = Linearized::new(3, 2);
    block.evaluate(&[-1.0, -1.0, 0.0, 0.0, -1.0, -1.0], 0.0, &mut out);
    assert!((out.current(0, 0) + 1e-3).abs() <= 1e-15);
    assert!(out.current(0, 1).is_nan());
}

#[test]
fn a_current_that_reads_the_loop_result_keeps_its_initial_voltage() {
    use carried_probe::{CarriedProbe, CarriedProbeInstance};
    let bind = |count: i32, connected: i32| {
        CarriedProbeInstance::bind(300.0, &[
            ("count", count.into()), ("connected", connected.into()),
        ])
    };
    assert!(matches!(bind(0, 0), Err(BindError::UndeterminedPotential { net: "x", .. })));
    let block = CarriedProbe::from_instances(&[bind(0, 1).unwrap(), bind(2, 1).unwrap()]).unwrap();
    let mut out = Linearized::new(3, 2);
    block.evaluate(&[2.0, 2.0, 0.0, 0.0, 2.0, 2.0], 0.0, &mut out);
    assert!((out.current(0, 0) - 2e-3).abs() <= 1e-15);
    assert!((out.current(0, 1) - 4e-3).abs() <= 1e-15);
}

#[test]
fn a_discarded_voltage_in_a_loop_adds_no_terminal() {
    use discarded_loop_read::{DiscardedLoopRead, DiscardedLoopReadInstance};
    let instance = DiscardedLoopReadInstance::bind(300.0, &[]).unwrap();
    let block = DiscardedLoopRead::from_instances(&[instance]).unwrap();
    assert_eq!(DiscardedLoopRead::TERMINAL_NAMES, ["p", "n"]);
    assert!(evaluated(&block, &[-1.0, 0.0]).current(0, 0).is_nan());
    let mut circuit = Circuit::new();
    circuit.voltage_source("v", "p", "0", 2.0).nonlinear("device", ["p", "0"]);
    let assembly = circuit.assemble().unwrap();
    let options = Options { gmin: 0.0, ..Options::default() };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[assembly.nonlinear.find("device").unwrap()]).unwrap();
    op.solve().unwrap();
    assert!((op.branch_current("v").unwrap() + 2e-3).abs() <= 1e-15);
}

/// A discarded sum keeps the operand that can fail and drops the private
/// voltage that cannot. Tolerance: 1e-15 A.
#[test]
fn a_discarded_sum_adds_no_terminal_and_keeps_its_domain_check() {
    use discarded_sum::{DiscardedSum, DiscardedSumInstance};
    let instance = DiscardedSumInstance::bind(300.0, &[]).unwrap();
    let block = DiscardedSum::from_instances(&[instance]).unwrap();
    assert_eq!(DiscardedSum::TERMINAL_NAMES, ["p", "n"]);
    assert!((evaluated(&block, &[2.0, 0.0]).current(0, 0) - 2e-3).abs() <= 1e-15);
    assert!(evaluated(&block, &[-2.0, 0.0]).current(0, 0).is_nan());
}

/// The private voltage a loop body alone consumes is needed only by a lane
/// that enters the loop. Tolerance: 1e-15 A on each source current.
#[test]
fn a_loop_entry_value_is_needed_only_if_the_body_reads_it() {
    use body_only::{BodyOnly, BodyOnlyInstance};
    let bind = |en: i32, connected: i32| {
        BodyOnlyInstance::bind(300.0, &[("en", en.into()), ("connected", connected.into())])
    };
    bind(0, 0).unwrap();
    assert!(matches!(
        bind(1, 0),
        Err(BindError::UndeterminedPotential { net: "x", .. })
    ));
    let block = BodyOnly::from_instances(&[bind(0, 1).unwrap(), bind(1, 1).unwrap()]).unwrap();
    solve_probe_lanes(&block);
}

// Each probe shares its supply's node, so neither lane adds an unknown.
fn solve_probe_lanes(block: &dyn Block) {
    assert_eq!(block.shorts(0), &[(2, 0)]);
    assert_eq!(block.shorts(1), &[(2, 0)]);
    let mut circuit = Circuit::new();
    for (source, instance) in [("v1", "off"), ("v2", "on")] {
        circuit
            .voltage_source(source, source, "0", 2.0)
            .nonlinear(instance, [source, "0", source]);
    }
    let assembly = circuit.assemble().unwrap();
    let options = Options { gmin: 0.0, ..Options::default() };
    let mut op = OperatingPoint::new(&assembly, &options);
    let instance = |name| assembly.nonlinear.find(name).unwrap();
    op.block(block, &[instance("off"), instance("on")]).unwrap();
    op.solve().unwrap();
    for source in ["v1", "v2"] {
        assert!((op.branch_current(source).unwrap() + 2e-3).abs() <= 1e-15);
    }
}

#[test]
fn a_guard_reads_thermal_voltage_from_the_blocks_constants() {
    use thermal_probe::{ThermalProbe, ThermalProbeInstance};
    let instance = ThermalProbeInstance::bind(300.0, &[]).unwrap();
    let mut block = ThermalProbe::from_instances(&[instance]).unwrap();
    assert_eq!(block.shorts(0), &[(2, 0)]);
    let v = &[2.0, 0.0, 2.0];
    assert!((evaluated(&block, v).current(0, 0) - 2e-3).abs() <= 1e-15);
    block.constants.boltzmann = 0.0;
    assert_eq!(evaluated(&block, v).current(0, 0), 0.0);
}

/// The two instances of one model, one shorted and one resistive, solve as
/// the resistors they are. The shorted instance gives its internal node the
/// node of the port it shorts to, so the short has no voltage drop and no
/// unknown of its own. Tolerance: 1e-12 relative on every potential and
/// current, against the hand-built circuit of resistors and the closed
/// form; both circuits are linear and solved with the same tolerances and
/// no gmin.
#[test]
fn a_collapse_solves_as_a_short_and_as_a_resistance() {
    use series::{Series, SeriesInstance};
    let shorted = SeriesInstance::bind(300.0, &[("r", 0.0.into())]).unwrap();
    let resistive = SeriesInstance::bind(300.0, &[("r", 1.0e3.into())]).unwrap();
    let block = Series::from_instances(&[shorted, resistive]).unwrap();
    assert_eq!(block.terminals(), 3);
    assert_eq!(block.ports(), 2);
    assert_eq!(Series::TERMINAL_NAMES, ["p", "n", "m"]);
    assert_eq!(block.shorts(0), [(2, 0)].as_slice());
    assert_eq!(block.shorts(1), [].as_slice());
    // The block is the graph, the shorted lane at one potential for p and m.
    let mut reference = model("series");
    let values = |r: f64| reference.parameter_values(300.0, &[Some(Value::Real(r))]).unwrap();
    let values = [values(0.0), values(1.0e3)];
    compare(
        &mut reference,
        &block,
        &[&[1.0, 0.0, 1.0], &[1.0, 0.0, 0.4]],
        &values,
        Constants::LRM,
    );

    let options = Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-18,
        gmin: 0.0,
        gmin_steps: 0,
        source_steps: 0,
        max_iterations: 100,
    };
    let device_circuit = |voltage| {
        let mut circuit = Circuit::new();
        circuit
        .voltage_source("v1", "in", "0", voltage)
        // The shorted instance: m is the node of p.
        .nonlinear("x1", ["in", "a", "in"])
        // The resistive instance: m is a node of its own.
        .nonlinear("x2", ["in", "c", "b"])
        .resistor("r1", "a", "0", 1.0e3)
        .resistor("r2", "c", "0", 1.0e3);
        circuit
    };
    let circuit = device_circuit(5.0);
    let assembly = circuit.assemble().unwrap();
    let x1 = assembly.nonlinear.find("x1").unwrap();
    let x2 = assembly.nonlinear.find("x2").unwrap();
    assert_eq!(
        assembly.nonlinear.terminals(x1)[..2],
        [
            assembly.node_unknown("in").unwrap(),
            assembly.node_unknown("a").unwrap()
        ]
    );
    assert_eq!(
        assembly.nonlinear.terminals(x1)[2],
        assembly.node_unknown("in").unwrap()
    );
    let mut op = OperatingPoint::new(&assembly, &options);
    // Lane 0 requires a short. Giving it the resistive instance, with a
    // separate node for m, must fail before the block is placed.
    assert_eq!(
        op.block(&block, &[x2, x1]),
        Err(SetupError::UnmergedShort {
            instance: x2,
            terminals: (2, 0),
        })
    );
    op.block(&block, &[x1, x2]).unwrap();
    op.solve().unwrap();
    let (a, b, c) = (
        op.node_voltage("a").unwrap(),
        op.node_voltage("b").unwrap(),
        op.node_voltage("c").unwrap(),
    );

    let resistor_circuit = |voltage| {
        let mut hand = Circuit::new();
        hand.voltage_source("v1", "in", "0", voltage)
        .resistor("r1", "in", "a", 2.0)
        .resistor("r2", "a", "0", 1.0e3)
        .resistor("r3", "in", "b", 1.0e3)
        .resistor("r4", "b", "c", 2.0)
        .resistor("r5", "c", "0", 1.0e3);
        hand
    };
    let hand = resistor_circuit(5.0);
    let hand = hand.assemble().unwrap();
    // No unknown is left for the shorted node: the circuits have as many.
    assert_eq!(hand.dimension(), assembly.dimension());
    let mut expected = OperatingPoint::new(&hand, &options);
    expected.solve().unwrap();
    let close = |name: &str, got: f64, analytic: f64| {
        let reference = expected.node_voltage(name).unwrap();
        assert!(
            (got - reference).abs() <= 1e-12 * reference.abs().max(1.0),
            "{name}: {got} against the resistors' {reference}"
        );
        assert!(
            (got - analytic).abs() <= 1e-12 * analytic.abs().max(1.0),
            "{name}: {got} against the closed form {analytic}"
        );
    };
    close("a", a, 5.0 * 1.0e3 / 1.002e3);
    close("b", b, 5.0 * 1.002e3 / 2.002e3);
    close("c", c, 5.0 * 1.0e3 / 2.002e3);
    // The source's current is the sum of the two port currents, which it
    // delivers: the branch current runs from in to ground inside it.
    let current = op.branch_current("v1").unwrap();
    let reference_current = expected.branch_current("v1").unwrap();
    assert!((current - reference_current).abs() <= 1e-12 * reference_current.abs());
    assert!((current + 5.0 * (1.0 / 1.002e3 + 1.0 / 2.002e3)).abs() < 1e-12);
    let mut v = Vec::new();
    for instance in [x1, x2] {
        for &unknown in assembly.nonlinear.terminals(instance) {
            v.push(if unknown == u32::MAX {
                0.0
            } else {
                op.solution()[unknown as usize]
            });
        }
    }
    // The layout is [terminal][lane]: p of both lanes, then n, then m.
    let v = [v[0], v[3], v[1], v[4], v[2], v[5]];
    let mut out = Linearized::new(3, 2);
    block.evaluate(&v, 0.0, &mut out);
    // The shorted instance carries its port current through the short, into
    // m, which the circuit gives the node of p: the branch itself has none.
    assert_eq!(out.current(0, 0), 0.0);
    assert!((out.current(2, 0) - 5.0 / 1.002e3).abs() < 1e-12);
    // The resistive instance takes its port current through p, and m
    // conserves it.
    assert!((out.current(0, 1) - 5.0 / 2.002e3).abs() < 1e-12);
    assert!((out.current(2, 1) - 0.0).abs() < 1e-15);
    for lane in 0..2 {
        assert_eq!(out.current(2, lane), -out.current(0, lane) - out.current(1, lane));
    }

    // Take one 1 ns backward Euler step from the operating point with a
    // 1 pF load capacitor at each output. Each capacitor stamps C/dt
    // and a history current of (C/dt) times its accepted voltage.
    let step = |mut circuit: Circuit, va, vc| {
        circuit
            .resistor("ca_step", "a", "0", 1e3)
            .current_source("ca_history", "0", "a", va * 1e-3)
            .resistor("cc_step", "c", "0", 1e3)
            .current_source("cc_history", "0", "c", vc * 1e-3);
        circuit.assemble().unwrap()
    };
    let device_step = step(device_circuit(7.0), a, c);
    let hand_step = step(
        resistor_circuit(7.0),
        expected.node_voltage("a").unwrap(),
        expected.node_voltage("c").unwrap(),
    );
    let mut got = OperatingPoint::new(&device_step, &options);
    got.block(&block, &[
        device_step.nonlinear.find("x1").unwrap(),
        device_step.nonlinear.find("x2").unwrap(),
    ]).unwrap();
    got.solve().unwrap();
    let mut want = OperatingPoint::new(&hand_step, &options);
    want.solve().unwrap();
    for node in ["a", "b", "c"] {
        let reference = want.node_voltage(node).unwrap();
        assert!((got.node_voltage(node).unwrap() - reference).abs() <= 1e-12 * reference.abs());
    }
    assert!(got.node_voltage("a").unwrap() > a);
    assert!(got.node_voltage("c").unwrap() > c);
    let reference = want.branch_current("v1").unwrap();
    assert!((got.branch_current("v1").unwrap() - reference).abs() <= 1e-12 * reference.abs());
}

/// The read of a branch's flow is that branch's flow alone, at an operating
/// point and in time: the parallel resistive and charge branches of the same
/// node do not enter it, and the sign follows the contribution. Tolerance:
/// 1e-15 relative, the rounding of two paths to the same current.
#[test]
fn a_flow_read_sees_its_branch_alone_in_time() {
    use sense::{Sense, SenseInstance};
    let instance = SenseInstance::bind(300.0, &[("gain", (-2.0).into())]).unwrap();
    let block = Sense::from_instances(&[instance.clone(), instance.clone(), instance]).unwrap();
    let single = Sense::from_instances(&[SenseInstance::bind(300.0, &[("gain", (-2.0).into())]).unwrap()])
        .unwrap();
    assert_eq!(block.terminals(), 3);
    assert_eq!(block.ports(), 2);
    assert!(block.has_charge());
    // The block is the graph at positive and negative x: the read of src is
    // gain * 1u * V(x), with its sign, and the charge is cap's alone.
    let mut reference = model("sense");
    let values = reference
        .parameter_values(300.0, &[None, None, Some(Value::Real(-2.0))])
        .unwrap();
    compare(
        &mut reference,
        &block,
        &[
            &[0.0, 0.0, 1.0],
            &[0.3, 0.0, -0.5],
            &[0.0, 0.2, 0.25],
        ],
        &[values.clone(), values.clone(), values],
        Constants::LRM,
    );
    let read = |v: &[f64]| {
        let mut out = Linearized::new(3, 1);
        single.evaluate(v, 0.0, &mut out);
        out
    };
    // Known nonzero: into p, V(p, n) / 1k - 2u V(x); not a constant zero.
    let out = read(&[0.1, 0.0, 0.7]);
    assert_eq!(out.current(0, 0), 1.0e-4 + (-2.0) * 1.0e-6 * 0.7);
    let out = read(&[0.0, 0.0, -0.7]);
    assert_eq!(out.current(0, 0), (-2.0) * 1.0e-6 * -0.7);

    // In time, V(x) ramps and settles while p and n stay put. The current
    // into p is the read alone at every point: the charge branch carries
    // 0.5 mA on the ramps, and none of it is read. The current into x carries
    // that charge current, as a capacitor of c driven the same way gives it.
    let capacitor = {
        use capsaicin_verilog_a_devices::generated::smoke_capacitor::{
            SmokeCapacitor, SmokeCapacitorInstance,
        };
        let instance = SmokeCapacitorInstance::bind(
            300.0,
            &[("c", 1.0e-12.into()), ("leak", 0.0.into())],
        )
        .unwrap();
        SmokeCapacitor::from_instances(&[instance]).unwrap()
    };
    let points = [0.0, 0.5, 1.0, 1.0, 1.0, 0.25];
    for rule in [Rule::BackwardEuler, Rule::Trapezoidal, Rule::Gear2] {
        let mut history = ChargeHistory::new(3, 1, rule);
        let mut trial = Trial::new(3, 1);
        let mut plain = ChargeHistory::new(2, 1, rule);
        let mut plain_trial = Trial::new(2, 1);
        for (k, &vx) in points.iter().enumerate() {
            let time = k as f64 * 1.0e-9;
            history.linearize(&single, time, &[0.0, 0.0, vx], 0.0, &mut trial);
            plain.linearize(&capacitor, time, &[vx, 0.0], 0.0, &mut plain_trial);
            assert!(trial.is_finite(0), "{rule:?} at {time}");
            let resistive = read(&[0.0, 0.0, vx]);
            assert_eq!(trial.current(0, 0), resistive.current(0, 0), "{rule:?} at {time}");
            assert_eq!(trial.current(1, 0), resistive.current(1, 0));
            // The charge current is in x and in the capacitor alike.
            let charge = trial.current(2, 0) - resistive.current(2, 0);
            let plain_charge = plain_trial.current(0, 0);
            assert!(
                (charge - plain_charge).abs() <= 1e-15 * plain_charge.abs(),
                "{rule:?} at {time}: charge {charge} against {plain_charge}"
            );
            if k == 1 || k == 5 {
                assert!(plain_charge != 0.0, "{rule:?} at {time}: the ramp charges");
            }
            history.accept(&trial);
            plain.accept(&plain_trial);
        }
    }
}

/// The summer's loop in Rust, adding `v + i` while `i` counts to `count`,
/// in the order the block adds: the hand-computed current.
fn summer(volts: f64, count: f64) -> f64 {
    let mut acc = 0.0;
    let mut i = 0.0;
    while i < count {
        acc = acc + volts + i;
        i = i + 1.0;
    }
    acc
}

/// The lanes' voltages in the `[field][lane]` layout `Block::evaluate`
/// reads: every lane's first terminal, then every lane's second.
fn layout(lanes: &[&[f64]]) -> Vec<f64> {
    (0..lanes[0].len())
        .flat_map(|port| lanes.iter().map(move |v| v[port]))
        .collect()
}

/// Every lane of a block of summer instances, over zero, one and several
/// iterations at several biases, is the hand-computed sum, the graph's
/// value and slope, and the same instance evaluated alone, to the bit.
#[test]
fn a_while_loop_in_a_block_matches_the_hand_computed_sum_and_the_graph() {
    use summer::{Summer, SummerInstance};
    let mut reference = model("summer");
    let biases: Vec<[f64; 2]> = [[0.0, 0.0], [1.5, 0.0], [-0.25, 0.0], [2.0, 0.5]]
        .into_iter()
        .chain([[0.0, 0.0], [1.5, 0.0], [-0.25, 0.0], [2.0, 0.5]])
        .collect();
    let counts = [0.0, 1.0, 2.0, 3.0, 10.0, 7.5];
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    let mut lanes: Vec<&[f64]> = Vec::new();
    let mut cases: Vec<(f64, f64)> = Vec::new();
    for bias in &biases {
        for count in counts {
            lanes.push(bias);
            cases.push((bias[0] - bias[1], count));
            instances.push(
                SummerInstance::bind(300.0, &[("count", count.into())]).unwrap(),
            );
            parameters.push(
                reference
                    .parameter_values(300.0, &[Some(Value::Real(count))])
                    .unwrap(),
            );
        }
    }
    let block = Summer::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, lanes.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (volts, count)) in cases.iter().enumerate() {
        let expected = summer(*volts, *count);
        assert!(
            (out.current(0, lane) - expected).abs() <= 1e-12 * expected.abs().max(1.0),
            "{volts} V, {count}: {} against {expected}",
            out.current(0, lane)
        );
        let iterations = count.ceil();
        assert_eq!(out.conductance(0, 0, lane), iterations, "{count}");
        let alone = Summer::from_instances(&[instances[lane].clone()]).unwrap();
        let mut single = Linearized::new(2, 1);
        alone.evaluate(lanes[lane], 0.0, &mut single);
        assert_eq!(single.current(0, 0), out.current(0, lane), "lane {lane} alone");
        assert_eq!(single.conductance(0, 0, 0), out.conductance(0, 0, lane));
    }
}

/// A loop that finishes at the iteration bound returns its value, and one
/// that needs an iteration more marks its lane invalid, while a terminating
/// lane beside it keeps its values: the graph fails on the same lane.
#[test]
fn a_loop_past_the_iteration_bound_fails_its_lane_alone() {
    use summer::{Summer, SummerInstance};
    let bound = MAX_LOOP_ITERATIONS as f64;
    let mut reference = model("summer");
    let counts = [bound, bound + 1.0, 3.0];
    let instances: Vec<_> = counts
        .iter()
        .map(|count| SummerInstance::bind(300.0, &[("count", (*count).into())]).unwrap())
        .collect();
    let parameters: Vec<_> = counts
        .iter()
        .map(|count| {
            reference
                .parameter_values(300.0, &[Some(Value::Real(*count))])
                .unwrap()
        })
        .collect();
    let block = Summer::from_instances(&instances).unwrap();
    let lanes: [&[f64]; 3] = [&[1.0, 0.0]; 3];
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, 3);
    block.evaluate(&[1.0, 0.0, 1.0, 0.0, 1.0, 0.0], 0.0, &mut out);
    assert!(out.is_finite(0), "a loop that finishes at the bound");
    assert!(!out.is_finite(1), "a loop one iteration past the bound");
    assert!(out.is_finite(2));
    assert_eq!(out.current(0, 0), summer(1.0, bound));
    assert_eq!(out.conductance(0, 0, 0), bound);
    assert_eq!(out.current(0, 2), 6.0);
    assert_eq!(out.conductance(0, 0, 2), 3.0);
    // The graph fails the same lane, and only that one.
    let mut at = |count: f64| {
        let parameters = reference
            .parameter_values(300.0, &[Some(Value::Real(count))])
            .unwrap();
        let probes = [1.0, 0.0];
        reference.jacobian(&Inputs::new(&probes, &parameters, 300.0))
    };
    assert!(at(bound).is_ok());
    assert!(matches!(
        at(bound + 1.0),
        Err(capsaicin_verilog_a::JacobianError::Evaluation(
            capsaicin_verilog_a::EvalError::IterationBound { .. }
        ))
    ));
}

/// The halver's condition reads its carried value: each lane is (v + 8) / 2^k
/// with the slope 1 / 2^k, the graph's at every bias, including the ones
/// where the loop does not run and the carried value is its entry value.
#[test]
fn a_loop_whose_condition_reads_the_carried_value_matches_the_graph() {
    use halver::{Halver, HalverInstance};
    let mut reference = model("halver");
    // (v + 8, steps the loop takes): below one, none.
    let cases: [(f64, i32); 7] = [
        (0.0, 0),
        (8.0, 3),
        (11.0, 4),
        (16.0, 4),
        (15.5, 4),
        (0.5, 0),
        (1024.0, 10),
    ];
    let instances: Vec<_> = cases
        .iter()
        .map(|_| HalverInstance::bind(300.0, &[]).unwrap())
        .collect();
    let parameters: Vec<_> = cases
        .iter()
        .map(|_| reference.parameter_values(300.0, &[]).unwrap())
        .collect();
    let biases: Vec<[f64; 2]> = cases.iter().map(|(x, _)| [x - 8.0, 0.0]).collect();
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let block = Halver::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, cases.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (x, steps)) in cases.iter().enumerate() {
        let expected = x / f64::from(1i32 << steps) as f64;
        assert_eq!(out.current(0, lane), expected, "{x} after {steps} steps");
        assert_eq!(out.conductance(0, 0, lane), 1.0 / f64::from(1i32 << steps) as f64);
    }
}

/// A loop in a loop behind a conditional, as a parameter-scaling block
/// writes one: `fingers^2 * v` when enabled and nothing otherwise, with
/// `fingers` rounded up.
#[test]
fn a_loop_in_a_loop_behind_a_conditional_matches_the_graph() {
    use nested::{Nested, NestedInstance};
    let mut reference = model("nested");
    let cases = [
        (0.0, 1),
        (1.0, 1),
        (2.0, 1),
        (2.5, 1),
        (4.0, 1),
        (3.0, 0),
        (0.0, 0),
    ];
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    let mut lanes: Vec<[f64; 2]> = Vec::new();
    for (at, (fingers, enabled)) in cases.iter().enumerate() {
        instances.push(
            NestedInstance::bind(
                300.0,
                &[
                    ("fingers", (*fingers).into()),
                    ("enabled", (*enabled).into()),
                ],
            )
            .unwrap(),
        );
        parameters.push(
            reference
                .parameter_values(
                    300.0,
                    &[Some(Value::Real(*fingers)), Some(Value::Integer(*enabled))],
                )
                .unwrap(),
        );
        lanes.push([0.5 * at as f64 - 1.0, 0.0]);
    }
    let lanes: Vec<&[f64]> = lanes.iter().map(|b| &b[..]).collect();
    let block = Nested::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, cases.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (fingers, enabled)) in cases.iter().enumerate() {
        // The test `i < fingers` runs while `i` is below it: 2.5 runs three.
        let rounds = fingers.ceil();
        let v = lanes[lane][0];
        let expected = if *enabled == 1 { rounds * rounds * v } else { 0.0 };
        assert_eq!(out.current(0, lane), expected, "{fingers} fingers, enabled {enabled}");
    }
}

/// A voltage the loop's body is the first to read, which the contribution
/// after the loop reads again, is written once before the loop: the block
/// compiles, and its lanes are the graph's and the hand-computed
/// `(1 + count * v) * v`, with the slope `1 + 2 * count * v`.
#[test]
fn a_voltage_first_read_by_ddx_in_a_loop_is_written_before_the_loop_opens() {
    use hoisted::{Hoisted, HoistedInstance};
    let mut reference = model("hoisted");
    // Dyadic biases and whole counts, so that the sums are exact and the
    // block's plain arithmetic is the graph's exact sum to the bit.
    let cases: [(f64, f64); 7] = [
        (0.5, 0.0),
        (0.5, 1.0),
        (0.5, 3.0),
        (-1.0, 3.0),
        (2.0, 5.0),
        (0.25, 2.5),
        (0.0, 7.0),
    ];
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    let biases: Vec<[f64; 2]> = cases.iter().map(|(v, _)| [*v, 0.0]).collect();
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    for (volts, count) in cases {
        instances.push(HoistedInstance::bind(300.0, &[("count", count.into())]).unwrap());
        parameters.push(
            reference
                .parameter_values(300.0, &[Some(Value::Real(count))])
                .unwrap(),
        );
    }
    let block = Hoisted::from_instances(&instances).unwrap();
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, cases.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (volts, count)) in cases.iter().enumerate() {
        let rounds = count.ceil();
        assert_eq!(out.current(0, lane), (1.0 + rounds * volts) * volts, "{volts} V, {count}");
        assert_eq!(out.conductance(0, 0, lane), 1.0 + 2.0 * rounds * volts, "{volts} V, {count}");
    }
}

/// The derivative of a voltage that the loop carries unchanged is needed
/// inside the loop for the charge and after the loop for the current.
#[test]
fn an_unchanged_loop_carry_keeps_its_current_and_charge_slopes() {
    use charged::{Charged, ChargedInstance};
    let mut reference = model("charged");
    let cases: [(f64, f64); 5] = [(1.0, 0.0), (-1.5, 1.0), (0.25, 3.0), (2.0, 6.0), (0.5, 2.5)];
    let mut instances = Vec::new();
    let mut parameters = Vec::new();
    let biases: Vec<[f64; 2]> = cases.iter().map(|(v, _)| [*v, 0.0]).collect();
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    for (_, count) in cases {
        instances.push(ChargedInstance::bind(300.0, &[("count", count.into())]).unwrap());
        parameters.push(
            reference
                .parameter_values(300.0, &[Some(Value::Real(count))])
                .unwrap(),
        );
    }
    let block = Charged::from_instances(&instances).unwrap();
    assert!(block.has_charge());
    compare(&mut reference, &block, &lanes, &parameters, Constants::LRM);
    let voltages = layout(&lanes);
    let mut current = Linearized::new(2, cases.len());
    let mut out = Charges::new(2, cases.len());
    block.evaluate(&voltages, 0.0, &mut current);
    block.evaluate_charge(&voltages, &mut out);
    for (lane, (volts, count)) in cases.iter().enumerate() {
        assert_eq!(current.current(0, lane), *volts);
        assert_eq!(current.conductance(0, 0, lane), 1.0);
        let capacitance = 1.0e-12 * count.ceil();
        near(out.capacitance(0, 0, lane), capacitance, "the loop's capacitance");
        let expected = capacitance * volts;
        assert!(
            (out.charge(0, lane) - expected).abs() <= 1e-12 * expected.abs().max(1e-300),
            "{volts} V, {count}: {} against {expected}",
            out.charge(0, lane)
        );
    }
}

/// The block of one instance at the voltages `v`, evaluated.
fn evaluated(block: &dyn Block, v: &[f64]) -> Linearized {
    let mut out = Linearized::new(block.terminals(), 1);
    block.evaluate(v, 0.0, &mut out);
    out
}

/// The charges of the block of one instance at the voltages `v`.
fn evaluated_charges(block: &dyn Block, v: &[f64]) -> Charges {
    let mut out = Charges::new(block.terminals(), 1);
    block.evaluate_charge(v, &mut out);
    out
}

/// The central differences of the current into terminal 0 and of its charge
/// along the voltage of terminal 0, with a step of one millionth of a volt.
fn differences(block: &dyn Block, v: f64) -> (f64, f64) {
    let h = 1e-6;
    let parts = |v: f64| {
        (
            evaluated(block, &[v, 0.0]).current(0, 0),
            evaluated_charges(block, &[v, 0.0]).charge(0, 0),
        )
    };
    let (plus, minus) = (parts(v + h), parts(v - h));
    (
        (plus.0 - minus.0) / (2.0 * h),
        (plus.1 - minus.1) / (2.0 * h),
    )
}

/// Within one part in a million, the error a central difference of that
/// step carries.
fn near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1e-6 * expected.abs().max(1e-15),
        "{what}: {actual} is not {expected}"
    );
}

/// Sets the simulation parameters `found` on the block and gives them as
/// the graph reads the same ones.
fn simparams(block: &mut Vec<Simparam>, found: &[(&str, f64)]) -> Vec<Simparam> {
    *block = found
        .iter()
        .map(|(name, value)| Simparam {
            name: (*name).to_owned(),
            value: *value,
        })
        .collect();
    block.clone()
}

/// `$param_given` tells a default from an override equal to it (LRM 9.19):
/// two lanes of one block, one with the default of r and one that overrides
/// r with that same value, carry different currents. Tolerance: exact
/// against the graph.
#[test]
fn a_default_and_an_equal_override_differ_through_param_given() {
    use given::{Given, GivenInstance};
    let kept = GivenInstance::bind(300.0, &[]).unwrap();
    let overridden = GivenInstance::bind(300.0, &[("r", Argument::from(1.0e3))]).unwrap();
    assert_eq!(kept.r, overridden.r, "the override equals the default");
    assert!(!kept.r_given && overridden.r_given);
    let block = Given::from_instances(&[kept, overridden]).unwrap();
    let mut reference = model("given");
    let values = reference
        .parameter_values(300.0, &[Some(Value::Real(1.0e3))])
        .unwrap();
    let bound = |given: bool| Bound {
        values: values.clone(),
        given: vec![given],
        connected: vec![],
        mfactor: 1.0,
    };
    compare_bound(
        &mut reference,
        &block,
        &[&[0.7, 0.0], &[0.7, 0.0]],
        &[bound(false), bound(true)],
        &[],
        Constants::LRM,
    );
    let mut out = Linearized::new(2, 2);
    block.evaluate(&[0.7, 0.7, 0.0, 0.0], 0.0, &mut out);
    assert_eq!(out.current(0, 0), 0.7e-3, "the default: one divided by r");
    assert_eq!(out.current(0, 1), 1.4e-3, "the override: two divided by r");
}

/// The multiplier of the instance scales the block's current, charge and
/// their derivatives exactly once (LRM 6.3.6), for a model that reads
/// `$mfactor` in a condition and for one that does not; it is overridden by
/// `$mfactor` or by an alias of it, and the derivatives agree with finite
/// differences. Tolerance: one part in a million for the differences.
#[test]
fn the_multiplier_scales_the_block_once() {
    use multiplied::{Multiplied, MultipliedInstance};
    use parallel::{Parallel, ParallelInstance};
    let mut reference = model("multiplied");
    let one = MultipliedInstance::bind(300.0, &[]).unwrap();
    let four = MultipliedInstance::bind(300.0, &[("$mfactor", Argument::from(4.0))]).unwrap();
    let aliased = MultipliedInstance::bind(300.0, &[("par", Argument::from(4.0))]).unwrap();
    assert_eq!(
        (one.mfactor, four.mfactor, aliased.mfactor),
        (1.0, 4.0, 4.0)
    );
    let block = Multiplied::from_instances(&[one, four.clone(), aliased]).unwrap();
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let bound = |mfactor: f64| Bound {
        values: values.clone(),
        given: vec![],
        connected: vec![],
        mfactor,
    };
    compare_bound(
        &mut reference,
        &block,
        &[&[0.7, 0.0], &[0.7, 0.0], &[0.7, 0.0]],
        &[bound(1.0), bound(4.0), bound(4.0)],
        &[],
        Constants::LRM,
    );
    let four = Multiplied::from_instances(std::slice::from_ref(&four)).unwrap();
    let out = evaluated(&four, &[0.7, 0.0]);
    let charges = evaluated_charges(&four, &[0.7, 0.0]);
    assert_eq!(
        out.current(0, 0),
        4.0 * 0.7e-3,
        "the arm's current, scaled once"
    );
    assert_eq!(out.conductance(0, 0, 0), 4.0e-3);
    assert!((charges.charge(0, 0) - 4.0 * 1.0e-12 * 0.49).abs() <= 1e-12 * 4.0 * 1.0e-12 * 0.49);
    let (current, charge) = differences(&four, 0.7);
    near(
        current,
        out.conductance(0, 0, 0),
        "the current's difference",
    );
    near(
        charge,
        charges.capacitance(0, 0, 0),
        "the charge's difference",
    );
    // A model that does not read $mfactor, at the multiplier three.
    let mut reference = model("parallel");
    let one = ParallelInstance::bind(300.0, &[]).unwrap();
    let three = ParallelInstance::bind(300.0, &[("$mfactor", Argument::from(3.0))]).unwrap();
    let block = Parallel::from_instances(&[one, three.clone()]).unwrap();
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let bound = |mfactor: f64| Bound {
        values: values.clone(),
        given: vec![],
        connected: vec![],
        mfactor,
    };
    compare_bound(
        &mut reference,
        &block,
        &[&[0.7, 0.0], &[0.7, 0.0]],
        &[bound(1.0), bound(3.0)],
        &[],
        Constants::LRM,
    );
    let three = Parallel::from_instances(std::slice::from_ref(&three)).unwrap();
    let out = evaluated(&three, &[0.7, 0.0]);
    let charges = evaluated_charges(&three, &[0.7, 0.0]);
    near(
        out.conductance(0, 0, 0),
        3.0 * 2.0 * 0.7e-3,
        "three times the slope",
    );
    near(
        charges.capacitance(0, 0, 0),
        3.0 * 2.0e-12 * 0.7,
        "three times the capacitance",
    );
    let (current, charge) = differences(&three, 0.7);
    near(
        current,
        out.conductance(0, 0, 0),
        "the current's difference",
    );
    near(
        charge,
        charges.capacitance(0, 0, 0),
        "the charge's difference",
    );
}

/// A `$simparam` call reads the block's simulation parameters or its
/// fallback, by a literal or by a string parameter, and a call without a
/// fallback invalidates the lane when the parameter is absent, as the graph
/// refuses the operating point (LRM 9.15). Tolerance: one part in a million
/// for the differences.
#[test]
fn a_simparameter_comes_from_the_block_or_the_fallback() {
    use simulated::{Simulated, SimulatedInstance};
    let mut reference = model("simulated");
    let plain = SimulatedInstance::bind(300.0, &[]).unwrap();
    let renamed = SimulatedInstance::bind(300.0, &[("name", Argument::from("other"))]).unwrap();
    let mut block = Simulated::from_instances(&[plain, renamed]).unwrap();
    let values = |renamed: bool| {
        reference
            .parameter_values(
                300.0,
                &[
                    None,
                    Some(Value::String(
                        if renamed { "other" } else { "gain" }.to_owned(),
                    )),
                ],
            )
            .unwrap()
    };
    let bound = [
        Bound {
            values: values(false),
            given: vec![false, false],
            connected: vec![],
            mfactor: 1.0,
        },
        Bound {
            values: values(true),
            given: vec![false, true],
            connected: vec![],
            mfactor: 1.0,
        },
    ];
    let lanes: &[&[f64]] = &[&[0.7, 0.0], &[0.7, 0.0]];
    // Without "offset" neither lane is valid: the call has no fallback.
    let supplied = simparams(&mut block.simparams, &[]);
    compare_bound(
        &mut reference,
        &block,
        &lanes,
        &bound,
        &supplied,
        Constants::LRM,
    );
    assert!(!evaluated(&block, &[0.7, 0.0]).is_finite(0));
    // "offset" alone: the fallbacks, the last one varying with the voltage.
    let supplied = simparams(&mut block.simparams, &[("offset", 7.0)]);
    compare_bound(
        &mut reference,
        &block,
        &lanes,
        &bound,
        &supplied,
        Constants::LRM,
    );
    let out = evaluated(&block, &[0.7, 0.0]);
    near(
        out.current(0, 0),
        0.7e-3 + 5.0e-3 + 7.0 + 0.7e-3,
        "the fallbacks",
    );
    near(out.conductance(0, 0, 0), 2.0e-3, "two terms vary");
    let (current, _) = differences(&block, 0.7);
    near(current, 2.0e-3, "the current's difference");
    // "gain" and "other" supplied: the literal and the renamed parameter
    // read the simulator, and nothing varies.
    let supplied = simparams(
        &mut block.simparams,
        &[
            ("offset", 7.0),
            ("gain", 2.0),
            ("other", 3.0),
            ("absent", 1.0e-6),
        ],
    );
    compare_bound(
        &mut reference,
        &block,
        &lanes,
        &bound,
        &supplied,
        Constants::LRM,
    );
    let out = evaluated(&block, &[0.7, 0.0]);
    // The first lane's `name` is still "gain", so both calls read 2.0; the
    // second lane's reads "other", which the comparison with the graph
    // covered at 3.0.
    near(
        out.current(0, 0),
        2.0 * 0.7e-3 + 2.0 + 7.0 + 1.0e-6,
        "the supplied values",
    );
    near(
        out.conductance(0, 0, 0),
        2.0e-3,
        "the gain's term alone varies",
    );
    let (current, _) = differences(&block, 0.7);
    near(current, 2.0e-3, "the current's difference");
}

/// Noise sources with a bias-dependent power add nothing to the block's
/// currents, conductances, charges or capacitances at an operating point
/// (LRM 4.6.4), at the multiplier one and four. Tolerance: one part in a
/// million for the differences.
#[test]
fn noise_sources_add_nothing_to_the_block() {
    use noisy::{Noisy, NoisyInstance};
    let mut reference = model("noisy");
    let one = NoisyInstance::bind(300.0, &[]).unwrap();
    let four = NoisyInstance::bind(300.0, &[("$mfactor", Argument::from(4.0))]).unwrap();
    let block = Noisy::from_instances(&[one, four.clone()]).unwrap();
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let bound = |mfactor: f64| Bound {
        values: values.clone(),
        given: vec![],
        connected: vec![],
        mfactor,
    };
    compare_bound(
        &mut reference,
        &block,
        &[&[0.7, 0.0], &[0.7, 0.0]],
        &[bound(1.0), bound(4.0)],
        &[],
        Constants::LRM,
    );
    let four = Noisy::from_instances(std::slice::from_ref(&four)).unwrap();
    let out = evaluated(&four, &[0.7, 0.0]);
    let charges = evaluated_charges(&four, &[0.7, 0.0]);
    near(out.current(0, 0), 4.0 * (0.7e-3), "the resistor alone");
    near(out.conductance(0, 0, 0), 4.0e-3, "the resistor's slope");
    near(
        charges.capacitance(0, 0, 0),
        4.0 * 2.0e-12 * 0.7,
        "the charge's slope",
    );
    let (current, charge) = differences(&four, 0.7);
    near(
        current,
        out.conductance(0, 0, 0),
        "the current's difference",
    );
    near(
        charge,
        charges.capacitance(0, 0, 0),
        "the charge's difference",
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
        compare_to(
            &mut reference,
            &block,
            &lanes,
            &parameters,
            constants,
            TOLERANCE,
        );
    }

    let mut reference = model("charged_slope");
    let biases: [[f64; 2]; 3] = [[1.0, 0.0], [-2.0, 0.5], [0.0, 0.0]];
    let lanes: Vec<&[f64]> = biases.iter().map(|b| &b[..]).collect();
    let instance = ChargedSlopeInstance::bind(300.0, &[]).unwrap();
    let block = ChargedSlope::from_instances(&vec![instance; 3]).unwrap();
    assert!(block.has_charge());
    let parameters = vec![reference.parameter_values(300.0, &[]).unwrap(); 3];
    compare_to(
        &mut reference,
        &block,
        &lanes,
        &parameters,
        Constants::LRM,
        TOLERANCE,
    );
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
    compare_to(
        &mut reference,
        &block,
        &lanes,
        &parameters,
        Constants::LRM,
        TOLERANCE,
    );
}

/// A voltage that a noise argument reads first still drives the signal that
/// reads it later: 2 A at 2 V, with a transconductance of one.
#[test]
fn a_noise_argument_leaves_no_voltage_behind() {
    use noise_first::{NoiseFirst, NoiseFirstInstance};
    let mut reference = model("noise_first");
    let block =
        NoiseFirst::from_instances(&[NoiseFirstInstance::bind(300.0, &[]).unwrap()]).unwrap();
    let v: &[f64] = &[0.0, 0.0, 2.0];
    compare(&mut reference, &block, &[v], &[vec![]], Constants::LRM);
    let out = evaluated(&block, v);
    assert_eq!(out.current(0, 0), 2.0);
    assert_eq!(out.conductance(0, 2, 0), 1.0);
}

/// Integer fallbacks are real, a string `localparam` names a parameter, and
/// the derivative of a `$simparam` is its fallback's or zero.
#[test]
fn simparameter_fallbacks_and_their_ddx_match_the_graph() {
    use fallbacks::{Fallbacks, FallbacksInstance};
    let mut reference = model("fallbacks");
    let mut block =
        Fallbacks::from_instances(&[FallbacksInstance::bind(300.0, &[]).unwrap()]).unwrap();
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let bound = [Bound {
        values,
        given: vec![],
        connected: vec![],
        mfactor: 1.0,
    }];
    let v: &[f64] = &[0.7, 0.0];
    // No parameter, then each of them: current and slope by hand.
    let cases: [(&[(&str, f64)], f64, f64); 2] = [
        (&[], 0.7 + 0.7 + 1.4, 4.0),
        (
            &[("g", 3.0), ("gain", 2.0), ("rhs", 5.0), ("h", 9.0)],
            3.0 * 0.7 + 2.0 * 0.7 + 5.0,
            5.0,
        ),
    ];
    for (found, current, slope) in cases {
        let supplied = simparams(&mut block.simparams, found);
        compare_within(
            &mut reference,
            &block,
            &[v],
            &bound,
            &supplied,
            Constants::LRM,
            TOLERANCE,
        );
        let out = evaluated(&block, v);
        near(out.current(0, 0), current, "the current");
        near(out.conductance(0, 0, 0), slope, "the slope");
    }
}

#[test]
fn a_case_match_skips_the_missing_simulation_parameter() {
    use case_search::{CaseSearch, CaseSearchInstance};
    let instance = CaseSearchInstance::bind(300.0, &[]).unwrap();
    let block = CaseSearch::from_instances(&[instance]).unwrap();
    let matched = [0.5, 0.0];
    assert_eq!(block.missing_simparameter(&matched, 0), None);
    assert_eq!(evaluated(&block, &matched).current(0, 0), 42.0);
    let missed = [0.0, 0.0];
    assert_eq!(block.missing_simparameter(&missed, 0), Some("unbound"));
    assert!(evaluated(&block, &missed).current(0, 0).is_nan());
}

/// A lane without a simulation parameter it needs is invalid, and the block
/// names the parameter, by a literal or by the lane's string parameter.
#[test]
fn a_block_names_the_simulation_parameter_a_lane_lacks() {
    use required::{Required, RequiredInstance};
    let plain = RequiredInstance::bind(300.0, &[]).unwrap();
    let other = RequiredInstance::bind(300.0, &[("label", Argument::from("other"))]).unwrap();
    let mut block = Required::from_instances(&[plain, other]).unwrap();
    let forward = [0.7, 0.7, 0.0, 0.0];
    let reverse = [-0.7, -0.7, 0.0, 0.0];
    assert_eq!(block.missing_simparameter(&forward, 0), Some("rhs"));
    assert_eq!(block.missing_simparameter(&forward, 1), Some("other"));
    assert_eq!(block.missing_simparameter(&reverse, 1), Some("lit"));
    simparams(&mut block.simparams, &[("rhs", 1.0)]);
    assert_eq!(block.missing_simparameter(&forward, 0), None);
    assert_eq!(block.missing_simparameter(&forward, 1), Some("other"));
}

/// Parameters named as the fields the block adds keep their own values and
/// flags, and `$param_given` reads each, a string parameter's included.
#[test]
fn parameter_names_do_not_collide_with_the_blocks_fields() {
    use collide::{Collide, CollideInstance};
    let kept = CollideInstance::bind(300.0, &[]).unwrap();
    let set = CollideInstance::bind(
        300.0,
        &[
            ("mfactor", Argument::from(10.0)),
            ("tag", Argument::from("y")),
        ],
    )
    .unwrap();
    let block = Collide::from_instances(&[kept, set]).unwrap();
    let mut reference = model("collide");
    let tag = |text: &str| Some(Value::String(text.to_owned()));
    let bound = [
        Bound {
            values: reference.parameter_values(300.0, &[]).unwrap(),
            given: vec![false; 4],
            connected: vec![],
            mfactor: 1.0,
        },
        Bound {
            values: reference
                .parameter_values(300.0, &[Some(Value::Real(10.0)), None, None, tag("y")])
                .unwrap(),
            given: vec![true, false, false, true],
            connected: vec![],
            mfactor: 1.0,
        },
    ];
    let lanes: &[&[f64]] = &[&[1.0, 0.0], &[1.0, 0.0]];
    compare_bound(&mut reference, &block, lanes, &bound, &[], Constants::LRM);
    let mut out = Linearized::new(2, 2);
    block.evaluate(&[1.0, 1.0, 0.0, 0.0], 0.0, &mut out);
    assert_eq!(out.current(0, 0), 6.0);
    assert_eq!(out.current(0, 1), 20.0);
}

#[test]
fn ddx_holds_a_loop_fixed_with_respect_to_its_probe() {
    use scaled_slope::{ScaledSlope, ScaledSlopeInstance};
    let mut reference = model("scaled_slope");
    let biases = [[0.5, 0.0, -0.5], [1.0, 0.0, 0.5], [-2.0, 0.0, 2.5]];
    let lanes: Vec<&[f64]> = biases.iter().map(|bias| bias.as_slice()).collect();
    let instance = ScaledSlopeInstance::bind(300.0, &[]).unwrap();
    let block = ScaledSlope::from_instances(&vec![instance; lanes.len()]).unwrap();
    compare(&mut reference, &block, &lanes, &vec![vec![]; lanes.len()], Constants::LRM);
    let mut out = Linearized::new(3, lanes.len());
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    for (lane, (current, d_p, d_ctrl)) in [(0.0, 0.0, 0.0), (0.5, 0.5, 1.0), (-15.0, 7.5, -6.0)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(out.current(0, lane), current);
        assert_eq!(out.conductance(0, 0, lane), d_p);
        assert_eq!(out.conductance(0, 2, lane), d_ctrl);
    }
}

#[test]
fn simulation_parameters_follow_the_iterations_each_lane_executes() {
    use loop_inputs::{LoopInputs, LoopInputsInstance};
    let mut reference = model("loop_inputs");
    let instance = LoopInputsInstance::bind(300.0, &[]).unwrap();
    let mut block =
        LoopInputs::from_instances(&[instance.clone(), instance.clone(), instance]).unwrap();
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let lanes: &[&[f64]] = &[&[0.0, 0.0], &[1.0, 0.0], &[2.0, 0.0]];
    let voltages = layout(lanes);
    let bound: Vec<_> = lanes
        .iter()
        .map(|_| Bound {
            values: values.clone(),
            given: vec![false],
            connected: vec![],
            mfactor: 1.0,
        })
        .collect();
    let cases: &[(&[(&str, f64)], Option<&str>)] = &[
        (&[], Some("advance")),
        (&[("advance", 1.0)], Some("gain")),
        (&[("advance", 1.0), ("gain", 3.0)], None),
    ];
    for &(parameters, missing) in cases {
        let supplied = simparams(&mut block.simparams, parameters);
        compare_bound(
            &mut reference,
            &block,
            lanes,
            &bound,
            &supplied,
            Constants::LRM,
        );
        assert_eq!(block.missing_simparameter(&voltages, 0), None);
        assert_eq!(block.missing_simparameter(&voltages, 1), None);
        assert_eq!(block.missing_simparameter(&voltages, 2), missing);
        let mut charges = Charges::new(2, lanes.len());
        block.evaluate_charge(&voltages, &mut charges);
        assert_eq!(charges.charge(0, 1), 4.0);
        assert_eq!(charges.capacitance(0, 0, 1), 4.0);
        assert_eq!(charges.is_finite(2), missing.is_none());
        if missing.is_none() {
            assert_eq!(charges.charge(0, 2), 17.0);
            assert_eq!(charges.capacitance(0, 0, 2), 4.0);
        }
    }
}

/// The three operating points in `function_initializers.sp`. An input uses
/// the supplied voltage. Each call starts its local at 3, including the
/// second call, where OpenVAF-r with ngspice instead gives 7 A in total.
#[test]
fn formal_inputs_and_initialized_locals_at_half_a_volt() {
    use formal_initializer::{FormalInitializer, FormalInitializerInstance};
    use local_lifetime::{LocalLifetime, LocalLifetimeInstance};

    let bias: &[f64] = &[0.5, 0.0];
    let mut identity = model("formal_initializer");
    let parameters = identity.parameter_values(300.0, &[]).unwrap();
    let instance = FormalInitializerInstance::bind(300.0, &[]).unwrap();
    let block = FormalInitializer::from_instances(&[instance]).unwrap();
    compare(&mut identity, &block, &[bias], &[parameters], Constants::LRM);
    let mut out = Linearized::new(2, 1);
    block.evaluate(bias, 0.0, &mut out);
    assert_eq!(out.current(0, 0), 0.5);

    let mut lifetime = model("local_lifetime");
    let counts = [1, 2];
    let parameters = counts.map(|n| {
        lifetime.parameter_values(300.0, &[Some(Value::Integer(n))]).unwrap()
    });
    let instances = counts.map(|n| {
        LocalLifetimeInstance::bind(300.0, &[("calls", n.into())]).unwrap()
    });
    let block = LocalLifetime::from_instances(&instances).unwrap();
    let lanes = [bias, bias];
    compare(&mut lifetime, &block, &lanes, &parameters, Constants::LRM);
    let mut out = Linearized::new(2, 2);
    block.evaluate(&layout(&lanes), 0.0, &mut out);
    assert_eq!(out.current(0, 0), 2.0);
    assert_eq!(out.current(0, 1), 6.0);
}

/// Currents from ngspice 47 and OpenVAF-r v24.0.2mob (functions.sp), and the block of
/// a module that calls analog functions against the graph.
#[test]
fn analog_function_calls_match_the_oracle_and_the_graph() {
    use called::{Called, CalledInstance};
    let rows: Vec<[f64; 2]> = include_str!("../fixtures/functions.expected")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            line.split_whitespace()
                .map(|value| value.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 5);
    let instances: Vec<_> = rows
        .iter()
        .map(|_| CalledInstance::bind(300.15, &[]).unwrap())
        .collect();
    let block = Called::from_instances(&instances).unwrap();
    let lanes: Vec<[f64; 2]> = rows.iter().map(|&[volts, _]| [volts, 0.0]).collect();
    let lanes: Vec<&[f64]> = lanes.iter().map(|lane| lane.as_slice()).collect();
    let source = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file("fixtures/functions.va")
        .unwrap();
    let tree = Parser::default().parse(source).unwrap();
    let mut model = Lowerer::new().lower(&tree).unwrap().remove(0);
    let parameters = model.parameter_values(300.15, &[]).unwrap();
    // The product rule through the loop sums its terms in another order.
    compare_to(
        &mut model,
        &block,
        &lanes,
        &vec![parameters; rows.len()],
        Constants::LRM,
        1e-14,
    );
    let voltages: Vec<f64> = rows
        .iter()
        .map(|row| row[0])
        .chain(rows.iter().map(|_| 0.0))
        .collect();
    let mut out = Linearized::new(2, rows.len());
    block.evaluate(&voltages, 0.0, &mut out);
    for (lane, &[volts, expected]) in rows.iter().enumerate() {
        let actual = out.current(0, lane);
        assert!(
            (actual - expected).abs() <= 1e-12 * expected.abs(),
            "at {volts} V: {actual:e} against ngspice {expected:e}"
        );
    }
}

/// `$port_connected` is bound per instance (LRM 9.19): `bind` counts every
/// port connected, a lane whose port is left open carries another current,
/// and both agree with the graph. Tolerance: exact against the graph.
#[test]
fn a_port_connected_and_one_left_open_differ_through_port_connected() {
    use connected::{Connected, ConnectedInstance};
    let bound = ConnectedInstance::bind(300.0, &[]).unwrap();
    assert!(bound.dt_connected, "bind counts every port connected");
    let mut open = bound.clone();
    open.dt_connected = false;
    let mut reference = model("connected");
    let values = reference.parameter_values(300.0, &[]).unwrap();
    let lane = |dt: bool| Bound {
        values: values.clone(),
        given: vec![],
        connected: vec![true, true, dt],
        mfactor: 1.0,
    };
    for instance in [&bound, &open] {
        let block = Connected::from_instances(std::slice::from_ref(instance)).unwrap();
        let dt = instance.dt_connected;
        compare_bound(
            &mut reference,
            &block,
            &[&[0.7, 0.0, 0.0]],
            &[lane(dt)],
            &[],
            Constants::LRM,
        );
        let out = evaluated(&block, &[0.7, 0.0, 0.0]);
        let expected = if dt { 1.4e-3 } else { 0.7e-3 };
        assert_eq!(out.current(0, 0), expected, "dt connected: {dt}");
        assert_eq!(out.current(2, 0), 0.0, "the optional port carries no current");
    }
}

/// The simulation control tasks (LRM 9.7) in a block: `$warning` and
/// `$error` change nothing, under a true or a false condition, and a
/// reached `$finish`, `$fatal` or `$stop` marks the lane invalid, as the
/// graph's evaluation fails there with `EvalError::Control`; under a false
/// condition the lane is finite. Tolerance: exact against the graph.
#[test]
fn a_reached_simulation_control_task_marks_the_lane_invalid() {
    use capsaicin_verilog_a::ControlTask;
    use controlled::{Controlled, ControlledInstance};
    for (r, task) in [
        (0.5, None),
        (1.5, Some(ControlTask::Finish)),
        (2.5, Some(ControlTask::Fatal)),
        (3.5, Some(ControlTask::Stop)),
    ] {
        let instance = ControlledInstance::bind(300.0, &[("r", Argument::from(r))]).unwrap();
        let block = Controlled::from_instances(std::slice::from_ref(&instance)).unwrap();
        let mut reference = model("controlled");
        let values = reference
            .parameter_values(300.0, &[Some(Value::Real(r))])
            .unwrap();
        let bound = Bound {
            values,
            given: vec![true],
            connected: vec![],
            mfactor: 1.0,
        };
        let inputs = Inputs::new(&[0.7], &bound.values, 300.0);
        assert_eq!(
            reference.operating_point(&inputs).is_err(),
            task.is_some(),
            "{task:?} at r = {r}"
        );
        if let Some(task) = task {
            assert!(matches!(
                reference.operating_point(&inputs),
                Err(capsaicin_verilog_a::EvalError::Control { task: found, .. }) if found == task
            ));
        }
        compare_bound(
            &mut reference,
            &block,
            &[&[0.7, 0.0]],
            &[bound],
            &[],
            Constants::LRM,
        );
        let out = evaluated(&block, &[0.7, 0.0]);
        assert_eq!(out.is_finite(0), task.is_none(), "{task:?} at r = {r}");
    }
    let instance = ControlledInstance::bind(300.0, &[]).unwrap();
    let block = Controlled::from_instances(std::slice::from_ref(&instance)).unwrap();
    let out = evaluated(&block, &[0.7, 0.0]);
    assert_eq!(out.current(0, 0), 1.4, "the severity tasks change nothing");
}

/// What the oracle deck supplies: `.options gmin=5e-6 tnom=40`.
const DECK_SIMPARAMS: [(&str, f64); 2] = [("gmin", 5.0e-6), ("tnom", 40.0)];

/// Currents of simparam_defaults.sp, from ngspice 47 and OpenVAF-r.
fn simparam_oracle() -> Vec<f64> {
    include_str!("../fixtures/simparam_defaults.expected")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

/// The current at 1 V of the graph, bound with `overrides` and `supplied`.
fn simparam_reference(
    name: &str,
    overrides: &[(&str, f64)],
    supplied: &[(&str, f64)],
) -> f64 {
    let reference = model(name);
    let supplied = simparams(&mut Vec::new(), supplied);
    let mut values = vec![None; reference.parameters.len()];
    let mut given = vec![false; reference.parameters.len()];
    for &(parameter, value) in overrides {
        let index = reference.parameter(parameter).unwrap();
        values[index] = Some(Value::Real(value));
        given[index] = true;
    }
    let values = reference
        .parameter_values_with(300.15, &values, &supplied)
        .unwrap();
    let mut inputs = Inputs::new(&[1.0], &values, 300.15);
    inputs.given = &given;
    inputs.simparams = &supplied;
    reference.operating_point(&inputs).unwrap().currents[0]
        .as_ref()
        .unwrap()
        .to_real()
}

/// Defaults that read `$simparam` bind from the simulation parameters given
/// to the binder, or from their fallbacks (LRM 9.15), in the graph and in
/// the block. Tolerance: 1e-12 relative.
#[test]
fn simparam_defaults_match_the_oracle() {
    use simparam_defaults::{SimparamDefaults, SimparamDefaultsInstance};
    let expected = simparam_oracle();
    let deck = simparams(&mut Vec::new(), &DECK_SIMPARAMS);
    let close = |actual: f64, expected: f64, what: &str| {
        assert!(
            (actual - expected).abs() <= 1e-12 * expected.abs(),
            "{what}: {actual:e} is not {expected:e}"
        );
    };
    // With no simulation parameter every call takes its fallback:
    // a 2e-3, d 8e-3, e 5e-3, l 8e-3 and m 11e-3.
    let cards: [(&[(&str, f64)], f64); 3] = [
        (&[], 34.0e-3),
        (&[("a", 7.0e-3)], 45.0e-3),
        (&[("c", 5.0e-3)], 40.0e-3),
    ];
    for (row, (card, fallback)) in cards.into_iter().enumerate() {
        let overrides: Vec<_> = card
            .iter()
            .map(|&(name, value)| (name, Argument::from(value)))
            .collect();
        let supplied = SimparamDefaultsInstance::bind_with(300.15, &overrides, &deck).unwrap();
        let plain = SimparamDefaultsInstance::bind(300.15, &overrides).unwrap();
        for (instance, simulator, expected) in [
            (supplied, &DECK_SIMPARAMS[..], expected[row]),
            (plain, &[][..], fallback),
        ] {
            let graph = simparam_reference("simparam_defaults", card, simulator);
            close(graph, expected, "the graph");
            // A bound value does not follow the block's simulation
            // parameters, the `localparam`s included.
            let mut block = SimparamDefaults::from_instances(&[instance]).unwrap();
            for later in [&[][..], &[("gmin", 1.0), ("tnom", 1.0)]] {
                simparams(&mut block.simparams, later);
                let out = evaluated(&block, &[1.0, 0.0]);
                close(out.current(0, 0), expected, "the block");
            }
        }
    }
}

/// A block bound from columns reads the simulation parameters a `localparam`
/// needs from `new_with`, and a range applies to the resolved value.
#[test]
fn simparam_defaults_bind_from_columns_and_keep_their_ranges() {
    use simparam_defaults::{SimparamDefaults, SimparamDefaultsColumns, SimparamDefaultsInstance};
    let deck = simparams(&mut Vec::new(), &DECK_SIMPARAMS);
    let columns = || SimparamDefaultsColumns {
        a: vec![5.0e-3],
        c: vec![3.0e-3],
        d: vec![11.0e-3],
        e: vec![4.0e-3],
        a_given: vec![false],
        temperature: vec![300.15],
        mfactor: vec![1.0],
    };
    let block = SimparamDefaults::new_with(columns(), deck.clone()).unwrap();
    assert_eq!(block.simparams, deck);
    near(
        evaluated(&block, &[1.0, 0.0]).current(0, 0),
        43.0e-3,
        "columns with the simulation parameters",
    );
    near(
        evaluated(&SimparamDefaults::new(columns()).unwrap(), &[1.0, 0.0]).current(0, 0),
        39.0e-3,
        "columns without them",
    );
    // The supplied value is outside the range of `c`; a card value wins.
    let absent = simparams(&mut Vec::new(), &[("absent", 2.0)]);
    assert_eq!(
        SimparamDefaultsInstance::bind_with(300.15, &[], &absent).unwrap_err(),
        BindError::out_of_range("simparam_defaults", "c", Argument::from(2.0))
    );
    let card = [("c", Argument::from(0.5))];
    let instance = SimparamDefaultsInstance::bind_with(300.15, &card, &absent).unwrap();
    assert_eq!(instance.c, 0.5);
}

/// A call without a fallback is a bind error that names the parameter and
/// the simulation parameter, and only when its default is used.
#[test]
fn a_simparam_default_without_a_fallback_names_what_is_missing() {
    use simparam_required::{SimparamRequired, SimparamRequiredInstance};
    let missing = |parameter, name| {
        BindError::missing_simparam("simparam_required", parameter, name)
    };
    assert_eq!(
        SimparamRequiredInstance::bind(300.15, &[]).unwrap_err(),
        missing("r", "gmin")
    );
    let r = [("r", Argument::from(1.0))];
    let instance = SimparamRequiredInstance::bind(300.15, &r).unwrap();
    assert_eq!(instance.t, 1.0e-3);
    let reads = [("r", Argument::from(1.0)), ("reads", Argument::from(1))];
    assert_eq!(
        SimparamRequiredInstance::bind(300.15, &reads).unwrap_err(),
        missing("t", "nowhere")
    );
    let supplied = simparams(&mut Vec::new(), &[("nowhere", 0.25)]);
    let instance = SimparamRequiredInstance::bind_with(300.15, &reads, &supplied).unwrap();
    assert_eq!(instance.t, 0.25);

    let deck = simparams(&mut Vec::new(), &DECK_SIMPARAMS);
    let instance = SimparamRequiredInstance::bind_with(300.15, &[], &deck).unwrap();
    let block = SimparamRequired::from_instances(&[instance]).unwrap();
    let expected = simparam_oracle()[3];
    near(
        evaluated(&block, &[1.0, 0.0]).current(0, 0),
        expected,
        "the block",
    );
    near(
        simparam_reference("simparam_required", &[], &DECK_SIMPARAMS),
        expected,
        "the graph",
    );

    // The graph refuses in the same places.
    let reference = model("simparam_required");
    assert_eq!(
        reference.parameter_values(300.15, &[]).unwrap_err(),
        ParameterError::MissingSimparam {
            parameter: reference.parameter("r").unwrap(),
            name: "gmin".to_owned(),
        }
    );
    let mut values = vec![None; reference.parameters.len()];
    values[reference.parameter("r").unwrap()] = Some(Value::Real(1.0));
    assert!(reference.parameter_values(300.15, &values).is_ok());
}

/// The name a default reads can be a string parameter of the instance.
#[test]
fn a_string_parameter_names_the_simulation_parameter_of_a_default() {
    use simparam_named::{SimparamNamed, SimparamNamedColumns, SimparamNamedInstance};
    let supplied = simparams(&mut Vec::new(), &[("gmin", 2.0), ("other", 3.0)]);
    let bind = |overrides: &[(&str, Argument)]| {
        SimparamNamedInstance::bind_with(300.15, overrides, &supplied)
            .unwrap()
            .s
    };
    assert_eq!(bind(&[]), 2.0e3);
    assert_eq!(bind(&[("source", Argument::from("other"))]), 3.0e3);
    assert_eq!(bind(&[("source", Argument::from("none"))]), 7.0e-3);
    // The `localparam` of a block of columns reads the name of its lane.
    let columns = SimparamNamedColumns {
        source: vec!["other".to_owned()],
        s: vec![1.0],
        temperature: vec![300.15],
        mfactor: vec![1.0],
    };
    let block = SimparamNamed::new_with(columns, supplied).unwrap();
    near(
        evaluated(&block, &[1.0, 0.0]).current(0, 0),
        4.0,
        "s of the column and l of 'other'",
    );
}

/// Editing a bound instance derives its `localparam`s again, from the public
/// values it now has and the simulation parameters it was bound with, as
/// `new_with` does for the same inputs; the range applies to the new value.
#[test]
fn an_edited_instance_derives_its_simparam_localparams_again() {
    use simparam_edited::{SimparamEdited, SimparamEditedColumns, SimparamEditedInstance};
    let supplied = simparams(&mut Vec::new(), &[("mult", 2.0)]);
    let columns = |width| SimparamEditedColumns {
        width: vec![width],
        temperature: vec![300.15],
        mfactor: vec![1.0],
    };
    let mut changed = SimparamEditedInstance::bind_with(300.15, &[], &supplied).unwrap();
    changed.width = 3.0;
    let other = simparams(&mut Vec::new(), &[("mult", 4.0)]);
    let second = SimparamEditedInstance::bind_with(300.15, &[], &other).unwrap();
    let mut block = SimparamEdited::from_instances(&[changed.clone(), second]).unwrap();
    let rebound = SimparamEdited::new_with(columns(3.0), supplied.clone()).unwrap();
    // The block's simulation parameters do not reach the bound values.
    for later in [&[][..], &[("mult", 100.0)]] {
        simparams(&mut block.simparams, later);
        let mut out = Linearized::new(block.terminals(), 2);
        block.evaluate(&[1.0, 1.0, 0.0, 0.0], 0.0, &mut out);
        near(out.current(0, 0), 6.0, "the edited lane");
        near(out.current(0, 1), 4.0, "a lane bound with other values");
    }
    near(
        evaluated(&rebound, &[1.0, 0.0]).current(0, 0),
        6.0,
        "the same inputs through new_with",
    );

    changed.width = 6.0;
    let out_of_range = BindError::out_of_range("simparam_edited", "scaled", 12.0.into());
    assert_eq!(
        SimparamEdited::from_instances(&[changed]).unwrap_err(),
        out_of_range
    );
    assert_eq!(
        SimparamEdited::new_with(columns(6.0), supplied).unwrap_err(),
        out_of_range
    );
}
