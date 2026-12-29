//! Compiled with the generated module by tools/oracle/bsimcmg-device.
#![allow(non_snake_case)]

mod bsimcmg;
use bsimcmg::{Bsimcmg, BsimcmgInstance};
use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
pub use capsaicin_verilog_a_devices::support;
use support::{Argument, Constants};

const PORTS: [&str; 4] = ["d", "g", "s", "b"];

fn bind(args: &[(&str, Argument)]) -> Result<Bsimcmg, String> {
    let instance = BsimcmgInstance::bind(300.15, args).map_err(|e| e.to_string())?;
    // These three features require nodes which the pinned entry point omits.
    for (name, value) in [
        ("NQSMOD", instance.NQSMOD),
        ("RGATEMOD", instance.RGATEMOD),
        ("SHMOD", instance.SHMOD),
    ] {
        if value != 0 {
            return Err(format!("bsimcmg requires {name}=0, card requests {value}"));
        }
    }
    let mut block = Bsimcmg::from_instances(&[instance]).map_err(|e| e.to_string())?;
    block.constants = Constants::CODATA_2014;
    Ok(block)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let vd = args.next().ok_or("missing drain bias")?.parse()?;
    let vg = args.next().ok_or("missing gate bias")?.parse()?;
    let parameters = args
        .map(|pair| {
            let (name, value) = pair.split_once('=').ok_or("expected NAME=value")?;
            Ok((name.to_uppercase(), Argument::from(value.parse::<f64>()?)))
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    let overrides: Vec<_> = parameters.iter().map(|(k, v)| (&**k, v.clone())).collect();
    let block = bind(&overrides)?;
    assert_eq!(Bsimcmg::TERMINAL_NAMES, ["d", "g", "s", "e", "di", "si"]);

    let options = Options {
        gmin: 0.0,
        reltol: 1e-11,
        vntol: 1e-12,
        abstol: 1e-16,
        ..Options::default()
    };
    // One unit excitation at a time. At 0 Hz the solved branch currents
    // include the response of di and si to the external terminal voltage.
    for drive in PORTS {
        let mut circuit = Circuit::new();
        for (port, dc) in PORTS.into_iter().zip([vd, vg, 0.0, 0.0]) {
            let source = format!("v{port}");
            if port == drive {
                circuit.voltage_source_ac(source, port, "0", dc, Ac::ONE);
            } else {
                circuit.voltage_source(source, port, "0", dc);
            }
        }
        circuit.nonlinear("dut", ["d", "g", "s", "b", "di", "si"]);
        let assembly = circuit.assemble()?;
        // Start di and si at their ports' biases. The model's default DITS
        // exponent is zero, for which pow(|Vdi-Vsi|, 0) needs nonzero Vds.
        let mut guess = vec![0.0; assembly.dimension()];
        for (node, volts) in [("d", vd), ("di", vd), ("g", vg)] {
            guess[assembly.node_unknown(node).unwrap() as usize] = volts;
        }
        let mut op = OperatingPoint::new(&assembly, &options).with_initial_guess(guess)?;
        op.block(&block, &[0])?;
        op.solve()?;
        let ac = AcAnalysis::around(&op)?.sweep(&[0.0])?;
        for port in PORTS {
            let source = format!("v{port}");
            if drive == PORTS[0] {
                let current = -op.branch_current(&source).ok_or("missing DC source")?;
                println!("I{port} {current:.17e}");
            }
            let g = -ac
                .signal(&format!("i({source})"))
                .ok_or("missing AC source")?[0]
                .re;
            println!("G{port}{drive} {g:.17e}");
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
