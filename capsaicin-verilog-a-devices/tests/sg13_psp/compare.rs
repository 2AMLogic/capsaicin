//! Compiled beside the generated PSP block by tools/oracle/sg13-psp: binds
//! SG13G2 wrappers from the PDK's own libraries through `capsaicin-modelcard`
//! and solves them.
//!
//! ```text
//! sg13-psp ports LIBRARY CORNER WRAPPER CELSIUS BIASES [NAME=VALUE]...
//! sg13-psp dc LIBRARY CELSIUS VDD VIN[,VIN]...
//! sg13-psp tran LIBRARY CELSIUS VDD LOAD TSTEP TSTOP T:V[,T:V]...
//! ```
//!
//! `ports` takes one bias per `;`-separated group of `BIASES`, a voltage for
//! each port of the wrapper in its `.subckt` order, and prints the DC current
//! into each port and, from AC analysis at `FREQUENCY`, the conductance and
//! capacitance matrices of the ports. `dc` and `tran` solve an inverter of
//! `sg13_lv_nmos` and `sg13_lv_pmos`.

mod common;

use std::f64::consts::TAU;
use std::process::ExitCode;

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_modelcard::{Instance, Library, PspDevice};
use capsaicin_verilog_a_devices::Argument;
use common::{block, nodes};
use psp_device::psp103va::{PSP103VAInstance, PSP103VA};

/// The frequency of the deck's AC analyses, in hertz.
const FREQUENCY: f64 = 1e6;

/// The inverter's geometries: the wrapper and its `w` and `l` in metres.
const INVERTER: [(&str, f64, f64); 2] = [
    ("sg13_lv_nmos", 1e-6, 0.13e-6),
    ("sg13_lv_pmos", 2e-6, 0.13e-6),
];

type Error = Box<dyn std::error::Error>;

fn number(text: &str) -> Result<f64, Error> {
    text.parse().map_err(|e| format!("{text}: {e}").into())
}

/// A wrapper's ports, in lower case, the device it resolves to and the
/// instance of the generated block bound to it.
struct Bound {
    ports: Vec<String>,
    device: PspDevice,
    psp: PSP103VAInstance,
}

impl Bound {
    fn new(library: &Library, instance: &Instance, celsius: f64) -> Result<Self, Error> {
        let name = instance.name.as_str();
        let subckt = library.subckt(name).ok_or("no such wrapper")?;
        let ports = subckt.ports().map(str::to_ascii_lowercase).collect();
        let device = library.resolve_psp(instance)?;
        if device.resolved.kind != "psp103va" {
            return Err(format!(
                "`{name}` selects a `{}` card, not the quasi-static `psp103va`",
                device.resolved.kind
            )
            .into());
        }
        let overrides: Vec<(&str, Argument)> = device
            .complete_arguments(&PSP103VA::PARAMETERS)?
            .into_iter()
            .map(|(name, value)| (name, Argument::from(value)))
            .collect();
        let mut psp =
            PSP103VAInstance::bind(celsius + 273.15, &overrides).map_err(|e| format!("{e:?}"))?;
        psp.mfactor = device.mfactor;
        Ok(Self { ports, device, psp })
    }

    /// The circuit nodes of the block's terminals, with each port of the
    /// wrapper at the node `outer` names for it.
    fn nodes(&self, name: &str, outer: &[String]) -> Result<Vec<String>, Error> {
        let mut wired: [&str; 4] = [""; 4];
        for (node, port) in wired.iter_mut().zip(&self.device.ports) {
            let at = self
                .ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(port))
                .ok_or("a terminal is wired to no port")?;
            *node = &outer[at];
        }
        Ok(nodes(&self.psp, name, wired))
    }
}

fn options() -> Options {
    Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-14, // A current here resolves to about 1.5e-15 A.
        gmin: 0.0,     // ngspice supplies gmin to the model through $simparam.
        ..Options::default()
    }
}

/// DC currents, conductances and capacitances of the wrapper's ports at one
/// bias: one copy of the device for each port driven.
fn solve(bound: &Bound, at: usize, volts: &[f64]) -> Result<(), Error> {
    let ports = &bound.ports;
    if volts.len() != ports.len() {
        return Err("a bias does not give every port a voltage".into());
    }
    let mut circuit = Circuit::new();
    for (copy, _) in ports.iter().enumerate() {
        let outer: Vec<String> = ports.iter().map(|p| format!("{p}_{copy}")).collect();
        for (port, (node, &dc)) in outer.iter().zip(volts).enumerate() {
            let drive = Ac::new(if port == copy { 1.0 } else { 0.0 }, 0.0);
            circuit.voltage_source_ac(format!("v{node}"), node, "0", dc, drive);
        }
        circuit.nonlinear(
            format!("N{copy}"),
            bound.nodes(&format!("n{copy}"), &outer)?,
        );
    }
    let assembly = circuit.assemble()?;
    let instances: Vec<usize> = (0..ports.len())
        .map(|copy| assembly.nonlinear.find(&format!("N{copy}")).unwrap())
        .collect();
    let block = block(&vec![bound.psp.clone(); ports.len()], true);
    let options = options();
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &instances)?;
    op.solve()?;
    let ac = AcAnalysis::around(&op)?.sweep(&[FREQUENCY])?;
    for (i, row) in ports.iter().enumerate() {
        let current = op.branch_current(&format!("v{row}_0"));
        println!("{at} I {row} {:e}", -current.ok_or("no branch current")?);
        for (copy, column) in ports.iter().enumerate() {
            let source = format!("i(v{}_{copy})", ports[i]);
            let y = ac.signal(&source).ok_or("no AC current")?[0];
            println!("{at} G {row},{column} {:e}", -y.re);
            println!("{at} C {row},{column} {:e}", -y.im / (TAU * FREQUENCY));
        }
    }
    Ok(())
}

fn ports(args: &[String]) -> Result<(), Error> {
    let [library, corner, wrapper, celsius, biases, inputs @ ..] = args else {
        return Err("too few arguments".into());
    };
    let mut instance = Instance::subckt(wrapper.as_str());
    for input in inputs {
        let (name, value) = input.split_once('=').ok_or("expected NAME=VALUE")?;
        instance = instance.with(name, number(value)?);
    }
    let library = Library::load_section(library, corner)?;
    let bound = Bound::new(&library, &instance, number(celsius)?)?;
    let device = &bound.device;
    println!("mos {}", device.resolved.ngspice_name("x1"));
    let model = device.resolved.ngspice_model_name("x1");
    println!("model {}", model.ok_or("the card has no expanded name")?);
    println!("kind {}", device.resolved.kind);
    println!("ports {}", device.ports.join(" ").to_ascii_lowercase());
    println!("mfactor {:e}", device.mfactor);
    for (name, value) in &device.resolved.instance_params {
        println!("line {name} {value:e}");
    }
    for name in &device.unused_inputs {
        println!("unused {name}");
    }
    for (at, bias) in biases.split(';').enumerate() {
        let volts: Vec<f64> = bias.split(',').map(number).collect::<Result<_, _>>()?;
        solve(&bound, at, &volts)?;
    }
    Ok(())
}

/// The inverter: its circuit, the generated block of its two devices and the
/// instances of the circuit the block's lanes are.
fn inverter(
    library: &str,
    celsius: f64,
    vdd: f64,
    vin: f64,
    load: Option<f64>,
) -> Result<(Circuit, PSP103VA, [usize; 2]), Error> {
    let library = Library::load_section(library, "mos_tt")?;
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vdd", "vdd", "0", vdd)
        .voltage_source("vin", "in", "0", vin);
    if let Some(load) = load {
        circuit.capacitor("cload", "out", "0", load);
    }
    let mut instances = Vec::new();
    for ((wrapper, w, l), rail) in INVERTER.into_iter().zip(["0", "vdd"]) {
        let instance = Instance::subckt(wrapper).with("w", w).with("l", l);
        let bound = Bound::new(&library, &instance, celsius)?;
        // The wrapper's ports are d g s b.
        if bound.ports != ["d", "g", "s", "b"] {
            return Err(format!("`{wrapper}` does not have the ports d g s b").into());
        }
        let outer = ["out", "in", rail, rail].map(str::to_owned);
        circuit.nonlinear(wrapper, bound.nodes(wrapper, &outer)?);
        instances.push(bound.psp);
    }
    let assembly = circuit.assemble()?;
    let at = INVERTER.map(|(wrapper, ..)| assembly.nonlinear.find(wrapper).unwrap());
    Ok((circuit, block(&instances, true), at))
}

fn dc(args: &[String]) -> Result<(), Error> {
    let [library, celsius, vdd, sweep] = args else {
        return Err("expected LIBRARY CELSIUS VDD SWEEP".into());
    };
    for vin in sweep.split(',') {
        let (circuit, block, at) =
            inverter(library, number(celsius)?, number(vdd)?, number(vin)?, None)?;
        let assembly = circuit.assemble()?;
        let options = options();
        let mut op = OperatingPoint::new(&assembly, &options);
        op.block(&block, &at)?;
        op.solve()?;
        let out = op.node_voltage("out").ok_or("no output")?;
        let supply = -op.branch_current("vdd").ok_or("no supply current")?;
        println!("{vin} {out:e} {supply:e}");
    }
    Ok(())
}

fn tran(args: &[String]) -> Result<(), Error> {
    let [library, celsius, vdd, load, tstep, tstop, gate] = args else {
        return Err("expected LIBRARY CELSIUS VDD LOAD TSTEP TSTOP PWL".into());
    };
    let mut points = Vec::new();
    for point in gate.split(',') {
        let (t, v) = point.split_once(':').ok_or("expected T:V")?;
        points.push((number(t)?, number(v)?));
    }
    let (circuit, block, at) = inverter(
        library,
        number(celsius)?,
        number(vdd)?,
        points[0].1,
        Some(number(load)?),
    )?;
    let assembly = circuit.assemble()?;
    let tran = Tran {
        method: Method::Gear2,
        reltol: 1e-5,
        vntol: 1e-8,
        abstol: 1e-12,
        ..Tran::new(number(tstep)?, number(tstop)?)
    };
    let result = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::new([("vin", Waveform::pwl(points)?)]),
        &InitialConditions::default(),
        &[(&block, &at)],
    )?
    .run()?;
    let signal = |name: &str| result.signal(name).ok_or(format!("missing {name}"));
    let (out, input, supply) = (signal("v(out)")?, signal("i(vin)")?, signal("i(vdd)")?);
    for (k, t) in result.times().iter().enumerate() {
        println!("{t:e} {:e} {:e} {:e}", out[k], -input[k], -supply[k]);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let run = match args.split_first() {
        Some((mode, rest)) if mode == "ports" => ports(rest),
        Some((mode, rest)) if mode == "dc" => dc(rest),
        Some((mode, rest)) if mode == "tran" => tran(rest),
        _ => Err("expected ports, dc or tran".into()),
    };
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sg13-psp: {error}");
            ExitCode::FAILURE
        }
    }
}
