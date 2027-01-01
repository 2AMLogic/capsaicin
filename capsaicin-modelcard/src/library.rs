//! Loading a SPICE library: `.include` and `.lib` expansion, subcircuit
//! bodies, model cards and parameters, each in the scope it was written in.
//!
//! A library is loaded from one or more entry points. An entry point is
//! either a whole file (`.include`) or one `.lib` section of a file. From
//! there the loader follows `.include` and `.lib "file" section` references
//! and collects:
//!
//! - `.model` cards, grouped into families by the name before a trailing
//!   `.N`, with each bin's `lmin`, `lmax`, `wmin` and `wmax`;
//! - `.subckt` definitions, with the ports and default parameters on the
//!   `.subckt` line and the `.param` statements in the body;
//! - `.param` statements, in order, as the library's global parameters;
//! - `.global` statements, whose nodes are shared across instances;
//! - `.option scale`, which sets the unit of the sizes on device lines.
//!
//! A relative reference is looked up where ngspice looks for an include
//! ([`IncludeSearch`]): in the working directory first and then in the
//! directory of every file read so far, in the order each was first read.
//! The loader looks up a file's `.include` chain before opening its
//! `.lib` references, then applies the definitions in card order.
//! The loader reads no deck, so the entry point takes its place and its
//! directory is the first of the files'.
//!
//! Definitions inside a `.subckt` body belong to that subcircuit: every
//! sky130 device carries its model family inside its wrapper, and three
//! wrappers reuse the name `sky130_fd_pr__nfet_20v0__base.0` for different
//! cards. A name is looked up in the subcircuit that uses it, then in the
//! subcircuits it is written in, then in the library.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use capsaicin_netlist::expr::{normalize_param_name, ThreeArgLimit};
use capsaicin_netlist::parser::IncludeSearch;

use crate::ast::{self, Arm, Element, ModelCard, Param, ParamValue, Statement};
use crate::error::{Error, Location};
use crate::expr::{Expr, Scope as ExprScope, Value};
use crate::resolve::{self, BinRule, Instance, ResolvedInstance};
use crate::wrapper::{self, WrapperDevice, WrapperDiode};

/// Identifies one scope in a loaded [`Library`]: the library itself, or a
/// subcircuit definition in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ScopeId(usize);

/// A `.model` card with the scope it was defined in.
pub(crate) type SharedCard = Arc<ModelCard>;

/// A family of model cards: one unbinned card, or the bins `base.0`,
/// `base.1`, ... in the order they were defined.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Family {
    pub name: Box<str>,
    pub bins: Vec<Box<str>>,
}

/// One scope: the library root, or a subcircuit body.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ScopeData {
    pub parent: Option<ScopeId>,
    /// The subcircuit's name; empty for the root.
    pub name: Box<str>,
    pub ports: Vec<Box<str>>,
    /// The `.subckt` line; [`Location::nowhere`] for the root.
    pub location: Location,
    /// `.param` statements in this scope; for a subcircuit these are its
    /// formal parameters with defaults, after the `.subckt` line's own.
    pub params: Vec<Param>,
    pub subckts: BTreeMap<Box<str>, ScopeId>,
    pub models: BTreeMap<Box<str>, SharedCard>,
    pub families: BTreeMap<Box<str>, Family>,
    pub elements: Vec<Element>,
    /// First conditional or function directive written directly in this scope.
    /// The single-device wrapper resolver evaluates neither guards nor functions.
    pub unsupported_wrapper_directive: Option<(Box<str>, Location)>,
    /// The first definition inside an `.if` block of the body, which the
    /// reader cannot make conditional: resolving the subcircuit fails there.
    pub conditional_definition: Option<Location>,
}

/// A loaded library.
#[derive(Debug)]
pub struct Library {
    scopes: Vec<ScopeData>,
    globals: Globals,
    global_nodes: Vec<GlobalNode>,
    scale: f64,
    bin_rule: BinRule,
    stats: LoadStats,
    warnings: Vec<Warning>,
}

/// What the loader read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadStats {
    /// Distinct files parsed, following every `.include` and `.lib`.
    pub files: usize,
    /// Logical statements in those files, including the skipped ones.
    pub statements: usize,
    /// `.model` cards collected.
    pub models: usize,
    /// `.subckt` definitions collected, at every nesting depth.
    pub subckts: usize,
    /// Parameters from `.param` statements, global and inside subcircuits.
    pub params: usize,
}

/// A definition the loader kept the first copy of, or a `.ends` or
/// `.endl` whose name is not the one it closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub message: String,
    pub location: Location,
}

/// One model card of a family, with its bin bounds in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Bin<'a> {
    pub name: &'a str,
    /// `nmos`, `pmos`, ...
    pub kind: &'a str,
    pub lmin: Option<f64>,
    pub lmax: Option<f64>,
    pub wmin: Option<f64>,
    pub wmax: Option<f64>,
    /// The card's `level`, when it states one.
    pub level: Option<f64>,
}

impl Bin<'_> {
    /// The centre of the bin, for a card that has both bounds on both
    /// axes.
    pub fn centre(&self) -> Option<(f64, f64)> {
        Some((
            0.5 * (self.lmin? + self.lmax?),
            0.5 * (self.wmin? + self.wmax?),
        ))
    }

    /// Whether `(l, w)` falls inside the bounds, inclusive.
    pub fn contains(&self, l: f64, w: f64) -> bool {
        low_is_met(l, self.lmin)
            && low_is_met(w, self.wmin)
            && high_is_met(l, self.lmax)
            && high_is_met(w, self.wmax)
    }
}

fn low_is_met(x: f64, low: Option<f64>) -> bool {
    low.is_none_or(|lo| x >= lo)
}

fn high_is_met(x: f64, high: Option<f64>) -> bool {
    high.is_none_or(|hi| x <= hi)
}

/// One MOSFET a library can resolve.
#[derive(Clone, Debug)]
pub struct MosDevice<'a> {
    /// The subcircuit to instantiate, or `""` when a top-level `M` line
    /// names [`family`](Self::family) directly.
    pub subckt: &'a str,
    /// The model family the MOSFET uses.
    pub family: &'a str,
    /// The subcircuits entered between `subckt` and the MOSFET, outermost
    /// first; empty when the MOSFET sits in `subckt` itself.
    pub wrappers: Vec<&'a str>,
    /// The bins of the family with their bounds, in definition order.
    pub bins: Vec<Bin<'a>>,
}

/// A read-only view of a `.subckt` definition.
#[derive(Clone, Copy, Debug)]
pub struct Subckt<'a> {
    lib: &'a Library,
    id: ScopeId,
}

impl<'a> Subckt<'a> {
    pub fn name(&self) -> &'a str {
        &self.lib.scopes[self.id.0].name
    }

    pub fn ports(&self) -> impl Iterator<Item = &'a str> + 'a {
        self.lib.scopes[self.id.0].ports.iter().map(|p| &**p)
    }

    /// The formal parameters, in order: the `name = value` words of the
    /// `.subckt` line, then the `.param` statements of the body. The value
    /// is `Some` for a plain number and `None` for an expression.
    pub fn params(&self) -> impl Iterator<Item = (&'a str, Option<f64>)> + 'a {
        self.lib.scopes[self.id.0]
            .params
            .iter()
            .map(|p| (&*p.name, plain_number(&p.value)))
    }

    pub fn param_names(&self) -> impl Iterator<Item = &'a str> + 'a {
        self.lib.scopes[self.id.0].params.iter().map(|p| &*p.name)
    }
}

/// Builds a library from entry points.
#[derive(Clone, Debug, Default)]
pub struct LibraryBuilder {
    entries: Vec<Entry>,
}

#[derive(Clone, Debug)]
enum Entry {
    Include(PathBuf),
    Section(PathBuf, String),
}

impl LibraryBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the whole file, as `.include` would.
    pub fn include(mut self, path: impl Into<PathBuf>) -> Self {
        self.entries.push(Entry::Include(path.into()));
        self
    }

    /// Reads one `.lib` section of the file, as `.lib "file" section` would.
    pub fn lib_section(mut self, path: impl Into<PathBuf>, section: impl Into<String>) -> Self {
        self.entries
            .push(Entry::Section(path.into(), section.into()));
        self
    }

    /// Reads the entry points.
    pub fn load(self) -> Result<Library, Error> {
        let mut loader = Loader::new();
        // Discover the directories of every whole-file entry's `.include`
        // chain first, as a deck does before it reads any `.lib` card.
        // Section entries are read afterwards, in entry order, so the
        // directory of one never shadows a later include entry's.
        let mut prepared = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            prepared.push(match entry {
                Entry::Include(path) => Some(loader.prepare(path, None)?),
                Entry::Section(..) => None,
            });
        }
        for (entry, prepared) in self.entries.iter().zip(prepared) {
            match (entry, prepared) {
                (_, Some(prepared)) => loader.apply(prepared)?,
                (Entry::Section(path, section), None) => {
                    let section = section.to_ascii_lowercase();
                    loader.read_section(path, &section)?
                }
                (Entry::Include(_), None) => unreachable!("an include entry is prepared"),
            }
        }
        loader.finish()
    }
}

impl Library {
    /// Reads the whole file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        LibraryBuilder::new().include(path.as_ref()).load()
    }

    /// Reads one `.lib` section of the file.
    pub fn load_section(path: impl AsRef<Path>, section: &str) -> Result<Self, Error> {
        LibraryBuilder::new()
            .lib_section(path.as_ref(), section)
            .load()
    }

    /// The `.lib` section names defined in `file`, in order of appearance.
    pub fn section_names(path: impl AsRef<Path>) -> Result<Vec<String>, Error> {
        let file: Arc<Path> = Arc::from(path.as_ref());
        Ok(read_file(&file)?
            .iter()
            .filter_map(|s| match s {
                Statement::LibStart(name, _) => Some(name.to_string()),
                _ => None,
            })
            .collect())
    }

    /// The unit of sizes on device lines, from `.option scale`; 1.0 unless
    /// the library sets it.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// How [`resolve`](Self::resolve) picks a bin; [`BinRule::Ngspice`]
    /// unless set otherwise.
    pub fn bin_rule(&self) -> BinRule {
        self.bin_rule
    }

    /// Sets how [`resolve`](Self::resolve) picks a bin.
    pub fn with_bin_rule(mut self, rule: BinRule) -> Self {
        self.bin_rule = rule;
        self
    }

    pub fn stats(&self) -> &LoadStats {
        &self.stats
    }

    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// The value of a global `.param`, resolved. Accepts the written
    /// spelling or the normalized name returned by [`Self::global_names`].
    pub fn global(&self, name: &str) -> Option<f64> {
        self.globals.resolved(&normalize_param_name(name))
    }

    /// The global `.param` names, normalized and sorted.
    pub fn global_names(&self) -> impl Iterator<Item = &str> {
        self.globals.names()
    }

    /// The subcircuits defined at the top level of the library.
    pub fn subckt_names(&self) -> impl Iterator<Item = &str> {
        self.root().subckts.keys().map(|k| &**k)
    }

    /// A top-level subcircuit definition.
    pub fn subckt(&self, name: &str) -> Option<Subckt<'_>> {
        let lower = name.to_ascii_lowercase();
        self.root()
            .subckts
            .get(lower.as_str())
            .map(|&id| Subckt { lib: self, id })
    }

    /// Every MOSFET the library can resolve: each subcircuit whose body
    /// holds a MOSFET, directly or through other subcircuits, and each
    /// model family a top-level `M` line can name.
    pub fn mos_devices(&self) -> Vec<MosDevice<'_>> {
        let mut devices = Vec::new();
        for family in self.root().families.values() {
            if self.family_is_mos(ScopeId::ROOT, family) {
                devices.push(MosDevice {
                    subckt: "",
                    family: &family.name,
                    wrappers: Vec::new(),
                    bins: self.bins(ScopeId::ROOT, family),
                });
            }
        }
        for (name, &id) in &self.root().subckts {
            if let Some((family, owner, wrappers)) = self.mos_below(id, &mut Vec::new()) {
                let bins = self.bins(owner, &self.scopes[owner.0].families[&family]);
                devices.push(MosDevice {
                    subckt: name,
                    family: &self.scopes[owner.0].families[&family].name,
                    wrappers,
                    bins,
                });
            }
        }
        devices
    }

    /// The family of the first MOSFET reached from subcircuit `id`: its
    /// name, the scope it is defined in, and the subcircuits entered on
    /// the way.
    pub(crate) fn mos_below(
        &self,
        id: ScopeId,
        seen: &mut Vec<ScopeId>,
    ) -> Option<(Box<str>, ScopeId, Vec<&str>)> {
        if seen.contains(&id) {
            return None;
        }
        seen.push(id);
        let mut found = None;
        for element in &self.scopes[id.0].elements {
            match element.kind() {
                kind @ ('m' | 'n') => {
                    let Some(target) = element.target.as_deref() else {
                        continue;
                    };
                    let Some((owner, family)) = self.find_family(id, target) else {
                        continue;
                    };
                    if kind == 'n' && !self.family_is_psp(owner, family) {
                        continue;
                    }
                    found = Some((family.name.clone(), owner, Vec::new()));
                    break;
                }
                'x' => {
                    let Some(target) = element.target.as_deref() else {
                        continue;
                    };
                    let Some(callee) = self.find_subckt(id, target) else {
                        continue;
                    };
                    if let Some((family, owner, mut wrappers)) = self.mos_below(callee, seen) {
                        wrappers.insert(0, &self.scopes[callee.0].name);
                        found = Some((family, owner, wrappers));
                        break;
                    }
                }
                _ => {}
            }
        }
        seen.pop();
        found
    }

    /// Whether an element is a PSP MOSFET: an `N` line, the letter ngspice
    /// gives every compiled model, on a PSP card.
    pub(crate) fn is_psp(&self, from: ScopeId, element: &Element) -> bool {
        element.kind() == 'n'
            && element
                .target
                .as_deref()
                .is_some_and(|target| self.is_psp_model(from, target))
    }

    /// Whether an element names a model that nothing in reach defines.
    pub(crate) fn is_undefined_model(&self, from: ScopeId, element: &Element) -> bool {
        element
            .target
            .as_deref()
            .is_some_and(|target| self.find_family(from, target).is_none())
    }

    /// Whether the family `target` names from scope `from` holds PSP cards.
    pub(crate) fn is_psp_model(&self, from: ScopeId, target: &str) -> bool {
        self.find_family(from, target)
            .is_some_and(|(owner, family)| self.family_is_psp(owner, family))
    }

    fn family_is_psp(&self, owner: ScopeId, family: &Family) -> bool {
        family.bins.iter().any(|b| {
            matches!(
                &*self.scopes[owner.0].models[b].kind,
                "psp103va" | "pspnqs103va"
            )
        })
    }

    fn family_is_mos(&self, owner: ScopeId, family: &Family) -> bool {
        family
            .bins
            .iter()
            .any(|b| is_mos(&self.scopes[owner.0].models[b].kind))
    }

    fn bins<'a>(&'a self, owner: ScopeId, family: &'a Family) -> Vec<Bin<'a>> {
        family
            .bins
            .iter()
            .map(|name| {
                let card = &self.scopes[owner.0].models[name];
                let bound = |key: &str| self.card_number(card, key);
                Bin {
                    name,
                    kind: &card.kind,
                    lmin: bound("lmin"),
                    lmax: bound("lmax"),
                    wmin: bound("wmin"),
                    wmax: bound("wmax"),
                    level: bound("level"),
                }
            })
            .collect()
    }

    /// Resolves an instance to the first MOSFET's model bin and parameter
    /// set, stopping once that MOSFET is resolved.
    pub fn resolve(&self, instance: &Instance) -> Result<ResolvedInstance, Error> {
        resolve::resolve(self, instance)
    }

    /// Resolves an instance to every MOSFET below it, each to its model
    /// bin and parameter set, in the order the subcircuits write them. A
    /// cell that puts two wrappers back to back gives two, each with its
    /// terminals followed to the cell's ports ([`ResolvedInstance::series`]).
    /// [`Library::resolve`](Self::resolve) returns the first of them.
    /// An undefined MOSFET model family or subcircuit in any branch makes
    /// `resolve_each` return an error at the offending element.
    pub fn resolve_each(&self, instance: &Instance) -> Result<Vec<ResolvedInstance>, Error> {
        self.resolve_each_with_open_diodes(instance, &[])
    }

    /// Resolves every MOSFET treating the specified diodes as open circuits
    /// when following its terminal paths. Each pair names a defining
    /// subcircuit and a diode element within it. The subcircuit name must
    /// be unambiguous across the loaded library. An unmatched name opens
    /// no branch. Use this only when the current in each named branch is
    /// negligible at the operating point.
    pub fn resolve_each_with_open_diodes(
        &self,
        instance: &Instance,
        open_diodes: &[(&str, &str)],
    ) -> Result<Vec<ResolvedInstance>, Error> {
        let mut resolved = Vec::with_capacity(open_diodes.len());
        for &(subckt, diode) in open_diodes {
            let name = subckt.to_ascii_lowercase();
            let mut definitions = self
                .scopes
                .iter()
                .filter_map(|scope| scope.subckts.get(name.as_str()));
            let Some(&id) = definitions.next() else {
                continue;
            };
            if let Some(&other) = definitions.next() {
                return Err(Error::new(format!(
                    "ambiguous subcircuit `{subckt}` for open diode `{diode}` (also defined at {})",
                    self.scope(id).location
                ))
                .at(self.scope(other).location.clone()));
            }
            resolved.push((id, diode));
        }
        resolve::resolve_each(self, instance, &resolved)
    }

    /// The diodes a subcircuit connects itself, in the order it writes
    /// them, with the call's parameters bound. Diodes of subcircuits it
    /// calls are not listed.
    pub fn resolve_diodes(&self, instance: &Instance) -> Result<Vec<WrapperDiode>, Error> {
        wrapper::resolve_diodes(self, instance)
    }

    /// Resolves a call of a subcircuit that wraps one compiled device: the
    /// model, the nodes and the parameters of its `N` line ([`crate::wrapper`]).
    pub fn resolve_wrapper(&self, instance: &Instance) -> Result<WrapperDevice, Error> {
        wrapper::resolve_wrapper(self, instance)
    }

    pub(crate) fn root(&self) -> &ScopeData {
        &self.scopes[0]
    }

    pub(crate) fn scope(&self, id: ScopeId) -> &ScopeData {
        &self.scopes[id.0]
    }

    /// The subcircuit `name` as seen from `from`: the nearest definition in
    /// `from` or the scopes it is written in.
    pub(crate) fn find_subckt(&self, from: ScopeId, name: &str) -> Option<ScopeId> {
        let lower = name.to_ascii_lowercase();
        self.chain(from)
            .find_map(|id| self.scopes[id.0].subckts.get(lower.as_str()).copied())
    }

    /// The family `name` as seen from `from`, with the scope holding it.
    pub(crate) fn find_family(&self, from: ScopeId, name: &str) -> Option<(ScopeId, &Family)> {
        let lower = name.to_ascii_lowercase();
        self.chain(from).find_map(|id| {
            self.scopes[id.0]
                .families
                .get(lower.as_str())
                .map(|f| (id, f))
        })
    }

    /// `from`, then the scopes it is written in, ending at the root.
    pub(crate) fn chain(&self, from: ScopeId) -> impl Iterator<Item = ScopeId> + '_ {
        std::iter::successors(Some(from), |id| self.scopes[id.0].parent)
    }

    /// A card parameter that is a plain number, or an expression of global
    /// parameters only.
    pub(crate) fn card_number(&self, card: &ModelCard, key: &str) -> Option<f64> {
        let value = card.param(key)?;
        Some(match value {
            ParamValue::Num(n) => *n,
            ParamValue::Expr(text) => Expr::parse(text).ok()?.eval(&self.globals).ok()?.number,
        })
    }

    pub(crate) fn globals(&self) -> &Globals {
        &self.globals
    }

    /// The series-resistor walk conservatively excludes ground and any
    /// node declared global, since it may be reached through other calls.
    pub(crate) fn is_global_node(&self, node: &str) -> bool {
        node == "0"
            || node.eq_ignore_ascii_case("gnd")
            || self
                .global_nodes
                .iter()
                .any(|global| global.name.eq_ignore_ascii_case(node))
    }

    pub(crate) fn is_wrapper_global_node(&self, scope: ScopeId, node: &str) -> bool {
        self.global_nodes.iter().any(|global| {
            (global.scope == ScopeId::ROOT || global.scope == scope)
                && global.name.eq_ignore_ascii_case(node)
        })
    }
}

impl ScopeId {
    pub(crate) const ROOT: ScopeId = ScopeId(0);
}

#[derive(Debug)]
struct GlobalNode {
    name: Box<str>,
    scope: ScopeId,
}

/// A resolved parameter and, when it depends on a draw, its value with the draw shifted.
pub(crate) type Resolved = (f64, Option<f64>);

/// The global `.param` statements of a library, each resolved once on
/// first use. A parameter may refer to another whatever order they were
/// written in; a cycle is an error.
#[derive(Debug)]
pub(crate) struct Globals {
    values: BTreeMap<Box<str>, (ParamValue, Location)>,
    /// Each value, and the value with every draw shifted when it has one.
    resolved: RefCell<BTreeMap<Box<str>, Resolved>>,
    active: RefCell<Vec<Box<str>>>,
    /// The first failure met while evaluating, kept because a lookup
    /// can only answer `None`; the evaluation that caused it reports it.
    failure: RefCell<Option<Error>>,
}

impl Globals {
    fn new(pairs: &[Param]) -> Self {
        Self {
            values: pairs
                .iter()
                .map(|p| (p.name.clone(), (p.value.clone(), p.location.clone())))
                .collect(),
            resolved: RefCell::new(BTreeMap::new()),
            active: RefCell::new(Vec::new()),
            failure: RefCell::new(None),
        }
    }

    /// Resolves every parameter, so that a bad one is reported at load.
    fn resolve_all(&self) -> Result<(), Error> {
        for name in self.values.keys() {
            self.value(name)?;
        }
        Ok(())
    }

    fn fail(&self, error: Error) -> Error {
        let mut failure = self.failure.borrow_mut();
        if failure.is_none() {
            *failure = Some(error.clone());
        }
        error
    }

    pub(crate) fn value(&self, name: &str) -> Result<f64, Error> {
        if let Some((v, _)) = self.resolved.borrow().get(name) {
            return Ok(*v);
        }
        if self.active.borrow().is_empty() {
            *self.failure.borrow_mut() = None;
        }
        if self.active.borrow().iter().any(|n| &**n == name) {
            let chain = self
                .active
                .borrow()
                .iter()
                .map(|n| n.to_string())
                .chain([name.to_owned()])
                .collect::<Vec<_>>()
                .join(" -> ");
            let location = self.values.get(name).map(|(_, l)| l.clone());
            return Err(self.fail(
                Error::new(format!("parameters form a cycle: {chain}"))
                    .with_fallback(location.unwrap_or_default()),
            ));
        }
        let (value, location) = self
            .values
            .get(name)
            .ok_or_else(|| self.fail(Error::new(format!("undefined parameter `{name}`"))))?;
        self.active.borrow_mut().push(name.into());
        let result = match value {
            ParamValue::Num(n) => Ok((*n, None)),
            ParamValue::Expr(text) => Expr::parse(text)
                .and_then(|e| e.eval_pair(self, 27.0, ThreeArgLimit::Clamp))
                .map_err(|e| e.at(location.clone())),
        };
        self.active.borrow_mut().pop();
        let number = result.map_err(|e| self.failure.borrow().clone().unwrap_or(e))?;
        self.resolved.borrow_mut().insert(name.into(), number);
        Ok(number.0)
    }

    /// The shifted value of a parameter that depends on a draw.
    pub(crate) fn shifted(&self, name: &str) -> Option<f64> {
        self.resolved.borrow().get(name).and_then(|(_, s)| *s)
    }

    /// The value of an already-resolved parameter.
    pub(crate) fn resolved(&self, name: &str) -> Option<f64> {
        self.resolved.borrow().get(name).map(|(v, _)| *v)
    }

    /// How the parameter `name` is defined, and where.
    pub(crate) fn definition(&self, name: &str) -> Option<&(ParamValue, Location)> {
        self.values.get(name)
    }

    /// Evaluates `value` against the global parameters.
    pub(crate) fn eval(&self, value: &ParamValue) -> Result<Value, Error> {
        Ok(match value {
            ParamValue::Num(n) => Value {
                number: *n,
                statistical: false,
            },
            ParamValue::Expr(text) => Expr::parse(text)?.eval(self)?,
        })
    }

    fn names(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(|k| &**k)
    }
}

impl ExprScope for Globals {
    fn lookup(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        self.value(&lower).ok()
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        self.shifted(&name.to_ascii_lowercase())
    }
}

fn plain_number(value: &ParamValue) -> Option<f64> {
    match value {
        ParamValue::Num(n) => Some(*n),
        ParamValue::Expr(_) => None,
    }
}

fn is_mos(kind: &str) -> bool {
    kind == "nmos" || kind == "pmos"
}

struct PreparedFile {
    canonical_path: Arc<Path>,
    search_path: PathBuf,
    section: Option<Box<str>>,
    statements: Arc<Vec<Statement>>,
    cards: Vec<PreparedCard>,
}

enum PreparedCard {
    Statement(usize),
    Include(PreparedFile, Location),
    Warning(Warning),
}

enum ReferenceTarget {
    File(PathBuf),
    Directory(PathBuf),
}

struct Loader {
    cache: HashMap<Arc<Path>, Arc<Vec<Statement>>>,
    /// The files being read, with the section asked of each.
    stack: Vec<(Arc<Path>, Option<Box<str>>)>,
    /// Where a relative reference is looked up.
    search: IncludeSearch,
    scopes: Vec<ScopeData>,
    scope_stack: Vec<ScopeId>,
    /// The `.if` blocks open inside subcircuits, each with the depth of the
    /// scope that opened it.
    conditionals: Vec<(usize, Arm)>,
    global_nodes: Vec<GlobalNode>,
    scale: Option<(ParamValue, Location)>,
    stats: LoadStats,
    warnings: Vec<Warning>,
}

impl Loader {
    fn new() -> Self {
        Self {
            cache: HashMap::new(),
            stack: Vec::new(),
            search: IncludeSearch::new(),
            scopes: vec![ScopeData::default()],
            scope_stack: vec![ScopeId::ROOT],
            conditionals: Vec::new(),
            global_nodes: Vec::new(),
            scale: None,
            stats: LoadStats::default(),
            warnings: Vec::new(),
        }
    }

    fn statements(&mut self, file: &Arc<Path>) -> Result<Arc<Vec<Statement>>, Error> {
        if let Some(cached) = self.cache.get(file) {
            return Ok(Arc::clone(cached));
        }
        let statements = Arc::new(read_file(file)?);
        self.stats.files += 1;
        self.stats.statements += statements.len();
        self.cache.insert(Arc::clone(file), Arc::clone(&statements));
        Ok(statements)
    }

    fn read_section(&mut self, path: &Path, section: &str) -> Result<(), Error> {
        let prepared = self.prepare(path, Some(section))?;
        self.apply(prepared)
    }

    // Resolve the active .include chain first. Directories discovered
    // through .lib cards only become visible when those cards are applied.
    fn prepare(&mut self, opened_as: &Path, section: Option<&str>) -> Result<PreparedFile, Error> {
        let canonical_path: Arc<Path> = std::fs::canonicalize(opened_as)
            .unwrap_or_else(|_| opened_as.to_owned())
            .into();
        if self
            .stack
            .iter()
            .any(|(f, s)| *f == canonical_path && s.as_deref() == section)
        {
            let what = match section {
                Some(s) => format!("section `{s}` of {}", canonical_path.display()),
                None => canonical_path.display().to_string(),
            };
            return Err(Error::new(format!("{what} includes itself")));
        }
        let statements = self.statements(&canonical_path)?;
        // ngspice registers a whole-file include by the path it opened.
        // A .lib section registers the directory of the resolved file.
        let search_path = if section.is_some() {
            canonical_path.as_ref()
        } else {
            opened_as
        };
        self.search.enter(search_path);
        self.stack
            .push((Arc::clone(&canonical_path), section.map(Into::into)));
        let cards = self.prepare_cards(&statements, search_path, section);
        self.stack.pop();
        Ok(PreparedFile {
            search_path: search_path.to_owned(),
            canonical_path,
            section: section.map(Into::into),
            statements,
            cards: cards?,
        })
    }

    fn prepare_cards(
        &mut self,
        statements: &[Statement],
        file: &Path,
        section: Option<&str>,
    ) -> Result<Vec<PreparedCard>, Error> {
        let mut open: Vec<Box<str>> = Vec::new();
        let mut found = false;
        let mut cards = Vec::new();
        for (index, statement) in statements.iter().enumerate() {
            match statement {
                Statement::LibStart(name, _) => {
                    let name = name.to_ascii_lowercase();
                    found |= Some(&*name) == section;
                    open.push(name.into_boxed_str());
                }
                Statement::EndLib(name, location) => {
                    let is_read = in_section(&open, section);
                    match open.pop() {
                        Some(closed) => {
                            if let Some(given) = name {
                                if is_read && given.to_ascii_lowercase() != *closed {
                                    cards.push(PreparedCard::Warning(Warning {
                                        message: format!(
                                            "`.endl {given}` closes section `{closed}`"
                                        ),
                                        location: location.clone(),
                                    }));
                                }
                            }
                        }
                        None => {
                            return Err(Error::new("`.endl` without a `.lib`").at(location.clone()));
                        }
                    }
                }
                Statement::End(_) => break,
                Statement::Include(reference, location) if in_section(&open, section) => {
                    let target = match self.resolve_reference(file, reference, location)? {
                        ReferenceTarget::File(path) => path,
                        ReferenceTarget::Directory(path) => {
                            // ngspice treats this as an empty include and
                            // still records the directory it was opened from.
                            self.search.enter(&path);
                            continue;
                        }
                    };
                    let included = self
                        .prepare(&target, None)
                        .map_err(|e| e.with_fallback(location.clone()))?;
                    cards.push(PreparedCard::Include(included, location.clone()));
                }
                _ if in_section(&open, section) => cards.push(PreparedCard::Statement(index)),
                _ => {}
            }
        }
        if let Some(unclosed) = open.first() {
            return Err(Error::new(format!(
                "section `{unclosed}` of {} is not closed",
                file.display()
            )));
        }
        if section.is_some() && !found {
            return Err(Error::new(format!(
                "{} has no `.lib {}` section",
                file.display(),
                section.unwrap_or_default()
            )));
        }
        Ok(cards)
    }

    fn apply(&mut self, prepared: PreparedFile) -> Result<(), Error> {
        let PreparedFile {
            canonical_path,
            search_path,
            section,
            statements,
            cards,
        } = prepared;
        self.stack.push((canonical_path, section));
        let outcome = cards.into_iter().try_for_each(|card| match card {
            PreparedCard::Statement(index) => self.consume(&statements[index], &search_path),
            PreparedCard::Include(file, location) => {
                self.apply(file).map_err(|e| e.with_fallback(location))
            }
            PreparedCard::Warning(warning) => {
                self.warnings.push(warning);
                Ok(())
            }
        });
        self.stack.pop();
        outcome
    }

    fn consume(&mut self, statement: &Statement, file: &Path) -> Result<(), Error> {
        let location = statement.location().clone();
        let depth = self.scope_stack.len();
        // Guarded element lines can be selected by the MOSFET walk. The
        // single-device wrapper resolver requires an unconditional definition.
        let unsupported = match statement {
            Statement::If(_) => Some(".if"),
            Statement::ElseIf(_) => Some(".elseif"),
            Statement::Else(_) => Some(".else"),
            Statement::EndIf(_) => Some(".endif"),
            Statement::Other(keyword, _)
                if keyword.starts_with(".if")
                    || keyword.starts_with(".else")
                    || &**keyword == ".func" =>
            {
                Some(keyword.as_ref())
            }
            _ => None,
        };
        if let Some(directive) = unsupported {
            let current = *self.scope_stack.last().unwrap();
            self.scopes[current.0]
                .unsupported_wrapper_directive
                .get_or_insert_with(|| (directive.into(), location.clone()));
        }
        if matches!(
            statement,
            Statement::Param(..) | Statement::Model(_) | Statement::SubcktStart { .. }
        ) && !self.conditionals.is_empty()
        {
            let current = *self.scope_stack.last().unwrap();
            self.scopes[current.0]
                .conditional_definition
                .get_or_insert_with(|| location.clone());
        }
        match statement {
            Statement::If(_) if depth == 1 => self.warnings.push(Warning {
                message: "`.if` outside a subcircuit is not evaluated".to_owned(),
                location,
            }),
            Statement::If(condition) => self.conditionals.push((
                depth,
                Arm {
                    earlier: Vec::new(),
                    when: Some(condition.clone()),
                },
            )),
            Statement::ElseIf(_) | Statement::Else(_) | Statement::EndIf(_) if depth == 1 => {}
            Statement::ElseIf(_) | Statement::Else(_) | Statement::EndIf(_) => {
                let Some((_, arm)) = self.conditionals.last_mut().filter(|(d, _)| *d == depth)
                else {
                    return Err(Error::new("conditional directive without an `.if`").at(location));
                };
                if matches!(statement, Statement::EndIf(_)) {
                    self.conditionals.pop();
                    return Ok(());
                }
                let Some(previous) = arm.when.take() else {
                    return Err(Error::new("conditional arm after `.else`").at(location));
                };
                arm.earlier.push(previous);
                if let Statement::ElseIf(condition) = statement {
                    arm.when = Some(condition.clone());
                }
            }
            Statement::Param(pairs, _) => {
                let current = *self.scope_stack.last().unwrap();
                self.scopes[current.0].params.extend(pairs.iter().cloned());
            }
            Statement::Global(nodes, _) => {
                let scope = *self.scope_stack.last().unwrap();
                self.global_nodes
                    .extend(nodes.iter().cloned().map(|name| GlobalNode { name, scope }));
            }
            Statement::Model(card) => {
                let current = *self.scope_stack.last().unwrap();
                let scope = &mut self.scopes[current.0];
                if scope.models.contains_key(&card.name) {
                    self.warnings.push(Warning {
                        message: format!("model `{}` defined twice; keeping the first", card.name),
                        location,
                    });
                } else {
                    insert_model(scope, Arc::clone(card));
                }
            }
            Statement::SubcktStart {
                name,
                ports,
                defaults,
                location,
            } => {
                let parent = *self.scope_stack.last().unwrap();
                let id = ScopeId(self.scopes.len());
                self.scopes.push(ScopeData {
                    parent: Some(parent),
                    name: name.clone(),
                    ports: ports.clone(),
                    location: location.clone(),
                    params: defaults.clone(),
                    ..ScopeData::default()
                });
                self.scope_stack.push(id);
            }
            Statement::Ends(name, location) => {
                if self.scope_stack.len() == 1 {
                    return Err(Error::new("`.ends` without a `.subckt`").at(location.clone()));
                }
                if self.conditionals.last().is_some_and(|(d, _)| *d == depth) {
                    return Err(Error::new("`.ends` inside an `.if` without its `.endif`")
                        .at(location.clone()));
                }
                let id = self.scope_stack.pop().unwrap();
                let closed = self.scopes[id.0].name.clone();
                if let Some(given) = name {
                    if given.to_ascii_lowercase() != *closed {
                        self.warnings.push(Warning {
                            message: format!("`.ends {given}` closes subcircuit `{closed}`"),
                            location: location.clone(),
                        });
                    }
                }
                let parent = self.scopes[id.0].parent.unwrap();
                let defined = self.scopes[id.0].location.clone();
                if self.scopes[parent.0].subckts.contains_key(&closed) {
                    self.warnings.push(Warning {
                        message: format!("subcircuit `{closed}` defined twice; keeping the first"),
                        location: defined,
                    });
                    // Every scope created after this one is inside it.
                    self.scopes.truncate(id.0);
                    self.global_nodes.retain(|global| global.scope < id);
                } else {
                    let _ = self.scopes[parent.0].subckts.entry(closed).or_insert(id);
                }
            }
            Statement::Element(element) => {
                if self.scope_stack.len() > 1 {
                    let current = *self.scope_stack.last().unwrap();
                    let mut element = element.clone();
                    element.guard = self.conditionals.iter().map(|(_, a)| a.clone()).collect();
                    self.scopes[current.0].elements.push(element);
                }
            }
            Statement::LibReference(reference, section, location) => {
                let section = section.to_ascii_lowercase();
                match self.resolve_reference(file, reference, location)? {
                    ReferenceTarget::File(path) => self
                        .read_section(&path, &section)
                        .map_err(|e| e.with_fallback(location.clone()))?,
                    ReferenceTarget::Directory(path) => {
                        return Err(Error::new(format!(
                            "{} is a directory with no `.lib {section}` section",
                            path.display()
                        ))
                        .at(location.clone()));
                    }
                }
            }
            Statement::Option(options, _) => {
                for (name, value) in options {
                    if &**name == "scale" {
                        if let Some(value) = value {
                            self.scale = Some((value.clone(), location.clone()));
                        }
                    }
                }
            }
            Statement::Other(..) | Statement::End(_) => {}
            Statement::Include(..) | Statement::LibStart(..) | Statement::EndLib(..) => {
                unreachable!("handled when preparing the file")
            }
        }
        Ok(())
    }

    /// Resolves a `.include` or `.lib "file" section` card in `file`.
    /// The first regular file or directory in the search recorded
    /// by [`IncludeSearch`] wins. Where there is no match, the error names
    /// the candidate beside `file`.
    fn resolve_reference(
        &self,
        file: &Path,
        reference: &str,
        location: &Location,
    ) -> Result<ReferenceTarget, Error> {
        self.search
            .candidates(reference)
            .into_iter()
            .find_map(|path| {
                let kind = path.metadata().ok()?.file_type();
                if kind.is_file() {
                    Some(ReferenceTarget::File(path))
                } else if kind.is_dir() {
                    Some(ReferenceTarget::Directory(path))
                } else {
                    None
                }
            })
            .ok_or_else(|| {
                Error::new(format!(
                    "cannot find `{reference}` (looked at {})",
                    IncludeSearch::beside(file, reference).display()
                ))
                .at(location.clone())
            })
    }

    fn finish(mut self) -> Result<Library, Error> {
        if let Some(&open) = self.scope_stack.last().filter(|id| **id != ScopeId::ROOT) {
            let scope = &self.scopes[open.0];
            return Err(
                Error::new(format!("subcircuit `{}` is not closed", scope.name))
                    .at(scope.location.clone()),
            );
        }
        let globals = Globals::new(&self.scopes[0].params);
        globals.resolve_all()?;
        self.stats.models = self.scopes.iter().map(|s| s.models.len()).sum();
        self.stats.subckts = self.scopes.len() - 1;
        self.stats.params = self.scopes.iter().map(|s| s.params.len()).sum();
        let scale = match &self.scale {
            Some((value, location)) => {
                let scale = globals
                    .eval(value)
                    .map_err(|e| e.at(location.clone()))?
                    .number;
                if !scale.is_finite() || scale <= 0.0 {
                    return Err(Error::new("`.option scale` must be a positive number")
                        .at(location.clone()));
                }
                scale
            }
            None => 1.0,
        };
        Ok(Library {
            scopes: self.scopes,
            globals,
            global_nodes: self.global_nodes,
            scale,
            bin_rule: BinRule::Ngspice,
            stats: self.stats,
            warnings: self.warnings,
        })
    }
}

fn in_section(open: &[Box<str>], wanted: Option<&str>) -> bool {
    match wanted {
        None => open.is_empty(),
        Some(name) => open.first().is_some_and(|o| &**o == name),
    }
}

fn insert_model(scope: &mut ScopeData, card: SharedCard) {
    let name = card.name.clone();
    scope.models.insert(name.clone(), card);
    let family: Box<str> = match name.rsplit_once('.') {
        Some((base, suffix))
            if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) =>
        {
            base.into()
        }
        _ => name.clone(),
    };
    let family = scope.families.entry(family.clone()).or_insert(Family {
        name: family,
        bins: Vec::new(),
    });
    family.bins.push(name);
}

fn read_file(file: &Arc<Path>) -> Result<Vec<Statement>, Error> {
    crate::text::read_statements(file)?
        .into_iter()
        .map(|s| ast::parse_statement(&s.text, s.line, file))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, text).unwrap();
        path
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-modelcard-lib-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn canonical(path: &Path) -> Arc<Path> {
        Arc::from(std::fs::canonicalize(path).unwrap().as_path())
    }

    const ROOT: &str = "\
* synthetic library
.lib tt
.param mc = 0
.include \"devices/nmos.lib\"
.endl tt
.lib ff
.param mc = 1
.include \"devices/nmos.lib\"
.include \"devices/pmos.lib\"
.endl ff
";

    const NMOS: &str = "\
.subckt dev_n d g s b
.param l = 1 w = 1
m1 d g s b dev_n__model l = {l} w = {w}
.model dev_n__model.0 nmos lmin = 1e-7 lmax = 2e-7 wmin = 1e-7 wmax = 1e-5 level = 54 vth0 = {0.3 + mc}
.model dev_n__model.1 nmos lmin = 2e-7 lmax = 1e-5 wmin = 1e-7 wmax = 1e-5 level = 54 vth0 = {0.4 + mc}
.ends
";

    const PMOS: &str = "\
.subckt dev_p d g s b
.param l = 1 w = 1
m1 d g s b dev_p__model l = {l} w = {w}
.model dev_p__model pmos level = 54 vth0 = -0.4
.ends
";

    #[test]
    fn a_section_pulls_in_only_its_own_includes() {
        let dir = scratch("sections");
        let root = write(&dir, "root.spice", ROOT);
        write(&dir, "devices/nmos.lib", NMOS);
        write(&dir, "devices/pmos.lib", PMOS);
        assert_eq!(Library::section_names(&root).unwrap(), ["tt", "ff"]);

        let tt = Library::load_section(&root, "tt").unwrap();
        assert_eq!(tt.global("mc"), Some(0.0));
        assert_eq!(tt.subckt_names().collect::<Vec<_>>(), ["dev_n"]);
        assert_eq!(tt.stats().files, 2);
        assert_eq!(tt.stats().models, 2);
        assert_eq!(tt.stats().subckts, 1);
        assert!(tt.warnings().is_empty());

        let ff = Library::load_section(&root, "ff").unwrap();
        assert_eq!(ff.global("mc"), Some(1.0));
        assert_eq!(ff.subckt_names().collect::<Vec<_>>(), ["dev_n", "dev_p"]);
        assert_eq!(ff.stats().files, 3);
        assert_eq!(ff.stats().models, 3);
        assert_eq!(ff.stats().subckts, 2);

        let err = Library::load_section(&root, "ss").unwrap_err();
        assert_eq!(
            err.to_string(),
            format!("{} has no `.lib ss` section", canonical(&root).display())
        );
    }

    #[test]
    fn whole_file_load_skips_sections() {
        let dir = scratch("whole");
        let root = write(&dir, "root.spice", ROOT);
        write(&dir, "devices/nmos.lib", NMOS);
        let lib = Library::load(&root).unwrap();
        assert!(
            lib.global("mc").is_none(),
            "statements inside a `.lib` section are not read by `.include`"
        );
        assert_eq!(lib.subckt_names().count(), 0);
    }

    #[test]
    fn an_endl_closes_the_section_whatever_its_name() {
        let dir = scratch("endl");
        let root = write(
            &dir,
            "sections.spice",
            ".lib a\n.param vsupply = 1\n.endl b\n.lib c\n.param vsupply = 2\n.endl c\n",
        );
        let a = Library::load_section(&root, "a").unwrap();
        assert_eq!(a.global("vsupply"), Some(1.0), "read as far as the `.endl`");
        assert_eq!(a.global_names().collect::<Vec<_>>(), ["vsupply"]);
        let messages: Vec<&str> = a.warnings().iter().map(|w| w.message.as_str()).collect();
        assert_eq!(messages, ["`.endl b` closes section `a`"]);
        assert_eq!(
            a.warnings()[0].location.to_string(),
            format!("{}:3:1", canonical(&root).display())
        );

        let c = Library::load_section(&root, "c").unwrap();
        assert_eq!(c.global("vsupply"), Some(2.0));
        assert!(
            c.warnings().is_empty(),
            "the other section's `.endl` is not read: {:?}",
            c.warnings()
        );

        let whole = Library::load(&root).unwrap();
        assert!(whole.global("vsupply").is_none());
        assert!(whole.warnings().is_empty(), "{:?}", whole.warnings());
    }

    #[test]
    fn scale_is_read_from_option() {
        let dir = scratch("scale");
        let root = write(
            &dir,
            "root.spice",
            ".option scale=1.0u\n.include \"n.lib\"\n",
        );
        write(&dir, "n.lib", NMOS);
        assert_eq!(Library::load(&root).unwrap().scale(), 1e-6);
        let plain = write(&dir, "plain.spice", ".param a=1");
        assert_eq!(Library::load(plain).unwrap().scale(), 1.0);
        let unit = write(&dir, "unit.spice", ".param u = 1u\n.option scale = u");
        assert_eq!(Library::load(unit).unwrap().scale(), 1e-6);
        let bad = write(&dir, "bad.spice", ".option scale=0");
        assert_eq!(
            Library::load(bad).unwrap_err().message(),
            "`.option scale` must be a positive number"
        );
    }

    #[test]
    fn a_missing_include_names_the_file_and_line() {
        let dir = scratch("missing");
        let root = write(&dir, "root.spice", "* title\n.include \"nowhere.spice\"\n");
        let err = Library::load(&root).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:2:1: cannot find `nowhere.spice` (looked at {})",
                canonical(&root).display(),
                dir.join("nowhere.spice").display()
            ),
            "{err}"
        );
        let missing = write(&dir, "gone.spice", "");
        std::fs::remove_file(&missing).unwrap();
        assert!(Library::load(&missing)
            .unwrap_err()
            .to_string()
            .starts_with("cannot read "));
    }

    #[test]
    fn duplicate_models_and_subcircuits_keep_the_first() {
        let dir = scratch("dupes");
        let root = write(
            &dir,
            "root.spice",
            ".include \"a.lib\"\n.include \"a.lib\"\n",
        );
        write(
            &dir,
            "a.lib",
            ".model m.0 nmos level=54\n.subckt s a b\n.model m.0 nmos level=54\n.ends\n",
        );
        let lib = Library::load(&root).unwrap();
        let messages: Vec<&str> = lib.warnings().iter().map(|w| w.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "model `m.0` defined twice; keeping the first",
                "subcircuit `s` defined twice; keeping the first",
            ]
        );
        assert_eq!(
            lib.stats().models,
            2,
            "the discarded copy's card is not counted"
        );
        assert_eq!(lib.stats().subckts, 1);
        assert_eq!(lib.subckt("S").unwrap().name(), "s");
    }

    #[test]
    fn an_include_cycle_is_reported() {
        let dir = scratch("cycle");
        let root = write(&dir, "a.spice", ".include \"b.spice\"\n");
        let back = write(&dir, "b.spice", ".include \"a.spice\"\n");
        let err = Library::load(&root).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1:1: {} includes itself",
                canonical(&back).display(),
                canonical(&root).display()
            ),
            "{err}"
        );
    }

    #[test]
    fn an_unclosed_subcircuit_is_reported() {
        let dir = scratch("unclosed");
        let root = write(&dir, "root.spice", ".subckt s a b\nr1 a b 1k\n");
        let err = Library::load(&root).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1:1: subcircuit `s` is not closed",
                canonical(&root).display()
            )
        );
    }

    #[test]
    fn a_self_referencing_lib_file_is_read_per_section() {
        let dir = scratch("selfref");
        let root = write(
            &dir,
            "models.spice",
            ".lib typical\n.lib 'models.spice' nmos_t\n.param mc = 0\n.endl typical\n.lib nmos_t\n.model m.0 nmos level=54 vth0 = {0.3 + mc}\n.endl nmos_t\n",
        );
        let lib = Library::load_section(&root, "typical").unwrap();
        assert_eq!(lib.stats().models, 1);
        assert_eq!(lib.global("mc"), Some(0.0));
        assert_eq!(
            lib.stats().files,
            1,
            "the file is parsed once and read twice"
        );
        assert_eq!(lib.stats().statements, 7);
    }

    #[test]
    fn global_parameters_may_reference_each_other_in_any_order() {
        let dir = scratch("globals");
        let root = write(
            &dir,
            "root.spice",
            ".param c = {b + 1}\n.param a = 2 b = {a * 3}\n.param d = 1u a = 5\n",
        );
        let lib = Library::load(&root).unwrap();
        assert_eq!(lib.global("a"), Some(5.0), "a later definition wins");
        assert_eq!(lib.global("b"), Some(15.0));
        assert_eq!(lib.global("c"), Some(16.0));
        assert_eq!(lib.global("d"), Some(1e-6));
        assert_eq!(lib.global("A"), Some(5.0), "names are case-insensitive");
        assert_eq!(lib.global("zz"), None);
        assert_eq!(lib.global_names().collect::<Vec<_>>(), ["a", "b", "c", "d"]);
    }

    #[test]
    fn bad_globals_are_errors() {
        let dir = scratch("badglobal");
        let root = write(&dir, "root.spice", ".param a = {nope + 1}\n");
        assert_eq!(
            Library::load(&root).unwrap_err().message(),
            "undefined parameter `nope`"
        );
        let cycle = write(&dir, "cycle.spice", ".param x = {y + 1} y = {x + 1}\n");
        assert_eq!(
            Library::load(cycle).unwrap_err().message(),
            "parameters form a cycle: x -> y -> x"
        );
    }

    #[test]
    fn model_and_subckt_names_are_case_insensitive() {
        let dir = scratch("case");
        let root = write(
            &dir,
            "up.spice",
            ".SUBCKT DEV_N d g s b\n.param l = 1 w = 1\nM1 d g s b DEV_N__MODEL l = {l} w = {w}\n.MODEL DEV_N__MODEL.0 nmos lmin = 1e-7 lmax = 1e-5 wmin = 1e-7 wmax = 1e-5 level = 54 vth0 = 0.3\n.ENDS\n",
        );
        let lib = Library::load(&root).unwrap();
        assert!(lib.warnings().is_empty());
        let devices = lib.mos_devices();
        assert_eq!(devices.len(), 1, "the card is reachable from its MOSFET");
        assert_eq!(devices[0].family, "dev_n__model");
        assert_eq!(devices[0].bins[0].name, "dev_n__model.0");
        let fet = lib
            .resolve(&Instance::subckt("Dev_N").l(5e-7).w(5e-7))
            .unwrap();
        assert_eq!(fet.bin, "dev_n__model.0");
    }

    #[test]
    fn a_draw_behind_a_global_param_is_reported_as_statistical() {
        let dir = scratch("indirect_draw");
        let lib_text = |shift: &str| {
            format!(
                ".lib tt\n.param vth_shift = {{{shift}}}\n.param mm = 1\n.option scale=1u\n.subckt dev_n d g s b\n.param l = 1 w = 1\nmdev_n d g s b dev_n__model l = {{l}} w = {{w}}\n.model dev_n__model.0 nmos lmin = 1e-7 lmax = 1e-6 wmin = 1e-7 wmax = 1e-5 level = 54\n+ vth0 = {{0.32 + vth_shift}}\n.ends dev_n\n.endl tt\n"
            )
        };
        let instance = Instance::subckt("dev_n").w(1.0).l(0.15);
        let draw = write(&dir, "draw.spice", &lib_text("agauss(0, 0.01, 1)"));
        let fet = Library::load_section(&draw, "tt")
            .unwrap()
            .resolve(&instance)
            .unwrap();
        assert_eq!(
            fet.param("vth0"),
            Some(0.32),
            "the nominal value is unchanged"
        );
        assert!(fet.statistical, "the draw is one `.param` away");
        // A draw that a switch multiplies by zero does not move the value.
        let masked = write(&dir, "masked.spice", &lib_text("agauss(0, 0.01, 1) * 0"));
        let fet = Library::load_section(&masked, "tt")
            .unwrap()
            .resolve(&instance)
            .unwrap();
        assert!(!fet.statistical);
        // A draw two parameters away is still seen.
        let chained = write(
            &dir,
            "chained.spice",
            &lib_text("mm * agauss(0, 0.01, 1)").replace(".param mm = 1", ".param mm = {1 + 0}"),
        );
        let fet = Library::load_section(&chained, "tt")
            .unwrap()
            .resolve(&instance)
            .unwrap();
        assert!(fet.statistical);
    }

    #[test]
    fn mos_devices_covers_families_and_wrappers() {
        let dir = scratch("devices");
        write(&dir, "devices/nmos.lib", NMOS);
        write(&dir, "devices/pmos.lib", PMOS);
        let root = write(
            &dir,
            "root.spice",
            ".include \"devices/nmos.lib\"\n.include \"devices/pmos.lib\"\n.model bare.0 nmos level = 54\n.model bare.1 nmos level = 54\n.model dio d\n.subckt wrap d g s b\nx1 d g s b dev_n l = {l} w = {w}\n.param l = 2 w = 3\n.ends\n.subckt passive a b\nr1 a b 1k\n.ends\n",
        );
        let lib = Library::load(&root).unwrap();
        let devices = lib.mos_devices();
        let summary: Vec<(&str, &str, Vec<&str>, usize)> = devices
            .iter()
            .map(|d| (d.subckt, d.family, d.wrappers.clone(), d.bins.len()))
            .collect();
        assert_eq!(
            summary,
            [
                ("", "bare", vec![], 2),
                ("dev_n", "dev_n__model", vec![], 2),
                ("dev_p", "dev_p__model", vec![], 1),
                ("wrap", "dev_n__model", vec!["dev_n"], 2),
            ]
        );
        let bins = &devices[1].bins;
        assert_eq!(bins[0].name, "dev_n__model.0");
        assert_eq!(bins[0].centre(), Some((1.5e-7, 0.5 * (1e-7 + 1e-5))));
        assert_eq!(bins[0].level, Some(54.0));
        assert!(bins[0].contains(2e-7, 1e-7));
        assert!(!bins[1].contains(1e-7, 1e-7));
        assert_eq!(
            devices[2].bins[0].centre(),
            None,
            "an unbinned card has no centre"
        );
        assert_eq!(
            lib.subckt("dev_n")
                .unwrap()
                .param_names()
                .collect::<Vec<_>>(),
            ["l", "w"]
        );
        assert_eq!(lib.subckt("dev_n").unwrap().ports().count(), 4);
    }

    #[derive(Clone, Copy, Debug)]
    enum Entry {
        Lib,
        Include,
    }

    #[derive(Clone, Copy, Debug)]
    enum Card {
        Lib,
        Include,
    }

    fn load_entry(dir: &Path, entry: Entry) -> Result<Library, Error> {
        let root = dir.join("root.spice");
        match entry {
            Entry::Lib => Library::load_section(root, "tt"),
            Entry::Include => Library::load(root),
        }
    }

    /// The tree of the oracle measurement (`docs/modelcard.md`): the entry
    /// file reads `devices/nmos.lib`, whose card names `more.sp`.
    fn search_tree(dir: &Path, entry: Entry, card: Card) {
        write(
            dir,
            "root.spice",
            match entry {
                Entry::Lib => ".lib tt\n.include \"devices/nmos.lib\"\n.endl tt\n",
                Entry::Include => ".include \"devices/nmos.lib\"\n",
            },
        );
        write(
            dir,
            "devices/nmos.lib",
            match card {
                Card::Lib => ".lib \"more.sp\" inner\n",
                Card::Include => ".include \"more.sp\"\n",
            },
        );
    }

    /// `more.sp` with `v` and the threshold of its model card set from
    /// `value`.
    fn more(value: u32, card: Card) -> String {
        let body = format!(
            ".subckt dev d g s b\n.param l = 1 w = 1\nm1 d g s b moremod l = {{l}} w = {{w}}\n.model moremod nmos level = 1 vt0 = 0.{value}\n.ends dev\n.param v = {value}\n"
        );
        match card {
            Card::Lib => format!(".lib inner\n{body}.endl inner\n"),
            Card::Include => body,
        }
    }

    fn forget(dir: &Path, paths: &[&str]) {
        for at in paths {
            let _ = std::fs::remove_file(dir.join(at));
        }
    }

    /// `v` and the model card's `vt0` the library reads from `more.sp`,
    /// with `copies` of it written first.
    fn read_more(dir: &Path, entry: Entry, card: Card, copies: &[(&str, u32)]) -> (f64, f64) {
        for (at, value) in copies {
            write(dir, at, &more(*value, card));
        }
        let lib = load_entry(dir, entry).unwrap();
        let fet = lib
            .resolve(&Instance::subckt("dev").l(1e-6).w(1e-6))
            .unwrap();
        (lib.global("v").unwrap(), fet.param("vt0").unwrap())
    }

    #[test]
    fn a_relative_reference_is_looked_up_as_ngspice_looks_it_up() {
        for entry in [Entry::Lib, Entry::Include] {
            for card in [Card::Lib, Card::Include] {
                let what = format!("{entry:?} entry, {card:?} card");
                let dir = scratch(&format!("search-{entry:?}-{card:?}"));
                search_tree(&dir, entry, card);
                let all = ["more.sp", "devices/more.sp"];
                for (copies, expected, placed) in [
                    (
                        vec![("more.sp", 3)],
                        (3.0, 0.3),
                        "a copy beside the entry file only is read",
                    ),
                    (
                        vec![("devices/more.sp", 5)],
                        (5.0, 0.5),
                        "a copy beside the carrying file only is read",
                    ),
                    (
                        vec![("more.sp", 3), ("devices/more.sp", 5)],
                        (3.0, 0.3),
                        "with one beside each, the one beside the entry file is read",
                    ),
                ] {
                    forget(&dir, &all);
                    assert_eq!(
                        read_more(&dir, entry, card, &copies),
                        expected,
                        "{what}: {placed}"
                    );
                }
                forget(&dir, &all);
                let err = load_entry(&dir, entry).unwrap_err();
                assert_eq!(
                    err.to_string(),
                    format!(
                        "{}:1:1: cannot find `more.sp` (looked at {})",
                        canonical(&dir.join("devices/nmos.lib")).display(),
                        canonical(&dir).join("devices/more.sp").display()
                    ),
                    "{what}: a target that is nowhere names the carrying file's copy"
                );
            }
        }
    }

    #[test]
    fn the_directories_of_the_files_read_so_far_stay_in_the_search() {
        let dir = scratch("search-chain");
        write(
            &dir,
            "root.spice",
            ".lib tt\n.include \"devices/nmos.lib\"\n.endl tt\n",
        );
        write(&dir, "devices/nmos.lib", ".include \"sub/b.spice\"\n");
        write(&dir, "devices/sub/b.spice", ".include \"more.sp\"\n");
        let all = ["more.sp", "devices/more.sp", "devices/sub/more.sp"];
        let value = |copies: &[(&str, &str)]| {
            forget(&dir, &all);
            for (at, text) in copies {
                write(&dir, at, text);
            }
            Library::load_section(dir.join("root.spice"), "tt")
                .unwrap()
                .global("v")
        };
        assert_eq!(
            value(&[
                ("more.sp", ".param v=3\n"),
                ("devices/more.sp", ".param v=7\n"),
                ("devices/sub/more.sp", ".param v=5\n"),
            ]),
            Some(3.0),
            "two files below the entry, a copy beside the entry still comes first"
        );
        assert_eq!(
            value(&[
                ("devices/more.sp", ".param v=7\n"),
                ("devices/sub/more.sp", ".param v=5\n"),
            ]),
            Some(7.0),
            "the directory of a file between the entry and the carrying file is searched first"
        );
        assert_eq!(
            value(&[("devices/sub/more.sp", ".param v=5\n")]),
            Some(5.0),
            "the carrying file's own directory is still searched"
        );

        // Two entry points in two directories, as gf180mcu is loaded: the
        // directory of the entry read first is searched first.
        let dir = scratch("search-entries");
        write(&dir, "a/design.spice", ".param mc_switch = 0\n");
        write(
            &dir,
            "b/models.spice",
            ".lib typical\n.include \"more.sp\"\n.endl typical\n",
        );
        let value = |copies: &[(&str, &str)]| {
            forget(&dir, &["a/more.sp", "b/more.sp"]);
            for (at, text) in copies {
                write(&dir, at, text);
            }
            LibraryBuilder::new()
                .include(dir.join("a/design.spice"))
                .lib_section(dir.join("b/models.spice"), "typical")
                .load()
                .unwrap()
                .global("v")
        };
        assert_eq!(
            value(&[("a/more.sp", ".param v=3\n"), ("b/more.sp", ".param v=5\n"),]),
            Some(3.0),
            "the directory of the entry read first wins"
        );
        assert_eq!(value(&[("b/more.sp", ".param v=5\n")]), Some(5.0));
    }

    #[test]
    fn a_lib_section_does_not_shadow_a_sibling_include() {
        let dir = scratch("search-lib-sibling");
        write(&dir, "a/first.lib", ".lib tt\n.param a=1\n.endl tt\n");
        write(&dir, "a/first.sp", ".param a=1\n");
        write(&dir, "a/more.sp", ".param v=3\n");
        write(&dir, "b/second.lib", ".include \"more.sp\"\n");
        write(&dir, "b/more.sp", ".param v=5\n");

        for (first, expected) in [
            (".lib \"a/first.lib\" tt", 5.0),
            (".include \"a/first.sp\"", 3.0),
        ] {
            let root = write(
                &dir,
                "root.spice",
                &format!("{first}\n.include \"b/second.lib\"\n"),
            );
            let library = Library::load(root).unwrap();
            assert_eq!(library.global("v"), Some(expected), "{first}");
            assert_eq!(library.global("a"), Some(1.0), "{first}");
        }
    }

    #[test]
    fn entry_points_share_one_include_discovery_pass() {
        let dir = scratch("search-entries-lib-then-include");
        write(&dir, "a/first.lib", ".lib tt\n.param a=1\n.endl tt\n");
        write(&dir, "a/first.sp", ".param a=1\n");
        write(&dir, "a/more.sp", ".param v=3\n");
        write(&dir, "b/second.sp", ".include \"more.sp\"\n");
        write(&dir, "b/more.sp", ".param v=5\n");
        let first = dir.join("a/first.lib");
        let whole = dir.join("a/first.sp");
        let second = dir.join("b/second.sp");
        let library = LibraryBuilder::new()
            .lib_section(&first, "tt")
            .include(&second)
            .load()
            .unwrap();
        assert_eq!(library.global("v"), Some(5.0), "section entry then include");
        assert_eq!(library.global("a"), Some(1.0));
        let library = LibraryBuilder::new()
            .include(&whole)
            .include(&second)
            .load()
            .unwrap();
        assert_eq!(library.global("v"), Some(3.0), "include entry then include");

        // A section entry may name a file found only beside a later include.
        let dir = scratch("search-entries-lib-later-dir");
        write(
            &dir,
            "a/root.lib",
            ".lib tt\n.lib \"first.lib\" tt\n.endl tt\n",
        );
        write(&dir, "b/first.lib", ".lib tt\n.param v=3\n.endl tt\n");
        write(&dir, "b/second.sp", ".param w=5\n");
        let library = LibraryBuilder::new()
            .lib_section(dir.join("a/root.lib"), "tt")
            .include(dir.join("b/second.sp"))
            .load()
            .unwrap();
        assert_eq!(library.global("v"), Some(3.0));
        assert_eq!(library.global("w"), Some(5.0));
    }

    #[test]
    fn a_lib_reference_can_use_a_later_include_directory() {
        let dir = scratch("search-lib-after-include");
        let root = write(
            &dir,
            "root.spice",
            ".lib \"first.lib\" tt\n.include \"b/second.sp\"\n",
        );
        write(&dir, "b/first.lib", ".lib tt\n.param v=3\n.endl tt\n");
        write(&dir, "b/second.sp", ".param v=5\n");
        let library = Library::load(root).unwrap();
        assert_eq!(
            library.global("v"),
            Some(5.0),
            "definition order is preserved"
        );
    }

    #[test]
    #[cfg(unix)]
    fn a_symlinked_include_registers_the_directory_it_was_opened_from() {
        let dir = scratch("search-include-link");
        write(&dir, "real/first.sp", ".param a=1\n");
        std::fs::create_dir(dir.join("alias")).unwrap();
        let first = dir.join("alias/first.sp");
        std::os::unix::fs::symlink("../real/first.sp", &first).unwrap();
        let root = write(
            &dir,
            "root.sp",
            ".include \"alias/first.sp\"\n.include \"b/second.sp\"\n",
        );

        for (card, reference) in [
            (Card::Include, ".include \"more.sp\"\n"),
            (Card::Lib, ".lib \"more.sp\" inner\n"),
        ] {
            let second = write(&dir, "b/second.sp", reference);
            write(&dir, "b/more.sp", &more(5, card));
            write(&dir, "real/more.sp", &more(7, card));
            forget(&dir, &["alias/more.sp"]);
            let check = |expected| {
                let entries = LibraryBuilder::new().include(&first).include(&second);
                for library in [Library::load(&root), entries.load()] {
                    assert_eq!(library.unwrap().global("v"), Some(expected), "{card:?}");
                }
            };
            check(5.0);
            write(&dir, "alias/more.sp", &more(3, card));
            check(3.0);
        }

        write(&dir, "real/first.sp", ".lib tt\n.param a=1\n.endl tt\n");
        write(
            &dir,
            "b/second.sp",
            ".lib tt\n.include \"more.sp\"\n.endl tt\n",
        );
        for (path, value) in [("alias/more.sp", 3), ("b/more.sp", 5), ("real/more.sp", 7)] {
            write(&dir, path, &format!(".param v={value}\n"));
        }
        let root = write(
            &dir,
            "root.sp",
            ".lib \"alias/first.sp\" tt\n.lib \"b/second.sp\" tt\n",
        );
        assert_eq!(Library::load(root).unwrap().global("v"), Some(7.0));
    }

    #[test]
    #[cfg(unix)]
    fn a_symlinked_include_uses_canonical_identity_only_for_the_file() {
        let dir = scratch("search-include-link-identity");
        let file = write(&dir, "real/first.sp", ".param a=1\n");
        std::fs::create_dir(dir.join("alias")).unwrap();
        let link = dir.join("alias/first.sp");
        std::os::unix::fs::symlink("../real/first.sp", &link).unwrap();
        let library = LibraryBuilder::new()
            .include(&file)
            .include(&link)
            .load()
            .unwrap();
        assert_eq!(library.stats().files, 1);

        write(&dir, "real/first.sp", ".include \"../real/first.sp\"\n");
        let err = Library::load(&link).unwrap_err();
        assert_eq!(
            err.message(),
            format!("{} includes itself", canonical(&file).display())
        );

        write(&dir, "real/first.sp", ".include \"more.sp\"\n");
        write(&dir, "real/more.sp", ".param v=7\n");
        let err = Library::load(&link).unwrap_err();
        assert_eq!(
            err.message(),
            format!(
                "cannot find `more.sp` (looked at {})",
                dir.join("alias/more.sp").display()
            )
        );
    }

    #[test]
    #[cfg(unix)]
    fn a_relative_reference_traverses_a_symlink_before_its_parent_component() {
        let dir = scratch("search-symlink-parent");
        let root = write(&dir, "lib/root.spice", ".include \"link/../more.sp\"\n");
        write(&dir, "lib/more.sp", ".param v=3\n");
        write(&dir, "actual/more.sp", ".param v=7\n");
        std::fs::create_dir(dir.join("actual/sub")).unwrap();
        std::os::unix::fs::symlink(dir.join("actual/sub"), dir.join("lib/link")).unwrap();
        assert_eq!(Library::load(root).unwrap().global("v"), Some(7.0));
    }

    #[test]
    fn a_relative_reference_requires_every_directory_component() {
        let dir = scratch("search-missing-component");
        let root = write(&dir, "lib/root.spice", ".include \"missing/../more.sp\"\n");
        write(&dir, "lib/more.sp", ".param v=3\n");
        let err = Library::load(&root).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1:1: cannot find `missing/../more.sp` (looked at {})",
                canonical(&root).display(),
                canonical(&dir).join("lib/missing/../more.sp").display()
            )
        );
    }

    #[test]
    fn an_include_stops_at_a_directory_match() {
        let dir = scratch("include-directory");
        let name = format!("capsaicin-include-models-{}", std::process::id());
        let root = write(
            &dir,
            "lib/root.spice",
            &format!(".param v=3\n.include other/seed.sp\n.include {name}\n"),
        );
        write(&dir, "lib/other/seed.sp", ".param w=2\n");
        write(&dir, &format!("lib/other/{name}"), ".param v=5\n");
        assert_eq!(Library::load(&root).unwrap().global("v"), Some(5.0));

        std::fs::create_dir(dir.join("lib").join(name)).unwrap();
        assert_eq!(Library::load(&root).unwrap().global("v"), Some(3.0));
    }

    #[test]
    fn a_lib_section_reports_the_directory_that_matched() {
        let dir = scratch("lib-directory");
        let name = format!("capsaicin-section-models-{}", std::process::id());
        let root = write(
            &dir,
            "lib/root.spice",
            &format!(".param v=3\n.include other/seed.sp\n.lib {name} tt\n"),
        );
        write(&dir, "lib/other/seed.sp", ".param w=2\n");
        write(
            &dir,
            &format!("lib/other/{name}"),
            ".lib tt\n.param v=5\n.endl tt\n",
        );
        assert_eq!(Library::load(&root).unwrap().global("v"), Some(5.0));

        let directory = dir.join("lib").join(name);
        std::fs::create_dir(&directory).unwrap();
        let err = Library::load(&root).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:3:1: {} is a directory with no `.lib tt` section",
                canonical(&root).display(),
                directory.display()
            )
        );
    }

    #[test]
    fn a_directory_include_registers_its_parent() {
        let dir = scratch("include-directory-parent");
        let root = write(
            &dir,
            "lib/root.spice",
            ".include sub/models\n.include capsaicin-after-directory.sp\n",
        );
        std::fs::create_dir_all(dir.join("lib/sub/models")).unwrap();
        write(&dir, "lib/sub/capsaicin-after-directory.sp", ".param v=7\n");
        assert_eq!(Library::load(&root).unwrap().global("v"), Some(7.0));
    }

    #[test]
    fn a_copy_that_is_there_but_unreadable_is_an_error_not_a_reason_to_read_another() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("search-unreadable");
        search_tree(&dir, Entry::Lib, Card::Include);
        let first = write(&dir, "more.sp", &more(3, Card::Include));
        std::fs::set_permissions(&first, std::fs::Permissions::from_mode(0o000)).unwrap();
        write(&dir, "devices/more.sp", &more(5, Card::Include));
        if std::fs::read(&first).is_ok() {
            eprintln!(
                "skipping: mode 000 does not make `{}` unreadable",
                first.display()
            );
            return;
        }
        let err = load_entry(&dir, Entry::Lib).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1:1: cannot read {}",
                canonical(&dir.join("devices/nmos.lib")).display(),
                canonical(&dir).join("more.sp").display()
            ),
            "the copy beside the entry file is the one read, and it fails"
        );
    }
}
