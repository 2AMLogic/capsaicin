//! Compiled with the emitted five-port block outside the checkout.
//! Both PDK wrapper shapes need its thermal port for the wrapper's shunt.
#![allow(non_snake_case)]
mod dynamics;
pub mod vbic13_5t;
pub use capsaicin_verilog_a_devices::support;

use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin_modelcard::{Instance, Library, Sg13Hbt};
use support::{Argument, Constants};
use vbic13_5t::{Vbic135t, Vbic135tInstance};

fn wire(circuit: &mut Circuit, hbt: &Sg13Hbt, name: &str, ports: &[&str]) -> Vec<String> {
    assert_eq!(ports.len(), 4 + usize::from(hbt.external_thermal));
    let substrate = format!("{name}.s");
    let thermal = ports
        .get(4)
        .map_or_else(|| format!("{name}.t"), |p| p.to_string());
    circuit
        .resistor(
            format!("{name}.rsub"),
            &substrate,
            ports[3],
            hbt.substrate_ohms,
        )
        .capacitor(
            format!("{name}.csub"),
            &substrate,
            ports[3],
            hbt.substrate_farads,
        )
        .resistor(format!("{name}.rt"), &thermal, "0", hbt.thermal_shunt_ohms);
    let names = Vbic135t::TERMINAL_NAMES;
    assert_eq!(&names[..5], ["c", "b", "e", "s", "dt"]);
    let nodes: Vec<_> = ports[..3]
        .iter()
        .map(|n| n.to_string())
        .chain([substrate, hbt.core_thermal_node(&thermal).to_owned()])
        .chain(names[5..].iter().map(|n| format!("{name}.q.{n}")))
        .collect();
    circuit.nonlinear(name, &nodes);
    nodes
}

fn device(inst: &Vbic135tInstance) -> Vbic135t {
    let mut block = Vbic135t::from_instances(std::slice::from_ref(inst)).unwrap();
    block.constants = Constants::CODATA_2014;
    block
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path, corner, wrapper, temp, mode, vc, vb, vs, overrides @ ..] = args.as_slice() else {
        panic!("expected library, corner, wrapper, Celsius, analysis, Vc, Vb, Vs and key=value arguments")
    };
    let temp: f64 = temp.parse().unwrap();
    // The switching deck supplies its collector load before the wrapper arguments.
    let mut overrides = overrides.iter();
    let rc = if mode == "switch" {
        overrides
            .next()
            .expect("missing switch load")
            .parse()
            .unwrap()
    } else {
        1000.0
    };
    let mut call = Instance::subckt(wrapper);
    for arg in overrides {
        let (key, value) = arg.split_once('=').unwrap();
        call = call.with(key, value.parse().unwrap());
    }
    // An empty corner reads a root library containing its own references
    // and corner overrides, just as the corresponding oracle deck does.
    let lib = if corner.is_empty() {
        Library::load(path)
    } else {
        Library::load_section(path, corner)
    }
    .unwrap();
    let hbt = lib.resolve_sg13_hbt(&call, temp).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    if mode == "card" {
        for (key, value) in &hbt.parameters {
            println!("{key} {value:.16e}");
        }
        for (key, value) in [
            ("rsub", hbt.substrate_ohms),
            ("csub", hbt.substrate_farads),
            ("rt", hbt.thermal_shunt_ohms),
        ] {
            println!("{key} {value:.16e}");
        }
        return;
    }
    let params: Vec<_> = hbt
        .parameters
        .iter()
        .map(|(k, v)| (k.as_str(), Argument::from(*v)))
        .collect();
    let inst = Vbic135tInstance::bind(273.15 + temp, &params).unwrap();
    let block = device(&inst);
    let mut circuit = Circuit::new();
    let vc: f64 = vc.parse().unwrap();
    let vb: f64 = vb.parse().unwrap();
    let vs: f64 = vs.parse().unwrap();
    match mode.as_str() {
        "bias" | "clamp" | "charge" => {
            circuit
                .voltage_source("vc", "c", "0", vc)
                .voltage_source("vb", "b", "0", vb);
        }
        "ac" => {
            circuit
                .voltage_source("vc", "c", "0", vc)
                .voltage_source_ac("vb", "b", "0", vb, Ac::ONE);
        }
        "amplifier" | "switch" => {
            let rb = if mode == "switch" { 100.0 } else { 20000.0 };
            circuit
                .voltage_source("vc", "vcc", "0", vc)
                .resistor("rc", "vcc", "c", rc)
                .voltage_source("vb", "input", "0", vb)
                .resistor("rb", "input", "b", rb);
        }
        _ => panic!("unknown analysis {mode}"),
    }
    circuit
        .voltage_source("ve", "e", "0", 0.0)
        .voltage_source("vs", "bulk", "0", vs);
    let mut ports = vec!["c", "b", "e", "bulk"];
    if hbt.external_thermal {
        ports.push("heat");
        if mode == "clamp" {
            circuit.voltage_source("vsink", "heat", "0", 5.0);
        } else {
            circuit.resistor("sink", "heat", "0", 5000.0);
        }
    }
    let nodes = wire(&mut circuit, &hbt, "dut", &ports);
    let assembly = circuit.assemble().unwrap();
    if mode == "switch" {
        dynamics::switch(&assembly, &block, vb);
        return;
    }
    let options = Options {
        gmin: 1e-12,
        reltol: 1e-12,
        vntol: 1e-13,
        abstol: 1e-15,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[0]).unwrap();
    op.solve().unwrap();
    assert!(op.is_converged());
    if mode == "ac" {
        dynamics::ac(&op);
        return;
    }
    if mode == "charge" {
        let volts: Vec<_> = nodes.iter().map(|n| op.node_voltage(n).unwrap()).collect();
        dynamics::charge(&block, &inst, &volts);
        return;
    }
    for (signal, source) in [("Ic", "vc"), ("Ib", "vb"), ("Ie", "ve"), ("Is", "vs")] {
        println!("{signal} {:.16e}", -op.branch_current(source).unwrap());
    }
    if hbt.external_thermal {
        println!("dT {:.16e}", op.node_voltage("heat").unwrap());
    }
    if mode == "clamp" {
        println!("Pout {:.16e}", op.branch_current("vsink").unwrap());
    }
    if mode == "amplifier" {
        for node in ["b", "c"] {
            println!("V{node} {:.16e}", op.node_voltage(node).unwrap());
        }
    }
}
