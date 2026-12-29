use crate::newton::{Block, Charges, Linearized};

use super::equations::crowding;
use super::{BjtBlock, BjtError, Environment, Instance, Model, Polarity};

const CARD: &[(&str, f64)] = &[
    ("is", 2e-16),
    ("bf", 120.0),
    ("nf", 1.02),
    ("vaf", 60.0),
    ("ikf", 4e-3),
    ("ise", 8e-15),
    ("ne", 1.6),
    ("br", 4.0),
    ("var", 18.0),
    ("ikr", 2e-3),
    ("isc", 3e-15),
    ("nc", 1.3),
    ("nkf", 0.55),
    ("rb", 250.0),
    ("rbm", 40.0),
    ("re", 2.0),
    ("rc", 25.0),
    ("iss", 5e-16),
    ("cje", 1.2e-13),
    ("cjc", 9e-14),
    ("xcjc", 0.6),
    ("cjs", 2e-13),
    ("mjs", 0.4),
    ("tf", 8e-11),
    ("xtf", 4.0),
    ("vtf", 3.0),
    ("itf", 6e-3),
    ("tr", 5e-9),
];

/// [`CARD`] with `extra` added, replacing what it names.
fn card(polarity: Polarity, extra: &[(&str, f64)]) -> Model {
    let kept = CARD
        .iter()
        .filter(|(name, _)| extra.iter().all(|(e, _)| e != name));
    Model::new(polarity, kept.chain(extra).copied()).unwrap()
}

fn block(cards: &[(&Model, Instance)]) -> BjtBlock {
    let lanes: Vec<_> = cards.iter().map(|(m, i)| (*m, i)).collect();
    BjtBlock::new(&lanes, Environment::default()).unwrap()
}

/// Collector, base, emitter, substrate and the internal nodes of an `npn` in
/// forward-active, saturation, reverse and cutoff, with every junction
/// voltage away from the points where a law changes.
const BIASES: [(&str, [f64; 7]); 4] = [
    ("forward", [2.1, 0.79, 0.0, -1.0, 2.0, 0.75, 0.004]),
    ("saturation", [0.06, 0.83, 0.0, -0.5, 0.08, 0.78, 0.006]),
    ("reverse", [-0.02, 0.77, 0.69, -0.8, 0.01, 0.74, 0.68]),
    ("cutoff", [3.0, -0.6, 0.0, -1.0, 2.999, -0.599, 0.001]),
];

/// Every conductance and capacitance is the slope of its current and charge.
#[test]
fn the_derivatives_match_finite_differences() {
    const STEP: f64 = 1e-7;
    for polarity in [Polarity::Npn, Polarity::Pnp] {
        for subs in [1.0, -1.0] {
            // `rbb` by the base charge, and by the base current.
            for irb in [0.0, 2e-4] {
                let model = card(polarity, &[("subs", subs), ("irb", irb)]);
                let block = block(&[(&model, Instance::default())]);
                let turn = if polarity == Polarity::Npn { 1.0 } else { -1.0 };
                for (region, bias) in BIASES {
                    let v = bias.map(|v| turn * v);
                    let at = |v: &[f64]| {
                        let mut out = Linearized::new(7, 1);
                        let mut charge = Charges::new(7, 1);
                        block.evaluate(v, 1e-12, &mut out);
                        block.evaluate_charge(v, &mut charge);
                        (out, charge)
                    };
                    let (out, charge) = at(&v);
                    for column in 0..7 {
                        let (mut up, mut down) = (v, v);
                        up[column] += STEP;
                        down[column] -= STEP;
                        let (up, down) = (at(&up), at(&down));
                        for row in 0..7 {
                            let close = |analytic: f64, numeric: f64, value: f64, what: &str| {
                                // The second term is the round-off of the
                                // difference.
                                let limit =
                                    2e-6 * analytic.abs() + 1e-15 * value.abs() / STEP + 1e-20;
                                assert!(
                                    (analytic - numeric).abs() <= limit,
                                    "{polarity:?} subs {subs} irb {irb} {region} {what} \
                                     ({row}, {column}): {analytic:e} against {numeric:e}"
                                );
                            };
                            close(
                                out.conductance(row, column, 0),
                                (up.0.current(row, 0) - down.0.current(row, 0)) / (2.0 * STEP),
                                out.current(row, 0),
                                "conductance",
                            );
                            close(
                                charge.capacitance(row, column, 0),
                                (up.1.charge(row, 0) - down.1.charge(row, 0)) / (2.0 * STEP),
                                charge.charge(row, 0),
                                "capacitance",
                            );
                        }
                    }
                }
            }
        }
    }
}

/// The reverse branch of the junctions and the forward branch of the
/// depletion capacitance, both polarities of each.
#[test]
fn the_derivatives_match_far_from_zero_bias() {
    let model = card(Polarity::Npn, &[("irb", 2e-4)]);
    let block = block(&[(&model, Instance::default())]);
    let v = [-4.0, -5.0, 0.3, 1.0, -3.9, -4.9, 0.2];
    let mut out = Linearized::new(7, 1);
    block.evaluate(&v, 0.0, &mut out);
    for column in 0..7 {
        let (mut up, mut down) = (v, v);
        up[column] += 1e-6;
        down[column] -= 1e-6;
        let (mut above, mut below) = (Linearized::new(7, 1), Linearized::new(7, 1));
        block.evaluate(&up, 0.0, &mut above);
        block.evaluate(&down, 0.0, &mut below);
        for row in 0..7 {
            let numeric = (above.current(row, 0) - below.current(row, 0)) / 2e-6;
            let analytic = out.conductance(row, column, 0);
            let limit = 1e-5 * analytic.abs() + 1e-9 * out.current(row, 0).abs() + 1e-18;
            assert!(
                (analytic - numeric).abs() <= limit,
                "({row}, {column}): {analytic:e} against {numeric:e}"
            );
        }
    }
}

#[test]
fn the_base_crowding_factor_runs_from_one_to_zero_without_a_step() {
    assert!((crowding(0.0).0 - 1.0).abs() < 1e-8);
    assert_eq!(crowding(0.0).1, 0.0);
    assert!(crowding(1e8).0 < 1e-3);
    // Across the switch from the series to the closed form, at z = 0.05.
    let mut last = crowding(2e-4);
    let mut x = 2e-4;
    while x < 4e-4 {
        x += 1e-6;
        let next = crowding(x);
        let predicted = last.0 + 0.5 * (last.1 + next.1) * 1e-6;
        assert!((next.0 - predicted).abs() < 1e-9, "at {x:e}");
        last = next;
    }
    for x in [1e-6, 1e-2, 0.3, 7.0, 1e3] {
        let h = 1e-6 * x;
        let numeric = (crowding(x + h).0 - crowding(x - h).0) / (2.0 * h);
        let analytic = crowding(x).1;
        assert!((analytic - numeric).abs() <= 1e-4 * analytic.abs(), "{x:e}");
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

/// `m = N` is `N` devices in parallel, for every current, conductance, charge
/// and capacitance, `gmin` included.
#[test]
fn a_multiplier_is_that_many_devices_in_parallel() {
    let model = card(Polarity::Npn, &[("irb", 2e-4)]);
    let one = block(&[(&model, Instance::default())]);
    let three = block(&[(&model, Instance::new([("m", 3.0)]).unwrap())]);
    for (region, v) in BIASES {
        // The internal nodes carry the same voltages: each resistance is a
        // third and its current three times.
        let (mut a, mut b) = (Linearized::new(7, 1), Linearized::new(7, 1));
        one.evaluate(&v, 1e-9, &mut a);
        three.evaluate(&v, 1e-9, &mut b);
        let (mut p, mut q) = (Charges::new(7, 1), Charges::new(7, 1));
        one.evaluate_charge(&v, &mut p);
        three.evaluate_charge(&v, &mut q);
        for row in 0..7 {
            assert!(
                close(3.0 * a.current(row, 0), b.current(row, 0)),
                "{region}"
            );
            assert!(close(3.0 * p.charge(row, 0), q.charge(row, 0)), "{region}");
            for col in 0..7 {
                let g = (3.0 * a.conductance(row, col, 0), b.conductance(row, col, 0));
                assert!(close(g.0, g.1), "{region} g ({row}, {col}): {g:?}");
                let c = (3.0 * p.capacitance(row, col, 0), q.capacitance(row, col, 0));
                assert!(close(c.0, c.1), "{region} c ({row}, {col}): {c:?}");
            }
        }
    }
}

/// A lane's results do not depend on where in the block it is.
#[test]
fn lane_order_does_not_change_a_result() {
    let plain = card(Polarity::Pnp, &[]);
    let crowded = card(Polarity::Pnp, &[("irb", 2e-4), ("rc", 0.0)]);
    let lanes = [
        (&plain, Instance::default()),
        (&crowded, Instance::new([("area", 4.0)]).unwrap()),
        (&plain, Instance::new([("temp", 85.0)]).unwrap()),
    ];
    let order = [2, 0, 1];
    let forward = block(&lanes);
    let permuted = block(&order.map(|k| lanes[k].clone()));
    let voltages = |lane_bias: [usize; 3]| {
        let mut v = [0.0; 21];
        for (lane, &k) in lane_bias.iter().enumerate() {
            for terminal in 0..7 {
                v[terminal * 3 + lane] = -BIASES[k].1[terminal];
            }
        }
        v
    };
    let (mut a, mut b) = (Linearized::new(7, 3), Linearized::new(7, 3));
    forward.evaluate(&voltages([0, 1, 2]), 1e-12, &mut a);
    permuted.evaluate(&voltages(order), 1e-12, &mut b);
    let (mut p, mut q) = (Charges::new(7, 3), Charges::new(7, 3));
    forward.evaluate_charge(&voltages([0, 1, 2]), &mut p);
    permuted.evaluate_charge(&voltages(order), &mut q);
    for (lane, &k) in order.iter().enumerate() {
        assert_eq!(permuted.shorts(lane), forward.shorts(k));
        for row in 0..7 {
            assert_eq!(b.current(row, lane), a.current(row, k));
            assert_eq!(q.charge(row, lane), p.charge(row, k));
            for col in 0..7 {
                assert_eq!(b.conductance(row, col, lane), a.conductance(row, col, k));
                assert_eq!(q.capacitance(row, col, lane), p.capacitance(row, col, k));
            }
        }
    }
}

#[test]
fn what_the_model_does_not_implement_is_refused_by_name() {
    let npn = |name, value| Model::new(Polarity::Npn, [(name, value)]);
    for name in ["rco", "vo", "qco", "xti2", "vbe_max", "off"] {
        assert_eq!(
            npn(name, 1.0),
            Err(BjtError::UnsupportedParameter(name.into()))
        );
    }
    for (name, value) in [
        ("ptf", -1.0),
        ("ibe", 1e-16),
        ("ibc", 1e-16),
        ("tlev", 1.0),
        ("tlev", 3.0),
        ("tlevc", 2.0),
        ("dcap", 1.0),
        ("subs", 0.0),
        ("nkf", 0.0),
        ("xcjc", 1.5),
    ] {
        assert!(
            matches!(npn(name, value), Err(BjtError::Invalid { name: n, .. }) if n == name),
            "{name} = {value}"
        );
    }
    for level in [2.0, 4.0, 8.0, 9.0] {
        assert_eq!(npn("level", level), Err(BjtError::UnsupportedLevel(level)));
    }
    assert_eq!(
        Model::new(Polarity::Npn, [("va", 1.0), ("vaf", 2.0)]),
        Err(BjtError::DuplicateParameter("vaf"))
    );
    // What a PDK card writes at a value that changes nothing.
    for (name, value) in [
        ("ptf", 0.0),
        ("ibc", 0.0),
        ("tlev", 0.0),
        ("dcap", 2.0),
        ("kf", 6e-11),
        ("af", 1.5),
        ("level", 1.0),
    ] {
        assert!(npn(name, value).is_ok(), "{name}");
    }
}

#[test]
fn the_lanes_of_a_block_share_a_polarity_and_subs() {
    let npn = card(Polarity::Npn, &[]);
    for other in [
        card(Polarity::Pnp, &[]),
        card(Polarity::Npn, &[("subs", -1.0)]),
    ] {
        let lane = Instance::default();
        assert_eq!(
            BjtBlock::new(&[(&npn, &lane), (&other, &lane)], Environment::default()),
            Err(BjtError::Mixed)
        );
    }
}

#[test]
fn a_minimum_base_resistance_needs_a_base_resistance() {
    let model = Model::new(Polarity::Npn, [("rbm", 10.0)]).unwrap();
    let error = BjtBlock::new(&[(&model, &Instance::default())], Environment::default());
    assert!(
        matches!(&error, Err(BjtError::Lane { lane: 0, error })
            if matches!(**error, BjtError::Invalid { name: "rbm", .. })),
        "{error:?}"
    );
}

#[test]
fn excess_phase_leaves_dc_and_zero_phase_behavior_intact() {
    for polarity in [Polarity::Npn, Polarity::Pnp] {
        for invalid in [-0.1, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert!(matches!(
                Model::new(polarity, [("ptf", invalid)]),
                Err(BjtError::Invalid { name: "ptf", .. })
            ));
        }
        let make =
            |params: &[(&str, f64)]| block(&[(&card(polarity, params), Instance::default())]);
        let omitted = make(&[]);
        let zero = make(&[("ptf", 0.0)]);
        let phase = make(&[("ptf", 20.0)]);
        assert_eq!(omitted, zero);
        let mut dc = Linearized::new(7, 1);
        let mut with_phase = dc.clone();
        for (_, v) in BIASES {
            let v = v.map(|x| if polarity == Polarity::Npn { x } else { -x });
            zero.evaluate(&v, 1e-12, &mut dc);
            phase.evaluate(&v, 1e-12, &mut with_phase);
            assert_eq!(dc, with_phase);
        }
    }
}

#[test]
fn excess_phase_trials_read_only_accepted_current_and_slope() {
    use crate::transient::{ChargeHistory, Rule, Trial};

    for polarity in [Polarity::Npn, Polarity::Pnp] {
        let sign = if polarity == Polarity::Npn { 1.0 } else { -1.0 };
        let model = card(polarity, &[("ptf", 20.0)]);
        let device = block(&[(&model, Instance::default())]);
        let bias = |b| [1.0, b, 0.0, 0.0, 1.0, b, 0.0].map(|x| sign * x);
        for rule in [Rule::Trapezoidal, Rule::Gear2] {
            let mut history = ChargeHistory::new(7, 1, rule);
            let mut trial = Trial::new(7, 1);
            history.linearize(&device, 0.0, &bias(0.65), 1e-12, &mut trial);
            let initial = trial.current(4, 0);
            history.accept(&trial);
            history.linearize(&device, 5e-12, &bias(0.65), 1e-12, &mut trial);
            assert_eq!(trial.current(4, 0), initial);
            history.linearize(&device, 9e-12, &bias(0.68), 1e-12, &mut trial);
            history.accept(&trial);

            let accepted = history.clone();
            // Discard a long step. Its current and velocity would both
            // change the shorter retry.
            history.linearize(&device, 2e-10, &bias(0.75), 1e-12, &mut trial);
            history.linearize(&device, 2e-11, &bias(0.69), 1e-12, &mut trial);
            let mut fresh = Trial::new(7, 1);
            accepted.linearize(&device, 2e-11, &bias(0.69), 1e-12, &mut fresh);
            assert_eq!(trial, fresh);
            assert_eq!(history, accepted);

            // With the history fixed, the implicit tangent must predict a
            // change of each internal voltage for either polarity.
            for col in [4, 5, 6] {
                let slope = trial.conductance(4, col, 0);
                let at = |delta| {
                    let mut v = bias(0.69);
                    v[col] += delta;
                    let mut shifted = Trial::new(7, 1);
                    history.linearize(&device, 2e-11, &v, 1e-12, &mut shifted);
                    shifted.current(4, 0)
                };
                let numeric = (at(1e-7) - at(-1e-7)) / 2e-7;
                assert!((slope - numeric).abs() < 1e-10 + 1e-6 * slope.abs());
            }
        }
    }
}
