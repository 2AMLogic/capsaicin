//! Compiled beside the generated blocks by tools/oracle/sg13-wrappers.
//!
//! Each case is one `X` line of a public SG13G2 wrapper: its name, the nodes
//! it connects and the arguments it gives. Everything else (model, node order,
//! internal nodes, parameters) comes from the PDK library files, read by
//! `capsaicin-modelcard`. Nothing here reads ngspice's expansion.

pub mod cap_cmomf;
pub mod cap_cmomi;
pub mod r3_cmc;
pub use capsaicin_verilog_a_devices::support;

use cap_cmomf::{CapCmomf, CapCmomfInstance};
use cap_cmomi::{CapCmomi, CapCmomiInstance};
use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::{Block, OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_modelcard::{Instance, Library, LibraryBuilder, WrapperDevice, WrapperNode};
use r3_cmc::{R3Cmc, R3CmcInstance};
use support::{Argument, Constants, Simparam};

/// The corner sections the decks name.
fn library() -> Library {
    let models = std::env::var("SG13_MODELS").expect("SG13_MODELS names the model directory");
    LibraryBuilder::new()
        .lib_section(format!("{models}/cornerRES.lib"), "res_typ")
        .lib_section(format!("{models}/cornerCAP.lib"), "cap_typ")
        .load()
        .unwrap()
}

/// One `X` line, as `cases.txt` gives it: `name|wrapper|nodes|key=value ...`.
struct Case {
    name: String,
    nodes: Vec<String>,
    device: WrapperDevice,
}

impl Case {
    fn resolve(library: &Library, line: &str) -> Result<Self, String> {
        let [name, wrapper, nodes, arguments] = line.split('|').collect::<Vec<_>>()[..] else {
            return Err(format!("bad case line: {line}"));
        };
        let nodes: Vec<String> = nodes.split_whitespace().map(str::to_owned).collect();
        let subckt = library
            .subckt(wrapper)
            .ok_or_else(|| format!("no wrapper `{wrapper}`"))?;
        if subckt.ports().count() != nodes.len() {
            return Err(format!(
                "`{wrapper}` takes {} nodes",
                subckt.ports().count()
            ));
        }
        let mut instance = Instance::subckt(wrapper);
        for argument in arguments.split_whitespace() {
            let (key, text) = argument.split_once('=').ok_or("argument without `=`")?;
            // A selector such as `feed=same` names a parameter of the library.
            let value = text
                .parse()
                .ok()
                .or_else(|| library.global(text))
                .ok_or_else(|| format!("`{key}={text}` is not a number or a selector"))?;
            instance = instance.with(key, value);
        }
        let device = library
            .resolve_wrapper(&instance)
            .map_err(|e| e.to_string())?;
        // Nominal only: a draw is accepted where the wrapper switches
        // mismatch off, which zeroes the factor on it.
        for drawn in &device.statistical {
            if !(drawn.starts_with("nsmm_") && device.instance_params.get("sw_mman") == Some(&0.0))
            {
                return Err(format!("`{wrapper}`: statistical `{drawn}` is unsupported"));
            }
        }
        Ok(Self {
            name: name.to_owned(),
            nodes,
            device,
        })
    }

    /// The circuit node of each port of the compiled model.
    fn model_nodes(&self) -> Vec<String> {
        self.device
            .nodes
            .iter()
            .map(|node| match node {
                WrapperNode::Port(k) => self.nodes[*k].clone(),
                WrapperNode::Ground => "0".to_owned(),
                WrapperNode::Global(name) => name.clone(),
                WrapperNode::Internal(name) => format!("x1.{name}"),
            })
            .collect()
    }

    /// The arguments the generated block binds, by the names it declares. A
    /// name it does not declare is an error.
    fn arguments(&self, names: &[&'static str]) -> Result<Vec<(&'static str, Argument)>, String> {
        let mut arguments = vec![("$mfactor", Argument::from(self.device.multiplier))];
        let params = self.device.instance_params.iter();
        for (key, &value) in params.chain(&self.device.model_params) {
            let name = *names
                .iter()
                .find(|n| n.eq_ignore_ascii_case(key))
                .ok_or_else(|| format!("{}: the model has no `{key}`", self.name))?;
            if arguments.iter().any(|(n, _)| *n == name) {
                return Err(format!("{}: `{key}` is bound twice", self.name));
            }
            arguments.push((name, Argument::from(value)));
        }
        Ok(arguments)
    }

    fn bind_report(&self) {
        println!("type {}", self.device.model_type);
        println!("card {}", self.device.card);
        println!("element {}", self.device.element);
        println!("nodes {}", self.model_nodes().join(" "));
        println!("inst m {:.16e}", self.device.multiplier);
        for (key, value) in &self.device.instance_params {
            println!("inst {key} {value:.16e}");
        }
        for (key, value) in &self.device.model_params {
            println!("model {key} {value:.16e}");
        }
    }
}

fn simparams() -> Vec<Simparam> {
    vec![Simparam {
        name: "gmin".into(),
        value: 1e-12,
    }]
}

/// The generated block of a case and the circuit node of each terminal.
fn build(case: &Case, celsius: f64) -> Result<(Box<dyn Block>, Vec<String>), String> {
    let kelvin = 273.15 + celsius;
    let fail = |e: support::BindError| format!("{}: {e}", case.name);
    let (block, names): (Box<dyn Block>, &[&str]) = match &*case.device.model_type {
        "r3_cmc" => {
            let arguments = case.arguments(&R3Cmc::PARAMETERS)?;
            let instance =
                R3CmcInstance::bind_with(kelvin, &arguments, &simparams()).map_err(fail)?;
            let mut block = R3Cmc::from_instances(&[instance]).map_err(|e| e.to_string())?;
            block.constants = Constants::CODATA_2014;
            block.simparams = simparams();
            (Box::new(block), &R3Cmc::TERMINAL_NAMES)
        }
        "cap_cmomi" => {
            let arguments = case.arguments(&CapCmomi::PARAMETERS)?;
            let instance = CapCmomiInstance::bind(kelvin, &arguments).map_err(fail)?;
            let block = CapCmomi::from_instances(&[instance]).map_err(|e| e.to_string())?;
            (Box::new(block), &CapCmomi::TERMINAL_NAMES)
        }
        "cap_cmomf" => {
            let arguments = case.arguments(&CapCmomf::PARAMETERS)?;
            let instance = CapCmomfInstance::bind(kelvin, &arguments).map_err(fail)?;
            let block = CapCmomf::from_instances(&[instance]).map_err(|e| e.to_string())?;
            (Box::new(block), &CapCmomf::TERMINAL_NAMES)
        }
        other => return Err(format!("{}: unsupported model `{other}`", case.name)),
    };
    let mut nodes = case.model_nodes();
    if nodes.len() != block.ports() {
        return Err(format!(
            "{}: the wrapper connects {} of the model's {} ports",
            case.name,
            nodes.len(),
            block.ports()
        ));
    }
    nodes.extend(
        names[nodes.len()..]
            .iter()
            .map(|name| format!("{}.{name}", case.name)),
    );
    Ok((block, nodes))
}

fn options(model: &str) -> Options {
    if model == "r3_cmc" {
        Options {
            gmin: 0.0, // ngspice supplies gmin to the model through $simparam.
            reltol: 1e-12,
            vntol: 1e-13,
            abstol: 1e-17,
            ..Options::default()
        }
    } else {
        Options {
            reltol: 1e-12,
            vntol: 1e-12,
            abstol: 1e-20,
            ..Options::default()
        }
    }
}

/// A source `v<node>` from each port of the call to ground, `excited` carrying
/// the AC stimulus. A port of the model that the library ties to ground gets
/// a source `vgnd<k>` of its own, so that its current is read.
fn small_signal(case: &Case, block_nodes: &[String], volts: &[f64], excited: usize) -> Assembly {
    let mut circuit = Circuit::new();
    for (k, (node, &dc)) in case.nodes.iter().zip(volts).enumerate() {
        let ac = Ac::new(if k == excited { 1.0 } else { 0.0 }, 0.0);
        circuit.voltage_source_ac(format!("v{node}"), node, "0", dc, ac);
    }
    let mut nodes = block_nodes.to_vec();
    for (k, node) in case.device.nodes.iter().enumerate() {
        if *node == WrapperNode::Ground {
            nodes[k] = format!("gnd{k}");
            circuit.voltage_source(format!("vgnd{k}"), format!("gnd{k}"), "0", 0.0);
        }
    }
    circuit.nonlinear("dut", nodes);
    circuit.assemble().unwrap()
}

/// DC and AC of one case: the current of every source, and for a resistor the
/// thermal node.
fn point(case: &Case, celsius: f64, volts: &[f64], frequencies: &[f64]) -> Result<(), String> {
    let (block, nodes) = build(case, celsius)?;
    let resistor = case.device.model_type == "r3_cmc";
    let grounded: Vec<usize> = case
        .device
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(k, n)| (*n == WrapperNode::Ground).then_some(k))
        .collect();
    let elements: Vec<String> = case
        .nodes
        .iter()
        .map(|n| format!("v{n}"))
        .chain(grounded.iter().map(|k| format!("vgnd{k}")))
        .collect();
    for excited in 0..case.nodes.len() {
        let assembly = small_signal(case, &nodes, volts, excited);
        let mut op = OperatingPoint::new(&assembly, &options(&case.device.model_type));
        op.block(&*block, &[0]).map_err(|e| e.to_string())?;
        op.solve().map_err(|e| e.to_string())?;
        if excited == 0 {
            for element in &elements {
                let i = op.branch_current(element).unwrap();
                println!("dc:{element} 0 {i:.16e}");
            }
            if resistor {
                let at = case
                    .device
                    .nodes
                    .iter()
                    .position(|n| matches!(n, WrapperNode::Internal(_)))
                    .ok_or("a resistor wrapper without an internal thermal node")?;
                println!("dT 0 {:.16e}", op.node_voltage(&nodes[at]).unwrap());
            }
        }
        let result = AcAnalysis::around(&op)
            .map_err(|e| e.to_string())?
            .sweep(frequencies)
            .map_err(|e| e.to_string())?;
        for element in &elements {
            let current: Vec<Complex> = result.signal(&format!("i({element})")).unwrap();
            for (hz, i) in frequencies.iter().zip(&current) {
                println!("ac{excited}:re:{element} {hz} {:.16e}", i.re);
                println!("ac{excited}:im:{element} {hz} {:.16e}", i.im);
            }
        }
    }
    Ok(())
}

/// The corners of the ramp, `(seconds, volts)`, the 10 ps grid it is compared
/// on and the 0.1 ps step ceiling: those of the MoM decks.
const RAMP: [(f64, f64); 6] = [
    (0.0, 0.0),
    (20e-12, 0.0),
    (120e-12, 1.0),
    (300e-12, 1.0),
    (400e-12, 0.0),
    (600e-12, 0.0),
];

/// The linear interpolation of `wave` at `t`, which the run must cover: the
/// last grid time may differ from the stop time by rounding only.
fn sample(times: &[f64], wave: &[f64], t: f64) -> Result<f64, String> {
    let (&first, &last) = times.first().zip(times.last()).ok_or("an empty trace")?;
    if times.len() < 2 || t < first - 1e-18 || t > last + 1e-18 {
        return Err(format!("the trace does not cover {t:e} s"));
    }
    let hi = times.partition_point(|&x| x < t).clamp(1, times.len() - 1);
    let lo = hi - 1;
    let share = (t - times[lo]) / (times[hi] - times[lo]);
    Ok(wave[lo] + (wave[hi] - wave[lo]) * share)
}

/// The loaded ramp of decks/sg13-wrapper-ramp.sp.in: 1 kOhm into PLUS of a
/// `cap_cmomi` whose MINUS returns through 50 Ohm, loaded by a `cap_cmomf`.
fn ramp(
    mut interdigitated: Case,
    mut fringe: Case,
    celsius: f64,
    stop: f64,
) -> Result<(), String> {
    // The deck's `X1 p m` and `X2 q 0`.
    interdigitated.nodes = vec!["p".to_owned(), "m".to_owned()];
    fringe.nodes = vec!["q".to_owned(), "0".to_owned()];
    let (first, first_nodes) = build(&interdigitated, celsius)?;
    let (second, second_nodes) = build(&fringe, celsius)?;
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vt", "t", "0", 0.0)
        .resistor("r1", "t", "a", 1e3)
        .voltage_source("vp", "a", "p", 0.0)
        .voltage_source("vm", "m", "b", 0.0)
        .resistor("r2", "b", "0", 50.0)
        .voltage_source("vf", "a", "q", 0.0);
    circuit.nonlinear("x1", first_nodes);
    circuit.nonlinear("x2", second_nodes);
    let assembly = circuit.assemble().unwrap();
    let at = |name| assembly.nonlinear.find(name).unwrap();
    let (x1, x2) = ([at("x1")], [at("x2")]);
    let mut tran = Tran::new(10e-12, stop);
    tran.method = Method::Trapezoidal;
    tran.tmax = Some(0.1e-12);
    let sources = Sources::new([("vt", Waveform::pwl(RAMP.to_vec()).unwrap())]);
    let result = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &sources,
        &InitialConditions::default(),
        &[(&*first, &x1), (&*second, &x2)],
    )
    .map_err(|e| e.to_string())?
    .run()
    .map_err(|e| e.to_string())?;
    let times = result.times();
    for signal in ["i(vt)", "i(vp)", "i(vm)", "i(vf)", "v(p)", "v(m)"] {
        let wave = result.signal(signal).unwrap();
        for step in 1..=60 {
            let t = f64::from(step) * 10e-12;
            let value = sample(times, &wave, t).map_err(|e| format!("{signal}: {e}"))?;
            println!("{signal} {} {value:.16e}", step * 10);
        }
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let library = library();
    let cases = std::fs::read_to_string("cases.txt").map_err(|e| e.to_string())?;
    let find = |name: &str| {
        let line = cases
            .lines()
            .find(|line| line.split('|').next() == Some(name))
            .ok_or_else(|| format!("no case `{name}`"))?;
        Case::resolve(&library, line)
    };
    let number = |text: &String| text.parse::<f64>().map_err(|e| format!("{text}: {e}"));
    let list = |text: &String| {
        text.split(',')
            .map(|x| number(&x.to_owned()))
            .collect::<Result<Vec<_>, _>>()
    };
    match args {
        [mode, line] if mode == "resolve" => {
            let case = Case::resolve(&library, line)?;
            build(&case, 27.0)?;
        }
        [mode, name] if mode == "bind" => find(name)?.bind_report(),
        [mode, name, celsius, volts, frequencies] if mode == "point" => point(
            &find(name)?,
            number(celsius)?,
            &list(volts)?,
            &list(frequencies)?,
        )?,
        [mode, first, second, celsius, stop] if mode == "ramp" => {
            ramp(
                find(first)?,
                find(second)?,
                number(celsius)?,
                number(stop)?,
            )?;
        }
        _ => return Err(format!("unknown arguments {args:?}")),
    }
    Ok(())
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("sg13-wrappers: {error}");
        std::process::exit(1);
    }
}
