//! Compiled with the generated module by tools/oracle/bsimcmg-device.
#![allow(non_snake_case)]

mod bsimcmg;
use bsimcmg::{Bsimcmg, BsimcmgInstance};
use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{OperatingPoint, Options};
pub use capsaicin_verilog_a_devices::support;
use support::{Argument, BindError, Constants};

const PORTS: [&str; 4] = ["d", "g", "s", "b"];

fn expect_rejection<T>(selector: &str, result: Result<T, BindError>) -> Result<(), String> {
    match result {
        Err(BindError::OutOfRange {
            module: "bsimcmg",
            parameter,
            value: Argument::Integer(1),
        }) if parameter == selector => Ok(()),
        Err(error) => Err(format!("unexpected error for {selector}=1: {error}")),
        Ok(_) => Err(format!("accepted {selector}=1 for the six-node topology")),
    }
}

// Exercise the public constructors directly, including a later lane edited
// after binding. Each test starts with the same valid card as the DC solve.
fn check_selectors(card: &[(&str, Argument)], valid: &BsimcmgInstance) -> Result<(), String> {
    let check = |name: &str, edit: fn(&mut BsimcmgInstance)| {
        let mut incompatible = card.to_vec();
        let (_, value) = incompatible
            .iter_mut()
            .find(|(key, _)| *key == name)
            .ok_or_else(|| format!("test card is missing {name}"))?;
        *value = 1.into();
        expect_rejection(
            name,
            BsimcmgInstance::bind(valid.temperature, &incompatible),
        )?;

        let mut lanes = [valid.clone(), valid.clone()];
        edit(&mut lanes[1]);
        expect_rejection(name, Bsimcmg::from_instances(&lanes))
    };
    check("NQSMOD", |lane| lane.NQSMOD = 1)?;
    check("RGATEMOD", |lane| lane.RGATEMOD = 1)?;
    check("SHMOD", |lane| lane.SHMOD = 1)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1).peekable();
    let test_selectors = args.next_if(|arg| arg == "--check-selectors").is_some();
    let vd = args.next().ok_or("missing drain bias")?.parse()?;
    let vg = args.next().ok_or("missing gate bias")?.parse()?;
    let parameters = args
        .map(|pair| {
            let (name, value) = pair.split_once('=').ok_or("expected NAME=value")?;
            Ok((name.to_uppercase(), Argument::from(value.parse::<f64>()?)))
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    let overrides: Vec<_> = parameters.iter().map(|(k, v)| (&**k, v.clone())).collect();
    let instance = BsimcmgInstance::bind(300.15, &overrides)?;
    if test_selectors {
        check_selectors(&overrides, &instance)?;
    }
    let mut block = Bsimcmg::from_instances(&[instance])?;
    block.constants = Constants::CODATA_2014;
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
