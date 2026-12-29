//! Properties of [`capsaicin::diode`] that need no oracle: allocation, lane
//! order, series resistance and multiplicity in one block, what is refused,
//! and the two places where the block leaves the oracle on purpose
//! (`docs/diode.md`).

use capsaicin::ac::AcAnalysis;
use capsaicin::diode::{DiodeBlock, DiodeError, Environment, Instance, Model};
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::limiting::breakdown_junction;
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options};
use capsaicin::transient::{Sources, Tran, TransientAnalysis, Waveform};

mod counting;
use counting::counted;

fn model(params: &[(&str, f64)]) -> Model {
    Model::new(params.iter().copied()).unwrap()
}

fn instance(params: &[(&str, f64)]) -> Instance {
    Instance::new(params.iter().copied()).unwrap()
}

fn block(lanes: &[(&Model, &Instance)]) -> DiodeBlock {
    DiodeBlock::new(lanes, Environment::default()).unwrap()
}

/// Cards that take every branch of the evaluation.
fn cards() -> Vec<(Model, Instance)> {
    vec![
        (model(&[("is", 1e-14)]), instance(&[])),
        (
            model(&[("rs", 10.0), ("cjo", 1e-12), ("tt", 1e-9), ("ikf", 1e-3)]),
            instance(&[("area", 2.0)]),
        ),
        (
            model(&[("bv", 5.0), ("jsw", 1e-14), ("cjp", 1e-12), ("ikr", 1e-3)]),
            instance(&[("pj", 3.0)]),
        ),
        (
            model(&[("level", 3.0), ("ns", 1.3), ("jsw", 1e-13), ("lm", 1e-6)]),
            instance(&[("wm", 1e-6), ("m", 4.0), ("pj", 1.0)]),
        ),
    ]
}

/// The currents, conductances, charges and capacitances of every lane, each
/// lane's junction at `volts[lane]` and its anode 10 mV above the internal
/// node.
fn evaluated(lanes: &[(Model, Instance)], volts: &[f64]) -> Vec<Vec<f64>> {
    let block = block(&lanes.iter().map(|(m, i)| (m, i)).collect::<Vec<_>>());
    let n = lanes.len();
    let mut v = vec![0.0; 3 * n];
    for (lane, &volts) in volts.iter().enumerate() {
        v[lane] = volts + 0.01;
        v[2 * n + lane] = volts;
    }
    let mut out = Linearized::new(3, n);
    let mut charges = Charges::new(3, n);
    block.evaluate(&v, 1e-12, &mut out);
    block.evaluate_charge(&v, &mut charges);
    (0..n)
        .map(|lane| {
            let mut values = Vec::new();
            for row in 0..3 {
                values.extend([out.current(row, lane), charges.charge(row, lane)]);
                for col in 0..3 {
                    values.extend([
                        out.conductance(row, col, lane),
                        charges.capacitance(row, col, lane),
                    ]);
                }
            }
            values
        })
        .collect()
}

#[test]
fn evaluating_allocates_nothing() {
    let cards = cards();
    let block = block(&cards.iter().map(|(m, i)| (m, i)).collect::<Vec<_>>());
    let n = cards.len();
    let v = vec![0.3; 3 * n];
    let mut out = Linearized::new(3, n);
    let mut charges = Charges::new(3, n);
    let ((), count) = counted(|| {
        block.evaluate(&v, 1e-12, &mut out);
        block.evaluate_charge(&v, &mut charges);
    });
    assert_eq!(count, 0, "evaluating allocated {count} times");
}

#[test]
fn lane_order_does_not_change_a_result() {
    let lanes = cards();
    let volts = [0.65, 0.7, -5.2, -1.0];
    let forward = evaluated(&lanes, &volts);
    let order = [2, 0, 3, 1];
    let shuffled: Vec<_> = order.iter().map(|&k| lanes[k].clone()).collect();
    let shuffled = evaluated(&shuffled, &order.map(|k| volts[k]));
    for (position, &k) in order.iter().enumerate() {
        assert_eq!(shuffled[position], forward[k], "lane {k}");
    }
    assert!(forward.iter().flatten().all(|v| v.is_finite()));
}

#[test]
fn conductances_and_capacitances_are_the_derivatives() {
    let lanes = cards();
    let h = 1e-7;
    for bias in [-5.3, -5.01, -4.0, -0.05, 0.3, 0.62, 0.9] {
        let at = |v: f64| evaluated(&lanes, &[v; 4]);
        let (low, mid, high) = (at(bias - h), at(bias), at(bias + h));
        for lane in 0..lanes.len() {
            // The internal node's row and column: `values[2 * 8..]` holds
            // the current, the charge and, last, the pair of its own column.
            let row = 2 * 8;
            for (value, slope) in [(row, row + 6), (row + 1, row + 7)] {
                // Both the current and the charge also move with the anode,
                // which is held 10 mV above, so difference the junction only.
                let numeric = (high[lane][value] - low[lane][value]) / (2.0 * h);
                let series = if value == row && lane == 1 { 0.2 } else { 0.0 };
                let analytic = mid[lane][slope] - series;
                assert!(
                    (numeric - analytic).abs() <= 1e-5 * analytic.abs() + 1e-9,
                    "lane {lane} at {bias}: {numeric:e} against {analytic:e}"
                );
            }
        }
    }
}

/// Solves each `(card, instance)` as its own diode behind 100 ohms from one
/// source, all in one block, and returns the diodes' anode voltages.
fn anodes(lanes: &[(Model, Instance)], copies: &[usize]) -> Vec<f64> {
    let each: Vec<(usize, &(Model, Instance))> = lanes
        .iter()
        .zip(copies)
        .enumerate()
        .flat_map(|(k, (lane, &copies))| std::iter::repeat_n((k, lane), copies))
        .collect();
    let block = block(&each.iter().map(|(_, (m, i))| (m, i)).collect::<Vec<_>>());
    let mut circuit = Circuit::new();
    circuit.voltage_source("v1", "in", "0", 3.0);
    let nodes: Vec<String> = (0..lanes.len()).map(|k| format!("a{k}")).collect();
    for (k, node) in nodes.iter().enumerate() {
        circuit.resistor(format!("r{k}"), "in", node, 100.0);
    }
    for (lane, (k, _)) in each.iter().enumerate() {
        let internal = format!("i{lane}");
        circuit.nonlinear(
            format!("d{lane}"),
            block.connections(lane, &nodes[*k], "0", &internal),
        );
    }
    let assembly = circuit.assemble().unwrap();
    let options = Options {
        reltol: 1e-10,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    let instances: Vec<usize> = (0..each.len()).collect();
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();
    nodes.iter().map(|n| op.node_voltage(n).unwrap()).collect()
}

#[test]
fn shorted_and_resistive_lanes_share_a_block() {
    let ideal = (model(&[]), instance(&[]));
    let resistive = (model(&[("rs", 20.0)]), instance(&[]));
    let together = anodes(&[ideal.clone(), resistive.clone()], &[1, 1]);
    assert!((together[0] - anodes(&[ideal], &[1])[0]).abs() < 1e-9);
    assert!((together[1] - anodes(&[resistive], &[1])[0]).abs() < 1e-9);
    assert!(together[1] > together[0] + 0.2);
}

#[test]
fn multiplicity_is_that_many_instances_in_parallel() {
    // Drawn geometry included, where the oracle applies `m` twice.
    for (card, extra) in [
        (
            model(&[("rs", 30.0), ("bv", 20.0), ("ikf", 1e-2)]),
            vec![("area", 2.0)],
        ),
        (
            model(&[("level", 3.0), ("is", 1e-2), ("jsw", 1e-9)]),
            vec![("w", 2e-6), ("l", 3e-6)],
        ),
    ] {
        let one = (card.clone(), instance(&extra));
        let mut multiple = extra.clone();
        multiple.push(("m", 3.0));
        let many = (card, instance(&multiple));
        let parallel = anodes(&[one], &[3])[0];
        let multiplied = anodes(&[many], &[1])[0];
        assert!(
            (parallel - multiplied).abs() < 1e-9,
            "{parallel} against {multiplied}"
        );
    }
}

/// The oracle's sidewall charge jumps at `fcs * php` when the sidewall's
/// potential or grading differs from the bottom's. The charge here is the
/// integral of the capacitance.
#[test]
fn the_sidewall_charge_is_continuous() {
    let card = model(&[("cjp", 2e-12), ("php", 0.6), ("mjsw", 0.3), ("fcs", 0.3)]);
    let lanes = [(card, instance(&[("pj", 1.0)]))];
    let charge = |v: f64| evaluated(&lanes, &[v])[0][2 * 8 + 1];
    let knee = 0.3 * 0.6;
    assert!((charge(knee + 1e-9) - charge(knee - 1e-9)).abs() < 1e-20);
}

#[test]
fn what_the_model_does_not_implement_is_refused() {
    let unsupported = |name: &str| DiodeError::UnsupportedParameter(name.to_owned());
    for name in [
        "vp", "rth0", "cth0", "scalm", "pta", "ptp", "fv_max", "bv_max",
    ] {
        assert_eq!(Model::new([(name, 1.0)]), Err(unsupported(name)), "{name}");
    }
    for name in ["ic", "off", "thermal"] {
        assert_eq!(Instance::new([(name, 1.0)]), Err(unsupported(name)));
    }
    for level in [0.0, 2.0, 4.0] {
        assert_eq!(
            Model::new([("level", level)]),
            Err(DiodeError::UnsupportedLevel(level))
        );
    }
    assert_eq!(
        Model::new([("cj", 1e-12), ("cjo", 1e-12)]),
        Err(DiodeError::DuplicateParameter("cjo"))
    );
    assert_eq!(
        Model::new([("lm", 1e-6)]),
        Err(DiodeError::NeedsLevel3("lm"))
    );
    for (name, value) in [
        ("is", 0.0),
        ("n", -1.0),
        ("m", 1.0),
        ("fc", 0.99),
        ("tlev", 3.0),
        ("tlevc", 2.0),
        ("vj", 0.0),
        ("rs", -1.0),
        ("eg", 0.0),
        ("xti", f64::NAN),
        ("isr", -1e-12),
        ("jtun", -1e-12),
        ("jtunsw", -1e-12),
        ("rsw", -1.0),
        ("nr", 0.0),
        ("nr", -2.0),
        ("ntun", 0.0),
        ("ntun", -30.0),
    ] {
        assert!(
            matches!(Model::new([(name, value)]), Err(DiodeError::Invalid { .. })),
            "{name} = {value}"
        );
    }
    // Non-finite values of the recombination, tunnelling, sidewall
    // resistance and noise parameters.
    for name in [
        "isr", "nr", "jtun", "jtunsw", "ntun", "xtitun", "keg", "rsw", "kf", "af",
    ] {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                matches!(Model::new([(name, value)]), Err(DiodeError::Invalid { .. })),
                "{name} = {value}"
            );
        }
    }
    // Refused for one instance: a level 3 geometry on a level 1 card, and a
    // junction potential that temperature drives below zero.
    for (card, line) in [
        (model(&[]), instance(&[("w", 1e-6)])),
        (
            model(&[("cjo", 1e-12), ("tlevc", 1.0), ("tpb", 1e-2)]),
            instance(&[("temp", 200.0)]),
        ),
    ] {
        let fine = (model(&[]), instance(&[]));
        let error = DiodeBlock::new(
            &[(&fine.0, &fine.1), (&card, &line)],
            Environment::default(),
        )
        .unwrap_err();
        assert!(matches!(error, DiodeError::Lane { lane: 1, .. }), "{error}");
    }
}

#[test]
fn the_other_names_of_a_parameter_are_accepted() {
    for (name, canonical) in [
        ("js", "is"),
        ("isw", "jsw"),
        ("vb", "bv"),
        ("vrb", "bv"),
        ("var", "bv"),
        ("ib", "ibv"),
        ("nz", "nbv"),
        ("ik", "ikf"),
        ("cj", "cjo"),
        ("cj0", "cjo"),
        ("cjsw", "cjp"),
        ("mj", "m"),
        ("pb", "vj"),
        ("vjsw", "php"),
        ("tref", "tnom"),
        ("trs1", "trs"),
        ("ctc", "cta"),
        ("tbv1", "tcv"),
        ("IS", "is"),
    ] {
        let card = model(&[(name, 0.5)]);
        assert_eq!(card.get(canonical), Some(0.5), "{name}");
    }
    assert_eq!(instance(&[("perim", 2.0)]).get("pj"), Some(2.0));
}

#[test]
fn a_breakdown_junction_is_limited_in_the_reversed_voltage() {
    let junction = (0.026, 0.6);
    // Far beyond breakdown from a point short of it: held back.
    let limited = breakdown_junction(-20.0, -4.0, junction, 5.0, junction);
    assert!(limited > -6.0 && limited < -5.0, "{limited}");
    // Without breakdown the same step is free, and so is a mild reverse one.
    assert_eq!(
        breakdown_junction(-20.0, -4.0, junction, f64::INFINITY, junction),
        -20.0
    );
    assert_eq!(breakdown_junction(-3.0, 0.0, junction, 5.0, junction), -3.0);
    // Forward, it is the junction limiter.
    let forward = breakdown_junction(5.0, 0.6, junction, 5.0, junction);
    assert!(forward < 1.0, "{forward}");
}

#[test]
fn a_hard_driven_breakdown_converges() {
    let card = model(&[("bv", 5.0)]);
    let block = block(&[(&card, &instance(&[]))]);
    for volts in [-100.0, 100.0] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "in", "0", volts)
            .resistor("r1", "in", "a", 10.0)
            .nonlinear("d1", block.connections(0, "a", "0", "x"));
        let assembly = circuit.assemble().unwrap();
        let mut op = OperatingPoint::new(&assembly, &Options::default());
        op.block(&block, &[0]).unwrap();
        op.solve().unwrap();
        let v = op.node_voltage("a").unwrap();
        assert!(v.abs() < 7.0, "{v}");
    }
}

/// Cards that take the recombination, tunnelling and sidewall resistance
/// branches, at both levels, with and without `rs`.
fn added_cards() -> Vec<(Model, Instance)> {
    let added = [
        ("isr", 1e-11),
        ("vj", 0.8),
        ("jtun", 1e-9),
        ("jtunsw", 1e-9),
        ("ntun", 12.0),
        ("jsw", 1e-14),
        ("ns", 1.2),
        ("tt", 1e-9),
        ("cjo", 1e-12),
        ("cjp", 2e-12),
    ];
    let card = |extra: &[(&str, f64)]| model(&[&added[..], extra].concat());
    let line = |m: f64| instance(&[("area", 2.0), ("pj", 3.0), ("m", m)]);
    vec![
        (card(&[("ikf", 1e-6), ("ikr", 1e-8)]), line(1.0)),
        (card(&[("rsw", 300.0), ("ikp", 1e-6)]), line(1.0)),
        (
            card(&[("level", 3.0), ("rsw", 300.0), ("rs", 40.0)]),
            line(2.0),
        ),
        (card(&[("level", 3.0), ("rs", 40.0)]), line(1.0)),
    ]
}

/// The junction rows of the block's own stamp against central differences of
/// its currents and charges, each junction driven alone.
#[test]
fn the_added_terms_stamp_their_derivatives() {
    let lanes = added_cards();
    let block = block(&lanes.iter().map(|(m, i)| (m, i)).collect::<Vec<_>>());
    let n = lanes.len();
    assert_eq!(block.terminals(), 4);
    let h = 1e-6;
    // Forward, near zero and reverse, away from the region boundaries.
    for bias in [-5.0, -1.0, -0.04, -0.002, 0.002, 0.04, 0.3, 0.6] {
        // The bottom junction is terminal 2 and the sidewall's terminal 3.
        for moved in [2, 3] {
            let at = |step: f64| {
                let mut v = vec![0.0; 4 * n];
                for lane in 0..n {
                    for terminal in [0, 2, 3] {
                        v[terminal * n + lane] = bias;
                    }
                    v[moved * n + lane] += step;
                }
                let mut out = Linearized::new(4, n);
                let mut charges = Charges::new(4, n);
                block.evaluate(&v, 0.0, &mut out);
                block.evaluate_charge(&v, &mut charges);
                (out, charges)
            };
            let (low, mid, high) = (at(-h), at(0.0), at(h));
            for lane in 0..n {
                // A lane with no sidewall node has its sidewall on the
                // bottom junction and nothing to move here.
                for row in 0..4 {
                    let checks = [
                        (
                            (high.0.current(row, lane) - low.0.current(row, lane)) / (2.0 * h),
                            mid.0.conductance(row, moved, lane),
                        ),
                        (
                            (high.1.charge(row, lane) - low.1.charge(row, lane)) / (2.0 * h),
                            mid.1.capacitance(row, moved, lane),
                        ),
                    ];
                    for (numeric, analytic) in checks {
                        assert!(
                            (numeric - analytic).abs() <= 1e-5 * analytic.abs() + 1e-12,
                            "lane {lane} at {bias}, row {row} by {moved}: \
                             {numeric:e} against {analytic:e}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn only_a_resistive_sidewall_adds_a_node() {
    let base = [("is", 1e-14), ("jsw", 2e-14), ("ns", 1.2)];
    let with = |extra: &[(&str, f64)]| model(&[&base[..], extra].concat());
    let line = instance(&[("pj", 2.0)]);
    // Without `rsw` above zero, or without `ns` or a perimeter for it to act
    // on, the block keeps its three terminals.
    for (card, line) in [
        (with(&[]), line.clone()),
        (with(&[("rsw", 0.0)]), line.clone()),
        (with(&[("rsw", 10.0)]), instance(&[])),
        (
            model(&[("is", 1e-14), ("jsw", 2e-14), ("rsw", 10.0)]),
            line.clone(),
        ),
    ] {
        let block = block(&[(&card, &line)]);
        assert_eq!(block.terminals(), 3, "{card:?}");
        assert_eq!(block.connections(0, "a", "0", "x"), ["a", "0", "a"]);
    }
    // Mixed in one block, the lane without it shorts both internal nodes and
    // solves as it does alone.
    let plain = (with(&[]), line.clone());
    let split = (with(&[("rsw", 50.0)]), line.clone());
    let series = (with(&[("rsw", 50.0), ("rs", 20.0)]), line.clone());
    let lanes = [plain.clone(), split.clone(), series.clone()];
    let mixed = block(&lanes.iter().map(|(m, i)| (m, i)).collect::<Vec<_>>());
    assert_eq!(mixed.connections(0, "a", "0", "x"), ["a", "0", "a", "a"]);
    assert_eq!(
        mixed.connections(1, "a", "0", "x"),
        ["a", "0", "a", "x#sidewall"]
    );
    assert_eq!(
        mixed.connections(2, "a", "0", "x"),
        ["a", "0", "x", "x#sidewall"]
    );
    let together = anodes(&lanes, &[1, 1, 1]);
    for (lane, voltage) in [plain, split, series].into_iter().zip(&together) {
        let alone = anodes(&[lane], &[1])[0];
        assert!((voltage - alone).abs() < 1e-9, "{voltage} against {alone}");
    }
    assert!(together[1] > together[0] && together[2] > together[1]);
}

/// The source current of `card` at the operating point, its admittance at
/// 1 MHz and its current through a switching transient.
fn response(card: &Model) -> Vec<f64> {
    let line = instance(&[]);
    let block = block(&[(card, &line)]);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.6, Ac::ONE)
        .resistor("r1", "in", "a", 100.0)
        .nonlinear("d1", block.connections(0, "a", "0", "x"));
    let assembly = circuit.assemble().unwrap();
    let instances = [assembly.nonlinear.find("d1").unwrap()];
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();
    let mut values = vec![op.branch_current("v1").unwrap()];
    let ac = AcAnalysis::around(&op).unwrap().sweep(&[1e6]).unwrap();
    let current = ac.signal("i(v1)").unwrap()[0];
    values.extend([current.re, current.im]);

    let tran = Tran::new(1e-9, 1e-7);
    let pulse = Waveform::pulse(
        -1.0,
        1.0,
        Some(1e-8),
        Some(1e-9),
        Some(1e-9),
        Some(3e-8),
        None,
        tran.tstep,
        tran.tstop,
    )
    .unwrap();
    let sources = Sources::new(vec![("v1".to_owned(), pulse)]);
    let placed: [(&dyn Block, &[usize]); 1] = [(&block, &instances)];
    let run =
        TransientAnalysis::with_blocks(&assembly, tran, &sources, &Default::default(), &placed)
            .unwrap()
            .run()
            .unwrap();
    values.extend_from_slice(run.times());
    values.extend(run.signal("i(v1)").unwrap());
    values
}

#[test]
fn flicker_noise_parameters_change_no_result() {
    let base = [("is", 1e-14), ("cjo", 2e-12), ("tt", 5e-9), ("rs", 5.0)];
    let without = response(&model(&base));
    let with = response(&model(&[&base[..], &[("kf", 1e-12), ("af", 1.7)]].concat()));
    assert!(without.len() > 100);
    assert_eq!(without, with);
}
