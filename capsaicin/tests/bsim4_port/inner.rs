//! The sky130 RF cells with a node inside
//! ([`cells::INTERNAL_NODES`](super::cells)). The oracle supplies the bias: a
//! DC deck of the cells gives the voltages at each wrapper's terminals, and the
//! wrapper called on its own at those voltages gives the charges. The port
//! capacitances, with the internal nodes free, are in [`ac`].

use super::cells::{charge_copies, subcircuits, ten_digits, INTERNAL_NODES, POINTS};
use super::rf::{charge_keys, intrinsic_oracle};
use super::*;
use std::collections::BTreeMap;

mod ac;

/// The subcircuits of `INTERNAL_NODES` the oracle refuses, each with its
/// message, in the order of `REFUSED` of `update_rf_cells.py`, which holds
/// each to it.
const REFUSED: [(&str, &str); 3] = [
    ("rf_aura_blocking", TOO_MANY_PARAMETERS),
    ("rf_aura_drc_flag_check", TOO_MANY_PARAMETERS),
    ("rf_aura_lvs_drc", TOO_MANY_PARAMETERS),
];
const TOO_MANY_PARAMETERS: &str = "Too many parameters for subcircuit type";
/// The deck of each group of compared cells, whether it holds the `aF` cells,
/// which the oracle bins under HSPICE compatibility, and its wrapper instances
/// over both points.
const GROUPS: [(&str, bool, usize); 2] = [
    ("rf_sky130_inner", false, 20),
    ("rf_sky130_inner_af", true, 30),
];

/// The other subcircuits of `INTERNAL_NODES`, in the order of their names.
fn compared() -> Vec<String> {
    let mut names: Vec<String> = INTERNAL_NODES
        .iter()
        .filter(|c| REFUSED.iter().all(|(refused, _)| refused != *c))
        .map(|c| format!("sky130_fd_pr__{c}"))
        .collect();
    assert_eq!(names.len() + REFUSED.len(), INTERNAL_NODES.len());
    names.sort();
    names
}

/// One compared cell of the PDK: its ports and element lines, and its own
/// file where the library does not load it.
pub(super) struct Cell {
    name: String,
    ports: Vec<String>,
    body: Vec<Vec<String>>,
    file: Option<String>,
}

fn definitions(root: &Path, af: bool) -> Vec<Cell> {
    let mut library = HashMap::new();
    let devices = [
        "nfet_01v8",
        "nfet_01v8_lvt",
        "nfet_g5v0d10v5",
        "pfet_01v8",
        "pfet_01v8_mvt",
    ];
    for device in devices {
        let path = root.join(format!(
            "cells/rf_{device}/sky130_fd_pr__rf_{device}.pm3.spice"
        ));
        for (name, ports, body) in subcircuits(&path) {
            library.entry(name).or_insert((ports, body));
        }
    }
    compared()
        .into_iter()
        .filter(|name| name.contains("_aF") == af)
        .map(|name| {
            if let Some((ports, body)) = library.get(&name) {
                let (ports, body) = (ports.clone(), body.clone());
                return Cell {
                    name,
                    ports,
                    body,
                    file: None,
                };
            }
            // The cell's own file, below the directory of its device.
            let short = name.trim_start_matches("sky130_fd_pr__");
            let directory = ["rf_pfet_01v8", "rf_nfet_01v8_lvt", short]
                .into_iter()
                .find(|d| {
                    short.starts_with(d) && root.join(format!("cells/{d}/{name}.spice")).is_file()
                })
                .unwrap_or_else(|| panic!("{name}: no file"));
            let file = format!("cells/{directory}/{name}.spice");
            let (_, ports, body) = subcircuits(&root.join(&file))
                .into_iter()
                .find(|(found, ..)| *found == name)
                .unwrap_or_else(|| panic!("{name}: not in its file"));
            Cell {
                name,
                ports,
                body,
                file: Some(file),
            }
        })
        .collect()
}

/// The library and the 20 V devices, which it leaves out.
fn head(title: &str, hsa: bool, extra: &[String]) -> Vec<String> {
    let mut lines = vec![title.to_string(), "* reltol: 1e-3".into()];
    if hsa {
        lines.push("* ngbehavior: hsa".into());
    }
    lines.push("* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2".into());
    lines.extend(SKY130.iter().map(|l| l.to_string()));
    for device in ["nfet_20v0", "nfet_20v0_nvt"] {
        lines.push(format!(
            r#".include "$CAPSAICIN_PDK_SKY130/cells/{device}/sky130_fd_pr__{device}__tt_discrete.corner.spice""#
        ));
    }
    lines.extend(
        extra
            .iter()
            .map(|file| format!(r#".include "$CAPSAICIN_PDK_SKY130/{file}""#)),
    );
    lines.push(".temp 27".into());
    lines
}

/// One wrapper call inside a cell at a point.
pub(super) struct Inside {
    /// `<point>_<index in the cell>`.
    label: String,
    subckt: String,
    params: String,
    sign: f64,
}

/// A product in braces of the `aF` cells, with `mult` at its default.
fn product(expression: &str) -> f64 {
    let bare = expression.replace(['(', ')'], "").replace("mult", "1");
    let mut value = 1.0;
    let mut divide = false;
    let mut rest = bare.as_str();
    loop {
        let end = rest.find(['*', '/']).unwrap_or(rest.len());
        let factor: f64 = rest[..end]
            .parse()
            .unwrap_or_else(|_| panic!("not a product: {expression}"));
        value = if divide {
            value / factor
        } else {
            value * factor
        };
        if end == rest.len() {
            return value;
        }
        divide = rest.as_bytes()[end] == b'/';
        rest = &rest[end + 1..];
    }
}

fn evaluated(params: &str) -> String {
    let mut pieces = params.split('{');
    let mut out = pieces.next().unwrap().to_string();
    for piece in pieces {
        let (expression, after) = piece.split_once('}').expect("a closed brace");
        // Ten significant digits, as the generator writes them.
        let value: f64 = format!("{:.9e}", product(expression)).parse().unwrap();
        out += &format!("{value}{after}");
    }
    out
}

/// The DC deck of the cells at each of `POINTS`, and the wrappers in them.
fn dc_deck(cells: &[Cell], hsa: bool) -> (Vec<String>, Vec<Inside>) {
    let files: Vec<String> = cells.iter().filter_map(|c| c.file.clone()).collect();
    let mut lines = head(
        "* The FETs of the pinned sky130 RF cells with a node inside: the voltages",
        hsa,
        &files,
    );
    lines.insert(
        1,
        "* of their wrappers' terminals and their intrinsic biases, at DC.".into(),
    );
    let mut inside = Vec::new();
    let points = cells.iter().flat_map(|c| POINTS.map(|bias| (c, bias)));
    for (n, (cell, [vd, vg, vb])) in points.enumerate() {
        let n = n + 1;
        let name = &cell.name;
        let sign = if name.contains("pfet") { -1.0 } else { 1.0 };
        let tops: Vec<String> = cell.ports.iter().map(|p| format!("n{n}_{p}")).collect();
        lines.push(format!("* device x{n} {name}"));
        lines.push(format!("x{n} {} {name}", tops.join(" ")));
        for (port, top) in cell.ports.iter().zip(&tops) {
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
            lines.push(format!("v{top} {top} 0 {}", sign * volts));
        }
        let calls = cell
            .body
            .iter()
            .filter(|words| words[0].starts_with(['x', 'X']));
        for (k, words) in calls.enumerate() {
            let end = words.iter().rposition(|w| !w.contains('=')).unwrap();
            // Four terminals, and no cell below a cell.
            assert_eq!(end, 5, "{name}: {words:?}");
            assert!(!words[end].contains("__rf_"), "{name}: {words:?}");
            inside.push(Inside {
                label: format!("{n}_{k}"),
                subckt: words[end].clone(),
                params: evaluated(&words[end + 1..].join(" ")),
                sign,
            });
        }
    }
    lines.push(".end".into());
    (lines, inside)
}

#[test]
fn a_pinned_sky130_rf_cell_with_a_node_inside_matches_the_oracle() {
    // The refusals need no PDK.
    let path = decks_dir().join("charge_ac/rf_sky130_inner.refused");
    let refused: Vec<String> = expected_text(&path)
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(str::to_string)
        .collect();
    let listed = REFUSED.map(|(c, message)| format!("sky130_fd_pr__{c}: {message}"));
    assert_eq!(refused, listed, "{}", path.display());
    for (name, af, wrappers) in GROUPS {
        compare_group(name, af, wrappers);
    }
}

fn compare_group(name: &str, af: bool, wrappers: usize) {
    let directory = decks_dir().join("charge_ac");
    let charge_name = &format!("{name}_charge");
    let path = directory.join(format!("{name}.sp"));
    let charge_path = directory.join(format!("{charge_name}.sp"));
    let circuit = parse(&charge_path);
    let mut loaded = Libraries::new();
    let Some(library) = load_library(&circuit, charge_name, &mut loaded).map(Some) else {
        assert!(!require_pdk(), "{charge_name} requires its pinned PDK");
        eprintln!("skipping {charge_name}: its PDK is not set");
        return;
    };
    let root = PathBuf::from(std::env::var_os("CAPSAICIN_PDK_SKY130").unwrap());
    let cells = definitions(&root, af);
    let (deck, inside) = dc_deck(&cells, af);
    assert_deck(name, &fs::read_to_string(&path).unwrap(), &deck);
    assert_eq!(inside.len(), wrappers, "{name}");

    let reference = path.with_extension("expected");
    let text = expected_text(&reference);
    let rtol = tolerance(&reference, &text);
    let rows = expected(&text);
    let mut keys = Vec::new();
    for wrapper in &inside {
        for kind in ["vd", "vg", "vs", "vb", "vds", "vgs", "vbs"] {
            keys.push((format!("x{}", wrapper.label), kind.to_string()));
        }
    }
    assert_keys(name, &rows, keys);
    let at = oracle_values(&rows, name);

    // One wrapper on its own per distinct call and bias, in order of first use.
    let extra: Vec<String> = Vec::new();
    let mut standalone = head(
        "* Charges of the FETs of the pinned sky130 RF cells with a node inside.",
        af,
        &extra,
    );
    let mut numbers = BTreeMap::new();
    let mut uses = Vec::new();
    for wrapper in &inside {
        let device = format!("x{}", wrapper.label);
        let [vd, vg, vs, vb] = ["vd", "vg", "vs", "vb"].map(|k| at(&device, k));
        // Keyed on the values the sources are written with.
        let bias = [vd, vg, vb].map(|v| ten_digits(v - vs));
        let bits = bias.map(f64::to_bits);
        let call = (wrapper.subckt.clone(), wrapper.params.clone(), bits);
        let next = numbers.len() + 1;
        let number = *numbers.entry(call).or_insert_with(|| {
            let call = (wrapper.subckt.as_str(), wrapper.params.as_str());
            standalone.extend(charge_copies(next, call, bias, wrapper.sign));
            next
        });
        uses.push((wrapper, number));
    }
    standalone.push(".end".into());
    let source = fs::read_to_string(&charge_path).unwrap();
    assert_deck(charge_name, &source, &standalone);
    let charge_rows = expected(&expected_text(&charge_path.with_extension("expected")));
    let keys = charge_keys(numbers.values().copied());
    assert_keys(charge_name, &charge_rows, keys);
    let charge = oracle_values(&charge_rows, charge_name);
    let checked = checked_geometries(&circuit, &resolve_deck(&circuit, library, charge_name));

    let group = ac::Group {
        name,
        cells: &cells,
        uses: &uses,
        circuit: &circuit,
        library,
        checked: &checked,
        dc: &at,
        charge: &charge,
        charge_name,
        rtol,
    };
    group.compare_ports();

    for &(wrapper, number) in &uses {
        let device = format!("x{number}");
        let what = format!("{name} @x{}", wrapper.label);
        let line = circuit
            .devices
            .iter()
            .find(|d| d.name[1..] == format!("{number}m"))
            .unwrap_or_else(|| panic!("{charge_name}: no copy of {device}"));
        let [fet] = <[Resolved; 1]>::try_from(resolve(&circuit, library, charge_name, line))
            .unwrap_or_else(|_| panic!("{charge_name}: {device} holds more than one MOSFET"));
        // The wrapper on its own is at the bias the cell holds it at.
        let middle = format!("{device}m");
        let biases = ["vds", "vgs", "vbs"].map(|v| {
            let own = charge(&middle, v);
            let held = at(&format!("x{}", wrapper.label), v);
            assert!(
                (own - held).abs() <= 1e-6,
                "{what}: {v} is {own:e} alone and {held:e} in the cell"
            );
            // A tiny `vds` passes the tolerance with either sign, and the
            // sign picks which diffusion operates as the drain.
            if v == "vds" {
                assert_eq!(
                    own < 0.0,
                    held < 0.0,
                    "{what}: the operating direction is {own:e} alone and {held:e} in the cell"
                );
            }
            wrapper.sign * own
        });
        intrinsic_oracle(
            (&dc_for_device(&fet, &checked), &fet.instance, biases),
            &charge,
            wrapper.sign,
            &device,
            charge_name,
            rtol,
        );
    }
}
