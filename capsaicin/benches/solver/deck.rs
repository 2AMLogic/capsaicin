//! The deck reader of the solver benchmark: the matrix a deck of the corpus
//! assembles to, stamped for the DC operating point.
//!
//! The module is not part of the `capsaicin` library. `benches/solver.rs`
//! includes it by path for the measurement, and `tests/solver_decks.rs`
//! includes it by path for the tests.

use capsaicin::mna::{Ac, Assembly, Circuit};
use capsaicin::solver::left_looking::LeftLooking;
use capsaicin::solver::{Pattern, SparseLu};
use capsaicin_netlist::FlatElement;
use std::path::Path;

/// A matrix in the form the solvers take: the pattern and one real value
/// per entry.
#[derive(Debug)]
pub struct Matrix {
    /// The file stem of the deck.
    pub name: String,
    /// The pattern of the matrix.
    pub pattern: Pattern,
    /// One value per entry of the pattern, in the order of its `row_idx`.
    pub values: Vec<f64>,
}

/// A deck that could not be turned into a matrix: the file stem and the
/// message of the stage that refused it, which names that stage.
pub struct Excluded {
    /// The file stem of the deck.
    pub name: String,
    /// `<stage>: <message>` for the first stage that refused the deck.
    pub reason: String,
}

/// Parses and expands a deck and assembles the circuit of its linear
/// elements. The deck is read as a string, so it names no other file.
pub fn assemble(text: &str) -> Result<Assembly, String> {
    let deck = capsaicin_netlist::parse_str(text).map_err(|e| format!("parser: {e}"))?;
    let flat = capsaicin_netlist::expand(&deck).map_err(|e| format!("expander: {e}"))?;
    let mut circuit = Circuit::new();
    for element in &flat.elements {
        match element {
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
            } => match ac {
                Some((magnitude, phase_deg)) => {
                    circuit.voltage_source_ac(
                        name,
                        n_plus,
                        n_minus,
                        *dc,
                        Ac::new(*magnitude, *phase_deg),
                    );
                }
                None => {
                    circuit.voltage_source(name, n_plus, n_minus, *dc);
                }
            },
            FlatElement::CurrentSource {
                name,
                n_plus,
                n_minus,
                dc,
                ac,
                ..
            } => match ac {
                Some((magnitude, phase_deg)) => {
                    circuit.current_source_ac(
                        name,
                        n_plus,
                        n_minus,
                        *dc,
                        Ac::new(*magnitude, *phase_deg),
                    );
                }
                None => {
                    circuit.current_source(name, n_plus, n_minus, *dc);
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
    circuit.assemble().map_err(|e| format!("assembly: {e}"))
}

/// The DC operating-point matrix of the deck at `path`: `stamp_dc`, which
/// leaves one real value per entry of the pattern. The pattern must have
/// full structural rank and the in-house solver must factor the values, so
/// that both solvers can time every phase; otherwise the deck is refused
/// with the message of the stage that found it singular.
pub fn read_deck(path: &Path) -> Result<Matrix, String> {
    let text = std::fs::read_to_string(path).expect("read deck");
    let assembly = assemble(&text)?;
    let mut stamped = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut stamped);
    let mna = assembly.pattern();
    let pattern = Pattern::new(
        mna.dimension(),
        mna.column_ptr().to_vec(),
        mna.rows().to_vec(),
    )
    .expect("the pattern of an assembly is a valid pattern");
    let values = stamped.values().to_vec();
    let symbolic = LeftLooking::analyze(&pattern).map_err(|e| format!("analysis: {e}"))?;
    LeftLooking::factor(&symbolic, &values).map_err(|e| format!("factorization: {e}"))?;
    Ok(Matrix {
        name: path.file_stem().unwrap().to_string_lossy().into_owned(),
        pattern,
        values,
    })
}

/// Every `.spice` file directly under `dir`, in name order: the matrices of
/// the decks that assemble, and the decks that were refused.
pub fn load_decks(dir: &Path) -> (Vec<Matrix>, Vec<Excluded>) {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .expect("deck directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "spice"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no .spice files under {}", dir.display());
    let mut matrices = Vec::new();
    let mut excluded = Vec::new();
    for path in paths {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        match read_deck(&path) {
            Ok(matrix) => matrices.push(matrix),
            Err(reason) => excluded.push(Excluded { name, reason }),
        }
    }
    (matrices, excluded)
}
