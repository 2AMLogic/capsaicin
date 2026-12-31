//! Measurements from the PDK-bound block. The charge control uses precisely
//! the same internal-node voltages for each evaluation.
use super::{device, Vbic135t, Vbic135tInstance};
use capsaicin::ac::AcAnalysis;
use capsaicin::mna::Assembly;
use capsaicin::newton::{Block, Charges, OperatingPoint};
use capsaicin::transient::{Method, Sources, Tran, TransientAnalysis, Waveform};

pub fn charge(block: &Vbic135t, instance: &Vbic135tInstance, volts: &[f64]) {
    let node = |name| {
        Vbic135t::TERMINAL_NAMES
            .iter()
            .position(|&n| n == name)
            .unwrap()
    };
    let evaluate = |block: &Vbic135t| {
        let mut q = Charges::new(block.terminals(), 1);
        block.evaluate_charge(volts, &mut q);
        q
    };
    println!("Vbei {:.17e}", volts[node("bi")] - volts[node("ei")]);
    println!("Vbci {:.17e}", volts[node("bi")] - volts[node("ci")]);
    let q = evaluate(block);
    for row in ["bi", "ei"] {
        println!("Q{row} {:.17e}", q.charge(node(row), 0));
        for col in ["bi", "ci", "ei"] {
            println!(
                "C{row}_{col} {:.17e}",
                q.capacitance(node(row), node(col), 0)
            );
        }
    }

    // With tf=0 the signed change on the intrinsic base is the entire
    // forward storage charge. At DC the excess-phase network's xf2 voltage
    // measures the forward transport current (1 V/A).
    let mut control = instance.clone();
    control.tf = 0.0;
    let no_storage = evaluate(&device(&control));
    let forward = volts[node("xf2")];
    let tff = (q.charge(node("bi"), 0) - no_storage.charge(node("bi"), 0)) / forward;
    println!("If {forward:.17e}");
    println!("Tff {tff:.17e}");

    // Freeze only the transit time at its local value. Q and the derivative
    // of the transport current still contribute at the operating point.
    control.tf = tff;
    control.xtf = 0.0;
    control.qtf = 0.0;
    let frozen = evaluate(&device(&control));
    println!("Qbi_frozen {:.17e}", frozen.charge(node("bi"), 0));
    println!(
        "Cbi_bi_frozen {:.17e}",
        frozen.capacitance(node("bi"), node("bi"), 0)
    );
}

pub fn ac(op: &OperatingPoint<'_>) {
    std::fs::write(
        "bias.txt",
        format!(
            "{:.17e} {:.17e} {:.17e} {:.17e}\n",
            op.node_voltage("b").unwrap(),
            op.node_voltage("c").unwrap(),
            -op.branch_current("vb").unwrap(),
            -op.branch_current("vc").unwrap()
        ),
    )
    .unwrap();
    let freqs: Vec<_> = (0..=40)
        .map(|i| 1e8 * 10_f64.powf(f64::from(i) / 10.0))
        .collect();
    let sweep = AcAnalysis::around(op).unwrap().sweep(&freqs).unwrap();
    let ic = sweep.signal("i(vc)").unwrap();
    let ib = sweep.signal("i(vb)").unwrap();
    for ((f, c), b) in freqs.iter().zip(ic).zip(ib) {
        println!(
            "{f:.17e} {:.17e} {:.17e} {:.17e} {:.17e}",
            -c.re, -c.im, -b.re, -b.im
        );
    }
}

pub fn switch(assembly: &Assembly, block: &Vbic135t, low: f64) {
    let base = Waveform::pwl(vec![
        (0.0, low),
        (20e-12, low),
        (50e-12, 0.90),
        (90e-12, 0.90),
        (120e-12, low),
        (160e-12, low),
    ])
    .unwrap();
    let tran = Tran {
        method: Method::Gear2,
        reltol: 1e-7,
        vntol: 1e-8,
        abstol: 1e-13,
        ..Tran::new(0.01e-12, 160e-12)
    };
    let trace = TransientAnalysis::with_blocks(
        assembly,
        tran,
        &Sources::new([("vb", base)]),
        &Default::default(),
        &[(block, &[0])],
    )
    .unwrap()
    .run()
    .unwrap();
    let vb = trace.signal("v(b)").unwrap();
    let vc = trace.signal("v(c)").unwrap();
    let ib = trace.signal("i(vb)").unwrap();
    let ic = trace.signal("i(vc)").unwrap();
    for (i, t) in trace.times().iter().enumerate() {
        println!(
            "{t:.17e} {:.17e} {:.17e} {:.17e} {:.17e}",
            vb[i], vc[i], -ib[i], -ic[i]
        );
    }
}
