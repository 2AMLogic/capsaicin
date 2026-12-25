//! Mode 2: Newton DC Operating-Point, MNA Sparsity & Counter-Based Monte Carlo Bench.
//!
//! Combines:
//! - `capsaicin_netlist` (`.param`, `.subckt`, linear SPICE subset expansion),
//! - `capsaicin::mna` (`Circuit`, `Assembly`, CSC `Pattern`, `Matrix`),
//! - `capsaicin::newton` (`Block`, `Limiter`, `OperatingPoint`, `DenseLu`,
//!   `LinearSolver`, `GminStepping`, `SourceStepping`), and
//! - `capsaicin::monte_carlo` (4x64 Philox `Sampler` + two-sample
//!   `acceptance::compare` Welch / variance-ratio / Kolmogorov-Smirnov report).

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::rc::Rc;

use capsaicin::mna::{Ac, Assembly, Circuit, Matrix, NO_SLOT};
use capsaicin::monte_carlo::acceptance;
use capsaicin::monte_carlo::{Sampler, Seed};
use capsaicin::newton::limiting::{critical_voltage, thermal_voltage};
use capsaicin::newton::{
    Block, Converged, DenseLu, Limiter, LinearSolver, Linearized, OperatingPoint, Options, Path,
    Reason, Singular, SolveError,
};
use capsaicin_netlist::FlatElement;

use crate::bsim4_mode::parse_spice_number;
use crate::json::{JsonValue, JsonWriter};

const DEFAULT_KELVIN: f64 = 300.15;
const SEED_TAG: u64 = 0xCA95_A1C1_2A4C_061C;

#[derive(Clone, Debug)]
enum BlockSpec {
    Diode {
        name: String,
        anode: String,
        cathode: String,
        is: f64,
        n: f64,
    },
    Fet {
        name: String,
        drain: String,
        gate: String,
        source: String,
        beta: f64,
        vth: f64,
        lambda: f64,
    },
    FetBulk {
        name: String,
        drain: String,
        gate: String,
        source: String,
        bulk: String,
        beta: f64,
        vth: f64,
        lambda: f64,
        is: f64,
        n: f64,
    },
    Cubic {
        name: String,
        pos: String,
        neg: String,
        g: f64,
        b: f64,
        with_gmin: bool,
    },
}

impl BlockSpec {
    fn name(&self) -> &str {
        match self {
            Self::Diode { name, .. }
            | Self::Fet { name, .. }
            | Self::FetBulk { name, .. }
            | Self::Cubic { name, .. } => name,
        }
    }

    fn kind_label(&self) -> &'static str {
        match self {
            Self::Diode { .. } => "diode",
            Self::Fet { .. } => "fet3",
            Self::FetBulk { .. } => "fet4_bulk",
            Self::Cubic { .. } => "cubic_ndr",
        }
    }

    fn terminals(&self) -> Vec<String> {
        match self {
            Self::Diode { anode, cathode, .. } => vec![anode.clone(), cathode.clone()],
            Self::Fet {
                drain,
                gate,
                source,
                ..
            } => vec![drain.clone(), gate.clone(), source.clone()],
            Self::FetBulk {
                drain,
                gate,
                source,
                bulk,
                ..
            } => vec![drain.clone(), gate.clone(), source.clone(), bulk.clone()],
            Self::Cubic { pos, neg, .. } => vec![pos.clone(), neg.clone()],
        }
    }

    fn perturbed(&self, sigma_frac: f64, z_proc: f64, z_mm1: f64, z_mm2: f64) -> Self {
        // Combine shared process draw (60% weight) + independent device mismatch (80% weight)
        // so `0.6^2 + 0.8^2 = 1.0` total variance at `sigma_frac`.
        let combined_1 = 0.6 * z_proc + 0.8 * z_mm1;
        let combined_2 = 0.6 * z_proc + 0.8 * z_mm2;
        match self {
            Self::Diode {
                name,
                anode,
                cathode,
                is,
                n,
            } => Self::Diode {
                name: name.clone(),
                anode: anode.clone(),
                cathode: cathode.clone(),
                is: (*is * (2.5 * sigma_frac * combined_1).exp()).max(1.0e-22),
                n: (*n * (1.0 + 0.35 * sigma_frac * combined_2)).clamp(0.5, 4.0),
            },
            Self::Fet {
                name,
                drain,
                gate,
                source,
                beta,
                vth,
                lambda,
            } => Self::Fet {
                name: name.clone(),
                drain: drain.clone(),
                gate: gate.clone(),
                source: source.clone(),
                beta: (*beta * (1.0 + sigma_frac * combined_2)).max(1.0e-9),
                vth: *vth + (0.45 * sigma_frac) * combined_1,
                lambda: *lambda,
            },
            Self::FetBulk {
                name,
                drain,
                gate,
                source,
                bulk,
                beta,
                vth,
                lambda,
                is,
                n,
            } => Self::FetBulk {
                name: name.clone(),
                drain: drain.clone(),
                gate: gate.clone(),
                source: source.clone(),
                bulk: bulk.clone(),
                beta: (*beta * (1.0 + sigma_frac * combined_2)).max(1.0e-9),
                vth: *vth + (0.45 * sigma_frac) * combined_1,
                lambda: *lambda,
                is: (*is * (2.0 * sigma_frac * combined_2).exp()).max(1.0e-22),
                n: *n,
            },
            Self::Cubic {
                name,
                pos,
                neg,
                g,
                b,
                with_gmin,
            } => Self::Cubic {
                name: name.clone(),
                pos: pos.clone(),
                neg: neg.clone(),
                g: *g * (1.0 + sigma_frac * combined_1),
                b: (*b * (1.0 + sigma_frac * combined_2)).max(1.0e-9),
                with_gmin: *with_gmin,
            },
        }
    }
}

/// Parses `@block` annotations from comment lines in the SPICE deck while
/// passing the deck verbatim to `capsaicin_netlist::parse_str` + `expand`.
fn parse_block_directives(deck_text: &str) -> Result<Vec<BlockSpec>, String> {
    let mut specs = Vec::new();
    for (line_idx, raw_line) in deck_text.lines().enumerate() {
        let trimmed = raw_line.trim();
        let Some(after_star) = trimmed.strip_prefix('*') else {
            continue;
        };
        let directive = after_star.trim();
        let Some(rest) = directive.strip_prefix("@block") else {
            continue;
        };
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        let line_no = line_idx + 1;
        if tokens.len() < 4 {
            return Err(format!(
                "[block:{line_no}] @block requires <kind> <name> and terminal nodes"
            ));
        }
        let kind = tokens[0].to_ascii_lowercase();
        let name = tokens[1].to_owned();
        let parse_kv = |slice: &[&str]| -> Result<Vec<(String, f64)>, String> {
            let mut kvs = Vec::new();
            for &tok in slice {
                let Some((k, v)) = tok.split_once('=') else {
                    return Err(format!(
                        "[block:{line_no}] expected param=value on @block {name}, got {tok:?}"
                    ));
                };
                let num = parse_spice_number(v).ok_or_else(|| {
                    format!("[block:{line_no}] invalid numeric value {v:?} for {k:?}")
                })?;
                if !num.is_finite() {
                    return Err(format!("[block:{line_no}] non-finite value for {k:?}"));
                }
                kvs.push((k.to_ascii_lowercase(), num));
            }
            Ok(kvs)
        };

        match kind.as_str() {
            "diode" => {
                let kvs = parse_kv(&tokens[4..])?;
                let mut is = 1.0e-14;
                let mut n = 1.0;
                for (k, v) in kvs {
                    match k.as_str() {
                        "is" => is = v,
                        "n" => n = v,
                        _ => {
                            return Err(format!(
                                "[block:{line_no}] unknown diode parameter {k:?} (supported: is, n)"
                            ))
                        }
                    }
                }
                if is <= 0.0 || n <= 0.0 {
                    return Err(format!(
                        "[block:{line_no}] diode {name}: is and n must be positive"
                    ));
                }
                specs.push(BlockSpec::Diode {
                    name,
                    anode: tokens[2].to_ascii_lowercase(),
                    cathode: tokens[3].to_ascii_lowercase(),
                    is,
                    n,
                });
            }
            "fet" => {
                if tokens.len() < 5 {
                    return Err(format!(
                        "[block:{line_no}] @block fet requires <name> <d> <g> <s>"
                    ));
                }
                let kvs = parse_kv(&tokens[5..])?;
                let mut beta = 1.0e-3;
                let mut vth = 0.7;
                let mut lambda = 0.0;
                for (k, v) in kvs {
                    match k.as_str() {
                        "beta" => beta = v,
                        "vth" => vth = v,
                        "lambda" => lambda = v,
                        _ => {
                            return Err(format!(
                                "[block:{line_no}] unknown fet parameter {k:?} (supported: beta, vth, lambda)"
                            ))
                        }
                    }
                }
                if beta <= 0.0 || lambda < 0.0 {
                    return Err(format!(
                        "[block:{line_no}] fet {name}: beta must be > 0 and lambda >= 0"
                    ));
                }
                specs.push(BlockSpec::Fet {
                    name,
                    drain: tokens[2].to_ascii_lowercase(),
                    gate: tokens[3].to_ascii_lowercase(),
                    source: tokens[4].to_ascii_lowercase(),
                    beta,
                    vth,
                    lambda,
                });
            }
            "fet_bulk" => {
                if tokens.len() < 6 {
                    return Err(format!(
                        "[block:{line_no}] @block fet_bulk requires <name> <d> <g> <s> <b>"
                    ));
                }
                let kvs = parse_kv(&tokens[6..])?;
                let mut beta = 1.0e-3;
                let mut vth = 1.0;
                let mut lambda = 0.0;
                let mut is = 1.0e-14;
                let mut n = 1.0;
                for (k, v) in kvs {
                    match k.as_str() {
                        "beta" => beta = v,
                        "vth" => vth = v,
                        "lambda" => lambda = v,
                        "is" => is = v,
                        "n" => n = v,
                        _ => {
                            return Err(format!(
                                "[block:{line_no}] unknown fet_bulk parameter {k:?} (supported: beta, vth, lambda, is, n)"
                            ))
                        }
                    }
                }
                if beta <= 0.0 || lambda < 0.0 || is <= 0.0 || n <= 0.0 {
                    return Err(format!(
                        "[block:{line_no}] fet_bulk {name}: beta, is, n must be > 0 and lambda >= 0"
                    ));
                }
                specs.push(BlockSpec::FetBulk {
                    name,
                    drain: tokens[2].to_ascii_lowercase(),
                    gate: tokens[3].to_ascii_lowercase(),
                    source: tokens[4].to_ascii_lowercase(),
                    bulk: tokens[5].to_ascii_lowercase(),
                    beta,
                    vth,
                    lambda,
                    is,
                    n,
                });
            }
            "cubic" => {
                let kvs = parse_kv(&tokens[4..])?;
                let mut g = -2.0;
                let mut b = 1.0;
                let mut with_gmin = true;
                for (k, v) in kvs {
                    match k.as_str() {
                        "g" => g = v,
                        "b" => b = v,
                        "gmin" => with_gmin = v != 0.0,
                        _ => {
                            return Err(format!(
                                "[block:{line_no}] unknown cubic parameter {k:?} (supported: g, b, gmin)"
                            ))
                        }
                    }
                }
                specs.push(BlockSpec::Cubic {
                    name,
                    pos: tokens[2].to_ascii_lowercase(),
                    neg: tokens[3].to_ascii_lowercase(),
                    g,
                    b,
                    with_gmin,
                });
            }
            other => {
                return Err(format!(
                    "[block:{line_no}] unknown @block kind {other:?}; supported: diode, fet, fet_bulk, cubic"
                ))
            }
        }
    }
    Ok(specs)
}

struct BuiltDeck {
    title: String,
    linear_elem_count: usize,
    circuit: Circuit,
    blocks: Vec<BlockSpec>,
    pinned_rail_nodes: HashSet<String>,
}

fn build_circuit(deck_text: &str, supply_scale: f64) -> Result<BuiltDeck, String> {
    let deck = capsaicin_netlist::parse_str(deck_text).map_err(|e| format!("[netlist] {e}"))?;
    let title = deck.title.clone();
    let flat = capsaicin_netlist::expand(&deck).map_err(|e| format!("[expand] {e}"))?;
    let blocks = parse_block_directives(deck_text)?;

    let mut circuit = Circuit::new();
    let mut pinned_rail_nodes = HashSet::new();

    for elem in &flat.elements {
        match elem {
            FlatElement::Resistor {
                name,
                n_plus,
                n_minus,
                ohms,
            } => {
                circuit.resistor(name, n_plus, n_minus, *ohms);
            }
            FlatElement::Capacitor {
                name,
                n_plus,
                n_minus,
                farads,
                ..
            } => {
                circuit.capacitor(name, n_plus, n_minus, *farads);
            }
            FlatElement::Inductor {
                name,
                n_plus,
                n_minus,
                henries,
                ..
            } => {
                circuit.inductor(name, n_plus, n_minus, *henries);
            }
            FlatElement::VoltageSource {
                name,
                n_plus,
                n_minus,
                dc,
                ac,
                ..
            } => {
                if n_minus == "0" {
                    pinned_rail_nodes.insert(n_plus.clone());
                } else if n_plus == "0" {
                    pinned_rail_nodes.insert(n_minus.clone());
                }
                match ac {
                    Some((mag, phase)) => {
                        circuit.voltage_source_ac(
                            name,
                            n_plus,
                            n_minus,
                            dc * supply_scale,
                            Ac::new(*mag, *phase),
                        );
                    }
                    None => {
                        circuit.voltage_source(name, n_plus, n_minus, dc * supply_scale);
                    }
                }
            }
            FlatElement::CurrentSource {
                name,
                n_plus,
                n_minus,
                dc,
                ac,
                ..
            } => match ac {
                Some((mag, phase)) => {
                    circuit.current_source_ac(
                        name,
                        n_plus,
                        n_minus,
                        dc * supply_scale,
                        Ac::new(*mag, *phase),
                    );
                }
                None => {
                    circuit.current_source(name, n_plus, n_minus, dc * supply_scale);
                }
            },
            FlatElement::Vcvs {
                name,
                n_plus,
                n_minus,
                control_plus,
                control_minus,
                gain,
            } => {
                circuit.vcvs(name, n_plus, n_minus, control_plus, control_minus, *gain);
            }
            FlatElement::Vccs {
                name,
                n_plus,
                n_minus,
                control_plus,
                control_minus,
                gain,
            } => {
                circuit.vccs(name, n_plus, n_minus, control_plus, control_minus, *gain);
            }
            FlatElement::Ccvs {
                name,
                n_plus,
                n_minus,
                sensing,
                gain,
            } => {
                circuit.ccvs(name, n_plus, n_minus, sensing, *gain);
            }
            FlatElement::Cccs {
                name,
                n_plus,
                n_minus,
                sensing,
                gain,
            } => {
                circuit.cccs(name, n_plus, n_minus, sensing, *gain);
            }
            FlatElement::Coupling {
                name,
                inductor1,
                inductor2,
                k,
            } => {
                circuit.coupling(name, inductor1, inductor2, *k);
            }
        }
    }

    for spec in &blocks {
        circuit.nonlinear(spec.name(), spec.terminals());
    }

    Ok(BuiltDeck {
        title,
        linear_elem_count: flat.elements.len(),
        circuit,
        blocks,
        pinned_rail_nodes,
    })
}

fn junction_current(voltage: f64, vt: f64, saturation: f64, gmin: f64) -> (f64, f64) {
    let exponent = (voltage / vt).exp();
    let (current, conductance) = if voltage >= -3.0 * vt {
        (saturation * (exponent - 1.0), saturation * exponent / vt)
    } else {
        let ratio = 3.0 * vt / (std::f64::consts::E * voltage);
        (
            -saturation * (1.0 + ratio.powi(3)),
            3.0 * saturation * ratio.powi(3) / voltage,
        )
    };
    (current + gmin * voltage, conductance + gmin)
}

fn fet_channel(vgs: f64, vds: f64, beta: f64, vth: f64, lambda: f64) -> (f64, f64, f64) {
    let (forward, vgs_eff, vds_eff) = if vds >= 0.0 {
        (true, vgs, vds)
    } else {
        (false, vgs - vds, -vds)
    };
    let ov = vgs_eff - vth;
    if ov <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let (id_f, gm_f, gds_f) = if vds_eff < ov {
        let base = ov * vds_eff - 0.5 * vds_eff * vds_eff;
        let mod_f = 1.0 + lambda * vds_eff;
        (
            beta * base * mod_f,
            beta * vds_eff * mod_f,
            beta * ((ov - vds_eff) * mod_f + base * lambda),
        )
    } else {
        let base = 0.5 * ov * ov;
        let mod_f = 1.0 + lambda * vds_eff;
        (beta * base * mod_f, beta * ov * mod_f, beta * base * lambda)
    };
    if forward {
        (id_f, gm_f, gds_f)
    } else {
        (-id_f, -gm_f, gds_f + gm_f)
    }
}

#[derive(Default)]
struct EvalTelemetry {
    last_gmin: f64,
    terminal_expansion: Vec<(u32, f64)>,
}

struct DiodeBlock {
    instances: Vec<usize>,
    terminal_nodes: Vec<[u32; 2]>,
    saturation: Vec<f64>,
    vt: Vec<f64>,
    limiters: Vec<Limiter>,
    telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
}

impl DiodeBlock {
    fn new(
        assembly: &Assembly,
        specs: &[(usize, &BlockSpec)],
        kelvin: f64,
        limiting: bool,
        telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
    ) -> Self {
        let mut instances = Vec::with_capacity(specs.len());
        let mut terminal_nodes = Vec::with_capacity(specs.len());
        let mut saturation = Vec::with_capacity(specs.len());
        let mut vt = Vec::with_capacity(specs.len());
        for &(idx, spec) in specs {
            if let BlockSpec::Diode { is, n, .. } = spec {
                let terms = assembly.nonlinear.terminals(idx);
                instances.push(idx);
                terminal_nodes.push([terms[0], terms[1]]);
                saturation.push(*is);
                vt.push(*n * thermal_voltage(kelvin));
            }
        }
        let limiters = if limiting {
            let vcrit = vt
                .iter()
                .zip(&saturation)
                .map(|(&v_t, &i_s)| critical_voltage(v_t, i_s))
                .collect();
            vec![Limiter::junction(0, 1, vt.clone(), vcrit)]
        } else {
            Vec::new()
        };
        Self {
            instances,
            terminal_nodes,
            saturation,
            vt,
            limiters,
            telemetry,
        }
    }
}

impl Block for DiodeBlock {
    fn terminals(&self) -> usize {
        2
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if let Some(tel) = &self.telemetry {
            let mut t = tel.borrow_mut();
            t.last_gmin = gmin;
            for lane in 0..lanes {
                for term in 0..2 {
                    let node = self.terminal_nodes[lane][term];
                    if node != NO_SLOT {
                        t.terminal_expansion.push((node, v[term * lanes + lane]));
                    }
                }
            }
        }
        for lane in 0..lanes {
            let vd = v[lane] - v[lanes + lane];
            let (i, g) = junction_current(vd, self.vt[lane], self.saturation[lane], gmin);
            out.set_current(0, lane, i);
            out.set_current(1, lane, -i);
            out.set_conductance(0, 0, lane, g);
            out.set_conductance(0, 1, lane, -g);
            out.set_conductance(1, 0, lane, -g);
            out.set_conductance(1, 1, lane, g);
        }
    }
}

struct Fet3Block {
    instances: Vec<usize>,
    terminal_nodes: Vec<[u32; 3]>,
    beta: Vec<f64>,
    vth: Vec<f64>,
    lambda: Vec<f64>,
    limiters: Vec<Limiter>,
    telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
}

impl Fet3Block {
    fn new(
        assembly: &Assembly,
        specs: &[(usize, &BlockSpec)],
        limiting: bool,
        telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
    ) -> Self {
        let mut instances = Vec::with_capacity(specs.len());
        let mut terminal_nodes = Vec::with_capacity(specs.len());
        let mut beta = Vec::with_capacity(specs.len());
        let mut vth = Vec::with_capacity(specs.len());
        let mut lambda = Vec::with_capacity(specs.len());
        for &(idx, spec) in specs {
            if let BlockSpec::Fet {
                beta: b,
                vth: vt,
                lambda: lam,
                ..
            } = spec
            {
                let terms = assembly.nonlinear.terminals(idx);
                instances.push(idx);
                terminal_nodes.push([terms[0], terms[1], terms[2]]);
                beta.push(*b);
                vth.push(*vt);
                lambda.push(*lam);
            }
        }
        let limiters = if limiting {
            vec![
                Limiter::fet(1, 2, vth.clone()),
                Limiter::fet(0, 2, vec![0.0; vth.len()]),
            ]
        } else {
            Vec::new()
        };
        Self {
            instances,
            terminal_nodes,
            beta,
            vth,
            lambda,
            limiters,
            telemetry,
        }
    }
}

impl Block for Fet3Block {
    fn terminals(&self) -> usize {
        3
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if let Some(tel) = &self.telemetry {
            let mut t = tel.borrow_mut();
            t.last_gmin = gmin;
            for lane in 0..lanes {
                for term in 0..3 {
                    let node = self.terminal_nodes[lane][term];
                    if node != NO_SLOT {
                        t.terminal_expansion.push((node, v[term * lanes + lane]));
                    }
                }
            }
        }
        for lane in 0..lanes {
            let vd = v[lane];
            let vg = v[lanes + lane];
            let vs = v[2 * lanes + lane];
            let vgs = vg - vs;
            let vds = vd - vs;
            let (id, gm, gds) =
                fet_channel(vgs, vds, self.beta[lane], self.vth[lane], self.lambda[lane]);
            let id_tot = id + gmin * vds;
            let gds_tot = gds + gmin;
            out.set_current(0, lane, id_tot);
            out.set_current(1, lane, 0.0);
            out.set_current(2, lane, -id_tot);
            for (into, scale) in [(0, 1.0), (1, 0.0), (2, -1.0)] {
                out.set_conductance(into, 0, lane, scale * gds_tot);
                out.set_conductance(into, 1, lane, scale * gm);
                out.set_conductance(into, 2, lane, scale * -(gm + gds_tot));
            }
        }
    }
}

struct FetBulkBlock {
    instances: Vec<usize>,
    terminal_nodes: Vec<[u32; 4]>,
    beta: Vec<f64>,
    vth: Vec<f64>,
    lambda: Vec<f64>,
    saturation: Vec<f64>,
    vt: Vec<f64>,
    limiters: Vec<Limiter>,
    telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
}

impl FetBulkBlock {
    fn new(
        assembly: &Assembly,
        specs: &[(usize, &BlockSpec)],
        kelvin: f64,
        limiting: bool,
        telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
    ) -> Self {
        let mut instances = Vec::with_capacity(specs.len());
        let mut terminal_nodes = Vec::with_capacity(specs.len());
        let mut beta = Vec::with_capacity(specs.len());
        let mut vth = Vec::with_capacity(specs.len());
        let mut lambda = Vec::with_capacity(specs.len());
        let mut saturation = Vec::with_capacity(specs.len());
        let mut vt = Vec::with_capacity(specs.len());
        for &(idx, spec) in specs {
            if let BlockSpec::FetBulk {
                beta: b,
                vth: v_th,
                lambda: lam,
                is,
                n,
                ..
            } = spec
            {
                let terms = assembly.nonlinear.terminals(idx);
                instances.push(idx);
                terminal_nodes.push([terms[0], terms[1], terms[2], terms[3]]);
                beta.push(*b);
                vth.push(*v_th);
                lambda.push(*lam);
                saturation.push(*is);
                vt.push(*n * thermal_voltage(kelvin));
            }
        }
        let limiters = if limiting {
            let count = vt.len();
            let vcrit: Vec<f64> = vt
                .iter()
                .zip(&saturation)
                .map(|(&v_t, &i_s)| critical_voltage(v_t, i_s))
                .collect();
            vec![
                Limiter::fet(1, 2, vth.clone()),
                Limiter::fet(0, 2, vec![0.0; count]),
                Limiter::junction(3, 0, vt.clone(), vcrit.clone()),
                Limiter::junction(3, 2, vt.clone(), vcrit),
            ]
        } else {
            Vec::new()
        };
        Self {
            instances,
            terminal_nodes,
            beta,
            vth,
            lambda,
            saturation,
            vt,
            limiters,
            telemetry,
        }
    }
}

impl Block for FetBulkBlock {
    fn terminals(&self) -> usize {
        4
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if let Some(tel) = &self.telemetry {
            let mut t = tel.borrow_mut();
            t.last_gmin = gmin;
            for lane in 0..lanes {
                for term in 0..4 {
                    let node = self.terminal_nodes[lane][term];
                    if node != NO_SLOT {
                        t.terminal_expansion.push((node, v[term * lanes + lane]));
                    }
                }
            }
        }
        for lane in 0..lanes {
            let vgs = v[lanes + lane] - v[2 * lanes + lane];
            let vds = v[lane] - v[2 * lanes + lane];
            let vbd = v[3 * lanes + lane] - v[lane];
            let vbs = v[3 * lanes + lane] - v[2 * lanes + lane];
            let (drain, gm, gds) =
                fet_channel(vgs, vds, self.beta[lane], self.vth[lane], self.lambda[lane]);
            let (to_drain, g_bd) =
                junction_current(vbd, self.vt[lane], self.saturation[lane], gmin);
            let (to_source, g_bs) =
                junction_current(vbs, self.vt[lane], self.saturation[lane], gmin);
            out.set_current(0, lane, drain - to_drain);
            out.set_current(1, lane, 0.0);
            out.set_current(2, lane, -drain - to_source);
            out.set_current(3, lane, to_drain + to_source);
            for (into, row_vals) in [
                (0, [gds + g_bd, gm, -(gm + gds), -g_bd]),
                (1, [0.0; 4]),
                (2, [-gds, -gm, gm + gds + g_bs, -g_bs]),
                (3, [-g_bd, 0.0, -g_bs, g_bd + g_bs]),
            ] {
                for (col, val) in row_vals.into_iter().enumerate() {
                    out.set_conductance(into, col, lane, val);
                }
            }
        }
    }
}

struct CubicBlock {
    instances: Vec<usize>,
    terminal_nodes: Vec<[u32; 2]>,
    g: Vec<f64>,
    b: Vec<f64>,
    with_gmin: Vec<bool>,
    telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
}

impl CubicBlock {
    fn new(
        assembly: &Assembly,
        specs: &[(usize, &BlockSpec)],
        telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
    ) -> Self {
        let mut instances = Vec::with_capacity(specs.len());
        let mut terminal_nodes = Vec::with_capacity(specs.len());
        let mut g = Vec::with_capacity(specs.len());
        let mut b = Vec::with_capacity(specs.len());
        let mut with_gmin = Vec::with_capacity(specs.len());
        for &(idx, spec) in specs {
            if let BlockSpec::Cubic {
                g: gl,
                b: bc,
                with_gmin: wg,
                ..
            } = spec
            {
                let terms = assembly.nonlinear.terminals(idx);
                instances.push(idx);
                terminal_nodes.push([terms[0], terms[1]]);
                g.push(*gl);
                b.push(*bc);
                with_gmin.push(*wg);
            }
        }
        Self {
            instances,
            terminal_nodes,
            g,
            b,
            with_gmin,
            telemetry,
        }
    }
}

impl Block for CubicBlock {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if let Some(tel) = &self.telemetry {
            let mut t = tel.borrow_mut();
            t.last_gmin = gmin;
            for lane in 0..lanes {
                for term in 0..2 {
                    let node = self.terminal_nodes[lane][term];
                    if node != NO_SLOT {
                        t.terminal_expansion.push((node, v[term * lanes + lane]));
                    }
                }
            }
        }
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let gm = if self.with_gmin[lane] { gmin } else { 0.0 };
            let current = self.g[lane] * voltage + self.b[lane] * voltage.powi(3) + gm * voltage;
            let cond = self.g[lane] + 3.0 * self.b[lane] * voltage * voltage + gm;
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            out.set_conductance(0, 0, lane, cond);
            out.set_conductance(0, 1, lane, -cond);
            out.set_conductance(1, 0, lane, -cond);
            out.set_conductance(1, 1, lane, cond);
        }
    }
}

struct BuiltBlocks {
    diode: Option<DiodeBlock>,
    fet3: Option<Fet3Block>,
    fet_bulk: Option<FetBulkBlock>,
    cubic: Option<CubicBlock>,
}

impl BuiltBlocks {
    fn new(
        assembly: &Assembly,
        specs: &[BlockSpec],
        kelvin: f64,
        limiting: bool,
        telemetry: Option<Rc<RefCell<EvalTelemetry>>>,
    ) -> Self {
        let mut diodes = Vec::new();
        let mut fet3s = Vec::new();
        let mut fet_bulks = Vec::new();
        let mut cubics = Vec::new();

        for (idx, spec) in specs.iter().enumerate() {
            match spec {
                BlockSpec::Diode { .. } => diodes.push((idx, spec)),
                BlockSpec::Fet { .. } => fet3s.push((idx, spec)),
                BlockSpec::FetBulk { .. } => fet_bulks.push((idx, spec)),
                BlockSpec::Cubic { .. } => cubics.push((idx, spec)),
            }
        }

        Self {
            diode: (!diodes.is_empty())
                .then(|| DiodeBlock::new(assembly, &diodes, kelvin, limiting, telemetry.clone())),
            fet3: (!fet3s.is_empty())
                .then(|| Fet3Block::new(assembly, &fet3s, limiting, telemetry.clone())),
            fet_bulk: (!fet_bulks.is_empty()).then(|| {
                FetBulkBlock::new(assembly, &fet_bulks, kelvin, limiting, telemetry.clone())
            }),
            cubic: (!cubics.is_empty()).then(|| CubicBlock::new(assembly, &cubics, telemetry)),
        }
    }

    fn register<'a, S: LinearSolver>(
        &'a self,
        op: &mut OperatingPoint<'a, S>,
    ) -> Result<(), String> {
        if let Some(b) = &self.diode {
            op.block(b, &b.instances).map_err(|e| e.to_string())?;
        }
        if let Some(b) = &self.fet3 {
            op.block(b, &b.instances).map_err(|e| e.to_string())?;
        }
        if let Some(b) = &self.fet_bulk {
            op.block(b, &b.instances).map_err(|e| e.to_string())?;
        }
        if let Some(b) = &self.cubic {
            op.block(b, &b.instances).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Evaluates true nonlinear KCL + branch residual norm `||F(x)||_2` at `x`
    /// and writes the stamped Jacobian `J(x)` into `out_matrix` if provided.
    fn residual_and_jacobian(
        &self,
        assembly: &Assembly,
        x: &[f64],
        gmin: f64,
        source_scale: f64,
        mut out_matrix: Option<&mut Matrix<f64>>,
    ) -> (f64, f64) {
        let mut mat = assembly.matrix::<f64>();
        assembly.resistors.stamp_dc(&mut mat);
        assembly.capacitors.stamp_dc(&mut mat);
        assembly.inductors.stamp_dc(&mut mat);
        assembly.vcvss.stamp(&mut mat);
        assembly.vccss.stamp(&mut mat);
        assembly.ccvss.stamp(&mut mat);
        assembly.cccss.stamp(&mut mat);

        let mut full_src = assembly.matrix::<f64>();
        assembly.voltage_sources.stamp_dc(&mut full_src);
        assembly.current_sources.stamp_dc(&mut full_src);
        for (_, _, slot) in full_src.pattern().entries() {
            let v = full_src.values()[slot as usize];
            if v != 0.0 {
                mat.add(slot, v);
            }
        }
        for (idx, &rhs_v) in full_src.rhs_values().iter().enumerate() {
            if rhs_v != 0.0 {
                mat.add_rhs(idx as u32, source_scale * rhs_v);
            }
        }

        let n = assembly.dimension();
        let mut f = vec![0.0; n];
        for (i, slot_f) in f.iter_mut().enumerate() {
            *slot_f = -mat.rhs(i);
        }
        for (row, col, slot) in mat.pattern().entries() {
            f[row as usize] += mat.values()[slot as usize] * x[col as usize];
        }

        let mut stamp_group = |block: &dyn Block, instances: &[usize]| {
            let terms = block.terminals();
            let lanes = instances.len();
            let mut v = vec![0.0; terms * lanes];
            for (lane, &inst) in instances.iter().enumerate() {
                let t_nodes = assembly.nonlinear.terminals(inst);
                for (t_idx, &node) in t_nodes.iter().enumerate() {
                    v[t_idx * lanes + lane] = if node == NO_SLOT {
                        0.0
                    } else {
                        x[node as usize]
                    };
                }
            }
            let mut lin = Linearized::new(terms, lanes);
            block.evaluate(&v, gmin, &mut lin);
            for (lane, &inst) in instances.iter().enumerate() {
                let t_nodes = assembly.nonlinear.terminals(inst);
                for (row, &node) in t_nodes.iter().enumerate() {
                    if node != NO_SLOT {
                        f[node as usize] += lin.current(row, lane);
                    }
                    for col in 0..terms {
                        let slot = assembly.nonlinear.slot(inst, row, col);
                        mat.add(slot, lin.conductance(row, col, lane));
                    }
                }
            }
        };

        if let Some(b) = &self.diode {
            stamp_group(b, &b.instances);
        }
        if let Some(b) = &self.fet3 {
            stamp_group(b, &b.instances);
        }
        if let Some(b) = &self.fet_bulk {
            stamp_group(b, &b.instances);
        }
        if let Some(b) = &self.cubic {
            stamp_group(b, &b.instances);
        }

        if let Some(dst) = out_matrix.as_mut() {
            **dst = mat;
        }

        let l2 = f.iter().map(|v| v * v).sum::<f64>().sqrt();
        let linf = f.iter().fold(0.0_f64, |acc, v| acc.max(v.abs()));
        (l2, linf)
    }
}

#[derive(Clone, Debug)]
struct TraceStep {
    iter: usize,
    residual_l2: f64,
    log10_residual: f64,
    dx_l2: f64,
    gmin: f64,
    limited: bool,
}

struct TracingSolver<'a> {
    inner: DenseLu,
    aux: DenseLu,
    assembly: &'a Assembly,
    blocks: &'a BuiltBlocks,
    telemetry: Rc<RefCell<EvalTelemetry>>,
    default_gmin: f64,
    full_indep_rhs_norm: f64,
    steps: Rc<RefCell<Vec<TraceStep>>>,
}

impl<'a> TracingSolver<'a> {
    fn new(
        assembly: &'a Assembly,
        blocks: &'a BuiltBlocks,
        telemetry: Rc<RefCell<EvalTelemetry>>,
        default_gmin: f64,
        steps: Rc<RefCell<Vec<TraceStep>>>,
    ) -> Self {
        let dim = assembly.dimension();
        let mut indep = assembly.matrix::<f64>();
        assembly.voltage_sources.stamp_dc(&mut indep);
        assembly.current_sources.stamp_dc(&mut indep);
        let full_indep_rhs_norm = indep.rhs_values().iter().map(|v| v * v).sum::<f64>().sqrt();
        Self {
            inner: DenseLu::new(dim),
            aux: DenseLu::new(dim),
            assembly,
            blocks,
            telemetry,
            default_gmin,
            full_indep_rhs_norm,
            steps,
        }
    }
}

impl LinearSolver for TracingSolver<'_> {
    fn solve(
        &mut self,
        matrix: &Matrix<f64>,
        rhs: &[f64],
        out: &mut [f64],
    ) -> Result<(), Singular> {
        let (last_gmin, expansion_pairs) = {
            let mut t = self.telemetry.borrow_mut();
            let g = if t.last_gmin > 0.0 {
                t.last_gmin
            } else {
                self.default_gmin
            };
            let pairs = std::mem::take(&mut t.terminal_expansion);
            (g, pairs)
        };

        self.inner.solve(matrix, rhs, out)?;
        let dx_l2 = out.iter().map(|v| v * v).sum::<f64>().sqrt();

        // Recover exact current iterate `x = J^-1 b - dx`, then overlay limited
        // terminal expansion voltages `v_exp` to evaluate true KCL residual `||F(x~)||_2`.
        let mut x_next = vec![0.0; out.len()];
        let (residual_l2, limited) = if self
            .aux
            .solve(matrix, matrix.rhs_values(), &mut x_next)
            .is_ok()
        {
            let mut x_tilde: Vec<f64> = x_next
                .iter()
                .zip(out.iter())
                .map(|(&xn, &dx)| xn - dx)
                .collect();
            let mut any_limited = false;
            for &(node, v_exp) in &expansion_pairs {
                let idx = node as usize;
                if idx < x_tilde.len() && (x_tilde[idx] - v_exp).abs() > 1.0e-11 {
                    x_tilde[idx] = v_exp;
                    any_limited = true;
                }
            }
            if !any_limited {
                let l2 = rhs.iter().map(|v| v * v).sum::<f64>().sqrt();
                (l2, false)
            } else {
                let scale = estimate_source_scale(self.assembly, matrix, self.full_indep_rhs_norm);
                let (l2, _) = self.blocks.residual_and_jacobian(
                    self.assembly,
                    &x_tilde,
                    last_gmin,
                    scale,
                    None,
                );
                (l2, true)
            }
        } else {
            let l2 = rhs.iter().map(|v| v * v).sum::<f64>().sqrt();
            (l2, false)
        };

        let log10_residual = residual_l2.max(1.0e-18).log10();
        let mut steps = self.steps.borrow_mut();
        let iter = steps.len();
        steps.push(TraceStep {
            iter,
            residual_l2,
            log10_residual,
            dx_l2,
            gmin: last_gmin,
            limited,
        });
        Ok(())
    }
}

fn estimate_source_scale(assembly: &Assembly, matrix: &Matrix<f64>, full_norm: f64) -> f64 {
    if full_norm <= 1.0e-18 {
        return 1.0;
    }
    for (v_idx, &dc) in assembly.voltage_sources.dc.iter().enumerate() {
        if dc.abs() > 1.0e-12 {
            for br in assembly.branches() {
                if let Some(u) = assembly.branch_unknown(&br.name) {
                    let rhs_val = matrix.rhs(u as usize);
                    if v_idx == 0 && (rhs_val / dc).is_finite() {
                        return (rhs_val / dc).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }
    1.0
}

struct StrategyResult {
    id: &'static str,
    label: &'static str,
    converged: bool,
    path: &'static str,
    iterations: usize,
    continuation_steps: usize,
    failure_reason: Option<String>,
    failure_kind: Option<&'static str>,
    steps: Vec<TraceStep>,
}

fn reason_kind(r: Reason) -> &'static str {
    match r {
        Reason::UnplacedInstance(_) => "UnplacedInstance",
        Reason::InvalidGminSchedule => "InvalidGminSchedule",
        Reason::InvalidSourceSchedule => "InvalidSourceSchedule",
        Reason::IterationLimit => "IterationLimit",
        Reason::Singular { .. } => "Singular",
        Reason::NonFinite { .. } => "NonFinite",
    }
}

fn path_name(p: Path) -> &'static str {
    match p {
        Path::Direct => "Direct",
        Path::GminStepping => "GminStepping",
        Path::SourceStepping => "SourceStepping",
    }
}

#[derive(Clone, Copy)]
enum StrategyKind {
    PlainDirect,
    LimitedDirect,
    GminStepping { limiting: bool },
    SourceStepping { limiting: bool },
}

fn run_strategy(
    assembly: &Assembly,
    specs: &[BlockSpec],
    options: &Options,
    kind: StrategyKind,
) -> StrategyResult {
    let (id, label, limiting) = match kind {
        StrategyKind::PlainDirect => ("plain_direct", "Plain Newton (no limiting)", false),
        StrategyKind::LimitedDirect => ("limited_direct", "Damped Newton (device limiting)", true),
        StrategyKind::GminStepping { limiting } => (
            "gmin_stepping",
            if limiting {
                "gmin Stepping (+ limiting)"
            } else {
                "gmin Stepping (10 decades)"
            },
            limiting,
        ),
        StrategyKind::SourceStepping { limiting } => (
            "source_stepping",
            if limiting {
                "Source Stepping (+ limiting)"
            } else {
                "Source Stepping (0 -> 100%)"
            },
            limiting,
        ),
    };

    let telemetry = Rc::new(RefCell::new(EvalTelemetry::default()));
    let steps_log = Rc::new(RefCell::new(Vec::new()));
    let blocks_for_trace = BuiltBlocks::new(assembly, specs, DEFAULT_KELVIN, limiting, None);
    let blocks_active = BuiltBlocks::new(
        assembly,
        specs,
        DEFAULT_KELVIN,
        limiting,
        Some(Rc::clone(&telemetry)),
    );
    let solver = TracingSolver::new(
        assembly,
        &blocks_for_trace,
        Rc::clone(&telemetry),
        options.gmin,
        Rc::clone(&steps_log),
    );

    let mut strat_opts = options.clone();
    if matches!(kind, StrategyKind::GminStepping { .. }) && strat_opts.gmin_steps == 0 {
        strat_opts.gmin_steps = 10;
    }
    if matches!(kind, StrategyKind::SourceStepping { .. }) && strat_opts.source_steps == 0 {
        strat_opts.source_steps = 10;
    }

    let mut op = OperatingPoint::with_solver(assembly, &strat_opts, solver);
    if let Err(setup_err) = blocks_active.register(&mut op) {
        return StrategyResult {
            id,
            label,
            converged: false,
            path: "Setup",
            iterations: 0,
            continuation_steps: 0,
            failure_reason: Some(setup_err),
            failure_kind: Some("Setup"),
            steps: Vec::new(),
        };
    }

    let outcome: Result<Converged, (Reason, String)> = match kind {
        StrategyKind::PlainDirect | StrategyKind::LimitedDirect => op
            .iterate(strat_opts.gmin, 1.0)
            .map(|iterations| Converged {
                path: Path::Direct,
                iterations,
                steps: 0,
            })
            .map_err(|r| (r, r.to_string())),
        StrategyKind::GminStepping { .. } => op.gmin_stepping().map_err(|nc| {
            let r = nc
                .attempts
                .last()
                .map_or(Reason::IterationLimit, |a| a.reason);
            (r, nc.to_string())
        }),
        StrategyKind::SourceStepping { .. } => op.source_stepping().map_err(|nc| {
            let r = nc
                .attempts
                .last()
                .map_or(Reason::IterationLimit, |a| a.reason);
            (r, nc.to_string())
        }),
    };

    let mut recorded = steps_log.borrow().clone();
    match outcome {
        Ok(conv) => {
            let (final_l2, _) = blocks_for_trace.residual_and_jacobian(
                assembly,
                op.solution(),
                strat_opts.gmin,
                1.0,
                None,
            );
            let final_iter = recorded.len();
            recorded.push(TraceStep {
                iter: final_iter,
                residual_l2: final_l2,
                log10_residual: final_l2.max(1.0e-18).log10(),
                dx_l2: 0.0,
                gmin: strat_opts.gmin,
                limited: false,
            });
            StrategyResult {
                id,
                label,
                converged: true,
                path: path_name(conv.path),
                iterations: conv.iterations,
                continuation_steps: conv.steps,
                failure_reason: None,
                failure_kind: None,
                steps: recorded,
            }
        }
        Err((reason, msg)) => StrategyResult {
            id,
            label,
            converged: false,
            path: match kind {
                StrategyKind::PlainDirect | StrategyKind::LimitedDirect => "Direct",
                StrategyKind::GminStepping { .. } => "GminStepping",
                StrategyKind::SourceStepping { .. } => "SourceStepping",
            },
            iterations: recorded.len(),
            continuation_steps: 0,
            failure_reason: Some(msg),
            failure_kind: Some(reason_kind(reason)),
            steps: recorded,
        },
    }
}

fn select_default_mc_target(
    assembly: &Assembly,
    specs: &[BlockSpec],
    pinned_rails: &HashSet<String>,
) -> usize {
    // Prefer a node attached to a nonlinear terminal that is not ground or an ideal voltage rail.
    for spec in specs.iter().rev() {
        for term in spec.terminals() {
            if term != "0" && !pinned_rails.contains(&term) {
                if let Some(u) = assembly.node_unknown(&term) {
                    return u as usize;
                }
            }
        }
    }
    for k in 0..assembly.node_count() {
        let name = assembly.node_name(k as u32);
        if !pinned_rails.contains(name) {
            return k;
        }
    }
    0
}

struct McAuditRow {
    index: u64,
    word0_hex: String,
    z_process: f64,
    z_mismatch0: f64,
    value: f64,
}

struct McSummary {
    target_unknown: String,
    target_index: usize,
    requested_samples: usize,
    converged_samples: usize,
    seed_lo: u64,
    sigma_pct: f64,
    nominal_value: Option<f64>,
    mean: Option<f64>,
    std_dev: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    p05: Option<f64>,
    p50: Option<f64>,
    p95: Option<f64>,
    reordered_bit_identical: bool,
    bins: Vec<(f64, f64, usize)>,
    audit_rows: Vec<McAuditRow>,
    acceptance_report: Option<acceptance::Report>,
}

struct McJob<'a> {
    assembly: &'a Assembly,
    specs: &'a [BlockSpec],
    options: &'a Options,
    limiting: bool,
    target_idx: usize,
}

fn solve_mc_sample(
    job: &McJob<'_>,
    sampler: &Sampler,
    sample_idx: u64,
    sigma_frac: f64,
) -> Option<(f64, [u64; 4], f64, f64)> {
    let sample = sampler.sample(sample_idx);
    let words0 = sample.words(0);
    let z_proc = sample.normal(0);
    let mut z_mm0 = 0.0;
    let mut perturbed = Vec::with_capacity(job.specs.len());
    for (i, spec) in job.specs.iter().enumerate() {
        let s1 = 1 + (i as u64) * 2;
        let s2 = 2 + (i as u64) * 2;
        let zm1 = sample.normal(s1);
        let zm2 = sample.normal(s2);
        if i == 0 {
            z_mm0 = zm1;
        }
        perturbed.push(spec.perturbed(sigma_frac, z_proc, zm1, zm2));
    }

    let blocks = BuiltBlocks::new(job.assembly, &perturbed, DEFAULT_KELVIN, job.limiting, None);
    let mut op = OperatingPoint::new(job.assembly, job.options);
    blocks.register(&mut op).ok()?;
    if job.specs.is_empty() {
        op.iterate(job.options.gmin, 1.0).ok()?;
    } else {
        op.solve().ok()?;
    }
    let val = *op.solution().get(job.target_idx)?;
    val.is_finite().then_some((val, words0, z_proc, z_mm0))
}

fn run_monte_carlo(
    job: &McJob<'_>,
    nominal_value: Option<f64>,
    n_samples: usize,
    seed_lo: u64,
    sigma_pct: f64,
) -> McSummary {
    let assembly = job.assembly;
    let specs = job.specs;
    let target_idx = job.target_idx;
    let target_unknown = if target_idx < assembly.dimension() {
        assembly.unknown_name(target_idx)
    } else {
        String::from("none")
    };

    if assembly.dimension() == 0 || specs.is_empty() || sigma_pct <= 0.0 {
        return McSummary {
            target_unknown,
            target_index: target_idx,
            requested_samples: n_samples,
            converged_samples: 0,
            seed_lo,
            sigma_pct,
            nominal_value,
            mean: None,
            std_dev: None,
            min: None,
            max: None,
            p05: None,
            p50: None,
            p95: None,
            reordered_bit_identical: true,
            bins: Vec::new(),
            audit_rows: Vec::new(),
            acceptance_report: None,
        };
    }

    let sigma_frac = sigma_pct * 0.01;
    let sampler_a = Sampler::new(Seed([seed_lo, SEED_TAG]));
    let sampler_b = Sampler::new(Seed([seed_lo ^ 0x9E37_79B9_7F4A_7C15, SEED_TAG]));

    let mut values_a = Vec::with_capacity(n_samples);
    let mut audit_rows = Vec::new();

    for k in 0..(n_samples as u64) {
        if let Some((val, words0, z_proc, z_mm0)) = solve_mc_sample(job, &sampler_a, k, sigma_frac)
        {
            if audit_rows.len() < 6 {
                let mut hex = String::with_capacity(18);
                let _ = write!(hex, "0x{:016x}", words0[0]);
                audit_rows.push(McAuditRow {
                    index: k,
                    word0_hex: hex,
                    z_process: z_proc,
                    z_mismatch0: z_mm0,
                    value: val,
                });
            }
            values_a.push(val);
        }
    }

    // Verify counter-based out-of-order bit-identical reproducibility on sample `n_samples / 2`.
    let probe_k = (n_samples as u64) / 2;
    let reordered_bit_identical = match (
        solve_mc_sample(job, &sampler_a, probe_k, sigma_frac),
        solve_mc_sample(job, &sampler_a, probe_k, sigma_frac),
    ) {
        (Some((v1, w1, _, _)), Some((v2, w2, _, _))) => v1.to_bits() == v2.to_bits() && w1 == w2,
        (None, None) => true,
        _ => false,
    };

    if values_a.len() < 2 {
        return McSummary {
            target_unknown,
            target_index: target_idx,
            requested_samples: n_samples,
            converged_samples: values_a.len(),
            seed_lo,
            sigma_pct,
            nominal_value,
            mean: values_a.first().copied(),
            std_dev: None,
            min: values_a.first().copied(),
            max: values_a.first().copied(),
            p05: values_a.first().copied(),
            p50: values_a.first().copied(),
            p95: values_a.first().copied(),
            reordered_bit_identical,
            bins: Vec::new(),
            audit_rows,
            acceptance_report: None,
        };
    }

    let n_f = values_a.len() as f64;
    let mean = values_a.iter().sum::<f64>() / n_f;
    let var = values_a.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n_f - 1.0);
    let std_dev = var.sqrt();

    let mut sorted = values_a.clone();
    sorted.sort_by(f64::total_cmp);
    let min = *sorted.first().unwrap_or(&mean);
    let max = *sorted.last().unwrap_or(&mean);
    let quantile = |q: f64| -> f64 {
        let pos = (q * ((sorted.len() - 1) as f64)).clamp(0.0, (sorted.len() - 1) as f64);
        let lo = pos.floor() as usize;
        let hi = pos.ceil() as usize;
        let frac = pos - (lo as f64);
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    };
    let p05 = quantile(0.05);
    let p50 = quantile(0.50);
    let p95 = quantile(0.95);

    let bin_count = 20usize;
    let mut bins = Vec::with_capacity(bin_count);
    let span = (max - min).max(1.0e-15);
    let width = span / (bin_count as f64);
    let mut counts = vec![0usize; bin_count];
    for &v in &values_a {
        let mut idx = ((v - min) / width).floor() as usize;
        if idx >= bin_count {
            idx = bin_count - 1;
        }
        counts[idx] += 1;
    }
    for (i, &c) in counts.iter().enumerate() {
        let b_lo = min + (i as f64) * width;
        let b_hi = b_lo + width;
        bins.push((b_lo, b_hi, c));
    }

    // Second independent Philox stream batch for `capsaicin::monte_carlo::acceptance::compare`.
    let mut values_b = Vec::with_capacity(n_samples);
    for k in 0..(n_samples as u64) {
        if let Some((val, _, _, _)) = solve_mc_sample(job, &sampler_b, k, sigma_frac) {
            values_b.push(val);
        }
    }
    let acceptance_report = if values_b.len() > 1 && var > 0.0 {
        let mean_b = values_b.iter().sum::<f64>() / (values_b.len() as f64);
        let var_b = values_b.iter().map(|x| (x - mean_b).powi(2)).sum::<f64>()
            / ((values_b.len() - 1) as f64);
        if var_b > 0.0 {
            Some(acceptance::compare(&values_a, &values_b))
        } else {
            None
        }
    } else {
        None
    };

    McSummary {
        target_unknown,
        target_index: target_idx,
        requested_samples: n_samples,
        converged_samples: values_a.len(),
        seed_lo,
        sigma_pct,
        nominal_value,
        mean: Some(mean),
        std_dev: Some(std_dev),
        min: Some(min),
        max: Some(max),
        p05: Some(p05),
        p50: Some(p50),
        p95: Some(p95),
        reordered_bit_identical,
        bins,
        audit_rows,
        acceptance_report,
    }
}

pub fn run_newton(req: &JsonValue) -> Result<String, String> {
    let deck_text = req
        .get_str("deck")
        .ok_or_else(|| "[newton] missing \"deck\" string field".to_owned())?;
    let supply_scale = req.get_f64("supply_scale").unwrap_or(1.0).clamp(0.0, 5.0);
    let limiting = req.get_bool("limiting").unwrap_or(true);

    let mut options = Options::default();
    if let Some(reltol) = req.get_f64("reltol") {
        options.reltol = reltol.clamp(1.0e-14, 0.1);
    }
    if let Some(abstol) = req.get_f64("abstol") {
        options.abstol = abstol.clamp(1.0e-18, 1.0e-3);
    }
    if let Some(vntol) = req.get_f64("vntol") {
        options.vntol = vntol.clamp(1.0e-16, 1.0e-1);
    }
    if let Some(gmin) = req.get_f64("gmin") {
        options.gmin = gmin.clamp(0.0, 1.0e-2);
    }
    if let Some(max_iter) = req.get_usize("max_iterations") {
        options.max_iterations = max_iter.clamp(2, 500);
    }
    if let Some(gs) = req.get_usize("gmin_steps") {
        options.gmin_steps = gs.min(30);
    }
    if let Some(ss) = req.get_usize("source_steps") {
        options.source_steps = ss.min(100);
    }

    let BuiltDeck {
        title,
        linear_elem_count,
        circuit,
        blocks: specs,
        pinned_rail_nodes: pinned_rails,
    } = build_circuit(deck_text, supply_scale)?;
    let assembly = circuit.assemble().map_err(|e| format!("[mna] {e}"))?;

    if assembly.dimension() == 0 {
        return Err(
            "[mna] circuit has zero unknowns (add at least one non-ground node)".to_owned(),
        );
    }

    // 1. Primary configured OperatingPoint solve (or single linear step if 0 nonlinear blocks).
    let primary_blocks = BuiltBlocks::new(&assembly, &specs, DEFAULT_KELVIN, limiting, None);
    let mut primary_op = OperatingPoint::new(&assembly, &options);
    primary_blocks.register(&mut primary_op)?;

    let primary_outcome: Result<Converged, SolveError> = if specs.is_empty() {
        primary_op
            .iterate(options.gmin, 1.0)
            .map(|iterations| Converged {
                path: Path::Direct,
                iterations,
                steps: 0,
            })
            .map_err(|reason| {
                SolveError::NonConvergence(capsaicin::newton::NonConvergence {
                    attempts: vec![capsaicin::newton::Attempt {
                        path: Path::Direct,
                        reason,
                    }],
                })
            })
    } else {
        primary_op.solve()
    };

    let solution_vec = primary_op.solution().to_vec();
    let mut jacobian_mat = assembly.matrix::<f64>();
    let (final_res_l2, final_res_linf) = primary_blocks.residual_and_jacobian(
        &assembly,
        &solution_vec,
        options.gmin,
        1.0,
        Some(&mut jacobian_mat),
    );

    // 2. Run all 4 comparison strategies for the live Newton convergence plot!
    let strategies = [
        run_strategy(&assembly, &specs, &options, StrategyKind::PlainDirect),
        run_strategy(&assembly, &specs, &options, StrategyKind::LimitedDirect),
        run_strategy(
            &assembly,
            &specs,
            &options,
            StrategyKind::GminStepping { limiting },
        ),
        run_strategy(
            &assembly,
            &specs,
            &options,
            StrategyKind::SourceStepping { limiting },
        ),
    ];

    // 3. Classify CSC MNA pattern entries by physical stamp origin.
    let mut passive_mat = assembly.matrix::<f64>();
    assembly.resistors.stamp_dc(&mut passive_mat);
    let mut ctrl_mat = assembly.matrix::<f64>();
    assembly.vcvss.stamp(&mut ctrl_mat);
    assembly.vccss.stamp(&mut ctrl_mat);
    assembly.ccvss.stamp(&mut ctrl_mat);
    assembly.cccss.stamp(&mut ctrl_mat);
    let mut linear_mat = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut linear_mat);

    let mut nonlinear_slots = HashSet::new();
    for slot_vec in &assembly.nonlinear.slots {
        for &s in slot_vec {
            if s != NO_SLOT {
                nonlinear_slots.insert(s);
            }
        }
    }

    // 4. Counter-based Philox Monte Carlo sweep over the shared `Assembly`.
    let mc_samples = req.get_usize("mc_samples").unwrap_or(256).clamp(16, 2000);
    let mc_seed = req.get_u64("mc_seed").unwrap_or(20_260_204);
    let mc_sigma_pct = req.get_f64("mc_sigma_pct").unwrap_or(5.0).clamp(0.0, 40.0);

    let target_idx = req
        .get_str("mc_target")
        .and_then(|t| {
            (0..assembly.dimension()).find(|&k| assembly.unknown_name(k).eq_ignore_ascii_case(t))
        })
        .unwrap_or_else(|| select_default_mc_target(&assembly, &specs, &pinned_rails));

    let nominal_target = primary_outcome
        .as_ref()
        .ok()
        .and_then(|_| solution_vec.get(target_idx).copied());

    let mc_job = McJob {
        assembly: &assembly,
        specs: &specs,
        options: &options,
        limiting,
        target_idx,
    };
    let mc = run_monte_carlo(&mc_job, nominal_target, mc_samples, mc_seed, mc_sigma_pct);

    // 5. Emit deterministic JSON.
    let pattern = assembly.pattern();
    let dim = assembly.dimension();
    let node_count = assembly.node_count();
    let branch_count = assembly.branch_count();
    let nnz = pattern.nonzeros();
    let density = (nnz as f64) / ((dim * dim) as f64);

    let mut j = JsonWriter::new();
    j.begin_obj();
    j.field_str("mode", "newton");
    j.field_str("title", &title);
    j.field_usize("linear_element_count", linear_elem_count);
    j.field_usize("nonlinear_instance_count", specs.len());
    j.field_f64("supply_scale", supply_scale);

    j.key("primary");
    j.begin_obj();
    match &primary_outcome {
        Ok(conv) => {
            j.field_str("status", "CONVERGED");
            j.field_str("path", path_name(conv.path));
            j.field_usize("iterations", conv.iterations);
            j.field_usize("continuation_steps", conv.steps);
            j.field_opt_str("error", None);
        }
        Err(err) => {
            j.field_str("status", "FAILED");
            j.field_str("path", "None");
            j.field_usize("iterations", 0);
            j.field_usize("continuation_steps", 0);
            j.field_str("error", &err.to_string());
        }
    }
    j.field_bool("limiting_enabled", limiting);
    j.field_f64("gmin", options.gmin);
    j.field_f64("reltol", options.reltol);
    j.field_f64("vntol", options.vntol);
    j.field_f64("abstol", options.abstol);
    j.field_f64("final_residual_l2", final_res_l2);
    j.field_f64("final_residual_linf", final_res_linf);
    j.end_obj();

    j.key("unknowns");
    j.begin_arr();
    for k in 0..dim {
        let is_node = k < node_count;
        j.begin_obj();
        j.field_usize("index", k);
        j.field_str("name", &assembly.unknown_name(k));
        j.field_str(
            "kind",
            if is_node {
                "node_voltage"
            } else {
                "branch_current"
            },
        );
        j.field_str("unit", if is_node { "V" } else { "A" });
        j.field_opt_f64(
            "value",
            primary_outcome
                .as_ref()
                .ok()
                .and_then(|_| solution_vec.get(k).copied()),
        );
        j.end_obj();
    }
    j.end_arr();

    j.key("devices");
    j.begin_arr();
    for spec in &specs {
        j.begin_obj();
        j.field_str("name", spec.name());
        j.field_str("kind", spec.kind_label());
        j.key("terminals");
        j.begin_arr();
        for t in spec.terminals() {
            j.val_str(&t);
        }
        j.end_arr();
        j.end_obj();
    }
    j.end_arr();

    j.key("mna");
    j.begin_obj();
    j.field_usize("dimension", dim);
    j.field_usize("node_count", node_count);
    j.field_usize("branch_count", branch_count);
    j.field_usize("nonzeros", nnz);
    j.field_f64("density", density);
    j.field_bool(
        "is_structurally_symmetric",
        pattern.is_structurally_symmetric(),
    );
    j.key("column_ptr");
    j.begin_arr();
    for &cp in pattern.column_ptr() {
        j.val_usize(cp as usize);
    }
    j.end_arr();
    j.key("rows");
    j.begin_arr();
    for &r in pattern.rows() {
        j.val_usize(r as usize);
    }
    j.end_arr();
    j.key("entries");
    j.begin_arr();
    for (row, col, slot) in pattern.entries() {
        let r_idx = row as usize;
        let c_idx = col as usize;
        let s_idx = slot as usize;
        let is_nl = nonlinear_slots.contains(&slot);
        let is_pass = passive_mat.values()[s_idx] != 0.0;
        let is_ctrl = ctrl_mat.values()[s_idx] != 0.0;
        let is_branch = r_idx >= node_count || c_idx >= node_count;
        let origin = if is_nl && (is_pass || is_ctrl) {
            "passive+nonlinear"
        } else if is_nl {
            "nonlinear"
        } else if is_ctrl {
            "controlled"
        } else if is_branch {
            "branch"
        } else {
            "passive"
        };
        let lin_val = linear_mat.values()[s_idx];
        let tot_val = jacobian_mat.values()[s_idx];
        j.begin_obj();
        j.field_usize("row", r_idx);
        j.field_usize("col", c_idx);
        j.field_usize("slot", s_idx);
        j.field_str("origin", origin);
        j.field_f64("linear_value", lin_val);
        j.field_f64("nonlinear_value", tot_val - lin_val);
        j.field_f64("jacobian_value", tot_val);
        j.end_obj();
    }
    j.end_arr();
    j.end_obj();

    j.key("strategies");
    j.begin_arr();
    for st in &strategies {
        j.begin_obj();
        j.field_str("id", st.id);
        j.field_str("label", st.label);
        j.field_bool("converged", st.converged);
        j.field_str("path", st.path);
        j.field_usize("iterations", st.iterations);
        j.field_usize("continuation_steps", st.continuation_steps);
        j.field_opt_str("failure_kind", st.failure_kind);
        j.field_opt_str("failure_reason", st.failure_reason.as_deref());
        j.key("trace");
        j.begin_arr();
        for pt in &st.steps {
            j.begin_obj();
            j.field_usize("iter", pt.iter);
            j.field_f64("residual_l2", pt.residual_l2);
            j.field_f64("log10_residual", pt.log10_residual);
            j.field_f64("dx_l2", pt.dx_l2);
            j.field_f64("gmin", pt.gmin);
            j.field_bool("limited", pt.limited);
            j.end_obj();
        }
        j.end_arr();
        j.end_obj();
    }
    j.end_arr();

    j.key("monte_carlo");
    j.begin_obj();
    j.field_str("target_unknown", &mc.target_unknown);
    j.field_usize("target_index", mc.target_index);
    j.field_usize("requested_samples", mc.requested_samples);
    j.field_usize("converged_samples", mc.converged_samples);
    j.key("seed");
    j.val_u64(mc.seed_lo);
    j.field_f64("sigma_pct", mc.sigma_pct);
    j.field_opt_f64("nominal", mc.nominal_value);
    j.field_opt_f64("mean", mc.mean);
    j.field_opt_f64("std_dev", mc.std_dev);
    j.field_opt_f64("min", mc.min);
    j.field_opt_f64("max", mc.max);
    j.field_opt_f64("p05", mc.p05);
    j.field_opt_f64("p50", mc.p50);
    j.field_opt_f64("p95", mc.p95);
    j.field_bool("reordered_bit_identical", mc.reordered_bit_identical);
    if let Some(rep) = &mc.acceptance_report {
        j.key("acceptance");
        j.begin_obj();
        j.field_bool("passes", rep.passes());
        j.field_f64("mean_stat", rep.mean);
        j.field_f64("spread_stat", rep.spread);
        j.field_f64("shape_stat", rep.shape);
        j.field_f64("normal_limit", acceptance::NORMAL_LIMIT);
        j.field_f64("kolmogorov_limit", acceptance::KOLMOGOROV_LIMIT);
        j.end_obj();
    } else {
        j.key("acceptance");
        j.val_opt_f64(None);
    }
    j.key("bins");
    j.begin_arr();
    for &(lo, hi, count) in &mc.bins {
        j.begin_obj();
        j.field_f64("lo", lo);
        j.field_f64("hi", hi);
        j.field_usize("count", count);
        j.end_obj();
    }
    j.end_arr();
    j.key("audit_samples");
    j.begin_arr();
    for row in &mc.audit_rows {
        j.begin_obj();
        j.key("index");
        j.val_u64(row.index);
        j.field_str("philox_word0", &row.word0_hex);
        j.field_f64("z_process", row.z_process);
        j.field_f64("z_mismatch0", row.z_mismatch0);
        j.field_f64("value", row.value);
        j.end_obj();
    }
    j.end_arr();
    j.end_obj();

    j.end_obj();
    Ok(j.finish())
}
