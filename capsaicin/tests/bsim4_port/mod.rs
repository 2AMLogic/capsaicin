//! The capacitance a conducting wrapper shows at its four ports: the
//! intrinsic device, its overlap and junction capacitances and its
//! conductances on the substrate-resistance network, reduced to drain, gate,
//! source and body. A `_dss` wrapper adds the resistors on its drain and
//! source and their junction diodes at the ports.
//!
//! The network is the one `Dc::evaluate` solves for (`docs/bsim4.md`): `rbpb`
//! from the intrinsic body to the body port and, on each side, a junction
//! node between `rbsb` or `rbdb` and `rbps` or `rbpd`. The assembly here is
//! test code; the block that stamps it into a circuit is #122.

use super::*;
use capsaicin::diode;
use capsaicin::newton::{Block, Charges};

const D: usize = 0;
const G: usize = 1;
const S: usize = 2;
const B: usize = 3;
/// The intrinsic body, and the body sides of the source and drain junctions.
/// Without the network the three are the body port.
const BI: usize = 4;
const SB: usize = 5;
const DB: usize = 6;
/// The drain and the source of the MOSFET behind a wrapper's resistors.
/// Without them the two are the ports.
const DI: usize = 7;
const SI: usize = 8;
const NODES: usize = 9;
/// The nodes that are not ports.
const INTERNAL: [usize; 5] = [BI, SB, DB, DI, SI];

/// The drain, gate and body voltages of the seven points of each wrapper, in
/// the n-channel frame: `CONDUCTING_B` of `update_ac.py`.
const BIASES: [[f64; 3]; 7] = [
    [0.05, 1.2, -0.001],
    [0.6, 0.9, -0.5],
    [1.8, 1.2, -0.001],
    [1.8, 1.8, -0.9],
    [1.2, 0.5, -0.001],
    [-0.6, 1.2, -1.0],
    [-1.2, 1.8, -1.5],
];
/// The body step of the charge decks to each side, `BODY_STEP` there.
const BODY_STEP: f64 = 1e-4;

/// A wrapper call: cell, sign, parameters and the release of its card.
type Cell = (&'static str, f64, &'static str, Release);

/// What one pair of decks holds, and what the comparison must find.
struct Corpus {
    /// `conducting`, `geometry` or `resistive`: the deck names' prefix.
    set: &'static str,
    pdk: &'static str,
    libraries: &'static [&'static str],
    cells: &'static [Cell],
    /// The port entries, by device number, that miss the raw AC response and
    /// are held to the adjusted reference (`docs/bsim4.md`).
    exceptions: &'static [(usize, &'static str)],
    /// The number of entries that miss without the substrate network.
    network_needed: usize,
    /// The number of entries that miss without the resistors on the drain
    /// and the source, and without the junction diodes of their blocks.
    resistors_needed: usize,
    diodes_needed: usize,
}

const SKY130: &[&str] = &[r#".lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt"#];
const GF180MCU: &[&str] = &[
    r#".include "$CAPSAICIN_PDK_GF180MCU/design.spice""#,
    r#".lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical"#,
];

const CORPORA: [Corpus; 5] = [
    Corpus {
        set: "conducting",
        pdk: "sky130",
        libraries: SKY130,
        cells: &[
            (
                "sky130_fd_pr__nfet_01v8",
                1.0,
                "w=1 l=0.15",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__pfet_01v8",
                -1.0,
                "w=1 l=0.15",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__nfet_g5v0d10v5",
                1.0,
                "w=10 l=2",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__nfet_01v8",
                1.0,
                "w=4 l=0.5 nf=4",
                Release::Bsim45,
            ),
        ],
        exceptions: &[
            (6, "cdb"),
            (6, "cgb"),
            (6, "csd"),
            (6, "csb"),
            (6, "cbd"),
            (6, "cbb"),
            (7, "cdb"),
            (7, "cgb"),
            (7, "csd"),
            (7, "csb"),
            (7, "cbd"),
            (7, "cbb"),
            (13, "cdb"),
            (13, "cgd"),
            (13, "cgb"),
            (13, "csd"),
            (13, "csb"),
            (13, "cbd"),
            (13, "cbb"),
            (23, "cdb"),
            (25, "cdb"),
        ],
        network_needed: 63,
        resistors_needed: 0,
        diodes_needed: 0,
    },
    Corpus {
        set: "conducting",
        pdk: "gf180mcu",
        libraries: GF180MCU,
        cells: &[
            ("nfet_03v3", 1.0, "w=10u l=0.28u", Release::Bsim45),
            ("pfet_03v3", -1.0, "w=10u l=0.28u", Release::Bsim45),
            ("nfet_06v0", 1.0, "w=10u l=0.7u", Release::Bsim45),
            ("pfet_06v0", -1.0, "w=4u l=0.5u", Release::Bsim46),
        ],
        exceptions: &[
            (20, "cdb"),
            (20, "cgd"),
            (20, "cgb"),
            (20, "csd"),
            (20, "csb"),
            (20, "cbd"),
        ],
        network_needed: 0,
        resistors_needed: 0,
        diodes_needed: 0,
    },
    Corpus {
        set: "geometry",
        pdk: "sky130",
        libraries: SKY130,
        cells: &[
            (
                "sky130_fd_pr__nfet_01v8",
                1.0,
                "w=3 l=0.18 nf=2",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__pfet_01v8",
                -1.0,
                "w=6 l=0.5 nf=3",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__nfet_g5v0d10v5",
                1.0,
                "w=6 l=1 nf=2",
                Release::Bsim45,
            ),
            (
                "sky130_fd_pr__pfet_g5v0d10v5",
                -1.0,
                "w=5 l=0.8",
                Release::Bsim45,
            ),
        ],
        exceptions: &[
            (6, "cgb"),
            (6, "csd"),
            (6, "csb"),
            (13, "cdb"),
            (13, "cgd"),
            (13, "cgb"),
            (13, "csd"),
            (13, "csb"),
            (13, "cbd"),
            (13, "cbb"),
            (27, "cdb"),
            (27, "cgb"),
            (27, "csd"),
            (27, "csb"),
            (27, "cbd"),
            (28, "cdd"),
            (28, "cdb"),
            (28, "cgd"),
            (28, "cgb"),
            (28, "csd"),
            (28, "csb"),
            (28, "cbd"),
            (28, "cbb"),
        ],
        network_needed: 71,
        resistors_needed: 0,
        diodes_needed: 0,
    },
    Corpus {
        set: "geometry",
        pdk: "gf180mcu",
        libraries: GF180MCU,
        cells: &[
            ("nfet_03v3", 1.0, "w=6u l=0.5u nf=3", Release::Bsim45),
            ("pfet_03v3", -1.0, "w=8u l=1u nf=4", Release::Bsim45),
            ("nfet_06v0", 1.0, "w=12u l=1.5u nf=2", Release::Bsim45),
            ("pfet_06v0", -1.0, "w=15u l=1u nf=5", Release::Bsim46),
        ],
        exceptions: &[
            (13, "cdd"),
            (13, "cdb"),
            (13, "cgd"),
            (13, "cgb"),
            (13, "csd"),
            (13, "csb"),
            (13, "cbd"),
            (13, "cbb"),
        ],
        network_needed: 0,
        resistors_needed: 0,
        diodes_needed: 0,
    },
    Corpus {
        set: "resistive",
        pdk: "gf180mcu",
        libraries: GF180MCU,
        cells: &[
            ("nfet_03v3_dss", 1.0, "w=10u l=0.28u", Release::Bsim45),
            ("pfet_03v3_dss", -1.0, "w=10u l=0.28u", Release::Bsim45),
            ("nfet_06v0_dss", 1.0, "w=10u l=0.6u", Release::Bsim45),
            ("pfet_06v0_dss", -1.0, "w=10u l=0.5u", Release::Bsim46),
        ],
        exceptions: &[(20, "cgd"), (20, "cgb"), (20, "csd"), (20, "csb")],
        network_needed: 0,
        resistors_needed: 296,
        diodes_needed: 195,
    },
];

/// The junction diode of a salicide-blocked diffusion, `np_junction` and
/// `pn_junction` of the gf180mcu library at `typical`.
const NP_JUNCTION: [(&str, f64); 12] = [
    ("level", 3.0),
    ("cj", 0.00096797),
    ("cjsw", 1.5663e-10),
    ("cta", 0.0009438),
    ("ctp", 0.00060474),
    ("mj", 0.32071),
    ("mjsw", 0.1),
    ("pb", 0.70172),
    ("php", 0.8062),
    ("tlevc", 1.0),
    ("tpb", 0.0018129),
    ("tphp", 5e-5),
];
const PN_JUNCTION: [(&str, f64); 12] = [
    ("level", 3.0),
    ("cj", 0.00094344),
    ("cjsw", 1.5078e-10),
    ("cta", 0.00099187),
    ("ctp", 0.00063483),
    ("mj", 0.32084),
    ("mjsw", 0.05),
    ("pb", 0.69939),
    ("php", 0.8022),
    ("tlevc", 1.0),
    ("tpb", 0.0016906),
    ("tphp", 0.0058423),
];

/// The depletion capacitances of the diodes a `_dss` wrapper puts from the
/// drain and from the source port to the body, at `ports` in `dgsb` order.
/// The block lengths are the wrapper's `d_sab` and `s_sab`, at its default.
fn block_diodes(cell: &str, sign: f64, ports: [f64; 4], temp: f64) -> [f64; 2] {
    let lengths = match cell {
        "nfet_03v3_dss" | "pfet_03v3_dss" => [1.78e-6, 0.48e-6],
        "nfet_06v0_dss" => [3.78e-6, 0.28e-6],
        "pfet_06v0_dss" => [2.78e-6, 0.28e-6],
        _ => return [0.0; 2],
    };
    // `r_w = wr - 2 r_dw` at the 10 um every call writes.
    let (card, width) = if sign > 0.0 {
        (NP_JUNCTION, 10e-6 + 1e-7)
    } else {
        (PN_JUNCTION, 10e-6 - 5.5e-8)
    };
    let model = diode::Model::new(card.into_iter().chain([("tref", 25.0)])).unwrap();
    [(D, lengths[0]), (S, lengths[1])].map(|(port, length)| {
        let instance =
            diode::Instance::new([("area", width * length), ("pj", 2.0 * (width + length))])
                .unwrap();
        let environment = diode::Environment {
            temperature: temp,
            ..diode::Environment::default()
        };
        let block = diode::DiodeBlock::new(&[(&model, &instance)], environment).unwrap();
        // Anode, cathode and the node behind the series resistance, which
        // is the anode's here. The anode of the n-type diode is the body.
        let across = sign * (ports[B] - ports[port]);
        let mut charges = Charges::new(3, 1);
        block.evaluate_charge(&[across, 0.0, across], &mut charges);
        charges.capacitance(2, 2, 0)
    })
}

impl Corpus {
    /// The points by device number: the cell and `vd`, `vg`, `vb` at the
    /// ports.
    fn points(&self) -> impl Iterator<Item = (usize, Cell, [f64; 3])> + '_ {
        self.cells
            .iter()
            .flat_map(|&cell| BIASES.map(|bias| (cell, bias.map(|v| cell.1 * v))))
            .enumerate()
            .map(|(k, (cell, bias))| (k + 1, cell, bias))
    }

    /// The lines of the AC deck: four excited copies of every point.
    fn ac_deck(&self) -> Vec<String> {
        let mut lines = vec![
            format!(
                "* Capacitance of conducting pinned {} wrappers by AC analysis at 1 MHz.",
                self.pdk
            ),
            "* reltol: 1e-3".into(),
            "* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), the source of terminal j excited."
                .into(),
        ];
        lines.extend(self.libraries.iter().map(|l| l.to_string()));
        lines.push(".temp 27".into());
        for (n, (cell, _, call, _), [vd, vg, vb]) in self.points() {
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

    /// Whether the wrappers have resistors on the drain and the source.
    fn resistive(&self) -> bool {
        self.set == "resistive"
    }

    /// The lines of the charge deck: every point at three body biases. Behind
    /// resistors, the three are of the card without them, at the intrinsic
    /// biases `solved` gives for the copy of the wrapper beside them.
    fn charge_deck(&self, solved: &dyn Fn(&str, &str) -> f64) -> Vec<String> {
        let mut lines = vec![
            format!(
                "* Charges of the conducting {} wrappers at three body biases.",
                self.pdk
            ),
            "* reltol: 1e-3".into(),
        ];
        lines.extend(self.libraries.iter().map(|l| l.to_string()));
        lines.push(".temp 27".into());
        for (n, (cell, sign, call, _), [vd, vg, vb]) in self.points() {
            let mut copy = |suffix: &str, cell: &str, [vd, vg, vb]: [f64; 3]| {
                let node = format!("{n}{suffix}");
                lines.push(format!(
                    "x{node} d{node} g{node} s{node} b{node} {cell} {call}"
                ));
                for (i, v) in [("d", vd), ("g", vg), ("s", 0.0), ("b", vb)] {
                    lines.push(format!("v{i}{node} {i}{node} 0 {v}"));
                }
            };
            let (stepped, [vd, vg, vb]) = if self.resistive() {
                copy("o", cell, [vd, vg, vb]);
                let device = format!("x{n}o");
                let at = ["vds", "vgs", "vbs"].map(|v| sign * solved(&device, v));
                (cell.strip_suffix("_dss").unwrap(), at)
            } else {
                (cell, [vd, vg, vb])
            };
            for (suffix, step) in [("l", -BODY_STEP), ("m", 0.0), ("h", BODY_STEP)] {
                copy(suffix, stepped, [vd, vg, vb + sign * step]);
            }
        }
        lines.push(".end".into());
        lines
    }

    /// The observables of the AC reference.
    fn ac_keys(&self) -> Vec<(String, String)> {
        let mut keys = Vec::new();
        for (n, ..) in self.points() {
            for i in ["d", "g", "s", "b"] {
                for j in ["d", "g", "s", "b"] {
                    keys.push((format!("x{n}"), format!("c{i}{j}")));
                }
            }
        }
        keys
    }

    /// The observables of the charge reference.
    fn charge_keys(&self) -> Vec<(String, String)> {
        let mut keys = Vec::new();
        for (n, ..) in self.points() {
            if self.resistive() {
                for kind in ["qd", "qg", "qs", "qb", "vds", "vgs", "vbs"] {
                    keys.push((format!("x{n}o"), kind.to_string()));
                }
            }
            for suffix in ["l", "m", "h"] {
                let name = format!("x{n}{suffix}");
                for kind in ["qd", "qg", "qs", "qb", "vbs"] {
                    keys.push((name.clone(), kind.to_string()));
                }
                if suffix == "m" {
                    for i in ["d", "g", "b", "s"] {
                        for j in ["d", "g", "b"] {
                            keys.push((name.clone(), format!("c{i}{j}")));
                        }
                    }
                }
            }
        }
        keys
    }
}

/// The deck holds exactly these lines, numbers compared by value.
fn assert_deck(name: &str, source: &str, want: &[String]) {
    let same = |a: &str, b: &str| {
        a == b
            || matches!(
                (parse_signed_number(a), parse_signed_number(b)),
                (Some(a), Some(b)) if (a - b).abs() < 1e-12
            )
    };
    let got: Vec<&str> = source.lines().collect();
    for (number, (got, want)) in got.iter().zip(want).enumerate() {
        let (a, b): (Vec<_>, Vec<_>) = (
            got.split_whitespace().collect(),
            want.split_whitespace().collect(),
        );
        assert!(
            a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| same(a, b)),
            "{name}: line {}: `{got}`, expected `{want}`",
            number + 1
        );
    }
    assert_eq!(got.len(), want.len(), "{name}: number of lines");
}

/// The reference holds each of these observables once and no other.
fn assert_keys(name: &str, rows: &[(String, String, f64)], mut want: Vec<(String, String)>) {
    let mut got: Vec<_> = rows
        .iter()
        .map(|(n, k, _)| (n.clone(), k.clone()))
        .collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "{name}: observables of the reference");
}

/// The relative error of the metric of `docs/models.md`: none when both are
/// at or below the floor.
fn error(got: f64, want: f64, floor: f64) -> f64 {
    if got.abs() <= floor && want.abs() <= floor {
        return 0.0;
    }
    (got - want).abs() / got.abs().max(want.abs()).max(floor)
}

/// Hold `got` to `want` by that metric.
fn hold(what: &str, got: f64, want: f64, floor: f64, rtol: f64) {
    let error = error(got, want, floor);
    if std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some() {
        eprintln!("{what} error {error:.3e} (here {got:.9e}, oracle {want:.9e})");
    }
    assert!(
        error <= rtol,
        "{what} = {got:.9e}, oracle {want:.9e}, error {error:.2e} > {rtol:.0e}"
    );
}

type Matrix = [[f64; 4]; 4];
type Admittance = [[f64; NODES]; NODES];

/// Solve `a x = rhs` by elimination with partial pivoting.
fn solve<const N: usize>(mut a: [[f64; N]; N], mut rhs: [f64; N]) -> [f64; N] {
    for k in 0..N {
        let pivot = (k..N)
            .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
            .unwrap();
        a.swap(k, pivot);
        rhs.swap(k, pivot);
        assert!(a[k][k] != 0.0, "a singular network");
        let row = a[k];
        for i in k + 1..N {
            let factor = a[i][k] / row[k];
            for (value, above) in a[i].iter_mut().zip(row).skip(k) {
                *value -= factor * above;
            }
            rhs[i] -= factor * rhs[k];
        }
    }
    let mut x = [0.0; N];
    for k in (0..N).rev() {
        let known: f64 = (k + 1..N).map(|j| a[k][j] * x[j]).sum();
        x[k] = (rhs[k] - known) / a[k][k];
    }
    x
}

/// Stamp a two-terminal admittance part between `a` and `b`.
fn between(y: &mut Admittance, a: usize, b: usize, value: f64) {
    y[a][a] += value;
    y[b][b] += value;
    y[a][b] -= value;
    y[b][a] -= value;
}

struct Network {
    /// The card without its network: the intrinsic device.
    intrinsic: Dc,
    inst: Instance,
    /// `type` of the card: 1 for n-channel, -1 for p-channel.
    sign: f64,
    /// The conductances of `rbpb`, `rbsb`, `rbps`, `rbdb` and `rbpd`.
    resistors: Option<[f64; 5]>,
    /// The port voltages against the source port.
    ports: [f64; 4],
    /// The resistances on the drain and the source ports, zero for none.
    series: (f64, f64),
    /// The depletion capacitances of the diodes from the drain and the source
    /// ports to the body port.
    diodes: [f64; 2],
    /// The voltages of all the nodes against the source port.
    v: [f64; NODES],
}

impl Network {
    fn new(
        fet: &Resolved,
        checked: &HashMap<String, [f64; 3]>,
        bias: [f64; 3],
        series: (f64, f64),
    ) -> Self {
        let p = &fet.params;
        assert!(p.rbodymod == 0 || p.rbodymod == 1, "a scalable network");
        assert!(p.rdsmod == 0, "an unmodelled resistance");
        let conductance = |r: f64| 1.0 / r.max(1e-3) + p.gbmin;
        let resistors =
            (p.rbodymod == 1).then(|| [p.rbpb, p.rbsb, p.rbps, p.rbdb, p.rbpd].map(conductance));
        let mut bare = Resolved {
            params: p.clone(),
            polarity: fet.polarity,
            instance: fet.instance.clone(),
            oracle: fet.oracle.clone(),
            model: fet.model.clone(),
            series: [None, None, None, None],
            ports: Vec::new(),
            nodes: fet.nodes.clone(),
            rest: Vec::new(),
        };
        assert!(bare.params.set("rbodymod", 0.0));
        let [vd, vg, vb] = bias;
        assert!(
            resistors.is_none() || series == (0.0, 0.0),
            "both networks at once are not solved"
        );
        let mut network = Network {
            intrinsic: dc_for_device(&bare, checked),
            inst: bare.instance,
            sign: if fet.polarity == Polarity::Nmos {
                1.0
            } else {
                -1.0
            },
            resistors,
            ports: [vd, vg, 0.0, vb],
            series,
            diodes: [0.0; 2],
            v: [vd, vg, 0.0, vb, vb, vb, vb, vd, 0.0],
        };
        if series != (0.0, 0.0) {
            let (vds, vgs, _) = behind(
                &network.intrinsic,
                &network.inst,
                network.sign,
                series,
                (vd, vg, vb),
            );
            network.v[SI] = vg - vgs;
            network.v[DI] = network.v[SI] + vds;
        }
        network.settle();
        network
    }

    /// The node the MOSFET's drain, source or body is wired to.
    fn node(&self, node: usize) -> usize {
        match node {
            DI if self.series.0 == 0.0 => D,
            SI if self.series.1 == 0.0 => S,
            BI | SB | DB if self.resistors.is_none() => B,
            _ => node,
        }
    }

    /// The current into the physical drain from the channel.
    fn channel(&self, vds: f64, vgs: f64, vbs: f64) -> (f64, f64) {
        let point = self.intrinsic.evaluate(&self.inst, vds, vgs, vbs).unwrap();
        (point.id, point.isub)
    }

    /// The current leaving each node into the device, apart from the
    /// junctions: the channel, and the substrate current, which enters at the
    /// operating drain and leaves at the body.
    fn currents(&self, [vds, vgs, vbs]: [f64; 3]) -> [f64; 4] {
        let (id, isub) = self.channel(vds, vgs, vbs);
        let point = self.intrinsic.evaluate(&self.inst, vds, vgs, vbs).unwrap();
        let drain = if self.sign * vds >= 0.0 { D } else { S };
        let mut into = [0.0; 4];
        into[D] += id;
        into[S] -= id;
        into[drain] += self.sign * isub;
        into[B] -= self.sign * isub;
        // The leakage stays with its physical terminal.
        for (terminal, leakage) in [(D, point.igidl), (S, point.igisl)] {
            into[terminal] += self.sign * leakage;
            into[B] -= self.sign * leakage;
        }
        into
    }

    /// The junction current from the body side into its terminal, and its
    /// conductance: side 0 is the source junction, 1 the drain junction.
    fn junction(&self, side: usize, voltage: f64) -> (f64, f64) {
        let [vds, vgs, _] = self.biases();
        let vbs = if side == 0 { voltage } else { voltage + vds };
        let point = self.intrinsic.evaluate(&self.inst, vds, vgs, vbs).unwrap();
        let (current, conductance) = if side == 0 {
            (point.ibs, point.gbs)
        } else {
            (point.ibd, point.gbd)
        };
        (self.sign * current, conductance)
    }

    /// The internal node voltages at DC.
    fn settle(&mut self) {
        let Some([rbpb, rbsb, rbps, rbdb, rbpd]) = self.resistors else {
            return;
        };
        for _ in 0..50 {
            let mut y = [[0.0; NODES]; NODES];
            between(&mut y, BI, B, rbpb);
            between(&mut y, SB, B, rbsb);
            between(&mut y, SB, BI, rbps);
            between(&mut y, DB, B, rbdb);
            between(&mut y, DB, BI, rbpd);
            let mut residual =
                [BI, SB, DB].map(|i| (0..NODES).map(|j| y[i][j] * self.v[j]).sum::<f64>());
            let at = [self.v[D], self.v[G], self.v[BI]];
            residual[0] += self.currents(at)[B];
            let mut jacobian = [BI, SB, DB].map(|i| [y[i][BI], y[i][SB], y[i][DB]]);
            for (side, node, terminal) in [(0, SB, S), (1, DB, D)] {
                let (current, conductance) = self.junction(side, self.v[node] - self.v[terminal]);
                residual[node - BI] += current;
                jacobian[node - BI][node - BI] += conductance;
            }
            let step = solve(jacobian, residual);
            for (node, step) in [BI, SB, DB].into_iter().zip(step) {
                self.v[node] -= step;
            }
            if step.iter().all(|s| s.abs() < 1e-12) {
                return;
            }
        }
        panic!("the substrate network did not settle");
    }

    /// The intrinsic biases `vds`, `vgs`, `vbs`.
    fn biases(&self) -> [f64; 3] {
        let source = self.v[self.node(SI)];
        [self.node(DI), G, self.node(BI)].map(|n| self.v[n] - source)
    }

    /// `Im(Y) / (2 pi f)` at the four ports, with `intrinsic` as the
    /// capacitance matrix of the MOSFET.
    fn capacitance(&self, intrinsic: Matrix, frequency: f64) -> Matrix {
        let omega = 2.0 * std::f64::consts::PI * frequency;
        let [vds, vgs, vbs] = self.biases();
        let mut g = [[0.0; NODES]; NODES];
        let mut c = [[0.0; NODES]; NODES];
        // Without the networks the internal nodes are their ports.
        let [bi, sb, db, di, si] = INTERNAL.map(|n| self.node(n));
        for (port, node, ohms) in [(D, di, self.series.0), (S, si, self.series.1)] {
            if ohms != 0.0 {
                between(&mut g, port, node, 1.0 / ohms);
            }
        }
        for (port, capacitance) in [D, S].into_iter().zip(self.diodes) {
            between(&mut c, port, B, capacitance);
        }
        if let Some([rbpb, rbsb, rbps, rbdb, rbpd]) = self.resistors {
            between(&mut g, BI, B, rbpb);
            between(&mut g, SB, B, rbsb);
            between(&mut g, SB, BI, rbps);
            between(&mut g, DB, B, rbdb);
            between(&mut g, DB, BI, rbpd);
        }
        // The conductances of the channel, the substrate current and the
        // leakage, by central differences in the three controlling voltages.
        let h = 1e-6;
        for (k, control) in [di, G, bi].into_iter().enumerate() {
            let mut up = [vds, vgs, vbs];
            let mut down = up;
            up[k] += h;
            down[k] -= h;
            let (up, down) = (self.currents(up), self.currents(down));
            for (terminal, row) in [di, G, si, bi].into_iter().enumerate() {
                let slope = (up[terminal] - down[terminal]) / (2.0 * h);
                g[row][control] += slope;
                g[row][si] -= slope;
            }
        }
        let overlap = self
            .intrinsic
            .overlap_charges(&self.inst, vds, vgs, vbs)
            .unwrap();
        let terminals = [di, G, si, bi];
        for (i, &row) in terminals.iter().enumerate() {
            for (j, &column) in terminals.iter().enumerate() {
                c[row][column] += intrinsic[i][j] + overlap.capacitance[i][j];
            }
        }
        for (side, node, terminal) in [(0, sb, si), (1, db, di)] {
            let voltage = self.v[node] - self.v[terminal];
            let junction = self
                .intrinsic
                .junction_charges(
                    &self.inst,
                    vds,
                    vgs,
                    if side == 0 { voltage } else { voltage + vds },
                )
                .unwrap()[side];
            between(&mut c, node, terminal, junction.capacitance);
            between(&mut g, node, terminal, self.junction(side, voltage).1);
        }
        // Excite one port at a time: solve the internal nodes, as the real
        // system of twice the size, and read the port currents.
        const N: usize = INTERNAL.len();
        let mut port = [[0.0; 4]; 4];
        for j in 0..4 {
            let mut v = [[0.0; NODES]; 2];
            v[0][j] = 1.0;
            let mut a = [[0.0; 2 * N]; 2 * N];
            let mut rhs = [0.0; 2 * N];
            for (row, i) in INTERNAL.into_iter().enumerate() {
                // A node that is a port's here has nothing on it.
                if self.node(i) != i {
                    a[row][row] = 1.0;
                    a[row + N][row + N] = 1.0;
                    continue;
                }
                for (column, k) in INTERNAL.into_iter().enumerate() {
                    a[row][column] = g[i][k];
                    a[row][column + N] = -omega * c[i][k];
                    a[row + N][column] = omega * c[i][k];
                    a[row + N][column + N] = g[i][k];
                }
                rhs[row] = -g[i][j];
                rhs[row + N] = -omega * c[i][j];
            }
            let x = solve(a, rhs);
            for (row, i) in INTERNAL.into_iter().enumerate() {
                v[0][i] = x[row];
                v[1][i] = x[row + N];
            }
            for i in 0..4 {
                let imaginary: f64 = (0..NODES)
                    .map(|k| omega * c[i][k] * v[0][k] + g[i][k] * v[1][k])
                    .sum();
                port[i][j] = imaginary / omega;
            }
        }
        port
    }
}

/// The oracle's intrinsic matrix at one point, in the physical frame, twice
/// over: as it prints it, and with the body column replaced by the derivative
/// of its own charges. The source column closes each row of either. Both are
/// made of the charge reference alone.
struct Intrinsic {
    printed: Matrix,
    derivative: Matrix,
}

impl Intrinsic {
    /// `printed` is `@m[c<i><j>]` of the operating frame and `derivative[i]`
    /// that of `@m[q<i>]` over the intrinsic body, `i` in `dgsb` order.
    fn new(printed: impl Fn(u8, u8) -> f64, derivative: [f64; 4], reverse: bool) -> Self {
        // Below zero drain bias `d` and `s` exchange.
        let physical = |t: u8| operating_to_physical(t, reverse);
        let mut matrices = [[[0.0; 4]; 4]; 2];
        for (row, i) in (*b"dgsb").into_iter().enumerate() {
            for (which, matrix) in matrices.iter_mut().enumerate() {
                let body = if which == 0 {
                    printed(i, b'b')
                } else {
                    derivative[row]
                };
                let [d, g] = [printed(i, b'd'), printed(i, b'g')];
                for (j, value) in [(b'd', d), (b'g', g), (b'b', body), (b's', -d - g - body)] {
                    matrix[physical(i)][physical(j)] = value;
                }
            }
        }
        let [printed, derivative] = matrices;
        Intrinsic {
            printed,
            derivative,
        }
    }
}

fn operating_to_physical(terminal: u8, reverse: bool) -> usize {
    match terminal {
        b'd' if reverse => S,
        b's' if reverse => D,
        b'd' => D,
        b'g' => G,
        b's' => S,
        _ => B,
    }
}

/// The port matrices an excepted entry is judged by.
struct Judged {
    /// The candidate's response.
    ours: Matrix,
    /// The response of the oracle's printed intrinsic terms.
    printed: Matrix,
    /// The raw AC response plus the change the derivatives of the oracle's
    /// charges make in place of its printed terms.
    adjusted: Matrix,
}

/// Judge `candidate` at one point. Only `ours` depends on it: the reference
/// is the oracle's AC response and charge reference through the network,
/// which is held fixed.
fn judge(network: &Network, candidate: Matrix, raw: Matrix, oracle: &Intrinsic) -> Judged {
    let printed = network.capacitance(oracle.printed, 1e6);
    let derivative = network.capacitance(oracle.derivative, 1e6);
    let mut adjusted = raw;
    for i in 0..4 {
        for j in 0..4 {
            adjusted[i][j] += derivative[i][j] - printed[i][j];
        }
    }
    Judged {
        ours: network.capacitance(candidate, 1e6),
        printed,
        adjusted,
    }
}

/// Every entry of the port matrix and of the intrinsic matrix, with the
/// wrapper conducting. The port reference is the raw AC response, except for
/// the entries of a 4.5 card where the printed body column of the oracle is
/// not the derivative of its own charges (`docs/bsim4.md`). There the
/// printed values must explain the raw response through the same network, and
/// this code is held to the raw response plus the change the derivative makes
/// ([`judge`]).
#[test]
fn a_conducting_pinned_wrapper_matches_the_oracle_at_its_ports() {
    let directory = decks_dir().join("charge_ac");
    let mut loaded = Libraries::new();
    for corpus in &CORPORA {
        let name = format!("{}_{}", corpus.set, corpus.pdk);
        let path = directory.join(format!("{name}.sp"));
        let charge_name = format!("{name}_charge");
        // The inventory needs no PDK.
        let source = fs::read_to_string(&path).unwrap();
        assert_deck(&name, &source, &corpus.ac_deck());
        let charge_path = directory.join(format!("{charge_name}.sp"));
        let charge_source = fs::read_to_string(&charge_path).unwrap();
        let charge_reference = charge_path.with_extension("expected");
        let charge_rows = expected(&expected_text(&charge_reference));
        assert_keys(&charge_name, &charge_rows, corpus.charge_keys());
        let charge = oracle_values(&charge_rows, &charge_name);
        assert_deck(&charge_name, &charge_source, &corpus.charge_deck(&charge));
        let reference = path.with_extension("expected");
        let text = expected_text(&reference);
        let rtol = tolerance(&reference, &text);
        let rows = expected(&text);
        assert_keys(&name, &rows, corpus.ac_keys());
        let circuit = parse(&path);
        let Some(library) = load_library(&circuit, &name, &mut loaded) else {
            assert!(!require_pdk(), "{name} requires its pinned PDK");
            eprintln!("skipping {name}: its PDK is not set");
            continue;
        };
        let library = Some(library);
        let value = oracle_values(&rows, &name);
        let checked = checked_geometries(&circuit, &resolve_deck(&circuit, library, &name));
        let mut exceptions = Vec::new();
        let mut network_needed = 0;
        let mut resistors_needed = 0;
        let mut diodes_needed = 0;
        for (point, (cell, _, _, release), bias) in corpus.points() {
            let device = &format!("x{point}");
            let number = &device[1..];
            let first = circuit
                .devices
                .iter()
                .find(|d| d.name[1..] == format!("{number}d"))
                .unwrap_or_else(|| panic!("{name}: no copy of {device}"));
            let [found] = <[Resolved; 1]>::try_from(resolve(&circuit, library, &name, first))
                .unwrap_or_else(|_| panic!("{name}: {device} holds more than one MOSFET"));
            // The resistors of a `_dss` block read the voltage across
            // themselves at zero coefficients.
            let ohms: [f64; 4] = std::array::from_fn(|k| {
                found.series[k].as_ref().map_or(0.0, |wired| {
                    wired
                        .ohms_at(circuit.temp, &|_: &str| 0.0)
                        .unwrap_or_else(|e| panic!("{name}: {device}: {e}"))
                })
            });
            assert!(
                ohms[1] == 0.0 && ohms[3] == 0.0,
                "{name}: {device}: {ohms:?}"
            );
            for terminal in [ohms[0], ohms[2]] {
                assert_eq!(
                    terminal > 0.0,
                    corpus.resistive(),
                    "{name}: {device}: {ohms:?}"
                );
            }
            assert_eq!(found.params.release, release, "{name}: {device}");
            let mut network = Network::new(&found, &checked, bias, (ohms[0], ohms[2]));
            let sign = network.sign;
            let ports = network.ports;
            network.diodes = block_diodes(cell, sign, ports, circuit.temp);
            let [vds, vgs, vbs] = network.biases();
            let terminals = network
                .intrinsic
                .terminal_charges(&network.inst, vds, vgs, vbs)
                .unwrap();
            let reverse = sign * vds < 0.0;

            // The intrinsic charges and matrix. The oracle prints the
            // operating frame: below zero drain bias `d` and `s` exchange.
            let physical = |t: u8| operating_to_physical(t, reverse);
            let middle = format!("{device}m");
            // Behind resistors the stepped copies are of another cell, at the
            // oracle's intrinsic biases: this code solves the same ones, and
            // the two cells hold the same charges there.
            if corpus.resistive() {
                let solved = format!("{device}o");
                for (v, got) in [("vds", vds), ("vgs", vgs), ("vbs", vbs)] {
                    let what = format!("{charge_name} @{solved}[{v}]");
                    hold(&what, sign * got, charge(&solved, v), 1e-9, 1e-6);
                }
                for q in ["qd", "qg", "qs", "qb"] {
                    let what = format!("{charge_name} @{solved}[{q}] against {middle}");
                    let (got, want) = (charge(&middle, q), charge(&solved, q));
                    hold(&what, got, want, CHARGE_FLOOR, 1e-6);
                }
            }
            let at_step = |suffix: &str, q: &str| charge(&format!("{device}{suffix}"), q);
            // The step of the intrinsic body, as the oracle solved it: the
            // substrate network keeps it from the step at the port.
            let step = at_step("h", "vbs") - at_step("l", "vbs");
            assert!(
                (step / (2.0 * BODY_STEP) - 1.0).abs() < 1e-2,
                "{name}: {device}: a body step of {step:e} V"
            );
            let mut derivative = [0.0; 4];
            for (row, i) in (*b"dgsb").into_iter().enumerate() {
                let q = format!("q{}", i as char);
                let observable = terminal_observable(&terminals, &q, sign, reverse);
                hold(
                    &format!("{charge_name} @{device}[{q}]"),
                    observable.0,
                    charge(&middle, &q),
                    observable.1,
                    rtol,
                );
                for j in *b"dgb" {
                    let column = format!("c{}{}", i as char, j as char);
                    let (got, floor) = terminal_observable(&terminals, &column, sign, reverse);
                    let want = if j == b'b' {
                        derivative[row] = (at_step("h", &q) - at_step("l", &q)) / step;
                        derivative[row]
                    } else {
                        charge(&middle, &column)
                    };
                    let what = format!("{charge_name} @{device}[{column}]");
                    hold(&what, got, want, floor, rtol);
                }
                // The source column closes the row on the other three.
                let (got, floor) =
                    terminal_observable(&terminals, &format!("c{}s", i as char), sign, reverse);
                let closed = -derivative[row]
                    - (*b"dg")
                        .map(|j| {
                            let column = format!("c{}{}", i as char, j as char);
                            // `csd` and `csg` are printed, `css` is not.
                            charge(&middle, &column)
                        })
                        .iter()
                        .sum::<f64>();
                let what = format!("{charge_name} @{device}[c{}s]", i as char);
                hold(&what, got, closed, floor, rtol);
            }
            let oracle = Intrinsic::new(
                |i, j| charge(&middle, &format!("c{}{}", i as char, j as char)),
                derivative,
                reverse,
            );
            let raw: Matrix = std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    value(
                        device,
                        &format!("c{}{}", b"dgsb"[i] as char, b"dgsb"[j] as char),
                    )
                })
            });
            let judged = judge(&network, terminals.capacitance, raw, &oracle);
            let ours = judged.ours;
            // A candidate 5 % off moves no reference, and misses each one.
            let off = terminals.capacitance.map(|row| row.map(|c| 1.05 * c));
            let perturbed = judge(&network, off, raw, &oracle);
            assert_eq!(perturbed.printed, judged.printed, "{name}: {device}");
            assert_eq!(perturbed.adjusted, judged.adjusted, "{name}: {device}");
            // The oracle's printed body column is not the derivative of its
            // own charges at a point with an exception.
            if corpus.exceptions.iter().any(|&(n, _)| n == point) {
                let column = physical(b'b');
                assert!(
                    (0..4).any(|i| error(
                        oracle.printed[i][column],
                        oracle.derivative[i][column],
                        CAPACITANCE_FLOOR
                    ) > rtol),
                    "{name}: {device}: the oracle agrees with itself"
                );
                if std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some() {
                    for i in *b"dgsb" {
                        let row = physical(i);
                        eprintln!(
                            "body {name} {device} c{}b printed {:.6} derivative {:.6}",
                            i as char,
                            oracle.printed[row][column] * 1e15,
                            oracle.derivative[row][column] * 1e15,
                        );
                    }
                }
            }
            // The control: the same device with every internal node at the
            // body port.
            let resistors = network.resistors.take();
            let without = network.capacitance(terminals.capacitance, 1e6);
            network.resistors = resistors;
            let series = std::mem::take(&mut network.series);
            let shorted = network.capacitance(terminals.capacitance, 1e6);
            network.series = series;
            let diodes = std::mem::take(&mut network.diodes);
            let bare = network.capacitance(terminals.capacitance, 1e6);
            network.diodes = diodes;
            for i in 0..4 {
                for j in 0..4 {
                    let entry = format!("c{}{}", b"dgsb"[i] as char, b"dgsb"[j] as char);
                    let raw = raw[i][j];
                    let misses = |got: f64| error(got, raw, CAPACITANCE_FLOOR) > rtol;
                    let what = format!("{name} @{device}[{entry}]");
                    let listed_entry = corpus
                        .exceptions
                        .iter()
                        .any(|&(n, e)| n == point && e == entry);
                    network_needed += usize::from(!listed_entry && misses(without[i][j]));
                    resistors_needed += usize::from(!listed_entry && misses(shorted[i][j]));
                    diodes_needed += usize::from(!listed_entry && misses(bare[i][j]));
                    if !listed_entry {
                        hold(&what, ours[i][j], raw, CAPACITANCE_FLOOR, rtol);
                        continue;
                    }
                    assert!(misses(ours[i][j]), "{what}: a stale exception");
                    assert_eq!(found.params.release, Release::Bsim45, "{what}");
                    assert!(j == B || j == physical(b's'), "{what}: its column");
                    // The printed values explain the raw response, and this
                    // code meets the response with the derivative.
                    let explains = format!("{what}, from the printed values");
                    hold(
                        &explains,
                        judged.printed[i][j],
                        raw,
                        CAPACITANCE_FLOOR,
                        rtol,
                    );
                    let adjusted = judged.adjusted[i][j];
                    let what = format!("{what}, adjusted");
                    hold(&what, ours[i][j], adjusted, CAPACITANCE_FLOOR, rtol);
                    assert!(
                        error(perturbed.ours[i][j], adjusted, CAPACITANCE_FLOOR) > rtol,
                        "{what}: a perturbed candidate meets it"
                    );
                    exceptions.push((point, entry.clone()));
                    if std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some() {
                        eprintln!(
                            "exception {name} {device} {entry} raw {:.6} printed {:.6} \
                             adjusted {:.6} raw-residual {:.1e} adjusted-residual {:.1e}",
                            raw * 1e15,
                            judged.printed[i][j] * 1e15,
                            adjusted * 1e15,
                            error(ours[i][j], raw, CAPACITANCE_FLOOR),
                            error(ours[i][j], adjusted, CAPACITANCE_FLOOR)
                        );
                    }
                }
            }
        }
        // Every listed entry was met, each once.
        let listed: Vec<_> = corpus
            .exceptions
            .iter()
            .map(|&(n, e)| (n, e.to_string()))
            .collect();
        exceptions.sort();
        let mut sorted = listed;
        sorted.sort();
        assert_eq!(exceptions, sorted, "{name}");
        // The entries that hold only with the network: without it they miss.
        assert_eq!(network_needed, corpus.network_needed, "{name}");
        assert_eq!(resistors_needed, corpus.resistors_needed, "{name}");
        assert_eq!(diodes_needed, corpus.diodes_needed, "{name}");
    }
}
