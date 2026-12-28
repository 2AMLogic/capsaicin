//! Assembly: the unknowns of a circuit, the pattern of its matrix, and the
//! slots of every element.
//!
//! [`Assembly`] is built once per circuit. It numbers the nodes and the
//! branch currents, computes the compressed sparse column pattern of the
//! matrix, and gives every element the slots its stamp writes to, grouped
//! by element kind. Each group holds its slots and its values side by side,
//! one array per quantity, which is the layout a device block works in.
//!
//! Unknowns are ordered: every node voltage first, in the order the nodes
//! are first named by an element, then every branch current, in the order
//! the elements that own one appear. The ground node has no unknown. With
//! `n` nodes and `b` branches, node `k` is unknown `k` and branch `k` is
//! unknown `n + k`.

use std::collections::HashMap;
use std::sync::Arc;

use super::circuit::{Ac, BuildError, Circuit, Element, GROUND};
use super::pattern::{Matrix, Pattern, NO_SLOT};
use super::scalar::{Complex, Scalar, StampValue};
use super::stamp::{
    self, AdmittanceSlots, BranchSlots, CccsSlots, CcvsSlots, CouplingSlots, CurrentSlots,
    InductorSlots, VccsSlots, VcvsSlots,
};

/// A branch current unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch {
    /// The name of the element whose current it is.
    pub name: String,
    /// The index of that element in [`Circuit::elements`].
    pub element: usize,
}

/// Every resistor of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resistors {
    /// The slots of each resistor.
    pub slots: Vec<AdmittanceSlots>,
    /// The resistance of each resistor, in ohms.
    pub ohms: Vec<f64>,
}

impl Resistors {
    /// The number of resistors.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no resistor.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every resistor with its conductance `1 / R`. Allocates
    /// nothing.
    pub fn stamp_dc<T: Scalar>(&self, m: &mut Matrix<T>) {
        self.write_matrix(m);
    }

    fn write_matrix<T: StampValue>(&self, m: &mut Matrix<T>) {
        for (slots, &ohms) in self.slots.iter().zip(&self.ohms) {
            slots.write_matrix(T::conductance(ohms), m);
        }
    }

    /// Stamps every resistor for the small-signal analysis. A resistor's
    /// small-signal conductance is its DC conductance.
    pub fn stamp_ac(&self, m: &mut Matrix<Complex>) {
        self.stamp_dc(m);
    }
}

/// Every capacitor of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capacitors {
    /// The name of each capacitor.
    pub names: Vec<String>,
    /// The admittance slots of each capacitor.
    pub slots: Vec<AdmittanceSlots>,
    /// The right-hand-side slots of each capacitor, for the current source
    /// of its companion model in a transient analysis.
    pub current: Vec<CurrentSlots>,
    /// The capacitance of each capacitor, in farads.
    pub farads: Vec<f64>,
}

impl Capacitors {
    /// The number of capacitors.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no capacitor.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every capacitor as an open circuit: nothing is written, and
    /// its slots keep their zeros.
    pub fn stamp_dc<T: Scalar>(&self, _m: &mut Matrix<T>) {}

    /// Stamps every capacitor with its admittance `j omega C`.
    pub fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        for (slots, &farads) in self.slots.iter().zip(&self.farads) {
            let y = Complex::I * (omega * farads);
            stamp::admittances(std::slice::from_ref(slots), &[y], m);
        }
    }
}

/// Every inductor of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inductors {
    /// The name of each inductor.
    pub names: Vec<String>,
    /// The slots of each inductor.
    pub slots: Vec<InductorSlots>,
    /// The inductance of each inductor, in henries.
    pub henries: Vec<f64>,
    /// The unknowns of each inductor's nodes, `(a, b)`, with [`NO_SLOT`]
    /// for the ground: what a transient analysis needs to read the voltage
    /// across it from the solution.
    pub nodes: Vec<(u32, u32)>,
}

impl Inductors {
    /// The number of inductors.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no inductor.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every inductor as a short circuit: the branch rows only.
    pub fn stamp_dc<T: Scalar>(&self, m: &mut Matrix<T>) {
        for slots in &self.slots {
            stamp::inductors(std::slice::from_ref(slots), &[T::ZERO], &[T::ZERO], m);
        }
    }

    /// Stamps every inductor with its impedance `j omega L` and no
    /// history term.
    pub fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        let zero = [Complex::ZERO];
        for (slots, &henries) in self.slots.iter().zip(&self.henries) {
            let impedance = [Complex::I * (omega * henries)];
            stamp::inductors(std::slice::from_ref(slots), &impedance, &zero, m);
        }
    }
}

/// Every coupling of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Couplings {
    /// The slots of each coupling.
    pub slots: Vec<CouplingSlots>,
    /// The mutual inductance of each coupling, `k sqrt(L1 L2)`, in henries.
    pub mutual_henries: Vec<f64>,
    /// The branch unknowns of the two coupled inductors of each coupling,
    /// `(a, b)`: the rows a transient analysis writes the history term of
    /// the mutual inductance to.
    pub branches: Vec<(u32, u32)>,
}

impl Couplings {
    /// The number of couplings.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no coupling.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every coupling with its mutual impedance `j omega M`. At DC
    /// a coupling writes nothing.
    pub fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        for (slots, &mutual) in self.slots.iter().zip(&self.mutual_henries) {
            let impedance = [Complex::I * (omega * mutual)];
            stamp::couplings(std::slice::from_ref(slots), &impedance, m);
        }
    }
}

/// Every voltage source of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoltageSources {
    /// The name of each source.
    pub names: Vec<String>,
    /// The slots of each source.
    pub slots: Vec<BranchSlots>,
    /// The DC value of each source, in volts.
    pub dc: Vec<f64>,
    /// The AC specification of each source, when it has one.
    pub ac: Vec<Option<Ac>>,
}

impl VoltageSources {
    /// The number of sources.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no voltage source.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every source with its DC value. Allocates nothing.
    pub fn stamp_dc<T: Scalar>(&self, m: &mut Matrix<T>) {
        self.stamp_dc_with(&self.dc, 1.0, m);
    }

    /// Stamps the current sweep point at the source-stepping scale.
    pub(crate) fn stamp_dc_with<T: Scalar>(&self, values: &[f64], scale: f64, m: &mut Matrix<T>) {
        debug_assert_eq!(values.len(), self.len());
        for (slots, &dc) in self.slots.iter().zip(values) {
            stamp::voltage_sources(std::slice::from_ref(slots), &[T::from_f64(scale * dc)], m);
        }
    }

    /// Stamps every source with its phasor, or with zero when it has no AC
    /// specification. A DC-only voltage source is a 0 V short at AC, so its
    /// branch equation and incidence entries must still be stamped; only the
    /// right-hand side is zero. Skipping it would leave the branch row empty
    /// and the AC matrix structurally singular.
    pub fn stamp_ac(&self, m: &mut Matrix<Complex>) {
        for (slots, ac) in self.slots.iter().zip(&self.ac) {
            let value = [match ac {
                Some(ac) => Complex::from_polar(ac.magnitude, ac.phase_deg.to_radians()),
                None => Complex::ZERO,
            }];
            stamp::voltage_sources(std::slice::from_ref(slots), &value, m);
        }
    }
}

/// Every current source of the circuit, in circuit order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurrentSources {
    /// The name of each source.
    pub names: Vec<String>,
    /// The slots of each source.
    pub slots: Vec<CurrentSlots>,
    /// The DC value of each source, in amperes.
    pub dc: Vec<f64>,
    /// The AC specification of each source, when it has one.
    pub ac: Vec<Option<Ac>>,
}

impl CurrentSources {
    /// The number of sources.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true` when the circuit has no current source.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Stamps every source with its DC value. Allocates nothing.
    pub fn stamp_dc<T: Scalar>(&self, m: &mut Matrix<T>) {
        self.stamp_dc_with(&self.dc, 1.0, m);
    }

    /// Stamps the current sweep point at the source-stepping scale.
    pub(crate) fn stamp_dc_with<T: Scalar>(&self, values: &[f64], scale: f64, m: &mut Matrix<T>) {
        debug_assert_eq!(values.len(), self.len());
        for (slots, &dc) in self.slots.iter().zip(values) {
            stamp::currents(std::slice::from_ref(slots), &[T::from_f64(scale * dc)], m);
        }
    }

    /// Stamps every source that has an AC specification with its phasor.
    /// A source without one is skipped, which is correct here: a current
    /// source writes only to the right-hand side, so a DC-only one
    /// contributes the zero excitation it should and omits no structural
    /// entry. (A voltage source differs; see [`VoltageSources::stamp_ac`].)
    pub fn stamp_ac(&self, m: &mut Matrix<Complex>) {
        for (slots, ac) in self.slots.iter().zip(&self.ac) {
            if let Some(ac) = ac {
                let value = [Complex::from_polar(ac.magnitude, ac.phase_deg.to_radians())];
                stamp::currents(std::slice::from_ref(slots), &value, m);
            }
        }
    }
}

macro_rules! gain_sources {
    ($(#[$doc:meta])* $name:ident, $slots:ty) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Default, PartialEq)]
        pub struct $name {
            /// The slots of each source.
            pub slots: Vec<$slots>,
            /// The gain of each source.
            pub gain: Vec<f64>,
        }

        impl $name {
            /// The number of sources.
            pub fn len(&self) -> usize {
                self.slots.len()
            }

            /// `true` when the circuit has no such source.
            pub fn is_empty(&self) -> bool {
                self.slots.is_empty()
            }

            /// Stamps every source with its gain. The gain of a linear
            /// source is the same at DC and in the small-signal analysis.
            /// Allocates nothing.
            pub fn stamp<T: Scalar>(&self, m: &mut Matrix<T>) {
                self.write_matrix(m);
            }

            fn write_matrix<T: StampValue>(&self, m: &mut Matrix<T>) {
                for (slots, &gain) in self.slots.iter().zip(&self.gain) {
                    slots.write_matrix(T::coefficient(gain), m);
                }
            }
        }
    };
}

gain_sources!(
    /// Every voltage-controlled voltage source of the circuit, in circuit order.
    Vcvss,
    VcvsSlots
);
gain_sources!(
    /// Every voltage-controlled current source of the circuit, in circuit order.
    Vccss,
    VccsSlots
);
gain_sources!(
    /// Every current-controlled voltage source of the circuit, in circuit order.
    Ccvss,
    CcvsSlots
);
gain_sources!(
    /// Every current-controlled current source of the circuit, in circuit order.
    Cccss,
    CccsSlots
);

/// Every nonlinear instance of the circuit, in circuit order: the
/// unknown of each of its terminals and the slot of every pair of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NonlinearInstances {
    /// The name of each instance.
    pub names: Vec<String>,
    /// The unknown of every terminal of every instance, in the order the
    /// element names them: `terminals[instance][terminal]`, [`NO_SLOT`] for
    /// the ground.
    pub terminals: Vec<Vec<u32>>,
    /// The slot of `A[t_i][t_j]` of every instance, row by row over its
    /// terminals: `slots[instance][i * terminals + j]`, [`NO_SLOT`] where
    /// either terminal is the ground.
    pub slots: Vec<Vec<u32>>,
}

impl NonlinearInstances {
    /// The number of instances.
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// `true` when the circuit has no nonlinear instance.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// The index of the instance called `name`.
    pub fn find(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|candidate| candidate == name)
    }

    /// The unknowns of `instance`'s terminals, in the order the element
    /// names them.
    pub fn terminals(&self, instance: usize) -> &[u32] {
        &self.terminals[instance]
    }

    /// The slot of `A[t_i][t_j]` of `instance`, for terminals `row` and
    /// `col`, or [`NO_SLOT`] where either is the ground.
    pub fn slot(&self, instance: usize, row: usize, col: usize) -> u32 {
        let terminals = self.terminals(instance).len();
        self.slots[instance][row * terminals + col]
    }
}

/// A circuit with its unknowns numbered, its matrix pattern and its slots.
#[derive(Debug, Clone, PartialEq)]
pub struct Assembly {
    nodes: Vec<String>,
    node_index: HashMap<String, u32>,
    branches: Vec<Branch>,
    branch_index: HashMap<String, u32>,
    pattern: Arc<Pattern>,
    /// The resistors.
    pub resistors: Resistors,
    /// The capacitors.
    pub capacitors: Capacitors,
    /// The inductors.
    pub inductors: Inductors,
    /// The couplings.
    pub couplings: Couplings,
    /// The voltage sources.
    pub voltage_sources: VoltageSources,
    /// The current sources.
    pub current_sources: CurrentSources,
    /// The voltage-controlled voltage sources.
    pub vcvss: Vcvss,
    /// The voltage-controlled current sources.
    pub vccss: Vccss,
    /// The current-controlled voltage sources.
    pub ccvss: Ccvss,
    /// The current-controlled current sources.
    pub cccss: Cccss,
    /// The nonlinear instances.
    pub nonlinear: NonlinearInstances,
}

/// An element with every name resolved to an unknown, carrying the values
/// its stamp needs.
enum Resolved<'a> {
    Resistor {
        p: u32,
        m: u32,
        ohms: f64,
    },
    Capacitor {
        name: &'a str,
        p: u32,
        m: u32,
        farads: f64,
    },
    Inductor {
        name: &'a str,
        p: u32,
        m: u32,
        b: u32,
        henries: f64,
    },
    VoltageSource {
        name: &'a str,
        p: u32,
        m: u32,
        b: u32,
        dc: f64,
        ac: Option<Ac>,
    },
    CurrentSource {
        name: &'a str,
        p: u32,
        m: u32,
        dc: f64,
        ac: Option<Ac>,
    },
    Vcvs {
        p: u32,
        m: u32,
        cp: u32,
        cm: u32,
        b: u32,
        gain: f64,
    },
    Vccs {
        p: u32,
        m: u32,
        cp: u32,
        cm: u32,
        gain: f64,
    },
    Ccvs {
        p: u32,
        m: u32,
        s: u32,
        b: u32,
        gain: f64,
    },
    Cccs {
        p: u32,
        m: u32,
        s: u32,
        gain: f64,
    },
    Coupling {
        a: u32,
        b: u32,
        mutual_henries: f64,
    },
    Nonlinear {
        name: &'a str,
        terminals: Vec<u32>,
    },
}

impl Resolved<'_> {
    /// Every `(row, col)` pair the element's stamp writes, ground included.
    fn entries(&self) -> Vec<(u32, u32)> {
        match *self {
            Resolved::Resistor { p, m, .. } | Resolved::Capacitor { p, m, .. } => {
                AdmittanceSlots::entries(p, m).to_vec()
            }
            Resolved::Inductor { p, m, b, .. } => InductorSlots::entries(p, m, b).to_vec(),
            Resolved::VoltageSource { p, m, b, .. } => BranchSlots::entries(p, m, b).to_vec(),
            Resolved::CurrentSource { .. } => Vec::new(),
            Resolved::Vcvs {
                p, m, cp, cm, b, ..
            } => VcvsSlots::entries(p, m, cp, cm, b).to_vec(),
            Resolved::Vccs { p, m, cp, cm, .. } => VccsSlots::entries(p, m, cp, cm).to_vec(),
            Resolved::Ccvs { p, m, s, b, .. } => CcvsSlots::entries(p, m, s, b).to_vec(),
            Resolved::Cccs { p, m, s, .. } => CccsSlots::entries(p, m, s).to_vec(),
            Resolved::Coupling { a, b, .. } => CouplingSlots::entries(a, b).to_vec(),
            Resolved::Nonlinear { ref terminals, .. } => terminal_pairs(terminals),
        }
    }
}

/// The `(row, col)` pair of every two terminals, the same terminal
/// included: the entries a companion model `g_ij` writes between terminal
/// `i` and terminal `j`.
fn terminal_pairs(terminals: &[u32]) -> Vec<(u32, u32)> {
    terminals
        .iter()
        .flat_map(|row| terminals.iter().map(move |col| (*row, *col)))
        .collect()
}

impl Assembly {
    pub(crate) fn build(circuit: &Circuit) -> Result<Self, BuildError> {
        let elements = circuit.elements();
        let mut by_name: HashMap<&str, &Element> = HashMap::new();
        let mut node_index: HashMap<String, u32> = HashMap::new();
        let mut node_names: Vec<String> = Vec::new();
        let mut branch_index: HashMap<String, u32> = HashMap::new();
        let mut branches: Vec<Branch> = Vec::new();

        for (index, element) in elements.iter().enumerate() {
            check(element)?;
            if by_name.insert(element.name(), element).is_some() {
                return Err(BuildError::DuplicateName(element.name().to_owned()));
            }
            element.for_each_node(&mut |node| {
                if node != GROUND && !node_index.contains_key(node) {
                    let k = node_names.len() as u32;
                    node_index.insert(node.to_owned(), k);
                    node_names.push(node.to_owned());
                }
            });
            if element.has_branch() {
                let k = branches.len() as u32;
                branch_index.insert(element.name().to_owned(), k);
                branches.push(Branch {
                    name: element.name().to_owned(),
                    element: index,
                });
            }
        }

        let node_count = node_names.len();
        let node = |name: &str| node_index.get(name).copied().unwrap_or(NO_SLOT);
        let own_branch = |element: &Element| node_count as u32 + branch_index[element.name()];
        // The branch current of the voltage source `name`.
        let sensed_branch = |element: &Element, name: &str| -> Result<u32, BuildError> {
            match by_name.get(name) {
                Some(Element::VoltageSource { .. }) => Ok(node_count as u32 + branch_index[name]),
                Some(_) => Err(BuildError::SensingSourceNotVoltageSource {
                    element: element.name().to_owned(),
                    sensing: name.to_owned(),
                }),
                None => Err(BuildError::SensingSourceMissing {
                    element: element.name().to_owned(),
                    sensing: name.to_owned(),
                }),
            }
        };

        let resolved: Vec<Resolved> = elements
            .iter()
            .map(|element| {
                Ok(match element {
                    Element::Resistor { a, b, ohms, .. } => Resolved::Resistor {
                        p: node(a),
                        m: node(b),
                        ohms: *ohms,
                    },
                    Element::Capacitor {
                        name, a, b, farads, ..
                    } => Resolved::Capacitor {
                        name,
                        p: node(a),
                        m: node(b),
                        farads: *farads,
                    },
                    Element::Inductor {
                        name,
                        a,
                        b,
                        henries,
                        ..
                    } => Resolved::Inductor {
                        name,
                        p: node(a),
                        m: node(b),
                        b: own_branch(element),
                        henries: *henries,
                    },
                    Element::VoltageSource {
                        name, a, b, dc, ac, ..
                    } => Resolved::VoltageSource {
                        name,
                        p: node(a),
                        m: node(b),
                        b: own_branch(element),
                        dc: *dc,
                        ac: *ac,
                    },
                    Element::CurrentSource {
                        name, a, b, dc, ac, ..
                    } => Resolved::CurrentSource {
                        name,
                        p: node(a),
                        m: node(b),
                        dc: *dc,
                        ac: *ac,
                    },
                    Element::Vcvs {
                        a,
                        b,
                        control_a,
                        control_b,
                        gain,
                        ..
                    } => Resolved::Vcvs {
                        p: node(a),
                        m: node(b),
                        cp: node(control_a),
                        cm: node(control_b),
                        b: own_branch(element),
                        gain: *gain,
                    },
                    Element::Vccs {
                        a,
                        b,
                        control_a,
                        control_b,
                        gain,
                        ..
                    } => Resolved::Vccs {
                        p: node(a),
                        m: node(b),
                        cp: node(control_a),
                        cm: node(control_b),
                        gain: *gain,
                    },
                    Element::Ccvs {
                        a,
                        b,
                        sensing,
                        gain,
                        ..
                    } => Resolved::Ccvs {
                        p: node(a),
                        m: node(b),
                        s: sensed_branch(element, sensing)?,
                        b: own_branch(element),
                        gain: *gain,
                    },
                    Element::Cccs {
                        a,
                        b,
                        sensing,
                        gain,
                        ..
                    } => Resolved::Cccs {
                        p: node(a),
                        m: node(b),
                        s: sensed_branch(element, sensing)?,
                        gain: *gain,
                    },
                    Element::Coupling {
                        k,
                        inductor_a,
                        inductor_b,
                        ..
                    } => {
                        let inductor = |name: &str| match by_name.get(name) {
                            Some(Element::Inductor { henries, .. }) => {
                                Ok((node_count as u32 + branch_index[name], *henries))
                            }
                            Some(_) => Err(BuildError::NotAnInductor {
                                element: element.name().to_owned(),
                                inductor: name.to_owned(),
                            }),
                            None => Err(BuildError::InductorMissing {
                                element: element.name().to_owned(),
                                inductor: name.to_owned(),
                            }),
                        };
                        let (a, l1) = inductor(inductor_a)?;
                        let (b, l2) = inductor(inductor_b)?;
                        if a == b {
                            return Err(BuildError::SelfCoupling(element.name().to_owned()));
                        }
                        Resolved::Coupling {
                            a,
                            b,
                            mutual_henries: k * (l1 * l2).sqrt(),
                        }
                    }
                    Element::Nonlinear { name, terminals } => Resolved::Nonlinear {
                        name,
                        terminals: terminals.iter().map(|terminal| node(terminal)).collect(),
                    },
                })
            })
            .collect::<Result<_, _>>()?;

        let entries = resolved.iter().flat_map(Resolved::entries);
        let pattern = Arc::new(Pattern::from_entries(node_count + branches.len(), entries));

        let mut assembly = Self {
            nodes: node_names,
            node_index,
            branches,
            branch_index,
            pattern: Arc::clone(&pattern),
            resistors: Resistors::default(),
            capacitors: Capacitors::default(),
            inductors: Inductors::default(),
            couplings: Couplings::default(),
            voltage_sources: VoltageSources::default(),
            current_sources: CurrentSources::default(),
            vcvss: Vcvss::default(),
            vccss: Vccss::default(),
            ccvss: Ccvss::default(),
            cccss: Cccss::default(),
            nonlinear: NonlinearInstances::default(),
        };
        for element in resolved {
            match element {
                Resolved::Resistor { p, m, ohms } => {
                    assembly
                        .resistors
                        .slots
                        .push(AdmittanceSlots::new(&pattern, p, m));
                    assembly.resistors.ohms.push(ohms);
                }
                Resolved::Capacitor { name, p, m, farads } => {
                    assembly.capacitors.names.push(name.to_owned());
                    assembly
                        .capacitors
                        .slots
                        .push(AdmittanceSlots::new(&pattern, p, m));
                    assembly.capacitors.current.push(CurrentSlots::new(p, m));
                    assembly.capacitors.farads.push(farads);
                }
                Resolved::Inductor {
                    name,
                    p,
                    m,
                    b,
                    henries,
                } => {
                    assembly.inductors.names.push(name.to_owned());
                    assembly
                        .inductors
                        .slots
                        .push(InductorSlots::new(&pattern, p, m, b));
                    assembly.inductors.henries.push(henries);
                    assembly.inductors.nodes.push((p, m));
                }
                Resolved::VoltageSource {
                    name,
                    p,
                    m,
                    b,
                    dc,
                    ac,
                } => {
                    assembly.voltage_sources.names.push(name.to_owned());
                    assembly
                        .voltage_sources
                        .slots
                        .push(BranchSlots::new(&pattern, p, m, b));
                    assembly.voltage_sources.dc.push(dc);
                    assembly.voltage_sources.ac.push(ac);
                }
                Resolved::CurrentSource { name, p, m, dc, ac } => {
                    assembly.current_sources.names.push(name.to_owned());
                    assembly.current_sources.slots.push(CurrentSlots::new(p, m));
                    assembly.current_sources.dc.push(dc);
                    assembly.current_sources.ac.push(ac);
                }
                Resolved::Vcvs {
                    p,
                    m,
                    cp,
                    cm,
                    b,
                    gain,
                } => {
                    assembly
                        .vcvss
                        .slots
                        .push(VcvsSlots::new(&pattern, p, m, cp, cm, b));
                    assembly.vcvss.gain.push(gain);
                }
                Resolved::Vccs { p, m, cp, cm, gain } => {
                    assembly
                        .vccss
                        .slots
                        .push(VccsSlots::new(&pattern, p, m, cp, cm));
                    assembly.vccss.gain.push(gain);
                }
                Resolved::Ccvs { p, m, s, b, gain } => {
                    assembly
                        .ccvss
                        .slots
                        .push(CcvsSlots::new(&pattern, p, m, s, b));
                    assembly.ccvss.gain.push(gain);
                }
                Resolved::Cccs { p, m, s, gain } => {
                    assembly.cccss.slots.push(CccsSlots::new(&pattern, p, m, s));
                    assembly.cccss.gain.push(gain);
                }
                Resolved::Coupling {
                    a,
                    b,
                    mutual_henries,
                } => {
                    assembly
                        .couplings
                        .slots
                        .push(CouplingSlots::new(&pattern, a, b));
                    assembly.couplings.mutual_henries.push(mutual_henries);
                    assembly.couplings.branches.push((a, b));
                }
                Resolved::Nonlinear { name, terminals } => {
                    assembly.nonlinear.names.push(name.to_owned());
                    assembly.nonlinear.slots.push(
                        terminal_pairs(&terminals)
                            .into_iter()
                            .map(|(row, col)| pattern.slot_or_ground(row, col))
                            .collect(),
                    );
                    assembly.nonlinear.terminals.push(terminals);
                }
            }
        }
        Ok(assembly)
    }

    /// The number of unknowns: node voltages and branch currents.
    pub fn dimension(&self) -> usize {
        self.pattern.dimension()
    }

    /// The number of node voltages, ground excluded.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// The number of branch currents.
    pub fn branch_count(&self) -> usize {
        self.branches.len()
    }

    /// The pattern of the matrix, shared by every matrix of this circuit.
    pub fn pattern(&self) -> &Pattern {
        &self.pattern
    }

    /// The name of node `k`.
    pub fn node_name(&self, k: u32) -> &str {
        &self.nodes[k as usize]
    }

    /// The branch currents, in unknown order.
    pub fn branches(&self) -> &[Branch] {
        &self.branches
    }

    /// The unknown of the node called `name`, or `None` when the node is
    /// the ground or is not in the circuit.
    pub fn node_unknown(&self, name: &str) -> Option<u32> {
        self.node_index.get(name).copied()
    }

    /// The unknown of the current through the element called `name`, or
    /// `None` when no branch belongs to that name.
    pub fn branch_unknown(&self, name: &str) -> Option<u32> {
        self.branch_index
            .get(name)
            .map(|&k| self.node_count() as u32 + k)
    }

    /// `v(node)` or `i(element)`: the unknown `k` as a circuit names it.
    pub fn unknown_name(&self, k: usize) -> String {
        let nodes = self.node_count();
        if k < nodes {
            format!("v({})", self.nodes[k])
        } else {
            format!("i({})", self.branches[k - nodes].name)
        }
    }

    /// A zero matrix and a zero right-hand side over the circuit's pattern.
    pub fn matrix<T: Scalar>(&self) -> Matrix<T> {
        Matrix::zeros(Arc::clone(&self.pattern))
    }

    /// The passive elements at a DC operating point: resistors as
    /// conductances, capacitors as open circuits and inductors as short
    /// circuits. Allocates nothing.
    pub(crate) fn stamp_dc_passives<T: Scalar>(&self, m: &mut Matrix<T>) {
        self.resistors.stamp_dc(m);
        self.capacitors.stamp_dc(m);
        self.inductors.stamp_dc(m);
    }

    /// The controlled sources at their gains. Allocates nothing.
    pub(crate) fn stamp_controlled<T: StampValue>(&self, m: &mut Matrix<T>) {
        self.vcvss.write_matrix(m);
        self.vccss.write_matrix(m);
        self.ccvss.write_matrix(m);
        self.cccss.write_matrix(m);
    }

    /// The DC coefficients in the arithmetic chosen by the rank test.
    /// Inductors contribute their branch incidence entries at DC.
    /// Independent source biases affect only the right-hand side.
    pub(crate) fn dc_coefficients<T: StampValue>(&self) -> Matrix<T> {
        let mut m = Matrix::filled(Arc::clone(&self.pattern), T::zero());
        self.resistors.write_matrix(&mut m);
        for slots in &self.inductors.slots {
            slots.branch.write_matrix(&mut m);
        }
        for slots in &self.voltage_sources.slots {
            slots.write_matrix(&mut m);
        }
        self.stamp_controlled(&mut m);
        m
    }

    /// Writes every stamp of the linear circuit for a DC operating point:
    /// resistors as conductances, capacitors as open circuits, inductors
    /// and couplings as short circuits, sources at their DC values, and the
    /// controlled sources at their gains. Allocates nothing.
    ///
    /// Each stamp adds to what the matrix already holds. The three groups
    /// are written in one fixed order, passives, independent sources,
    /// controlled sources: in round-off the order is visible where two
    /// stamps share an entry, and the Newton iteration ([`crate::newton`])
    /// writes the same groups in its own order.
    pub fn stamp_dc<T: Scalar>(&self, m: &mut Matrix<T>) {
        self.stamp_dc_passives(m);
        self.voltage_sources.stamp_dc(m);
        self.current_sources.stamp_dc(m);
        self.stamp_controlled(m);
    }

    /// Writes every stamp of the linear circuit for the small-signal
    /// analysis at the angular frequency `omega`, in radians per second:
    /// capacitors as `j omega C`, inductors as `j omega L`, couplings as
    /// `j omega M`, and every source that has an AC specification as its
    /// phasor. Allocates nothing.
    pub fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        self.resistors.stamp_ac(m);
        self.capacitors.stamp_ac(omega, m);
        self.inductors.stamp_ac(omega, m);
        self.couplings.stamp_ac(omega, m);
        self.voltage_sources.stamp_ac(m);
        self.current_sources.stamp_ac(m);
        self.vcvss.stamp(m);
        self.vccss.stamp(m);
        self.ccvss.stamp(m);
        self.cccss.stamp(m);
    }
}

/// Checks an element's names and values before anything is numbered.
fn check(element: &Element) -> Result<(), BuildError> {
    let name = element.name();
    if name.is_empty() {
        return Err(BuildError::EmptyName);
    }
    let mut empty_node = false;
    element.for_each_node(&mut |node| empty_node |= node.is_empty());
    if empty_node {
        return Err(BuildError::EmptyNodeName {
            element: name.to_owned(),
        });
    }
    let finite = |value: f64, parameter: &'static str| {
        value
            .is_finite()
            .then_some(())
            .ok_or(BuildError::NonFiniteValue {
                element: name.to_owned(),
                parameter,
            })
    };
    let source = |dc: f64, ac: &Option<Ac>| {
        finite(dc, "DC value")?;
        match ac {
            Some(ac) => {
                finite(ac.magnitude, "AC magnitude")?;
                finite(ac.phase_deg, "AC phase")
            }
            None => Ok(()),
        }
    };
    match element {
        Element::Resistor { ohms, .. } => {
            finite(*ohms, "resistance")?;
            if *ohms == 0.0 {
                return Err(BuildError::ZeroResistance(name.to_owned()));
            }
            Ok(())
        }
        Element::Capacitor { farads, .. } => finite(*farads, "capacitance"),
        Element::Inductor { henries, .. } => finite(*henries, "inductance"),
        Element::VoltageSource { dc, ac, .. } | Element::CurrentSource { dc, ac, .. } => {
            source(*dc, ac)
        }
        Element::Vcvs { gain, .. }
        | Element::Vccs { gain, .. }
        | Element::Ccvs { gain, .. }
        | Element::Cccs { gain, .. } => finite(*gain, "gain"),
        Element::Coupling { k, .. } => finite(*k, "coupling coefficient"),
        Element::Nonlinear { terminals, .. } => {
            if terminals.len() < 2 {
                return Err(BuildError::NonlinearTerminals(name.to_owned()));
            }
            Ok(())
        }
    }
}
