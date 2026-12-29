//! Helpers the tests share: the lowered models of the smoke fixtures beside
//! their generated blocks, and an evaluation of a block at given voltages.

#![allow(dead_code)]

use std::path::PathBuf;

use capsaicin::newton::{Block, Charges, Linearized};
use capsaicin_verilog_a::graph::Value;
use capsaicin_verilog_a::{Config, FsProvider, Lowerer, Model, Parser, Preprocessor};
use capsaicin_verilog_a_devices::Argument;

/// The resistor fixture, from the repository root.
#[allow(dead_code)]
pub const POTENTIAL: &str = "capsaicin-verilog-a/tests/fixtures/smoke/potential.va";
pub const RESISTOR: &str = "capsaicin-verilog-a/tests/fixtures/smoke/resistor.va";
/// The diode fixture, from the repository root.
pub const DIODE: &str = "capsaicin-verilog-a/tests/fixtures/smoke/diode.va";
/// The capacitor fixture, from the repository root.
pub const CAPACITOR: &str = "capsaicin-verilog-a/tests/fixtures/smoke/capacitor.va";

/// The fixture whose two `case` statements select its conductance.
pub const SELECTOR: &str = "capsaicin-verilog-a/tests/fixtures/smoke/selector.va";

/// The fixtures of the time-integral operator.
pub const FOLLOWER: &str = "capsaicin-verilog-a/tests/fixtures/smoke/follower.va";
pub const GUARDS: &str = "capsaicin-verilog-a/tests/fixtures/smoke/guards.va";
pub const INTEGRATOR: &str = "capsaicin-verilog-a/tests/fixtures/smoke/integrator.va";
pub const RESET: &str = "capsaicin-verilog-a/tests/fixtures/smoke/reset.va";
pub const EQUILIBRIUM: &str = "capsaicin-verilog-a/tests/fixtures/smoke/equilibrium.va";
pub const DUAL: &str = "capsaicin-verilog-a/tests/fixtures/smoke/dual.va";

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The lowered module `name` of the fixture at `relative`, from the
/// repository root, or the diagnostics of the run.
pub fn lower(relative: &str) -> Result<Vec<Model>, capsaicin_verilog_a::Diagnostics> {
    let stream = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(repo_root().join(relative))?;
    let tree = Parser::default().parse(stream)?;
    Lowerer::new().lower(&tree)
}

/// The one module of the fixture at `relative`.
pub fn model(relative: &str) -> Model {
    let mut models =
        lower(relative).unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    assert_eq!(models.len(), 1, "{relative}: one module");
    models.pop().unwrap()
}

/// The overrides of a binding by name, as `Model::parameter_values` takes
/// them: by index, `None` to keep a default.
pub fn indexed(model: &Model, overrides: &[(&str, Argument)]) -> Vec<Option<Value>> {
    model
        .parameters
        .iter()
        .map(|parameter| {
            overrides
                .iter()
                .find(|(name, _)| *name == parameter.name)
                .map(|(_, value)| match value {
                    Argument::Integer(i) => Value::Integer(*i),
                    Argument::Real(x) => Value::Real(*x),
                    Argument::String(s) => Value::String(s.clone()),
                })
        })
        .collect()
}

/// Evaluates `block` over `lanes` instances at the terminal voltages
/// `voltage(lane, terminal)`, in volts, and gives the linearised devices.
pub fn evaluate(
    block: &dyn Block,
    lanes: usize,
    voltage: impl Fn(usize, usize) -> f64,
    gmin: f64,
) -> Linearized {
    let terminals = block.terminals();
    let mut v = vec![0.0; terminals * lanes];
    for lane in 0..lanes {
        for terminal in 0..terminals {
            v[terminal * lanes + lane] = voltage(lane, terminal);
        }
    }
    let mut out = Linearized::new(terminals, lanes);
    block.evaluate(&v, gmin, &mut out);
    out
}

/// The charges of `block` over `lanes` instances at the terminal voltages
/// `voltage(lane, terminal)`, in volts.
pub fn charges(block: &dyn Block, lanes: usize, voltage: impl Fn(usize, usize) -> f64) -> Charges {
    let terminals = block.terminals();
    let mut v = vec![0.0; terminals * lanes];
    for lane in 0..lanes {
        for terminal in 0..terminals {
            v[terminal * lanes + lane] = voltage(lane, terminal);
        }
    }
    let mut out = Charges::new(terminals, lanes);
    block.evaluate_charge(&v, &mut out);
    out
}

/// The terminal voltages of `lanes` instances in the `[terminal][lane]`
/// layout, from `voltage(lane, terminal)`.
pub fn voltages(lanes: usize, terminals: usize, voltage: impl Fn(usize, usize) -> f64) -> Vec<f64> {
    let mut v = vec![0.0; terminals * lanes];
    for lane in 0..lanes {
        for terminal in 0..terminals {
            v[terminal * lanes + lane] = voltage(lane, terminal);
        }
    }
    v
}
