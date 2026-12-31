//! Resolving an instance to its model bin and parameter set.
//!
//! An instance names a subcircuit (an `X` line) or a model family (an `M`
//! line). The resolver binds the instance's parameters over the
//! subcircuit's defaults, follows nested subcircuit calls until it meets a
//! MOSFET, scales the MOSFET's dimensions by the library's `.option scale`,
//! picks the bin of the model family for its `l` and `w`, and evaluates the
//! bin's card in the scope of the subcircuit the MOSFET sits in. On the way
//! out it follows each terminal of the MOSFET through the resistors of
//! the wrappers to the port of the instance ([`ResolvedInstance::series`]),
//! a resistor that reads the temperature or the voltage between two ports
//! of the instance included, and the one next to the MOSFET may read the
//! voltage at the MOSFET's own terminal. A call to a subcircuit that is a
//! series link, one resistor between two of its ports, is a step on the
//! way too, as the salicide-blocked diffusions of gf180mcu's `_dss` FETs
//! are. A subcircuit may hold more than one
//! MOSFET,
//! as a cell that puts two wrappers back to back does:
//! [`Library::resolve_each`](crate::Library::resolve_each) returns them all,
//! in the order they are written, and [`Library::resolve`](crate::Library::resolve)
//! the first.
//!
//! # Bin selection
//!
//! ngspice picks a bin two ways, depending on its parsing mode, and
//! [`BinRule`] follows each. Both were measured against ngspice-47 in
//! `tests/pdk_oracle.rs`:
//!
//! - Default mode ([`BinRule::Ngspice`]): on the total width `w`. A card
//!   matches when `l` and `w` lie within its bounds widened by 1 nm, and
//!   the last matching card in definition order wins. The 1 nm keeps a size
//!   written as `0.7u` on the edge it shares with a card whose bound is
//!   `7e-7`, where the two spellings differ in the last bits.
//! - HSPICE compatibility, `set ngbehavior=hsa` ([`BinRule::Hspice`]), which
//!   sky130's own `spinit` sets and its RF devices need: on the width per
//!   finger, `w / nf`. The tie at an edge then depends on where the family
//!   is defined. A family defined inside a subcircuit, as every sky130
//!   device's is, is copied per instance: when `l` and `w` reach the MOSFET
//!   as bare literals on the instance line, the card with the largest
//!   `lmin`, then `wmin`, wins, the bin at or above the size, with bounds
//!   all but exact; when either comes from an expression, the last card in
//!   definition order wins, as in the default mode. A family defined at the
//!   top level, as gf180mcu's are, always follows the default rule.
//!
//! # Multipliers of nested calls
//!
//! An `m` on a call whose subcircuit does not declare it is the call's
//! multiplier. It is the `m` of each MOSFET written in that subcircuit,
//! combined with the line's own by [`combine`]. A nested call carries it
//! on only under one condition, measured on ngspice-47 in
//! `tests/multiplier_oracle.rs`: the nested call's own line has an `m`,
//! or some call below the instance gives its subcircuit a multiplier, an
//! `m` of its own on a call to that subcircuit. Otherwise the nested call
//! takes none of it. ngspice then passes the multiplier in as a parameter
//! named `m`, which the subcircuit's expressions read and which goes no
//! further, and a subcircuit that declares no parameter refuses it:
//! `Mismatch: 0 formal but 1 actual params`. ngspice lets a call anywhere
//! in the deck give a subcircuit a multiplier; the reader is given one
//! instance, so it looks below that instance alone.

mod sg13_hbt;
pub use sg13_hbt::Sg13Hbt;

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use capsaicin_netlist::expr::{normalize_param_name, ThreeArgLimit};

use crate::ast::{Arm, Element, Param, ParamValue};
use crate::error::{Error, Location};
use crate::expr::{Expr, Scope as ExprScope, Value};
use crate::library::{Family, Library, Resolved, ScopeData, ScopeId, SharedCard};

/// How far outside its stated bounds a bin still matches in ngspice's
/// default mode, in metres.
pub const BIN_EDGE_TOLERANCE: f64 = 1e-9;

/// How far outside its stated bounds, relative to the bound, a bin still
/// matches for a literal size on a subcircuit instance line under HSPICE
/// compatibility: between 1e-14 m and 1e-13 m at sky130's 1 µm edge.
const LITERAL_EDGE_TOLERANCE: f64 = 1e-8;

/// Which of ngspice's two ways of picking a bin to follow. The mode also
/// decides how the multipliers of nested subcircuit calls meet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BinRule {
    /// ngspice's default parsing mode: the total width, the last matching
    /// card in definition order wins, bounds widened by
    /// [`BIN_EDGE_TOLERANCE`]. How gf180mcu is read.
    #[default]
    Ngspice,
    /// ngspice with `set ngbehavior=hsa`: the width per finger `w / nf`,
    /// and at an edge the card at or above when the sizes are literals on
    /// a subcircuit's instance line and the family is defined inside it,
    /// otherwise as [`BinRule::Ngspice`]. How sky130 is read; its
    /// `spinit` sets the mode and its RF devices are binned per finger.
    Hspice,
}

/// The deepest nesting of subcircuit calls the resolver follows.
const MAX_DEPTH: usize = 32;

/// The temperature the resolver evaluates every expression at: the value
/// `temper` takes there, and the one a resistor's temperature coefficients
/// `tc1` and `tc2` count from. It is ngspice's default `tnom`.
const NOMINAL_TEMPERATURE: f64 = 27.0;

/// The MOSFET-line parameters that `.option scale` scales, by the power of
/// the scale they carry. `sa`, `sb` and `sd` are the stress-proximity
/// lengths; ngspice scales them with `l` and `w` (measured: sky130's
/// `nfet_g5v0d16v0` passes `sa = 0.28` and reports `2.8e-7`).
const SCALED_BY_LENGTH: [&str; 5] = ["l", "w", "sa", "sb", "sd"];
const SCALED_BY_AREA: [&str; 2] = ["ad", "as"];
const SCALED_BY_PERIMETER: [&str; 2] = ["pd", "ps"];

/// PSP103's `L` and `W` when neither the `N` line nor its card gives one, in
/// metres: what ngspice-47 reports (`tools/oracle/sg13-mos`).
const PSP_DEFAULT_DIMENSION: f64 = 10e-6;

/// Names of the instance's parameters that a value depends on.
type Inputs = BTreeSet<Box<str>>;

/// Whether an [`Instance`] names a subcircuit or a model family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolveKind {
    /// A subcircuit when one has the name, otherwise a model family.
    Auto,
    /// An `X` line: the name is a subcircuit.
    Subckt,
    /// An `M` line: the name is a model family.
    Mos,
}

/// An instance to resolve: a device name and its parameters, in the unit
/// the library's decks write them in.
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub name: String,
    pub kind: ResolveKind,
    pub params: Vec<(String, f64)>,
}

impl Instance {
    /// An instance of `name`, resolved as a subcircuit when one has the
    /// name and as a model family otherwise.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into().to_ascii_lowercase(),
            kind: ResolveKind::Auto,
            params: Vec::new(),
        }
    }

    /// A subcircuit call (`X` line).
    pub fn subckt(name: impl Into<String>) -> Self {
        Self {
            kind: ResolveKind::Subckt,
            ..Self::new(name)
        }
    }

    /// A MOSFET on a model family (`M` line).
    pub fn mos(name: impl Into<String>) -> Self {
        Self {
            kind: ResolveKind::Mos,
            ..Self::new(name)
        }
    }

    /// Sets `name` to `value`, replacing an earlier setting.
    pub fn with(mut self, name: &str, value: f64) -> Self {
        let name = normalize_param_name(name);
        self.params.retain(|(n, _)| normalize_param_name(n) != name);
        self.params.push((name, value));
        self
    }

    /// Literal arguments of this call, with their names for dependency tracking.
    pub(crate) fn passed(&self) -> Vec<Passed> {
        self.params
            .iter()
            .map(|(n, v)| {
                let name = normalize_param_name(n).into_boxed_str();
                Passed {
                    inputs: Inputs::from([name.clone()]),
                    name,
                    value: (*v, None),
                    literal: true,
                }
            })
            .collect()
    }

    pub fn l(self, l: f64) -> Self {
        self.with("l", l)
    }

    pub fn w(self, w: f64) -> Self {
        self.with("w", w)
    }

    pub fn m(self, m: f64) -> Self {
        self.with("m", m)
    }

    pub fn nf(self, nf: f64) -> Self {
        self.with("nf", nf)
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        let name = normalize_param_name(name);
        self.params
            .iter()
            .find(|(n, _)| normalize_param_name(n) == name)
            .map(|(_, v)| *v)
    }
}

/// A resistor on the way from a port of the instance to a terminal of the
/// MOSFET.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesResistor {
    /// The resistor's element name in its subcircuit.
    pub name: String,
    /// Its value, and what that depends on.
    pub value: Resistance,
}

/// The value of a series resistor, as ngspice reads its line.
#[derive(Clone, Debug, PartialEq)]
pub enum Resistance {
    /// A number of ohms at 27 °C, with the effective multiplier `m` divided
    /// out. Its temperature coefficients `tc1` and `tc2` scale it away
    /// from that temperature.
    Fixed { ohms: f64, tc1: f64, tc2: f64 },
    /// An expression with the circuit temperature or the voltage between
    /// two nodes in it. `parameters` holds what the resolver bound for
    /// each parameter the expression reads, `nodes` names, for each
    /// `v(a, b)` of the expression in order, the nodes that `a` and `b`
    /// are, as the subcircuit spells them: the `i`-th pair answers the
    /// `i`-th `v(a, b)`, whichever names it was written with. A node is a
    /// port of the instance, or [`SeriesResistance::TERMINAL`], the
    /// MOSFET's terminal the resistor sits on. The effective multiplier `m`
    /// divides the value.
    Expression {
        expression: Expr,
        parameters: BTreeMap<String, Binding>,
        nodes: Vec<(String, String)>,
        multiplier: f64,
    },
}

/// What a parameter an expression reads is bound to.
#[derive(Clone, Debug, PartialEq)]
pub enum Binding {
    /// A number.
    Number(f64),
    /// The expression the parameter is defined by, when it follows the
    /// circuit temperature, in its own text or through a parameter it
    /// reads, with those parameters bound the same way. The drift
    /// resistor of sky130's 20 V devices reads `rdrift` and its
    /// coefficients, each a function of `temper`.
    Temperature {
        expression: Expr,
        parameters: BTreeMap<String, Binding>,
    },
}

impl Resistance {
    /// The resistance at `celsius`, in ohms; `port` gives the potential of
    /// a port of the instance.
    fn ohms_at(&self, celsius: f64, port: &dyn Fn(&str) -> f64) -> Result<f64, Error> {
        match self {
            Self::Fixed { ohms, tc1, tc2 } => {
                let difference = celsius - NOMINAL_TEMPERATURE;
                Ok(ohms * (1.0 + tc1 * difference + tc2 * difference * difference))
            }
            Self::Expression {
                expression,
                parameters,
                nodes,
                multiplier,
            } => expression
                .eval_at_temperature(
                    &Ports {
                        celsius,
                        parameters,
                        nodes,
                        port,
                    },
                    celsius,
                )
                .map(|value| value.number / multiplier),
        }
    }
}

/// The parameters an expression reads, at one temperature.
struct Bound<'a> {
    celsius: f64,
    parameters: &'a BTreeMap<String, Binding>,
}

impl Bound<'_> {
    /// The value of one of them at the temperature of the scope.
    fn value(&self, binding: &Binding) -> Option<f64> {
        match binding {
            Binding::Number(number) => Some(*number),
            Binding::Temperature {
                expression,
                parameters,
            } => Some(
                expression
                    .eval_at_temperature(
                        &Bound {
                            celsius: self.celsius,
                            parameters,
                        },
                        self.celsius,
                    )
                    .ok()?
                    .number,
            ),
        }
    }
}

impl ExprScope for Bound<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.parameters
            .get(name)
            .and_then(|binding| self.value(binding))
    }
}

/// The scope the expression of a resistor is evaluated in at one
/// temperature: the parameters the resolver bound, and the voltages
/// between the nodes its `v(a, b)` read, each from the pair at its
/// position.
struct Ports<'a> {
    celsius: f64,
    parameters: &'a BTreeMap<String, Binding>,
    nodes: &'a [(String, String)],
    port: &'a dyn Fn(&str) -> f64,
}

impl ExprScope for Ports<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        let bound = Bound {
            celsius: self.celsius,
            parameters: self.parameters,
        };
        self.parameters
            .get(name)
            .and_then(|binding| bound.value(binding))
    }

    fn voltage(&self, position: usize, _a: &str, _b: &str) -> Option<f64> {
        // By position, not by the name the expression wrote: a cell may
        // wire the wrapper's drain and source to ports of those names the
        // other way round, and both names are then in the list.
        let (a, b) = self.nodes.get(position)?;
        Some((self.port)(a) - (self.port)(b))
    }
}

/// A MOSFET terminal reached from a port of the instance through resistors
/// alone.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesResistance {
    /// The port of the instance the terminal is wired to.
    pub port: String,
    /// The resistors on the way, from the port to the MOSFET; empty when
    /// the port is wired to the terminal directly.
    pub resistors: Vec<SeriesResistor>,
}

impl SeriesResistance {
    /// The node a resistor next to the MOSFET reads the voltage at the
    /// MOSFET's terminal by: the drift resistor of sky130's 20 V devices
    /// reads the voltage between that node and a port. Its potential is
    /// known once the MOSFET's biases are solved, so [`Self::ohms_at`]
    /// asks `port` for it under this name, and a port cannot have the
    /// name, as it holds a space.
    pub const TERMINAL: &str = "mosfet terminal";

    /// The names of the resistors on the way, from the port to the MOSFET.
    pub fn names(&self) -> impl Iterator<Item = &str> + '_ {
        self.resistors.iter().map(|resistor| &*resistor.name)
    }

    /// Whether a resistor on the way reads the voltage between two ports of
    /// the instance: the sum then depends on their biases.
    pub fn reads_port_voltages(&self) -> bool {
        self.resistors.iter().any(|resistor| {
            matches!(
                &resistor.value,
                Resistance::Expression { nodes, .. } if !nodes.is_empty()
            )
        })
    }

    /// Whether a resistor on the way reads the voltage at the MOSFET's
    /// terminal the way ends at: the sum then depends on the biases the
    /// MOSFET is solved at, and the caller iterates.
    pub fn reads_terminal(&self) -> bool {
        self.resistors.iter().any(|resistor| {
            matches!(
                &resistor.value,
                Resistance::Expression { nodes, .. }
                    if nodes
                        .iter()
                        .any(|(a, b)| a == Self::TERMINAL || b == Self::TERMINAL)
            )
        })
    }

    /// The resistance on the way at `celsius`, in ohms. `port` gives the
    /// potential of each port of the instance, and of the MOSFET's terminal
    /// under [`Self::TERMINAL`], which a resistor that reads no node
    /// never asks for.
    pub fn ohms_at(&self, celsius: f64, port: &dyn Fn(&str) -> f64) -> Result<f64, Error> {
        let mut sum = 0.0;
        for resistor in &self.resistors {
            sum += resistor.value.ohms_at(celsius, port)?;
        }
        Ok(sum)
    }
}

/// An instance resolved to one model card and its parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedInstance {
    /// The device that was asked for.
    pub device: String,
    /// The subcircuits entered, outermost first; empty for an `M` line.
    pub path: Vec<String>,
    /// The subcircuit calls on the way, outermost first, by element name.
    pub calls: Vec<String>,
    /// For each call on `calls`, whether ngspice writes the MOSFET's
    /// type letter before the call's name. A call takes it when it enters
    /// a subcircuit defined directly inside the one it is written in,
    /// unless a later call enters a subcircuit defined in a scope that
    /// holds the first one's subcircuit two or more levels down: a call
    /// into a subcircuit defined further out takes the letter off the
    /// calls nested inside that scope, and a top-level subcircuit is
    /// defined in the library root, so it takes it off every call above
    /// it. `dev_n_scoped` of the mini fixtures defines `leaf` and calls
    /// it as `xcore`, and its MOSFET is `m.x1.m.xcore.m0`; through a
    /// wrapper over `dev_n` it is `m.x1.xcore.mdev_n`, and through a
    /// local subcircuit that calls a global one, `m.x1.xb.xg.m0`.
    /// Measured on ngspice-47 in `tests/instance_name_oracle.rs`.
    pub local_calls: Vec<bool>,
    /// The MOSFET's element name inside the library; empty for an `M`
    /// line.
    pub mos: String,
    /// The model family the MOSFET names.
    pub family: String,
    /// The model card selected.
    pub bin: String,
    /// Depth of the call that owns the selected model card, including the
    /// top-level call. Zero denotes a global card; `None` means its defining
    /// scope was not on the call path.
    pub model_scope: Option<usize>,
    /// `nmos` or `pmos`.
    pub kind: String,
    /// The card's `level`: 54 for BSIM4.
    pub level: Option<f64>,
    /// The channel length and width the MOSFET sees, in metres.
    pub l: f64,
    pub w: f64,
    /// The parameters on the MOSFET line, evaluated, with the dimensions
    /// scaled like `l` and `w`.
    pub instance_params: BTreeMap<String, f64>,
    /// The model card's parameters, evaluated.
    pub params: BTreeMap<String, f64>,
    /// A resolved value depends on a statistical function, whose nominal
    /// value it took. This includes draws bound through subcircuit or call
    /// parameters, as in gf180mcu's `fets_mm` wrappers. A mismatch term
    /// multiplied by zero leaves the values deterministic.
    pub statistical: bool,
    /// Elements met along the MOSFET's own wrapper branch, as
    /// `letter:name`, in the order met.
    pub wrapper: Vec<String>,
    /// For each of the MOSFET's terminals, in the order `d`, `g`, `s`, `b`:
    /// the port of the instance it is wired to through resistors alone,
    /// and those resistors. `None` for a shared series resistor, when the
    /// wrappers connect the terminal otherwise, and for an `M` line, which
    /// has no wrapper.
    pub series: [Option<SeriesResistance>; 4],
    /// Where the MOSFET line was written, or the card for an `M` line.
    pub location: Location,
}

impl ResolvedInstance {
    /// ngspice's name for the MOSFET when the top-level instance is
    /// called `top`: `m.x1.msky130...` inside a wrapper, `top` itself
    /// for an `M` line. A call into a subcircuit defined inside the
    /// subcircuit it is written in is written `m.<call>`
    /// ([`Self::local_calls`]): `m.x1.m.xcore.m0` in `dev_n_scoped`.
    pub fn ngspice_name(&self, top: &str) -> String {
        if self.calls.is_empty() && self.mos.is_empty() {
            return top.to_owned();
        }
        // The device's type letter: `m`, or `n` for a compiled model.
        let letter = self.mos.chars().next().unwrap_or('m');
        let mut name = format!("{letter}.{top}");
        for (index, call) in self.calls.iter().enumerate() {
            if self.local_calls.get(index) == Some(&true) {
                name.push('.');
                name.push(letter);
            }
            name.push('.');
            name.push_str(call);
        }
        name.push('.');
        name.push_str(&self.mos);
        name
    }

    /// The selected model's expanded name. ngspice prefixes a local card
    /// with the instance path of the scope declaring it and a colon.
    pub fn ngspice_model_name(&self, top: &str) -> Option<String> {
        let depth = self.model_scope?;
        if depth == 0 {
            return Some(self.bin.clone());
        }
        let mut name = top.to_owned();
        for call in self.calls.get(..depth - 1)? {
            name.push('.');
            name.push_str(call);
        }
        name.push(':');
        name.push_str(&self.bin);
        Some(name)
    }

    pub fn param(&self, name: &str) -> Option<f64> {
        self.params.get(name).copied()
    }

    pub fn instance_param(&self, name: &str) -> Option<f64> {
        self.instance_params.get(name).copied()
    }
}

pub(crate) fn resolve(lib: &Library, instance: &Instance) -> Result<ResolvedInstance, Error> {
    resolve_instances(lib, instance, true, &[])?
        .0
        .into_iter()
        .next()
        .ok_or_else(|| Error::new(format!("subcircuit `{}` holds no MOSFET", instance.name)))
}

pub(crate) fn resolve_each(
    lib: &Library,
    instance: &Instance,
    open_diodes: &[(ScopeId, &str)],
) -> Result<Vec<ResolvedInstance>, Error> {
    Ok(resolve_instances(lib, instance, false, open_diodes)?.0)
}

/// As [`resolve_each`], with the names of the instance's parameters that
/// were read: by the `.if` conditions evaluated on the way, and by the
/// lines, cards and bin bounds of the MOSFETs found, through the arguments
/// and defaults that carry a parameter to them.
pub(crate) fn resolve_reads(
    lib: &Library,
    instance: &Instance,
) -> Result<(Vec<ResolvedInstance>, BTreeSet<Box<str>>), Error> {
    resolve_instances(lib, instance, false, &[])
}

fn resolve_instances(
    lib: &Library,
    instance: &Instance,
    first_only: bool,
    open_diodes: &[(ScopeId, &str)],
) -> Result<(Vec<ResolvedInstance>, Inputs), Error> {
    let name = instance.name.to_ascii_lowercase();
    let passed = instance.passed();
    let mut read = Inputs::new();
    let nowhere = Location::default();
    let wants_subckt = matches!(instance.kind, ResolveKind::Auto | ResolveKind::Subckt);
    let wants_mos = matches!(instance.kind, ResolveKind::Auto | ResolveKind::Mos);
    let subckt = wants_subckt
        .then(|| lib.find_subckt(ScopeId::ROOT, &name))
        .flatten();
    let family = wants_mos
        .then(|| lib.find_family(ScopeId::ROOT, &name))
        .flatten();
    let mut found = match (subckt, family) {
        (Some(id), _) => {
            let takers = multiplier_takers(lib, id);
            let mut walk = Walk {
                lib,
                first_only,
                open_diodes,
                scopes: vec![(ScopeId::ROOT, Bindings::new(lib))],
                calls: Vec::new(),
                wrapper: Vec::new(),
                multiplier: None,
                dropped: None,
                takers: &takers,
                multiplier_inputs: Inputs::new(),
                dropped_inputs: Inputs::new(),
                read: Inputs::new(),
                drawn: Cell::new(false),
            };
            let found = walk.subckt(id, &passed)?;
            if found.is_empty() {
                return Err(Error::new(format!("subcircuit `{name}` holds no MOSFET")));
            }
            read = walk.read;
            let drawn = walk.drawn.get();
            found
                .into_iter()
                .map(|mut found| {
                    found.instance.statistical |= drawn;
                    found.instance.series = found.paths.map(|path| path.map(|p| p.series));
                    found.instance
                })
                .collect()
        }
        (None, Some((_, family))) => {
            let bindings = Bindings::new(lib);
            let line: Vec<Param> = passed
                .iter()
                .map(|p| Param {
                    name: p.name.clone(),
                    value: ParamValue::Num(p.value.0),
                    location: nowhere.clone(),
                })
                .collect();
            vec![mos(
                lib,
                ScopeId::ROOT,
                family,
                MosLine {
                    params: &line,
                    location: None,
                    who: "the MOSFET line",
                    multiplier: None,
                    sizes_literal: true,
                    compiled: false,
                },
                &bindings,
                &bindings,
            )?]
        }
        (None, None) => {
            return Err(Error::new(format!(
                "`{}` is neither a subcircuit nor a model family in this library",
                instance.name
            )))
        }
    };
    for resolved in &mut found {
        resolved.device = name.clone();
    }
    Ok((found, read))
}

/// A parameter bound for a subcircuit call: its value, and whether it was
/// a bare number on the call's line, which ngspice's HSPICE mode treats
/// differently from an expression when it picks a bin.
#[derive(Clone)]
pub(crate) struct Passed {
    pub(crate) name: Box<str>,
    pub(crate) value: Resolved,
    literal: bool,
    inputs: Inputs,
}

/// Wiring to the current scope's port. Sharing a port is harmless as long
/// as its voltage is imposed. If an enclosing call feeds that port through
/// a resistor, its drop also depends on the other connections at the port,
/// and a resistor below that reads the port's voltage loses it.
struct PortPath {
    series: SeriesResistance,
    shared: bool,
}

struct WalkedMosfet {
    instance: ResolvedInstance,
    paths: [Option<PortPath>; 4],
}

/// The subcircuits walked through to the MOSFETs.
struct Walk<'a> {
    lib: &'a Library,
    first_only: bool,
    open_diodes: &'a [(ScopeId, &'a str)],
    /// Active calls and their bindings, starting with the library root.
    /// A model uses the bindings of the call that declares its family.
    scopes: Vec<(ScopeId, Bindings<'a>)>,
    calls: Vec<Box<str>>,
    wrapper: Vec<Box<str>>,
    /// The multiplier the call into the current subcircuit carries, the
    /// ones above it combined according to [`combine`]. A subcircuit
    /// that declares `m` binds this value as its parameter.
    multiplier: Option<Resolved>,
    /// The multiplier of the call above that the call into the current
    /// subcircuit does not take. ngspice passes it in as a parameter `m`.
    dropped: Option<Resolved>,
    /// The subcircuits that a call below the instance gives a multiplier
    /// ([`multiplier_takers`]).
    takers: &'a HashSet<ScopeId>,
    /// What `multiplier` and `dropped` depend on.
    multiplier_inputs: Inputs,
    dropped_inputs: Inputs,
    /// The instance's parameters read so far ([`resolve_reads`]).
    read: Inputs,
    /// Some `.if` condition evaluated so far reads a statistical draw, so
    /// the elements selected may differ from one draw to the next.
    drawn: Cell<bool>,
}

impl<'a> Walk<'a> {
    fn bindings(&self) -> &Bindings<'a> {
        &self
            .scopes
            .last()
            .expect("the library root is always active")
            .1
    }

    /// Resolves a subcircuit call with `passed` bound over its defaults:
    /// the first MOSFET or every MOSFET below it, in the order the
    /// subcircuits write them.
    fn subckt(&mut self, id: ScopeId, passed: &[Passed]) -> Result<Vec<WalkedMosfet>, Error> {
        let lib = self.lib;
        let scope = lib.scope(id);
        if self.scopes.len() > MAX_DEPTH {
            return Err(Error::new(format!(
                "subcircuit calls nest more than {MAX_DEPTH} deep at `{}`",
                scope.name
            )));
        }
        let declares_m = declares(scope, "m");
        let passed_m = passed.iter().find(|p| &*p.name == "m").cloned();
        let (call_m, passed) = split_multiplier(passed, declares_m);
        let outer = self.multiplier;
        let outer_inputs = self.multiplier_inputs.clone();
        if let Some(m) = call_m {
            // In ngspice's default mode the outer multiplier alone counts.
            if outer.is_none() {
                self.multiplier_inputs.clear();
            }
            if outer.is_none() || lib.bin_rule() == BinRule::Hspice {
                if let Some(own) = passed_m {
                    self.multiplier_inputs.extend(own.inputs);
                }
            }
            self.multiplier = Some(match outer {
                Some(outer) => combine(lib.bin_rule(), outer, m),
                None => m,
            });
        } else if let Some(m) = outer.filter(|_| !declares_m && !self.takers.contains(&id)) {
            // A call without `m` takes the multiplier above it only into a
            // subcircuit that some call gives a multiplier. Into any other,
            // ngspice passes the multiplier in as a parameter `m`.
            self.multiplier = None;
            self.dropped = Some(m);
            self.dropped_inputs = std::mem::take(&mut self.multiplier_inputs);
        }
        let wrapper_len = self.wrapper.len();
        let found = self.subckt_body(id, &passed);
        self.wrapper.truncate(wrapper_len);
        self.multiplier = outer;
        self.multiplier_inputs = outer_inputs;
        self.dropped = None;
        found
    }

    fn subckt_body(&mut self, id: ScopeId, passed: &[Passed]) -> Result<Vec<WalkedMosfet>, Error> {
        let lib = self.lib;
        let scope = lib.scope(id);
        let header = || scope.location.clone();
        for given in passed {
            let name = &given.name;
            if !scope.params.iter().any(|p| *p.name == **name) {
                let declared: Vec<&str> = scope.params.iter().map(|p| &*p.name).collect();
                let declared = if declared.is_empty() {
                    "none".to_owned()
                } else {
                    declared.join(", ")
                };
                return Err(Error::new(format!(
                    "`{name}` is not a parameter of subcircuit `{}`; it declares {declared}",
                    scope.name
                ))
                .at(header()));
            }
        }
        if let Some(location) = &scope.conditional_definition {
            return Err(Error::new(format!(
                "subcircuit `{}` defines a parameter, model or subcircuit inside `.if`, which is not supported",
                scope.name
            ))
            .at(location.clone()));
        }
        let multiplier = declares(scope, "m")
            .then(|| self.multiplier.take())
            .flatten()
            .map(|m| (m, self.multiplier_inputs.clone()));
        let mut bindings = self.bindings().enter(scope, passed, multiplier)?;
        // The multiplier a call without `m` does not take is a parameter
        // `m` in the subcircuit it lands in.
        if let Some(m) = self.dropped.take() {
            bindings.bind("m", m, None, std::mem::take(&mut self.dropped_inputs));
        }
        // A call without `m` cannot pass this subcircuit's multiplier on
        // to one that declares no parameter: ngspice refuses the deck,
        // wherever in the subcircuit the call is written.
        if let Some((m, _)) = self.multiplier {
            for element in scope
                .elements
                .iter()
                .filter(|e| e.kind() == 'x' && !carries(e, "m"))
            {
                let Some(callee) = element
                    .target
                    .as_deref()
                    .and_then(|target| lib.find_subckt(id, target))
                else {
                    continue;
                };
                let callee_scope = lib.scope(callee);
                if !self.takers.contains(&callee) && callee_scope.params.is_empty() {
                    return Err(Error::new(format!(
                        "call `{}` would pass m = {m} into `{}` as a parameter, since no call gives `{}` a multiplier, but it declares none: Mismatch: 0 formal but 1 actual params",
                        element.name, callee_scope.name, callee_scope.name
                    ))
                    .at(element.location.clone()));
                }
            }
        }
        self.scopes.push((id, bindings));
        let mut found = Vec::new();
        for element in &scope.elements {
            let mut read = Inputs::new();
            let taken = active(element, self.bindings(), &mut read, &self.drawn)?;
            self.read.extend(read);
            if !taken {
                continue;
            }
            match element.kind() {
                kind @ ('m' | 'n') if kind == 'm' || lib.is_psp(id, element) => {
                    let mosfet = self.mosfet(id, element, passed)?;
                    let read = self.mosfet_reads(element, &mosfet.instance);
                    self.read.extend(read);
                    found.push(mosfet);
                }
                'x' => found.extend(self.call(id, element)?),
                'n' if lib.is_undefined_model(id, element) => {
                    return Err(Error::new(format!(
                        "`{}`: unable to find definition of model `{}`",
                        element.name,
                        element.target.as_deref().unwrap_or_default()
                    ))
                    .at(element.location.clone()))
                }
                _ => self
                    .wrapper
                    .push(format!("{}:{}", element.kind(), element.name).into()),
            }
            if self.first_only && !found.is_empty() {
                break;
            }
        }
        self.scopes.pop();
        Ok(found)
    }

    /// A call to a subcircuit that is a series link: one resistor between
    /// two of its ports, and nothing but diodes and capacitors, each on a
    /// port away from the MOSFET's side, beside it. gf180mcu's `_dss`
    /// FETs reach their MOSFET through `nplus_u_m1`, `pplus_u_m1`,
    /// `nplus_u_m2` and `pplus_u_m2`, whose resistor reads the circuit
    /// temperature, the call's arguments and the voltage across itself,
    /// and whose junction diode sits on the port. The way reaches the
    /// call `element` at node `side` of its line, the MOSFET's terminal
    /// `terminal` when it started there. The resistor is the step returned,
    /// with the position of the call's node at the resistor's other port,
    /// where the way continues. `None` when the callee is no such link or
    /// the call carries a multiplier.
    fn through_link(
        &'a self,
        id: ScopeId,
        element: &'a Element,
        side: usize,
        bindings: &Bindings<'a>,
        terminal: Option<&str>,
    ) -> Result<Option<(SeriesResistor, usize, bool)>, Error> {
        let Some(callee) = element
            .target
            .as_deref()
            .and_then(|target| self.lib.find_subckt(id, target))
        else {
            return Ok(None);
        };
        let scope = self.lib.scope(callee);
        // A conditional body is not followed as a link.
        if scope.elements.iter().any(|e| !e.guard.is_empty())
            || element.nodes.len() != scope.ports.len()
            || carries(element, "m")
        {
            return Ok(None);
        }
        let port = |node: &str| {
            scope
                .ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(node))
        };
        let mut resistors = scope.elements.iter().filter(|e| e.kind() == 'r');
        let Some(resistor) = resistors.next() else {
            return Ok(None);
        };
        if resistors.next().is_some() || resistor.nodes.len() != 2 {
            return Ok(None);
        }
        // A resistor end that names a global node joins the circuit's
        // node, not the call's.
        if resistor.nodes.iter().any(|n| self.lib.is_global_node(n)) {
            return Ok(None);
        }
        let (Some(a), Some(b)) = (port(&resistor.nodes[0]), port(&resistor.nodes[1])) else {
            return Ok(None);
        };
        // The MOSFET's side of the resistor is `side`; `far` leads on.
        let far = match (a == side, b == side) {
            (true, false) => b,
            (false, true) => a,
            _ => return Ok(None),
        };
        // Two ports of the callee can be wired to one node of the call, so
        // the sides are compared by the nodes the call connects.
        let actual = |p: usize| element.nodes[p].as_ref();
        if actual(side).eq_ignore_ascii_case(actual(far)) {
            return Ok(None);
        }
        let mut loaded = false;
        for branch in &scope.elements {
            if std::ptr::eq(branch, resistor) || self.is_open_diode(callee, branch) {
                continue;
            }
            if !matches!(branch.kind(), 'c' | 'd') {
                return Ok(None);
            }
            for node in &branch.nodes {
                let Some(p) = port(node) else {
                    return Ok(None);
                };
                if actual(p).eq_ignore_ascii_case(actual(side)) {
                    return Ok(None);
                }
                // A diode on the far node draws current through any
                // resistor that continues from that node.
                loaded |= branch.kind() == 'd' && actual(p).eq_ignore_ascii_case(actual(far));
            }
        }
        let passed = element
            .params
            .iter()
            .map(|param| {
                Ok(Passed {
                    name: param.name.clone(),
                    value: bindings.eval_pair(&param.value, &param.location)?,
                    literal: matches!(param.value, ParamValue::Num(_)),
                    inputs: Inputs::new(),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        // The rules of `Walk::subckt` for a call without `m`: a callee that
        // declares `m` takes the multiplier above as that parameter and
        // multiplies no device; one that some call gives a multiplier keeps
        // it on its devices; into any other it goes in as a parameter `m`.
        let declared_m = declares(scope, "m");
        let taker = self.takers.contains(&callee);
        let mut inner = bindings.enter(
            scope,
            &passed,
            self.multiplier
                .filter(|_| declared_m)
                .map(|m| (m, Inputs::new())),
        )?;
        let mut call_m = None;
        if !declared_m {
            if taker {
                call_m = self.multiplier.map(|(nominal, _)| nominal);
            } else if let Some(m) = self.multiplier {
                inner.bind("m", m, None, Inputs::new());
            }
        }
        let terminal = terminal.map(|_| scope.ports[side].as_ref());
        let Some(value) = resistance(resistor, callee, &inner, terminal, call_m)? else {
            return Ok(None);
        };
        let value = match value {
            Resistance::Expression {
                expression,
                parameters,
                nodes,
                multiplier,
            } => {
                // The resistor reads the voltage between nodes of its own
                // scope, which are ports of the callee: the call's nodes
                // in the scope of the way, the MOSFET's terminal among them.
                let at_port = |name: &str| -> Option<String> {
                    if name == SeriesResistance::TERMINAL {
                        return Some(name.to_owned());
                    }
                    let node = &element.nodes[port(name)?];
                    if self.lib.is_global_node(node) {
                        return None;
                    }
                    // The caller's own spelling of the port.
                    self.lib
                        .scope(id)
                        .ports
                        .iter()
                        .find(|p| p.eq_ignore_ascii_case(node))
                        .map(|p| p.to_string())
                };
                let mut mapped = Vec::with_capacity(nodes.len());
                for (a, b) in &nodes {
                    let (Some(a), Some(b)) = (at_port(a), at_port(b)) else {
                        return Ok(None);
                    };
                    mapped.push((a, b));
                }
                Resistance::Expression {
                    expression,
                    parameters,
                    nodes: mapped,
                    multiplier,
                }
            }
            fixed => fixed,
        };
        Ok(Some((
            SeriesResistor {
                name: format!("{}.{}", element.name, resistor.name),
                value,
            },
            far,
            loaded,
        )))
    }

    /// A passive branch needs no parameter evaluation. An M line or an
    /// unknown call target needs the normal walk, which can report the
    /// failing element at its source location.
    fn is_mos_free(&self, id: ScopeId, depth: usize) -> bool {
        if depth >= MAX_DEPTH {
            return false;
        }
        let scope = self.lib.scope(id);
        scope.elements.iter().all(|element| match element.kind() {
            'm' => false,
            // One whose model is missing is walked, to be reported.
            'n' => !self.lib.is_psp(id, element) && !self.lib.is_undefined_model(id, element),
            'x' => element
                .target
                .as_deref()
                .and_then(|target| self.lib.find_subckt(id, target))
                .is_some_and(|child| self.is_mos_free(child, depth + 1)),
            _ => true,
        })
    }

    /// Follows one subcircuit call: the MOSFETs the callee holds, each with
    /// its terminals followed on to the ports of this scope; empty when the
    /// callee holds none.
    fn call(&mut self, id: ScopeId, element: &Element) -> Result<Vec<WalkedMosfet>, Error> {
        let Some(target) = element.target.as_deref() else {
            return Err(
                Error::new(format!("call `{}` names no subcircuit", element.name))
                    .at(element.location.clone()),
            );
        };
        let Some(callee) = self.lib.find_subckt(id, target) else {
            return Err(Error::new(format!(
                "call `{}` names subcircuit `{target}`, which is not defined",
                element.name
            ))
            .at(element.location.clone()));
        };
        let ports = self.lib.scope(callee).ports.len();
        if element.nodes.len() != ports {
            return Err(Error::new(format!(
                "call `{}` passes {} nodes, but `{target}` has {ports} ports",
                element.name,
                element.nodes.len()
            ))
            .at(element.location.clone()));
        }
        let skip = if self.first_only {
            self.lib.mos_below(callee, &mut Vec::new()).is_none()
        } else {
            self.is_mos_free(callee, self.scopes.len() - 1)
        };
        if skip {
            self.wrapper.push(format!("x:{}", element.name).into());
            return Ok(Vec::new());
        }
        let mut passed = Vec::with_capacity(element.params.len());
        for param in &element.params {
            passed.push(Passed {
                name: param.name.clone(),
                value: self.bindings().eval_pair(&param.value, &param.location)?,
                literal: matches!(param.value, ParamValue::Num(_)),
                inputs: self.bindings().inputs_of(&param.value),
            });
        }
        self.calls.push(element.name.clone());
        let nested = self.subckt(callee, &passed).and_then(|nested| {
            nested
                .into_iter()
                .map(|out| self.through(id, callee, element, out, self.bindings()))
                .collect()
        });
        self.calls.pop();
        nested
    }

    /// A resolution of `callee`, met through its call `element` in scope
    /// `id`: each terminal's path to a port continues through the linear
    /// resistors between the call's nodes and the ports of `id`.
    fn through(
        &'a self,
        id: ScopeId,
        callee: ScopeId,
        element: &'a Element,
        mut out: WalkedMosfet,
        bindings: &Bindings<'a>,
    ) -> Result<WalkedMosfet, Error> {
        let ports = &self.lib.scope(callee).ports;
        for terminal in &mut out.paths {
            let Some(path) = terminal else { continue };
            let Some(position) = ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(&path.series.port))
            else {
                *terminal = None;
                continue;
            };
            match self.to_port(id, &element.nodes[position], element, bindings, false)? {
                Some(outer) if !path.shared || outer.series.resistors.is_empty() => {
                    let met_here = outer.series.resistors.len();
                    path.series.port = outer.series.port;
                    path.series.resistors.splice(0..0, outer.series.resistors);
                    path.shared |= outer.shared;
                    let below = &mut path.series.resistors[met_here..];
                    if !self.carry_ports_up(id, callee, element, below, bindings)? {
                        *terminal = None;
                    }
                }
                _ => *terminal = None,
            }
        }
        Ok(out)
    }

    /// Carries the ports the resistors below a call read voltages between
    /// on to scope `id`, the scope of the call `element` to `callee`: a
    /// port of the callee wired straight to a port of `id` takes that
    /// port's name. Behind a resistor, or at an internal node, its voltage
    /// is not a port's, and the terminal has no path (false).
    fn carry_ports_up(
        &'a self,
        id: ScopeId,
        callee: ScopeId,
        element: &'a Element,
        resistors: &mut [SeriesResistor],
        bindings: &Bindings<'a>,
    ) -> Result<bool, Error> {
        let ports = &self.lib.scope(callee).ports;
        for resistor in resistors {
            let Resistance::Expression { nodes, .. } = &mut resistor.value else {
                continue;
            };
            for node in nodes {
                for name in [&mut node.0, &mut node.1] {
                    if let Some(position) = ports.iter().position(|p| p.eq_ignore_ascii_case(name))
                    {
                        match self.to_port(
                            id,
                            &element.nodes[position],
                            element,
                            bindings,
                            false,
                        )? {
                            Some(outer) if outer.series.resistors.is_empty() => {
                                *name = outer.series.port;
                            }
                            _ => return Ok(false),
                        }
                    }
                }
            }
        }
        Ok(true)
    }

    fn is_open_diode(&self, id: ScopeId, element: &Element) -> bool {
        element.kind() == 'd'
            && self
                .open_diodes
                .iter()
                .any(|&(owner, diode)| owner == id && element.name.eq_ignore_ascii_case(diode))
    }

    /// Follows a terminal of `start` to a port through resistors. All
    /// paths stop at a port, even if other branches share that port. At an
    /// internal node, exactly one resistor must continue the chain.
    /// Capacitors carry no direct current. Diodes count as branches unless
    /// the caller explicitly treats that particular diode as open.
    /// With `at_terminal`, `start`
    /// is the MOSFET and `node` one of its terminals: the resistor on that
    /// terminal may read the voltage there ([`SeriesResistance::TERMINAL`]).
    fn to_port(
        &'a self,
        id: ScopeId,
        node: &'a str,
        start: &'a Element,
        bindings: &Bindings<'a>,
        at_terminal: bool,
    ) -> Result<Option<PortPath>, Error> {
        let scope = self.lib.scope(id);
        let mut elements = Vec::with_capacity(scope.elements.len());
        for element in &scope.elements {
            if active(element, bindings, &mut Inputs::new(), &self.drawn)? {
                elements.push(element);
            }
        }
        let mut resistors: Vec<SeriesResistor> = Vec::new();
        let mut current = node;
        let mut from = start;
        // A diode of the last link sits on `current`.
        let mut loaded = false;
        loop {
            // Global nodes may have connections outside this scope, so
            // their resistors cannot be attributed to this MOSFET alone.
            if self.lib.is_global_node(current) {
                return Ok(None);
            }
            let multiple_terminals = from
                .nodes
                .iter()
                .filter(|n| n.eq_ignore_ascii_case(current))
                .count()
                > 1;
            let mut neighbors = elements.iter().copied().filter_map(|element| {
                if std::ptr::eq(element, from)
                    || element.kind() == 'c'
                    || self.is_open_diode(id, element)
                {
                    return None;
                }
                let side = element
                    .nodes
                    .iter()
                    .position(|n| n.eq_ignore_ascii_case(current))?;
                Some((element, side))
            });
            let next = neighbors.next();
            if let Some(declared) = scope.ports.iter().find(|p| p.eq_ignore_ascii_case(current)) {
                resistors.reverse();
                return Ok(Some(PortPath {
                    series: SeriesResistance {
                        port: declared.to_string(),
                        resistors,
                    },
                    shared: multiple_terminals || next.is_some() || loaded,
                }));
            }
            let Some((resistor, side)) = next else {
                return Ok(None);
            };
            // A loaded internal node passes the diode's current on.
            if loaded || multiple_terminals || neighbors.next().is_some() {
                return Ok(None);
            }
            let terminal = (at_terminal && resistors.is_empty()).then_some(current);
            let call_m = self.multiplier.map(|(nominal, _)| nominal);
            let (step, far, link_loaded) = match resistor.kind() {
                'r' if resistor.nodes.len() == 2 => {
                    let Some(value) = resistance(resistor, id, bindings, terminal, call_m)? else {
                        return Ok(None);
                    };
                    (
                        SeriesResistor {
                            name: resistor.name.to_string(),
                            value,
                        },
                        1 - side,
                        false,
                    )
                }
                'x' => {
                    let Some(link) = self.through_link(id, resistor, side, bindings, terminal)?
                    else {
                        return Ok(None);
                    };
                    link
                }
                _ => return Ok(None),
            };
            loaded = link_loaded;
            resistors.push(step);
            if resistors.len() > scope.elements.len() {
                return Ok(None);
            }
            current = &resistor.nodes[far];
            from = resistor;
        }
    }

    /// The instance's parameters that the MOSFET just resolved from
    /// `element` reads: through its line, the multiplier of the calls
    /// around it, its card and the bounds of the bins it was picked from.
    fn mosfet_reads(&self, element: &Element, mosfet: &ResolvedInstance) -> Inputs {
        let bindings = self.bindings();
        let mut read = Inputs::new();
        let compiled = element.kind() == 'n';
        let multiplied = self.multiplier.is_some() && !compiled;
        let last_m = element
            .params
            .iter()
            .rposition(|p| is_multiplier(&p.name, compiled));
        for (at, param) in element.params.iter().enumerate() {
            if is_multiplier(&param.name, compiled) && Some(at) != last_m {
                continue;
            }
            // The line's own `m` gives way to the calls' in the default mode.
            if &*param.name == "m" && multiplied && self.lib.bin_rule() == BinRule::Ngspice {
                continue;
            }
            read.extend(bindings.inputs_of(&param.value));
        }
        if multiplied {
            read.extend(self.multiplier_inputs.iter().cloned());
        }
        let Some((owner, model_bindings)) = mosfet.model_scope.and_then(|at| self.scopes.get(at))
        else {
            return read;
        };
        let scope = self.lib.scope(*owner);
        for param in &scope.models[mosfet.bin.as_str()].params {
            read.extend(model_bindings.inputs_of(&param.value));
        }
        if let Some(family) = scope.families.get(mosfet.family.as_str()) {
            for card in family.bins.iter().map(|name| &scope.models[name]) {
                for bound in ["lmin", "lmax", "wmin", "wmax"] {
                    if let Some(value) = card.param(bound) {
                        read.extend(model_bindings.inputs_of(value));
                    }
                }
            }
        }
        read
    }

    fn mosfet(
        &'a self,
        id: ScopeId,
        element: &'a Element,
        passed: &[Passed],
    ) -> Result<WalkedMosfet, Error> {
        let bindings = self.bindings();
        let Some(target) = element.target.as_deref() else {
            return Err(
                Error::new(format!("MOSFET `{}` names no model", element.name))
                    .at(element.location.clone()),
            );
        };
        let (owner, family) = self.lib.find_family(id, target).ok_or_else(|| {
            Error::new(format!("`{target}` is not a model family in this library"))
                .at(element.location.clone())
        })?;
        if element.kind() == 'm' && self.lib.is_psp_model(id, target) {
            return Err(Error::new(format!(
                "`{}` puts an `M` line on a PSP card, an incorrect model type: a compiled model takes an `N` line",
                element.name
            ))
            .at(element.location.clone()));
        }
        let model_scope = self
            .scopes
            .iter()
            .rposition(|(id, _)| *id == owner)
            .expect("the declaring scope of a visible model is active");
        let mut out = mos(
            self.lib,
            owner,
            family,
            MosLine {
                params: &element.params,
                location: Some(element.location.clone()),
                who: &element.name,
                multiplier: self.multiplier,
                sizes_literal: sizes_are_literal(element, passed),
                compiled: element.kind() == 'n',
            },
            bindings,
            &self.scopes[model_scope].1,
        )?;
        out.path = self.scopes[1..]
            .iter()
            .map(|(id, _)| self.lib.scope(*id).name.to_string())
            .collect();
        out.calls = self.calls.iter().map(|s| s.to_string()).collect();
        out.local_calls = local_calls(self.lib, &self.scopes);
        out.mos = element.name.to_string();
        out.model_scope = Some(model_scope);
        out.wrapper = self.wrapper.iter().map(|s| s.to_string()).collect();
        let mut paths = [None, None, None, None];
        if element.nodes.len() == paths.len() {
            for (terminal, node) in paths.iter_mut().zip(&element.nodes) {
                *terminal = self.to_port(id, node, element, bindings, true)?;
            }
        }
        Ok(WalkedMosfet {
            instance: out,
            paths,
        })
    }
}

/// Whether the `.if` blocks around an element read it for this call: a
/// condition is true when it is not zero.
fn active(
    element: &Element,
    bindings: &Bindings<'_>,
    read: &mut Inputs,
    drawn: &Cell<bool>,
) -> Result<bool, Error> {
    let mut holds = |condition: &crate::ast::Condition| -> Result<bool, Error> {
        read.extend(bindings.inputs_of_condition(&condition.text));
        let value = Expr::parse(&condition.text)
            .and_then(|e| e.eval_pair_expanding(bindings))
            .map_err(|e| {
                Error::new(format!("{} (`.if {}`)", e.message(), condition.text))
                    .at(condition.location.clone())
            })?;
        // A draw shifted by one may stay on the same side of a threshold
        // that another value of it crosses, so any draw read counts.
        drawn.set(drawn.get() || value.1.is_some());
        Ok(value.0 != 0.0)
    };
    for Arm { earlier, when } in &element.guard {
        for condition in earlier {
            if holds(condition)? {
                return Ok(false);
            }
        }
        if let Some(condition) = when {
            if !holds(condition)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// The value of a resistor line with its effective multiplier divided out: the
/// word after its two nodes, or its `r` parameter, beside at most a
/// multiplier `m` and temperature coefficients `tc1` and `tc2`. `None` for
/// a line that carries anything else, such as a model. A resistor can
/// read local ports and, when it sits on the MOSFET, the terminal
/// `terminal`. Global voltages come from the circuit even when a
/// formal port has the same name.
fn resistance(
    element: &Element,
    id: ScopeId,
    bindings: &Bindings<'_>,
    terminal: Option<&str>,
    call_m: Option<f64>,
) -> Result<Option<Resistance>, Error> {
    let scope = bindings.lib.scope(id);
    let (value, rest) = match (element.target.as_deref(), element.params.as_slice()) {
        (Some(word), rest) => {
            // A bare model name denotes a modeled resistor. A parameter
            // declared in this subcircuit or at the root takes precedence.
            // Braced and quoted values are always expressions.
            let name = word.to_ascii_lowercase();
            if bindings
                .lib
                .chain(id)
                .any(|owner| bindings.lib.scope(owner).models.contains_key(name.as_str()))
                && !declares(scope, &name)
                && bindings.lib.globals().definition(&name).is_none()
            {
                return Ok(None);
            }
            (ParamValue::from_text(word), rest)
        }
        (None, [param, rest @ ..]) if &*param.name == "r" => (param.value.clone(), rest),
        _ => return Ok(None),
    };
    let mut coefficients = [0.0; 2];
    let mut line_m = None;
    for param in rest {
        let Value { number, .. } = bindings.eval(&param.value, &param.location)?;
        match &*param.name {
            "tc1" => coefficients[0] = number,
            "tc2" => coefficients[1] = number,
            "m" => line_m = Some(number),
            _ => return Ok(None),
        }
    }
    // Measured in tests/multiplier_oracle.rs: default-mode ngspice gives
    // a behavioural resistor's explicit m precedence over the call's m.
    // On a fixed resistor the call wins. HSPICE mode multiplies both.
    let multiplier = |behavioural: bool| {
        let m = match bindings.lib.bin_rule() {
            BinRule::Ngspice if behavioural => line_m.or(call_m).unwrap_or(1.0),
            BinRule::Ngspice => call_m.or(line_m).unwrap_or(1.0),
            BinRule::Hspice => call_m.unwrap_or(1.0) * line_m.unwrap_or(1.0),
        };
        (m.is_finite() && m > 0.0).then_some(m)
    };
    let [tc1, tc2] = coefficients;
    let fixed = |ohms, behavioural| {
        Some(Resistance::Fixed {
            ohms: ohms / multiplier(behavioural)?,
            tc1,
            tc2,
        })
    };
    let expression = match &value {
        ParamValue::Num(number) => return Ok(fixed(*number, false)),
        ParamValue::Expr(text) => Expr::parse(text).map_err(|e| {
            Error::new(format!("{}` `{text}`", e.message())).at(element.location.clone())
        })?,
    };
    let nodes = expression.node_voltages();
    let parameters = bindings.parameters(
        &expression,
        &element.location,
        &bindings.locals,
        Expr::parameters,
    )?;
    if nodes.is_empty() && !follows_temperature(&expression, &parameters) {
        // Time and frequency are zero at DC, but ngspice still applies the
        // behavioural multiplier. Evaluate those built-ins in the resistor's
        // scope even if a wrapper declares a parameter with the same name.
        let behavioural = expression.reads_time_or_hertz();
        let bound = Bound {
            celsius: bindings.celsius,
            parameters: &parameters,
        };
        let scope: &dyn ExprScope = if behavioural { &bound } else { bindings };
        let (ohms, _) =
            value.eval_pair_at(scope, &element.location, bindings.celsius, bindings.limit)?;
        return Ok(fixed(ohms, behavioural));
    }
    // A resistor whose expression reads the temperature or the voltage
    // between nodes: its value is taken once they are known.
    let Some(multiplier) = multiplier(true) else {
        return Ok(None);
    };
    if coefficients != [0.0; 2] {
        return Ok(None);
    }
    let port = |node: &str| {
        if bindings.lib.is_global_node(node) {
            return None;
        }
        if terminal.is_some_and(|terminal| terminal.eq_ignore_ascii_case(node)) {
            return Some(SeriesResistance::TERMINAL.to_owned());
        }
        scope
            .ports
            .iter()
            .find(|p| p.eq_ignore_ascii_case(node))
            .map(|p| p.to_string())
    };
    let mut mapped = Vec::with_capacity(nodes.len());
    for (a, b) in nodes {
        let (Some(a), Some(b)) = (port(a), port(b)) else {
            return Ok(None);
        };
        mapped.push((a, b));
    }
    Ok(Some(Resistance::Expression {
        expression,
        parameters,
        nodes: mapped,
        multiplier,
    }))
}

fn follows_temperature(expression: &Expr, parameters: &BTreeMap<String, Binding>) -> bool {
    expression.reads_temper()
        || parameters
            .values()
            .any(|binding| matches!(binding, Binding::Temperature { .. }))
}

/// Each default was evaluated before the next local parameter came into
/// scope. Call arguments and inherited multipliers already have their value.
#[derive(Clone)]
struct LocalParameter<'a> {
    name: &'a str,
    value: Resolved,
    definition: Option<&'a Param>,
    inputs: Inputs,
}

#[derive(Clone)]
pub(crate) struct Bindings<'a> {
    lib: &'a Library,
    celsius: f64,
    limit: ThreeArgLimit,
    reject_temper_in_definitions: bool,
    locals: Vec<LocalParameter<'a>>,
    /// Index of the latest binding for ordinary numerical lookups.
    by_name: BTreeMap<&'a str, usize>,
    /// Declarations of the scope being entered not yet evaluated: other
    /// declarations cannot read their names until they are.
    pending: BTreeSet<&'a str>,
    /// The declaration being evaluated, which may still read an outer
    /// binding of its own name.
    current: Option<&'a str>,
    /// Some binding depends on a parameter of the instance.
    tracks: bool,
}

impl<'a> Bindings<'a> {
    pub(crate) fn new(lib: &'a Library) -> Self {
        Self {
            lib,
            celsius: NOMINAL_TEMPERATURE,
            limit: ThreeArgLimit::Clamp,
            reject_temper_in_definitions: false,
            locals: Vec::new(),
            by_name: BTreeMap::new(),
            pending: BTreeSet::new(),
            current: None,
            tracks: false,
        }
    }

    /// The instance's parameters that a value here depends on.
    fn inputs_of_text(&self, text: &str) -> Inputs {
        // In a value `temper` is the circuit temperature: a parameter of
        // that name is not read.
        self.inputs_of_names(text, |name| name != "temper")
    }

    /// The instance's parameters that an `.if` condition here depends on:
    /// every name in it is a parameter's ([`Expr::eval_pair_expanding`]).
    fn inputs_of_condition(&self, text: &str) -> Inputs {
        self.inputs_of_names(text, |_| true)
    }

    fn inputs_of_names(&self, text: &str, is_parameter: fn(&str) -> bool) -> Inputs {
        let mut inputs = Inputs::new();
        if !self.tracks {
            return inputs;
        }
        // An expression that does not parse fails where it is evaluated.
        if let Ok(expression) = Expr::parse(text) {
            for name in expression.identifiers() {
                let name = name.to_ascii_lowercase();
                if let Some(&at) = self.by_name.get(name.as_str()) {
                    if is_parameter(&name) {
                        inputs.extend(self.locals[at].inputs.iter().cloned());
                    }
                }
            }
        }
        inputs
    }

    fn inputs_of(&self, value: &ParamValue) -> Inputs {
        match value {
            ParamValue::Num(_) => Inputs::new(),
            ParamValue::Expr(text) => self.inputs_of_text(text),
        }
    }

    fn for_sg13_hbt(lib: &'a Library, celsius: f64) -> Self {
        Self {
            celsius,
            limit: ThreeArgLimit::Draw,
            reject_temper_in_definitions: true,
            ..Self::new(lib)
        }
    }

    /// Whether `name` is a declaration still waiting for its value, as seen
    /// from the one being evaluated.
    fn waits_on(&self, name: &str) -> bool {
        self.current != Some(name) && self.pending.contains(name)
    }

    /// The parameters of `scope` bound for a call that passes `passed`:
    /// each formal parameter to its argument or to its default. The last
    /// declaration of each name takes effect, and a reference waits for it:
    /// `.param picked={gain}` above a later `.param gain=7` reads 7, as
    /// ngspice-47 does. `multiplier` is the effective `m` of the call when
    /// `scope` declares one.
    pub(crate) fn enter(
        &self,
        scope: &'a ScopeData,
        passed: &[Passed],
        multiplier: Option<(Resolved, Inputs)>,
    ) -> Result<Self, Error> {
        let mut bindings = self.clone();
        let mut last: Vec<&'a Param> = Vec::new();
        for param in scope.params.iter().rev() {
            if !last.iter().any(|p| p.name == param.name) {
                last.push(param);
            }
        }
        // Arguments bind first, then the defaults, in declaration order.
        let mut pending: Vec<&'a Param> = Vec::new();
        for param in last.into_iter().rev() {
            let argument = passed
                .iter()
                .find(|p| p.name == param.name)
                .map(|p| (p.value, p.inputs.clone()));
            // Bind the effective argument once. Any use of the declared
            // parameter below this point goes through the expression scope.
            let argument = if &*param.name == "m" {
                match (multiplier.clone(), argument) {
                    (Some((outer, mut inputs)), Some((inner, own))) => {
                        if self.lib.bin_rule() == BinRule::Hspice {
                            inputs.extend(own);
                        }
                        Some((combine(self.lib.bin_rule(), outer, inner), inputs))
                    }
                    (outer, inner) => outer.or(inner),
                }
            } else {
                argument
            };
            match argument {
                Some((value, inputs)) => bindings.bind(&param.name, value, None, inputs),
                None => pending.push(param),
            }
        }
        if self.reject_temper_in_definitions {
            // ngspice substitutes scalar parameters before evaluating deferred
            // model expressions containing `temper`. Refuse these definitions
            // even at 27 C, where the substituted value can look correct.
            // Checking the effective definitions here also catches an alias
            // through other parameters without restricting the model's `tf`.
            for param in &pending {
                let ParamValue::Expr(text) = &param.value else {
                    continue;
                };
                let expression = Expr::parse(text).map_err(|e| e.at(param.location.clone()))?;
                if expression.reads_temper() {
                    return Err(Error::new(format!(
                        "unsupported HBT scalar parameter `{}`: definition reads `temper`",
                        param.name
                    ))
                    .at(param.location.clone()));
                }
            }
        }
        // A pending declaration shadows any earlier binding of its name, and
        // any built-in constant, for the others; declarations that wait on
        // one are retried until none resolves. Each is bound after what it
        // reads, which is the order [`Bindings::binding`] looks back in.
        bindings.pending = pending.iter().map(|p| &*p.name).collect();
        while !pending.is_empty() {
            let remaining = pending.len();
            let mut first_error = None;
            let mut waiting = Vec::new();
            for param in pending {
                bindings.current = Some(&param.name);
                match bindings.eval_pair(&param.value, &param.location) {
                    Ok(value) => {
                        let inputs = bindings.inputs_of(&param.value);
                        bindings.bind(&param.name, value, Some(param), inputs);
                        bindings.pending.remove(&*param.name);
                    }
                    Err(error) => {
                        first_error.get_or_insert(error);
                        waiting.push(param);
                    }
                }
            }
            pending = waiting;
            if pending.len() == remaining {
                return Err(first_error.expect("each pending declaration failed"));
            }
        }
        bindings.current = None;
        Ok(bindings)
    }

    fn bind(
        &mut self,
        name: &'a str,
        value: Resolved,
        definition: Option<&'a Param>,
        inputs: Inputs,
    ) {
        self.tracks |= !inputs.is_empty();
        self.by_name.insert(name, self.locals.len());
        self.locals.push(LocalParameter {
            name,
            value,
            definition,
            inputs,
        });
    }

    pub(crate) fn eval_pair(&self, value: &ParamValue, at: &Location) -> Result<Resolved, Error> {
        value.eval_pair_at(self, at, self.celsius, self.limit)
    }

    fn eval(&self, value: &ParamValue, at: &Location) -> Result<Value, Error> {
        let (number, shifted) = self.eval_pair(value, at)?;
        Ok(Value {
            number,
            statistical: shifted.is_some_and(|s| s != number),
        })
    }

    /// Whether `value` reads the circuit temperature, in its own text or
    /// through a parameter it names. Wrapper expressions require declarations
    /// for `pi`, `e`, `time` and `hertz` even where the numerical evaluator
    /// would supply an extension constant.
    pub(crate) fn reads_temperature(
        &self,
        value: &ParamValue,
        at: &Location,
    ) -> Result<bool, Error> {
        let ParamValue::Expr(text) = value else {
            return Ok(false);
        };
        let expression = Expr::parse(text).map_err(|e| e.at(at.clone()))?;
        let parameters =
            self.parameters(&expression, at, &self.locals, Expr::parameter_references)?;
        Ok(follows_temperature(&expression, &parameters))
    }

    fn parameters(
        &self,
        expression: &Expr,
        at: &Location,
        locals: &[LocalParameter<'_>],
        parameter_names: fn(&Expr) -> Vec<&str>,
    ) -> Result<BTreeMap<String, Binding>, Error> {
        parameter_names(expression)
            .into_iter()
            .map(|name| {
                Ok((
                    name.to_owned(),
                    self.binding(name, at, locals, parameter_names)?,
                ))
            })
            .collect()
    }

    /// Capture temperature-dependent expressions in their defining scope.
    /// For constants, keep the value already computed there.
    fn binding(
        &self,
        name: &str,
        at: &Location,
        locals: &[LocalParameter<'_>],
        parameter_names: fn(&Expr) -> Vec<&str>,
    ) -> Result<Binding, Error> {
        let (number, value, location, visible) = if let Some(index) = locals
            .iter()
            .rposition(|p| p.name.eq_ignore_ascii_case(name))
        {
            let local = &locals[index];
            let Some(param) = local.definition else {
                return Ok(Binding::Number(local.value.0));
            };
            (
                local.value.0,
                &param.value,
                &param.location,
                &locals[..index],
            )
        } else {
            let globals = self.lib.globals();
            let (value, location) = globals.definition(name).ok_or_else(|| {
                Error::new(format!("undefined parameter `{name}`")).at(at.clone())
            })?;
            (globals.value(name)?, value, location, &[][..])
        };
        if let ParamValue::Expr(text) = value {
            let expression = Expr::parse(text).map_err(|e| e.at(location.clone()))?;
            let parameters = self.parameters(&expression, location, visible, parameter_names)?;
            if follows_temperature(&expression, &parameters) {
                return Ok(Binding::Temperature {
                    expression,
                    parameters,
                });
            }
        }
        Ok(Binding::Number(number))
    }
}

impl ParamValue {
    fn eval_pair_at(
        &self,
        scope: &dyn ExprScope,
        at: &Location,
        celsius: f64,
        limit: ThreeArgLimit,
    ) -> Result<Resolved, Error> {
        let out = match self {
            ParamValue::Num(n) => (*n, None),
            ParamValue::Expr(text) => Expr::parse(text)
                .and_then(|e| e.eval_pair(scope, celsius, limit))
                .map_err(|e| Error::new(format!("{} (`{text}`)", e.message())).at(at.clone()))?,
        };
        if !out.0.is_finite() {
            return Err(Error::new(format!(
                "`{}` does not evaluate to a finite number, but to {}",
                match self {
                    ParamValue::Num(_) => "the value",
                    ParamValue::Expr(text) => text,
                },
                out.0
            ))
            .at(at.clone()));
        }
        Ok(out)
    }
}

impl ExprScope for Bindings<'_> {
    fn is_pending(&self, name: &str) -> bool {
        self.waits_on(&name.to_ascii_lowercase())
    }

    fn lookup(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        if self.waits_on(&lower) {
            return None;
        }
        if let Some(&index) = self.by_name.get(lower.as_str()) {
            return Some(self.locals[index].value.0);
        }
        self.lib.globals().value(&lower).ok()
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        if self.waits_on(&lower) {
            return None;
        }
        match self.by_name.get(lower.as_str()) {
            Some(&index) => self.locals[index].value.1,
            None => self.lib.globals().shifted(&lower),
        }
    }
}

/// One MOSFET line to evaluate: its parameters, where it was written (or
/// `None` for an `M` line, whose errors then point at the family's first
/// card), how to name it in errors, the multiplier of the subcircuit calls
/// around it when one carries one, and whether its `l` and `w` are
/// literals.
struct MosLine<'a> {
    params: &'a [Param],
    location: Option<Location>,
    who: &'a str,
    multiplier: Option<Resolved>,
    sizes_literal: bool,
    /// An `N` line, on a compiled model.
    compiled: bool,
}

/// How the multiplier `outer` of a call meets the one below it, `inner`:
/// that of a nested call, or of the MOSFET line. Under HSPICE
/// compatibility they multiply. In ngspice's default mode the outer one is
/// the device's `m` and the inner counts for nothing: measured on
/// ngspice-47 in `tests/multiplier_oracle.rs`, `xtop ... outer m=3` over
/// `x0 ... leaf m=2` reports 3, and 6 under `set ngbehavior=hsa`; with
/// `m = 7` on the MOSFET line as well, 3 and 42.
fn combine(rule: BinRule, outer: Resolved, inner: Resolved) -> Resolved {
    match rule {
        BinRule::Ngspice => outer,
        BinRule::Hspice => {
            let (outer, outer_shifted) = outer;
            let (inner, inner_shifted) = inner;
            let shifted = (outer_shifted.is_some() || inner_shifted.is_some())
                .then(|| outer_shifted.unwrap_or(outer) * inner_shifted.unwrap_or(inner));
            (outer * inner, shifted)
        }
    }
}

/// Whether a MOSFET line's parameter is its multiplier.
fn is_multiplier(name: &str, compiled: bool) -> bool {
    name == "m" || (compiled && name == "_mfactor")
}

/// Evaluates a MOSFET line on `family` and selects the bin.
fn mos(
    lib: &Library,
    owner: ScopeId,
    family: &Family,
    line: MosLine<'_>,
    bindings: &Bindings<'_>,
    model_bindings: &Bindings<'_>,
) -> Result<ResolvedInstance, Error> {
    let MosLine {
        params,
        location,
        who,
        multiplier,
        sizes_literal,
        compiled,
    } = line;
    let line_location = location.unwrap_or_else(|| first_card(lib, owner, family).location.clone());
    let mut instance_params = BTreeMap::new();
    let mut statistical = false;
    let mut own_m = (1.0, None);
    for param in params {
        // On a compiled model's line `_mfactor` is another spelling of
        // `m`; the one written last counts.
        if is_multiplier(&param.name, compiled) {
            own_m = bindings.eval_pair(&param.value, &param.location)?;
            continue;
        }
        let Value {
            number,
            statistical: draw,
        } = bindings.eval(&param.value, &param.location)?;
        statistical |= draw;
        instance_params.insert(param.name.clone(), number);
    }
    // `m` is what a call around the line says when one carries an `m` its
    // subcircuit does not declare, and otherwise the line's own, 1 unless
    // written.
    //
    // A compiled model's `N` line takes no multiplier from the calls around
    // it, in either compatibility mode: its own is the device's.
    // Measured on ngspice-47 by `tools/oracle/sg13-mos`.
    let outer = multiplier.filter(|_| !compiled);
    let (m, shifted_m) = outer.map_or(own_m, |outer| combine(lib.bin_rule(), outer, own_m));
    statistical |= shifted_m.is_some_and(|shifted| shifted != m);
    instance_params.insert("m".into(), m);
    // ngspice applies `.option scale` to its own MOSFETs, not to the
    // parameters of a compiled model's `N` line.
    let scale = if compiled { 1.0 } else { lib.scale() };
    for key in SCALED_BY_LENGTH {
        if let Some(v) = instance_params.get_mut(key) {
            *v *= scale;
        }
    }
    for key in SCALED_BY_AREA {
        if let Some(v) = instance_params.get_mut(key) {
            *v *= scale * scale;
        }
    }
    for key in SCALED_BY_PERIMETER {
        if let Some(v) = instance_params.get_mut(key) {
            *v *= scale;
        }
    }
    // A compiled model's `N` line may leave a dimension to its card, and
    // the card to PSP's default. Which of several bins would give it is not
    // known before one is picked.
    let dimension = |name: &str| -> Result<f64, Error> {
        if let Some(&value) = instance_params.get(name) {
            return Ok(value);
        }
        if let (true, [only]) = (compiled, &family.bins[..]) {
            let card = &lib.scope(owner).models[only];
            let Some(param) = card.params.iter().find(|p| &*p.name == name) else {
                return Ok(PSP_DEFAULT_DIMENSION);
            };
            return Ok(model_bindings.eval(&param.value, &param.location)?.number);
        }
        Err(Error::new(format!("MOSFET `{who}` names no `l` or `w`")).at(line_location.clone()))
    };
    let (l, w) = (dimension("l")?, dimension("w")?);
    let nf = instance_params.get("nf").copied().unwrap_or(1.0);
    let (bin, card) = select_bin(
        model_bindings,
        owner,
        family,
        l,
        w,
        nf,
        sizes_literal,
        lib.bin_rule(),
        &line_location,
    )?;
    let mut params = BTreeMap::new();
    for param in &card.params {
        let Value {
            number,
            statistical: draw,
        } = model_bindings.eval(&param.value, &param.location)?;
        statistical |= draw;
        params.insert(param.name.clone(), number);
    }
    Ok(ResolvedInstance {
        device: family.name.to_string(),
        path: Vec::new(),
        calls: Vec::new(),
        local_calls: Vec::new(),
        mos: String::new(),
        family: family.name.to_string(),
        bin: bin.to_owned(),
        model_scope: (owner == ScopeId::ROOT).then_some(0),
        kind: card.kind.to_string(),
        level: params.get("level").copied(),
        l,
        w,
        instance_params: instance_params
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
        params: params
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
        statistical,
        wrapper: Vec::new(),
        series: [None, None, None, None],
        location: line_location,
    })
}

/// For each call on the way, whether ngspice writes the MOSFET's type
/// letter before the call's name
/// ([`ResolvedInstance::local_calls`]). `scopes` is the walk's: the
/// library root, then the subcircuit the instance enters and the one
/// each call enters, in order. A call takes the letter when it enters a
/// subcircuit defined directly inside the one it is written in, unless a
/// later call enters a subcircuit defined in a scope that holds the
/// first one's subcircuit two or more levels down: the call below it is
/// into a subcircuit defined further out, and a top-level one is
/// defined in the library root.
fn local_calls(lib: &Library, scopes: &[(ScopeId, Bindings<'_>)]) -> Vec<bool> {
    let parent = |id: ScopeId| lib.scope(id).parent;
    let entered: Vec<ScopeId> = scopes[1..].iter().map(|(id, _)| *id).collect();
    let calls = entered.len().saturating_sub(1);
    // Whether `scope` lies inside `outer` at least two levels down.
    let two_down = |scope: ScopeId, outer: Option<ScopeId>| {
        let mut up = parent(scope).and_then(parent);
        // `up` is the scope two levels out; walk on to the root.
        while let Some(id) = up {
            if Some(id) == outer {
                return true;
            }
            up = parent(id);
        }
        false
    };
    (0..calls)
        .map(|call| {
            let here = entered[call + 1];
            parent(here) == Some(entered[call])
                && !(call + 1..calls).any(|later| two_down(here, parent(entered[later + 1])))
        })
        .collect()
}

/// Takes `m` out of a call's parameters when the subcircuit does not
/// declare it: ngspice reads it as the call's multiplier, not as a
/// parameter, and it reaches the MOSFETs written in the subcircuit and
/// the nested calls that take one ([`Walk::subckt`]). `None` when the
/// call carries no such `m`, and then `passed` is borrowed as it is.
fn split_multiplier(passed: &[Passed], declares_m: bool) -> (Option<Resolved>, Cow<'_, [Passed]>) {
    let Some(index) = (!declares_m)
        .then(|| passed.iter().position(|p| &*p.name == "m"))
        .flatten()
    else {
        return (None, Cow::Borrowed(passed));
    };
    let mut rest = passed.to_vec();
    let m = rest.remove(index).value;
    (Some(m), Cow::Owned(rest))
}

/// Whether a subcircuit declares a parameter of that name, on its
/// `.subckt` line or in a `.param` of its body.
fn declares(scope: &ScopeData, name: &str) -> bool {
    scope.params.iter().any(|p| &*p.name == name)
}

/// Whether an element line carries a parameter of that name.
fn carries(element: &Element, name: &str) -> bool {
    element.params.iter().any(|p| &*p.name == name)
}

/// The subcircuits that a call below `top` gives a multiplier: a call
/// carrying an `m` its subcircuit does not declare. ngspice-47 lets a
/// call without an `m` take the multiplier of the call above it only
/// into these (`tests/multiplier_oracle.rs`). A call anywhere in the
/// deck gives one, whichever subcircuit it is written in and whatever
/// instance expands it; the reader is given one instance, so it looks at
/// the subcircuits below `top`, and a definition that nothing below
/// `top` calls does not count.
fn multiplier_takers(lib: &Library, top: ScopeId) -> HashSet<ScopeId> {
    let mut takers = HashSet::new();
    let mut seen = HashSet::from([top]);
    let mut queue = vec![top];
    while let Some(id) = queue.pop() {
        for element in &lib.scope(id).elements {
            if element.kind() != 'x' {
                continue;
            }
            let Some(callee) = element
                .target
                .as_deref()
                .and_then(|target| lib.find_subckt(id, target))
            else {
                continue;
            };
            if carries(element, "m") && !declares(lib.scope(callee), "m") {
                takers.insert(callee);
            }
            if seen.insert(callee) {
                queue.push(callee);
            }
        }
    }
    takers
}

fn first_card<'a>(lib: &'a Library, scope: ScopeId, family: &Family) -> &'a SharedCard {
    let name = family.bins.first().expect("a family has at least one bin");
    &lib.scope(scope).models[name]
}

/// Whether `l` and `w` reach the MOSFET line as bare literals: written as
/// numbers on the line, or passed straight through from numbers on the
/// instance line of the subcircuit it sits in.
fn sizes_are_literal(element: &Element, passed: &[Passed]) -> bool {
    let literal = |key: &str| {
        element
            .params
            .iter()
            .find(|p| &*p.name == key)
            .is_some_and(|p| match &p.value {
                ParamValue::Num(_) => true,
                ParamValue::Expr(text) => passed
                    .iter()
                    .find(|x| &*x.name == text.as_ref())
                    .is_some_and(|x| x.literal),
            })
    };
    literal("l") && literal("w")
}

/// The bin of `family` that ngspice picks for `(l, w, nf)` under `rule`.
#[allow(clippy::too_many_arguments)]
fn select_bin<'a>(
    model_bindings: &Bindings<'a>,
    owner: ScopeId,
    family: &'a Family,
    l: f64,
    w: f64,
    nf: f64,
    sizes_literal: bool,
    rule: BinRule,
    location: &Location,
) -> Result<(&'a str, &'a SharedCard), Error> {
    // The literal rule of HSPICE mode applies to a family copied per
    // instance, which is a family defined inside a subcircuit.
    let literal_rule = rule == BinRule::Hspice && sizes_literal && owner != ScopeId::ROOT;
    let models = &model_bindings.lib.scope(owner).models;
    let mut chosen: Option<(&Box<str>, &SharedCard)> = None;
    let mut best: Option<(f64, f64)> = None;
    let width = match rule {
        BinRule::Ngspice => w,
        BinRule::Hspice => w / nf,
    };
    for name in &family.bins {
        let card = &models[name];
        let bound = |key: &str| {
            card.param(key)
                .map(|v| model_bindings.eval(v, &card.location).map(|v| v.number))
                .transpose()
        };
        let (lmin, lmax, wmin, wmax) = (
            bound("lmin")?,
            bound("lmax")?,
            bound("wmin")?,
            bound("wmax")?,
        );
        let inside = if literal_rule {
            within(l, lmin, lmax, relative(LITERAL_EDGE_TOLERANCE))
                && within(width, wmin, wmax, relative(LITERAL_EDGE_TOLERANCE))
        } else {
            within(l, lmin, lmax, absolute(BIN_EDGE_TOLERANCE))
                && within(width, wmin, wmax, absolute(BIN_EDGE_TOLERANCE))
        };
        if !inside {
            continue;
        }
        if literal_rule {
            // The card with the largest `lmin`, then `wmin`, wins: the
            // bin at or above the size. A card without a bound counts as
            // unbounded below.
            let rank = (
                lmin.unwrap_or(f64::NEG_INFINITY),
                wmin.unwrap_or(f64::NEG_INFINITY),
            );
            if best.is_none_or(|b| rank > b) {
                best = Some(rank);
                chosen = Some((name, card));
            }
        } else {
            // The last card in definition order wins.
            chosen = Some((name, card));
        }
    }
    let (name, card) = chosen.ok_or_else(|| {
        let what = match rule {
            BinRule::Ngspice => format!("w = {w:.4e} m"),
            BinRule::Hspice => format!("w / nf = {width:.4e} m"),
        };
        Error::new(format!(
            "no bin of model `{}` covers l = {l:.4e} m, {what}",
            family.name
        ))
        .at(location.clone())
    })?;
    Ok((&**name, card))
}

fn absolute(tolerance: f64) -> impl Fn(f64) -> f64 {
    move |_| tolerance
}

fn relative(fraction: f64) -> impl Fn(f64) -> f64 {
    move |bound| fraction * bound.abs()
}

fn within(x: f64, low: Option<f64>, high: Option<f64>, tolerance: impl Fn(f64) -> f64) -> bool {
    low.is_none_or(|lo| x >= lo - tolerance(lo)) && high.is_none_or(|hi| x <= hi + tolerance(hi))
}
