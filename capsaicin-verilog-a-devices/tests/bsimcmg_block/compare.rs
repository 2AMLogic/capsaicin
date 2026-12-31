//! Compiled with the generated module by tools/oracle/bsimcmg-device.
#![allow(non_snake_case)]

mod bsimcmg;
use bsimcmg::{Bsimcmg, BsimcmgInstance};
use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit};
use capsaicin::newton::{Block, Charges, OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_modelcard::Asap7Corner;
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

const NODES: [&str; 6] = ["d", "g", "s", "b", "di", "si"];
const FREQUENCIES: [f64; 5] = [0.0, 1e6, 1e7, 1e8, 1e9];
type Error = Box<dyn std::error::Error>;

// Evaluate each perturbation with the other five voltages clamped, including
// the access nodes. These are device partials, before any circuit reduction.
fn report_charges(block: &Bsimcmg, volts: [f64; 6]) {
    const STEP: f64 = 1e-6;
    let evaluate = |v: &[f64]| {
        let mut q = Charges::new(NODES.len(), 1);
        block.evaluate_charge(v, &mut q);
        q
    };
    let base = evaluate(&volts);
    for (i, row) in NODES.iter().enumerate() {
        println!("Q({row}) {:.17e}", base.charge(i, 0));
    }
    for (j, col) in NODES.iter().enumerate() {
        let mut plus = volts;
        let mut minus = volts;
        plus[j] += STEP;
        minus[j] -= STEP;
        let (high, low) = (evaluate(&plus), evaluate(&minus));
        for (i, row) in NODES.iter().enumerate() {
            let fd = (high.charge(i, 0) - low.charge(i, 0)) / (2.0 * STEP);
            let c = base.capacitance(i, j, 0);
            println!("dQ({row})/dV({col}) {c:.17e}");
            println!("FD({row},{col}) {fd:.17e}");
        }
    }
}

fn switching(block: &Bsimcmg) -> Result<(), Error> {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vdd", "rail", "0", 0.7)
        .resistor("rload", "rail", "d", 5e3)
        .voltage_source("vg", "g", "0", 0.0)
        .nonlinear("dut", ["d", "g", "0", "0", "di", "si"]);
    let assembly = circuit.assemble()?;
    let gate = Waveform::pwl(vec![
        (0.0, 0.0),
        (20e-12, 0.0),
        (60e-12, 0.7),
        (100e-12, 0.7),
        (140e-12, 0.0),
        (180e-12, 0.0),
    ])?;
    let tran = Tran {
        method: Method::Gear2,
        reltol: 1e-5,
        vntol: 1e-8,
        abstol: 1e-13,
        ..Tran::new(0.25e-12, 180e-12)
    };
    let result = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::new([("vg", gate)]),
        &InitialConditions::default(),
        &[(block, &[0])],
    )?
    .run()?;
    let gate = result.signal("v(g)").ok_or("missing v(g)")?;
    let drain = result.signal("v(d)").ok_or("missing v(d)")?;
    let source = result.signal("i(vg)").ok_or("missing i(vg)")?;
    for (i, t) in result.times().iter().enumerate() {
        println!(
            "{t:.17e} {:.17e} {:.17e} {:.17e}",
            gate[i], drain[i], -source[i]
        );
    }
    Ok(())
}

// `abstol` is the current tolerance of the iteration, in amperes.
fn ports(block: &Bsimcmg, vd: f64, vg: f64, abstol: f64, dc_only: bool) -> Result<(), Error> {
    let options = Options {
        gmin: 0.0,
        reltol: 1e-11,
        vntol: 1e-12,
        abstol,
        ..Options::default()
    };
    // One unit excitation per column. di and si respond at each frequency.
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
        circuit.nonlinear("dut", NODES);
        let assembly = circuit.assemble()?;
        // Start di and si at their ports' biases. The model's default DITS
        // exponent is zero, for which pow(|Vdi-Vsi|, 0) needs nonzero Vds.
        let mut guess = vec![0.0; assembly.dimension()];
        for (node, volts) in [("d", vd), ("di", vd), ("g", vg)] {
            guess[assembly.node_unknown(node).unwrap() as usize] = volts;
        }
        let mut op = OperatingPoint::new(&assembly, &options).with_initial_guess(guess)?;
        op.block(block, &[0])?;
        op.solve()?;
        if drive == PORTS[0] {
            for port in PORTS {
                let current = -op
                    .branch_current(&format!("v{port}"))
                    .ok_or("missing DC source")?;
                println!("I{port} {current:.17e}");
            }
            if dc_only {
                return Ok(());
            }
            report_charges(block, NODES.map(|node| op.node_voltage(node).unwrap()));
        }
        let ac = AcAnalysis::around(&op)?.sweep(&FREQUENCIES)?;
        for port in PORTS {
            let source = format!("v{port}");
            let y = ac
                .signal(&format!("i({source})"))
                .ok_or("missing AC source")?;
            println!("G{port}{drive} {:.17e}", -y[0].re);
            for (&f, y) in ac.frequencies().iter().zip(&y).skip(1) {
                println!("Re(Y{port}{drive})@{f:.0}Hz {:.17e}", -y.re);
                println!("Im(Y{port}{drive})@{f:.0}Hz {:.17e}", -y.im);
            }
        }
    }
    Ok(())
}

fn block(instance: BsimcmgInstance) -> Result<Bsimcmg, BindError> {
    let mut block = Bsimcmg::from_instances(&[instance])?;
    block.constants = Constants::CODATA_2014;
    assert_eq!(Bsimcmg::TERMINAL_NAMES, ["d", "g", "s", "e", "di", "si"]);
    Ok(block)
}

// `full` adds the conductances, admittances and charges to a biased point.
fn asap7(args: &[String], full: bool) -> Result<(), Error> {
    let [root, corner, model, length, fins, temp, bias @ ..] = args else {
        return Err("expected --asap7 [--ports] PDK CORNER MODEL L NFIN TEMP [VD VG]".into());
    };
    let cards = Asap7Corner::read(root.as_ref(), corner)?;
    let params = cards.instance_parameters(model, length.parse()?, fins.parse()?)?;
    let overrides: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), (*v).into()))
        .collect();
    let block = BsimcmgInstance::bind(temp.parse::<f64>()? + 273.15, &overrides)
        .and_then(block)
        .map_err(|err| format!("ASAP7 {corner} {model}: {err}"))?;
    match bias {
        [] if !full => Ok(()),
        [vd, vg] => {
            // The cards' access resistance is 1 mOhm, so a terminal current
            // is a difference of terms near 700 A and moves in steps of
            // 1.1e-13 A. The full grid cannot settle currents below those.
            let abstol = if full { 1e-12 } else { 1e-16 };
            ports(&block, vd.parse()?, vg.parse()?, abstol, !full)
        }
        _ => Err("expected both VD and VG for a DC point".into()),
    }
}

// The complementary inverter of decks/asap7-inverter.sp.in. Both transistors
// are lanes of one generated block, each with its own internal access nodes.
const INVERTER: [(&str, &str, [&str; 6]); 2] = [
    ("mn", "nmos_rvt", ["out", "in", "0", "0", "mn_di", "mn_si"]),
    (
        "mp",
        "pmos_rvt",
        ["out", "in", "vdd", "vdd", "mp_di", "mp_si"],
    ),
];

fn inverter_circuit(vdd: f64, vin: f64) -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vdd", "vdd", "0", vdd)
        .voltage_source("vin", "in", "0", vin);
    for (name, _, nodes) in INVERTER {
        circuit.nonlinear(name, nodes);
    }
    circuit
}

fn inverter(args: &[String]) -> Result<(), Error> {
    let [root, corner, length, fins, temp, vdd, analysis @ ..] = args else {
        return Err("expected --inverter PDK CORNER L NFIN TEMP VDD dc|tran ...".into());
    };
    let cards = Asap7Corner::read(root.as_ref(), corner)?;
    let temperature = temp.parse::<f64>()? + 273.15;
    let mut instances = Vec::new();
    for (_, model, _) in INVERTER {
        let params = cards.instance_parameters(model, length.parse()?, fins.parse()?)?;
        let overrides: Vec<_> = params
            .iter()
            .map(|(k, v)| (k.as_str(), (*v).into()))
            .collect();
        instances.push(BsimcmgInstance::bind(temperature, &overrides)?);
    }
    let mut block = Bsimcmg::from_instances(&instances)?;
    block.constants = Constants::CODATA_2014;
    let vdd: f64 = vdd.parse()?;
    match analysis {
        [mode, sweep @ ..] if mode == "dc" => inverter_dc(&block, vdd, sweep),
        [mode, load, step, stop, pwl @ ..] if mode == "tran" => {
            let points = pwl
                .iter()
                .map(|point| {
                    let (t, v) = point.split_once(':').ok_or("expected T:V")?;
                    Ok((t.parse::<f64>()?, v.parse::<f64>()?))
                })
                .collect::<Result<Vec<_>, Error>>()?;
            inverter_tran(
                &block,
                vdd,
                load.parse()?,
                step.parse()?,
                stop.parse()?,
                points,
            )
        }
        _ => Err("expected dc VIN... or tran LOAD TSTEP TSTOP T:V...".into()),
    }
}

// The starting guess of both analyses, at the logic state of a low input: the
// output and the n-channel internal drain at the supply. The p-channel
// internal drain starts 1 mV below it. The cards leave DVTP1 at zero, and the
// block refuses pow(0, 0) (LRM Table 4-14), which it meets at Vds = 0.
fn low_input_state(vdd: f64, vin: f64) -> [(&'static str, f64); 7] {
    [
        ("vdd", vdd),
        ("in", vin),
        ("out", vdd),
        ("mn_di", vdd),
        ("mn_si", 0.0),
        ("mp_di", vdd - 1e-3),
        ("mp_si", vdd),
    ]
}

// Continuation in the order given. The first point starts from the low-input
// state, every later one from the solution before it, as ngspice's dc sweep
// does.
fn inverter_dc(block: &Bsimcmg, vdd: f64, sweep: &[String]) -> Result<(), Error> {
    let options = Options {
        gmin: 0.0,
        reltol: 1e-9,
        vntol: 1e-10,
        abstol: 1e-12,
        ..Options::default()
    };
    let mut volts = low_input_state(vdd, 0.0);
    for vin in sweep {
        let vin: f64 = vin.parse()?;
        let assembly = inverter_circuit(vdd, vin).assemble()?;
        let unknown = |node: &str| assembly.node_unknown(node).ok_or("missing node");
        let mut guess = vec![0.0; assembly.dimension()];
        for &(node, v) in &volts {
            guess[unknown(node)? as usize] = v;
        }
        guess[unknown("in")? as usize] = vin;
        let at = INVERTER.map(|(name, ..)| assembly.nonlinear.find(name).unwrap());
        let mut op = OperatingPoint::new(&assembly, &options).with_initial_guess(guess)?;
        op.block(block, &at)?;
        op.solve()
            .map_err(|err| format!("inverter dc at Vin={vin}: {err}"))?;
        for (node, v) in &mut volts {
            *v = op.node_voltage(node).ok_or("missing node voltage")?;
        }
        let out = op.node_voltage("out").ok_or("missing v(out)")?;
        let supply = -op.branch_current("vdd").ok_or("missing i(vdd)")?;
        println!("{vin:.17e} {out:.17e} {supply:.17e}");
    }
    Ok(())
}

fn inverter_tran(
    block: &Bsimcmg,
    vdd: f64,
    load: f64,
    step: f64,
    stop: f64,
    pwl: Vec<(f64, f64)>,
) -> Result<(), Error> {
    let first = pwl.first().ok_or("empty PWL")?.1;
    let mut circuit = inverter_circuit(vdd, first);
    circuit.capacitor("cload", "out", "0", load);
    let assembly = circuit.assemble()?;
    let at = INVERTER.map(|(name, ..)| assembly.nonlinear.find(name).unwrap());
    let tran = Tran {
        method: Method::Gear2,
        reltol: 1e-5,
        vntol: 1e-8,
        abstol: 1e-12,
        ..Tran::new(step, stop)
    };
    let result = TransientAnalysis::with_blocks_and_nodeset(
        &assembly,
        tran,
        &Sources::new([("vin", Waveform::pwl(pwl)?)]),
        &InitialConditions::default(),
        &low_input_state(vdd, first),
        &[(block, &at)],
    )?
    .run()?;
    let signal = |name: &str| result.signal(name).ok_or(format!("missing {name}"));
    let (input, out) = (signal("v(in)")?, signal("v(out)")?);
    let (gate, supply) = (signal("i(vin)")?, signal("i(vdd)")?);
    for (i, t) in result.times().iter().enumerate() {
        println!(
            "{t:.17e} {:.17e} {:.17e} {:.17e} {:.17e}",
            input[i], out[i], -gate[i], -supply[i]
        );
    }
    Ok(())
}

fn run() -> Result<(), Error> {
    let mut args = std::env::args().skip(1).peekable();
    if args.next_if(|arg| arg == "--inverter").is_some() {
        return inverter(&args.collect::<Vec<_>>());
    }
    if args.next_if(|arg| arg == "--asap7").is_some() {
        let full = args.next_if(|arg| arg == "--ports").is_some();
        return asap7(&args.collect::<Vec<_>>(), full);
    }
    let test_selectors = args.next_if(|arg| arg == "--check-selectors").is_some();
    let transient = args.next_if(|arg| arg == "--transient").is_some();
    let celsius: f64 = args.next().ok_or("missing temperature")?.parse()?;
    let bias = if transient {
        None
    } else {
        let vd = args.next().ok_or("missing drain bias")?.parse()?;
        let vg = args.next().ok_or("missing gate bias")?.parse()?;
        Some((vd, vg))
    };
    let parameters = args
        .map(|pair| {
            let (name, value) = pair.split_once('=').ok_or("expected NAME=value")?;
            Ok((name.to_uppercase(), Argument::from(value.parse::<f64>()?)))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let overrides: Vec<_> = parameters.iter().map(|(k, v)| (&**k, v.clone())).collect();
    let instance = BsimcmgInstance::bind(celsius + 273.15, &overrides)?;
    if test_selectors {
        check_selectors(&overrides, &instance)?;
    }
    let block = block(instance)?;

    match bias {
        Some((vd, vg)) => ports(&block, vd, vg, 1e-16, false),
        None => switching(&block),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
