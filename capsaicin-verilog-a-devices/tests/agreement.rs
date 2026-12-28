//! The generated blocks agree with the compiler's own evaluation of their
//! graphs. For each model, at several biases, parameter values and
//! temperatures, the currents and conductances of the block at `gmin = 0`
//! are compared with `Model::operating_point` and `Model::jacobian` of the
//! lowered fixture at the same inputs; every lane of a block with mixed
//! instances is compared with the same instance evaluated alone, exactly;
//! and a lane whose current overflows is non-finite through
//! `Linearized::is_finite` while the other lanes keep their values.
//!
//! The tolerances: a current or conductance is within `TOLERANCE` relative
//! of the graph's value, or of `TOLERANCE` times the largest magnitude of
//! the matrix it stands in when the value itself is smaller than that. The
//! generated derivative is plain `f64` arithmetic where the graph keeps an
//! exact sum of components, so the two differ by rounding only; the
//! measured largest deviation is recorded beside the constant.

mod common;

use capsaicin::newton::{Block, Linearized};
use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::Model;
use capsaicin_verilog_a_devices::generated::smoke_diode::{SmokeDiode, SmokeDiodeInstance};
use capsaicin_verilog_a_devices::generated::smoke_resistor::{
    SmokeResistor, SmokeResistorInstance,
};
use capsaicin_verilog_a_devices::{Argument, Constants};

/// The relative tolerance of every comparison with the graph. The largest
/// deviation measured over the cases below, at the voltage the block reads,
/// is one unit in the last place (2026-12-27); the tolerance leaves room
/// for the plain arithmetic of the generated derivative where the graph
/// keeps an exact sum.
const TOLERANCE: f64 = 1e-12;

/// The temperature the oracle runs at: 27 °C.
const KELVIN: f64 = 300.15;

/// One operating point to compare: the bias of terminal 0 over terminal 1,
/// the temperature and the parameter overrides by name.
#[derive(Debug, Clone)]
struct Case {
    bias: f64,
    temperature: f64,
    overrides: Vec<(&'static str, Argument)>,
}

impl Case {
    fn new(bias: f64, temperature: f64) -> Self {
        Self {
            bias,
            temperature,
            overrides: Vec::new(),
        }
    }

    fn with(mut self, name: &'static str, value: impl Into<Argument>) -> Self {
        self.overrides.push((name, value.into()));
        self
    }
}

/// `actual` against `reference` of the matrix whose largest magnitude is
/// `scale`, within [`TOLERANCE`].
fn close(actual: f64, reference: f64, scale: f64, what: &str) {
    let floor = TOLERANCE * scale.abs().max(f64::MIN_POSITIVE);
    assert!(
        (actual - reference).abs() <= TOLERANCE * reference.abs() + floor,
        "{what}: {actual:e} here, {reference:e} in the graph"
    );
}

/// The currents and conductances of `out` against the graph of `model` at
/// the inputs of `case`, with the constants the block carries.
fn against_graph(model: &mut Model, case: &Case, out: &Linearized, constants: Constants) {
    // The block sees `(bias + 0.37) - 0.37`, which rounds: the graph is
    // evaluated at the voltage the block actually read.
    let bias = (case.bias + 0.37) - 0.37;
    let parameters = model
        .parameter_values(case.temperature, &common::indexed(model, &case.overrides))
        .unwrap_or_else(|error| panic!("{error}"));
    let values = model
        .jacobian(&Inputs {
            voltages: &[bias],
            parameters: &parameters,
            temperature: case.temperature,
            constants: capsaicin_verilog_a::graph::Constants {
                boltzmann: constants.boltzmann,
                charge: constants.charge,
            },
            ..Inputs::new(&[], &[], 0.0)
        })
        .unwrap_or_else(|error| panic!("{error}"));
    let ports: Vec<usize> = model.ports.clone();
    let real = |value: &Option<Value>| match value {
        Some(Value::Real(x)) => *x,
        other => panic!("a real current, found {other:?}"),
    };
    let currents: Vec<f64> = ports
        .iter()
        .map(|&net| real(&values.point.currents[net]))
        .collect();
    let current_scale = currents.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let conductance_scale = values
        .conductance
        .iter()
        .flatten()
        .fold(0.0_f64, |m, x| m.max(x.abs()));
    for (terminal, &net) in ports.iter().enumerate() {
        close(
            out.current(terminal, 0),
            currents[terminal],
            current_scale,
            &format!(
                "v = {} T = {} {:?}: current into terminal {terminal}",
                case.bias, case.temperature, case.overrides
            ),
        );
        for (other, &other_net) in ports.iter().enumerate() {
            close(
                out.conductance(terminal, other, 0),
                values.conductance[net][other_net],
                conductance_scale,
                &format!(
                    "v = {} T = {} {:?}: dI{terminal}/dV{other}",
                    case.bias, case.temperature, case.overrides
                ),
            );
        }
        assert!(
            values.capacitance[net].iter().all(|&c| c == 0.0),
            "no charge"
        );
    }
}

/// The block of the diode at the cases, one lane each, with `constants`.
fn diode_block(cases: &[Case], constants: Constants) -> SmokeDiode {
    let instances: Vec<SmokeDiodeInstance> = cases
        .iter()
        .map(|case| {
            SmokeDiodeInstance::bind(case.temperature, &case.overrides)
                .unwrap_or_else(|error| panic!("{error}"))
        })
        .collect();
    let mut block = SmokeDiode::from_instances(&instances).unwrap();
    assert_eq!(block.lanes(), cases.len());
    block.constants = constants;
    block
}

fn resistor_block(cases: &[Case], constants: Constants) -> SmokeResistor {
    let instances: Vec<SmokeResistorInstance> = cases
        .iter()
        .map(|case| {
            SmokeResistorInstance::bind(case.temperature, &case.overrides)
                .unwrap_or_else(|error| panic!("{error}"))
        })
        .collect();
    let mut block = SmokeResistor::from_instances(&instances).unwrap();
    assert_eq!(block.lanes(), cases.len());
    block.constants = constants;
    block
}

/// The voltages of a lane: terminal 0 at the bias over a terminal 1 that is
/// not ground, so that the block's `v0 - v1` is what the graph sees.
fn voltages(cases: &[Case]) -> impl Fn(usize, usize) -> f64 + '_ {
    move |lane, terminal| match terminal {
        0 => cases[lane].bias + 0.37,
        _ => 0.37,
    }
}

fn diode_cases() -> Vec<Case> {
    vec![
        Case::new(0.0, KELVIN),
        Case::new(0.3, KELVIN),
        Case::new(0.6, KELVIN),
        Case::new(0.75, KELVIN),
        Case::new(0.9, KELVIN),
        Case::new(-0.05, KELVIN),
        Case::new(-0.6, KELVIN),
        Case::new(-1.5, KELVIN),
        Case::new(0.6, KELVIN).with("is", 1e-12),
        Case::new(0.6, KELVIN).with("is", 1e-16),
        Case::new(0.6, KELVIN).with("n", 1.8),
        Case::new(0.6, KELVIN).with("n", 0.9),
        Case::new(0.6, 350.15),
        Case::new(0.6, 233.15),
        Case::new(-0.08, 350.15).with("is", 1e-9).with("n", 1.2),
    ]
}

fn resistor_cases() -> Vec<Case> {
    vec![
        Case::new(0.0, KELVIN),
        Case::new(1.0, KELVIN),
        Case::new(-2.5, KELVIN),
        Case::new(1.0, KELVIN).with("r", 50.0),
        Case::new(1.0, KELVIN).with("r", 1.0e7),
        Case::new(1.0, KELVIN).with("tc1", 0.01),
        Case::new(1.0, KELVIN).with("tc1", -0.1),
        Case::new(1.0, 373.15).with("tc1", 0.005),
        Case::new(1.0, 233.15).with("tc1", 0.1),
        Case::new(1.0, KELVIN).with("count", 3),
        Case::new(1.0, KELVIN).with("count", 7),
        Case::new(1.0, 350.15)
            .with("count", 4)
            .with("r", 2.2e3)
            .with("tc1", 0.0025),
        Case::new(1.0, 273.15).with("tc1", 0.1).with("count", 1),
    ]
}

#[test]
fn the_diode_block_agrees_with_the_graph_at_every_constant_selection() {
    let mut model = common::model(common::DIODE);
    assert_eq!(model.name, "smoke_diode");
    let cases = diode_cases();
    for constants in [
        Constants::default(),
        Constants::CODATA_2014,
        Constants::CODATA_2018,
    ] {
        for (index, case) in cases.iter().enumerate() {
            let block = diode_block(std::slice::from_ref(case), constants);
            assert_eq!(block.terminals(), 2);
            assert_eq!(block.constants, constants);
            let out = common::evaluate(&block, 1, voltages(std::slice::from_ref(case)), 0.0);
            against_graph(&mut model, case, &out, constants);
            let mixed = diode_block(&cases, constants);
            let out = common::evaluate(&mixed, cases.len(), voltages(&cases), 0.0);
            against_graph(&mut model, case, &lane(&out, index), constants);
        }
    }
}

#[test]
fn the_resistor_block_agrees_with_the_graph() {
    let mut model = common::model(common::RESISTOR);
    assert_eq!(model.name, "smoke_resistor");
    let cases = resistor_cases();
    let block = resistor_block(&cases, Constants::default());
    let out = common::evaluate(&block, cases.len(), voltages(&cases), 0.0);
    for (index, case) in cases.iter().enumerate() {
        against_graph(&mut model, case, &lane(&out, index), Constants::default());
    }
}

/// The lane `lane` of `out`, as a block of one instance: what `Block`
/// writes for one lane is the same whether the block holds one instance or
/// many, so the comparison is made on the one lane.
fn lane(out: &Linearized, lane: usize) -> Linearized {
    let mut single = Linearized::new(out.terminals(), 1);
    for terminal in 0..out.terminals() {
        single.set_current(terminal, 0, out.current(terminal, lane));
        for other in 0..out.terminals() {
            single.set_conductance(terminal, other, 0, out.conductance(terminal, other, lane));
        }
    }
    single
}

#[test]
fn every_lane_of_a_mixed_block_equals_the_instance_evaluated_alone() {
    let cases = diode_cases();
    let mixed = diode_block(&cases, Constants::default());
    let together = common::evaluate(&mixed, cases.len(), voltages(&cases), 0.0);
    for (index, case) in cases.iter().enumerate() {
        let alone = diode_block(std::slice::from_ref(case), Constants::default());
        let out = common::evaluate(&alone, 1, voltages(std::slice::from_ref(case)), 0.0);
        for terminal in 0..2 {
            assert_eq!(
                together.current(terminal, index).to_bits(),
                out.current(terminal, 0).to_bits(),
                "lane {index} ({case:?}): current into terminal {terminal}"
            );
            for other in 0..2 {
                assert_eq!(
                    together.conductance(terminal, other, index),
                    out.conductance(terminal, other, 0),
                    "lane {index} ({case:?}): dI{terminal}/dV{other}"
                );
            }
        }
    }
    let resistors = resistor_cases();
    let mixed = resistor_block(&resistors, Constants::default());
    let together = common::evaluate(&mixed, resistors.len(), voltages(&resistors), 0.0);
    for (index, case) in resistors.iter().enumerate() {
        let alone = resistor_block(std::slice::from_ref(case), Constants::default());
        let out = common::evaluate(&alone, 1, voltages(std::slice::from_ref(case)), 0.0);
        for terminal in 0..2 {
            assert_eq!(together.current(terminal, index), out.current(terminal, 0));
            for other in 0..2 {
                assert_eq!(
                    together.conductance(terminal, other, index),
                    out.conductance(terminal, other, 0)
                );
            }
        }
    }
}

/// The block evaluates a plain loop over its lanes: it groups them in no
/// fixed width, so no partially occupied last block exists, and the lane
/// counts checked are 1, 2, 3, 5, 8 and 13, where a width of 4 or 8 would
/// leave one.
#[test]
fn blocks_of_several_lane_counts_agree_with_the_graph() {
    let mut model = common::model(common::DIODE);
    let cases = diode_cases();
    for lanes in [1usize, 2, 3, 5, 8, 13] {
        let picked: Vec<Case> = (0..lanes).map(|k| cases[k % cases.len()].clone()).collect();
        let block = diode_block(&picked, Constants::default());
        assert_eq!(block.lanes(), lanes);
        let out = common::evaluate(&block, lanes, voltages(&picked), 0.0);
        for (index, case) in picked.iter().enumerate() {
            against_graph(&mut model, case, &lane(&out, index), Constants::default());
        }
        // A block may hold more lanes than it is asked to evaluate.
        let fewer = common::evaluate(&block, lanes - 1, voltages(&picked), 0.0);
        assert_eq!(fewer.lanes(), lanes - 1);
        for index in 0..lanes - 1 {
            for terminal in 0..2 {
                assert_eq!(fewer.current(terminal, index), out.current(terminal, index));
            }
        }
    }
}

#[test]
fn a_block_holds_the_terminals_of_its_module() {
    let diode = diode_block(&diode_cases(), Constants::default());
    assert_eq!(diode.terminals(), SmokeDiode::TERMINALS);
    assert_eq!(SmokeDiode::TERMINAL_NAMES, ["a", "c"]);
    assert_eq!(
        SmokeDiode::PARAMETERS,
        ["is", "n"],
        "in the order the module declares them"
    );
    let resistor = resistor_block(&resistor_cases(), Constants::default());
    assert_eq!(resistor.terminals(), SmokeResistor::TERMINALS);
    assert_eq!(SmokeResistor::TERMINAL_NAMES, ["p", "n"]);
    assert_eq!(
        SmokeResistor::PARAMETERS,
        ["r", "tc1", "count", "model_name"]
    );
}

#[test]
fn an_overflow_in_one_lane_is_non_finite_and_leaves_the_others() {
    let cases = diode_cases();
    let finite = [cases[2].clone(), cases[7].clone(), cases[13].clone()];
    let cases = vec![
        finite[0].clone(),
        Case::new(1000.0, KELVIN),
        finite[1].clone(),
        Case::new(-1.0e6, KELVIN),
        finite[2].clone(),
    ];
    let block = diode_block(&cases, Constants::default());
    let out = common::evaluate(&block, cases.len(), voltages(&cases), 1e-12);
    assert!(!out.is_finite(1), "exp(1000 V / vt) overflows");
    assert!(out.current(0, 1).is_infinite());
    assert!(out.conductance(0, 0, 1).is_infinite());
    for (index, case) in finite.iter().enumerate() {
        let lane_index = [0usize, 2, 4][index];
        assert!(out.is_finite(lane_index), "lane {lane_index} is finite");
        let alone = diode_block(std::slice::from_ref(case), Constants::default());
        let solo = common::evaluate(&alone, 1, voltages(std::slice::from_ref(case)), 1e-12);
        for terminal in 0..2 {
            assert_eq!(out.current(terminal, lane_index), solo.current(terminal, 0));
            for other in 0..2 {
                assert_eq!(
                    out.conductance(terminal, other, lane_index),
                    solo.conductance(terminal, other, 0)
                );
            }
        }
    }
    let model = common::model(common::DIODE);
    let parameters = model.parameter_values(KELVIN, &[]).unwrap();
    assert!(model
        .operating_point(&Inputs::new(&[1000.0], &parameters, KELVIN))
        .is_err());
}

/// The block places `gmin` across each branch it contributes to: the
/// current into terminal 0 gains `gmin * v` and terminal 1 loses it, and
/// every conductance gains or subtracts `gmin`. The Verilog-A source has no
/// gmin term; the choice is the block's, and this is what it is.
#[test]
fn gmin_is_placed_across_the_branch() {
    let case = Case::new(0.6, KELVIN);
    let block = diode_block(std::slice::from_ref(&case), Constants::default());
    let gmin = 1e-3;
    let out = common::evaluate(&block, 1, voltages(std::slice::from_ref(&case)), gmin);
    let plain = common::evaluate(&block, 1, voltages(std::slice::from_ref(&case)), 0.0);
    close(
        out.current(0, 0),
        plain.current(0, 0) + gmin * 0.6,
        plain.current(0, 0),
        "gmin current into terminal 0",
    );
    close(
        out.current(1, 0),
        plain.current(1, 0) - gmin * 0.6,
        plain.current(0, 0),
        "gmin current into terminal 1",
    );
    let slope = plain.conductance(0, 0, 0);
    for (into, wrt, sign) in [(0, 0, 1.0), (0, 1, -1.0), (1, 0, -1.0), (1, 1, 1.0)] {
        close(
            out.conductance(into, wrt, 0),
            sign * slope + sign * gmin,
            slope.abs() + gmin,
            "gmin conductance",
        );
    }
    let resistor = resistor_block(&[Case::new(1.0, KELVIN)], Constants::default());
    let out = common::evaluate(&resistor, 1, voltages(&[Case::new(1.0, KELVIN)]), gmin);
    close(
        out.current(0, 0),
        1e-3 + gmin,
        1e-3,
        "the resistor's gmin current",
    );
    close(
        out.conductance(0, 0, 0),
        1e-3 + gmin,
        1e-3,
        "the resistor's gmin conductance",
    );
    close(
        out.conductance(0, 1, 0),
        -1e-3 - gmin,
        1e-3,
        "the resistor's gmin conductance",
    );
}
