//! The pinned sky130 cells whose MOSFETs sit between internal nodes, and the
//! 20 V wrapper networks where their own diodes conduct, agree with ngspice-47
//! at operating points capsaicin solves from the ports.
//!
//! Each call of a wrapper is the circuit the PDK writes: the MOSFET
//! ([`MosfetBlock`]), the wrapper's diodes ([`DiodeBlock`]) and its drift
//! resistor, whose value reads the node voltages ([`Drift`]). The Newton
//! iteration solves them together with the deck's sources, and this test
//! compares the node voltages, the source currents and the nine quantities of
//! every MOSFET with what the oracle printed.
//!
//! The decks are in `tests/bsim4_cell_decks`, written with their references by
//! `update_cells.py` there. The grid decks of `tests/bsim4_decks` that give a
//! `* drain node:` are solved here too: the drain the oracle solved is the
//! check. All of them need `CAPSAICIN_PDK_SKY130` and are skipped without it,
//! unless `CAPSAICIN_BSIM4_REQUIRE_PDK` is set.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
use capsaicin::diode::{DiodeBlock, Environment, Instance as DiodeInstance, Model};
use capsaicin::mna::Circuit;
use capsaicin::newton::{Block, Linearized, OperatingPoint, Options};
use capsaicin_modelcard::{
    Instance as Call, Library, LibraryBuilder, SeriesResistance, WrapperNode,
};
use capsaicin_netlist::parse_signed_number;

mod pdk_card;

/// The relative tolerance of a node voltage and of a source current, with the
/// absolute parts in volts and amperes.
const NODE: (f64, f64) = (1e-6, 1e-6);
const SOURCE: (f64, f64) = (1e-5, 1e-11);
/// The drain behind the drift resistor on the grid decks. The oracle solved
/// their references at its default `reltol = 1e-3`, which leaves them parts in
/// `1e5` from its own answer at `1e-9`; `pfet_20v0_grid_breakdown.sp` holds
/// the tighter bound.
const GRID_NODE: (f64, f64) = (1e-4, 1e-6);
/// The tolerance of the nine quantities of a MOSFET.
const QUANTITY: f64 = 1e-3;

/// The quantities of a MOSFET this test compares.
const QUANTITIES: [&str; 9] = [
    "vth", "vgsteff", "vdsat", "vdseff", "isub", "id", "gm", "gds", "gmbs",
];

/// A MOSFET port order.
const PORTS: [&str; 4] = ["d", "g", "s", "b"];

fn number(text: &str) -> f64 {
    parse_signed_number(text).unwrap_or_else(|| panic!("a number: {text}"))
}

/// A subcircuit call, or an element of one, flattened to the deck's nodes.
struct Wrapper {
    /// The calls on the way, as ngspice names nodes: `x1.x0`.
    path: String,
    name: String,
    params: Vec<(String, f64)>,
    nodes: [String; 4],
}

#[derive(Default)]
struct Deck {
    includes: Vec<String>,
    lib: (String, String),
    temp: f64,
    /// Name, positive node and value of every source, all to ground.
    sources: Vec<(String, String, f64)>,
    wrappers: Vec<Wrapper>,
    /// The values of the sources at each point, in their order.
    points: Vec<Vec<f64>>,
}

/// The lines of a SPICE file, comments removed and continuations joined.
fn lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        // `$ ` opens a comment; a `$` before a name is a PDK path.
        let line = raw.split(" $ ").next().unwrap().trim();
        if line.starts_with('*') || line.is_empty() {
            continue;
        }
        match line.strip_prefix('+') {
            Some(rest) => {
                let last = lines.last_mut().expect("a line to continue");
                last.push(' ');
                last.push_str(rest);
            }
            None => lines.push(line.to_owned()),
        }
    }
    lines
}

/// A `x` line: the element, its nodes, its subcircuit and its parameters.
struct Line {
    element: String,
    nodes: Vec<String>,
    subckt: String,
    params: Vec<(String, f64)>,
}

fn call_line(line: &str) -> Line {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let subckt = fields.iter().rposition(|f| !f.contains('=')).unwrap();
    Line {
        element: fields[0].to_ascii_lowercase(),
        nodes: fields[1..subckt]
            .iter()
            .map(|n| n.to_ascii_lowercase())
            .collect(),
        subckt: fields[subckt].to_ascii_lowercase(),
        params: fields[subckt + 1..]
            .iter()
            .map(|p| {
                let (name, value) = p.split_once('=').expect("name=value");
                (name.to_ascii_lowercase(), number(value))
            })
            .collect(),
    }
}

/// A cell file of the PDK: its subcircuits with their ports and calls, or, for
/// an extracted cell without `.subckt`, its calls under the empty name.
type Cells = HashMap<String, (Vec<String>, Vec<Line>)>;

/// Whether an included file is a cell: a file of `cells/` that holds calls of
/// wrappers and defines no model.
fn is_cell_file(path: &str) -> bool {
    path.starts_with("cells/") && !path.contains("corner") && !path.contains("pm3")
}

fn read_cells(root: &Path, include: &str, cells: &mut Cells) {
    let text = fs::read_to_string(root.join(include)).unwrap_or_else(|e| panic!("{include}: {e}"));
    let mut current = String::new();
    for line in lines(&text) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields[0].to_ascii_lowercase().as_str() {
            ".subckt" => {
                current = fields[1].to_ascii_lowercase();
                let ports = fields[2..].iter().map(|p| p.to_ascii_lowercase()).collect();
                cells.insert(current.clone(), (ports, Vec::new()));
            }
            ".ends" => current.clear(),
            ".end" => {}
            x if x.starts_with('x') => {
                cells
                    .entry(current.clone())
                    .or_default()
                    .1
                    .push(call_line(&line));
            }
            other => panic!("{include}: unread line {other}"),
        }
    }
}

/// `"$CAPSAICIN_PDK_SKY130/rest"` as `rest`.
fn pdk_path(field: &str) -> String {
    field
        .trim_matches('"')
        .strip_prefix("$CAPSAICIN_PDK_SKY130/")
        .unwrap_or_else(|| panic!("a library outside the sky130 PDK: {field}"))
        .to_owned()
}

fn parse(root: &Path, text: &str) -> Deck {
    let mut deck = Deck {
        temp: 27.0,
        ..Deck::default()
    };
    let mut cells = Cells::new();
    let mut calls = Vec::new();
    for raw in text.lines() {
        if let Some(values) = raw.strip_prefix("* point:") {
            deck.points
                .push(values.split_whitespace().map(number).collect());
        }
    }
    for line in lines(text) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields[0].to_ascii_lowercase().as_str() {
            ".include" => {
                let path = pdk_path(fields[1]);
                if is_cell_file(&path) {
                    read_cells(root, &path, &mut cells);
                } else {
                    deck.includes.push(path);
                }
            }
            ".lib" => deck.lib = (pdk_path(fields[1]), fields[2].to_owned()),
            ".temp" => deck.temp = number(fields[1]),
            ".options" | ".end" => {}
            v if v.starts_with('v') => {
                assert_eq!(fields[2], "0", "a source to ground: {line}");
                deck.sources.push((
                    v.to_owned(),
                    fields[1].to_ascii_lowercase(),
                    number(fields[3]),
                ));
            }
            x if x.starts_with('x') => calls.push(call_line(&line)),
            other => panic!("unread line {other}"),
        }
    }
    let mut push = |path: String, line: &Line, node: &dyn Fn(&str) -> String| {
        deck.wrappers.push(Wrapper {
            path,
            name: line.subckt.clone(),
            params: line.params.clone(),
            nodes: std::array::from_fn(|t| node(&line.nodes[t])),
        });
    };
    // The calls an extracted cell writes at the top level.
    if let Some((_, body)) = cells.get("") {
        for line in body {
            push(line.element.clone(), line, &|n| n.to_owned());
        }
    }
    for call in &calls {
        match cells.get(&call.subckt) {
            Some((ports, body)) => {
                assert_eq!(ports.len(), call.nodes.len(), "{}", call.element);
                for line in body {
                    let path = format!("{}.{}", call.element, line.element);
                    push(path, line, &|n| match ports.iter().position(|p| p == n) {
                        Some(port) => call.nodes[port].clone(),
                        None => format!("{}.{n}", call.element),
                    });
                }
            }
            None => push(call.element.clone(), call, &|n| n.to_owned()),
        }
    }
    deck
}

/// The drift resistor of one call, as a circuit element: its terminals are
/// the wrapper's port and the MOSFET's drain, between which it sits, then the
/// wrapper's `d`, `g`, `s` and `b`, whose voltages its value reads.
struct Drift {
    resistance: Vec<SeriesResistance>,
    temp: f64,
}

const DRIFT_TERMINALS: usize = 6;

impl Drift {
    fn current(&self, lane: usize, v: [f64; DRIFT_TERMINALS]) -> f64 {
        let at = |port: &str| {
            if port == SeriesResistance::TERMINAL {
                v[1]
            } else {
                v[2 + PORTS.iter().position(|p| *p == port).expect("a port")]
            }
        };
        let ohms = self.resistance[lane]
            .ohms_at(self.temp, &at)
            .expect("the drift resistance");
        (v[0] - v[1]) / ohms
    }
}

impl Block for Drift {
    fn terminals(&self) -> usize {
        DRIFT_TERMINALS
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let lanes = self.resistance.len();
        for lane in 0..lanes {
            let at: [f64; DRIFT_TERMINALS] = std::array::from_fn(|t| v[t * lanes + lane]);
            let current = self.current(lane, at);
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            for column in 0..DRIFT_TERMINALS {
                let step = 1e-6;
                let (mut above, mut below) = (at, at);
                above[column] += step;
                below[column] -= step;
                let slope = (self.current(lane, above) - self.current(lane, below)) / (2.0 * step);
                out.set_conductance(0, column, lane, slope);
                out.set_conductance(1, column, lane, -slope);
            }
        }
    }
}

/// One MOSFET of a deck, in the oracle's name and on the deck's nodes.
struct Fet {
    oracle: String,
    nodes: [String; 4],
    model: String,
    params: Params,
    polarity: Polarity,
    instance: Instance,
}

/// The elements of a deck's wrappers.
#[derive(Default)]
struct Elements {
    fets: Vec<Fet>,
    /// The path and terminals of each drift resistor.
    drifts: Vec<(String, [String; DRIFT_TERMINALS], SeriesResistance)>,
    /// The path, anode, cathode, card and instance of each diode.
    diodes: Vec<(String, String, String, Model, DiodeInstance)>,
}

fn elements(library: &Library, deck: &Deck, name: &str) -> Elements {
    let mut out = Elements::default();
    for wrapper in &deck.wrappers {
        let path = &wrapper.path;
        let mut call = Call::subckt(wrapper.name.clone());
        for (key, value) in &wrapper.params {
            call = call.with(key, *value);
        }
        let diodes = library
            .resolve_diodes(&call)
            .unwrap_or_else(|e| panic!("{name}: {path}: {e}"));
        let open: Vec<(&str, &str)> = diodes
            .iter()
            .map(|d| (wrapper.name.as_str(), d.element.as_str()))
            .collect();
        let fets = library
            .resolve_each_with_open_diodes(&call, &open)
            .unwrap_or_else(|e| panic!("{name}: {path}: {e}"));
        let [fet] = <[_; 1]>::try_from(fets).unwrap_or_else(|_| panic!("{name}: one MOSFET"));
        let model = fet
            .ngspice_model_name(path)
            .unwrap_or_else(|| panic!("{name}: {path}: no model name"))
            .to_ascii_lowercase();
        let (params, polarity, instance, oracle, series) =
            pdk_card::resolved(name, path, deck.temp, fet);
        // The node of the wrapper the drift resistor ends at.
        let mut inner = None;
        let nodes = std::array::from_fn(|t| {
            let way = series[t]
                .as_ref()
                .unwrap_or_else(|| panic!("{name}: {path}: terminal {t} has no way to a port"));
            let port = PORTS.iter().position(|p| *p == way.port).expect("a port");
            let outer = wrapper.nodes[port].clone();
            if way.resistors.is_empty() {
                return outer;
            }
            assert_eq!(t, 0, "{name}: {path}: a resistor off the drain");
            let node = format!("{path}.d1");
            let [d, g, s, b] = wrapper.nodes.clone();
            out.drifts
                .push((path.clone(), [outer, node.clone(), d, g, s, b], way.clone()));
            inner = Some(node.clone());
            node
        });
        for diode in diodes {
            let node = |node: &WrapperNode| match node {
                WrapperNode::Port(port) => wrapper.nodes[*port].clone(),
                WrapperNode::Internal(n) if n == "d1" => {
                    inner.clone().expect("the drain behind the resistor")
                }
                other => panic!("{name}: {path}: a diode on {other:?}"),
            };
            // `scalm` is a parameter ngspice-47 reads and ignores.
            let card = Model::new(
                diode
                    .model_params
                    .iter()
                    .filter(|(key, _)| *key != "scalm")
                    .map(|(key, value)| (key.as_str(), *value)),
            )
            .unwrap_or_else(|e| panic!("{name}: {path}: {}: {e}", diode.element));
            let line = DiodeInstance::new(
                diode
                    .instance_params
                    .iter()
                    .map(|(key, value)| (key.as_str(), *value)),
            )
            .unwrap_or_else(|e| panic!("{name}: {path}: {}: {e}", diode.element));
            out.diodes.push((
                format!("{path}.{}", diode.element),
                node(&diode.nodes[0]),
                node(&diode.nodes[1]),
                card,
                line,
            ));
        }
        out.fets.push(Fet {
            oracle,
            nodes,
            model,
            params,
            polarity,
            instance,
        });
    }
    out
}

/// A solved point: the node voltages and source currents by name.
struct Solved {
    nodes: BTreeMap<String, f64>,
    sources: BTreeMap<String, f64>,
}

/// Solves the deck's circuit with its sources at `values`.
fn solve(
    deck: &Deck,
    elements: &Elements,
    cards: &[Dc],
    values: &[f64],
    what: &str,
) -> Result<Solved, String> {
    let mosfets = MosfetBlock::new(cards.iter().zip(elements.fets.iter().map(|f| &f.instance)))
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    let drift = Drift {
        resistance: elements.drifts.iter().map(|d| d.2.clone()).collect(),
        temp: deck.temp,
    };
    let diode_lines: Vec<_> = elements.diodes.iter().map(|d| (&d.3, &d.4)).collect();
    let diodes = DiodeBlock::new(
        &diode_lines,
        Environment {
            temperature: deck.temp,
            nominal: 27.0,
        },
    )
    .unwrap_or_else(|e| panic!("{what}: {e}"));

    let mut circuit = Circuit::new();
    for ((name, node, _), value) in deck.sources.iter().zip(values) {
        circuit.voltage_source(name, node, "0", *value);
    }
    let mut placed: [Vec<String>; 3] = Default::default();
    for (lane, fet) in elements.fets.iter().enumerate() {
        let ports = std::array::from_fn(|t| fet.nodes[t].as_str());
        circuit.nonlinear(&fet.oracle, mosfets.connections(lane, ports, &fet.oracle));
        placed[0].push(fet.oracle.clone());
    }
    for (path, terminals, _) in &elements.drifts {
        let name = format!("r.{path}");
        circuit.nonlinear(&name, terminals.to_vec());
        placed[1].push(name);
    }
    for (lane, (path, anode, cathode, ..)) in elements.diodes.iter().enumerate() {
        let internal = format!("{path}#internal");
        circuit.nonlinear(path, diodes.connections(lane, anode, cathode, &internal));
        placed[2].push(path.clone());
    }
    let assembly = circuit.assemble().unwrap_or_else(|e| panic!("{what}: {e}"));
    let instances = placed.map(|names| {
        names
            .iter()
            .map(|n| assembly.nonlinear.find(n).unwrap())
            .collect::<Vec<_>>()
    });
    let options = Options {
        reltol: 1e-6,
        abstol: 1e-14,
        vntol: 1e-9,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    let blocks: [&dyn Block; 3] = [&mosfets, &drift, &diodes];
    for (block, instances) in blocks.into_iter().zip(&instances) {
        if !instances.is_empty() {
            op.block(block, instances).unwrap();
        }
    }
    op.solve().map_err(|e| e.to_string())?;

    let mut names: Vec<&String> = elements.fets.iter().flat_map(|f| &f.nodes).collect();
    names.extend(elements.drifts.iter().flat_map(|d| &d.1));
    names.extend(deck.sources.iter().map(|s| &s.1));
    let nodes = names
        .into_iter()
        .map(|n| {
            let volts = if n == "0" {
                0.0
            } else {
                op.node_voltage(n)
                    .unwrap_or_else(|| panic!("{what}: no node {n}"))
            };
            (n.clone(), volts)
        })
        .collect();
    let sources = deck
        .sources
        .iter()
        .map(|(name, ..)| (name.clone(), op.branch_current(name).unwrap()))
        .collect();
    Ok(Solved { nodes, sources })
}

/// The cards of the MOSFETs. The oracle checks a model's parameters once, at
/// the geometry of the last instance on it.
fn cards(deck: &Deck, elements: &Elements) -> Vec<Dc> {
    let checked: HashMap<&str, [f64; 3]> = elements
        .fets
        .iter()
        .map(|f| {
            let size = [f.instance.w, f.instance.l, f.instance.nf];
            (f.model.as_str(), size)
        })
        .collect();
    elements
        .fets
        .iter()
        .map(|f| {
            Dc::new(f.params.clone(), f.polarity, deck.temp)
                .with_checked_size(checked[f.model.as_str()])
        })
        .collect()
}

/// A quantity of a MOSFET at the solved nodes, in the oracle's frame, and its
/// floor (`docs/models.md`).
fn quantity(fet: &Fet, dc: &Dc, solved: &Solved, name: &str) -> (f64, f64) {
    let [d, g, s, b] = std::array::from_fn(|t| solved.nodes[&fet.nodes[t]]);
    let (vds, vgs, vbs) = (d - s, g - s, b - s);
    let point = dc
        .evaluate(&fet.instance, vds, vgs, vbs)
        .unwrap_or_else(|e| panic!("{}: {e}", fet.oracle));
    let sign = match fet.polarity {
        Polarity::Nmos => 1.0,
        Polarity::Pmos => -1.0,
    };
    let reverse = if vds == 0.0 {
        point.ibs > point.ibd
    } else {
        sign * vds < 0.0
    };
    let (id, gm, gds, gmb) = if reverse {
        (
            -sign * point.id,
            -point.gm,
            point.gds + point.gm + point.gmb,
            -point.gmb,
        )
    } else {
        (sign * point.id, point.gm, point.gds, point.gmb)
    };
    match name {
        "vth" => (point.vth, 0.0),
        "vgsteff" => (point.vgsteff, 0.0),
        "vdsat" => (point.vdsat, 0.0),
        "vdseff" => (point.vdseff, 0.0),
        "id" => (id, 1e-12),
        "isub" => (point.isub, 1e-12),
        "gm" => (gm, 1e-14),
        "gds" => (gds, 1e-14),
        "gmbs" => (gmb, 1e-14),
        other => panic!("no quantity {other}"),
    }
}

/// The largest error of each kind of observable, as a share of its bound.
#[derive(Default)]
struct Worst {
    count: usize,
    node: f64,
    source: f64,
    quantity: f64,
}

/// The observables a point of a cell deck holds: the nine quantities of every
/// MOSFET, the voltage of every node no source drives and the current of
/// every source, sorted.
fn expected_observables(deck: &Deck, elements: &Elements) -> Vec<String> {
    let mut names: Vec<String> = elements
        .fets
        .iter()
        .flat_map(|fet| {
            let instance = fet.oracle.to_ascii_lowercase();
            QUANTITIES.map(|q| format!("@{instance}[{q}]"))
        })
        .collect();
    let internal: BTreeSet<&String> = elements
        .fets
        .iter()
        .flat_map(|f| &f.nodes)
        .chain(elements.drifts.iter().flat_map(|d| &d.1))
        .filter(|node| *node != "0" && !deck.sources.iter().any(|s| s.1 == **node))
        .collect();
    names.extend(internal.into_iter().map(|node| format!("v({node})")));
    names.extend(deck.sources.iter().map(|s| format!("i({})", s.0)));
    names.sort();
    names
}

/// A solved point beside what its observables are read through.
struct At<'a> {
    what: &'a str,
    elements: &'a Elements,
    cards: &'a [Dc],
    solved: &'a Solved,
}

/// Compares one observable of the oracle with the solved point.
fn compare(at: &At, observable: &str, want: f64, node_bound: (f64, f64), worst: &mut Worst) {
    let &At {
        what,
        elements,
        cards,
        solved,
    } = at;
    let inside = |prefix: &str| {
        observable
            .strip_prefix(prefix)
            .and_then(|r| r.strip_suffix(')'))
    };
    worst.count += 1;
    let (got, share) = if let Some(name) = observable.strip_prefix('@') {
        let (instance, parameter) = name.trim_end_matches(']').split_once('[').unwrap();
        let lane = elements
            .fets
            .iter()
            .position(|f| f.oracle.eq_ignore_ascii_case(instance))
            .unwrap_or_else(|| panic!("{what}: no instance {instance}"));
        let (got, floor) = quantity(&elements.fets[lane], &cards[lane], solved, parameter);
        let error = if got.abs() <= floor && want.abs() <= floor {
            0.0
        } else {
            (got - want).abs() / got.abs().max(want.abs()).max(floor)
        };
        worst.quantity = worst.quantity.max(error);
        (got, error / QUANTITY)
    } else {
        let (got, bound, kind) = match inside("v(") {
            Some(node) => (solved.nodes[node], node_bound, &mut worst.node),
            None => (
                solved.sources[inside("i(").expect("@, v() or i()")],
                SOURCE,
                &mut worst.source,
            ),
        };
        let share = (got - want).abs() / (bound.0 * want.abs() + bound.1);
        *kind = kind.max(share);
        (got, share)
    };
    assert!(
        share <= 1.0,
        "{what}: {observable} = {got:.12e} here, {want:.12e} in the oracle"
    );
}

fn sky130() -> Option<PathBuf> {
    let root = std::env::var_os("CAPSAICIN_PDK_SKY130").filter(|v| !v.is_empty());
    if root.is_none() {
        assert!(
            std::env::var_os("CAPSAICIN_BSIM4_REQUIRE_PDK").is_none_or(|v| v.is_empty()),
            "CAPSAICIN_PDK_SKY130 is not set, and this run requires every deck"
        );
        eprintln!("skipping: CAPSAICIN_PDK_SKY130 is not set");
    }
    root.map(PathBuf::from)
}

type Libraries = HashMap<(Vec<String>, (String, String)), Library>;

fn library<'a>(root: &Path, deck: &Deck, loaded: &'a mut Libraries) -> &'a Library {
    loaded
        .entry((deck.includes.clone(), deck.lib.clone()))
        .or_insert_with(|| {
            let mut builder = LibraryBuilder::new();
            for file in &deck.includes {
                builder = builder.include(root.join(file));
            }
            builder
                .lib_section(root.join(&deck.lib.0), deck.lib.1.clone())
                .load()
                .unwrap_or_else(|e| panic!("{e}"))
        })
}

fn tests_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name)
}

fn decks(directory: &str) -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(tests_dir(directory))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

/// The extracted cells of the pinned library that hold a MOSFET and declare
/// no subcircuit: the full list behind `docs/bsim4.md`.
const EXTRACTED: [&str; 11] = [
    "esd_rf_nfet_20v0_hbm_21vW60p00",
    "esd_rf_nfet_20v0_hbm_32vW60p00",
    "esd_rf_nfet_20v0_iec_21vW60p00",
    "esd_rf_nfet_20v0_iec_32vW60p00",
    "rf_nfet_20v0_aup",
    "rf_nfet_20v0_noptap_iso",
    "rf_nfet_20v0_nvt_noptap_iso",
    "rf_nfet_20v0_nvt_withptap_iso",
    "rf_nfet_20v0_withptap",
    "rf_nfet_20v0_withptap_iso",
    "rf_pfet_20v0_withptap",
];

#[test]
fn the_extracted_cells_are_those_of_the_pinned_library() {
    for name in EXTRACTED {
        assert!(
            tests_dir("bsim4_cell_decks")
                .join(format!("{name}.sp"))
                .is_file(),
            "{name} has no deck"
        );
    }
    let Some(root) = sky130() else { return };
    let mut found = Vec::new();
    for directory in fs::read_dir(root.join("cells")).unwrap() {
        for file in fs::read_dir(directory.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            if !file.ends_with(".spice") || file.contains("corner") {
                continue;
            }
            let lines = lines(&fs::read_to_string(&path).unwrap());
            let starts = |prefix: &str| {
                lines
                    .iter()
                    .any(|l| l.to_ascii_lowercase().starts_with(prefix))
            };
            let mosfet = lines
                .iter()
                .any(|l| l.starts_with(['x', 'X']) && l.contains("fet"));
            if mosfet && !starts(".subckt") {
                let name = file.trim_start_matches("sky130_fd_pr__");
                found.push(name.trim_end_matches(".spice").to_owned());
            }
        }
    }
    found.sort();
    assert_eq!(found, EXTRACTED);
}

#[test]
fn cells_with_internal_nodes_match_the_oracle() {
    let decks = decks("bsim4_cell_decks");
    // `mcM04`, the `pfet_20v0` breakdown points and the `nfet_20v0_nvt`
    // instance at the five corners and temperatures.
    assert_eq!(decks.len(), EXTRACTED.len() + 7);
    let Some(root) = sky130() else { return };
    let mut loaded = Libraries::new();
    let mut worst = Worst::default();
    for path in decks {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let deck = parse(&root, &fs::read_to_string(&path).unwrap());
        let elements = elements(library(&root, &deck, &mut loaded), &deck, &name);
        let cards = cards(&deck, &elements);
        let expected = fs::read_to_string(path.with_extension("expected")).unwrap();
        assert!(expected.starts_with("# ngspice-47"), "{name}");
        let mut points = Vec::new();
        for line in expected.lines() {
            if line.starts_with("# point") {
                points.push(Vec::new());
            } else if let Some((observable, value)) = line.split_once(" = ") {
                points
                    .last_mut()
                    .expect("a point")
                    .push((observable.to_owned(), number(value)));
            }
        }
        assert_eq!(points.len(), deck.points.len(), "{name}");
        let required = expected_observables(&deck, &elements);
        for (index, (values, observed)) in deck.points.iter().zip(points).enumerate() {
            let what = format!("{name}, point {index}");
            let solved = solve(&deck, &elements, &cards, values, &what)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            let mut held: Vec<&str> = observed.iter().map(|(o, _)| o.as_str()).collect();
            held.sort_unstable();
            assert_eq!(held, required, "{what}: the observables of the reference");
            for (observable, want) in observed {
                let at = At {
                    what: &what,
                    elements: &elements,
                    cards: &cards,
                    solved: &solved,
                };
                compare(&at, &observable, want, NODE, &mut worst);
            }
        }
    }
    println!(
        "{} observables; largest error: node {:.3e} and source {:.3e} of the bound, quantity {:.3e}",
        worst.count, worst.node, worst.source, worst.quantity
    );
}

/// `aM02W5p00L0p25` declares only its gate: its two inner nodes and its bulk
/// have junctions to one another and no direct-current way to ground or to a
/// source, so any common potential of the three balances the circuit. Holding
/// the bulk at three potentials shows it: each solves, the inner nodes follow,
/// and the source that holds the bulk supplies no current. The cell has no
/// operating point of its own to compare. Left alone, whether the
/// factorization meets an exact zero pivot depends on rounding.
#[test]
fn the_cell_with_only_a_gate_port_has_no_unique_operating_point() {
    let Some(root) = sky130() else { return };
    let cell = "sky130_fd_pr__rf_nfet_01v8_lvt_aM02W5p00L0p25";
    let text = format!(
        ".lib \"$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice\" tt\n\
         .include \"$CAPSAICIN_PDK_SKY130/cells/rf_nfet_01v8_lvt/{cell}.spice\"\n\
         x1 g {cell}\nvg g 0 1.8\nvpin x1.subs 0 0\n"
    );
    let deck = parse(&root, &text);
    let mut loaded = Libraries::new();
    let elements = elements(library(&root, &deck, &mut loaded), &deck, cell);
    assert_eq!(elements.fets.len(), 2);
    let cards = cards(&deck, &elements);
    for held in [-0.3, 0.0, 0.3] {
        let solved = solve(&deck, &elements, &cards, &[1.8, held], cell)
            .unwrap_or_else(|e| panic!("held at {held} V: {e}"));
        for node in ["x1.a_254_102#", "x1.a_148_102#"] {
            let volts = solved.nodes[node];
            assert!((volts - held).abs() < 1e-6, "{node} = {volts}, bulk {held}");
        }
        let current = solved.sources["vpin"];
        assert!(current.abs() < 1e-15, "{current} A at {held} V");
    }
}

/// The instances of the grid decks at which a diode of the wrapper conducts:
/// each is solved from its ports, and the drain behind the drift resistor and
/// the nine quantities are those the oracle gave.
#[test]
fn conducting_grid_wrappers_match_the_oracle_from_their_ports() {
    let Some(root) = sky130() else { return };
    let mut loaded = Libraries::new();
    let mut worst = Worst::default();
    let (mut decks_solved, mut instances, mut drain_only) = (0, 0, 0);
    for path in decks("bsim4_decks") {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(&path).unwrap();
        let drains: Vec<(String, f64)> = text
            .lines()
            .filter_map(|l| l.strip_prefix("* drain node:"))
            .map(|l| {
                let (instance, volts) = l.trim().split_once(' ').unwrap();
                (instance.to_ascii_lowercase(), number(volts.trim()))
            })
            .collect();
        if drains.is_empty() || !name.contains("pfet_20v0") {
            continue;
        }
        decks_solved += 1;
        let deck = parse(&root, &text);
        let library = library(&root, &deck, &mut loaded);
        let all = elements(library, &deck, &name);
        let all_cards = cards(&deck, &all);
        let expected = fs::read_to_string(path.with_extension("expected")).unwrap();
        for (oracle, drain) in drains {
            // The deck's instances are independent: each is its own circuit.
            let index = all
                .fets
                .iter()
                .position(|f| f.oracle.eq_ignore_ascii_case(&oracle))
                .unwrap_or_else(|| panic!("{name}: no instance {oracle}"));
            let call = deck.wrappers[index].path.clone();
            let nodes = deck.wrappers[index].nodes.clone();
            let mut sources = Vec::new();
            for node in &nodes {
                if let Some(source) = deck.sources.iter().find(|s| s.1 == *node) {
                    sources.push(source.clone());
                }
            }
            let one = Deck {
                includes: deck.includes.clone(),
                lib: deck.lib.clone(),
                temp: deck.temp,
                sources,
                wrappers: vec![Wrapper {
                    path: call.clone(),
                    name: deck.wrappers[index].name.clone(),
                    params: deck.wrappers[index].params.clone(),
                    nodes: nodes.clone(),
                }],
                points: Vec::new(),
            };
            let what = format!("{name}, {oracle}");
            let elements = elements(library, &one, &name);
            let cards = vec![all_cards[index].clone()];
            let values: Vec<f64> = one.sources.iter().map(|s| s.2).collect();
            let solved = solve(&one, &elements, &cards, &values, &what)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            instances += 1;
            let source = solved.nodes[&nodes[2]];
            let got = solved.nodes[&format!("{call}.d1")] - source;
            let share = (got - drain).abs() / (GRID_NODE.0 * drain.abs() + GRID_NODE.1);
            worst.node = worst.node.max(share);
            assert!(
                share <= 1.0,
                "{what}: drain node {got:.12e} here, {drain:.12e} in the oracle"
            );
            let prefix = format!("@{oracle}[");
            let mut held = Vec::new();
            for line in expected.lines().filter(|l| l.starts_with(&prefix)) {
                let (observable, value) = line.split_once(" = ").unwrap();
                // The charge decks share these instances; their charges are
                // held by `tests/bsim4_oracle.rs`.
                let parameter = &observable[prefix.len()..observable.len() - 1];
                if !QUANTITIES.contains(&parameter) {
                    continue;
                }
                held.push(parameter);
                let at = At {
                    what: &what,
                    elements: &elements,
                    cards: &cards,
                    solved: &solved,
                };
                compare(&at, observable, number(value), GRID_NODE, &mut worst);
            }
            // A charge deck holds none of the nine; every other deck holds
            // each of them once.
            if held.is_empty() {
                drain_only += 1;
            } else {
                held.sort_unstable();
                let mut required = QUANTITIES;
                required.sort_unstable();
                assert_eq!(held, required, "{what}: the quantities of the reference");
            }
        }
    }
    assert_eq!((decks_solved, instances, drain_only), (11, 102, 7));
    println!(
        "{decks_solved} decks, {instances} instances, {} quantities; largest error: drain node {:.3e} of the bound, quantity {:.3e}",
        worst.count, worst.node, worst.quantity
    );
}
