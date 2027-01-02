//! Expansion: evaluate parameters and instantiate subcircuits.
//!
//! [`expand`] turns a [`Deck`] into a [`FlatCircuit`] in which every value
//! is a number and every subcircuit instance is replaced by its body, the
//! way ngspice does it before assembly:
//!
//! * top-level `.param` cards are evaluated first, using the last
//!   assignment to each name. A parameter may refer to one defined later;
//! * the parameters of an `X` instance are the subcircuit's formal
//!   parameters and the `.param` cards of its body, resolved together. An
//!   explicit `name=value` replaces either definition of its name, and a
//!   body assignment replaces a formal default;
//! * node `0` and the nodes of `.global` keep their names; every other node
//!   of an instance is prefixed with the instance path, `x1.n`, `x1.x2.n`;
//! * element names get the same prefix, so `x1.r1` is unique.
//!
//! Parameter lookup starts in the current instance, then searches each
//! enclosing instance, nearest first, and finally the top level.
//!
//! A subcircuit that instantiates itself is an error, as is a value that
//! evaluates to infinity or not-a-number.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::error::{Error, ErrorKind, Result};
use crate::expr::{parse_at, scan_number, Expr, ExprKind, ParamScope};
use crate::source::{SourceMap, Span};

/// Maximum depth of nested subcircuit instances.
pub const MAX_EXPANSION_DEPTH: usize = 100;

/// A deck with every parameter evaluated and every subcircuit instantiated.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatCircuit {
    pub elements: Vec<FlatElement>,
    /// The nodes named by `.global`, in order.
    pub global_nodes: Vec<String>,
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
        /// AC magnitude and phase in degrees.
        ac: Option<(f64, f64)>,
        waveform: Option<FlatWaveform>,
    },
    CurrentSource {
        name: String,
        n_plus: String,
        n_minus: String,
        dc: f64,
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

/// The last assignment to each name, in the order those assignments appear,
/// and the set of their names.
fn last_assignments<'e>(
    assignments: impl DoubleEndedIterator<Item = &'e (String, Expr)>,
) -> (Vec<&'e (String, Expr)>, HashSet<&'e str>) {
    let mut names = HashSet::new();
    let mut last: Vec<_> = assignments
        .rev()
        .filter(|(name, _)| names.insert(name.as_str()))
        .collect();
    last.reverse();
    (last, names)
}

/// The `name=value` assignments of the `.param` cards among `statements`.
fn param_assignments(statements: &[Statement]) -> impl DoubleEndedIterator<Item = &(String, Expr)> {
    statements.iter().flat_map(|s| match s {
        Statement::Param(card) => card.assignments.as_slice(),
        _ => &[],
    })
}

/// The text that decides when a subcircuit parameter is bound: the value as
/// written in the source, or as printed if the deck was edited since.
///
/// The expression tree loses redundant parentheses, a leading `+` and
/// blanks inside the braces, and all of them affect the order in ngspice-47.
/// The expander and the printer share this text so that a printed deck
/// expands as the original does.
pub(crate) fn parameter_text<'a>(expr: &Expr, sources: &'a SourceMap) -> Cow<'a, str> {
    written_value(expr, sources).map_or_else(|| Cow::Owned(expr.to_string()), Cow::Borrowed)
}

/// Everything between the braces around `expr`, or its own text without
/// braces. `None` if that text does not parse to `expr`.
fn written_value<'a>(expr: &Expr, sources: &'a SourceMap) -> Option<&'a str> {
    let span = expr.span;
    let source = &sources.files().get(span.file as usize)?.text;
    let (mut start, mut end) = (span.start as usize, span.end as usize);
    // The span omits a leading `+`, and a `-` after it.
    let before = source
        .get(..start)?
        .trim_end_matches(|c: char| c.is_ascii_whitespace() || matches!(c, '+' | '-'));
    let after = source.get(end..)?;
    let close = after.trim_start();
    if before.ends_with('{') && close.starts_with('}') {
        start = before.len();
        end += after.len() - close.len();
    }
    let text = source.get(start..end)?;
    let current = match parse_at(text, span.file, start) {
        Ok(written) => written == *expr,
        Err(_) => false,
    };
    current.then_some(text)
}

/// ngspice-47 moves values starting with a number, after at most one sign,
/// to the front even in `{4>g}`, but leaves `{+-5}`, `{4>=g}`, `{(4>g)}` and
/// `{4>g }` in place.
/// See the measured cases in `tests/probes/subckt_parameter_collisions.sp`.
pub(crate) fn binds_early(text: &str) -> bool {
    // The `+` of a continuation line is not a sign.
    let mut lines = text.split('\n');
    let mut joined = lines.next().unwrap_or_default().to_string();
    for line in lines {
        let line = line.trim_start();
        joined.push(' ');
        joined.push_str(line.strip_prefix('+').unwrap_or(line));
    }
    let text = joined.trim_start();
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text).trim_start();
    let Some((_, end)) = scan_number(unsigned, 0) else {
        return false;
    };
    // A sign in the leading number's exponent is part of the number.
    !text.ends_with(char::is_whitespace)
        && !unsigned[end..].contains(['+', '-', '*', '/', '^', '=', '(', '{'])
}

/// Whether `expr` reads a parameter for which `wanted` holds.
fn reads(expr: &Expr, wanted: impl Fn(&str) -> bool) -> bool {
    let mut found = false;
    expr.walk(&mut |e| {
        if let ExprKind::Ident(read) = &e.kind {
            found |= wanted(read);
        }
    });
    found
}

/// The definitions of `def`, in its header or body, that read `temper` or
/// the name of another such definition.
///
/// ngspice-47 takes these out of the call and substitutes their expressions
/// wherever the name is used, so they see the final values and win over
/// every other value of the name.
fn temper_definitions(def: &SubcktDef) -> Vec<&Expr> {
    let mut names = HashSet::from(["temper"]);
    let mut pending: Vec<_> = def
        .params
        .iter()
        .chain(param_assignments(&def.body))
        .collect();
    let mut found = Vec::new();
    loop {
        let known = found.len();
        pending.retain(|(name, value)| {
            let deferred = reads(value, |read| names.contains(read));
            if deferred {
                names.insert(name);
                found.push(value);
            }
            !deferred
        });
        if found.len() == known {
            return found;
        }
    }
}

/// The dependency level of the definition of `name`: 0 when it reads no
/// other name in `names`, otherwise one more than the highest level it
/// reads. The error is the first name it reads that has no level yet.
fn level<'e>(
    name: &str,
    definition: &'e Expr,
    names: &HashSet<&str>,
    levels: &HashMap<&str, usize>,
) -> std::result::Result<usize, &'e str> {
    let mut level = Ok(0);
    definition.walk(&mut |e| {
        if let ExprKind::Ident(read) = &e.kind {
            if read != name && names.contains(read.as_str()) {
                level = level.and_then(|highest: usize| match levels.get(read.as_str()) {
                    Some(below) => Ok(highest.max(below + 1)),
                    None => Err(read.as_str()),
                });
            }
        }
    });
    level
}

/// Expands `deck`.
pub fn expand(deck: &Deck) -> Result<FlatCircuit> {
    let mut expander = Expander {
        deck,
        subckts: HashMap::new(),
        early: HashSet::new(),
        deferred: HashSet::new(),
        globals: Vec::new(),
        elements: Vec::new(),
        names: HashSet::new(),
        sensing: Vec::new(),
        couplings: Vec::new(),
    };
    expander.collect_subckts(&deck.statements, "")?;
    expander.classify_parameters();
    for statement in &deck.statements {
        if let Statement::Global(card) = statement {
            for node in &card.nodes {
                if !expander.globals.contains(node) {
                    expander.globals.push(node.clone());
                }
            }
        }
    }
    let scope = expander.resolve_globals()?;
    for statement in &deck.statements {
        if let Statement::Element(element) = statement {
            expander.flatten_element(element, "", &scope, "", &mut Vec::new(), &HashMap::new())?;
        }
    }
    expander.resolve_references()?;
    Ok(FlatCircuit {
        elements: expander.elements,
        global_nodes: expander.globals,
    })
}

/// An instance borrows its caller's resolved bindings. The top-level
/// parameter map is the last scope in the chain.
struct Scope<'a> {
    locals: &'a HashMap<String, f64>,
    parent: &'a dyn ParamScope,
}

impl ParamScope for Scope<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.locals
            .lookup(name)
            .or_else(|| self.parent.lookup(name))
    }
}

struct Expander<'a> {
    deck: &'a Deck,
    /// Every subcircuit definition by qualified name: `s`, `s.inner`.
    subckts: HashMap<String, &'a SubcktDef>,
    /// The parameter values of `deck` that a call binds first, by address:
    /// see [`binds_early`].
    early: HashSet<*const Expr>,
    /// The definitions a call evaluates last, by address: see
    /// [`temper_definitions`].
    deferred: HashSet<*const Expr>,
    globals: Vec<String>,
    elements: Vec<FlatElement>,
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

    fn eval(&self, expr: &Expr, scope: &dyn ParamScope) -> Result<f64> {
        expr.eval(scope, self.deck.sources.file(expr.span.file))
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
        expr.map(|e| self.finite(self.eval(e, scope)?, e, what))
            .transpose()
    }

    /// Evaluates the last top-level assignment to each name, in order. A
    /// reference to a pending name waits for its value. Assignments with
    /// unresolved dependencies are retried until no assignment succeeds.
    fn resolve_globals(&self) -> Result<HashMap<String, f64>> {
        let mut values = HashMap::new();
        let (mut pending, _) = last_assignments(param_assignments(&self.deck.statements));
        while !pending.is_empty() {
            let remaining = pending.len();
            let mut first_error = None;
            pending.retain(|(name, expr)| match self.eval(expr, &values) {
                Ok(value) => {
                    values.insert(name.clone(), value);
                    false
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                    true
                }
            });
            if pending.len() == remaining {
                return Err(first_error.expect("each pending assignment failed"));
            }
        }
        Ok(values)
    }

    /// Order the surviving definitions by dependency level, preserving
    /// their input order within each level. No values are evaluated yet.
    fn ordered_definitions<'e>(
        &self,
        assignments: impl DoubleEndedIterator<Item = &'e (String, Expr)>,
    ) -> Result<Vec<&'e (String, Expr)>> {
        let (mut definitions, names) = last_assignments(assignments);
        let mut levels = HashMap::new();
        while levels.len() < definitions.len() {
            let known = levels.len();
            let mut first_wait = None;
            for (name, definition) in &definitions {
                if levels.contains_key(name.as_str()) {
                    continue;
                }
                match level(name, definition, &names, &levels) {
                    Ok(level) => {
                        levels.insert(name.as_str(), level);
                    }
                    Err(read) => {
                        first_wait.get_or_insert((name, definition, read));
                    }
                }
            }
            if let (true, Some((name, definition, read))) = (levels.len() == known, first_wait) {
                return Err(self.error(
                    ErrorKind::UndefinedParameter,
                    definition.span,
                    format!(
                        "parameter '{name}' reads '{read}', \
                         which a circular definition leaves undefined"
                    ),
                ));
            }
        }
        definitions.sort_by_key(|(name, _)| levels[name.as_str()]);
        Ok(definitions)
    }

    /// Resolve one call as measured on ngspice-47 in
    /// `tests/probes/subckt_parameter_collisions.sp`.
    fn resolve_instance(
        &self,
        def: &SubcktDef,
        inst: &SubcktInstance,
        caller: &dyn ParamScope,
    ) -> Result<HashMap<String, f64>> {
        let mut explicit = HashMap::new();
        for (key, expr) in &inst.params {
            if !def.params.iter().any(|(k, _)| k == key) {
                return Err(self.error(
                    ErrorKind::UnknownParameter,
                    expr.span,
                    format!("'{key}' is not a parameter of subcircuit '{}'", def.name),
                ));
            }
            explicit.insert(key.as_str(), expr);
        }

        // Order the header on its own first. A body assignment cannot
        // repair a header cycle, and ties in the second pass inherit the
        // order established by the first.
        let header = self.ordered_definitions(def.params.iter())?;
        let (mut deferred, mut definitions): (Vec<_>, Vec<_>) =
            header.into_iter().partition(|d| self.is_deferred(d));
        let (deferred_body, body): (Vec<_>, Vec<_>) =
            param_assignments(&def.body).partition(|d| self.is_deferred(d));
        if !body.is_empty() {
            definitions = self.ordered_definitions(definitions.into_iter().chain(body))?;
        }
        if !deferred_body.is_empty() {
            deferred = self.ordered_definitions(deferred.into_iter().chain(deferred_body))?;
        }
        for (name, value) in &deferred {
            if reads(value, |read| read == name) {
                return Err(self.error(
                    ErrorKind::UndefinedParameter,
                    value.span,
                    format!("parameter '{name}' depends on 'temper' and cannot read itself"),
                ));
            }
        }

        // Substitute in place before moving early values to the front,
        // last first. Each expression sees the bindings made so far and
        // falls back to the caller for the rest.
        let (early, rest): (Vec<_>, Vec<_>) = definitions
            .into_iter()
            .map(|(name, definition)| {
                let value = explicit.get(name.as_str()).copied();
                (name, value.unwrap_or(definition))
            })
            .partition(|(_, value)| self.early.contains(&std::ptr::from_ref(*value)));
        // An explicit value does not replace a deferred definition.
        let deferred = deferred.into_iter().map(|(name, value)| (name, value));
        let mut values = HashMap::new();
        for (name, expr) in early.into_iter().rev().chain(rest).chain(deferred) {
            let scope = Scope {
                locals: &values,
                parent: caller,
            };
            let value = self.eval(expr, &scope)?;
            values.insert(name.clone(), value);
        }
        Ok(values)
    }

    fn is_deferred(&self, (_, value): &(String, Expr)) -> bool {
        self.deferred.contains(&std::ptr::from_ref(value))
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

    /// Finds the values that calls bind first and the definitions they
    /// evaluate last. [`parameter_text`] runs the recursive expression
    /// parser, so this visits each value once, before expansion descends
    /// into nested instances.
    fn classify_parameters(&mut self) {
        let deck = self.deck;
        let bodies = self.subckts.values().map(|def| def.body.as_slice());
        let calls = bodies
            .clone()
            .chain([deck.statements.as_slice()])
            .flatten()
            .filter_map(|statement| match statement {
                Statement::Element(Element::SubcktInstance(inst)) => Some(&inst.params),
                _ => None,
            });
        self.deferred = self
            .subckts
            .values()
            .flat_map(|def| temper_definitions(def))
            .map(std::ptr::from_ref)
            .collect();
        self.early = self
            .subckts
            .values()
            .map(|def| &def.params)
            .chain(calls)
            .flatten()
            .chain(bodies.flat_map(param_assignments))
            .map(|(_, value)| value)
            .filter(|value| binds_early(&parameter_text(value, &deck.sources)))
            .map(std::ptr::from_ref)
            .collect();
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

    /// The flat name of `node` as written inside an instance at `path`:
    /// a formal port takes the actual node it was connected to, ground and
    /// global nodes keep their names, everything else is prefixed.
    fn map_node(&self, node: &str, path: &str, ports: &HashMap<String, String>) -> String {
        if let Some(actual) = ports.get(node) {
            return actual.clone();
        }
        if node == "0" || self.globals.iter().any(|g| g == node) {
            node.to_string()
        } else {
            format!("{path}{node}")
        }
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
        scope: &dyn ParamScope,
        context: &str,
        stack: &mut Vec<String>,
        ports: &HashMap<String, String>,
    ) -> Result<()> {
        let span = element.span();
        match element {
            Element::SubcktInstance(inst) => {
                self.instantiate(inst, path, scope, context, stack, ports)
            }
            Element::Resistor(r) => {
                let ohms = self.finite(self.eval(&r.value, scope)?, &r.value, "resistor value")?;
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
                    self.finite(self.eval(&l.value, scope)?, &l.value, "inductor value")?;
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
                let farads =
                    self.finite(self.eval(&c.value, scope)?, &c.value, "capacitor value")?;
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
                    Some(expr) => self.finite(self.eval(expr, scope)?, expr, "DC value")?,
                    None => 0.0,
                };
                let ac = match &s.ac {
                    Some(spec) => {
                        let magnitude = self.finite(
                            self.eval(&spec.magnitude, scope)?,
                            &spec.magnitude,
                            "AC magnitude",
                        )?;
                        let phase = match &spec.phase {
                            Some(p) => self.finite(self.eval(p, scope)?, p, "AC phase")?,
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
                let flat = FlatElement::VoltageSource {
                    name,
                    n_plus,
                    n_minus,
                    dc,
                    ac,
                    waveform,
                };
                let flat = if matches!(element, Element::VoltageSource(_)) {
                    flat
                } else {
                    match flat {
                        FlatElement::VoltageSource {
                            name,
                            n_plus,
                            n_minus,
                            dc,
                            ac,
                            waveform,
                        } => FlatElement::CurrentSource {
                            name,
                            n_plus,
                            n_minus,
                            dc,
                            ac,
                            waveform,
                        },
                        other => other,
                    }
                };
                self.elements.push(flat);
                Ok(())
            }
            Element::Vcvs(c) | Element::Vccs(c) => {
                let gain = self.finite(self.eval(&c.gain, scope)?, &c.gain, "gain")?;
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
                let gain = self.finite(self.eval(&s.gain, scope)?, &s.gain, "gain")?;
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
                let factor = self.finite(self.eval(&k.k, scope)?, &k.k, "coupling factor")?;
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
        scope: &dyn ParamScope,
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
                v1: self.finite(self.eval(v1, scope)?, v1, "pulse v1")?,
                v2: self.finite(self.eval(v2, scope)?, v2, "pulse v2")?,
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
                vo: self.finite(self.eval(vo, scope)?, vo, "sin vo")?,
                va: self.finite(self.eval(va, scope)?, va, "sin va")?,
                freq: opt(freq.as_ref(), "sin freq")?,
                td: opt(td.as_ref(), "sin td")?,
                theta: opt(theta.as_ref(), "sin theta")?,
                phase: opt(phase.as_ref(), "sin phase")?,
            },
            Waveform::Pwl { points } => {
                let mut flat = Vec::with_capacity(points.len());
                for (t, v) in points {
                    let t = self.finite(self.eval(t, scope)?, t, "pwl time")?;
                    let v = self.finite(self.eval(v, scope)?, v, "pwl value")?;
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
                v1: self.finite(self.eval(v1, scope)?, v1, "exp v1")?,
                v2: self.finite(self.eval(v2, scope)?, v2, "exp v2")?,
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
        caller: &dyn ParamScope,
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
        let locals = self.resolve_instance(def, inst, caller)?;
        let scope = Scope {
            locals: &locals,
            parent: caller,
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
            if let Some(element) = self.elements.iter().find(|e| e.name() == candidate) {
                return accept(element).then_some(candidate);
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
