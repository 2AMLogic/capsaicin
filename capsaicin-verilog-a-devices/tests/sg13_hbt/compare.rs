//! Compiled beside the pinned VBIC block by tools/oracle/sg13-hbt. It reads
//! the command's model card from `card.params` and prints the four terminal
//! currents, positive into the device, at one bias.
#![allow(non_snake_case)]

pub mod vbic13_4t;
pub use capsaicin_verilog_a_devices::support;

use capsaicin::mna::Circuit;
use capsaicin::newton::{OperatingPoint, Options};
use support::{Argument, Constants, Simparam};
use vbic13_4t::{Vbic134t, Vbic134tInstance};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [kind, vc, vb] = &args[..] else {
        panic!("expected the transistor type and the collector and base voltages")
    };
    let mut card: Vec<(&str, Argument)> = vec![("type", kind.parse::<f64>().unwrap().into())];
    let text = std::fs::read_to_string("card.params").unwrap();
    card.extend(text.lines().map(|line| {
        let (key, value) = line.split_once(' ').unwrap();
        let name = *Vbic134t::PARAMETERS.iter().find(|n| **n == key).unwrap();
        (name, value.parse::<f64>().unwrap().into())
    }));
    let simparams = vec![Simparam {
        name: "gmin".into(),
        value: 1e-12,
    }];
    let instance = Vbic134tInstance::bind(300.15, &card).unwrap();
    let mut block = Vbic134t::from_instances(&[instance]).unwrap();
    block.constants = Constants::CODATA_2014;
    block.simparams = simparams;

    let names = Vbic134t::TERMINAL_NAMES;
    assert_eq!(names[..4], ["c", "b", "e", "s"]);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vc", "c", "0", vc.parse().unwrap())
        .voltage_source("vb", "b", "0", vb.parse().unwrap())
        .voltage_source("ve", "e", "0", 0.0)
        .voltage_source("vs", "s", "0", 0.0)
        .nonlinear("dut", names);
    let assembly = circuit.assemble().unwrap();
    let options = Options {
        gmin: 0.0, // The model reads gmin through $simparam, as under ngspice.
        reltol: 1e-12,
        vntol: 1e-13,
        abstol: 1e-15,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[0]).unwrap();
    op.solve().unwrap();
    for (signal, source) in [("Ic", "vc"), ("Ib", "vb"), ("Ie", "ve"), ("Is", "vs")] {
        println!("{signal} {:.16e}", -op.branch_current(source).unwrap());
    }
}
