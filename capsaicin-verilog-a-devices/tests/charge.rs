//! The charge interface of the generated capacitor: `evaluate` writes the
//! resistive part, in which `ddt` contributes nothing, and
//! `evaluate_charge` writes the charge into each terminal and its
//! derivatives apart from it, as `capsaicin::newton::Charges`.
//!
//! The charges and capacitances are compared with `Model::jacobian` of the
//! lowered fixture at the same inputs, and the currents and conductances
//! with `Model::operating_point`, as `tests/agreement.rs` compares the
//! resistive devices. The tolerance is the same relative `TOLERANCE`; on
//! this fixture, whose charge is `c * V` and whose leak is `leak * V`, the
//! block and the graph write the same arithmetic, so the measured largest
//! deviation is zero (2026-12-27) and the comparison is exact.
//!
//! In a direct current the time derivative of a charge is zero (LRM
//! 4.5.3): at `leak = 0` and `gmin = 0` the block's current and
//! conductance are zero whatever `c` and the voltage are. gmin is a
//! conductance: the block places it across the capacitor's branch, as
//! across any branch it contributes a flow to, and it adds nothing to the
//! charge.

mod common;

use capsaicin::newton::{Block, Charges, Linearized};
use capsaicin_verilog_a::graph::{Inputs, Value};
use capsaicin_verilog_a::Model;
use capsaicin_verilog_a_devices::generated::smoke_capacitor::{
    SmokeCapacitor, SmokeCapacitorInstance,
};
use capsaicin_verilog_a_devices::Argument;

/// The relative tolerance of every comparison with the graph.
const TOLERANCE: f64 = 1e-12;

/// The temperature the oracle runs at: 27 °C.
const KELVIN: f64 = 300.15;

/// One operating point of the capacitor: its capacitance in farads, its
/// leak in siemens, the potential of `p` and of `n`, and its temperature.
#[derive(Debug, Clone, PartialEq)]
struct Case {
    c: f64,
    leak: f64,
    p: f64,
    n: f64,
    temperature: f64,
}

impl Case {
    fn new(c: f64, leak: f64, p: f64, n: f64) -> Self {
        Self {
            c,
            leak,
            p,
            n,
            temperature: KELVIN,
        }
    }

    fn at(mut self, temperature: f64) -> Self {
        self.temperature = temperature;
        self
    }

    fn bind(&self) -> SmokeCapacitorInstance {
        SmokeCapacitorInstance::bind(
            self.temperature,
            &[
                ("c", Argument::from(self.c)),
                ("leak", Argument::from(self.leak)),
            ],
        )
        .unwrap_or_else(|error| panic!("{self:?}: {error}"))
    }

    /// The block reads `(p + 0.37) - (n + 0.37)`, which rounds.
    fn voltage(&self) -> f64 {
        (self.p + 0.37) - (self.n + 0.37)
    }

    fn potentials(&self) -> impl Fn(usize, usize) -> f64 + '_ {
        move |_, terminal| match terminal {
            0 => self.p + 0.37,
            _ => self.n + 0.37,
        }
    }
}

fn block(cases: &[Case]) -> SmokeCapacitor {
    let instances: Vec<SmokeCapacitorInstance> = cases.iter().map(Case::bind).collect();
    let block = SmokeCapacitor::from_instances(&instances).unwrap();
    assert_eq!(block.lanes(), cases.len());
    block
}

fn cases() -> Vec<Case> {
    vec![
        Case::new(1.0e-12, 0.0, 0.0, 0.0),
        Case::new(1.0e-12, 0.0, 1.0, 0.0),
        Case::new(1.0e-12, 0.0, -2.5, 0.0),
        Case::new(1.0e-12, 1.0e-3, 0.6, 0.0),
        Case::new(3.3e-9, 0.0, -1.5, 0.3),
        Case::new(1.0e-15, 2.5e-6, 0.0, 0.0),
        Case::new(4.7e-11, 1.0e-1, 0.25, -0.75),
        Case::new(1.0e-12, 1.0e-9, 1.0e3, 0.0),
        Case::new(1.0e-12, 1.0e-9, 1.0e-3, 0.0),
        Case::new(2.2e-12, 0.0, 5.0, 5.0),
        Case::new(1.0e-12, 1.0e-3, 1.0, 0.0).at(350.15),
        Case::new(1.0e-12, 1.0e-3, 1.0, 0.0).at(233.15),
    ]
}

/// `actual` against `reference`, within [`TOLERANCE`] relative or of the
/// largest magnitude of the row `scale`.
fn close(actual: f64, reference: f64, scale: f64, what: &str) {
    let floor = TOLERANCE * scale.abs().max(f64::MIN_POSITIVE);
    assert!(
        (actual - reference).abs() <= TOLERANCE * reference.abs() + floor,
        "{what}: {actual:e} here, {reference:e} in the graph"
    );
}

/// The charge, capacitances, currents and conductances of one lane of the
/// block against the graph of the fixture at the inputs of `case`.
fn against_graph(model: &mut Model, case: &Case, out: &Linearized, charges: &Charges, lane: usize) {
    let parameters = model
        .parameter_values(
            case.temperature,
            &common::indexed(
                model,
                &[
                    ("c", Argument::from(case.c)),
                    ("leak", Argument::from(case.leak)),
                ],
            ),
        )
        .unwrap_or_else(|error| panic!("{error}"));
    let values = model
        .jacobian(&Inputs::new(
            &[case.voltage()],
            &parameters,
            case.temperature,
        ))
        .unwrap_or_else(|error| panic!("{case:?}: {error}"));
    let (p, n) = (model.net("p").unwrap(), model.net("n").unwrap());
    let real = |value: &Option<Value>| match value {
        Some(Value::Real(x)) => *x,
        other => panic!("a real current, found {other:?}"),
    };
    let current_scale = values
        .point
        .currents
        .iter()
        .flatten()
        .fold(0.0_f64, |m, x| m.max(x.to_real().abs()));
    let charge_scale = values
        .currents
        .iter()
        .flatten()
        .map(|flow| flow.charge_value.abs())
        .fold(0.0_f64, f64::max);
    for (terminal, net) in [p, n].into_iter().enumerate() {
        close(
            out.current(terminal, lane),
            real(&values.point.currents[net]),
            current_scale,
            &format!("{case:?}: current into terminal {terminal}"),
        );
        close(
            charges.charge(terminal, lane),
            values.currents[net]
                .as_ref()
                .map_or(0.0, |flow| flow.charge_value),
            charge_scale,
            &format!("{case:?}: charge into terminal {terminal}"),
        );
        for (other, other_net) in [p, n].into_iter().enumerate() {
            close(
                out.conductance(terminal, other, lane),
                values.conductance[net][other_net],
                current_scale,
                &format!("{case:?}: dI{terminal}/dV{other}"),
            );
            close(
                charges.capacitance(terminal, other, lane),
                values.capacitance[net][other_net],
                charge_scale,
                &format!("{case:?}: dQ{terminal}/dV{other}"),
            );
        }
    }
}

/// The charge out of `p` is `c * (Vp - Vn)`, out of `n` its negation, and
/// `dQ/dV` is `c` with the corresponding signs; `leak * V` stays in the
/// resistive part. On the fixture the values are the graph's exactly.
#[test]
fn the_capacitor_block_agrees_with_the_graph() {
    let mut model = common::model(common::CAPACITOR);
    assert_eq!(model.name, "smoke_capacitor");
    let cases = cases();
    let mixed = block(&cases);
    assert!(mixed.has_charge(), "the capacitor carries a charge");
    assert_eq!(mixed.terminals(), 2);
    let voltages = {
        let cases = &cases;
        move |lane: usize, terminal: usize| cases[lane].potentials()(lane, terminal)
    };
    let together = common::evaluate(&mixed, cases.len(), voltages, 0.0);
    let charges = common::charges(&mixed, cases.len(), voltages);
    for (index, case) in cases.iter().enumerate() {
        let alone = block(std::slice::from_ref(case));
        let out = common::evaluate(&alone, 1, case.potentials(), 0.0);
        let charge = common::charges(&alone, 1, case.potentials());
        against_graph(&mut model, case, &out, &charge, 0);
        against_graph(&mut model, case, &together, &charges, index);
        // The fixture's own equations.
        let v = case.voltage();
        assert_eq!(charge.charge(0, 0), case.c * v);
        assert_eq!(charge.charge(1, 0), -(case.c * v));
        assert_eq!(charge.capacitance(0, 0, 0), case.c);
        assert_eq!(charge.capacitance(0, 1, 0), -case.c);
        assert_eq!(charge.capacitance(1, 0, 0), -case.c);
        assert_eq!(charge.capacitance(1, 1, 0), case.c);
        assert_eq!(out.current(0, 0), case.leak * v);
        assert_eq!(out.current(1, 0), -(case.leak * v));
        assert_eq!(out.conductance(0, 0, 0), case.leak);
        assert_eq!(out.conductance(0, 1, 0), -case.leak);
        assert_eq!(out.conductance(1, 0, 0), -case.leak);
        assert_eq!(out.conductance(1, 1, 0), case.leak);
        assert_eq!(charges.charge(0, index), case.c * v);
        assert_eq!(together.current(0, index), case.leak * v);
        assert!(out.is_finite(0) && charge.is_finite(0));
    }
}

/// The default of a generated instance: `c = 1p` and `leak = 0`, as the
/// module declares them.
#[test]
fn the_capacitor_binds_its_defaults() {
    let model = common::model(common::CAPACITOR);
    let defaults = SmokeCapacitorInstance::bind(KELVIN, &[]).unwrap();
    assert_eq!(defaults.c, 1.0e-12);
    assert_eq!(defaults.leak, 0.0);
    let values = model.parameter_values(KELVIN, &[]).unwrap();
    assert_eq!(values[0], Value::Real(defaults.c));
    assert_eq!(values[1], Value::Real(defaults.leak));
    assert_eq!(SmokeCapacitor::TERMINAL_NAMES, ["p", "n"]);
    assert_eq!(SmokeCapacitor::PARAMETERS, ["c", "leak"]);
    assert_eq!(
        SmokeCapacitorInstance::bind(KELVIN, &[("c", Argument::from(-1.0e-12))]).unwrap_err(),
        capsaicin_verilog_a_devices::BindError::out_of_range(
            "smoke_capacitor",
            "c",
            Argument::from(-1.0e-12)
        )
    );
}

/// In DC, `ddt` contributes no current and no conductance: at `leak = 0`
/// and `gmin = 0` both are exactly zero whatever `c` and the voltage are,
/// while the charge is not. gmin is placed across the charge-carrying
/// branch as across any other: `gmin * v` into `p` and out of `n`, `gmin`
/// in the conductances, and nothing in the charge.
#[test]
fn in_dc_ddt_contributes_no_current_and_no_conductance() {
    let cases: Vec<Case> = [1.0e-15, 1.0e-12, 3.3e-9, 1.0e-3]
        .iter()
        .flat_map(|c| {
            [-3.0, 0.0, 0.7, 1.0e3]
                .iter()
                .map(move |v| Case::new(*c, 0.0, *v, 0.25))
        })
        .collect();
    let block = block(&cases);
    let voltages = {
        let cases = &cases;
        move |lane: usize, terminal: usize| cases[lane].potentials()(lane, terminal)
    };
    let out = common::evaluate(&block, cases.len(), voltages, 0.0);
    let charges = common::charges(&block, cases.len(), voltages);
    for (index, case) in cases.iter().enumerate() {
        for terminal in 0..2 {
            assert_eq!(out.current(terminal, index), 0.0, "{case:?}");
            for other in 0..2 {
                assert_eq!(out.conductance(terminal, other, index), 0.0, "{case:?}");
            }
        }
        assert_eq!(charges.charge(0, index), case.c * case.voltage());
        assert_eq!(charges.capacitance(0, 0, index), case.c);
    }
    // With gmin, the branch conducts gmin and nothing else.
    let gmin = 1.0e-9;
    let out = common::evaluate(&block, cases.len(), voltages, gmin);
    let again = common::charges(&block, cases.len(), voltages);
    assert_eq!(again, charges, "gmin adds nothing to the charge");
    for (index, case) in cases.iter().enumerate() {
        let v = case.voltage();
        assert_eq!(out.current(0, index), gmin * v);
        assert_eq!(out.current(1, index), -(gmin * v));
        assert_eq!(out.conductance(0, 0, index), gmin);
        assert_eq!(out.conductance(0, 1, index), -gmin);
        assert_eq!(out.conductance(1, 0, index), -gmin);
        assert_eq!(out.conductance(1, 1, index), gmin);
    }
}

/// The charge into the terminals and the current into them each sum to
/// zero at every evaluated point, exactly.
#[test]
fn net_terminal_charge_and_net_terminal_current_are_zero() {
    let cases = cases();
    let block = block(&cases);
    let out = common::evaluate(
        &block,
        cases.len(),
        |lane, terminal| cases[lane].potentials()(lane, terminal),
        1.0e-12,
    );
    let charges = common::charges(&block, cases.len(), |lane, terminal| {
        cases[lane].potentials()(lane, terminal)
    });
    for lane in 0..cases.len() {
        assert_eq!(out.current(0, lane) + out.current(1, lane), 0.0);
        assert_eq!(charges.charge(0, lane) + charges.charge(1, lane), 0.0);
        for terminal in 0..2 {
            assert_eq!(
                charges.capacitance(terminal, 0, lane) + charges.capacitance(terminal, 1, lane),
                0.0
            );
            assert_eq!(
                out.conductance(terminal, 0, lane) + out.conductance(terminal, 1, lane),
                0.0
            );
        }
    }
}

/// Every lane of a block with different capacitances, leaks and voltages
/// equals the same instance evaluated alone, to the bit, in its currents,
/// conductances, charges and capacitances. The block groups lanes in no
/// fixed width, so the lane counts 1, 2, 3, 5, 8 and 13 cover a partially
/// occupied last group of any width up to 8.
#[test]
fn every_lane_of_a_mixed_block_equals_the_instance_evaluated_alone() {
    let cases = cases();
    for lanes in [1usize, 2, 3, 5, 8, 13] {
        let picked: Vec<Case> = (0..lanes).map(|k| cases[k % cases.len()].clone()).collect();
        let mixed = block(&picked);
        let voltages = {
            let picked = &picked;
            move |lane: usize, terminal: usize| picked[lane].potentials()(lane, terminal)
        };
        let together = common::evaluate(&mixed, lanes, voltages, 1.0e-12);
        let charges = common::charges(&mixed, lanes, voltages);
        for (index, case) in picked.iter().enumerate() {
            let alone = block(std::slice::from_ref(case));
            let out = common::evaluate(&alone, 1, case.potentials(), 1.0e-12);
            let charge = common::charges(&alone, 1, case.potentials());
            for terminal in 0..2 {
                assert_eq!(
                    together.current(terminal, index).to_bits(),
                    out.current(terminal, 0).to_bits(),
                    "{lanes} lanes, lane {index} ({case:?}): current into terminal {terminal}"
                );
                assert_eq!(
                    charges.charge(terminal, index).to_bits(),
                    charge.charge(terminal, 0).to_bits(),
                    "{lanes} lanes, lane {index} ({case:?}): charge into terminal {terminal}"
                );
                for other in 0..2 {
                    assert_eq!(
                        together.conductance(terminal, other, index),
                        out.conductance(terminal, other, 0),
                        "{lanes} lanes, lane {index}: dI{terminal}/dV{other}"
                    );
                    assert_eq!(
                        charges.capacitance(terminal, other, index),
                        charge.capacitance(terminal, other, 0),
                        "{lanes} lanes, lane {index}: dQ{terminal}/dV{other}"
                    );
                }
            }
        }
    }
}

/// A charge that overflows in one lane is detectable through
/// `Charges::is_finite`, keeps its infinity, and changes no other lane;
/// the operating point of that lane is unaffected, as the graph's is,
/// while its Jacobian refuses the charge.
#[test]
fn a_non_finite_charge_in_one_lane_is_detectable_and_leaves_the_others() {
    let finite = [cases()[1].clone(), cases()[3].clone(), cases()[6].clone()];
    let cases = vec![
        finite[0].clone(),
        Case::new(1.0e308, 1.0e-9, 1.0e3, 0.0),
        finite[1].clone(),
        Case::new(1.0e308, 0.0, -1.0e3, 0.0),
        finite[2].clone(),
    ];
    let capacitor = block(&cases);
    let voltages = |lane: usize, terminal: usize| cases[lane].potentials()(lane, terminal);
    let out = common::evaluate(&capacitor, cases.len(), voltages, 0.0);
    let charges = common::charges(&capacitor, cases.len(), voltages);
    for lane in [1usize, 3] {
        assert!(!charges.is_finite(lane), "lane {lane}: c V overflows");
        assert!(
            charges.charge(0, lane).is_infinite(),
            "the infinity is kept"
        );
        assert!(charges.charge(1, lane).is_infinite());
        // The finite entries of the lane are marked, as an invalid
        // current is: the whole charge of the lane is unusable.
        assert!(charges.capacitance(0, 0, lane).is_nan());
        // The direct current does not read the charge.
        assert!(out.is_finite(lane));
    }
    assert_eq!(out.current(0, 1), 1.0e-9 * cases[1].voltage());
    assert_eq!(out.current(0, 3), 0.0);
    for (index, case) in finite.iter().enumerate() {
        let lane_index = [0usize, 2, 4][index];
        assert!(charges.is_finite(lane_index) && out.is_finite(lane_index));
        let alone = block(std::slice::from_ref(case));
        let charge = common::charges(&alone, 1, case.potentials());
        let solo = common::evaluate(&alone, 1, case.potentials(), 0.0);
        assert_eq!(charges.charge(0, lane_index), charge.charge(0, 0));
        assert_eq!(
            charges.capacitance(0, 0, lane_index),
            charge.capacitance(0, 0, 0)
        );
        assert_eq!(out.current(0, lane_index), solo.current(0, 0));
    }
    let mut model = common::model(common::CAPACITOR);
    for case in [&cases[1], &cases[3]] {
        let parameters = model
            .parameter_values(
                KELVIN,
                &common::indexed(
                    &model,
                    &[
                        ("c", Argument::from(case.c)),
                        ("leak", Argument::from(case.leak)),
                    ],
                ),
            )
            .unwrap();
        let voltage = [case.voltage()];
        let inputs = Inputs::new(&voltage, &parameters, KELVIN);
        assert!(model.operating_point(&inputs).is_ok(), "{case:?}");
        assert!(matches!(
            model.jacobian(&inputs),
            Err(capsaicin_verilog_a::diff::JacobianError::Evaluation(
                capsaicin_verilog_a::graph::EvalError::NonFiniteCharge { .. }
            ))
        ));
    }
}
