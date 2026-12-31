//! Compiled beside the two pinned blocks by tools/oracle/sg13-passives.
//! The isolated cases use ngspice-expanded arguments. The wrapper resolves its own.
#![allow(non_snake_case)]

pub mod mosvar;
pub mod r3_cmc;
mod svaricap;
pub use capsaicin_verilog_a_devices::support;

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Assembly, Circuit};
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options};
use capsaicin::transient::{
    InitialConditions, Method, Sources, Tran, TranResult, TransientAnalysis, Waveform,
};
use mosvar::{Mosvar, MosvarInstance};
use r3_cmc::{R3Cmc, R3CmcInstance};
use std::f64::consts::TAU;
use support::{Argument, Constants, Simparam};

fn argument(names: &[&'static str], key: &str, value: f64) -> (&'static str, Argument) {
    let name = if key == "m" {
        "$mfactor"
    } else {
        *names.iter().find(|n| n.eq_ignore_ascii_case(key)).unwrap()
    };
    (name, Argument::from(value))
}

fn bindings(case: &str, names: &[&'static str]) -> Vec<(&'static str, Argument)> {
    std::fs::read_to_string(format!("{case}.params"))
        .unwrap()
        .lines()
        .map(|line| {
            let (key, value) = line.split_once(' ').unwrap();
            argument(names, key, value.parse().unwrap())
        })
        .collect()
}

fn simparams() -> Vec<Simparam> {
    vec![Simparam {
        name: "gmin".into(),
        value: 1e-12,
    }]
}

fn resistor(case: &str, celsius: f64) -> R3CmcInstance {
    let args = bindings(case, &R3Cmc::PARAMETERS);
    let mut inst = R3CmcInstance::bind_with(273.15 + celsius, &args, &simparams()).unwrap();
    inst.dt_connected = case != "rsil";
    inst
}

fn rblock(instances: &[R3CmcInstance]) -> R3Cmc {
    let mut block = R3Cmc::from_instances(instances).unwrap();
    block.constants = Constants::CODATA_2014;
    block.simparams = simparams();
    block
}

fn varactor(case: &str, celsius: f64) -> MosvarInstance {
    MosvarInstance::bind(273.15 + celsius, &bindings(case, &Mosvar::PARAMETERS)).unwrap()
}

fn mblock(instances: &[MosvarInstance]) -> Mosvar {
    let mut block = Mosvar::from_instances(instances).unwrap();
    block.constants = Constants::CODATA_2014;
    block
}

fn options() -> Options {
    Options {
        gmin: 0.0, // ngspice supplies gmin to the model through $simparam.
        reltol: 1e-12,
        vntol: 1e-13,
        abstol: 1e-17,
        ..Options::default()
    }
}

fn resistor_point(case: &str, celsius: f64, bias: f64) {
    let block = rblock(&[resistor(case, celsius)]);
    assert_eq!(
        R3Cmc::TERMINAL_NAMES,
        [
            "n1",
            "nc",
            "n2",
            "dt",
            "i1",
            "i2",
            "flow(b_re1)",
            "flow(b_re2)"
        ]
    );
    let mut circuit = Circuit::new();
    circuit.voltage_source_ac("vdrive", "a", "0", bias, Ac::ONE);
    circuit.nonlinear("dut", ["a", "0", "0", "dt", "i1", "i2", "end1", "end2"]);
    let assembly = circuit.assemble().unwrap();
    let mut op = OperatingPoint::new(&assembly, &options());
    op.block(&block, &[0]).unwrap();
    op.solve().unwrap();
    println!("I 0 {:.16e}", -op.branch_current("vdrive").unwrap());
    if case != "rsil" {
        println!("dT 0 {:.16e}", op.node_voltage("dt").unwrap());
    }
    let ac = AcAnalysis::around(&op).unwrap().sweep(&[0.0]).unwrap();
    println!("G 0 {:.16e}", -ac.signal("i(vdrive)").unwrap()[0].re);
}

fn mos_circuit(bias: f64) -> Assembly {
    assert_eq!(
        Mosvar::TERMINAL_NAMES,
        ["g", "bi", "b", "gii", "gi", "ci", "n", "flow(s_rgs)"]
    );
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("vdrive", "g", "0", bias, Ac::ONE)
        .voltage_source("vwell", "bi", "0", 0.01)
        .nonlinear("dut", ["g", "bi", "0", "gii", "gi", "ci", "n", "flow"]);
    circuit.assemble().unwrap()
}

fn mos_point(block: &Mosvar, bias: f64) {
    let assembly = mos_circuit(bias);
    let mut op = OperatingPoint::new(&assembly, &options());
    op.block(block, &[0]).unwrap();
    op.solve().unwrap();
    println!("Ig 0 {:.16e}", op.branch_current("vdrive").unwrap());
    println!("Ib 0 {:.16e}", op.branch_current("vwell").unwrap());
    let frequencies = [1e6, 1e7, 1e8, 1e9, 1e10];
    let ac = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    for (f, i) in frequencies.into_iter().zip(ac.signal("i(vdrive)").unwrap()) {
        println!("ReY {f} {:.16e}", -i.re);
        println!("ImY {f} {:.16e}", -i.im);
        println!("C {f} {:.16e}", -i.im / (TAU * f));
    }
}

fn gate_ramp(assembly: &Assembly, blocks: &[(&dyn Block, &[usize])], start: f64) -> TranResult {
    let mut tran = Tran::new(0.2e-9, 200e-9);
    tran.method = Method::Gear2;
    tran.tmax = Some(0.2e-9);
    tran.reltol = 1e-4;
    tran.vntol = 1e-8;
    tran.abstol = 1e-12;
    let drive = Waveform::pwl(vec![(0.0, start), (200e-9, -start)]).unwrap();
    let sources = Sources::new([("vdrive", drive)]);
    TransientAnalysis::with_blocks(
        assembly,
        tran,
        &sources,
        &InitialConditions::default(),
        blocks,
    )
    .unwrap()
    .run()
    .unwrap()
}

fn samples(result: &TranResult, signal: &str, sign: f64, label: &str) {
    let y = result.signal(signal).unwrap();
    let ts = result.times();
    for ns in (10..=200).step_by(10) {
        let t = f64::from(ns) / 1e9;
        let hi = ts.partition_point(|&x| x < t);
        let lo = hi - 1;
        let value = y[lo] + (y[hi] - y[lo]) * ((t - ts[lo]) / (ts[hi] - ts[lo]));
        println!("{label} {ns} {:.16e}", sign * value);
    }
}

fn ramp(block: &Mosvar, start: f64) {
    let result = gate_ramp(&mos_circuit(start), &[(block, &[0])], start);
    samples(&result, "i(vdrive)", 1.0, "Itran");
}

fn evaluate(block: &dyn Block, v: &[f64], lanes: usize) -> (Linearized, Charges) {
    let mut i = Linearized::new(block.terminals(), lanes);
    let mut q = Charges::new(block.terminals(), lanes);
    block.evaluate(v, 0.0, &mut i);
    block.evaluate_charge(v, &mut q);
    for lane in 0..lanes {
        assert!(i.is_finite(lane) && q.is_finite(lane));
    }
    (i, q)
}

/// Check every entry, including the branch-flow equations and their derivatives.
fn parity<I, B: Block>(instances: &[I], build: impl Fn(&[I]) -> B) {
    let block = build(instances);
    let n = block.terminals();
    let lanes = instances.len();
    let v: Vec<_> = (0..n * lanes).map(|k| 0.013 * (1 + k) as f64).collect();
    let (batched, charges) = evaluate(&block, &v, lanes);
    for (lane, instance) in instances.iter().enumerate() {
        let alone = build(std::slice::from_ref(instance));
        let voltage: Vec<_> = (0..n).map(|k| v[k * lanes + lane]).collect();
        let (i, q) = evaluate(&alone, &voltage, 1);
        assert_eq!(block.shorts(lane), alone.shorts(0));
        for r in 0..n {
            assert_eq!(
                batched.current(r, lane).to_bits(),
                i.current(r, 0).to_bits()
            );
            assert_eq!(charges.charge(r, lane).to_bits(), q.charge(r, 0).to_bits());
            for c in 0..n {
                assert_eq!(
                    batched.conductance(r, c, lane).to_bits(),
                    i.conductance(r, c, 0).to_bits()
                );
                assert_eq!(
                    charges.capacitance(r, c, lane).to_bits(),
                    q.capacitance(r, c, 0).to_bits()
                );
            }
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "wrapper") {
        return svaricap::run(&args[1..]);
    }
    if args == ["parity"] {
        parity(
            &[
                resistor("rsil", -40.0),
                resistor("rhigh-v", 27.0),
                resistor("rppd", 125.0),
            ],
            rblock,
        );
        parity(
            &[varactor("small", -40.0), varactor("large", 125.0)],
            mblock,
        );
        return;
    }
    let [case, temp, bias] = &args[..] else {
        panic!("expected case, temperature and bias")
    };
    let temp = temp.parse().unwrap();
    if matches!(&**case, "small" | "large") {
        let block = mblock(&[varactor(case, temp)]);
        match &**bias {
            "ramp" => ramp(&block, 2.0),
            "ramp-up" => ramp(&block, -2.0),
            _ => mos_point(&block, bias.parse().unwrap()),
        }
    } else {
        resistor_point(case, temp, bias.parse().unwrap());
    }
}
