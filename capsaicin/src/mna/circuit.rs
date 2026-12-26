//! The flattened circuit: a flat list of linear elements, each with its
//! nodes by name and its values as numbers.
//!
//! This is what the expander of a netlist produces and what
//! [`Circuit::assemble`] consumes. Nothing here knows about nodes as
//! unknowns or about the matrix; that numbering is made once, at assembly.
//!
//! Conventions, the ones SPICE uses:
//!
//! * The node named [`GROUND`] is the reference node. It never gets an
//!   unknown. Node names are compared exactly; case folding and aliases
//!   belong to the expander.
//! * For a two-terminal element `a` and `b` are its positive and negative
//!   node. A current source drives its current from `a` through itself to
//!   `b`. A voltage source holds `v(a) - v(b)` at its value.
//! * `Vcvs` and `Vccs` sense `v(control_a) - v(control_b)`. `Ccvs` and
//!   `Cccs` sense the branch current of a voltage source, `sensing`, named
//!   by element name.
//! * `Coupling` couples two inductors, named by element name, with
//!   coefficient `k`: the mutual inductance is `k sqrt(L1 L2)`.
//! * A source carries a DC value and, optionally, an AC magnitude and
//!   phase for the small-signal analysis. A transient waveform is not a
//!   parameter of the matrix and is left to the transient analysis.
//! * A [`Nonlinear`](Element::Nonlinear) instance is the connectivity of a
//!   device whose currents and conductances depend on its terminal
//!   voltages. Assembly reserves every pair of its terminals in the
//!   pattern; the Newton iteration computes its stamp.

use std::fmt;

use super::assembly::Assembly;

/// The name of the reference node.
pub const GROUND: &str = "0";

/// A flat list of elements.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Circuit {
    elements: Vec<Element>,
}

/// The AC specification of a source: magnitude and phase in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ac {
    /// The magnitude.
    pub magnitude: f64,
    /// The phase in degrees.
    pub phase_deg: f64,
}

impl Ac {
    /// An AC specification from its magnitude and phase in degrees.
    pub const fn new(magnitude: f64, phase_deg: f64) -> Self {
        Self {
            magnitude,
            phase_deg,
        }
    }

    /// Magnitude one, phase zero: what a bare `AC` means in a deck.
    pub const ONE: Self = Self::new(1.0, 0.0);
}

/// An element of the flattened circuit, with every parameter resolved to a
/// value. The linear elements carry their values; a nonlinear instance
/// carries its terminals alone.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    Resistor {
        name: String,
        a: String,
        b: String,
        ohms: f64,
    },
    Capacitor {
        name: String,
        a: String,
        b: String,
        farads: f64,
    },
    Inductor {
        name: String,
        a: String,
        b: String,
        henries: f64,
    },
    VoltageSource {
        name: String,
        a: String,
        b: String,
        dc: f64,
        ac: Option<Ac>,
    },
    CurrentSource {
        name: String,
        a: String,
        b: String,
        dc: f64,
        ac: Option<Ac>,
    },
    /// Voltage-controlled voltage source: `v(a) - v(b) = gain * (v(control_a) - v(control_b))`.
    Vcvs {
        name: String,
        a: String,
        b: String,
        control_a: String,
        control_b: String,
        gain: f64,
    },
    /// Voltage-controlled current source: the current from `a` to `b` is
    /// `gain * (v(control_a) - v(control_b))`.
    Vccs {
        name: String,
        a: String,
        b: String,
        control_a: String,
        control_b: String,
        gain: f64,
    },
    /// Current-controlled voltage source: `v(a) - v(b) = gain * i(sensing)`.
    Ccvs {
        name: String,
        a: String,
        b: String,
        sensing: String,
        gain: f64,
    },
    /// Current-controlled current source: the current from `a` to `b` is
    /// `gain * i(sensing)`.
    Cccs {
        name: String,
        a: String,
        b: String,
        sensing: String,
        gain: f64,
    },
    /// Mutual inductance between two inductors.
    Coupling {
        name: String,
        inductor_a: String,
        inductor_b: String,
        k: f64,
    },
    /// A nonlinear device instance: its terminals, in the order its model
    /// reads them. It stamps nothing itself; the Newton iteration writes
    /// the companion model of the device into the entries assembly
    /// reserves for every pair of its terminals.
    Nonlinear {
        name: String,
        terminals: Vec<String>,
    },
}

impl Element {
    /// The element's name.
    pub fn name(&self) -> &str {
        match self {
            Element::Resistor { name, .. }
            | Element::Capacitor { name, .. }
            | Element::Inductor { name, .. }
            | Element::VoltageSource { name, .. }
            | Element::CurrentSource { name, .. }
            | Element::Vcvs { name, .. }
            | Element::Vccs { name, .. }
            | Element::Ccvs { name, .. }
            | Element::Cccs { name, .. }
            | Element::Coupling { name, .. }
            | Element::Nonlinear { name, .. } => name,
        }
    }

    /// Calls `node` with every node the element connects to, in the order
    /// the deck names them.
    pub fn for_each_node(&self, node: &mut impl FnMut(&str)) {
        match self {
            Element::Resistor { a, b, .. }
            | Element::Capacitor { a, b, .. }
            | Element::Inductor { a, b, .. }
            | Element::VoltageSource { a, b, .. }
            | Element::CurrentSource { a, b, .. }
            | Element::Ccvs { a, b, .. }
            | Element::Cccs { a, b, .. } => {
                node(a);
                node(b);
            }
            Element::Vcvs {
                a,
                b,
                control_a,
                control_b,
                ..
            }
            | Element::Vccs {
                a,
                b,
                control_a,
                control_b,
                ..
            } => {
                node(a);
                node(b);
                node(control_a);
                node(control_b);
            }
            Element::Nonlinear { terminals, .. } => {
                for terminal in terminals {
                    node(terminal);
                }
            }
            Element::Coupling { .. } => {}
        }
    }

    /// `true` for the elements whose current is an unknown of the system.
    pub fn has_branch(&self) -> bool {
        matches!(
            self,
            Element::VoltageSource { .. }
                | Element::Inductor { .. }
                | Element::Vcvs { .. }
                | Element::Ccvs { .. }
        )
    }
}

impl Circuit {
    /// An empty circuit.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an element.
    pub fn push(&mut self, element: Element) -> &mut Self {
        self.elements.push(element);
        self
    }

    /// The elements, in the order they were added.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// A resistor of `ohms` between `a` and `b`.
    pub fn resistor(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        ohms: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::Resistor { name, a, b, ohms })
    }

    /// A capacitor of `farads` between `a` and `b`.
    pub fn capacitor(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        farads: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::Capacitor { name, a, b, farads })
    }

    /// An inductor of `henries` between `a` and `b`.
    pub fn inductor(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        henries: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::Inductor {
            name,
            a,
            b,
            henries,
        })
    }

    /// A voltage source holding `dc` volts from `a` to `b`.
    pub fn voltage_source(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        dc: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::VoltageSource {
            name,
            a,
            b,
            dc,
            ac: None,
        })
    }

    /// A voltage source with a DC value and, when `ac` is given, an AC
    /// specification.
    pub fn voltage_source_ac(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        dc: f64,
        ac: Ac,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::VoltageSource {
            name,
            a,
            b,
            dc,
            ac: Some(ac),
        })
    }

    /// A current source driving `dc` amperes from `a` to `b`.
    pub fn current_source(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        dc: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::CurrentSource {
            name,
            a,
            b,
            dc,
            ac: None,
        })
    }

    /// A current source with a DC value and, when `ac` is given, an AC
    /// specification.
    pub fn current_source_ac(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        dc: f64,
        ac: Ac,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        self.push(Element::CurrentSource {
            name,
            a,
            b,
            dc,
            ac: Some(ac),
        })
    }

    /// A voltage-controlled voltage source.
    pub fn vcvs(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        control_a: impl Into<String>,
        control_b: impl Into<String>,
        gain: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        let (control_a, control_b) = (control_a.into(), control_b.into());
        self.push(Element::Vcvs {
            name,
            a,
            b,
            control_a,
            control_b,
            gain,
        })
    }

    /// A voltage-controlled current source.
    pub fn vccs(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        control_a: impl Into<String>,
        control_b: impl Into<String>,
        gain: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        let (control_a, control_b) = (control_a.into(), control_b.into());
        self.push(Element::Vccs {
            name,
            a,
            b,
            control_a,
            control_b,
            gain,
        })
    }

    /// A current-controlled voltage source sensing the current of the
    /// voltage source `sensing`.
    pub fn ccvs(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        sensing: impl Into<String>,
        gain: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        let sensing = sensing.into();
        self.push(Element::Ccvs {
            name,
            a,
            b,
            sensing,
            gain,
        })
    }

    /// A current-controlled current source sensing the current of the
    /// voltage source `sensing`.
    pub fn cccs(
        &mut self,
        name: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        sensing: impl Into<String>,
        gain: f64,
    ) -> &mut Self {
        let (name, a, b) = (name.into(), a.into(), b.into());
        let sensing = sensing.into();
        self.push(Element::Cccs {
            name,
            a,
            b,
            sensing,
            gain,
        })
    }

    /// A coupling of coefficient `k` between the inductors `inductor_a`
    /// and `inductor_b`.
    pub fn coupling(
        &mut self,
        name: impl Into<String>,
        inductor_a: impl Into<String>,
        inductor_b: impl Into<String>,
        k: f64,
    ) -> &mut Self {
        let name = name.into();
        let (inductor_a, inductor_b) = (inductor_a.into(), inductor_b.into());
        self.push(Element::Coupling {
            name,
            inductor_a,
            inductor_b,
            k,
        })
    }

    /// A nonlinear device instance with its terminals, in the order its
    /// model reads them.
    pub fn nonlinear(
        &mut self,
        name: impl Into<String>,
        terminals: impl IntoIterator<Item = impl Into<String>>,
    ) -> &mut Self {
        self.push(Element::Nonlinear {
            name: name.into(),
            terminals: terminals.into_iter().map(Into::into).collect(),
        })
    }

    /// Numbers the nodes and the branches, and computes the sparsity
    /// pattern and the slots of every element. See [`Assembly`].
    pub fn assemble(&self) -> Result<Assembly, BuildError> {
        Assembly::build(self)
    }
}

/// Why a circuit cannot be assembled.
#[derive(Debug, Clone, PartialEq)]
pub enum BuildError {
    /// The expanded element needs a parameter the circuit cannot represent.
    UnsupportedParameter { element: String, parameter: String },
    /// Two elements have the same name.
    DuplicateName(String),
    /// An element has an empty node name.
    EmptyNodeName { element: String },
    /// A parameter is infinite or not a number.
    NonFiniteValue {
        element: String,
        parameter: &'static str,
    },
    /// A resistor of zero ohms has an infinite conductance. A short circuit
    /// is a voltage source of zero volts or an inductor of zero henries.
    ZeroResistance(String),
    /// A controlled source senses a voltage source that does not exist.
    SensingSourceMissing { element: String, sensing: String },
    /// A controlled source names an element that is not a voltage source.
    SensingSourceNotVoltageSource { element: String, sensing: String },
    /// A coupling names an inductor that does not exist.
    InductorMissing { element: String, inductor: String },
    /// A coupling names an element that is not an inductor.
    NotAnInductor { element: String, inductor: String },
    /// A coupling names the same inductor twice.
    SelfCoupling(String),
    /// An element has an empty name.
    EmptyName,
    /// A nonlinear instance names fewer than two terminals.
    NonlinearTerminals(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::UnsupportedParameter { element, parameter } =>
                write!(f, "element '{element}' has unsupported parameter '{parameter}'"),
            BuildError::DuplicateName(name) => write!(f, "two elements are named '{name}'"),
            BuildError::EmptyNodeName { element } => {
                write!(f, "element '{element}' has an empty node name")
            }
            BuildError::NonFiniteValue { element, parameter } => write!(
                f,
                "the {parameter} of element '{element}' is infinite or not a number"
            ),
            BuildError::ZeroResistance(element) => write!(
                f,
                "resistor '{element}' has zero resistance; a short circuit is a voltage source of zero volts or an inductor of zero henries"
            ),
            BuildError::SensingSourceMissing { element, sensing } => write!(
                f,
                "element '{element}' senses voltage source '{sensing}', which does not exist"
            ),
            BuildError::SensingSourceNotVoltageSource { element, sensing } => write!(
                f,
                "element '{element}' senses '{sensing}', which is not a voltage source"
            ),
            BuildError::InductorMissing { element, inductor } => write!(
                f,
                "coupling '{element}' names inductor '{inductor}', which does not exist"
            ),
            BuildError::NotAnInductor { element, inductor } => write!(
                f,
                "coupling '{element}' names '{inductor}', which is not an inductor"
            ),
            BuildError::SelfCoupling(element) => {
                write!(f, "coupling '{element}' names the same inductor twice")
            }
            BuildError::EmptyName => write!(f, "an element has an empty name"),
            BuildError::NonlinearTerminals(name) => write!(
                f,
                "nonlinear instance '{name}' names fewer than two terminals"
            ),
        }
    }
}

impl std::error::Error for BuildError {}
