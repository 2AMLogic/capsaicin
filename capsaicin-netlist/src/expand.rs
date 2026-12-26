//! Expansion: evaluate parameters and instantiate subcircuits.
//!
//! [`expand`] turns a [`Deck`] into a [`FlatCircuit`] in which every value
//! is a number and every subcircuit instance is replaced by its body, the
//! way ngspice does it before assembly:
//!
//! * top-level `.param` cards are evaluated first, using the last
//!   assignment to each name. A parameter may refer to one defined later;
//! * an `X` instance's `name=value` arguments are evaluated in the caller's
//!   scope and bound to the subcircuit's parameters; defaults not overridden
//!   are evaluated in the new scope, in any order that works;
//! * `.param` cards inside the body are then evaluated in that scope;
//! * node `0` and the nodes of `.global` keep their names; every other node
//!   of an instance is prefixed with the instance path, `x1.n`, `x1.x2.n`;
//! * element names get the same prefix, so `x1.r1` is unique.
//!
//! A subcircuit that instantiates itself is an error, as is a value that
//! evaluates to infinity or not-a-number.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::error::{Error, ErrorKind, Result};
use crate::expr::{Expr, ParamScope};
use crate::source::Span;

/// Maximum depth of nested subcircuit instances.
pub const MAX_EXPANSION_DEPTH: usize = 100;

/// A deck with every parameter evaluated and every subcircuit instantiated.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatCircuit {
    pub elements: Vec<FlatElement>,
    /// The nodes named by `.global`, in order.
    pub global_nodes: Vec<String>,
    /// Top-level parameters, for evaluating expressions on analysis cards.
    pub global_params: HashMap<String, f64>,
    /// (Expanded element, keyword) pairs not represented by a flat value.
    /// A consumer that needs their effect must refuse them.
    pub extra_params: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlatElement {
    Resistor {
        name: String,
        n_plus: String,
        n_minus: String,
        ohms: f64,
    },
    Inductor {
        name: String,
        n_plus: String,
        n_minus: String,
        henries: f64,
        ic: Option<f64>,
    },
    Capacitor {
        name: String,
        n_plus: String,
        n_minus: String,
        farads: f64,
        ic: Option<f64>,
    },
    VoltageSource {
        name: String,
        n_plus: String,
        n_minus: String,
        /// The DC value, `0.0` when the deck gave none.
        dc: f64,
        /// True for a bare value or an explicit DC value, even zero.
        dc_given: bool,
        /// AC magnitude and phase in degrees.
        ac: Option<(f64, f64)>,
        waveform: Option<FlatWaveform>,
    },
    CurrentSource {
        name: String,
        n_plus: String,
        n_minus: String,
        dc: f64,
        /// True for a bare value or an explicit DC value, even zero.
        dc_given: bool,
        ac: Option<(f64, f64)>,
        waveform: Option<FlatWaveform>,
    },
    Vcvs {
        name: String,
        n_plus: String,
        n_minus: String,
        control_plus: String,
        control_minus: String,
        gain: f64,
    },
    Vccs {
        name: String,
        n_plus: String,
        n_minus: String,
        control_plus: String,
        control_minus: String,
        gain: f64,
    },
    Ccvs {
        name: String,
        n_plus: String,
        n_minus: String,
        /// The resolved name of the sensing voltage source.
        sensing: String,
        gain: f64,
    },
    Cccs {
        name: String,
        n_plus: String,
        n_minus: String,
        sensing: String,
        gain: f64,
    },
    Coupling {
        name: String,
        /// The resolved names of the coupled inductors.
        inductor1: String,
        inductor2: String,
        k: f64,
    },
}

impl FlatElement {
    pub fn name(&self) -> &str {
        match self {
            FlatElement::Resistor { name, .. }
            | FlatElement::Inductor { name, .. }
            | FlatElement::Capacitor { name, .. }
            | FlatElement::VoltageSource { name, .. }
            | FlatElement::CurrentSource { name, .. }
            | FlatElement::Vcvs { name, .. }
            | FlatElement::Vccs { name, .. }
            | FlatElement::Ccvs { name, .. }
            | FlatElement::Cccs { name, .. }
            | FlatElement::Coupling { name, .. } => name,
        }
    }

    /// The SPICE device name exposed in analysis cards and raw vectors.
    /// A subcircuit device carries its type before the instance path.
    /// The type comes from the variant because local names may contain dots.
    pub fn spice_name(&self) -> Cow<'_, str> {
        let name = self.name();
        if !name.starts_with('x') {
            return Cow::Borrowed(name);
        }
        let kind = match self {
            Self::Resistor { .. } => 'r',
            Self::Inductor { .. } => 'l',
            Self::Capacitor { .. } => 'c',
            Self::VoltageSource { .. } => 'v',
            Self::CurrentSource { .. } => 'i',
            Self::Vcvs { .. } => 'e',
            Self::Vccs { .. } => 'g',
            Self::Ccvs { .. } => 'h',
            Self::Cccs { .. } => 'f',
            Self::Coupling { .. } => 'k',
        };
        Cow::Owned(format!("{kind}.{name}"))
    }

    /// Whether a reference uses this element's flat name or its public SPICE name.
    pub fn matches_name(&self, name: &str) -> bool {
        self.name() == name || self.spice_name() == name
    }

    /// Every node the element connects to, in the order the deck names them.
    pub fn nodes(&self) -> Vec<&str> {
        match self {
            FlatElement::Resistor {
                n_plus, n_minus, ..
            }
            | FlatElement::Inductor {
                n_plus, n_minus, ..
            }
            | FlatElement::Capacitor {
                n_plus, n_minus, ..
            }
            | FlatElement::VoltageSource {
                n_plus, n_minus, ..
            }
            | FlatElement::CurrentSource {
                n_plus, n_minus, ..
            } => vec![n_plus, n_minus],
            FlatElement::Vcvs {
                n_plus,
                n_minus,
                control_plus,
                control_minus,
                ..
            }
            | FlatElement::Vccs {
                n_plus,
                n_minus,
                control_plus,
                control_minus,
                ..
            } => vec![n_plus, n_minus, control_plus, control_minus],
            FlatElement::Ccvs {
                n_plus, n_minus, ..
            }
            | FlatElement::Cccs {
                n_plus, n_minus, ..
            } => vec![n_plus, n_minus],
            FlatElement::Coupling { .. } => vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlatWaveform {
    Pulse {
        v1: f64,
        v2: f64,
        td: Option<f64>,
        tr: Option<f64>,
        tf: Option<f64>,
        pw: Option<f64>,
        per: Option<f64>,
    },
    Sin {
        vo: f64,
        va: f64,
        freq: Option<f64>,
        td: Option<f64>,
        theta: Option<f64>,
        phase: Option<f64>,
    },
    Pwl {
        points: Vec<(f64, f64)>,
    },
    Exp {
        v1: f64,
        v2: f64,
        td1: Option<f64>,
        tau1: Option<f64>,
        td2: Option<f64>,
        tau2: Option<f64>,
    },
}

impl FlatCircuit {
    /// Every node named by an element, sorted and without duplicates.
    pub fn node_names(&self) -> Vec<String> {
        let mut nodes: Vec<String> = self
            .elements
            .iter()
            .flat_map(|e| e.nodes())
            .map(String::from)
            .collect();
        nodes.sort();
        nodes.dedup();
        nodes
    }
}

/// Expands `deck`.
pub fn expand(deck: &Deck) -> Result<FlatCircuit> {
    let mut expander = Expander {
        deck,
        subckts: HashMap::new(),
        globals: Vec::new(),
        global_params: HashMap::new(),
        elements: Vec::new(),
        extra_params: Vec::new(),
        names: HashSet::new(),
        sensing: Vec::new(),
        couplings: Vec::new(),
    };
    expander.collect_subckts(&deck.statements, "")?;
    for statement in &deck.statements {
        if let Statement::Global(card) = statement {
            for node in &card.nodes {
                if !expander.globals.contains(node) {
                    expander.globals.push(node.clone());
                }
            }
        }
    }
    let assignments: Vec<(String, Expr)> = deck
        .statements
        .iter()
        .filter_map(|s| match s {
            Statement::Param(card) => Some(card.assignments.iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect();
    let empty = HashMap::new();
    expander.global_params = expander.resolve_assignments(&assignments, &empty, &empty)?;
    let globals = expander.global_params.clone();
    let scope = Scope {
        locals: &empty,
        globals: &globals,
    };
    for statement in &deck.statements {
        if let Statement::Element(element) = statement {
            expander.flatten_element(element, "", &scope, "", &mut Vec::new(), &HashMap::new())?;
        }
    }
    expander.resolve_references()?;
    Ok(FlatCircuit {
        elements: expander.elements,
        global_nodes: expander.globals,
        global_params: expander.global_params,
        extra_params: expander.extra_params,
    })
}

struct Scope<'a> {
    locals: &'a HashMap<String, f64>,
    globals: &'a HashMap<String, f64>,
}

impl ParamScope for Scope<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.locals
            .get(name)
            .or_else(|| self.globals.get(name))
            .copied()
    }
}

struct AssignmentScope<'a> {
    scope: Scope<'a>,
    unresolved: &'a HashSet<&'a str>,
    current: &'a str,
}

impl ParamScope for AssignmentScope<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        // Other assignments wait for this scope's value. A direct
        // self-reference can still use a binding from outside this pass.
        if name != self.current && self.unresolved.contains(name) {
            return None;
        }
        self.scope.lookup(name)
    }
}

struct Expander<'a> {
    deck: &'a Deck,
    /// Every subcircuit definition by qualified name: `s`, `s.inner`.
    subckts: HashMap<String, &'a SubcktDef>,
    globals: Vec<String>,
    global_params: HashMap<String, f64>,
    elements: Vec<FlatElement>,
    extra_params: Vec<(String, String)>,
    names: HashSet<String>,
    /// Elements whose referenced source or inductor is resolved after the
    /// whole deck is flattened: (element index, instance path, bare name,
    /// span of the referencing element).
    sensing: Vec<(usize, String, String, Span)>,
    couplings: Vec<(usize, String, String, String, Span)>,
}

impl<'a> Expander<'a> {
    fn error(&self, kind: ErrorKind, span: Span, message: impl Into<String>) -> Error {
        self.deck.sources.error(kind, span, message)
    }

    fn eval_card(&self, expr: &Expr, scope: &dyn ParamScope) -> Result<f64> {
        expr.eval_card(scope, self.deck.sources.file(expr.span.file))
    }

    fn finite(&self, value: f64, expr: &Expr, what: &str) -> Result<f64> {
        if value.is_finite() {
            Ok(value)
        } else {
            Err(self.error(
                ErrorKind::NonFiniteValue,
                expr.span,
                format!("{what} evaluated to {value}; infinity and not-a-number are not valid element values"),
            ))
        }
    }

    fn optional(
        &self,
        expr: Option<&Expr>,
        scope: &dyn ParamScope,
        what: &str,
    ) -> Result<Option<f64>> {
        expr.map(|e| self.finite(self.eval_card(e, scope)?, e, what))
            .transpose()
    }

    /// Evaluates the last assignment to each name, in order, on top of
    /// `base`. A pending assignment shadows any earlier binding of its name
    /// for other assignments in this pass. Assignments with unresolved
    /// dependencies are retried until no assignment succeeds.
    fn resolve_assignments(
        &self,
        assignments: &[(String, Expr)],
        base: &HashMap<String, f64>,
        globals: &HashMap<String, f64>,
    ) -> Result<HashMap<String, f64>> {
        let mut values = base.clone();
        let mut unresolved = HashSet::new();
        let mut pending: Vec<_> = assignments
            .iter()
            .rev()
            .filter(|(name, _)| unresolved.insert(name.as_str()))
            .collect();
        pending.reverse();
        while !pending.is_empty() {
            let remaining = pending.len();
            let mut first_error = None;
            pending.retain(|(name, expr)| {
                let scope = AssignmentScope {
                    scope: Scope {
                        locals: &values,
                        globals,
                    },
                    unresolved: &unresolved,
                    current: name,
                };
                match expr.eval(&scope, self.deck.sources.file(expr.span.file)) {
                    Ok(value) => {
                        values.insert(name.clone(), value);
                        unresolved.remove(name.as_str());
                        false
                    }
                    Err(error) => {
                        first_error.get_or_insert(error);
                        true
                    }
                }
            });
            if pending.len() == remaining {
                return Err(first_error.expect("each pending assignment failed"));
            }
        }
        Ok(values)
    }

    fn collect_subckts(&mut self, statements: &'a [Statement], prefix: &str) -> Result<()> {
        for statement in statements {
            if let Statement::SubcktDef(def) = statement {
                let qualified = format!("{prefix}{}", def.name);
                if self.subckts.contains_key(&qualified) {
                    return Err(self.error(
                        ErrorKind::DuplicateName,
                        def.span,
                        format!("subcircuit '{qualified}' is defined twice"),
                    ));
                }
                self.subckts.insert(qualified.clone(), def);
                self.collect_subckts(&def.body, &format!("{qualified}."))?;
            }
        }
        Ok(())
    }

    /// Finds the subcircuit `name` as seen from the definition named
    /// `context` (`""` at the top level): the innermost enclosing definition
    /// first, then outward, then the top level.
    fn find_subckt(&self, context: &str, name: &str) -> Option<(&'a SubcktDef, String)> {
        let mut prefix = context;
        loop {
            let qualified = format!("{prefix}{name}");
            if let Some(def) = self.subckts.get(&qualified) {
                return Some((def, qualified));
            }
            if prefix.is_empty() {
                return None;
            }
            prefix = match prefix.trim_end_matches('.').rfind('.') {
                Some(i) => &context[..=i],
                None => "",
            };
        }
    }

    /// Ground and declared globals keep their identity even when used as
    /// formal ports. Other ports use their actual node, and local nodes
    /// take the instance path.
    fn map_node(&self, node: &str, path: &str, ports: &HashMap<String, String>) -> String {
        if node == "0" || node.eq_ignore_ascii_case("gnd") {
            return "0".to_string();
        }
        if self.globals.iter().any(|g| g == node) {
            return node.to_string();
        }
        ports
            .get(node)
            .cloned()
            .unwrap_or_else(|| format!("{path}{node}"))
    }

    fn register_name(&mut self, name: String, span: Span) -> Result<String> {
        if !self.names.insert(name.clone()) {
            return Err(self.error(
                ErrorKind::DuplicateName,
                span,
                format!("element '{name}' is defined twice"),
            ));
        }
        Ok(name)
    }

    fn flatten_element(
        &mut self,
        element: &'a Element,
        path: &str,
        scope: &Scope<'_>,
        context: &str,
        stack: &mut Vec<String>,
        ports: &HashMap<String, String>,
    ) -> Result<()> {
        let span = element.span();
        if let Element::Resistor(e) | Element::Inductor(e) | Element::Capacitor(e) = element {
            for (key, _) in &e.params {
                if key != "ic" {
                    self.extra_params
                        .push((format!("{path}{}", e.name), key.clone()));
                }
            }
        }
        match element {
            Element::SubcktInstance(inst) => {
                self.instantiate(inst, path, scope, context, stack, ports)
            }
            Element::Resistor(r) => {
                let ohms =
                    self.finite(self.eval_card(&r.value, scope)?, &r.value, "resistor value")?;
                let name = self.register_name(format!("{path}{}", r.name), span)?;
                self.elements.push(FlatElement::Resistor {
                    name,
                    n_plus: self.map_node(&r.n_plus, path, ports),
                    n_minus: self.map_node(&r.n_minus, path, ports),
                    ohms,
                });
                Ok(())
            }
            Element::Inductor(l) => {
                let henries =
                    self.finite(self.eval_card(&l.value, scope)?, &l.value, "inductor value")?;
                let ic = self.optional(
                    l.params.iter().find(|(k, _)| k == "ic").map(|(_, v)| v),
                    scope,
                    "initial current",
                )?;
                let name = self.register_name(format!("{path}{}", l.name), span)?;
                self.elements.push(FlatElement::Inductor {
                    name,
                    n_plus: self.map_node(&l.n_plus, path, ports),
                    n_minus: self.map_node(&l.n_minus, path, ports),
                    henries,
                    ic,
                });
                Ok(())
            }
            Element::Capacitor(c) => {
                let farads = self.finite(
                    self.eval_card(&c.value, scope)?,
                    &c.value,
                    "capacitor value",
                )?;
                let ic = self.optional(
                    c.params.iter().find(|(k, _)| k == "ic").map(|(_, v)| v),
                    scope,
                    "initial voltage",
                )?;
                let name = self.register_name(format!("{path}{}", c.name), span)?;
                self.elements.push(FlatElement::Capacitor {
                    name,
                    n_plus: self.map_node(&c.n_plus, path, ports),
                    n_minus: self.map_node(&c.n_minus, path, ports),
                    farads,
                    ic,
                });
                Ok(())
            }
            Element::VoltageSource(s) | Element::CurrentSource(s) => {
                let dc = match &s.dc {
                    Some(expr) => self.finite(self.eval_card(expr, scope)?, expr, "DC value")?,
                    None => 0.0,
                };
                let ac = match &s.ac {
                    Some(spec) => {
                        let magnitude = self.finite(
                            self.eval_card(&spec.magnitude, scope)?,
                            &spec.magnitude,
                            "AC magnitude",
                        )?;
                        let phase = match &spec.phase {
                            Some(p) => self.finite(self.eval_card(p, scope)?, p, "AC phase")?,
                            None => 0.0,
                        };
                        Some((magnitude, phase))
                    }
                    None => None,
                };
                let waveform = self.flatten_waveform(s.waveform.as_ref(), scope)?;
                let name = self.register_name(format!("{path}{}", s.name), span)?;
                let n_plus = self.map_node(&s.n_plus, path, ports);
                let n_minus = self.map_node(&s.n_minus, path, ports);
                let dc_given = s.dc.is_some();
                let flat = if matches!(element, Element::VoltageSource(_)) {
                    FlatElement::VoltageSource {
                        name,
                        n_plus,
                        n_minus,
                        dc,
                        dc_given,
                        ac,
                        waveform,
                    }
                } else {
                    FlatElement::CurrentSource {
                        name,
                        n_plus,
                        n_minus,
                        dc,
                        dc_given,
                        ac,
                        waveform,
                    }
                };
                self.elements.push(flat);
                Ok(())
            }
            Element::Vcvs(c) | Element::Vccs(c) => {
                let gain = self.finite(self.eval_card(&c.gain, scope)?, &c.gain, "gain")?;
                let name = self.register_name(format!("{path}{}", c.name), span)?;
                let n_plus = self.map_node(&c.n_plus, path, ports);
                let n_minus = self.map_node(&c.n_minus, path, ports);
                let control_plus = self.map_node(&c.control_plus, path, ports);
                let control_minus = self.map_node(&c.control_minus, path, ports);
                self.elements.push(if matches!(element, Element::Vcvs(_)) {
                    FlatElement::Vcvs {
                        name,
                        n_plus,
                        n_minus,
                        control_plus,
                        control_minus,
                        gain,
                    }
                } else {
                    FlatElement::Vccs {
                        name,
                        n_plus,
                        n_minus,
                        control_plus,
                        control_minus,
                        gain,
                    }
                });
                Ok(())
            }
            Element::Ccvs(s) | Element::Cccs(s) => {
                let gain = self.finite(self.eval_card(&s.gain, scope)?, &s.gain, "gain")?;
                let name = self.register_name(format!("{path}{}", s.name), span)?;
                let n_plus = self.map_node(&s.n_plus, path, ports);
                let n_minus = self.map_node(&s.n_minus, path, ports);
                let index = self.elements.len();
                self.sensing
                    .push((index, path.to_string(), s.sensing.clone(), span));
                self.elements.push(if matches!(element, Element::Ccvs(_)) {
                    FlatElement::Ccvs {
                        name,
                        n_plus,
                        n_minus,
                        sensing: String::new(),
                        gain,
                    }
                } else {
                    FlatElement::Cccs {
                        name,
                        n_plus,
                        n_minus,
                        sensing: String::new(),
                        gain,
                    }
                });
                Ok(())
            }
            Element::Coupling(k) => {
                let factor = self.finite(self.eval_card(&k.k, scope)?, &k.k, "coupling factor")?;
                let name = self.register_name(format!("{path}{}", k.name), span)?;
                let index = self.elements.len();
                self.couplings.push((
                    index,
                    path.to_string(),
                    k.inductor1.clone(),
                    k.inductor2.clone(),
                    span,
                ));
                self.elements.push(FlatElement::Coupling {
                    name,
                    inductor1: String::new(),
                    inductor2: String::new(),
                    k: factor,
                });
                Ok(())
            }
        }
    }

    fn flatten_waveform(
        &self,
        waveform: Option<&Waveform>,
        scope: &Scope<'_>,
    ) -> Result<Option<FlatWaveform>> {
        let Some(waveform) = waveform else {
            return Ok(None);
        };
        let opt = |e: Option<&Expr>, what: &str| self.optional(e, scope, what);
        let flat = match waveform {
            Waveform::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                pw,
                per,
            } => FlatWaveform::Pulse {
                v1: self.finite(self.eval_card(v1, scope)?, v1, "pulse v1")?,
                v2: self.finite(self.eval_card(v2, scope)?, v2, "pulse v2")?,
                td: opt(td.as_ref(), "pulse td")?,
                tr: opt(tr.as_ref(), "pulse tr")?,
                tf: opt(tf.as_ref(), "pulse tf")?,
                pw: opt(pw.as_ref(), "pulse pw")?,
                per: opt(per.as_ref(), "pulse per")?,
            },
            Waveform::Sin {
                vo,
                va,
                freq,
                td,
                theta,
                phase,
            } => FlatWaveform::Sin {
                vo: self.finite(self.eval_card(vo, scope)?, vo, "sin vo")?,
                va: self.finite(self.eval_card(va, scope)?, va, "sin va")?,
                freq: opt(freq.as_ref(), "sin freq")?,
                td: opt(td.as_ref(), "sin td")?,
                theta: opt(theta.as_ref(), "sin theta")?,
                phase: opt(phase.as_ref(), "sin phase")?,
            },
            Waveform::Pwl { points } => {
                let mut flat = Vec::with_capacity(points.len());
                for (t, v) in points {
                    let t = self.finite(self.eval_card(t, scope)?, t, "pwl time")?;
                    let v = self.finite(self.eval_card(v, scope)?, v, "pwl value")?;
                    flat.push((t, v));
                }
                FlatWaveform::Pwl { points: flat }
            }
            Waveform::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => FlatWaveform::Exp {
                v1: self.finite(self.eval_card(v1, scope)?, v1, "exp v1")?,
                v2: self.finite(self.eval_card(v2, scope)?, v2, "exp v2")?,
                td1: opt(td1.as_ref(), "exp td1")?,
                tau1: opt(tau1.as_ref(), "exp tau1")?,
                td2: opt(td2.as_ref(), "exp td2")?,
                tau2: opt(tau2.as_ref(), "exp tau2")?,
            },
        };
        Ok(Some(flat))
    }

    #[allow(clippy::too_many_arguments)]
    fn instantiate(
        &mut self,
        inst: &'a SubcktInstance,
        path: &str,
        caller: &Scope<'_>,
        context: &str,
        stack: &mut Vec<String>,
        ports: &HashMap<String, String>,
    ) -> Result<()> {
        let Some((def, qualified)) = self.find_subckt(context, &inst.subckt) else {
            return Err(self.error(
                ErrorKind::UnknownSubcircuit,
                inst.span,
                format!("subcircuit '{}' is not defined", inst.subckt),
            ));
        };
        if stack.contains(&qualified) {
            return Err(self.error(
                ErrorKind::RecursiveSubcircuit,
                inst.span,
                format!(
                    "subcircuit '{qualified}' instantiates itself: {}",
                    stack.join(" -> ")
                ),
            ));
        }
        if stack.len() >= MAX_EXPANSION_DEPTH {
            return Err(self.error(
                ErrorKind::ExpansionTooDeep,
                inst.span,
                format!("subcircuits instantiated deeper than {MAX_EXPANSION_DEPTH} levels"),
            ));
        }
        if inst.nodes.len() != def.nodes.len() {
            return Err(self.error(
                ErrorKind::ArityMismatch,
                inst.span,
                format!(
                    "subcircuit '{}' has {} nodes, instance '{}' connects {}",
                    def.name,
                    def.nodes.len(),
                    inst.name,
                    inst.nodes.len()
                ),
            ));
        }
        let mut bound = HashMap::new();
        for (key, expr) in &inst.params {
            if !def.params.iter().any(|(k, _)| k == key) {
                return Err(self.error(
                    ErrorKind::UnknownParameter,
                    expr.span,
                    format!("'{key}' is not a parameter of subcircuit '{}'", def.name),
                ));
            }
            bound.insert(
                key.clone(),
                expr.eval(caller, self.deck.sources.file(expr.span.file))?,
            );
        }
        let defaults: Vec<(String, Expr)> = def
            .params
            .iter()
            .filter(|(k, _)| !bound.contains_key(k))
            .cloned()
            .collect();
        let locals = self.resolve_assignments(&defaults, &bound, &self.global_params)?;
        let body_params: Vec<(String, Expr)> = def
            .body
            .iter()
            .filter_map(|s| match s {
                Statement::Param(card) => Some(card.assignments.iter().cloned()),
                _ => None,
            })
            .flatten()
            .collect();
        let locals = self.resolve_assignments(&body_params, &locals, &self.global_params)?;
        let globals = self.global_params.clone();
        let scope = Scope {
            locals: &locals,
            globals: &globals,
        };
        let child_path = format!("{path}{}.", inst.name);
        let nested_context = format!("{qualified}.");
        let child_ports: HashMap<String, String> = def
            .nodes
            .iter()
            .cloned()
            .zip(inst.nodes.iter())
            .map(|(formal, actual)| (formal, self.map_node(actual, path, ports)))
            .collect();
        stack.push(qualified.clone());
        for statement in &def.body {
            if let Statement::Element(element) = statement {
                self.flatten_element(
                    element,
                    &child_path,
                    &scope,
                    &nested_context,
                    stack,
                    &child_ports,
                )?;
            }
        }
        stack.pop();
        Ok(())
    }

    fn resolve_references(&mut self) -> Result<()> {
        let pending = std::mem::take(&mut self.sensing);
        for (index, path, bare, span) in pending {
            let found = self.search_scopes(&path, &bare, |e| {
                matches!(e, FlatElement::VoltageSource { .. })
            });
            let Some(found) = found else {
                return Err(self.error(
                    ErrorKind::UnknownVoltageSource,
                    span,
                    format!("no voltage source '{bare}' is visible from '{path}'"),
                ));
            };
            match &mut self.elements[index] {
                FlatElement::Ccvs { sensing, .. } | FlatElement::Cccs { sensing, .. } => {
                    *sensing = found
                }
                _ => {}
            }
        }
        let pending = std::mem::take(&mut self.couplings);
        for (index, path, l1, l2, span) in pending {
            let mut resolved = Vec::new();
            for bare in [l1, l2] {
                let found =
                    self.search_scopes(&path, &bare, |e| matches!(e, FlatElement::Inductor { .. }));
                let Some(found) = found else {
                    return Err(self.error(
                        ErrorKind::UnknownInductor,
                        span,
                        format!("no inductor '{bare}' is visible from '{path}'"),
                    ));
                };
                resolved.push(found);
            }
            if let FlatElement::Coupling {
                inductor1,
                inductor2,
                ..
            } = &mut self.elements[index]
            {
                *inductor1 = resolved.remove(0);
                *inductor2 = resolved.remove(0);
            }
        }
        Ok(())
    }

    /// Resolves `bare` as seen from instance path `path`: the path's own
    /// scope first, then each enclosing instance, then the top level.
    fn search_scopes(
        &self,
        path: &str,
        bare: &str,
        accept: impl Fn(&FlatElement) -> bool,
    ) -> Option<String> {
        let mut prefix = path;
        loop {
            let candidate = format!("{prefix}{bare}");
            if let Some(element) = self.elements.iter().find(|e| e.matches_name(&candidate)) {
                return accept(element).then(|| element.name().to_owned());
            }
            if prefix.is_empty() {
                return None;
            }
            prefix = match prefix.trim_end_matches('.').rfind('.') {
                Some(i) => &prefix[..=i],
                None => "",
            };
        }
    }
}
