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
                        tstep: literal(&card.tstep),
                        tstop: literal(&card.tstop),
                        tstart: card.tstart.as_ref().map_or(0.0, literal),
                        tmax: card.tmax.as_ref().map(literal),
                        uic: card.uic,
                        ..Tran::new(1.0, 2.0)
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
        let (name, flat_waveform, ic) = match element {
            FlatElement::VoltageSource {
                name,
                waveform,
                ..
            } => (name, waveform, None),
            FlatElement::CurrentSource {
                name,
                waveform,
                ..
            } => (name, waveform, None),
            FlatElement::Inductor { name, ic, .. } | FlatElement::Capacitor { name, ic, .. } => {
                (name, &None, *ic)
            }
            _ => continue,
        };
        if let Some(flat) = flat_waveform {
            sources.push((name.clone(), waveform(flat, tran.tstep, tran.tstop)));
        }
        if let Some(ic) = ic {
            elements.push((name.clone(), ic));
        }
    }
    Deck {
        assembly,
        tran,
        sources: Sources { waveforms: sources },
        initial: InitialConditions {
            nodes,
            elements,
        },
    }
}

/// A literal number of a deck card.
pub fn literal(expr: &Expr) -> f64 {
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
