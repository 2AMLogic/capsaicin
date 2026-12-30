//! The capacitance a conducting wrapper shows at its four ports: the
//! intrinsic device, its overlap and junction capacitances and its
//! conductances on the substrate-resistance network, reduced to drain, gate,
//! source and body.
//!
//! The network is the one `Dc::evaluate` solves for (`docs/bsim4.md`): `rbpb`
//! from the intrinsic body to the body port and, on each side, a junction
//! node between `rbsb` or `rbdb` and `rbps` or `rbpd`. The assembly here is
//! test code; the block that stamps it into a circuit is #122.

use super::*;

const D: usize = 0;
const G: usize = 1;
const S: usize = 2;
const B: usize = 3;
/// The intrinsic body, and the body sides of the source and drain junctions.
/// Without the network the three are the body port.
const BI: usize = 4;
const SB: usize = 5;
const DB: usize = 6;
const NODES: usize = 7;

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
    /// The voltages of all the nodes against the source port.
    v: [f64; NODES],
}

impl Network {
    fn new(fet: &Resolved, checked: &HashMap<String, [f64; 3]>, bias: [f64; 3]) -> Self {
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
            v: [vd, vg, 0.0, vb, vb, vb, vb],
        };
        network.settle();
        network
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
        let vds = self.v[D];
        let vbs = if side == 0 { voltage } else { voltage + vds };
        let point = self
            .intrinsic
            .evaluate(&self.inst, vds, self.v[G], vbs)
            .unwrap();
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
        let body = if self.resistors.is_some() {
            self.v[BI]
        } else {
            self.ports[B]
        };
        [self.v[D], self.v[G], body]
    }

    /// `Im(Y) / (2 pi f)` at the four ports, with `intrinsic` as the
    /// capacitance matrix of the MOSFET.
    fn capacitance(&self, intrinsic: Matrix, frequency: f64) -> Matrix {
        let omega = 2.0 * std::f64::consts::PI * frequency;
        let [vds, vgs, vbs] = self.biases();
        let mut g = [[0.0; NODES]; NODES];
        let mut c = [[0.0; NODES]; NODES];
        // Without the network the three internal nodes are the body port.
        let [bi, sb, db] = if self.resistors.is_some() {
            [BI, SB, DB]
        } else {
            [B; 3]
        };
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
        for (k, control) in [D, G, bi].into_iter().enumerate() {
            let mut up = [vds, vgs, vbs];
            let mut down = up;
            up[k] += h;
            down[k] -= h;
            let (up, down) = (self.currents(up), self.currents(down));
            for (terminal, row) in [D, G, S, bi].into_iter().enumerate() {
                let slope = (up[terminal] - down[terminal]) / (2.0 * h);
                g[row][control] += slope;
                g[row][S] -= slope;
            }
        }
        let overlap = self
            .intrinsic
            .overlap_charges(&self.inst, vds, vgs, vbs)
            .unwrap();
        let terminals = [D, G, S, bi];
        for (i, &row) in terminals.iter().enumerate() {
            for (j, &column) in terminals.iter().enumerate() {
                c[row][column] += intrinsic[i][j] + overlap.capacitance[i][j];
            }
        }
        for (side, node, terminal) in [(0, sb, S), (1, db, D)] {
            let voltage =
                self.v[if self.resistors.is_some() { node } else { B }] - self.v[terminal];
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
        let mut port = [[0.0; 4]; 4];
        for j in 0..4 {
            let mut v = [[0.0; NODES]; 2];
            v[0][j] = 1.0;
            if self.resistors.is_some() {
                let mut a = [[0.0; 6]; 6];
                let mut rhs = [0.0; 6];
                for (row, i) in [BI, SB, DB].into_iter().enumerate() {
                    for (column, k) in [BI, SB, DB].into_iter().enumerate() {
                        a[row][column] = g[i][k];
                        a[row][column + 3] = -omega * c[i][k];
                        a[row + 3][column] = omega * c[i][k];
                        a[row + 3][column + 3] = g[i][k];
                    }
                    rhs[row] = -g[i][j];
                    rhs[row + 3] = -omega * c[i][j];
                }
                let x = solve(a, rhs);
                v[0][BI..].copy_from_slice(&x[..3]);
                v[1][BI..].copy_from_slice(&x[3..]);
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

/// Every entry of the port matrix and of the intrinsic matrix, with the
/// wrapper conducting. The port reference is the raw AC response, except for
/// the entries of a 4.5 card where the printed body column of the oracle is
/// not the derivative of its own charges (`docs/bsim4.md`). There the
/// printed values must explain the raw response through the same network, and
/// the response with the derivative is what this code is held to.
#[test]
fn a_conducting_pinned_wrapper_matches_the_oracle_at_its_ports() {
    let directory = decks_dir().join("charge_ac");
    let mut loaded = Libraries::new();
    // The entries that carry the discrepancy, at the body and at the
    // operating source.
    for (pdk, expected_exceptions, expected_network_needed) in
        [("sky130", (14, 7), 64), ("gf180mcu", (3, 3), 0)]
    {
        let name = format!("conducting_{pdk}");
        let path = directory.join(format!("{name}.sp"));
        let circuit = parse(&path);
        let Some(library) = load_library(&circuit, &name, &mut loaded) else {
            assert!(!require_pdk(), "{name} requires its pinned PDK");
            eprintln!("skipping {name}: its PDK is not set");
            continue;
        };
        let library = Some(library);
        let reference = path.with_extension("expected");
        let text = expected_text(&reference);
        let rtol = tolerance(&reference, &text);
        let rows = expected(&text);
        let value = oracle_values(&rows, &name);
        let charge_name = format!("{name}_charge");
        let charge_reference = directory.join(format!("{charge_name}.expected"));
        let charge_rows = expected(&expected_text(&charge_reference));
        let charge = oracle_values(&charge_rows, &charge_name);
        let checked = checked_geometries(&circuit, &resolve_deck(&circuit, library, &name));
        let source = fs::read_to_string(&path).unwrap();
        let (mut points, mut ports, mut exceptions) = (0, 0, (0, 0));
        let mut network_needed = 0;
        for line in source.lines() {
            let Some(line) = line.strip_prefix("* device ") else {
                continue;
            };
            let mut fields = line.split_whitespace();
            let device = fields.next().unwrap();
            fields.next().expect("the model");
            let bias = [(); 3].map(|()| spice_number(fields.next().unwrap()));
            let number = &device[1..];
            let first = circuit
                .devices
                .iter()
                .find(|d| d.name[1..] == format!("{number}d"))
                .unwrap_or_else(|| panic!("{name}: no copy of {device}"));
            let [found] = <[Resolved; 1]>::try_from(resolve(&circuit, library, &name, first))
                .unwrap_or_else(|_| panic!("{name}: {device} holds more than one MOSFET"));
            for wired in found.series.iter().flatten() {
                let ohms = wired
                    .ohms_at(circuit.temp, &|_: &str| 0.0)
                    .unwrap_or_else(|e| panic!("{name}: {device}: {e}"));
                assert!(ohms == 0.0, "{name}: {device} has {ohms} ohm on a terminal");
            }
            let mut network = Network::new(&found, &checked, bias);
            let sign = network.sign;
            let [vds, vgs, vbs] = network.biases();
            let terminals = network
                .intrinsic
                .terminal_charges(&network.inst, vds, vgs, vbs)
                .unwrap();
            let reverse = sign * vds < 0.0;

            // The intrinsic charges and matrix. The oracle prints the
            // operating frame: below zero drain bias `d` and `s` exchange.
            let physical = |t: u8| match t {
                b'd' if reverse => S,
                b's' if reverse => D,
                b'd' => D,
                b'g' => G,
                b's' => S,
                _ => B,
            };
            let middle = format!("{device}m");
            let at_step = |suffix: &str, q: &str| charge(&format!("{device}{suffix}"), q);
            // `vb` of the deck, in the n-channel frame: the body steps of
            // 1e-4 V of `update_ac.py`.
            let step = 2e-4;
            // The printed body column less the derivative of the charges.
            let mut difference = [[0.0; 4]; 4];
            let mut derivative = [0.0; 4];
            for (row, i) in (*b"dgsb").into_iter().enumerate() {
                let q = format!("q{}", i as char);
                let observable = terminal_observable(&terminals, &q, sign, reverse);
                check(
                    &charge_name,
                    device,
                    &q,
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
                    check(&charge_name, device, &column, got, want, floor, rtol);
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
                check(
                    &charge_name,
                    device,
                    &format!("c{}s", i as char),
                    got,
                    closed,
                    floor,
                    rtol,
                );
            }
            for (row, i) in (*b"dgb").into_iter().enumerate() {
                let row = [0, 1, 3][row];
                let printed = charge(&middle, &format!("c{}b", i as char));
                difference[physical(i)][B] = printed - derivative[row];
            }
            // The rows of the device sum to zero, and so do the columns.
            let source_row = physical(b's');
            difference[source_row][B] =
                -(difference[physical(b'd')][B] + difference[G][B] + difference[B][B]);
            for row in &mut difference {
                row[physical(b's')] = -row[B];
            }

            let ours = network.capacitance(terminals.capacitance, 1e6);
            let mut printed = terminals.capacitance;
            for (row, add) in printed.iter_mut().zip(difference) {
                for (value, add) in row.iter_mut().zip(add) {
                    *value += add;
                }
            }
            let printed = network.capacitance(printed, 1e6);
            // The control: the same device with every internal node at the
            // body port.
            let resistors = network.resistors.take();
            let without = network.capacitance(terminals.capacitance, 1e6);
            network.resistors = resistors;
            for i in 0..4 {
                for j in 0..4 {
                    let entry = format!("c{}{}", b"dgsb"[i] as char, b"dgsb"[j] as char);
                    let raw = value(device, &entry);
                    let close =
                        |got: f64| (got - raw).abs() <= rtol * raw.abs().max(CAPACITANCE_FLOOR);
                    ports += 1;
                    if close(ours[i][j]) {
                        network_needed += usize::from(!close(without[i][j]));
                        continue;
                    }
                    assert_eq!(
                        found.params.release,
                        Release::Bsim45,
                        "{name}: {device} {entry}: {:e} against {raw:e}",
                        ours[i][j]
                    );
                    // Unexplained residuals fail here.
                    check(
                        &name,
                        device,
                        &entry,
                        printed[i][j],
                        raw,
                        CAPACITANCE_FLOOR,
                        rtol,
                    );
                    if j == B {
                        exceptions.0 += 1;
                    } else {
                        assert_eq!(j, physical(b's'), "{name}: {device} {entry}");
                        exceptions.1 += 1;
                    }
                }
            }
            points += 1;
        }
        assert_eq!((points, ports), (4 * 7, 4 * 7 * 16), "{name}");
        assert_eq!(exceptions, expected_exceptions, "{name}");
        // The entries that hold only with the network: without it they miss.
        assert_eq!(network_needed, expected_network_needed, "{name}");
    }
}
