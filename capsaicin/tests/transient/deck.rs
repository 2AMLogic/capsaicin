//! The deck reader of the transient tests: a deck of the linear subset as
//! the transient analysis takes it.
//!
//! The module is not part of the `capsaicin` library. The circuit is
//! assembled by the solver benchmark's reader, which drops the transient
//! parts; the `.tran` card, the waveforms, the `ic=` parameters and `.ic`
//! are read here and resolved the way [`capsaicin::transient`] documents.

use capsaicin::mna::Assembly;
use capsaicin::transient::{InitialConditions, Sources, Tran, Waveform};
use capsaicin_netlist::{Analysis, Expr, ExprKind, FlatElement, FlatWaveform, Statement};

#[allow(dead_code)]
#[path = "../../benches/solver/deck.rs"]
mod solver_deck;

/// Load a corpus or local fixture. Only a packaged crate may lack the
/// corpus. A missing fixture in a checkout is a test failure.
pub fn text(name: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = match name {
        "opamp-refined" => {
            let base = text("opamp-macro-tran")?;
            assert!(base.contains(".tran 5u 3m\n"));
            return Some(base.replace(".tran 5u 3m\n", ".tran 5u 3m 0 100n\n"));
        }
        "rc-step-tran" | "rc-ladder-40-tran" | "rlc-ringdown-tran" | "opamp-macro-tran" => {
            let path = root.join(format!("../corpus/decks/generic/{name}.spice"));
            if !path.exists() && !root.join("../.git").exists() {
                return None;
            }
            path
        }
        _ => root.join(format!("tests/transient_decks/{name}.sp")),
    };
    Some(std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

/// A deck ready for the transient analysis.
#[derive(Debug)]
pub struct Deck {
    pub assembly: Assembly,
    pub tran: Tran,
    pub sources: Sources,
    pub initial: InitialConditions,
}

/// Reads `text`: the circuit, the `.tran` card, the waveforms and the
/// initial conditions.
pub fn deck(text: &str) -> Deck {
    let assembly = solver_deck::assemble(text).expect("the deck assembles");
    let parsed = capsaicin_netlist::parse_str(text).expect("the deck parses");
    let flat = capsaicin_netlist::expand(&parsed).expect("the deck expands");
    let mut tran = None;
    let mut nodes = Vec::new();
    for statement in &parsed.statements {
        match statement {
            Statement::Analysis(card) => {
                if let Analysis::Tran(card) = &card.analysis {
                    tran = Some(Tran {
                        tstart: card.tstart.as_ref().map_or(0.0, literal),
                        tmax: card.tmax.as_ref().map(literal),
                        uic: card.uic,
                        ..Tran::new(literal(&card.tstep), literal(&card.tstop))
                    });
                }
            }
            Statement::Ic(card) => {
                for (name, value) in &card.items {
                    nodes.push((node(name), literal(value)));
                }
            }
            _ => {}
        }
    }
    let tran = tran.expect("a .tran card");
    let mut sources = Vec::new();
    let mut elements = Vec::new();
    for element in &flat.elements {
        match element {
            FlatElement::VoltageSource {
                name,
                waveform: Some(wave),
                ..
            }
            | FlatElement::CurrentSource {
                name,
                waveform: Some(wave),
                ..
            } => {
                sources.push((name.clone(), waveform(wave, tran.tstep, tran.tstop)));
            }
            FlatElement::Inductor {
                name,
                ic: Some(value),
                ..
            }
            | FlatElement::Capacitor {
                name,
                ic: Some(value),
                ..
            } => {
                elements.push((name.clone(), *value));
            }
            _ => {}
        }
    }
    Deck {
        assembly,
        tran,
        sources: Sources { waveforms: sources },
        initial: InitialConditions { nodes, elements },
    }
}

/// A literal number of a deck card.
fn literal(expr: &Expr) -> f64 {
    match &expr.kind {
        ExprKind::Num(value) => *value,
        other => panic!("not a literal number: {other:?}"),
    }
}

/// The node of a `.ic` item, written `v(out)` or `out`.
fn node(name: &str) -> String {
    name.trim()
        .strip_prefix("v(")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or(name)
        .to_owned()
}

fn waveform(flat: &FlatWaveform, tstep: f64, tstop: f64) -> Waveform {
    match flat {
        FlatWaveform::Pulse {
            v1,
            v2,
            td,
            tr,
            tf,
            pw,
            per,
        } => Waveform::pulse(*v1, *v2, *td, *tr, *tf, *pw, *per, tstep, tstop),
        FlatWaveform::Sin {
            vo,
            va,
            freq,
            td,
            theta,
            phase,
        } => Waveform::sin(*vo, *va, *freq, *td, *theta, *phase, tstop),
        FlatWaveform::Pwl { points } => Waveform::pwl(points.clone()),
        FlatWaveform::Exp {
            v1,
            v2,
            td1,
            tau1,
            td2,
            tau2,
        } => Waveform::exp(*v1, *v2, *td1, *tau1, *td2, *tau2, tstep),
    }
    .expect("a usable waveform")
}
