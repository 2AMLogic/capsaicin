//! Compiled with the freshly emitted devices by the integration test.
pub use capsaicin_verilog_a_devices::support;

pub mod binding;
pub mod guarded;
pub mod junction;
pub mod transfer;

use capsaicin::newton::{Block, Linearized};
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
    let terminals = block.terminals();
    let voltages: Vec<_> = (0..terminals)
        .flat_map(|port| lanes.iter().map(move |v| v[port]))
        .collect();
    let mut out = Linearized::new(terminals, lanes.len());
    block.evaluate(&voltages, 0.0, &mut out);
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
        assert_eq!(
            out.is_finite(lane),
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
                    assert_eq!(
                        out.conductance(i, j, lane),
                        reference.conductance[net][other],
                        "{} slope {i},{j}, lane {lane}",
                        model.name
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
