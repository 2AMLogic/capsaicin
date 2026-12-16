//! Resolving an instance to its model bin and parameter set.
//!
//! An instance names a subcircuit (an `X` line) or a model family (an `M`
//! line). The resolver binds the instance's parameters over the
//! subcircuit's defaults, follows nested subcircuit calls until it meets a
//! MOSFET, scales the MOSFET's dimensions by the library's `.option scale`,
//! picks the bin of the model family for its `l` and `w`, and evaluates the
//! bin's card in the scope of the subcircuit the MOSFET sits in.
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

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::ast::{Element, Param, ParamValue};
use crate::error::{Error, Location};
use crate::expr::{Expr, Scope as ExprScope, Value};
use crate::library::{Family, Library, ScopeId, SharedCard};

/// How far outside its stated bounds a bin still matches in ngspice's
/// default mode, in metres.
pub const BIN_EDGE_TOLERANCE: f64 = 1e-9;

/// How far outside its stated bounds, relative to the bound, a bin still
/// matches for a literal size on a subcircuit instance line under HSPICE
/// compatibility: between 1e-14 m and 1e-13 m at sky130's 1 µm edge.
const LITERAL_EDGE_TOLERANCE: f64 = 1e-8;

/// Which of ngspice's two ways of picking a bin to follow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

/// The MOSFET-line parameters that `.option scale` scales, by the power of
/// the scale they carry. `sa`, `sb` and `sd` are the stress-proximity
/// lengths; ngspice scales them with `l` and `w` (measured: sky130's
/// `nfet_g5v0d16v0` passes `sa = 0.28` and reports `2.8e-7`).
const SCALED_BY_LENGTH: [&str; 5] = ["l", "w", "sa", "sb", "sd"];
const SCALED_BY_AREA: [&str; 2] = ["ad", "as"];
const SCALED_BY_PERIMETER: [&str; 2] = ["pd", "ps"];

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
        let name = name.to_ascii_lowercase();
        self.params.retain(|(n, _)| *n != name);
        self.params.push((name, value));
        self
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
        let lower = name.to_ascii_lowercase();
        self.params
            .iter()
            .find(|(n, _)| **n == lower)
            .map(|(_, v)| *v)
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
    /// The MOSFET's element name inside the library; empty for an `M`
    /// line.
    pub mos: String,
    /// The model family the MOSFET names.
    pub family: String,
    /// The model card selected.
    pub bin: String,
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
    /// value it took: written on the card or the MOSFET line, or reached
    /// through a parameter of the subcircuit or of a call on the way, as
    /// gf180mcu's `fets_mm` reaches its `mis_vth`. A mismatch term that a
    /// global switches off by multiplying it by zero, as sky130's `tt`
    /// corner does, leaves the values deterministic, and this is `false`.
    pub statistical: bool,
    /// Elements met in the wrappers that are not the MOSFET, as
    /// `letter:name`, in the order met.
    pub wrapper: Vec<String>,
    /// Where the MOSFET line was written, or the card for an `M` line.
    pub location: Location,
}

impl ResolvedInstance {
    /// ngspice's name for the MOSFET when the top-level instance is
    /// called `top`: `m.x1.msky130...` inside a wrapper, `top` itself
    /// for an `M` line.
    pub fn ngspice_name(&self, top: &str) -> String {
        if self.calls.is_empty() && self.mos.is_empty() {
            return top.to_owned();
        }
        let mut name = String::from("m.");
        name.push_str(top);
        for call in &self.calls {
            name.push('.');
            name.push_str(call);
        }
        name.push('.');
        name.push_str(&self.mos);
        name
    }

    pub fn param(&self, name: &str) -> Option<f64> {
        self.params.get(name).copied()
    }

    pub fn instance_param(&self, name: &str) -> Option<f64> {
        self.instance_params.get(name).copied()
    }
}

pub(crate) fn resolve(lib: &Library, instance: &Instance) -> Result<ResolvedInstance, Error> {
    let name = instance.name.to_ascii_lowercase();
    let passed: Vec<Passed> = instance
        .params
        .iter()
        .map(|(n, v)| Passed {
            name: n.to_ascii_lowercase().into_boxed_str(),
            value: ParamValue::Num(*v),
            literal: true,
            shifted: None,
        })
        .collect();
    let nowhere = Location::default();
    let wants_subckt = matches!(instance.kind, ResolveKind::Auto | ResolveKind::Subckt);
    let wants_mos = matches!(instance.kind, ResolveKind::Auto | ResolveKind::Mos);
    let subckt = wants_subckt
        .then(|| lib.find_subckt(ScopeId::ROOT, &name))
        .flatten();
    let family = wants_mos
        .then(|| lib.find_family(ScopeId::ROOT, &name))
        .flatten();
    let mut resolved = match (subckt, family) {
        (Some(id), _) => {
            let mut walk = Walk {
                lib,
                path: Vec::new(),
                calls: Vec::new(),
                wrapper: Vec::new(),
                multiplier: (1.0, None),
                multiplier_supplied: false,
            };
            walk.subckt(id, &passed)?
                .ok_or_else(|| Error::new(format!("subcircuit `{name}` holds no MOSFET")))?
        }
        (None, Some((_, family))) => {
            let bindings = Bindings::new(lib);
            let line: Vec<Param> = passed
                .iter()
                .map(|p| Param {
                    name: p.name.clone(),
                    value: p.value.clone(),
                    location: nowhere.clone(),
                })
                .collect();
            mos(
                lib,
                ScopeId::ROOT,
                family,
                MosLine {
                    params: &line,
                    location: None,
                    who: "the MOSFET line",
                    multiplier: (1.0, None),
                    sizes_literal: true,
                },
                &bindings,
            )?
        }
        (None, None) => {
            return Err(Error::new(format!(
                "`{}` is neither a subcircuit nor a model family in this library",
                instance.name
            )))
        }
    };
    resolved.device = name;
    Ok(resolved)
}

/// A parameter bound for a subcircuit call: its value, and whether it was
/// a bare number on the call's line, which ngspice's HSPICE mode treats
/// differently from an expression when it picks a bin.
#[derive(Clone)]
struct Passed {
    name: Box<str>,
    value: ParamValue,
    literal: bool,
    /// The value with every draw it depends on shifted, when it has one.
    shifted: Option<f64>,
}

/// The subcircuits walked through to the MOSFET.
struct Walk<'a> {
    lib: &'a Library,
    path: Vec<Box<str>>,
    calls: Vec<Box<str>>,
    wrapper: Vec<Box<str>>,
    /// The product of the multipliers of the calls on the way: an `m` on
    /// a subcircuit call whose subcircuit does not declare `m`, which
    /// ngspice applies to every device inside.
    multiplier: Bound,
    /// Whether a call on the way supplied `m` itself. ngspice lets the
    /// outermost such `m` override an implicit multiplier of a nested
    /// call, so a draw in the nested one never reaches the device.
    multiplier_supplied: bool,
}

impl Walk<'_> {
    /// Resolves a subcircuit call with `passed` bound over its defaults.
    /// `None` when the subcircuit holds no MOSFET.
    fn subckt(
        &mut self,
        id: ScopeId,
        passed: &[Passed],
    ) -> Result<Option<ResolvedInstance>, Error> {
        let lib = self.lib;
        let scope = lib.scope(id);
        if self.path.len() >= MAX_DEPTH {
            return Err(Error::new(format!(
                "subcircuit calls nest more than {MAX_DEPTH} deep at `{}`",
                scope.name
            )));
        }
        let declares_m = scope.params.iter().any(|p| &*p.name == "m");
        let (call_m, passed) = split_multiplier(passed, declares_m, &scope.name)?;
        let parent_multiplier = self.multiplier;
        let parent_supplied = self.multiplier_supplied;
        if let Some((m, shifted)) = call_m {
            // The nominal product is kept (issue #147 tracks it); only
            // the draw is dropped under an outer explicit `m`.
            let shifted = if parent_supplied { None } else { shifted };
            self.multiplier = multiply(parent_multiplier, (m, shifted));
            self.multiplier_supplied = true;
        }
        let found = self.subckt_body(id, &passed);
        self.multiplier = parent_multiplier;
        self.multiplier_supplied = parent_supplied;
        found
    }

    fn subckt_body(
        &mut self,
        id: ScopeId,
        passed: &[Passed],
    ) -> Result<Option<ResolvedInstance>, Error> {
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
        let bindings = Bindings::new(lib);
        for param in &scope.params {
            let bound = match passed.iter().find(|p| p.name == param.name) {
                Some(Passed {
                    value: ParamValue::Num(v),
                    shifted,
                    ..
                }) => (*v, *shifted),
                _ => bindings.eval_pair(&param.value, &param.location)?,
            };
            bindings
                .bound
                .borrow_mut()
                .insert(param.name.clone(), bound);
        }
        self.path.push(scope.name.clone());
        let mut found = None;
        for element in &scope.elements {
            match element.kind() {
                'm' => {
                    found = Some(self.mosfet(id, element, passed, &bindings)?);
                    break;
                }
                'x' => {
                    let nested = self.call(id, element, &bindings)?;
                    if let Some(out) = nested {
                        found = Some(out);
                        break;
                    }
                }
                _ => self
                    .wrapper
                    .push(format!("{}:{}", element.kind(), element.name).into()),
            }
        }
        if found.is_none() {
            self.path.pop();
        }
        Ok(found)
    }

    /// Follows one subcircuit call: `None` when the callee holds no
    /// MOSFET, or holds one that this call does not reach.
    fn call(
        &mut self,
        id: ScopeId,
        element: &Element,
        bindings: &Bindings<'_>,
    ) -> Result<Option<ResolvedInstance>, Error> {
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
        if self.lib.mos_below(callee, &mut Vec::new()).is_none() {
            self.wrapper.push(format!("x:{}", element.name).into());
            return Ok(None);
        }
        let mut passed = Vec::with_capacity(element.params.len());
        for param in &element.params {
            let (number, shifted) = bindings.eval_pair(&param.value, &param.location)?;
            passed.push(Passed {
                name: param.name.clone(),
                value: ParamValue::Num(number),
                shifted,
                literal: matches!(param.value, ParamValue::Num(_)),
            });
        }
        self.calls.push(element.name.clone());
        let nested = self.subckt(callee, &passed)?;
        if nested.is_none() {
            self.calls.pop();
        }
        Ok(nested)
    }

    fn mosfet(
        &self,
        id: ScopeId,
        element: &Element,
        passed: &[Passed],
        bindings: &Bindings<'_>,
    ) -> Result<ResolvedInstance, Error> {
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
            },
            bindings,
        )?;
        out.path = self.path.iter().map(|s| s.to_string()).collect();
        out.calls = self.calls.iter().map(|s| s.to_string()).collect();
        out.mos = element.name.to_string();
        out.wrapper = self.wrapper.iter().map(|s| s.to_string()).collect();
        Ok(out)
    }
}

/// A bound parameter's value, and its value with every draw it depends on
/// shifted when it has one.
type Bound = (f64, Option<f64>);

/// Multiply the nominal factors together and, if either carries a draw,
/// multiply the factors from the shifted evaluation together as well.
fn multiply((a, a_shifted): Bound, (b, b_shifted): Bound) -> Bound {
    let shifted = match (a_shifted, b_shifted) {
        (None, None) => None,
        (left, right) => Some(left.unwrap_or(a) * right.unwrap_or(b)),
    };
    (a * b, shifted)
}

/// The parameters bound in the subcircuit a MOSFET sits in, over the
/// library's global parameters.
struct Bindings<'a> {
    lib: &'a Library,
    bound: RefCell<BTreeMap<Box<str>, Bound>>,
}

impl<'a> Bindings<'a> {
    fn new(lib: &'a Library) -> Self {
        Self {
            lib,
            bound: RefCell::new(BTreeMap::new()),
        }
    }

    fn eval(&self, value: &ParamValue, at: &Location) -> Result<Value, Error> {
        let (number, shifted) = self.eval_pair(value, at)?;
        Ok(Value {
            number,
            statistical: shifted.is_some_and(|s| s != number),
        })
    }

    /// The value, and the value with every draw shifted when it depends on
    /// one.
    fn eval_pair(&self, value: &ParamValue, at: &Location) -> Result<Bound, Error> {
        let out = match value {
            ParamValue::Num(n) => (*n, None),
            ParamValue::Expr(text) => Expr::parse(text)
                .and_then(|e| e.eval_pair(self, 27.0))
                .map_err(|e| Error::new(format!("{}` `{text}`", e.message())).at(at.clone()))?,
        };
        if !out.0.is_finite() {
            return Err(Error::new(format!(
                "`{}` does not evaluate to a finite number, but to {}",
                match value {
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
    fn lookup(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        if let Some((v, _)) = self.bound.borrow().get(lower.as_str()) {
            return Some(*v);
        }
        self.lib.globals().value(&lower).ok()
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        match self.bound.borrow().get(lower.as_str()) {
            Some((_, shifted)) => *shifted,
            None => self.lib.globals().shifted(&lower),
        }
    }
}

/// One MOSFET line to evaluate: its parameters, where it was written (or
/// `None` for an `M` line, whose errors then point at the family's first
/// card), how to name it in errors, the multiplier of the subcircuit calls
/// around it, and whether its `l` and `w` are literals.
struct MosLine<'a> {
    params: &'a [Param],
    location: Option<Location>,
    who: &'a str,
    multiplier: Bound,
    sizes_literal: bool,
}

/// Evaluates a MOSFET line on `family` and selects the bin.
fn mos(
    lib: &Library,
    owner: ScopeId,
    family: &Family,
    line: MosLine<'_>,
    bindings: &Bindings<'_>,
) -> Result<ResolvedInstance, Error> {
    let MosLine {
        params,
        location,
        who,
        multiplier,
        sizes_literal,
    } = line;
    let line_location = location.unwrap_or_else(|| first_card(lib, owner, family).location.clone());
    let mut instance_params = BTreeMap::new();
    let mut statistical = false;
    // An absent MOSFET-line `m` leaves the inherited multiplier intact.
    let mut m = multiplier;
    for param in params {
        if &*param.name == "m" {
            let line_m = bindings.eval_pair(&param.value, &param.location)?;
            m = multiply(multiplier, line_m);
            continue;
        }
        let Value {
            number,
            statistical: draw,
        } = bindings.eval(&param.value, &param.location)?;
        statistical |= draw;
        instance_params.insert(param.name.clone(), number);
    }
    let (nominal_m, shifted_m) = m;
    statistical |= shifted_m.is_some_and(|shifted| shifted != nominal_m);
    instance_params.insert("m".into(), nominal_m);
    let scale = lib.scale();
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
    let (Some(&l), Some(&w)) = (instance_params.get("l"), instance_params.get("w")) else {
        return Err(Error::new(format!("MOSFET `{who}` names no `l` or `w`")).at(line_location));
    };
    let nf = instance_params.get("nf").copied().unwrap_or(1.0);
    let (bin, card) = select_bin(
        lib,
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
        } = bindings.eval(&param.value, &param.location)?;
        statistical |= draw;
        params.insert(param.name.clone(), number);
    }
    Ok(ResolvedInstance {
        device: family.name.to_string(),
        path: Vec::new(),
        calls: Vec::new(),
        mos: String::new(),
        family: family.name.to_string(),
        bin: bin.to_owned(),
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
        location: line_location,
    })
}

/// Takes `m` out of a call's parameters when the subcircuit does not
/// declare it: ngspice reads it as the call's multiplier, not as a
/// parameter, and applies it to every device inside.
fn split_multiplier<'p>(
    passed: &'p [Passed],
    declares_m: bool,
    subckt: &str,
) -> Result<(Option<Bound>, Cow<'p, [Passed]>), Error> {
    let Some(index) = (!declares_m)
        .then(|| passed.iter().position(|p| &*p.name == "m"))
        .flatten()
    else {
        return Ok((None, Cow::Borrowed(passed)));
    };
    let argument = &passed[index];
    let ParamValue::Num(m) = argument.value else {
        return Err(Error::new(format!(
            "the multiplier of the call to `{subckt}` is not a number"
        )));
    };
    let mut rest = passed.to_vec();
    rest.remove(index);
    Ok((Some((m, argument.shifted)), Cow::Owned(rest)))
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
pub(crate) fn select_bin<'a>(
    lib: &'a Library,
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
    let models = &lib.scope(owner).models;
    let mut chosen: Option<(&Box<str>, &SharedCard)> = None;
    let mut best: Option<(f64, f64)> = None;
    let width = match rule {
        BinRule::Ngspice => w,
        BinRule::Hspice => w / nf,
    };
    for name in &family.bins {
        let card = &models[name];
        let bound = |key: &str| lib.card_number(card, key);
        let (lmin, lmax, wmin, wmax) = (bound("lmin"), bound("lmax"), bound("wmin"), bound("wmax"));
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
