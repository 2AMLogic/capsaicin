//! The sky130 RF FETs with a gate-resistance network (`rgatemod = 3`) at
//! their ports: the gate electrode and channel-reflected resistances, the
//! external source and drain resistances of `rdsmod = 1` and the substrate
//! network together.

use super::*;

/// Cell, sign and call, `CELLS` of `update_rf.py`.
pub(super) const CELLS: [(&str, f64, &str); 31] = [
    (
        "sky130_fd_pr__rf_nfet_01v8_bM02",
        1.0,
        "ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM02",
        -1.0,
        "ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM04",
        1.0,
        "ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM04",
        1.0,
        "w=1.65 l=0.15 m=4",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM02",
        1.0,
        "ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM04",
        1.0,
        "ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM04",
        -1.0,
        "ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM02",
        1.0,
        "ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM10",
        1.0,
        "ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM02",
        1.0,
        "w=1.65 l=0.15 m=2",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM02W3p00",
        1.0,
        "ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM02W5p00",
        1.0,
        "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM04W3p00",
        1.0,
        "ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_bM04W5p00",
        1.0,
        "ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00",
        1.0,
        "w=3.00 l=0.15 m=2",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00",
        1.0,
        "l=0.15 m=2",
    ),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18", 1.0, "m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25", 1.0, "m=2"),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00",
        1.0,
        "w=3.00 l=0.15 m=4",
    ),
    (
        "sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00",
        1.0,
        "l=0.15 m=4",
    ),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18", 1.0, "m=4"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25", 1.0, "m=4"),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00",
        1.0,
        "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00",
        1.0,
        "ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00",
        1.0,
        "ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00",
        1.0,
        "ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22",
    ),
    (
        "sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00",
        1.0,
        "ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM02W3p00",
        -1.0,
        "ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM02W5p00",
        -1.0,
        "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM04W3p00",
        -1.0,
        "ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89",
    ),
    (
        "sky130_fd_pr__rf_pfet_01v8_bM04W5p00",
        -1.0,
        "ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33",
    ),
];
/// The frequencies of the AC reference and the suffix of their observables.
pub(super) const FREQUENCIES: [(&str, f64); 2] = [("", 1e6), ("_hf", 1e9)];
/// The conductance floor of `docs/models.md`.
pub(super) const CONDUCTANCE_FLOOR: f64 = 1e-14;
/// The port entries, by device number, that miss the raw AC response and are
/// held to the adjusted reference (`docs/bsim4.md`).
const EXCEPTIONS: [(usize, &str); 21] = [
    (4, "ggb_hf"),
    (11, "ggd_hf"),
    (18, "ggb_hf"),
    (30, "ggd_hf"),
    (32, "ggd_hf"),
    (44, "ggd_hf"),
    (59, "ggd_hf"),
    (74, "ggb_hf"),
    (102, "cdb"),
    (102, "cdb_hf"),
    (109, "cdb"),
    (109, "cdb_hf"),
    (130, "cdb"),
    (130, "cdb_hf"),
    (137, "cdb"),
    (137, "cdb_hf"),
    (144, "cdb"),
    (144, "cdb_hf"),
    (151, "cdb"),
    (151, "cdb_hf"),
    (158, "ggb_hf"),
];
/// The number of the other entries that miss with no gate network, and with
/// every node of the substrate network at the body port.
const GATE_NEEDED: usize = 5353;
const BODY_NEEDED: usize = 5407;

fn points() -> impl Iterator<Item = (usize, (&'static str, f64, &'static str), [f64; 3])> {
    CELLS
        .into_iter()
        .flat_map(|cell| BIASES.map(|bias| (cell, bias.map(|v| cell.1 * v))))
        .enumerate()
        .map(|(k, (cell, bias))| (k + 1, cell, bias))
}

fn head(title: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = title.iter().map(|l| l.to_string()).collect();
    lines.extend(SKY130.iter().map(|l| l.to_string()));
    lines.push(".temp 27".into());
    lines
}

fn ac_deck() -> Vec<String> {
    let mut lines = head(&[
        "* Admittance of the pinned sky130 RF wrappers by AC analysis at 1 MHz and 1 GHz.",
        "* reltol: 1e-3",
        "* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), G[i][j] = -real(i(v<i>_<device><j>)).",
    ]);
    for (n, (cell, _, call), [vd, vg, vb]) in points() {
        lines.push(format!("* device x{n} {cell} {vd} {vg} {vb}"));
        for j in ["d", "g", "s", "b"] {
            lines.push(format!(
                "x{n}{j} d{n}{j} g{n}{j} s{n}{j} b{n}{j} {cell} {call}"
            ));
            for (i, v) in [("d", vd), ("g", vg), ("s", 0.0), ("b", vb)] {
                let ac = u8::from(i == j);
                lines.push(format!("v{i}{n}{j} {i}{n}{j} 0 {v} ac {ac}"));
            }
        }
    }
    lines.push(".end".into());
    lines
}

fn charge_deck() -> Vec<String> {
    let mut lines = head(&[
        "* Charges of the pinned sky130 RF FETs at five body biases.",
        "* reltol: 1e-3",
    ]);
    for (n, (cell, sign, call), [vd, vg, vb]) in points() {
        for (suffix, step) in [
            ("l", -BODY_STEP),
            ("m", 0.0),
            ("h", BODY_STEP),
            ("j", -BODY_STEP / 2.0),
            ("k", BODY_STEP / 2.0),
        ] {
            let node = format!("{n}{suffix}");
            lines.push(format!(
                "x{node} d{node} g{node} s{node} b{node} {cell} {call}"
            ));
            for (i, v) in [("d", vd), ("g", vg), ("s", 0.0), ("b", vb + sign * step)] {
                lines.push(format!("v{i}{node} {i}{node} 0 {v}"));
            }
        }
    }
    lines.push(".end".into());
    lines
}

/// Every observable of the five copies of each numbered device of a charge
/// deck.
pub(super) fn charge_keys(devices: impl Iterator<Item = usize>) -> Vec<(String, String)> {
    let mut keys = Vec::new();
    for n in devices {
        for suffix in ["l", "m", "h", "j", "k"] {
            let device = format!("x{n}{suffix}");
            for kind in ["qd", "qg", "qs", "qb", "vds", "vgs", "vbs"] {
                keys.push((device.clone(), kind.to_string()));
            }
            if suffix == "m" {
                for i in ["d", "g", "b", "s"] {
                    for j in ["d", "g", "b"] {
                        keys.push((device.clone(), format!("c{i}{j}")));
                    }
                }
            }
        }
    }
    keys
}

/// The entries of the three port matrices: capacitance at each frequency and
/// conductance at the second.
pub(super) fn port_names() -> Vec<(usize, usize, usize, String)> {
    let mut names = Vec::new();
    for (which, (suffix, _)) in FREQUENCIES.into_iter().enumerate() {
        for (i, row) in ["d", "g", "s", "b"].into_iter().enumerate() {
            for (j, column) in ["d", "g", "s", "b"].into_iter().enumerate() {
                names.push((2 * which + 1, i, j, format!("c{row}{column}{suffix}")));
                if which == 1 {
                    names.push((2, i, j, format!("g{row}{column}{suffix}")));
                }
            }
        }
    }
    names
}

/// Whether a port entry misses its reference. A nonfinite value on either
/// side is a failure and never a match: its error compares false.
pub(super) fn misses(got: f64, want: f64, floor: f64, rtol: f64, what: &str) -> bool {
    assert!(
        got.is_finite() && want.is_finite(),
        "{what}: nonfinite port entry, here {got:e}, oracle {want:e}"
    );
    error(got, want, floor) > rtol
}

#[test]
fn a_nonfinite_port_entry_is_not_a_match() {
    for (got, want) in [
        (1.0, f64::NAN),
        (f64::NAN, 1.0),
        (1.0, f64::INFINITY),
        (f64::INFINITY, f64::INFINITY),
    ] {
        let judged = std::panic::catch_unwind(|| misses(got, want, 0.0, 1e-3, "entry"));
        assert!(judged.is_err(), "{got} against {want}");
    }
    assert!(!misses(1.0, 1.0, 0.0, 1e-3, "entry"));
    assert!(misses(1.1, 1.0, 0.0, 1e-3, "entry"));
}

/// The adjusted references of one candidate matrix: its own port response,
/// those of the oracle's two intrinsic matrices, and raw AC plus the change
/// between them.
pub(super) struct Judged {
    pub(super) ours: [Matrix; 4],
    pub(super) printed: [Matrix; 4],
    pub(super) change: [Matrix; 4],
    pub(super) adjusted: [Matrix; 4],
}

pub(super) fn judge(
    network: &Network,
    candidate: Matrix,
    raw: &[Matrix; 4],
    oracle: &Intrinsic,
) -> Judged {
    let printed = responses(network, oracle.printed);
    let derived = responses(network, oracle.derivative);
    let change: [Matrix; 4] = std::array::from_fn(|w| {
        std::array::from_fn(|i| std::array::from_fn(|j| derived[w][i][j] - printed[w][i][j]))
    });
    let adjusted = std::array::from_fn(|w| {
        std::array::from_fn(|i| std::array::from_fn(|j| raw[w][i][j] + change[w][i][j]))
    });
    Judged {
        ours: responses(network, candidate),
        printed,
        change,
        adjusted,
    }
}

/// The oracle's intrinsic matrices of one FET, from the printed terms and
/// with the body column taken from its charges at a full and at half a step.
pub(super) struct FetOracle {
    pub(super) candidate: Matrix,
    pub(super) oracle: Intrinsic,
    pub(super) fine: Intrinsic,
    /// Whether the printed body column stands clear of the derivative.
    pub(super) disagrees: bool,
    /// The physical column of the intrinsic body.
    pub(super) body: usize,
    /// Whether the oracle solved the FET with drain and source exchanged.
    pub(super) reverse: bool,
}

/// Holds the intrinsic charges and 16 derivatives of `intrinsic` at `biases`,
/// and those biases, to the
/// five copies `<device>l`, `m`, `h`, `j` and `k` of a charge deck.
pub(super) fn intrinsic_oracle(
    (intrinsic, inst, biases): (&Dc, &Instance, [f64; 3]),
    charge: &dyn Fn(&str, &str) -> f64,
    sign: f64,
    device: &str,
    charge_name: &str,
    rtol: f64,
) -> FetOracle {
    let [low, middle, high, fine_low, fine_high] =
        ["l", "m", "h", "j", "k"].map(|s| format!("{device}{s}"));
    let [vds, vgs, vbs] = biases;
    for (v, got) in [("vds", vds), ("vgs", vgs), ("vbs", vbs)] {
        let what = format!("{charge_name} @{middle}[{v}]");
        hold(&what, sign * got, charge(&middle, v), 1e-9, 1e-6);
    }
    let terminals = intrinsic.terminal_charges(inst, vds, vgs, vbs).unwrap();
    let reverse = sign * vds < 0.0;
    assert_eq!(
        reverse,
        charge(&middle, "vds") < 0.0,
        "{charge_name}: {device}"
    );
    // `d`, `g` and `b` against the operating source, as the oracle solved
    // them: the resistances move all three with the body port.
    let operating = |copy: &str| {
        let [vds, vgs, vbs] = ["vds", "vgs", "vbs"].map(|v| charge(copy, v));
        [vds.abs(), vgs - vds.min(0.0), vbs - vds.min(0.0)]
    };
    // The differences between the two copies to each side of the middle.
    let between_copies = |down: &str, up: &str| -> [f64; 3] {
        let [down, up] = [operating(down), operating(up)];
        std::array::from_fn(|k| up[k] - down[k])
    };
    let step = between_copies(&low, &high);
    let fine_step = between_copies(&fine_low, &fine_high);
    assert!(
        step[2].abs() > BODY_STEP,
        "{charge_name}: {device}: {step:?}"
    );
    let mut derivative = [0.0; 4];
    // The same at half the step.
    let mut half = [0.0; 4];
    for (row, i) in (*b"dgsb").into_iter().enumerate() {
        let q = format!("q{}", i as char);
        let observable = terminal_observable(&terminals, &q, sign, reverse);
        let what = format!("{charge_name} @{device}[{q}]");
        hold(&what, observable.0, charge(&middle, &q), observable.1, rtol);
        let printed = ["d", "g"].map(|j| charge(&middle, &format!("c{}{j}", i as char)));
        derivative[row] =
            (charge(&high, &q) - charge(&low, &q) - printed[0] * step[0] - printed[1] * step[1])
                / step[2];
        half[row] = (charge(&fine_high, &q)
            - charge(&fine_low, &q)
            - printed[0] * fine_step[0]
            - printed[1] * fine_step[1])
            / fine_step[2];
        for (column, want) in [
            ("d", printed[0]),
            ("g", printed[1]),
            ("b", derivative[row]),
            ("s", -printed[0] - printed[1] - derivative[row]),
        ] {
            let column = format!("c{}{column}", i as char);
            let (got, floor) = terminal_observable(&terminals, &column, sign, reverse);
            let what = format!("{charge_name} @{device}[{column}]");
            hold(&what, got, want, floor, rtol);
        }
    }
    let columns = (*b"dgsb")
        .map(|i| (*b"dgb").map(|j| charge(&middle, &format!("c{}{}", i as char, j as char))));
    let oracle = Intrinsic::new(columns, derivative, reverse);
    let fine = Intrinsic::new(columns, half, reverse);
    // The printed body column is not the derivative of the oracle's own
    // charges: the difference stands well clear of what halving the step
    // moves.
    let body = operating_to_physical(b'b', reverse);
    let disagrees = (0..4).any(|row| {
        let derivative = oracle.derivative[row][body];
        (derivative - oracle.printed[row][body]).abs()
            > 8.0 * (derivative - fine.derivative[row][body]).abs()
                + 16.0 * f64::EPSILON * derivative.abs()
    });

    let candidate = terminals.capacitance;
    FetOracle {
        candidate,
        oracle,
        fine,
        disagrees,
        body,
        reverse,
    }
}

/// `[C at 1 MHz, G at 1 GHz, C at 1 GHz]` of the network with `intrinsic`.
pub(super) fn responses(network: &Network, intrinsic: Matrix) -> [Matrix; 4] {
    let [g, c] = network.admittance(intrinsic, FREQUENCIES[0].1);
    let [g_hf, c_hf] = network.admittance(intrinsic, FREQUENCIES[1].1);
    [g, c, g_hf, c_hf]
}

pub(super) fn rf_network(
    fet: &Resolved,
    checked: &HashMap<String, [f64; 3]>,
    bias: [f64; 3],
) -> Network {
    assert!(fet.series.iter().flatten().all(|r| r.resistors.is_empty()));
    assert_eq!((fet.params.rdsmod, fet.params.rgatemod), (1, 3));
    let bare = Resolved {
        params: fet.params.clone(),
        polarity: fet.polarity,
        instance: fet.instance.clone(),
        oracle: fet.oracle.clone(),
        model: fet.model.clone(),
        series: [None, None, None, None],
        ports: Vec::new(),
        nodes: fet.nodes.clone(),
        rest: Vec::new(),
    };
    let card = dc_for_device(&bare, checked);
    // The network's own solve covers no external resistances: build without
    // it, and let the solve below find every node.
    let mut flat = Resolved {
        params: fet.params.clone(),
        polarity: fet.polarity,
        instance: fet.instance.clone(),
        oracle: fet.oracle.clone(),
        model: fet.model.clone(),
        series: [None, None, None, None],
        ports: Vec::new(),
        nodes: fet.nodes.clone(),
        rest: Vec::new(),
    };
    assert!(flat.params.set("rbodymod", 0.0));
    let p = &fet.params;
    // Each of the `m` devices has a network of its own.
    let conductance = |r: f64| fet.instance.m * (1.0 / r.max(1e-3) + p.gbmin);
    let mut network = Network::assemble(&flat, checked, bias, (0.0, 0.0));
    assert_eq!(p.rbodymod, 1);
    network.resistors = Some([p.rbpb, p.rbsb, p.rbps, p.rbdb, p.rbpd].map(conductance));
    // The values here only mark that the two internal nodes exist.
    network.series = (1.0, 1.0);
    network.intrinsic = network.intrinsic.with_resistances_outside();
    network.external = Some((card, bare.instance));
    // Any finite conductances make the gate's nodes exist for the DC solve,
    // which no current of theirs enters.
    network.gate = Some((1.0, 1.0));
    network.settle_drift(bias).unwrap();
    let [vds, vgs, vbs] = network.biases();
    let gate = network
        .intrinsic
        .gate_network(&network.inst, vds, vgs, vbs)
        .unwrap()
        .expect("a card with rgatemod = 3");
    network.gate = Some((1.0 / gate.electrode, gate.intrinsic));
    network
}

#[test]
fn a_pinned_sky130_rf_wrapper_matches_the_oracle_at_its_ports() {
    let directory = decks_dir().join("charge_ac");
    let name = "rf_sky130";
    let charge_name = "rf_sky130_charge";
    // The inventory needs no PDK.
    let path = directory.join(format!("{name}.sp"));
    assert_deck(name, &fs::read_to_string(&path).unwrap(), &ac_deck());
    let charge_path = directory.join(format!("{charge_name}.sp"));
    assert_deck(
        charge_name,
        &fs::read_to_string(&charge_path).unwrap(),
        &charge_deck(),
    );
    let charge_rows = expected(&expected_text(&charge_path.with_extension("expected")));
    let mut ac_keys = Vec::new();
    for (n, ..) in points() {
        for (.., entry) in port_names() {
            ac_keys.push((format!("x{n}"), entry));
        }
    }
    let keys = charge_keys(points().map(|(n, ..)| n));
    assert_keys(charge_name, &charge_rows, keys);
    let charge = oracle_values(&charge_rows, charge_name);
    let reference = path.with_extension("expected");
    let text = expected_text(&reference);
    let rtol = tolerance(&reference, &text);
    let rows = expected(&text);
    assert_keys(name, &rows, ac_keys);
    let value = oracle_values(&rows, name);

    let circuit = parse(&path);
    let mut loaded = Libraries::new();
    let Some(library) = load_library(&circuit, name, &mut loaded).map(Some) else {
        assert!(!require_pdk(), "{name} requires its pinned PDK");
        eprintln!("skipping {name}: its PDK is not set");
        return;
    };
    let checked = checked_geometries(&circuit, &resolve_deck(&circuit, library, name));
    let report = std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some();
    let mut exceptions = Vec::new();
    let (mut gate_needed, mut body_needed) = (0, 0);
    for (point, (_, sign, _), bias) in points() {
        let device = format!("x{point}");
        let first = circuit
            .devices
            .iter()
            .find(|d| d.name[1..] == format!("{point}d"))
            .unwrap_or_else(|| panic!("{name}: no copy of {device}"));
        let [found] = <[Resolved; 1]>::try_from(resolve(&circuit, library, name, first))
            .unwrap_or_else(|_| panic!("{name}: {device} holds more than one MOSFET"));
        assert_eq!(found.params.release, Release::Bsim45, "{name}: {device}");
        let mut network = rf_network(&found, &checked, bias);

        // The intrinsic biases, charges and matrix.
        let FetOracle {
            candidate,
            oracle,
            fine,
            disagrees,
            body,
            reverse,
        } = intrinsic_oracle(
            (&network.intrinsic, &network.inst, network.biases()),
            &charge,
            sign,
            &device,
            charge_name,
            rtol,
        );

        // Raw AC by matrix; `port_names` covers every entry it reads.
        let mut raw = [[[0.0; 4]; 4]; 4];
        for (which, i, j, entry) in port_names() {
            raw[which][i][j] = value(&device, &entry);
        }
        let judged = judge(&network, candidate, &raw, &oracle);
        // The whole reference calculation again with a candidate 5 % off:
        // no reference may move by a bit.
        let off = judge(
            &network,
            candidate.map(|row| row.map(|c| 1.05 * c)),
            &raw,
            &oracle,
        );
        let bits = |m: &[Matrix; 4]| m.map(|w| w.map(|row| row.map(f64::to_bits)));
        for (suffix, a, b) in [
            ("printed", &off.printed, &judged.printed),
            ("adjusted", &off.adjusted, &judged.adjusted),
        ] {
            assert_eq!(bits(a), bits(b), "{name}: {device}: {suffix}");
        }
        let refined = responses(&network, fine.derivative);
        // The controls: no gate network, and the body's nodes at the port.
        let gate = network.gate.take();
        let ungated = responses(&network, candidate);
        network.gate = gate;
        let resistors = network.resistors.take();
        let tied = responses(&network, candidate);
        network.resistors = resistors;

        for (which, i, j, entry) in port_names() {
            let floor = if which == 2 {
                CONDUCTANCE_FLOOR
            } else {
                CAPACITANCE_FLOOR
            };
            let raw = raw[which][i][j];
            let what = format!("{name} @{device}[{entry}]");
            let listed = EXCEPTIONS.iter().any(|&(n, e)| n == point && e == entry);
            let misses = |got: f64| misses(got, raw, floor, rtol, &what);
            let here = judged.ours[which][i][j];
            gate_needed += usize::from(misses(ungated[which][i][j]) && !listed);
            body_needed += usize::from(misses(tied[which][i][j]) && !listed);
            if !misses(here) {
                assert!(!listed, "{what}: a stale exception");
                continue;
            }
            // Adjusted: raw AC plus the change the derivative of the oracle's
            // charges makes in place of its printed terms.
            let change = judged.change[which][i][j];
            let printed = judged.printed[which][i][j];
            let adjusted = judged.adjusted[which][i][j];
            if report {
                eprintln!(
                    "exception {what} raw {raw:.6e} printed {:.6e} adjusted {adjusted:.6e} \
                     here {:.6e}",
                    printed, here
                );
                for (row, terminal) in (*b"dgsb").into_iter().enumerate() {
                    let at = operating_to_physical(terminal, reverse);
                    eprintln!(
                        "  intrinsic c{}b printed {:.6e} derivative {:.6e} at half the step {:.6e}",
                        ["d", "g", "s", "b"][row],
                        oracle.printed[at][body],
                        oracle.derivative[at][body],
                        fine.derivative[at][body],
                    );
                }
            }
            assert!(listed, "{what}: here {here:e}, oracle {raw:e}");
            assert!(
                disagrees
                    && change != 0.0
                    && (change - (refined[which][i][j] - printed)).abs() <= 0.1 * change.abs(),
                "{what}: the half step fails to confirm the change {change:e}"
            );
            let explains = format!("{what}, from the printed values");
            hold(&explains, printed, raw, floor, rtol);
            let what = format!("{what}, adjusted");
            hold(&what, here, adjusted, floor, rtol);
            assert!(
                error(off.ours[which][i][j], adjusted, floor) > rtol,
                "{what}: a perturbed candidate meets it"
            );
            exceptions.push((point, entry));
        }
    }
    let listed: Vec<_> = EXCEPTIONS
        .iter()
        .map(|&(n, e)| (n, e.to_string()))
        .collect();
    assert_eq!(exceptions, listed, "{name}");
    assert_eq!(
        (gate_needed, body_needed),
        (GATE_NEEDED, BODY_NEEDED),
        "{name}"
    );
}
