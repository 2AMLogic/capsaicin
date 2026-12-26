//! Convert expanded linear elements once, before MNA numbering.

use super::{Ac, BuildError, Circuit, Element};
use capsaicin_netlist::{FlatCircuit, FlatElement, FlatWaveform};
use std::collections::HashSet;

impl Circuit {
    /// Builds a circuit from a flattened deck. A scale of one keeps the
    /// independent sources at their specified DC values. AC phasors are
    /// never scaled. Reactive initial conditions belong to transient analysis.
    /// Circuit element indices preserve the order of the flat elements.
    ///
    /// # Errors
    ///
    /// Names any duplicate SPICE device name, element parameter without a
    /// corresponding stamp, or waveform whose value at zero would require
    /// transient evaluation.
    pub fn from_flat(flat: &FlatCircuit, dc_scale: f64) -> Result<Self, BuildError> {
        if let Some((element, parameter)) = flat.extra_params.first() {
            return Err(BuildError::UnsupportedParameter {
                element: element.clone(),
                parameter: parameter.clone(),
            });
        }
        let mut names = HashSet::new();
        let mut circuit = Circuit::new();
        for element in &flat.elements {
            if !names.insert(element.spice_name()) {
                return Err(BuildError::DuplicateName(element.spice_name().into_owned()));
            }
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
                    dc_given,
                    ac,
                    waveform,
                }
                | FlatElement::CurrentSource {
                    name,
                    n_plus,
                    n_minus,
                    dc,
                    dc_given,
                    ac,
                    waveform,
                } => {
                    let dc = dc_scale
                        * if *dc_given {
                            *dc
                        } else {
                            initial_value(name, waveform.as_ref())?
                        };
                    let ac = ac.map(|(m, p)| Ac::new(m, p));
                    let (a, b) = (n_plus.clone(), n_minus.clone());
                    let name = name.clone();
                    circuit.push(if matches!(element, FlatElement::VoltageSource { .. }) {
                        Element::VoltageSource { name, a, b, dc, ac }
                    } else {
                        Element::CurrentSource { name, a, b, dc, ac }
                    });
                }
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
        Ok(circuit)
    }
}

// The bias used by ngspice-47 for a source without a DC specification.
// Refuse a waveform already in progress at t=0 instead of guessing its value.
fn initial_value(name: &str, waveform: Option<&FlatWaveform>) -> Result<f64, BuildError> {
    use FlatWaveform::*;
    match waveform {
        None => Ok(0.0),
        Some(Pulse { v1, td, .. }) if td.unwrap_or_default() >= 0.0 => Ok(*v1),
        Some(Exp { v1, td1, .. }) if td1.unwrap_or_default() >= 0.0 => Ok(*v1),
        Some(Sin {
            vo, va, phase, td, ..
        }) if td.unwrap_or_default() >= 0.0 => {
            Ok(vo + va * phase.unwrap_or_default().to_radians().sin())
        }
        Some(Pwl { points }) if points.first().is_some_and(|&(t, _)| t >= 0.0) => Ok(points[0].1),
        _ => Err(BuildError::UnsupportedParameter {
            element: name.into(),
            parameter: "waveform without a DC value at time zero".into(),
        }),
    }
}
