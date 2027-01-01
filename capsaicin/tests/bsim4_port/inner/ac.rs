//! The port capacitances and conductances of the cells with a node inside,
//! against an AC analysis of the whole cell. Each wrapper's network and the
//! cell's own resistors and capacitors are stamped on the cell's nodes, and
//! the nodes that are not ports are solved for at each frequency.
//!
//! The decks `<group>_ac.sp` are written by `inner_ac` of `update_rf_cells.py`.

use super::super::cells::POINTS;
use super::super::rf::{misses, rf_network, FetOracle, CONDUCTANCE_FLOOR, FREQUENCIES};
use super::*;
use capsaicin_netlist::expr;
use capsaicin_netlist::source::FileId;
use std::collections::BTreeSet;

/// The port entries that miss the raw AC response and are held to the
/// adjusted reference (`docs/bsim4.md`): deck, point and entry.
const EXCEPTIONS: [(&str, usize, &str); 43] = [
    ("rf_sky130_inner", 4, "gs_s_hf"),
    ("rf_sky130_inner", 6, "gs_s_hf"),
    ("rf_sky130_inner", 7, "ggate_source_hf"),
    ("rf_sky130_inner", 8, "cdrain_drain"),
    ("rf_sky130_inner", 8, "cdrain_gate"),
    ("rf_sky130_inner", 8, "cdrain_source"),
    ("rf_sky130_inner", 8, "cgate_drain"),
    ("rf_sky130_inner", 8, "cgate_gate"),
    ("rf_sky130_inner", 8, "cgate_source"),
    ("rf_sky130_inner", 8, "csource_drain"),
    ("rf_sky130_inner", 8, "csource_gate"),
    ("rf_sky130_inner", 8, "csource_source"),
    ("rf_sky130_inner", 8, "cgate_drain_hf"),
    ("rf_sky130_inner", 8, "ggate_drain_hf"),
    ("rf_sky130_inner", 8, "cgate_gate_hf"),
    ("rf_sky130_inner", 8, "ggate_gate_hf"),
    ("rf_sky130_inner", 8, "cgate_source_hf"),
    ("rf_sky130_inner", 8, "ggate_source_hf"),
    ("rf_sky130_inner", 8, "csource_drain_hf"),
    ("rf_sky130_inner", 8, "csource_gate_hf"),
    ("rf_sky130_inner", 8, "csource_source_hf"),
    ("rf_sky130_inner_af", 1, "gg_b_hf"),
    ("rf_sky130_inner_af", 3, "gg_b_hf"),
    ("rf_sky130_inner_af", 5, "cd_b"),
    ("rf_sky130_inner_af", 5, "cd_b_hf"),
    ("rf_sky130_inner_af", 5, "gg_b_hf"),
    ("rf_sky130_inner_af", 7, "gg_b_hf"),
    ("rf_sky130_inner_af", 9, "cd_b"),
    ("rf_sky130_inner_af", 9, "cd_b_hf"),
    ("rf_sky130_inner_af", 9, "gg_b_hf"),
    ("rf_sky130_inner_af", 11, "gg_b_hf"),
    ("rf_sky130_inner_af", 13, "cd_b"),
    ("rf_sky130_inner_af", 13, "cd_b_hf"),
    ("rf_sky130_inner_af", 13, "gg_b_hf"),
    ("rf_sky130_inner_af", 25, "cg_b"),
    ("rf_sky130_inner_af", 25, "cg_b_hf"),
    ("rf_sky130_inner_af", 25, "gg_b_hf"),
    ("rf_sky130_inner_af", 27, "cg_b"),
    ("rf_sky130_inner_af", 27, "cg_b_hf"),
    ("rf_sky130_inner_af", 27, "gg_b_hf"),
    ("rf_sky130_inner_af", 29, "cg_b"),
    ("rf_sky130_inner_af", 29, "cg_b_hf"),
    ("rf_sky130_inner_af", 29, "gg_b_hf"),
];

/// How far a bias a comparison is built from may sit from the operating point
/// the AC run saved for the copy compared, in volts. The AC decks pin every
/// node the cell does not bias at the DC deck's voltage, so on the cells whose
/// ports carry current the two runs agree to `3.4e-11 V` at the terminals and
/// `1.8e-7 V` on the `vbs` of a pinned node.
const OPERATING_POINT_TOLERANCE: f64 = 1e-6;

/// The same for the intrinsic bias a wrapper's model is evaluated at, which
/// its network solves for: `intrinsic_oracle` and the standalone deck hold
/// that solve to the oracle's printed bias within `1e-6` relative, and this
/// allows that band on top of the difference above.
const SOLVED_BIAS_TOLERANCE: f64 = 1e-5;

/// The drift the regression check adds to one recorded bias of every copy: an
/// error shared by all the excitations of a cell, which a comparison between
/// its copies cannot see.
const SHARED_DRIFT: f64 = 1e-3;

/// What `compare_group` has read of a deck pair.
pub(super) struct Group<'a> {
    pub name: &'a str,
    pub cells: &'a [Cell],
    /// Each wrapper in the cells and the number of its standalone copies.
    pub uses: &'a [(&'a Inside, usize)],
    pub circuit: &'a Deck,
    pub library: Option<&'a Library>,
    pub checked: &'a HashMap<String, [f64; 3]>,
    /// The DC reference.
    pub dc: &'a dyn Fn(&str, &str) -> f64,
    pub charge: &'a dyn Fn(&str, &str) -> f64,
    pub charge_name: &'a str,
    pub rtol: f64,
}

/// A linear element of a cell between two of its nodes.
enum Element {
    Resistor([usize; 2], f64),
    Capacitor([usize; 2], f64),
}

/// A cell at one of `POINTS`: its nodes, the ports first, and what is on them.
struct Assembly {
    ports: usize,
    nodes: Vec<String>,
    /// The nodes each wrapper's `d`, `g`, `s` and `b` are on, and its place in
    /// the wrappers of the group.
    wrappers: Vec<([usize; 4], usize)>,
    elements: Vec<Element>,
}

impl Assembly {
    fn node(&mut self, name: &str) -> usize {
        let name = name.to_ascii_lowercase();
        self.nodes
            .iter()
            .position(|n| *n == name)
            .unwrap_or_else(|| {
                self.nodes.push(name);
                self.nodes.len() - 1
            })
    }

    /// `[G, C]` at 1 MHz and `[G, C]` at 1 GHz between the ports, in the
    /// order the cell declares them, with `intrinsic` as the capacitance
    /// matrix of each wrapper's MOSFET.
    /// Without `free`, those nodes are at AC ground instead, the control.
    fn responses(
        &self,
        parts: &[Part],
        intrinsic: &dyn Fn(&Part) -> Matrix,
        free: bool,
    ) -> [Matrix; 4] {
        let [[g, c], [g_hf, c_hf]] = [FREQUENCIES[0].1, FREQUENCIES[1].1].map(|frequency| {
            let omega = 2.0 * std::f64::consts::PI * frequency;
            let n = self.nodes.len();
            let mut g = vec![vec![0.0; n]; n];
            let mut c = vec![vec![0.0; n]; n];
            for &(nodes, wrapper) in &self.wrappers {
                let part = &parts[wrapper];
                let [real, imaginary] = part.network.admittance(intrinsic(part), frequency);
                for (i, &row) in nodes.iter().enumerate() {
                    for (j, &column) in nodes.iter().enumerate() {
                        g[row][column] += real[i][j];
                        c[row][column] += imaginary[i][j];
                    }
                }
            }
            for element in &self.elements {
                let (matrix, [a, b], value) = match *element {
                    Element::Resistor(nodes, ohms) => (&mut g, nodes, 1.0 / ohms),
                    Element::Capacitor(nodes, farads) => (&mut c, nodes, farads),
                };
                matrix[a][a] += value;
                matrix[b][b] += value;
                matrix[a][b] -= value;
                matrix[b][a] -= value;
            }
            if !free {
                g.truncate(self.ports);
                c.truncate(self.ports);
            }
            reduce(self.ports, omega, &g, &c)
        });
        [g, c, g_hf, c_hf]
    }
}

/// `Re(Y)` and `Im(Y) / omega` between the first `ports` nodes of `g + j omega
/// c`, the others left free: a port is driven by 1 V with the other ports at
/// AC ground.
fn reduce(ports: usize, omega: f64, g: &[Vec<f64>], c: &[Vec<f64>]) -> [Matrix; 2] {
    let n = g.len();
    let free = n - ports;
    let mut port = [[[0.0; 4]; 4]; 2];
    for j in 0..ports {
        // The complex system of the free nodes as a real one of twice the size.
        let mut a = vec![vec![0.0; 2 * free + 1]; 2 * free];
        for row in 0..free {
            let i = ports + row;
            for column in 0..free {
                let k = ports + column;
                a[row][column] = g[i][k];
                a[row][column + free] = -omega * c[i][k];
                a[row + free][column] = omega * c[i][k];
                a[row + free][column + free] = g[i][k];
            }
            a[row][2 * free] = -g[i][j];
            a[row + free][2 * free] = -omega * c[i][j];
        }
        for k in 0..2 * free {
            let pivot = (k..2 * free)
                .max_by(|&x, &y| a[x][k].abs().total_cmp(&a[y][k].abs()))
                .unwrap();
            a.swap(k, pivot);
            assert!(a[k][k] != 0.0, "a singular network");
            let above = a[k].clone();
            for row in a.iter_mut().skip(k + 1) {
                let factor = row[k] / above[k];
                for (value, above) in row.iter_mut().zip(&above).skip(k) {
                    *value -= factor * above;
                }
            }
        }
        let mut x = vec![0.0; 2 * free];
        for k in (0..2 * free).rev() {
            let known: f64 = (k + 1..2 * free).map(|l| a[k][l] * x[l]).sum();
            x[k] = (a[k][2 * free] - known) / a[k][k];
        }
        for i in 0..ports {
            let mut real = g[i][j];
            let mut imaginary = omega * c[i][j];
            for column in 0..free {
                let (k, re, im) = (ports + column, x[column], x[column + free]);
                real += g[i][k] * re - omega * c[i][k] * im;
                imaginary += omega * c[i][k] * re + g[i][k] * im;
            }
            port[0][i][j] = real;
            port[1][i][j] = imaginary / omega;
        }
    }
    port
}

/// One wrapper's network and the oracle's intrinsic matrices.
struct Part {
    network: Network,
    fet: FetOracle,
}

/// The names of the `.param` lines and the resistors and capacitors of the
/// cell, as `(name, expression)` and as the element lines.
fn parameters(root: &Path, cell: &Cell) -> Vec<(String, String)> {
    let path = match &cell.file {
        Some(file) => root.join(file),
        None => {
            let (device, _) = cell
                .name
                .trim_start_matches("sky130_fd_pr__")
                .split_once("_aF")
                .expect("an aF cell of the library");
            root.join(format!("cells/{device}/sky130_fd_pr__{device}.pm3.spice"))
        }
    };
    let mut inside = false;
    let mut out = Vec::new();
    for line in super::super::cells::logical_lines(&path) {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[0].to_ascii_lowercase().as_str() {
            ".subckt" => inside = words[1] == cell.name,
            ".ends" => inside = false,
            ".param" if inside => out.extend(words[1..].iter().map(|word| {
                let (name, value) = word.split_once('=').expect("name=value");
                (name.to_ascii_lowercase(), value.to_string())
            })),
            _ => {}
        }
    }
    out
}

/// The nodes of a cell that only gates, or only bodies, of its wrappers
/// reach, each with that terminal's observable: no current, or only leakage,
/// sets their voltage.
fn pinned_nodes(cell: &Cell) -> Vec<(String, &'static str)> {
    // Each node with the terminals on it; `None` is a resistor or capacitor.
    let mut uses: Vec<(String, BTreeSet<Option<usize>>)> = Vec::new();
    for words in &cell.body {
        let wrapper = words[0].starts_with(['x', 'X']);
        let nodes = if wrapper { &words[1..5] } else { &words[1..3] };
        for (t, node) in nodes.iter().enumerate() {
            let node = node.to_ascii_lowercase();
            let terminal = wrapper.then_some(t);
            match uses.iter_mut().find(|(n, _)| *n == node) {
                Some((_, terminals)) => {
                    terminals.insert(terminal);
                }
                None => uses.push((node, BTreeSet::from([terminal]))),
            }
        }
    }
    let port = |node: &str| cell.ports.iter().any(|p| p.eq_ignore_ascii_case(node));
    uses.into_iter()
        .filter(|(node, _)| !port(node))
        .filter_map(|(node, terminals)| {
            let only = |t| terminals == BTreeSet::from([Some(t)]);
            let kind = if only(G) {
                "vg"
            } else if only(B) {
                "vb"
            } else {
                return None;
            };
            Some((node, kind))
        })
        .collect()
}

/// The value of an expression of a cell: its parameters, the library's and
/// the temperature.
fn value(text: &str, local: &HashMap<String, f64>, library: &Library, what: &str) -> f64 {
    struct Scope<'a>(&'a HashMap<String, f64>, &'a Library);
    impl expr::ParamScope for Scope<'_> {
        fn lookup(&self, name: &str) -> Option<f64> {
            self.0.get(name).copied().or_else(|| self.1.global(name))
        }
    }
    let text = text.trim_start_matches('{').trim_end_matches('}');
    let parsed = expr::parse_at(text, FileId::default(), 0)
        .unwrap_or_else(|e| panic!("{what}: {text}: {e:?}"));
    let file = capsaicin_netlist::source::SourceFile::new(FileId::default(), what, text.into());
    parsed
        .eval(&Scope(local, library), &file)
        .unwrap_or_else(|e| panic!("{what}: {text}: {e}"))
}

/// Terminal voltages relative to the source and intrinsic biases in the
/// physical frame, from either the DC or the AC operating point.
fn saved_biases(reference: &dyn Fn(&str, &str) -> f64, copy: &str, sign: f64) -> [[f64; 3]; 2] {
    let at = |kind: &str| {
        let value = reference(copy, kind);
        assert!(value.is_finite(), "@{copy}[{kind}]: nonfinite bias {value}");
        value
    };
    let source = at("vs");
    [
        ["vd", "vg", "vb"].map(|k| ten_digits(at(k) - source)),
        ["vds", "vgs", "vbs"].map(|k| sign * at(k)),
    ]
}

/// Compare one wrapper's DC inputs and solved intrinsic bias with the
/// operating point saved for this excitation of the cell.
fn wrapper_bias_misses(
    cell: &str,
    copy: &str,
    sign: f64,
    dc: impl Fn(&str) -> f64,
    solved: [f64; 3],
    ac: &dyn Fn(&str, &str) -> f64,
) -> Vec<String> {
    let mut misses = Vec::new();
    let mut check = |what: &str, used: f64, want: f64, tolerance: f64| {
        if !used.is_finite() || !want.is_finite() || (used - want).abs() > tolerance {
            misses.push(format!(
                "{copy} {what} ({cell}): {want:.9e} in the AC run, \
                 {used:.9e} used, tolerance {tolerance:.0e} V"
            ));
        }
    };
    for kind in ["vd", "vg", "vs", "vb", "vds", "vgs", "vbs"] {
        check(kind, dc(kind), ac(copy, kind), OPERATING_POINT_TOLERANCE);
    }
    for (kind, used) in ["vds", "vgs", "vbs"].into_iter().zip(solved) {
        let what = format!("{kind} the network solves for");
        check(&what, used, sign * ac(copy, kind), SOLVED_BIAS_TOLERANCE);
    }
    misses
}

#[test]
fn a_nonfinite_bias_identifies_the_copy_and_observable() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let ac = |copy: &str, kind: &str| match (copy, kind) {
            ("x8_0_0", "vbs") => invalid,
            _ => 0.0,
        };
        let misses = wrapper_bias_misses("mcM04", "x8_0_0", -1.0, |_| 0.0, [0.0; 3], &ac);
        assert_eq!(misses.len(), 2, "{invalid}: {misses:?}");
        assert!(misses[0].starts_with("x8_0_0 vbs (mcM04)"));
        assert!(misses[1].starts_with("x8_0_0 vbs the network solves for (mcM04)"));

        // The inputs and the network's solution must also be finite.
        let dc = |kind: &str| if kind == "vb" { invalid } else { 0.0 };
        let solved = [0.0, invalid, 0.0];
        let misses = wrapper_bias_misses("mcM04", "x8_1_0", -1.0, dc, solved, &ac);
        assert_eq!(misses.len(), 2, "{invalid}: {misses:?}");
        assert!(misses[0].starts_with("x8_1_0 vb (mcM04)"));
        assert!(misses[1].starts_with("x8_1_0 vgs the network solves for (mcM04)"));
    }
}

impl Group<'_> {
    /// The AC deck: the DC deck's cells, one copy for each driven port.
    fn deck(&self, af: bool) -> Vec<String> {
        let files: Vec<String> = self.cells.iter().filter_map(|c| c.file.clone()).collect();
        let mut lines = head(
            "* The admittance of the pinned sky130 RF cells with a node inside, by AC",
            af,
            &files,
        );
        lines.insert(
            1,
            "* analysis at 1 MHz and 1 GHz, and the operating point of each copy.".into(),
        );
        lines.insert(
            3,
            "* C[i][j] = -imag(i(v<i>)) / (2 pi f), G[i][j] = -real(i(v<i>)), port j driven."
                .into(),
        );
        let points = self.cells.iter().flat_map(|c| POINTS.map(|bias| (c, bias)));
        for (n, (cell, [vd, vg, vb])) in points.enumerate() {
            let n = n + 1;
            let name = &cell.name;
            let sign = if name.contains("pfet") { -1.0 } else { 1.0 };
            let ports: Vec<String> = cell.ports.iter().map(|p| p.to_ascii_lowercase()).collect();
            lines.push(format!("* device x{n} {name}"));
            for j in 0..ports.len() {
                let tops: Vec<String> = ports.iter().map(|p| format!("n{n}_{j}_{p}")).collect();
                lines.push(format!("x{n}_{j} {} {name}", tops.join(" ")));
                for (i, (port, top)) in ports.iter().zip(&tops).enumerate() {
                    let volts = match port.as_str() {
                        "psub" => vb,
                        _ => match port.as_bytes()[0] {
                            b'd' => vd,
                            b'g' => vg,
                            b's' => 0.0,
                            b'b' => vb,
                            _ => panic!("{name}: port {port}"),
                        },
                    };
                    let ac = u8::from(i == j);
                    lines.push(format!("v{top} {top} 0 {} ac {ac}", sign * volts));
                }
                // A DC path that is open at both frequencies, at the voltage
                // where `op` rests the cell.
                for (node, kind) in pinned_nodes(cell) {
                    let held = ten_digits((self.dc)(&format!("x{n}_0"), kind));
                    lines.push(format!("l{n}_{j} x{n}_{j}.{node} p{n}_{j} 1e12"));
                    lines.push(format!("vp{n}_{j} p{n}_{j} 0 {held}"));
                }
            }
        }
        lines.push(".end".into());
        lines
    }

    /// The cells at each point, and the wrappers of all of them.
    fn assemblies(&self, root: &Path) -> Vec<(String, Assembly)> {
        let library = self.library.expect("a loaded library");
        let mut out = Vec::new();
        let mut wrapper = 0;
        for cell in self.cells {
            let mut local = HashMap::new();
            local.insert("temper".to_string(), self.circuit.temp);
            local.insert("mult".to_string(), 1.0);
            for (name, text) in parameters(root, cell) {
                if name != "mult" {
                    let value = value(&text, &local, library, &cell.name);
                    local.insert(name, value);
                }
            }
            for _ in POINTS {
                let mut assembly = Assembly {
                    ports: cell.ports.len(),
                    nodes: cell.ports.iter().map(|p| p.to_ascii_lowercase()).collect(),
                    wrappers: Vec::new(),
                    elements: Vec::new(),
                };
                for words in &cell.body {
                    let kind = words[0].chars().next().unwrap().to_ascii_lowercase();
                    if kind == 'x' {
                        let nodes = std::array::from_fn(|t| assembly.node(&words[1 + t]));
                        assembly.wrappers.push((nodes, wrapper));
                        wrapper += 1;
                        continue;
                    }
                    let nodes = [assembly.node(&words[1]), assembly.node(&words[2])];
                    // `c = {...}` is read as one word, `c={...}`.
                    let [_, _, _, written] = &words[..] else {
                        panic!("{}: {words:?}", cell.name);
                    };
                    let (key, text) = written.split_once('=').expect("r= or c=");
                    let value = value(text, &local, library, &cell.name);
                    assembly.elements.push(match (kind, key) {
                        ('r', "r") => Element::Resistor(nodes, value),
                        ('c', "c") => Element::Capacitor(nodes, value),
                        _ => panic!("{}: {words:?}", cell.name),
                    });
                }
                out.push((cell.name.clone(), assembly));
            }
        }
        assert_eq!(wrapper, self.uses.len(), "{}", self.name);
        out
    }

    /// The network of a wrapper at the terminal voltages and intrinsic biases
    /// given, each against its source.
    fn network(&self, fet: &Resolved, subckt: &str, bias: [f64; 3], internal: [f64; 3]) -> Network {
        if fet.params.rgatemod == 3 {
            rf_network(fet, self.checked, bias)
        } else {
            Network::for_grid(fet, self.checked, subckt, "tt", bias, internal)
                .unwrap_or_else(|e| panic!("{}: {subckt}: {e}", self.name))
        }
    }

    fn resolved(&self, number: usize) -> Resolved {
        let line = self
            .circuit
            .devices
            .iter()
            .find(|d| d.name[1..] == format!("{number}m"))
            .unwrap_or_else(|| panic!("{}: no copy of x{number}", self.charge_name));
        let found = resolve(self.circuit, self.library, self.charge_name, line);
        let [fet] = <[Resolved; 1]>::try_from(found)
            .unwrap_or_else(|_| panic!("{}: x{number}: one MOSFET", self.charge_name));
        fet
    }

    /// The terminal voltages against the source and the intrinsic biases of a
    /// wrapper in its cell, in the physical frame.
    fn biases(&self, wrapper: &Inside) -> [[f64; 3]; 2] {
        saved_biases(self.dc, &format!("x{}", wrapper.label), wrapper.sign)
    }

    /// A copy of every wrapper of the group, each at the terminal voltages
    /// and intrinsic bias `at` gives it, keeping the oracle's values in
    /// `parts`.
    fn parts_at(&self, parts: &[Part], at: &dyn Fn(usize, &Inside) -> [[f64; 3]; 2]) -> Vec<Part> {
        self.uses
            .iter()
            .zip(parts)
            .enumerate()
            .map(|(w, (&(wrapper, number), part))| {
                let [bias, internal] = at(w, wrapper);
                let fet = self.resolved(number);
                let network = self.network(&fet, &wrapper.subckt, bias, internal);
                let [vds, vgs, vbs] = network.biases();
                let candidate = network
                    .intrinsic
                    .terminal_charges(&network.inst, vds, vgs, vbs)
                    .unwrap()
                    .capacitance;
                let fet = FetOracle {
                    candidate,
                    ..part.fet
                };
                Part { network, fet }
            })
            .collect()
    }

    /// Check every multiport copy against its own AC operating point so
    /// that drift shared by all excitations is visible.
    fn operating_point_misses(
        &self,
        assemblies: &[(String, Assembly)],
        parts: &[Part],
        reference: &dyn Fn(&str, &str) -> f64,
    ) -> Vec<(usize, String)> {
        let mut misses = Vec::new();
        for (n, (cell, assembly)) in assemblies.iter().enumerate() {
            let n = n + 1;
            // The gate-only cell's port response does not depend on its bias,
            // and the AC run rests its free nodes elsewhere than `op` does:
            // `hold_gate_only_cell` holds that cell instead.
            if assembly.ports == 1 {
                continue;
            }
            for j in 0..assembly.ports {
                for (k, &(_, w)) in assembly.wrappers.iter().enumerate() {
                    let wrapper = self.uses[w].0;
                    let copy = format!("x{n}_{j}_{k}");
                    let device = format!("x{}", wrapper.label);
                    assert_eq!(device, format!("x{n}_{k}"), "{}: {copy}", self.name);
                    let lines = wrapper_bias_misses(
                        cell,
                        &copy,
                        wrapper.sign,
                        |kind| (self.dc)(&device, kind),
                        parts[w].network.biases(),
                        reference,
                    );
                    misses.extend(lines.into_iter().map(|line| (n, line)));
                }
            }
        }
        misses
    }

    /// A cell whose only port is a gate: with the other nodes free, no
    /// current can enter the port and return, so the port shows nothing
    /// wherever those nodes rest, although each wrapper's own capacitance
    /// moves with them. Its port result is therefore bias-independent, and
    /// `operating_point_misses` leaves it out: the AC run rests its free
    /// nodes elsewhere than `op` does. It is held here at `op`'s bias, at the
    /// one the AC run saved and 0.3 V to each side of `op`'s.
    fn hold_gate_only_cell(
        &self,
        assemblies: &[(String, Assembly)],
        parts: &[Part],
        reference: &dyn Fn(&str, &str) -> f64,
    ) {
        for (n, (cell, assembly)) in assemblies.iter().enumerate() {
            if assembly.ports != 1 {
                continue;
            }
            let n = n + 1;
            let (_, first) = assembly.wrappers[0];
            let mut gate = Vec::new();
            for shift in [-0.3, 0.0, 0.3] {
                // The other three terminals of every wrapper `shift` higher.
                let shifted = self.parts_at(parts, &|_: usize, wrapper: &Inside| {
                    let [mut bias, mut internal] = self.biases(wrapper);
                    bias[1] -= wrapper.sign * shift;
                    internal[1] -= wrapper.sign * shift;
                    [bias, internal]
                });
                gate.push(shifted[first].fet.candidate[G][G]);
                self.hold_no_port_response(cell, assembly, &shifted, &format!("shifted {shift}"));
            }
            assert!(
                error(gate[0], gate[2], CAPACITANCE_FLOOR) > 0.01,
                "{cell}: the shift leaves the wrapper's Cgg at {gate:?}"
            );
            // The operating point the AC run itself rests the cell at, which
            // is not `op`'s: nothing in the cell biases the nodes below the
            // gate.
            let saved = self.parts_at(parts, &|w: usize, wrapper: &Inside| match assembly
                .wrappers
                .iter()
                .position(|&(_, used)| used == w)
            {
                Some(k) => saved_biases(reference, &format!("x{n}_0_{k}"), wrapper.sign),
                None => self.biases(wrapper),
            });
            self.hold_no_port_response(cell, assembly, &saved, "at the AC run's operating point");
        }
    }

    /// The one port of a cell shows no capacitance at either frequency.
    fn hold_no_port_response(&self, cell: &str, assembly: &Assembly, parts: &[Part], what: &str) {
        let port = assembly.responses(parts, &|p| p.fet.candidate, true);
        for which in [1, 3] {
            assert!(
                port[which][0][0].abs() <= CAPACITANCE_FLOOR,
                "{cell} {what}: {:e} F",
                port[which][0][0]
            );
        }
    }

    pub(super) fn compare_ports(&self) {
        let name = format!("{}_ac", self.name);
        let directory = decks_dir().join("charge_ac");
        let path = directory.join(format!("{name}.sp"));
        let af = self.name.ends_with("_af");
        assert_deck(&name, &fs::read_to_string(&path).unwrap(), &self.deck(af));
        let text = expected_text(&path.with_extension("expected"));
        let rtol = tolerance(&path, &text);
        let rows = expected(&text);
        let reference = oracle_values(&rows, &name);
        let root = PathBuf::from(std::env::var_os("CAPSAICIN_PDK_SKY130").unwrap());
        let assemblies = self.assemblies(&root);

        let parts: Vec<Part> = self
            .uses
            .iter()
            .map(|&(wrapper, number)| {
                let [bias, internal] = self.biases(wrapper);
                let fet = self.resolved(number);
                let network = self.network(&fet, &wrapper.subckt, bias, internal);
                let fet = intrinsic_oracle(
                    (&network.intrinsic, &network.inst, network.biases()),
                    self.charge,
                    wrapper.sign,
                    &format!("x{number}"),
                    self.charge_name,
                    self.rtol,
                );
                Part { network, fet }
            })
            .collect();

        // The reference holds each observable once and no other: the operating
        // point of every copy and every port entry.
        let mut keys = Vec::new();
        for (n, (_, assembly)) in assemblies.iter().enumerate() {
            let n = n + 1;
            for j in 0..assembly.ports {
                for k in 0..assembly.wrappers.len() {
                    for kind in ["vd", "vg", "vs", "vb", "vds", "vgs", "vbs"] {
                        keys.push((format!("x{n}_{j}_{k}"), kind.to_string()));
                    }
                }
            }
            for (.., entry) in entries(assembly) {
                keys.push((format!("x{n}"), entry));
            }
        }
        assert_keys(&name, &rows, keys);

        // Copy zero drives the first port of each multiport cell.
        let missed = self.operating_point_misses(&assemblies, &parts, &reference);
        assert!(
            missed.is_empty(),
            "{name}: {} biases are not the AC run's operating point:\n{}",
            missed.len(),
            missed
                .iter()
                .map(|(_, line)| line.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        );
        // A drift shared by every excitation of a cell, which a comparison
        // between its copies cannot see, fails for every multiport cell.
        let multiport: BTreeSet<usize> = assemblies
            .iter()
            .enumerate()
            .filter(|(_, (_, assembly))| assembly.ports > 1)
            .map(|(n, _)| n + 1)
            .collect();
        for kind in ["vb", "vbs"] {
            let drifted = |copy: &str, key: &str| {
                reference(copy, key) + if key == kind { SHARED_DRIFT } else { 0.0 }
            };
            let caught: BTreeSet<usize> = self
                .operating_point_misses(&assemblies, &parts, &drifted)
                .into_iter()
                .map(|(n, _)| n)
                .collect();
            assert_eq!(
                caught, multiport,
                "{name}: a {SHARED_DRIFT} V {kind} drift of every copy of a cell is not caught"
            );
        }

        let mut exceptions = Vec::new();
        let mut failures = Vec::new();
        let (mut count, mut tied) = (0, 0);
        for (n, (cell, assembly)) in assemblies.iter().enumerate() {
            let n = n + 1;
            let of = |m: &dyn Fn(&Part) -> Matrix| assembly.responses(&parts, m, true);
            let ours = of(&|p| p.fet.candidate);
            let off = of(&|p| p.fet.candidate.map(|r| r.map(|c| 1.05 * c)));
            let printed = of(&|p| p.fet.oracle.printed);
            let derived = of(&|p| p.fet.oracle.derivative);
            let refined = of(&|p| p.fet.fine.derivative);
            let disagrees = assembly
                .wrappers
                .iter()
                .any(|&(_, w)| parts[w].fet.disagrees);
            let grounded = assembly.responses(&parts, &|p| p.fet.candidate, false);
            for (which, i, j, entry) in entries(assembly) {
                let floor = if which == 2 {
                    CONDUCTANCE_FLOOR
                } else {
                    CAPACITANCE_FLOOR
                };
                let raw = reference(&format!("x{n}"), &entry);
                let what = format!("{name} @x{n}[{entry}] ({cell})");
                let here = ours[which][i][j];
                count += 1;
                tied += usize::from(misses(grounded[which][i][j], raw, floor, rtol, &what));
                if !misses(here, raw, floor, rtol, &what) {
                    continue;
                }
                // Raw AC plus the change the derivative of the oracle's
                // charges makes in place of its printed terms.
                let change = derived[which][i][j] - printed[which][i][j];
                let adjusted = raw + change;
                let confirmed = disagrees
                    && change != 0.0
                    && (change - (refined[which][i][j] - printed[which][i][j])).abs()
                        <= 0.1 * change.abs()
                    && error(printed[which][i][j], raw, floor) <= rtol
                    && error(here, adjusted, floor) <= rtol
                    && error(off[which][i][j], adjusted, floor) > rtol;
                if confirmed {
                    if std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some() {
                        eprintln!(
                            "exception {what} raw {raw:.6e} adjusted {adjusted:.6e} \
                             raw-residual {:.1e} adjusted-residual {:.1e}",
                            error(here, raw, floor),
                            error(here, adjusted, floor)
                        );
                    }
                    exceptions.push((n, entry));
                } else {
                    failures.push(format!(
                        "{what}: here {here:.6e}, oracle {raw:.6e}, printed {:.6e}, adjusted {adjusted:.6e}",
                        printed[which][i][j]
                    ));
                }
            }
        }
        println!(
            "{name}: {count} entries, {} adjusted, {tied} missed with the nodes at AC ground",
            exceptions.len()
        );
        assert!(tied > 0, "{name}: no entry needs the nodes free");
        self.hold_gate_only_cell(&assemblies, &parts, &reference);
        assert!(
            failures.is_empty(),
            "{} entries miss:\n{}",
            failures.len(),
            failures.join("\n")
        );
        let listed: Vec<(usize, String)> = EXCEPTIONS
            .iter()
            .filter(|e| e.0 == self.name)
            .map(|&(_, n, e)| (n, e.to_string()))
            .collect();
        assert_eq!(exceptions, listed, "{name}");
    }
}

/// The compared entries of a cell: which matrix of [`Assembly::responses`],
/// the place in it and the observable. `C` at 1 MHz, and `C` and `G` at 1 GHz.
fn entries(assembly: &Assembly) -> Vec<(usize, usize, usize, String)> {
    let mut out = Vec::new();
    let ports = &assembly.nodes[..assembly.ports];
    for (which, (suffix, _)) in FREQUENCIES.into_iter().enumerate() {
        for (i, row) in ports.iter().enumerate() {
            for (j, column) in ports.iter().enumerate() {
                out.push((2 * which + 1, i, j, format!("c{row}_{column}{suffix}")));
                if which == 1 {
                    out.push((2, i, j, format!("g{row}_{column}{suffix}")));
                }
            }
        }
    }
    out
}
