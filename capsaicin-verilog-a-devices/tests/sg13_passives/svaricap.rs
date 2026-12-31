//! Resolve the pinned nominal sg13_hv_svaricap and exercise the resulting circuit.
//! The driver tokenizes the library file. All expressions here are from that
//! file, including the resistor that senses the well-to-substrate voltage.

use super::*;
use capsaicin::diode::{DiodeBlock, Environment, Instance, Model};
use capsaicin_modelcard::Library;
use capsaicin_netlist::expr::{parse_at, ParamScope};
use std::collections::BTreeMap;

type Params = BTreeMap<String, f64>;

struct Scope<'a> {
    corner: &'a Library,
    params: Params,
    well: f64,
}

impl ParamScope for Scope<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.params
            .get(name)
            .copied()
            .or_else(|| self.corner.global(name))
    }

    // The two dummy nodes sense ideal voltage sources through unloaded resistors.
    // Neither control moves in AC or during the gate ramp.
    fn voltage(&self, a: &str, b: &str) -> Option<f64> {
        (a == "2" && b == "4").then_some(self.well)
    }
}

impl Scope<'_> {
    fn eval(&self, text: &str) -> f64 {
        let (value, shifted) = parse_at(text, 0, 0).unwrap().eval_shifted(self).unwrap();
        assert!(value.is_finite() && shifted.is_none(), "{text}");
        value
    }
}

// Positional fields (including the element name), followed by named arguments.
struct Card {
    fields: Vec<String>,
    params: Params,
}

fn resolve(corner_path: &str, overrides: Params, well: f64) -> Vec<Card> {
    let corner = Library::load_section(corner_path, "mos_tt").unwrap();
    let wrapper = corner.subckt("sg13_hv_svaricap").unwrap();
    let mut params: Params = wrapper
        .params()
        .map(|(name, value)| (name.to_owned(), value.unwrap()))
        .collect();
    for (name, value) in overrides {
        *params.get_mut(&name).unwrap() = value;
    }
    let scope = Scope {
        corner: &corner,
        params,
        well,
    };
    let pins: Vec<_> = wrapper.ports().map(str::to_ascii_lowercase).collect();
    assert_eq!(pins.len(), 4);
    let ports: BTreeMap<_, _> = pins
        .into_iter()
        .zip(["gate", "well", "other", "sub"])
        .collect();
    let mut cards = Vec::new();
    let mut active = true;
    // The driver supplies the body of the pinned subcircuit on stdin with
    // tab-separated tokens. Expressions still carry their original operands.
    let text = std::io::read_to_string(std::io::stdin()).unwrap();
    for line in text.lines() {
        let words: Vec<_> = line.split('\t').collect();
        let start = words
            .iter()
            .position(|w| w.contains('='))
            .unwrap_or(words.len());
        let (fields, args) = words.split_at(start);
        match fields {
            [".if", test] => {
                active = scope.eval(test) != 0.0;
                continue;
            }
            [".else"] => {
                active = !active;
                continue;
            }
            [".endif"] => {
                active = true;
                continue;
            }
            _ if !active => continue,
            _ => {}
        }
        let mut fields: Vec<_> = fields.iter().map(|s| s.to_string()).collect();
        let terminals = match fields[0].as_bytes()[0] {
            b'r' | b'c' | b'd' => 2,
            b'n' => 3,
            _ if fields[0] == ".model" => 0,
            _ => panic!("unexpected wrapper statement {line}"),
        };
        for node in fields.iter_mut().skip(1).take(terminals) {
            *node = ports
                .get(node.as_str())
                .map_or_else(|| format!("xdut.{node}"), |s| s.to_string());
        }
        let params = args
            .iter()
            .map(|a| {
                let (name, expr) = a.split_once('=').unwrap();
                (name.to_owned(), scope.eval(expr))
            })
            .collect();
        cards.push(Card { fields, params });
    }
    cards
}

fn values(params: &Params) -> impl Iterator<Item = (&str, f64)> {
    params.iter().map(|(key, value)| (key.as_str(), *value))
}

fn model<'a>(cards: &'a [Card], name: &str, kind: &str) -> &'a Params {
    &cards
        .iter()
        .find(|c| c.fields == [".model", name, kind])
        .unwrap()
        .params
}

fn circuit(cards: &[Card], bias: f64, well: f64) -> (Assembly, Mosvar, DiodeBlock) {
    let mut c = Circuit::new();
    c.voltage_source_ac("vdrive", "drive", "0", bias, Ac::ONE)
        .resistor("rload", "drive", "gate", 1e5)
        .voltage_source("vwell", "well", "0", well)
        .voltage_source("vother", "other", "0", 0.0)
        .voltage_source("vsub", "sub", "0", 0.0);
    let mut instances = Vec::new();
    let mut diode = None;
    for card in cards {
        let name = &card.fields[0];
        match (&name[..1], &card.fields[1..]) {
            ("r", [p, n]) => {
                c.resistor(name, p, n, card.params["r"]);
            }
            ("c", [p, n]) => {
                assert_eq!(
                    card.params.len(),
                    1,
                    "only default initial conditions are covered"
                );
                c.capacitor(name, p, n, card.params["c"]);
            }
            ("n", [gate, bulk_internal, bulk, target]) => {
                let args: Vec<_> = values(model(cards, target, "mosvar"))
                    .chain(values(&card.params))
                    .map(|(k, v)| argument(&Mosvar::PARAMETERS, k, v))
                    .collect();
                instances.push(MosvarInstance::bind(300.15, &args).unwrap());
                let internal = Mosvar::TERMINAL_NAMES[Mosvar::PORTS..]
                    .iter()
                    .map(|s| format!("{name}#{s}"));
                c.nonlinear(
                    name,
                    [gate, bulk_internal, bulk]
                        .into_iter()
                        .cloned()
                        .chain(internal),
                );
            }
            ("d", [anode, cathode, target, flag]) => {
                assert_eq!(flag, "off"); // A startup hint; the final OP solves the active junction.
                let m = Model::new(values(model(cards, target, "d"))).unwrap();
                let i = Instance::new(values(&card.params)).unwrap();
                let block = DiodeBlock::new(&[(&m, &i)], Environment::default()).unwrap();
                c.nonlinear(name, block.connections(0, anode, cathode, "junction"));
                diode = Some(block);
            }
            _ => assert_eq!(name, ".model", "unexpected fields {:?}", card.fields),
        }
    }
    let assembly = c.assemble().unwrap();
    assert_eq!(assembly.nonlinear.names, ["nmvcap1", "nmvcap2", "dsubw"]);
    (assembly, mblock(&instances), diode.unwrap())
}

pub(super) fn run(args: &[String]) {
    let [mode, corner, w, l, nx, well, bias, rest @ ..] = args else {
        panic!("wrapper arguments")
    };
    let mut overrides: Params = [("w", w), ("l", l), ("nx", nx)]
        .map(|(k, v)| (k.to_owned(), v.parse().unwrap()))
        .into();
    if let [coefficient] = rest {
        assert_eq!(mode, "expand");
        overrides.insert("rwellvw".into(), coefficient.parse().unwrap());
    } else {
        assert!(rest.is_empty());
    }
    let well = well.parse().unwrap();
    let cards = resolve(corner, overrides, well);
    if mode == "expand" {
        for card in cards {
            print!("{}", card.fields.join(" "));
            for (k, v) in card.params {
                print!(" {k}={v:.16e}");
            }
            println!();
        }
        return;
    }
    let bias = bias.parse().unwrap();
    let (assembly, mos, diode) = circuit(&cards, bias, well);
    let blocks: &[(&dyn Block, &[usize])] = &[(&mos, &[0, 1]), (&diode, &[2])];
    if mode == "ramp" {
        let result = gate_ramp(&assembly, blocks, bias);
        samples(&result, "i(vdrive)", -1.0, "Igate");
        samples(&result, "v(gate)", 1.0, "Vgate");
    } else {
        assert_eq!(mode, "point");
        let opts = Options {
            gmin: 1e-12,
            reltol: 1e-8,
            vntol: 1e-10,
            abstol: 1e-15,
            ..Options::default()
        };
        let mut op = OperatingPoint::new(&assembly, &opts);
        for &(block, indices) in blocks {
            op.block(block, indices).unwrap();
        }
        op.solve().unwrap();
        println!("IgateDC 0 {:.16e}", -op.branch_current("vdrive").unwrap());
        println!("Isub 0 {:.16e}", -op.branch_current("vsub").unwrap());
        let freq = [1e8, 1e9];
        let ac = AcAnalysis::around(&op).unwrap().sweep(&freq).unwrap();
        let current = ac.signal("i(vdrive)").unwrap();
        let gate = ac.signal("v(gate)").unwrap();
        for (k, hz) in freq.iter().enumerate() {
            let y = -current[k] / gate[k];
            println!("ReY {hz} {:.16e}", y.re);
            println!("ImY {hz} {:.16e}", y.im);
        }
    }
}
