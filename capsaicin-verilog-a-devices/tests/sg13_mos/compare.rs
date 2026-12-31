//! Compiled beside the generated PSP block by tools/oracle/sg13-mos: binds
//! one SG13G2 wrapper from the PDK's own library through
//! `capsaicin-modelcard`, prints what it bound, and solves its DC terminal
//! currents at one bias.
//!
//! usage: sg13-mos LIBRARY CORNER WRAPPER CELSIUS VD VG VS VB [NAME=VALUE]...

mod common;
// Written by tools/oracle/sg13-mos from the generated instance's fields.
mod held;

use std::process::ExitCode;

use capsaicin::mna::Circuit;
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin_modelcard::{Instance, Library, PSP103_INSTANCE_PARAMETERS};
use capsaicin_verilog_a_devices::Argument;
use common::{block, nodes};
use psp_device::psp103va::{PSP103VAInstance, PSP103VA};

/// The wrapper's ports, in the order its `.subckt` line and the deck's `X`
/// line have them.
const PORTS: [&str; 4] = ["d", "g", "s", "b"];

fn run(args: &[String]) -> Result<(), String> {
    let [library, corner, wrapper, celsius, vd, vg, vs, vb, inputs @ ..] = args else {
        return Err("too few arguments".to_owned());
    };
    let number = |text: &str| text.parse::<f64>().map_err(|e| format!("{text}: {e}"));
    let mut instance = Instance::subckt(wrapper.as_str());
    for input in inputs {
        let (name, value) = input.split_once('=').ok_or("expected NAME=VALUE")?;
        instance = instance.with(name, number(value)?);
    }
    let library = Library::load_section(library, corner).map_err(|e| e.to_string())?;
    let subckt = library.subckt(wrapper).ok_or("no such wrapper")?;
    if !subckt.ports().eq(PORTS) {
        return Err(format!("`{wrapper}` does not have the ports d g s b"));
    }
    let device = library.resolve_psp(&instance).map_err(|e| e.to_string())?;
    if device.resolved.kind != "psp103va" {
        return Err(format!(
            "`{wrapper}` selects `{}`, a `{}` card, which this quasi-static block \
             does not bind: see tools/oracle/sg13-nqs",
            device.resolved.bin, device.resolved.kind
        ));
    }
    let bound = device.arguments(&PSP103VA::PARAMETERS);

    let resolved = &device.resolved;
    for name in PSP103_INSTANCE_PARAMETERS {
        println!("instance_parameter {name}");
    }
    println!("mos {}", resolved.ngspice_name("x1"));
    let model = resolved.ngspice_model_name("x1");
    println!("model {}", model.ok_or("the card has no expanded name")?);
    println!("kind {}", resolved.kind);
    println!("polarity {}", device.polarity);
    println!("ports {}", device.ports.join(" "));
    println!("mfactor {:e}", device.mfactor);
    for (name, value) in &resolved.params {
        println!("card {name} {value:e}");
    }
    for (name, value) in &resolved.instance_params {
        println!("line {name} {value:e}");
    }
    for (name, value) in &bound.unhandled {
        println!("unhandled {name} {value:e}");
    }
    for name in &device.unused_inputs {
        println!("unused {name}");
    }

    // The oracle's own check drops one argument on the way to the device.
    let dropped = std::env::var("SG13_MOS_DROP").ok();
    let overrides: Vec<(&str, Argument)> = bound
        .arguments
        .iter()
        .filter(|(name, _)| dropped.as_deref() != Some(*name))
        .map(|&(name, value)| (name, Argument::from(value)))
        .collect();
    let mut psp = PSP103VAInstance::bind(number(celsius)? + 273.15, &overrides)
        .map_err(|e| format!("{e:?}"))?;
    psp.mfactor = device.mfactor;
    // What the device holds, under each name it was given.
    for (name, value) in held::parameters(&psp) {
        if bound.arguments.iter().any(|&(bound, _)| bound == name) {
            println!("held {} {value:e}", name.to_ascii_lowercase());
        }
    }
    println!("held_mfactor {:e}", psp.mfactor);

    let mut circuit = Circuit::new();
    for (port, volts) in PORTS.iter().zip([vd, vg, vs, vb]) {
        circuit.voltage_source(format!("v{port}"), *port, "0", number(volts)?);
    }
    // Each terminal of the device goes to the port the wrapper wires it to.
    let wired = device.ports.each_ref().map(String::as_str);
    circuit.nonlinear("N1", nodes(&psp, "n1", wired));
    let assembly = circuit.assemble().map_err(|e| e.to_string())?;
    let at = assembly.nonlinear.find("N1").ok_or("N1 is not assembled")?;
    let block = block(std::slice::from_ref(&psp), true);
    let options = Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-15,
        gmin: 0.0, // ngspice supplies gmin to the model through $simparam.
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[at]).map_err(|e| e.to_string())?;
    op.solve().map_err(|e| e.to_string())?;
    for port in PORTS {
        let current = op.branch_current(&format!("v{port}"));
        println!("current {port} {:e}", -current.ok_or("no branch current")?);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sg13-mos: {error}");
            ExitCode::FAILURE
        }
    }
}
