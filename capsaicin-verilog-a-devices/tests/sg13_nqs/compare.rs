//! Compiled beside the generated non-quasi-static PSP block by
//! tools/oracle/sg13-nqs: binds one SG13G2 wrapper from the PDK's own library
//! through `capsaicin-modelcard`, prints what it bound, and solves the DC
//! current into each port and the admittance matrix of the ports.
//!
//! usage: sg13-nqs LIBRARY CORNER WRAPPER CELSIUS BIASES FREQUENCIES [NAME=VALUE]...
//!
//! `BIASES` holds one bias per `;`-separated group, a voltage for each port of
//! the wrapper in its `.subckt` order; `FREQUENCIES` is a list in hertz. An
//! admittance is printed as `BIAS Y ROW,COLUMN FREQUENCY RE IM`, with
//! `FREQUENCY` an index into the list: the current into port `ROW` for a unit
//! voltage on port `COLUMN`, the other ports at AC ground.

mod common;
// Written by tools/oracle/sg13-nqs from the generated instance's fields.
mod held;

use std::process::ExitCode;

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin_modelcard::{Instance, Library, PspDevice, PSP103_INSTANCE_PARAMETERS};
use capsaicin_verilog_a_devices::Argument;
use common::{block, nodes};
use psp_device::psp103va::{PSP103VAInstance, PSP103VA};

type Error = Box<dyn std::error::Error>;

fn number(text: &str) -> Result<f64, Error> {
    text.parse().map_err(|e| format!("{text}: {e}").into())
}

fn numbers(text: &str) -> Result<Vec<f64>, Error> {
    text.split(',').map(number).collect()
}

/// The oracle's check of its own sensitivity: the value `SWNQS` is given in
/// the device instead of the card's, when the variable is set.
fn swnqs_override() -> Result<Option<f64>, Error> {
    std::env::var("SG13_NQS_SWNQS")
        .ok()
        .map(|text| number(&text))
        .transpose()
}

fn bind(device: &PspDevice, celsius: f64) -> Result<PSP103VAInstance, Error> {
    let swnqs = swnqs_override()?;
    let overrides: Vec<(&str, Argument)> = device
        .complete_arguments(&PSP103VA::PARAMETERS)?
        .into_iter()
        .map(|(name, value)| {
            let value = match swnqs {
                Some(other) if name == "SWNQS" => other,
                _ => value,
            };
            (name, Argument::from(value))
        })
        .collect();
    let mut psp =
        PSP103VAInstance::bind(celsius + 273.15, &overrides).map_err(|e| format!("{e:?}"))?;
    psp.mfactor = device.mfactor;
    Ok(psp)
}

fn describe(device: &PspDevice, psp: &PSP103VAInstance) -> Result<(), Error> {
    let resolved = &device.resolved;
    for name in PSP103_INSTANCE_PARAMETERS {
        println!("instance_parameter {name}");
    }
    println!("mos {}", resolved.ngspice_name("x1"));
    let model = resolved.ngspice_model_name("x1");
    println!("model {}", model.ok_or("the card has no expanded name")?);
    println!("kind {}", resolved.kind);
    println!("polarity {}", device.polarity);
    println!("ports {}", device.ports.join(" ").to_ascii_lowercase());
    println!("mfactor {:e}", device.mfactor);
    for (name, value) in &resolved.params {
        println!("card {name} {value:e}");
    }
    for (name, value) in &resolved.instance_params {
        println!("line {name} {value:e}");
    }
    for name in &device.unused_inputs {
        println!("unused {name}");
    }
    // What the device holds, under each name it was given.
    let bound = device.arguments(&PSP103VA::PARAMETERS);
    for (name, value) in held::parameters(psp) {
        if bound.arguments.iter().any(|&(given, _)| given == name) {
            println!("held {} {value:e}", name.to_ascii_lowercase());
        }
    }
    Ok(())
}

/// The DC currents and the admittance matrices at one bias, from one copy of
/// the device for each port driven.
fn solve(
    device: &PspDevice,
    psp: &PSP103VAInstance,
    ports: &[String],
    at: usize,
    volts: &[f64],
    frequencies: &[f64],
) -> Result<(), Error> {
    if volts.len() != ports.len() {
        return Err("a bias does not give every port a voltage".into());
    }
    let mut circuit = Circuit::new();
    for copy in 0..ports.len() {
        let outer: Vec<String> = ports.iter().map(|p| format!("{p}_{copy}")).collect();
        for (port, (node, &dc)) in outer.iter().zip(volts).enumerate() {
            let drive = Ac::new(if port == copy { 1.0 } else { 0.0 }, 0.0);
            circuit.voltage_source_ac(format!("v{node}"), node, "0", dc, drive);
        }
        // Each terminal of the device goes to the port the wrapper wires it to.
        let mut wired: [&str; 4] = [""; 4];
        for (node, port) in wired.iter_mut().zip(&device.ports) {
            let index = ports.iter().position(|p| p.eq_ignore_ascii_case(port));
            *node = &outer[index.ok_or("a terminal is wired to no port")?];
        }
        circuit.nonlinear(format!("N{copy}"), nodes(psp, &format!("n{copy}"), wired));
    }
    let assembly = circuit.assemble()?;
    let instances: Vec<usize> = (0..ports.len())
        .map(|copy| assembly.nonlinear.find(&format!("N{copy}")).unwrap())
        .collect();
    let block = block(&vec![psp.clone(); ports.len()], true);
    let options = Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-14,
        gmin: 0.0, // ngspice supplies gmin to the model through $simparam.
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &instances)?;
    op.solve()?;
    // Without refinement small real parts lose digits on this model.
    let ac = AcAnalysis::around(&op)?.refined().sweep(frequencies)?;
    for (i, row) in ports.iter().enumerate() {
        let current = op.branch_current(&format!("v{row}_0"));
        println!("{at} I {row} {:e}", -current.ok_or("no branch current")?);
        for (copy, column) in ports.iter().enumerate() {
            let source = format!("i(v{row}_{copy})");
            let y = ac.signal(&source).ok_or(format!("no {source} of {i}"))?;
            for (f, y) in y.iter().enumerate() {
                println!("{at} Y {row},{column} {f} {:e} {:e}", -y.re, -y.im);
            }
        }
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), Error> {
    let [library, corner, wrapper, celsius, biases, frequencies, inputs @ ..] = args else {
        return Err("too few arguments".into());
    };
    let mut instance = Instance::subckt(wrapper.as_str());
    for input in inputs {
        let (name, value) = input.split_once('=').ok_or("expected NAME=VALUE")?;
        instance = instance.with(name, number(value)?);
    }
    let library = Library::load_section(library, corner)?;
    let subckt = library.subckt(wrapper).ok_or("no such wrapper")?;
    let ports: Vec<String> = subckt.ports().map(str::to_ascii_lowercase).collect();
    let device = library.resolve_psp(&instance)?;
    if device.resolved.kind != "pspnqs103va" {
        return Err(format!(
            "`{wrapper}` selects `{}`, a `{}` card, which this non-quasi-static block \
             does not bind",
            device.resolved.bin, device.resolved.kind
        )
        .into());
    }
    let psp = bind(&device, number(celsius)?)?;
    describe(&device, &psp)?;
    let frequencies = numbers(frequencies)?;
    for (at, bias) in biases.split(';').enumerate() {
        solve(&device, &psp, &ports, at, &numbers(bias)?, &frequencies)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sg13-nqs: {error}");
            ExitCode::FAILURE
        }
    }
}
