//! The block that `tools/oracle/psp-device` writes from the pinned PSP
//! source, held to the oracle's deck and to itself. The command compiles this
//! file beside that block, in a crate outside the repository, because the
//! block is derived from the source and is never committed
//! ([`docs/verilog-a.md`], "The PSP block").
//!
//! The deck is `tools/oracle/decks/psp103.sp.in`: three n-channel devices on
//! one card that sets no model parameter, `W = 1u` and `L = 0.13u` each, at
//! the oracle's nominal temperature of 27 °C, with the gate swept from 0 V
//! to 1.2 V in five points. `Nlin` sits at `vds = 0.1 V` and `vbs = 0 V`,
//! `Nsat` at `vds = 1.2 V` and `vbs = 0 V`, and `Nbody` at `vds = 1.2 V`
//! and `vbs = -0.6 V`. Each drain is fed through its own source, so `i(vd*)`
//! is minus the drain current of that device, and
//! `tools/oracle/expected/psp103.txt` holds what the oracle printed, with
//! the tolerance and the floor its currents are checked within. The circuit
//! here is solved to `reltol` 1e-12, far below them.
//!
//! # Conventions
//!
//! - **gmin.** The deck runs at the oracle's default `gmin` of 1e-12 S. The
//!   model places it itself: `$simparam("gmin", 0.0)` feeds conductances
//!   inside the device, and the oracle's compiled model receives `gmin` that
//!   way and no other, since a compiled model's branches are the model's
//!   own. So the block's `simparams` carry `gmin` and the circuit's own gmin
//!   is zero: the model's conductance and nothing else is added, and the
//!   currents are the oracle's within the expected file's tolerance.
//! - **`$vt` constants.** The oracle's compiled model agrees with `$vt` from
//!   the CODATA 2014 `k` and `q`, as its built-in diode does, so the block
//!   carries `Constants::CODATA_2014`.
//!
//! # What the oracle cannot check
//!
//! The deck prints three currents at an operating point, so four more checks
//! hold the block to itself:
//!
//! - The currents, and the charges, of every terminal of the device sum to
//!   zero, to `SUM_RELTOL` of the sum of their magnitudes: the device
//!   neither creates nor destroys charge, whatever its internal nodes do.
//! - Every conductance and every capacitance the block writes agrees with a
//!   central finite difference of its current or charge in the perturbed
//!   terminal's voltage, to `DIFFERENCE_RELTOL` of the largest conductance
//!   or capacitance of the point, with a step of `DIFFERENCE_STEP` volts:
//!   the emitter's derivative against its own value.
//! - A lane of a block equals the same instance evaluated alone, to the bit:
//!   six instances that differ in geometry, multiplier and temperature, at
//!   six biases. The largest difference is printed.
//! - The deck solves to the same currents and terminal voltages whether its
//!   three devices are one block or three.
//!
//! The largest difference of each comparison is printed, for the record in
//! [`docs/verilog-a.md`].
//!
//! [`docs/verilog-a.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md

use std::path::PathBuf;

use capsaicin::mna::{Assembly, Circuit, NO_SLOT};
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options};
use capsaicin_verilog_a::graph::Simparam;
use capsaicin_verilog_a_devices::{Argument, Constants};
use psp_device::psp103va::{PSP103VAInstance, PSP103VA};

/// The gate voltages of the deck's sweep, `.dc vga 0 1.2 0.3`.
const GATE: [f64; 5] = [0.0, 0.3, 0.6, 0.9, 1.2];

/// The oracle's `gmin`, in siemens, which its deck leaves at the default.
const GMIN: f64 = 1e-12;

/// The oracle's nominal temperature, 27 °C, which its deck leaves at the
/// default.
const KELVIN: f64 = 300.15;

/// The `$vt` constants of the oracle's compiled model.
const CONSTANTS: Constants = Constants::CODATA_2014;

/// How far the sum of the terminal currents or charges may be from zero, as
/// a fraction of the sum of their magnitudes.
const SUM_RELTOL: f64 = 1e-12;

/// The step of the finite differences, in volts, and how far a conductance
/// or capacitance may be from one, as a fraction of the largest of its kind
/// at the point. Measured on 2026-12-28: the conductances are within 6.7e-11
/// and the capacitances within 9.0e-10, the roundoff of the step, so the
/// tolerance leaves two orders of magnitude.
const DIFFERENCE_STEP: f64 = 1e-6;
const DIFFERENCE_RELTOL: f64 = 1e-7;

/// The three devices of the deck: the instance, the node its drain reads,
/// the source feeding that drain, whose current the oracle prints, and the
/// node its body reads.
const DEVICES: [(&str, &str, &str, &str); 3] = [
    ("Nlin", "da", "vda", "b1"),
    ("Nsat", "ds", "vds", "b1"),
    ("Nbody", "db", "vdb", "b2"),
];

fn repo_file(relative: &str) -> PathBuf {
    PathBuf::from(env!("CAPSAICIN_PSP_REPO")).join(relative)
}

/// One current the oracle printed: the vector, its index and the value.
struct Expected {
    vector: String,
    index: usize,
    current: f64,
}

/// The expected file's currents, after its tolerance and floor are found to
/// be the committed ones.
fn expected() -> Vec<Expected> {
    let text = std::fs::read_to_string(repo_file("tools/oracle/expected/psp103.txt"))
        .unwrap_or_else(|error| panic!("tools/oracle/expected/psp103.txt: {error}"));
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap_or_else(|| panic!("no {key} line in the expected file"))
            .trim()
            .to_owned()
    };
    assert_eq!(field("reltol"), "1e-9", "the expected file's tolerance");
    assert_eq!(field("floor"), "1e-12", "the expected file's floor");
    text.lines()
        .filter(|line| line.starts_with("i("))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "{line}");
            Expected {
                vector: fields[0].to_owned(),
                index: fields[1].parse().unwrap(),
                current: fields[2].parse().unwrap(),
            }
        })
        .collect()
}

/// The absolute allowance, in amperes, of the comparison that places the
/// circuit's own gmin, for the term of the order of `gmin * V` that the
/// oracle's model does not have.
const GMIN_ALLOWANCE: f64 = 1e-11;

/// The oracle's rule, as `compare` of `tools/oracle/test-osdi.sh` applies
/// it, as the share of the tolerance a current takes: nothing when both
/// magnitudes are below `floor`, else the difference over
/// `reltol * |want|`. The current passes when the share is at most one.
fn oracle_share(got: f64, want: f64, reltol: f64, floor: f64) -> f64 {
    let difference = (got - want).abs();
    if (got.abs() < floor && want.abs() < floor) || difference == 0.0 {
        0.0
    } else {
        difference / (reltol * want.abs())
    }
}

/// An instance of the deck's card at `kelvin`: `W = 1u`, `L = 0.13u` and
/// every other parameter at its default.
fn deck_instance(kelvin: f64) -> PSP103VAInstance {
    PSP103VAInstance::bind(
        kelvin,
        &[("W", Argument::from(1e-6)), ("L", Argument::from(0.13e-6))],
    )
    .unwrap()
}

/// The block of `instances` with the oracle's constants, carrying `gmin` as
/// its simulation parameter when `simparams` is true.
fn block(instances: &[PSP103VAInstance], simparams: bool) -> PSP103VA {
    let mut block = PSP103VA::from_instances(instances).unwrap();
    block.constants = CONSTANTS;
    if simparams {
        block.simparams = vec![Simparam {
            name: "gmin".to_owned(),
            value: GMIN,
        }];
    }
    block
}

/// The block of the deck's three instances.
fn deck_block(simparams: bool) -> PSP103VA {
    block(
        &[
            deck_instance(KELVIN),
            deck_instance(KELVIN),
            deck_instance(KELVIN),
        ],
        simparams,
    )
}

/// For each terminal of a lane of one `instance`, the least terminal of the
/// group the instance's shorts join it to.
fn groups(instance: &PSP103VAInstance) -> Vec<usize> {
    let block = block(std::slice::from_ref(instance), false);
    let terminals = block.terminals();
    assert_eq!(block.ports(), 4);
    let mut parent: Vec<usize> = (0..terminals).collect();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    for &(a, b) in block.shorts(0) {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra < rb {
            parent[rb] = ra;
        } else {
            parent[ra] = rb;
        }
    }
    (0..terminals).map(|t| root(&mut parent, t)).collect()
}

/// The circuit node of each terminal of `instance` bound to `ports`, in the
/// block's order: the four ports as the deck names them, then, for each
/// group of internal terminals a short joins, a node of its own named for
/// the instance. The layout is read from the block, so the test does not
/// depend on the terminal order the emitter chooses.
fn nodes(instance: &PSP103VAInstance, name: &str, ports: [&str; 4]) -> Vec<String> {
    let groups = groups(instance);
    let terminals = groups.len();
    let mut nodes = vec![String::new(); terminals];
    nodes[..4]
        .iter_mut()
        .zip(ports)
        .for_each(|(node, port)| *node = port.to_owned());
    for terminal in 4..terminals {
        let group = groups[terminal];
        if nodes[group].is_empty() {
            nodes[group] = format!("{name}.{}", PSP103VA::TERMINAL_NAMES[group]);
        }
        nodes[terminal] = nodes[group].clone();
    }
    nodes
}

/// The deck's circuit at `gate`, with its three devices as the lanes of one
/// block or as three blocks of one, carrying `gmin` as a simulation
/// parameter when `simparams` is true.
struct Deck {
    assembly: Assembly,
    blocks: Vec<PSP103VA>,
    /// For each block, the assembly indices of the instances it takes.
    instances: Vec<Vec<usize>>,
}

fn deck(gate: f64, together: bool, simparams: bool) -> Deck {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vga", "ga", "0", gate)
        .voltage_source("vda", "da", "0", 0.1)
        .voltage_source("vds", "ds", "0", 1.2)
        .voltage_source("vdb", "db", "0", 1.2)
        .voltage_source("vb1", "b1", "0", 0.0)
        .voltage_source("vb2", "b2", "0", -0.6);
    for (name, drain, _, body) in DEVICES {
        circuit.nonlinear(
            name,
            nodes(&deck_instance(KELVIN), name, [drain, "ga", "0", body]),
        );
    }
    let assembly = circuit.assemble().unwrap();
    let found: Vec<usize> = DEVICES
        .iter()
        .map(|(name, _, _, _)| assembly.nonlinear.find(name).unwrap())
        .collect();
    let (blocks, instances) = if together {
        (vec![deck_block(simparams)], vec![found.clone()])
    } else {
        (
            DEVICES
                .iter()
                .map(|_| block(&[deck_instance(KELVIN)], simparams))
                .collect(),
            found.iter().map(|&i| vec![i]).collect(),
        )
    };
    Deck {
        assembly,
        blocks,
        instances,
    }
}

/// The options of a solve: the oracle's defaults with every tolerance
/// tightened to 1e-12, and the circuit's own `gmin`, which is zero when the
/// block carries it. The stepping aids of the default stay as a fallback.
fn options(gmin: f64) -> Options {
    Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-18,
        gmin,
        ..Options::default()
    }
}

/// One solved point of the sweep: the gate voltage, the three printed
/// currents, and the voltages of every terminal of every device in the
/// `[terminal][device]` layout.
struct Point {
    gate: f64,
    currents: [f64; 3],
    voltages: Vec<f64>,
}

/// Solves the deck at `gate` from the initial guess, and reads the three
/// currents and the terminal voltages back.
fn solve(deck: Deck, gate: f64, gmin: f64) -> Point {
    let Deck {
        assembly,
        blocks,
        instances,
    } = deck;
    let mut op = OperatingPoint::new(&assembly, &options(gmin));
    for (block, instances) in blocks.iter().zip(&instances) {
        op.block(block, instances).unwrap();
    }
    let converged = op
        .solve()
        .unwrap_or_else(|error| panic!("vga = {gate} V: {error}"));
    println!(
        "vga = {gate} V: {} in {} iterations",
        converged.path, converged.iterations
    );
    let currents = DEVICES.map(|(_, _, source, _)| {
        op.branch_current(source)
            .unwrap_or_else(|| panic!("no branch {source}"))
    });
    let x = op.solution();
    let terminals = PSP103VA::TERMINALS;
    let mut voltages = vec![0.0; terminals * DEVICES.len()];
    for (lane, (name, _, _, _)) in DEVICES.iter().enumerate() {
        let instance = assembly.nonlinear.find(name).unwrap();
        for (terminal, &unknown) in assembly.nonlinear.terminals(instance).iter().enumerate() {
            voltages[terminal * DEVICES.len() + lane] = match unknown {
                NO_SLOT => 0.0,
                unknown => x[unknown as usize],
            };
        }
    }
    Point {
        gate,
        currents,
        voltages,
    }
}

/// The solved sweep with the circuit's own `gmin`, the block carrying it as
/// a simulation parameter when `simparams` is true.
fn sweep(together: bool, gmin: f64, simparams: bool) -> Vec<Point> {
    GATE.iter()
        .map(|&gate| solve(deck(gate, together, simparams), gate, gmin))
        .collect()
}

/// Holds every current of `points` to the expected file, with `share` giving
/// the part of the tolerance that a current `got` takes against `want` under
/// the file's `reltol` and floor, and gives the largest share.
fn compare(points: &[Point], share: impl Fn(f64, f64, f64, f64) -> f64) -> f64 {
    let (reltol, floor) = (1e-9, 1e-12);
    let expected = expected();
    assert_eq!(expected.len(), 15, "three vectors of five points");
    let mut worst = (0.0, String::from("none"));
    for point in points {
        for (k, (_, _, source, _)) in DEVICES.iter().enumerate() {
            let want = expected
                .iter()
                .find(|entry| {
                    entry.vector == format!("i({source})") && GATE[entry.index] == point.gate
                })
                .unwrap_or_else(|| panic!("no i({source}) at vga = {} V", point.gate));
            let got = point.currents[k];
            let share = share(got, want.current, reltol, floor);
            assert!(
                share <= 1.0,
                "i({source}) at vga = {} V: {got:e} here, {:e} in the oracle, {share:e} of the tolerance",
                point.gate,
                want.current
            );
            if share > worst.0 {
                worst = (
                    share,
                    format!(
                        "i({source}) at vga = {} V: {got:e} against {:e}, {share:e} of the tolerance",
                        point.gate, want.current
                    ),
                );
            }
        }
    }
    println!(
        "the oracle's currents: 15 checked, the largest difference {}",
        worst.1
    );
    worst.0
}

#[test]
fn the_deck_states_the_circuit_built_here() {
    let text = std::fs::read_to_string(repo_file("tools/oracle/decks/psp103.sp.in"))
        .unwrap_or_else(|error| panic!("tools/oracle/decks/psp103.sp.in: {error}"));
    for line in [
        "vga ga 0 0",
        "vda da 0 0.1",
        "vds ds 0 1.2",
        "vdb db 0 1.2",
        "vb1 b1 0 0",
        "vb2 b2 0 -0.6",
        "Nlin da ga 0 b1 nch w=1u l=0.13u",
        "Nsat ds ga 0 b1 nch w=1u l=0.13u",
        "Nbody db ga 0 b2 nch w=1u l=0.13u",
        ".model nch psp103va",
        ".dc vga 0 1.2 0.3",
    ] {
        assert!(
            text.lines().any(|l| l == line),
            "the deck no longer holds the line {line:?}"
        );
    }
}

#[test]
fn the_oracle_currents_are_met() {
    compare(&sweep(true, 0.0, true), oracle_share);
}

/// The comparison refuses a current that is off by a tenth at the smallest
/// expected current, a few picoamperes, above the file's floor.
#[test]
#[should_panic(expected = "i(vdb) at vga = 0 V")]
fn a_current_off_by_a_tenth_is_refused() {
    let mut points = sweep(true, 0.0, true);
    points[0].currents[2] *= 1.1;
    compare(&points, oracle_share);
}

/// The circuit's own gmin, which the block places as `Block::evaluate`
/// promises while the model's own stays at its fallback of zero, meets
/// branches the oracle's compiled model does not: the currents differ from
/// the oracle's by a term of the order of `gmin * V`. They are held to the
/// expected file's relative tolerance plus `GMIN_ALLOWANCE`, an absolute
/// allowance above that term and not the oracle's rule: a difference in the
/// model itself fails only where it exceeds the allowance.
#[test]
fn the_placed_gmin_meets_the_oracle_within_its_term() {
    compare(&sweep(true, GMIN, false), |got, want, reltol, _| {
        (got - want).abs() / (reltol * want.abs() + GMIN_ALLOWANCE)
    });
}

#[test]
fn the_deck_solves_the_same_with_one_block_and_with_three() {
    for gate in GATE {
        let one = solve(deck(gate, true, true), gate, 0.0);
        let three = solve(deck(gate, false, true), gate, 0.0);
        assert_eq!(one.currents, three.currents, "vga = {gate} V");
        assert_eq!(one.voltages, three.voltages, "vga = {gate} V");
    }
    println!("one block and three: the currents and the terminal voltages are equal");
}

/// The block of the deck's three instances evaluated at the solved point
/// `point`, its currents and conductances in the first, its charges and
/// capacitances in the second.
fn at(point: &Point) -> (Linearized, Charges) {
    let block = deck_block(true);
    let terminals = block.terminals();
    let mut out = Linearized::new(terminals, DEVICES.len());
    block.evaluate(&point.voltages, 0.0, &mut out);
    let mut charges = Charges::new(terminals, DEVICES.len());
    block.evaluate_charge(&point.voltages, &mut charges);
    for lane in 0..DEVICES.len() {
        assert!(
            out.is_finite(lane) && charges.is_finite(lane),
            "vga = {} V, device {lane}",
            point.gate
        );
    }
    (out, charges)
}

/// The sum of `read` over every terminal, and the sum of its magnitudes.
fn sum(read: impl Fn(usize) -> f64, terminals: usize) -> (f64, f64) {
    let mut total = 0.0;
    let mut magnitude = 0.0;
    for terminal in 0..terminals {
        let value = read(terminal);
        total += value;
        magnitude += value.abs();
    }
    (total, magnitude)
}

#[test]
fn currents_and_charges_sum_to_zero_over_the_terminals() {
    let terminals = PSP103VA::TERMINALS;
    let mut worst = [0.0_f64; 2];
    for point in sweep(true, 0.0, true) {
        let (out, charges) = at(&point);
        for lane in 0..DEVICES.len() {
            let (current, current_magnitude) = sum(|t| out.current(t, lane), terminals);
            let (charge, charge_magnitude) = sum(|t| charges.charge(t, lane), terminals);
            assert!(
                current.abs() <= SUM_RELTOL * current_magnitude,
                "vga = {} V, device {lane}: the terminal currents sum to {current:e}, {:.3} of their magnitude",
                point.gate,
                current.abs() / current_magnitude
            );
            assert!(
                charge.abs() <= SUM_RELTOL * charge_magnitude,
                "vga = {} V, device {lane}: the terminal charges sum to {charge:e}, {:.3} of their magnitude",
                point.gate,
                charge.abs() / charge_magnitude
            );
            worst[0] = worst[0].max(current.abs() / current_magnitude);
            worst[1] = worst[1].max(charge.abs() / charge_magnitude);
        }
    }
    println!(
        "the terminal currents and charges sum to zero: the largest sums are {:e} and {:e} of the magnitudes",
        worst[0], worst[1]
    );
}

#[test]
fn conductances_and_capacitances_are_finite_differences() {
    let terminals = PSP103VA::TERMINALS;
    let lanes = DEVICES.len();
    let mut worst = [0.0_f64; 2];
    let mut worst_at: [String; 2] = std::array::from_fn(|_| String::new());
    for point in sweep(true, 0.0, true) {
        let block = deck_block(true);
        let (out, charges) = at(&point);
        let moved = |step: f64, j: usize, lane: usize| {
            let mut v = point.voltages.clone();
            v[j * lanes + lane] += step;
            let mut out = Linearized::new(terminals, lanes);
            block.evaluate(&v, 0.0, &mut out);
            let mut charges = Charges::new(terminals, lanes);
            block.evaluate_charge(&v, &mut charges);
            (out, charges)
        };
        for lane in 0..lanes {
            let scale = [
                (0..terminals * terminals)
                    .map(|k| out.conductance(k / terminals, k % terminals, lane).abs())
                    .fold(0.0, f64::max),
                (0..terminals * terminals)
                    .map(|k| {
                        charges
                            .capacitance(k / terminals, k % terminals, lane)
                            .abs()
                    })
                    .fold(0.0, f64::max),
            ];
            for j in 0..terminals {
                let (plus, minus) = (
                    moved(DIFFERENCE_STEP, j, lane),
                    moved(-DIFFERENCE_STEP, j, lane),
                );
                for i in 0..terminals {
                    let cases = [
                        (
                            (plus.0.current(i, lane) - minus.0.current(i, lane))
                                / (2.0 * DIFFERENCE_STEP),
                            out.conductance(i, j, lane),
                            scale[0],
                            "I",
                        ),
                        (
                            (plus.1.charge(i, lane) - minus.1.charge(i, lane))
                                / (2.0 * DIFFERENCE_STEP),
                            charges.capacitance(i, j, lane),
                            scale[1],
                            "Q",
                        ),
                    ];
                    for (kind, (difference, written, scale, quantity)) in
                        cases.into_iter().enumerate()
                    {
                        let share = (difference - written).abs() / (scale * DIFFERENCE_RELTOL);
                        assert!(
                            share <= 1.0,
                            "vga = {} V, device {lane}, d{quantity}[{i}]/dV{j} at {:.6} V: the finite difference is {difference:e}, the block writes {written:e}, {share:e} of the tolerance",
                            point.gate,
                            point.voltages[j * lanes + lane]
                        );
                        if share > worst[kind] {
                            worst[kind] = share;
                            worst_at[kind] = format!(
                                "d{quantity}[{i}]/dV{j} of device {lane} at vga = {} V: {share:e} of the tolerance",
                                point.gate
                            );
                        }
                    }
                }
            }
        }
    }
    println!(
        "the finite differences: the conductances, at worst {}; the capacitances, at worst {}",
        worst_at[0], worst_at[1]
    );
}

/// Six instances that differ in geometry, multiplier and temperature: the
/// deck's card, a wide and long device, a narrow one, a multiplied one, a
/// cold one and a hot one.
fn mixed() -> Vec<PSP103VAInstance> {
    let bind = |kelvin: f64, overrides: &[(&str, Argument)]| {
        PSP103VAInstance::bind(kelvin, overrides).unwrap()
    };
    let mut multiplied = bind(
        KELVIN,
        &[("W", Argument::from(2e-6)), ("L", Argument::from(0.13e-6))],
    );
    multiplied.mfactor = 4.0;
    vec![
        deck_instance(KELVIN),
        bind(
            KELVIN,
            &[("W", Argument::from(5e-6)), ("L", Argument::from(1e-6))],
        ),
        bind(
            KELVIN,
            &[
                ("W", Argument::from(0.5e-6)),
                ("L", Argument::from(0.13e-6)),
            ],
        ),
        multiplied,
        deck_instance(233.15),
        deck_instance(358.15),
    ]
}

/// The bias of each of the six instances: drain, gate and body voltage.
const MIXED_BIAS: [[f64; 3]; 6] = [
    [0.1, 0.6, 0.0],
    [1.2, 1.2, 0.0],
    [0.05, 1.5, -0.6],
    [2.0, 0.9, 0.3],
    [1.0, 0.0, -1.2],
    [0.6, 0.45, -0.3],
];

/// The terminal voltages of the six instances at their biases, in the
/// `[terminal][lane]` layout: the ports at their bias, each internal
/// terminal at the potential of its group, and a group of its own at a
/// third of the drain's.
fn mixed_voltages(instances: &[PSP103VAInstance]) -> Vec<f64> {
    let lanes = instances.len();
    let terminals = PSP103VA::TERMINALS;
    let mut v = vec![0.0; terminals * lanes];
    for (lane, instance) in instances.iter().enumerate() {
        let [drain, gate, body] = MIXED_BIAS[lane];
        let ports = [drain, gate, 0.0, body];
        for (terminal, group) in groups(instance).into_iter().enumerate() {
            v[terminal * lanes + lane] = if group < 4 { ports[group] } else { drain / 3.0 };
        }
    }
    v
}

#[test]
fn a_lane_of_a_mixed_block_equals_the_instance_evaluated_alone() {
    let instances = mixed();
    let lanes = instances.len();
    let terminals = PSP103VA::TERMINALS;
    let v = mixed_voltages(&instances);
    let together = block(&instances, true);
    let mut out = Linearized::new(terminals, lanes);
    together.evaluate(&v, GMIN, &mut out);
    let mut charges = Charges::new(terminals, lanes);
    together.evaluate_charge(&v, &mut charges);
    let mut worst = 0.0_f64;
    for (lane, instance) in instances.iter().enumerate() {
        let alone = block(std::slice::from_ref(instance), true);
        let single: Vec<f64> = (0..terminals).map(|t| v[t * lanes + lane]).collect();
        let mut one = Linearized::new(terminals, 1);
        alone.evaluate(&single, GMIN, &mut one);
        let mut one_charge = Charges::new(terminals, 1);
        alone.evaluate_charge(&single, &mut one_charge);
        assert!(one.is_finite(0) && one_charge.is_finite(0), "device {lane}");
        for i in 0..terminals {
            assert_eq!(
                out.current(i, lane).to_bits(),
                one.current(i, 0).to_bits(),
                "device {lane}: current into terminal {i}"
            );
            assert_eq!(
                charges.charge(i, lane).to_bits(),
                one_charge.charge(i, 0).to_bits(),
                "device {lane}: charge into terminal {i}"
            );
            for j in 0..terminals {
                assert_eq!(
                    out.conductance(i, j, lane).to_bits(),
                    one.conductance(i, j, 0).to_bits(),
                    "device {lane}: dI{i}/dV{j}"
                );
                assert_eq!(
                    charges.capacitance(i, j, lane).to_bits(),
                    one_charge.capacitance(i, j, 0).to_bits(),
                    "device {lane}: dQ{i}/dV{j}"
                );
            }
            worst = worst.max((out.current(i, lane) - one.current(i, 0)).abs());
        }
    }
    println!("a lane of a mixed block and the instance alone: the largest difference {worst:e} A");
}
