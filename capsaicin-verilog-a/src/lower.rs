//! Name resolution and lowering: the syntax tree of a module becomes a
//! [`Model`] whose analog block is a typed expression [`Graph`].
//!
//! [`Lowerer::lower`] reads the natures and disciplines of a
//! `SyntaxTree` and then each of its modules. In a module it resolves every
//! name against the declarations in scope: the ports and nets of a
//! discipline, the named branches, the parameters and the variables, and
//! the access functions the natures declare. It then lowers the analog
//! block statement by statement into the graph, with the inputs the
//! simulator supplies as leaves: an [`Input::Voltage`] per pair of nets, an
//! [`Input::Parameter`] per parameter, [`Input::Temperature`] for
//! `$temperature` and `$vt`, [`Input::Given`] for `$param_given`,
//! [`Input::Connected`] for `$port_connected`, [`Input::Mfactor`] for
//! `$mfactor` and a [`NodeKind::Simparam`] node for
//! `$simparam`. The system tasks `$strobe`, `$warning` and `$error` add
//! nothing to the graph, and a `$finish`, `$fatal` or `$stop` records a
//! check that carries the task (LRM 9.7). Every contribution to a branch flow is multiplied by the
//! multiplier of the instance, as the simulator applies it automatically
//! (LRM 6.3.6), and a noise source is zero (LRM 4.6.4). The lowering follows the Verilog-AMS language
//! reference manual, version 2.4.0 ([`docs/sources.md`]): clause 3.4 for
//! parameters and their aliases, 3.6 for natures, disciplines and access
//! functions, 3.12 for branches, 4.2 for the operators and their types, 4.3
//! for the functions, 4.4 and 5.5 for signal access, 4.5.6 for the
//! derivative operator, 5.6 for contributions, 5.8 for the conditional
//! statement and 5.9.1 for the `while` loop, 4.6.4 for the noise functions
//! and 9.15, 9.18 and 9.19 for `$simparam`, `$mfactor`, `$param_given` and
//! `$port_connected`, and 9.7 for the simulation control tasks. A
//! [`ddx`](Self::ddx) lowers to a symbolic derivative subgraph
//! ([`derivative`](crate::derivative)). A
//! [`while`](Self::while_statement) loop whose condition and body lower
//! becomes a [`Loop`](crate::graph::Loop) node.
//!
//! A branch is a source when a contribution assigns its potential or its
//! flow anywhere in the module (LRM 5.4.2.2): a read of a flow source uses its complete branch equation for the
//! current evaluation, before instance scaling (LRM 5.6.1.2–3, 6.3.6).
//! A potential contribution, `V(a, b) <+ x`, makes the branch a potential
//! source, whose flow the circuit solves for ([`Model::unknowns`]). A final
//! zero potential contribution whose flow nothing reads instead shorts the
//! branch on the paths recorded in [`Model::collapses`]. Which source type
//! a branch ends as must be decidable when the instance binds.
//!
//! A model is evaluated at an operating point by
//! [`Model::operating_point`] and differentiated by
//! [`Model::jacobian`](crate::diff), which first splits each flow into its
//! resistive part and its charge
//! ([`Model::split_flows`](crate::diff)).
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use crate::ast::{
    AliasDeclaration, AliasTarget, AnalogFunction, Aspect, Attribute, BinaryOp, Block,
    BranchDeclaration, Callee, CaseStatement, Declaration, Description, Direction, DisciplineItem,
    Expr, ExprKind, IfStatement, Item, Module, Name, NetDeclaration, ParameterAssignment,
    ParameterDeclaration, ParameterKeyword, ParameterType, Parent, PortDeclaration, RangeKeyword,
    Site, Statement, StatementKind, SyntaxTree, Terminal, UnaryOp, ValueRange, Variable,
    VariableDeclaration, VariableType,
};
use crate::derivative::{DerivativeError, Derivatives};
use crate::diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
use crate::diff::FlowParts;
use crate::graph::{
    finite_flow, Carried, Control, ControlTask, EvalError, Evaluation, Function, Graph, Input,
    Inputs, Loop, NodeId, NodeKind, Simparam, SimparamName, StatementCheck, Type, Value,
};
use crate::lexer::{self, Base};
use crate::preprocess::{Invocation, MAX_DIAGNOSTICS};
use crate::retention::{Conditions, Formula};

/// Resolves the names of a [`SyntaxTree`] and lowers its modules.
///
/// A `Lowerer` keeps no state between runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lowerer;

impl Lowerer {
    pub fn new() -> Self {
        Self
    }

    /// Lowers every module of `tree`. The natures and disciplines are read
    /// first, wherever they stand, as 3.13.1 gives them a global scope; each
    /// module is then lowered on its own. The result is one [`Model`] per
    /// module, in the order of the tree, or every diagnostic of the run.
    pub fn lower(&self, tree: &SyntaxTree) -> Result<Vec<Model>, Diagnostics> {
        self.lower_with_initial_simparams(tree, &[])
    }

    /// Lowers the tree for a known set of analysis-start simulator parameters.
    /// A literal-name `$simparam` inside `@(initial_step)` can use a supplied
    /// finite value as a constant. Later evaluations still use that same
    /// initial value for the event, while reads outside the event use
    /// [`Inputs::simparams`] as usual.
    pub fn lower_with_initial_simparams(
        &self,
        tree: &SyntaxTree,
        initial_simparams: &[Simparam],
    ) -> Result<Vec<Model>, Diagnostics> {
        let mut run = Run {
            tree,
            initial_simparams,
            natures: Vec::new(),
            disciplines: Vec::new(),
            diagnostics: Diagnostics::new(),
            expansions: HashSet::new(),
        };
        for description in &tree.descriptions {
            if let Description::Nature(nature) = description {
                run.declare_nature(nature);
            }
        }
        for description in &tree.descriptions {
            if let Description::Discipline(discipline) = description {
                run.declare_discipline(discipline);
            }
        }
        run.check_parents();
        run.check_related_natures();
        let mut models = Vec::new();
        let mut module_names = HashSet::new();
        for description in &tree.descriptions {
            if let Description::Module(module) = description {
                if module_names.insert(module.name.text.as_str()) {
                    models.push(ModelRun::lower(&mut run, module));
                } else {
                    run.report(
                        DiagnosticKind::DuplicateSymbol,
                        &module.name.site,
                        format!("the module '{}' is declared twice", module.name.text),
                    );
                }
            }
        }
        if run.diagnostics.is_empty() {
            Ok(models)
        } else {
            Err(run.diagnostics)
        }
    }
}

/// The natures and disciplines a tree declares, with its diagnostics.
struct Run<'a> {
    tree: &'a SyntaxTree,
    initial_simparams: &'a [Simparam],
    natures: Vec<NatureInfo>,
    disciplines: Vec<DisciplineInfo>,
    diagnostics: Diagnostics,
    /// Invocation chains already attached to each diagnostic at a macro definition.
    expansions: HashSet<(usize, Arc<Invocation>)>,
}

struct NatureInfo {
    name: String,
    site: Site,
    parent: Option<Parent>,
    /// The name of the access function the nature declares itself.
    access: Option<String>,
    /// Resolved by `check_parents`; missing for an invalid derivation.
    base: Option<usize>,
    /// Units of a base nature (LRM 3.6.1.2).
    units: Option<String>,
    related: Vec<RelatedNature>,
    /// The `abstol` it declares itself; a derived nature without one has its
    /// parent's.
    abstol: Option<f64>,
}

/// A `ddt_nature` or `idt_nature` declaration. Its target may be declared later.
#[derive(Clone)]
struct RelatedNature {
    attribute: String,
    target: Name,
}

struct DisciplineInfo {
    name: String,
    potential: Option<String>,
    flow: Option<String>,
    discrete: bool,
    related: Vec<(Aspect, RelatedNature)>,
    /// The `abstol` overrides of its aspects.
    abstols: Vec<(Aspect, f64)>,
}

impl DisciplineInfo {
    fn abstol(&self, aspect: Aspect) -> Option<f64> {
        let found = self.abstols.iter().find(|(of, _)| *of == aspect);
        found.map(|&(_, value)| value)
    }

    fn binding(&self, aspect: Aspect) -> Option<&str> {
        match aspect {
            Aspect::Potential => self.potential.as_deref(),
            Aspect::Flow => self.flow.as_deref(),
        }
    }
}

impl<'a> Run<'a> {
    fn report(&mut self, kind: DiagnosticKind, site: &Site, message: impl Into<String>) {
        let message = message.into();
        let existing = self
            .diagnostics
            .iter()
            .position(|d| d.span == site.start && d.kind == kind && d.message == message);
        let index = match existing {
            Some(index) => index,
            None if self.diagnostics.len() >= MAX_DIAGNOSTICS => return,
            None => {
                let index = self.diagnostics.len();
                self.diagnostics.push(Diagnostic::new(
                    kind,
                    site.start,
                    self.tree.location(site),
                    message,
                ));
                index
            }
        };
        if let Some(invocation) = &site.invocation {
            if self.expansions.insert((index, Arc::clone(invocation))) {
                self.diagnostics.extend_notes(index, self.tree.notes(site));
            }
        }
    }

    fn declare_nature(&mut self, nature: &crate::ast::Nature) {
        if self.natures.iter().any(|n| n.name == nature.name.text) {
            self.report(
                DiagnosticKind::DuplicateSymbol,
                &nature.name.site,
                format!("the nature '{}' is declared twice", nature.name.text),
            );
            return;
        }
        let mut access = None;
        let mut attributes = HashSet::new();
        let mut units = None;
        let mut abstol = None;
        let mut related = Vec::new();
        for attribute in &nature.attributes {
            let name = attribute.name.text.as_str();
            if !attributes.insert(name) {
                self.report(
                    DiagnosticKind::DuplicateSymbol,
                    &attribute.site,
                    format!(
                        "the nature '{}' declares '{name}' more than once",
                        nature.name.text
                    ),
                );
                continue;
            }
            let value = attribute.value.as_ref();
            match name {
                "abstol" => abstol = self.tolerance(value, &attribute.site),
                "ddt_nature" | "idt_nature" => {
                    related.extend(self.related_nature(name, value, &attribute.site));
                }
                "units" if nature.parent.is_some() => self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &attribute.site,
                    "a derived nature inherits its parent's units (LRM 3.6.1.2)",
                ),
                "units" => match value.map(|expr| &ungroup(expr).kind) {
                    Some(ExprKind::String(value)) => units = Some(value.clone()),
                    _ => self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &attribute.site,
                        "the units of a base nature must be a string literal",
                    ),
                },
                "access" if nature.parent.is_some() => self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &attribute.site,
                    format!(
                        "the derived nature '{}' cannot change the access attribute it inherits from its parent",
                        nature.name.text
                    ),
                ),
                "access" => match value.map(|expr| &expr.kind) {
                    Some(ExprKind::Ident(name)) => access = Some(name.text.clone()),
                    _ => self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &attribute.site,
                        "the access attribute of a nature is an identifier, as 'access = V;'",
                    ),
                },
                _ => match value {
                    Some(value) if matches!(ungroup(value).kind, ExprKind::String(_)) => {}
                    Some(value) => {
                        ModelRun::check_constant_attribute(self, value, "a nature attribute", None);
                    }
                    None => self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &attribute.site,
                        "a nature attribute requires a constant value (LRM 3.6.1.3)",
                    ),
                },
            }
        }
        if nature.parent.is_none() {
            for (attribute, description) in [
                ("access", "an access function"),
                ("units", "units"),
                ("abstol", "abstol"),
            ] {
                if !attributes.contains(attribute) {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &nature.name.site,
                        format!(
                            "the base nature '{}' must declare {description} (LRM 3.6.1.2)",
                            nature.name.text
                        ),
                    );
                }
            }
        }
        // An access name selects one nature (LRM 3.13.2).
        if nature.parent.is_none() && access.is_some() {
            if let Some(other) = self.natures.iter().find(|n| n.access == access) {
                let message = format!(
                    "the natures '{}' and '{}' declare the same access function",
                    other.name, nature.name.text
                );
                self.report(DiagnosticKind::DuplicateSymbol, &nature.name.site, message);
            }
        }
        self.natures.push(NatureInfo {
            name: nature.name.text.clone(),
            site: nature.name.site.clone(),
            parent: nature.parent.clone(),
            access,
            base: None,
            units,
            related,
            abstol,
        });
    }

    /// An absolute tolerance is a numeric constant (LRM 3.6.1.2, 3.6.2.5).
    fn tolerance(&mut self, value: Option<&Expr>, site: &Site) -> Option<f64> {
        let Some(value) = value.filter(|value| !is_never_a_number(value)) else {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                "abstol must be a numeric constant expression (LRM 3.6.1.2)",
            );
            return None;
        };
        ModelRun::check_constant_attribute(self, value, "abstol", Some(Type::Real))
    }

    /// The `abstol` of the nature at `index`: its own, or the nearest one
    /// along its declared parents, where a discipline's override of the
    /// aspect derived from comes before the nature it binds.
    fn nature_abstol(&self, index: usize) -> Option<f64> {
        let mut at = index;
        // The bound ends a cycle of parents, which is diagnosed elsewhere.
        for _ in 0..=self.natures.len() {
            let nature = &self.natures[at];
            if nature.abstol.is_some() {
                return nature.abstol;
            }
            at = match nature.parent.as_ref()? {
                Parent::Nature(parent) => self.nature(&parent.text)?,
                Parent::Discipline { discipline, aspect } => {
                    let discipline = &self.disciplines[self.discipline(&discipline.text)?];
                    let overridden = discipline.abstol(*aspect);
                    if overridden.is_some() {
                        return overridden;
                    }
                    self.nature(discipline.binding(*aspect)?)?
                }
            };
        }
        None
    }

    fn related_nature(
        &mut self,
        attribute: &str,
        value: Option<&Expr>,
        site: &Site,
    ) -> Option<RelatedNature> {
        let Some(ExprKind::Ident(target)) = value.map(|expr| &expr.kind) else {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("{attribute} must name a nature (LRM 3.6.1.2)"),
            );
            return None;
        };
        Some(RelatedNature {
            attribute: attribute.to_string(),
            target: target.clone(),
        })
    }

    fn declare_discipline(&mut self, discipline: &crate::ast::Discipline) {
        if self
            .disciplines
            .iter()
            .any(|d| d.name == discipline.name.text)
        {
            self.report(
                DiagnosticKind::DuplicateSymbol,
                &discipline.name.site,
                format!(
                    "the discipline '{}' is declared twice",
                    discipline.name.text
                ),
            );
            return;
        }
        let mut info = DisciplineInfo {
            name: discipline.name.text.clone(),
            potential: None,
            flow: None,
            discrete: false,
            related: Vec::new(),
            abstols: Vec::new(),
        };
        let mut domain = None;
        let mut first_binding = None;
        for item in &discipline.items {
            match item {
                DisciplineItem::Binding {
                    aspect,
                    nature,
                    site,
                } => {
                    first_binding.get_or_insert(site);
                    if self.nature(&nature.text).is_none() {
                        self.report(
                            DiagnosticKind::UnknownSymbol,
                            &nature.site,
                            format!("the nature '{}' is not declared", nature.text),
                        );
                    }
                    let slot = match aspect {
                        Aspect::Potential => &mut info.potential,
                        Aspect::Flow => &mut info.flow,
                    };
                    if slot.is_some() {
                        self.report(
                            DiagnosticKind::InvalidDeclaration,
                            site,
                            format!(
                                "the discipline '{}' binds its {} more than once",
                                discipline.name.text,
                                aspect.keyword()
                            ),
                        );
                    } else {
                        *slot = Some(nature.text.clone());
                    }
                }
                DisciplineItem::Domain { discrete, site } => {
                    if domain.is_some() {
                        self.report(
                            DiagnosticKind::InvalidDeclaration,
                            site,
                            format!(
                                "the discipline '{}' declares its domain more than once",
                                discipline.name.text
                            ),
                        );
                    } else {
                        domain = Some(*discrete);
                    }
                }
                // Checked below, once every binding is known.
                DisciplineItem::Override { .. } => {}
            }
        }
        for item in &discipline.items {
            if let DisciplineItem::Override {
                aspect,
                attribute,
                value,
                site,
            } = item
            {
                if info.binding(*aspect).is_none() {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        site,
                        format!(
                            "the discipline '{}' overrides an attribute of its {}, which binds no nature (LRM 3.6.2.5)",
                            discipline.name.text,
                            aspect.keyword()
                        ),
                    );
                    continue;
                }
                let name = attribute.text.as_str();
                match name {
                    "abstol" => {
                        if let Some(value) = self.tolerance(Some(value), site) {
                            info.abstols.push((*aspect, value));
                        }
                    }
                    "ddt_nature" | "idt_nature" => {
                        if let Some(related) = self.related_nature(name, Some(value), site) {
                            info.related.push((*aspect, related));
                        }
                    }
                    _ => self.report(
                        DiagnosticKind::InvalidDeclaration,
                        site,
                        format!("a discipline cannot override '{name}' (LRM 3.6.2.5)"),
                    ),
                }
            }
        }
        info.discrete = domain.unwrap_or(false);
        if let Some(site) = first_binding.filter(|_| info.discrete) {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!(
                    "the discrete discipline '{}' cannot bind natures (LRM 3.6.2.2)",
                    discipline.name.text
                ),
            );
        }
        if let (Some(potential), Some(flow)) = (&info.potential, &info.flow) {
            if potential == flow {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &discipline.name.site,
                    format!(
                        "the discipline '{}' binds the nature '{}' to both its potential and its flow",
                        discipline.name.text, potential
                    ),
                );
            }
        }
        self.disciplines.push(info);
    }

    /// Every nature derives from a declared nature, directly or through
    /// a discipline's binding, and from no cycle (LRM 3.6.1.1, 3.6.2.6).
    fn check_parents(&mut self) {
        for index in 0..self.natures.len() {
            let (name, site) = {
                let nature = &self.natures[index];
                (nature.name.clone(), nature.site.clone())
            };
            let mut current = index;
            let mut visited = vec![index];
            loop {
                let parent = self.natures[current].parent.clone();
                match parent {
                    None => {
                        self.natures[index].base = Some(current);
                        break;
                    }
                    Some(Parent::Nature(parent_name)) => match self.nature(&parent_name.text) {
                        Some(next) => current = next,
                        None => {
                            self.report(
                                DiagnosticKind::UnknownSymbol,
                                &parent_name.site,
                                format!("the nature '{}' is not declared", parent_name.text),
                            );
                            break;
                        }
                    },
                    Some(Parent::Discipline { discipline, aspect }) => {
                        let Some(found) = self.discipline(&discipline.text) else {
                            self.report(
                                DiagnosticKind::UnknownSymbol,
                                &discipline.site,
                                format!("the discipline '{}' is not declared", discipline.text),
                            );
                            break;
                        };
                        let Some(bound) = self.disciplines[found].binding(aspect) else {
                            self.report(
                                DiagnosticKind::InvalidDeclaration,
                                &discipline.site,
                                format!(
                                    "the discipline '{}' binds no {} nature to derive from",
                                    discipline.text,
                                    aspect.keyword()
                                ),
                            );
                            break;
                        };
                        match self.nature(bound) {
                            Some(next) => current = next,
                            None => {
                                self.report(
                                    DiagnosticKind::UnknownSymbol,
                                    &discipline.site,
                                    format!("the nature '{bound}' is not declared"),
                                );
                                break;
                            }
                        }
                    }
                }
                if visited.contains(&current) {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &site,
                        format!("the nature '{name}' derives from itself"),
                    );
                    break;
                }
                visited.push(current);
            }
        }
    }

    fn check_related_natures(&mut self) {
        for index in 0..self.natures.len() {
            let nature = &self.natures[index];
            let base = nature.parent.as_ref().and(nature.base);
            for related in nature.related.clone() {
                self.check_related_nature(&related, base);
            }
        }
        for index in 0..self.disciplines.len() {
            for (aspect, related) in self.disciplines[index].related.clone() {
                let base = self.disciplines[index]
                    .binding(aspect)
                    .and_then(|name| self.base_nature(name));
                self.check_related_nature(&related, base);
            }
        }
    }

    fn check_related_nature(&mut self, related: &RelatedNature, inherited_from: Option<usize>) {
        let Some(target) = self.nature(&related.target.text) else {
            self.report(
                DiagnosticKind::UnknownSymbol,
                &related.target.site,
                format!("the nature '{}' is not declared", related.target.text),
            );
            return;
        };
        // Every valid override preserves the related base, so any derivation
        // must match the root's declaration (or the root itself by default).
        let inherited = inherited_from.and_then(|base| {
            self.natures[base]
                .related
                .iter()
                .find(|parent| parent.attribute == related.attribute)
                .map_or(Some(base), |parent| self.base_nature(&parent.target.text))
        });
        if let (Some(inherited), Some(actual)) = (inherited, self.natures[target].base) {
            if inherited != actual {
                let attribute = &related.attribute;
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &related.target.site,
                    format!("'{attribute}' must name a nature with the same base as the inherited '{attribute}' (LRM 3.6.1.2)"),
                );
            }
        }
    }

    /// Whether `name` is the access function of a discipline's nature, or of
    /// any nature.
    fn is_access_function(&self, name: &str) -> bool {
        self.natures
            .iter()
            .any(|nature| nature.access.as_deref() == Some(name))
    }

    fn nature(&self, name: &str) -> Option<usize> {
        self.natures.iter().position(|n| n.name == name)
    }

    fn discipline(&self, name: &str) -> Option<usize> {
        self.disciplines.iter().position(|d| d.name == name)
    }

    /// The nature `name` derives from, or `None` when the derivation is
    /// missing or cyclic.
    fn base_nature(&self, name: &str) -> Option<usize> {
        self.natures[self.nature(name)?].base
    }

    /// An unbound aspect has no nature. A bound but unresolved nature has
    /// already been diagnosed during declaration or parent resolution.
    fn terminal_natures(&self, discipline: &DisciplineInfo) -> Option<[Option<usize>; 2]> {
        let base = |binding: &Option<String>| match binding {
            Some(name) => self.base_nature(name).map(Some),
            None => Some(None),
        };
        Some([base(&discipline.potential)?, base(&discipline.flow)?])
    }
}

/// What a name in scope refers to.
#[derive(Debug, Clone, PartialEq)]
enum Binding {
    Net(usize),
    Branch(usize),
    /// A named block of the scope (LRM 5.3.2).
    Block,
    /// A parameter: its index in the model.
    Parameter(usize),
    /// An alias of a parameter, which has no value of its own in the
    /// equations of the module (LRM 3.4.7). The alias it names is in
    /// [`Model::aliases`] once resolved.
    Alias,
    /// A user-defined analog function (LRM 4.7).
    Function,
    Variable {
        index: usize,
        value: VariableValue,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct VariableValue {
    number: Number,
    /// Most recent write reaching this binding, including in either arm
    /// of a merge. Two deferred values have no graph IDs to compare.
    last_write: usize,
    /// When this evaluation has assigned the variable by this point.
    assigned: Formula,
}

/// The reads of `target` in `value` that only pass its old value on to the
/// new one: those reached through `+`, `-`, `*` and parentheses alone. These
/// operations on reals raise no evaluation error and decide nothing, so a
/// value retained from an earlier evaluation shows only if the new value is
/// read in turn. Any other read, such as an argument, a condition or a
/// divisor, is an ordinary one.
fn carried_reads(value: &Expr, target: &str) -> HashSet<*const Name> {
    let mut found = HashSet::new();
    let mut pending = vec![value];
    while let Some(expr) = pending.pop() {
        match &expr.kind {
            ExprKind::Ident(name) if name.text == target => {
                found.insert(name as *const Name);
            }
            ExprKind::Paren(inner) | ExprKind::Unary(UnaryOp::Plus | UnaryOp::Minus, inner) => {
                pending.push(inner);
            }
            ExprKind::Binary(
                BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply,
                left,
                right,
            ) => pending.extend([&**left, &**right]),
            _ => {}
        }
    }
    found
}

/// The most function calls one inside another that are expanded.
const MAX_CALL_DEPTH: usize = 64;

/// The most function calls expanded for one analog block, or in checking one
/// function: each call copies the body, so calls of calls multiply.
const MAX_CALLS: usize = 10_000;

/// A resolved numeric expression. Type checking and control flow still use
/// its type and constancy when an operation has no graph representation.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Number {
    ty: Type,
    constant: bool,
    node: Option<NodeId>,
}

impl Number {
    fn from_node(graph: &Graph, id: NodeId) -> Number {
        let node = graph.node(id);
        Number {
            ty: node.ty,
            constant: node.constant,
            node: Some(id),
        }
    }

    fn literal_condition(self, graph: &Graph) -> Option<bool> {
        match graph.node(self.node?).kind {
            NodeKind::Integer(value) => Some(value != 0),
            NodeKind::Real(value) => Some(value != 0.0),
            _ => None,
        }
    }

    /// The arms already have a common type. With a deferred operand a
    /// literal test can still determine the result.
    fn select(self, graph: &mut Graph, then: Number, otherwise: Number, site: &Site) -> Number {
        if let (Some(condition), Some(left), Some(right)) = (self.node, then.node, otherwise.node) {
            let node = graph.push(
                NodeKind::Select {
                    condition,
                    then: left,
                    otherwise: right,
                },
                then.ty,
                site.clone(),
            );
            return Self::from_node(graph, node);
        }
        match self.literal_condition(graph) {
            Some(true) => then,
            Some(false) => otherwise,
            None => Number::unlowered(
                then.ty,
                self.constant && then.constant && otherwise.constant,
            ),
        }
    }

    fn unlowered(ty: Type, constant: bool) -> Self {
        Self {
            ty,
            constant,
            node: None,
        }
    }

    fn map(self, ty: Type, build: impl FnOnce(NodeId) -> NodeId) -> Self {
        Self {
            ty,
            node: self.node.map(build),
            ..self
        }
    }
}

#[derive(Debug, Clone)]
struct VariableUsage {
    name: String,
    writes: usize,
    first_write: Option<WriteContext>,
    /// When some other evaluation of the instance assigns it.
    assigned_elsewhere: Formula,
    /// The reads that some path reaches before an assignment, with when.
    unassigned_reads: Vec<(Site, Formula)>,
}

/// Identifies what writes a variable. The final assignment in an initial
/// event persists into later evaluations unless another context writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteContext {
    Analog,
    InitialStep(usize),
}

/// A module after name resolution and lowering.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub name: String,
    /// From `module` to `endmodule`.
    pub site: Site,
    /// The ports of the header, as indices into [`Model::nets`], in order.
    pub ports: Vec<usize>,
    pub nets: Vec<Net>,
    /// One entry per pair of nets with a branch potential, in the order of their
    /// first reference: the branch voltages, one graph input each.
    pub voltages: Vec<Voltage>,
    /// The named branches in the order of their declarations, then each
    /// unnamed branch the analog block refers to, in the order of its first
    /// reference.
    pub branches: Vec<Branch>,
    pub parameters: Vec<Parameter>,
    /// The aliases of its parameters, `aliasparam name = parameter;`, in
    /// declaration order (LRM 3.4.7).
    pub aliases: Vec<ParameterAlias>,
    /// The aliases of its multiplier, `aliasparam name = $mfactor;`, in
    /// declaration order (LRM 3.4.7, 9.18).
    pub mfactor_aliases: Vec<MfactorAlias>,
    /// The contributions of the analog block in statement order, with the
    /// arms of an `if` merged into one contribution per branch for inspection.
    /// Each is multiplied by the multiplier of the instance, as
    /// [`Model::mfactor`] reads it (LRM 6.3.6).
    pub contributions: Vec<Contribution>,
    /// The branches whose final source type shorts their two nets, and
    /// the per-instance conditions under which they do.
    pub collapses: Vec<Collapse>,
    /// The branch flows the circuit solves for: one for each branch that a
    /// potential contribution fixes, other than a short whose flow nothing
    /// reads, which is a [`Collapse`] instead.
    pub unknowns: Vec<FlowUnknown>,
    /// The resistive part and the charge of each unknown's equation, in the
    /// order of [`Model::unknowns`]. Populated by [`Model::split_flows`].
    pub residual_parts: Vec<Option<FlowParts>>,
    /// The flow of each branch, accumulated in statement execution order.
    /// `None` when nothing contributes to it (LRM 5.4.4: then the flow is zero).
    pub flows: Vec<Option<NodeId>>,
    /// The flow out of each net: the sum of the flows of the branches it is
    /// the first terminal of, less those of the branches it is the second
    /// terminal of, or `None` when no branch with a flow touches it.
    pub currents: Vec<Option<NodeId>>,
    /// The typed expression graph: the parameter defaults, the analog
    /// block, then the sums above.
    pub graph: Graph,
    /// The input node of `$mfactor` (LRM 9.18), `Input::Mfactor`: present
    /// when the module reads it or contributes a flow, as every
    /// contribution is scaled by it.
    pub mfactor: Option<NodeId>,
    /// The resistive part and the charge of each branch flow, in the order
    /// of [`Model::flows`]: `None` where nothing contributes to the branch.
    /// Populated by [`Model::split_flows`]. Call it again after editing the
    /// roots or replacing the graph to refresh both lists of parts.
    pub flow_parts: Vec<Option<FlowParts>>,
    /// The same for the current out of each net, in the order of
    /// [`Model::currents`].
    pub current_parts: Vec<Option<FlowParts>>,
    pub(crate) statement_checks: Vec<StatementCheck>,
    /// Stamps discarded by a change to the potential source type.
    /// Their already executed updates are still checked at DC.
    pub(crate) discarded_flows: Vec<NodeId>,
    /// The `idt` operators (LRM 4.5.4), in the order of their lowering. Each
    /// has an internal net of its own, whose potential is the integral and
    /// whose current in [`Model::currents`] is the residual of its equation.
    pub integrals: Vec<Integral>,
}

/// One `idt` operator: the nodes of its arguments and the net whose
/// potential solves it (LRM 4.5.4).
///
/// The net's current is `-x` for the integrand `x`, plus `ddt(y)` of the
/// potential `y`, so that the equation in time is `dy/dt = x`. Where the
/// value is fixed, at DC with an initial condition and wherever the reset is
/// nonzero, `-x` gives way to `y - ic`.
#[derive(Debug, Clone, PartialEq)]
pub struct Integral {
    /// The internal net, an index into [`Model::nets`].
    pub net: usize,
    /// The potential of the net: the value of the operator.
    pub value: NodeId,
    /// The integrand.
    pub integrand: NodeId,
    /// The initial condition, when one is written.
    pub initial: Option<NodeId>,
    /// The `assert` argument, a real, when one is written.
    pub reset: Option<NodeId>,
    /// The absolute tolerance on the integrand, a real, from the `abstol` or
    /// `nature` argument when one is written.
    pub tolerance: Option<NodeId>,
    /// The statement checks of the analog functions `tolerance` calls. Their
    /// errors are the tolerance's: they count where it is sampled.
    pub(crate) tolerance_checks: Vec<StatementCheck>,
    /// The condition the statement holding the operator executes under, which
    /// cannot change during a simulation. Where it is zero the value is zero.
    pub guard: Option<NodeId>,
    pub site: Site,
}

/// A net of the module.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub name: String,
    /// The discipline the net is declared with, when it is.
    pub discipline: Option<String>,
    /// The direction a port declaration gives it, when one does.
    pub direction: Option<Direction>,
    pub site: Site,
}

/// The potential difference between two nets, or a net and ground: one
/// input of the graph, in the direction of the named branch over these
/// nets when one is declared, else of the first reference.
#[derive(Debug, Clone, PartialEq)]
pub struct Voltage {
    /// The net the potential is measured from.
    pub plus: usize,
    /// The net it is measured to, or `None` for ground.
    pub minus: Option<usize>,
    /// The input node, `Input::Voltage(index)` of this entry.
    pub node: NodeId,
    pub site: Site,
}

/// A path between two nets, or a net and ground, that a contribution can
/// flow through (LRM 3.12).
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    /// The net the branch is directed from.
    pub plus: usize,
    /// The net it is directed to, or `None` for ground.
    pub minus: Option<usize>,
    /// The name of a named branch; `None` for the unnamed branch between
    /// these nets.
    pub name: Option<String>,
    /// Index into [`Model::voltages`] when the branch has a potential.
    pub voltage: Option<usize>,
    /// A port branch, `branch (<p>) name;`: its flow is the current into
    /// the port from outside the module (LRM 3.12.1).
    pub port: bool,
    pub site: Site,
}

/// A parameter with its identity, type, default and ranges (LRM 3.4).
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub site: Site,
    pub keyword: ParameterKeyword,
    pub ty: Type,
    /// Whether the declaration writes the type. Without one the type is that
    /// of the value (LRM 3.4.1).
    pub typed: bool,
    /// Declared in a named block: private to it, so no instance can
    /// override it (LRM 5.3.2).
    pub local: bool,
    /// The input node, `None` for a string parameter.
    pub input: Option<NodeId>,
    pub default: ParameterDefault,
    pub ranges: Vec<Range>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParameterDefault {
    /// The default as a node of the graph, which reads the parameters
    /// declared before it as inputs.
    Number(NodeId),
    /// The default was diagnosed and has no graph value.
    Unlowered,
    Text(String),
    /// Index of an earlier string parameter, resolved after overrides.
    TextParameter(usize),
}

/// Another name for a parameter, for overriding it (LRM 3.4.7).
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterAlias {
    pub name: String,
    /// The parameter it names, as an index into [`Model::parameters`].
    pub parameter: usize,
    pub site: Site,
}

/// Another name for the multiplier of the instance, for overriding it:
/// `aliasparam name = $mfactor;` (LRM 3.4.7, 9.18).
#[derive(Debug, Clone, PartialEq)]
pub struct MfactorAlias {
    pub name: String,
    pub site: Site,
}

/// One end of an [`Interval`].
#[derive(Debug, Clone, PartialEq)]
pub enum Bound {
    Value(NodeId),
    NegInf,
    Inf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    pub low: Bound,
    pub high: Bound,
    pub low_included: bool,
    pub high_included: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RangeBound {
    Interval(Interval),
    Single(NodeId),
}

/// A `from` or `exclude` range of a parameter, its bounds lowered (LRM 3.4.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    pub keyword: RangeKeyword,
    pub bound: RangeBound,
    pub site: Site,
}

/// One contribution statement: `value` flows through `branch`, in the
/// direction of the branch.
#[derive(Debug, Clone, PartialEq)]
pub struct Contribution {
    /// An index into [`Model::branches`].
    pub branch: usize,
    pub value: NodeId,
    /// From the access function to the semicolon.
    pub site: Site,
}

/// A short across a branch whose final source is a zero potential
/// contribution. Its two nets are one node while the collapse holds. Which
/// instances it holds for is decided when they bind, from what cannot
/// change during a simulation; the emitter writes that decision, and the
/// circuit gives the two nets one unknown.
#[derive(Debug, Clone, PartialEq)]
pub struct Collapse {
    /// An index into [`Model::branches`]: the shorted branch, whose two
    /// terminals are nets.
    pub branch: usize,
    /// The condition under which the branch ends as a short. It cannot
    /// change during a simulation. `None` means the short always holds.
    pub guard: Option<NodeId>,
    /// The access function of the contribution.
    pub site: Site,
}

/// The flow of a branch as an unknown of the circuit, with the equation that
/// determines it.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowUnknown {
    /// An index into [`Model::branches`].
    pub branch: usize,
    /// The input node, `Input::Flow(index)` of this entry: the flow of one
    /// instance, in the direction of the branch.
    pub node: NodeId,
    /// When the branch is a potential source.
    pub potential: Potential,
    /// The equation, zero at a solution: the branch potential less what is
    /// contributed to it where the branch is a potential source, else the
    /// unknown less the flow contributed to the branch.
    pub residual: NodeId,
    /// Where the branch is first read or contributed to.
    pub site: Site,
}

/// When a branch with a [`FlowUnknown`] is a potential source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potential {
    /// On every path.
    Always,
    /// On none: the branch is a flow source, or has no contribution.
    Never,
    /// Where the condition, which cannot change during a simulation, holds.
    When(NodeId),
}

/// The flows and currents of a model at one operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct OperatingPoint {
    /// The value of the equation of each of [`Model::unknowns`], zero at a
    /// solution.
    pub residuals: Vec<Value>,
    /// The flow of each branch, `None` where nothing contributes to it.
    pub flows: Vec<Option<Value>>,
    /// The current out of each net, `None` where no flow touches it.
    pub currents: Vec<Option<Value>>,
}

/// Why a parameter has no value.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ParameterError {
    Evaluation(EvalError),
    /// The default has no graph value.
    UnloweredDefault(usize),
    /// A value of a type the parameter does not take.
    Type {
        parameter: usize,
        value: Value,
    },
    /// A value outside all allowed ranges or inside an exclusion.
    OutOfRange {
        parameter: usize,
        value: Value,
    },
    /// An override of a `localparam` or of a parameter of a named block.
    NotOverridable(usize),
    /// An override that would change the type of a parameter declared
    /// without one, which the graph, typed at lowering, does not support.
    TypeChange {
        parameter: usize,
        value: Value,
    },
    /// A range of this parameter whose lower bound is not smaller than its
    /// upper bound (LRM 3.4.2).
    InvalidRange {
        parameter: usize,
    },
    /// The default of this parameter reads the simulation parameter `name`
    /// with `$simparam`, which is not supplied, and the call has no fallback
    /// (LRM 9.15).
    MissingSimparam {
        parameter: usize,
        name: String,
    },
}

impl From<EvalError> for ParameterError {
    fn from(error: EvalError) -> Self {
        ParameterError::Evaluation(error)
    }
}

impl std::error::Error for ParameterError {}

impl fmt::Display for ParameterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParameterError::Evaluation(error) => write!(f, "{error}"),
            ParameterError::UnloweredDefault(parameter) => {
                write!(f, "the default of parameter {parameter} was not lowered")
            }
            ParameterError::Type { parameter, value } => write!(
                f,
                "the value {value} has the wrong type for parameter {parameter}"
            ),
            ParameterError::OutOfRange { parameter, value } => write!(
                f,
                "the value {value} is out of range for parameter {parameter}"
            ),
            ParameterError::NotOverridable(parameter) => {
                write!(
                    f,
                    "parameter {parameter} is a localparam or local to a block and cannot be overridden"
                )
            }
            ParameterError::TypeChange { parameter, value } => write!(
                f,
                "the value {value} would change the type of parameter {parameter}, which declares none: this is not supported"
            ),
            ParameterError::InvalidRange { parameter } => write!(
                f,
                "a range of parameter {parameter} has a lower bound that is not smaller than its upper bound"
            ),
            ParameterError::MissingSimparam { parameter, name } => write!(
                f,
                "the default of parameter {parameter} reads the simulation parameter '{name}' with $simparam, which is not supplied, and the call has no fallback"
            ),
        }
    }
}

impl Model {
    /// The index of the module parameter called `name`. A parameter of a
    /// named block is not one.
    pub fn parameter(&self, name: &str) -> Option<usize> {
        self.parameters
            .iter()
            .position(|p| !p.local && p.name == name)
    }

    /// The parameter an alias of the module names, as an index into
    /// [`Model::parameters`] (LRM 3.4.7).
    pub fn alias(&self, name: &str) -> Option<usize> {
        self.aliases
            .iter()
            .find(|alias| alias.name == name)
            .map(|alias| alias.parameter)
    }

    /// Whether `name` is an alias of the multiplier of the instance,
    /// `aliasparam name = $mfactor;` (LRM 3.4.7, 9.18).
    pub fn mfactor_alias(&self, name: &str) -> bool {
        self.mfactor_aliases.iter().any(|alias| alias.name == name)
    }

    /// The index of the net called `name`.
    pub fn net(&self, name: &str) -> Option<usize> {
        self.nets.iter().position(|n| n.name == name)
    }

    /// The index of the named branch called `name`.
    pub fn branch(&self, name: &str) -> Option<usize> {
        self.branches
            .iter()
            .position(|b| b.name.as_deref() == Some(name))
    }

    /// The statements outside every loop that run `$finish`, `$fatal` or
    /// `$stop` (LRM 9.7), in statement order: the task, where it stands
    /// and the node its check reads, the task's argument.
    pub fn controls(&self) -> impl Iterator<Item = (Control, NodeId)> + '_ {
        self.statement_checks
            .iter()
            .filter_map(|check| Some((check.control?, check.value)))
    }

    /// The voltage of `branch` as the branch reads it: the input node of
    /// its nets, and whether the branch runs against their direction, in
    /// which case the voltage is the negation of the node. A flow-only
    /// branch and a port branch have no voltage.
    pub fn voltage_of(&self, branch: usize) -> Option<(NodeId, bool)> {
        let branch = self.branches.get(branch)?;
        let voltage = &self.voltages[branch.voltage?];
        let reversed = (branch.plus, branch.minus) != (voltage.plus, voltage.minus);
        Some((voltage.node, reversed))
    }

    /// The flows and currents of the model at `inputs`. Executed assignments,
    /// contributions and conditions are evaluated in statement order, even if
    /// their values are unused. Expressions with analog operators evaluate all
    /// their operands (LRM 4.2.3). Branch assignments and terminal currents
    /// must be finite (LRM 7.3.2.1 for branch assignments). A reached
    /// `$finish`, `$fatal` or `$stop` ends the evaluation with
    /// [`EvalError::Control`] (LRM 9.7).
    pub fn operating_point(&self, inputs: &Inputs<'_>) -> Result<OperatingPoint, EvalError> {
        let mut evaluation = self.graph.evaluation();
        for check in &self.statement_checks {
            if let Some(guard) = check.guard {
                if evaluation.read(guard, inputs)?.is_zero() {
                    continue;
                }
            }
            let value = evaluation.read(check.value, inputs)?;
            if let Some(control) = check.control {
                return Err(EvalError::Control {
                    task: control.task,
                    node: check.value,
                    span: control.span,
                });
            }
            if let Some(span) = check.branch_assignment {
                finite_flow(value, check.value, span)?;
            }
        }
        let mut read = |nodes: &[Option<NodeId>]| {
            nodes
                .iter()
                .map(|id| {
                    id.map(|id| {
                        let value = evaluation.read(id, inputs)?;
                        finite_flow(value, id, self.graph.node(id).site.start)
                    })
                    .transpose()
                })
                .collect::<Result<Vec<_>, _>>()
        };
        let residuals = self
            .unknowns
            .iter()
            .map(|unknown| Some(unknown.residual))
            .collect::<Vec<_>>();
        Ok(OperatingPoint {
            residuals: read(&residuals)?.into_iter().flatten().collect(),
            flows: read(&self.flows)?,
            currents: read(&self.currents)?,
        })
    }

    /// The value of every parameter at `temperature`, with `overrides`
    /// giving the value of a parameter at its index, or `None` to keep its
    /// default. A default is evaluated with the parameters declared before
    /// it at their final values, so an override reaches the defaults that
    /// read it (LRM 3.4). Every value is checked against the ranges of its
    /// parameter (LRM 3.4.2), and a `localparam` cannot be overridden.
    ///
    /// No simulation parameter is supplied: a `$simparam` in a default takes
    /// its fallback, and one without a fallback is an error. See
    /// [`Model::parameter_values_with`].
    pub fn parameter_values(
        &self,
        temperature: f64,
        overrides: &[Option<Value>],
    ) -> Result<Vec<Value>, ParameterError> {
        self.parameter_values_with(temperature, overrides, &[])
    }

    /// [`Model::parameter_values`], with the simulation parameters that a
    /// `$simparam` call in a default reads (LRM 9.15). The values returned
    /// do not change with the `simparams` of a later evaluation: give the
    /// same ones to [`Inputs`] to keep binding and evaluation consistent.
    pub fn parameter_values_with(
        &self,
        temperature: f64,
        overrides: &[Option<Value>],
        simparams: &[Simparam],
    ) -> Result<Vec<Value>, ParameterError> {
        let mut values: Vec<Value> = Vec::with_capacity(self.parameters.len());
        let mut evaluation = self.graph.evaluation();
        for (index, parameter) in self.parameters.iter().enumerate() {
            let value = match overrides.get(index).cloned().flatten() {
                Some(value) => {
                    if parameter.local || parameter.keyword == ParameterKeyword::Localparam {
                        return Err(ParameterError::NotOverridable(index));
                    }
                    let numeric = matches!(value.ty(), Type::Integer | Type::Real);
                    if !parameter.typed
                        && parameter.ty != Type::String
                        && numeric
                        && value.ty() != parameter.ty
                    {
                        return Err(ParameterError::TypeChange {
                            parameter: index,
                            value,
                        });
                    }
                    match value.clone().convert(parameter.ty) {
                        Some(value) => value,
                        None => {
                            return Err(ParameterError::Type {
                                parameter: index,
                                value,
                            })
                        }
                    }
                }
                None => match &parameter.default {
                    ParameterDefault::Unlowered => {
                        return Err(ParameterError::UnloweredDefault(index));
                    }
                    ParameterDefault::Text(text) => Value::String(text.clone()),
                    ParameterDefault::TextParameter(source) => values[*source].clone(),
                    ParameterDefault::Number(node) => {
                        let mut inputs = Inputs::new(&[], &values, temperature);
                        inputs.simparams = simparams;
                        evaluation
                            .read(*node, &inputs)
                            .map_err(|error| match error {
                                EvalError::MissingSimparam { name, .. } => {
                                    ParameterError::MissingSimparam {
                                        parameter: index,
                                        name,
                                    }
                                }
                                error => error.into(),
                            })?
                    }
                },
            };
            let inputs = Inputs::new(&[], &values, temperature);
            if !Self::within_ranges(index, &parameter.ranges, &value, &mut evaluation, &inputs)? {
                return Err(ParameterError::OutOfRange {
                    parameter: index,
                    value,
                });
            }
            values.push(value);
        }
        Ok(values)
    }

    fn within_ranges(
        parameter: usize,
        ranges: &[Range],
        value: &Value,
        evaluation: &mut Evaluation<'_>,
        inputs: &Inputs<'_>,
    ) -> Result<bool, ParameterError> {
        if ranges.is_empty() {
            return Ok(true);
        }
        let value = value.to_real();
        // The allowed intervals form a union. Without a from clause the
        // entire domain is allowed. Exclusions remove values from that set.
        let mut allowed = !ranges
            .iter()
            .any(|range| range.keyword == RangeKeyword::From);
        let mut excluded = false;
        let bound = |evaluation: &mut Evaluation<'_>, bound: &Bound| -> Result<f64, EvalError> {
            Ok(match bound {
                Bound::Value(node) => evaluation.read(*node, inputs)?.to_real(),
                Bound::NegInf => f64::NEG_INFINITY,
                Bound::Inf => f64::INFINITY,
            })
        };
        for range in ranges {
            let contains = match &range.bound {
                RangeBound::Single(node) => evaluation.read(*node, inputs)?.to_real() == value,
                RangeBound::Interval(interval) => {
                    let low = bound(evaluation, &interval.low)?;
                    let high = bound(evaluation, &interval.high)?;
                    if low >= high || low.is_nan() || high.is_nan() {
                        return Err(ParameterError::InvalidRange { parameter });
                    }
                    (low < value || (interval.low_included && low == value))
                        && (value < high || (interval.high_included && value == high))
                }
            };
            if contains {
                match range.keyword {
                    RangeKeyword::From => allowed = true,
                    // Go on, so that every interval is validated.
                    RangeKeyword::Exclude => excluded = true,
                }
            }
        }
        Ok(allowed && !excluded)
    }
}

/// Disciplines and base natures of the two terminals. An aspect exists
/// on the branch only when both terminals bind it (LRM 3.12).
#[derive(Clone, Copy)]
struct BranchBindings {
    disciplines: [usize; 2],
    potential: Option<(usize, usize)>,
    flow: Option<(usize, usize)>,
}

/// A signal access, resolved: the branch it names, the direction the
/// access writes that branch in, which can run against the branch's own,
/// and the aspect of the discipline its access function is bound to.
#[derive(Clone, Copy)]
struct Access {
    branch: usize,
    plus: usize,
    minus: Option<usize>,
    aspect: Aspect,
}

/// A branch identity shared by source discovery and statement lowering.
/// Named branches are declared before either pass. Unnamed branches are
/// created on first access, so only their unordered endpoints are stable.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum BranchKey {
    Named(usize),
    Unnamed(usize, Option<usize>),
}

/// A branch's flow inside the module and its scaled stamp in the circuit.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BranchFlow {
    equation: NodeId,
    stamp: NodeId,
}

/// The source type and value at a point in the analog statement list.
#[derive(Clone, Default)]
struct BranchState {
    flow: Option<BranchFlow>,
    /// Present where the branch is a potential source.
    potential: Option<PotentialState>,
}

/// The potential contributed to a branch.
#[derive(Clone)]
struct PotentialState {
    /// Where the branch is a potential source; `None` means everywhere.
    guard: Option<NodeId>,
    /// The sum of the contributions, zero where the branch is not a
    /// potential source; `None` when every one is a literal zero.
    value: Option<NodeId>,
    /// The access function of the last contribution.
    site: Site,
    /// The target of the last contribution as written, for a diagnostic.
    target: String,
    /// The target of a contribution made under a condition that can change
    /// during a simulation, for the diagnostic, with its place.
    varying: Option<(Site, String)>,
}

/// Why the second argument of a `ddx` is no probe (LRM 4.5.6).
const DDX_PROBE: &str = "the second argument of ddx must be a scalar node potential or a branch flow, such as V(a) or I(a, b) (LRM 4.5.6)";

/// What [`ModelRun::constant`] names while a parameter default is lowered.
const PARAMETER_DEFAULT: &str = "a parameter default";

/// One module being lowered.
struct ModelRun<'a, 'b> {
    run: &'b mut Run<'a>,
    model: Model,
    /// The names in scope, innermost last.
    names: Vec<(String, Binding)>,
    /// Where each open block's names begin in `names`.
    marks: Vec<usize>,
    /// Bindings for each branch, or `None` for a diagnosed declaration.
    branch_bindings: Vec<Option<BranchBindings>>,
    /// The contributions of each open statement list, innermost last.
    frames: Vec<Vec<Contribution>>,
    sources: Vec<BranchState>,
    /// Flow reads that wait for the final branch equations, by node.
    deferred: Vec<(NodeId, Access)>,
    /// The conditions that must hold to execute the current statement.
    guard: Option<NodeId>,
    /// The same, as far as it decides what a read can see.
    path: Formula,
    /// The formulas of the conditions met so far.
    reach: Conditions,
    variables: Vec<VariableUsage>,
    /// How many conditionals whose condition can change during a
    /// simulation enclose what is being lowered (LRM 4.5.15).
    conditionals: usize,
    /// The event whose body is being lowered, or ordinary analog code.
    write_context: WriteContext,
    /// Gives each initial event a distinct identity, including macro expansions.
    initial_steps: usize,
    /// The `while` loops that enclose what is being lowered, innermost
    /// last (LRM 5.9). Empty outside every loop.
    loop_runs: Vec<LoopRun>,
    /// The reads of the assignment being lowered that are not observations
    /// (see `carried_reads`).
    carried_reads: HashSet<*const Name>,
    /// Number of analog operators lowered. Comparing this before and after
    /// an expression detects operators in its syntax, even in nested calls.
    analog_operators: usize,
    /// Set while what is being lowered must be a constant expression,
    /// naming it for the diagnostic: a parameter default, a range bound or
    /// a declaration initialiser (LRM 3.4, Syntax 3-1).
    constant: Option<&'static str>,
    /// The one `$temperature` input node, when the module reads it.
    temperature: Option<NodeId>,
    /// The one `$mfactor` input node, when the module reads it or
    /// contributes a flow.
    mfactor: Option<NodeId>,
    /// The aliases declared so far, waiting for every module-level
    /// declaration to be read before their targets resolve.
    pending_aliases: Vec<(Name, AliasTarget)>,
    /// For each branch, whether a contribution anywhere in the module
    /// assigns its flow (LRM 5.4.2.2: a flow source).
    flow_sources: HashSet<BranchKey>,
    /// For each branch, whether a contribution anywhere in the module
    /// assigns its potential (LRM 5.4.2.2: a potential source), whose flow
    /// the circuit determines.
    potential_sources: HashSet<BranchKey>,
    /// Set while the source branches are found: their targets are resolved
    /// without keeping what resolving creates or says.
    quiet: bool,
    /// The symbolic derivatives built for the `ddx` calls so far.
    derivatives: Derivatives,
    /// The analog functions of the module, by name.
    functions: HashMap<String, Arc<AnalogFunction>>,
    /// The functions whose bodies are being expanded, outermost first.
    calls: Vec<String>,
    /// The calls expanded so far, against [`MAX_CALLS`].
    expanded: usize,
}

/// What selects one arm of an `if` chain or a `case`.
#[derive(Clone, Copy)]
enum Test<'a> {
    /// The condition written for an `if`.
    Condition(&'a Expr),
    /// The selector of a `case` equals one of an item's expressions.
    Matches {
        written: &'a Expr,
        selector: Number,
        values: &'a [Expr],
    },
}

/// A `while` loop whose body is being lowered.
struct LoopRun {
    /// The variables the loop carries or was to carry, in the order of
    /// their placeholders.
    carried: Vec<Pending>,
    /// The statements of the body, in order.
    checks: Vec<StatementCheck>,
}

/// A variable a loop carries while its body is being lowered.
struct Pending {
    /// The variable's index in `ModelRun::variables`.
    variable: usize,
    /// Where the variable's binding stands in `names`.
    position: usize,
    /// The node the test and the body read the variable through, or `None`
    /// when its entry value has no node and it is not carried.
    placeholder: Option<NodeId>,
    /// The variable's binding on entry to the loop.
    entry: VariableValue,
    /// The writes the body starts from: it assigns the variable when the
    /// count has grown.
    writes: usize,
    /// Reads recorded for this variable during the recurring test.
    test_reads: std::ops::Range<usize>,
}

/// What lowering an expression changes, for [`ModelRun::discard_to`].
struct ExpressionMark {
    len: usize,
    temperature: Option<NodeId>,
    mfactor: Option<NodeId>,
    operators: usize,
    branches: usize,
    voltages: usize,
    unknowns: usize,
    checks: usize,
    /// The statements recorded in the loop being lowered, if any.
    loop_checks: usize,
    discarded_flows: usize,
    deferred: usize,
    integrals: usize,
    nets: usize,
    derivatives: Derivatives,
}

/// State to restore when a loop iteration is resolved without lowering it.
struct Checkpoint {
    expression: ExpressionMark,
    names: Vec<(String, Binding)>,
    variables: Vec<VariableUsage>,
    parameters: usize,
    sources: Vec<BranchState>,
    frame: usize,
}

impl<'a, 'b> ModelRun<'a, 'b> {
    /// A module with nothing declared in it yet.
    fn new(run: &'b mut Run<'a>, name: String, site: Site) -> Self {
        Self {
            run,
            model: Model {
                name,
                site,
                ports: Vec::new(),
                nets: Vec::new(),
                voltages: Vec::new(),
                branches: Vec::new(),
                parameters: Vec::new(),
                aliases: Vec::new(),
                mfactor_aliases: Vec::new(),
                contributions: Vec::new(),
                collapses: Vec::new(),
                unknowns: Vec::new(),
                residual_parts: Vec::new(),
                flows: Vec::new(),
                currents: Vec::new(),
                graph: Graph::new(),
                mfactor: None,
                flow_parts: Vec::new(),
                current_parts: Vec::new(),
                statement_checks: Vec::new(),
                discarded_flows: Vec::new(),
                integrals: Vec::new(),
            },
            names: Vec::new(),
            marks: Vec::new(),
            branch_bindings: Vec::new(),
            frames: vec![Vec::new()],
            sources: Vec::new(),
            deferred: Vec::new(),
            guard: None,
            path: Formula::TRUE,
            reach: Conditions::default(),
            variables: Vec::new(),
            conditionals: 0,
            loop_runs: Vec::new(),
            carried_reads: HashSet::new(),
            analog_operators: 0,
            constant: None,
            write_context: WriteContext::Analog,
            initial_steps: 0,
            temperature: None,
            mfactor: None,
            pending_aliases: Vec::new(),
            flow_sources: HashSet::new(),
            potential_sources: HashSet::new(),
            quiet: false,
            derivatives: Derivatives::new(),
            functions: HashMap::new(),
            calls: Vec::new(),
            expanded: 0,
        }
    }

    /// Validates a numeric nature attribute using the ordinary constant
    /// expression rules (LRM 3.6.1.2–3.6.1.3). It has no module scope, and
    /// its graph is discarded after evaluating the expression.
    fn check_constant_attribute(
        run: &'b mut Run<'a>,
        value: &Expr,
        context: &'static str,
        target: Option<Type>,
    ) -> Option<f64> {
        let mut this = Self::new(run, String::new(), value.site.clone());
        let node = this.in_constant(context, |this| this.expression_for(value, target))?;
        let inputs = Inputs::new(&[], &[], 0.0);
        let error = match this.model.graph.evaluation().read(node, &inputs) {
            Ok(value) => return Some(value.to_real()),
            Err(error) => error,
        };
        let (failed, problem) = match error {
            EvalError::DivideByZero(id) => (id, "divides an integer by zero"),
            EvalError::RealOutOfRange(id) => (id, "converts a real that does not fit an integer"),
            EvalError::Domain(id) => (id, "takes an argument outside its domain"),
            EvalError::MissingInput(id)
            | EvalError::TypeMismatch(id)
            | EvalError::Unsupported(id)
            | EvalError::Ddt(id)
            | EvalError::NonFiniteFlow { node: id, .. }
            | EvalError::NonFiniteDerivative { node: id, .. }
            | EvalError::NonFiniteCharge { node: id, .. }
            | EvalError::IterationBound { node: id, .. }
            | EvalError::Control { node: id, .. } => (id, "has no value"),
            EvalError::MissingSimparam { node: id, .. } => (id, "reads no simulation parameter"),
        };
        let site = this.model.graph.node(failed).site.clone();
        this.report(
            DiagnosticKind::InvalidDeclaration,
            &site,
            format!("{context} cannot be evaluated: this operation {problem}"),
        );
        None
    }

    /// Every attribute value is a constant expression, and the standard
    /// `desc` and `units` take a string (LRM 2.9, 2.9.2). The values are
    /// not part of the model, so the nodes they lower to are discarded.
    fn check_attributes(&mut self, attributes: &[Attribute]) {
        for attribute in attributes {
            let name = attribute.name.text.as_str();
            let string = attribute
                .value
                .as_ref()
                .is_some_and(|value| match &ungroup(value).kind {
                    ExprKind::String(_) => true,
                    ExprKind::Ident(ident) => matches!(
                        self.lookup(&ident.text),
                        Some(&Binding::Parameter(index))
                            if self.model.parameters[index].ty == Type::String
                    ),
                    _ => false,
                });
            if string {
                continue;
            }
            if matches!(name, "desc" | "units") {
                let site = attribute
                    .value
                    .as_ref()
                    .map_or(&attribute.site, |value| &value.site);
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    format!("the attribute '{name}' needs a string (LRM 2.9.2)"),
                );
                continue;
            }
            let Some(value) = &attribute.value else {
                continue;
            };
            // An expression that is refused may already have added a branch
            // and its voltage, or the temperature input: all of them hold
            // nodes of the discarded graph.
            let graph = self.model.graph.clone();
            let temperature = self.temperature;
            let branches = self.model.branches.len();
            let voltages = self.model.voltages.len();
            let node = self.in_constant("an attribute value", |this| this.expression(value));
            // A value that depends on a parameter has no value yet; any
            // other failure to evaluate is in the expression itself.
            let failure = node.and_then(|node| {
                let inputs = Inputs::new(&[], &[], 0.0);
                match self.model.graph.evaluation().read(node, &inputs) {
                    Ok(_) | Err(EvalError::MissingInput(_)) => None,
                    Err(_) => Some(()),
                }
            });
            self.reach.truncate(graph.len());
            self.model.graph = graph;
            self.temperature = temperature;
            self.model.branches.truncate(branches);
            self.branch_bindings.truncate(branches);
            self.model.voltages.truncate(voltages);
            if failure.is_some() {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &value.site,
                    format!("the value of the attribute '{name}' cannot be evaluated"),
                );
            }
        }
    }

    fn lower(run: &'b mut Run<'a>, module: &Module) -> Model {
        let mut this = Self::new(run, module.name.text.clone(), module.site.clone());
        this.check_attributes(&module.attributes);
        // The nets and ports are declared first, then everything else in
        // source order, then the analog blocks: a branch can then stand
        // before the discipline of its nets, and a variable after the
        // block that reads it, as the module items of Annex A.1.4 may
        // stand in any order.
        for port in &module.ports {
            let listed = this.model.net(&port.name.text);
            if listed.is_some_and(|net| this.model.ports.contains(&net)) {
                this.report(
                    DiagnosticKind::DuplicateSymbol,
                    &port.name.site,
                    format!("the port '{}' is listed twice", port.name.text),
                );
                continue;
            }
            this.declare_net(
                &port.name,
                port.discipline.as_ref(),
                port.direction,
                &port.site,
            );
            if let Some(index) = this.model.net(&port.name.text) {
                this.model.ports.push(index);
            }
        }
        for item in &module.items {
            match item {
                Item::Ports(declaration) => this.port_declaration(declaration),
                Item::Nets(declaration) => this.net_declaration(declaration),
                _ => {}
            }
        }
        this.check_ports(module);
        // A function can be called before it is declared, so every name is
        // declared before any body is read.
        let functions: Vec<_> = module
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Function(function) => Some(Arc::new(function.clone())),
                _ => None,
            })
            .collect();
        for function in &functions {
            this.declare_function(function);
        }
        // Attributes of ports and nets are checked here, in source order, so
        // that they see the parameters declared before them.
        for item in &module.items {
            match item {
                Item::Ports(declaration) => this.check_attributes(&declaration.attributes),
                Item::Nets(declaration) => this.check_attributes(&declaration.attributes),
                Item::Branch(declaration) => this.branch_declaration(declaration),
                Item::Declaration(declaration) => this.declaration(declaration, false),
                Item::Alias(declaration) => this.alias_declaration(declaration),
                _ => {}
            }
        }
        this.resolve_aliases();
        for function in &functions {
            this.check_function(function);
        }
        // Block names are declared before any statement of their scope
        // resolves a name.
        for item in &module.items {
            if let Item::Analog(block) = item {
                this.declare_block_names(&block.body);
            }
        }
        this.find_sources(module);
        for item in &module.items {
            if let Item::Analog(block) = item {
                this.check_attributes(&block.attributes);
                this.statement(&block.body);
            }
        }
        this.finish();
        this.model.mfactor = this.mfactor;
        this.model
    }

    /// Marks every branch a contribution anywhere in the module makes a
    /// flow source or a potential source (LRM 5.4.2.2), so that a read of
    /// a flow knows its branch for what it is wherever it stands. The target
    /// of each contribution is resolved once; what resolving creates, and
    /// what it would say of a bad target, is not kept.
    fn find_sources(&mut self, module: &Module) {
        let saved = self.checkpoint();
        self.quiet = true;
        for item in &module.items {
            if let Item::Analog(block) = item {
                self.sources_in(&block.body);
            }
        }
        self.quiet = false;
        self.restore(saved);
    }

    fn branch_key(&self, index: usize) -> BranchKey {
        let branch = &self.model.branches[index];
        if branch.name.is_some() {
            return BranchKey::Named(index);
        }
        match branch.minus {
            Some(minus) => BranchKey::Unnamed(branch.plus.min(minus), Some(branch.plus.max(minus))),
            None => BranchKey::Unnamed(branch.plus, None),
        }
    }

    fn sources_in(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Contribution { target, .. } => {
                let ExprKind::Call(call) = &ungroup(target).kind else {
                    return;
                };
                let Some(access) = self.access(&call.callee, &call.arguments, &target.site, false)
                else {
                    return;
                };
                if self.model.branches[access.branch].port {
                    return;
                }
                let key = self.branch_key(access.branch);
                let sources = match access.aspect {
                    Aspect::Flow => &mut self.flow_sources,
                    Aspect::Potential => &mut self.potential_sources,
                };
                sources.insert(key);
            }
            StatementKind::Block(block) => {
                for statement in &block.statements {
                    self.sources_in(statement);
                }
            }
            StatementKind::If(if_statement) => {
                for (_, arm) in &if_statement.arms {
                    self.sources_in(arm);
                }
                if let Some(otherwise) = &if_statement.otherwise {
                    self.sources_in(otherwise);
                }
            }
            StatementKind::Case(case) => {
                for body in case_bodies(case) {
                    self.sources_in(body);
                }
            }
            StatementKind::While { body, .. } | StatementKind::InitialStep(body) => {
                self.sources_in(body)
            }
            _ => {}
        }
    }

    fn report(&mut self, kind: DiagnosticKind, site: &Site, message: impl Into<String>) {
        if !self.quiet {
            self.run.report(kind, site, message);
        }
    }

    fn ty(&self, node: NodeId) -> Type {
        self.model.graph.get(node).map_or(Type::Real, |n| n.ty)
    }

    fn zero(&mut self, ty: Type, site: &Site) -> NodeId {
        match ty {
            Type::Integer => self.model.graph.integer(0, site.clone()),
            _ => self.model.graph.real(0.0, site.clone()),
        }
    }

    /// The node as type `ty`, converted as the LRM does on assignment
    /// (4.2.1); a string has no numeric value and is a diagnostic.
    fn converted(&mut self, node: NodeId, ty: Type, site: &Site) -> NodeId {
        let from = self.ty(node);
        match (from, ty) {
            (Type::Real, Type::Integer) => {
                self.model
                    .graph
                    .push(NodeKind::ToInteger(node), Type::Integer, site.clone())
            }
            (_, Type::Real) if from != Type::Real => {
                self.model
                    .graph
                    .push(NodeKind::ToReal(node), Type::Real, site.clone())
            }
            _ => node,
        }
    }

    fn as_real(&mut self, node: NodeId, site: &Site) -> NodeId {
        self.converted(node, Type::Real, site)
    }

    /// The one `$mfactor` input node (LRM 9.18), created when the module
    /// first reads it or contributes a flow.
    fn mfactor_input(&mut self, site: &Site) -> NodeId {
        match self.mfactor {
            Some(node) => node,
            None => {
                let node = self
                    .model
                    .graph
                    .input(Input::Mfactor, Type::Real, site.clone());
                self.mfactor = Some(node);
                node
            }
        }
    }

    /// Lowers `read` as a constant expression, where a variable, a signal
    /// or an environment function is a diagnostic (LRM 3.4).
    fn in_constant<T>(&mut self, what: &'static str, read: impl FnOnce(&mut Self) -> T) -> T {
        let previous = self.constant.replace(what);
        let result = read(self);
        self.constant = previous;
        result
    }

    // ---- names ----

    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.names
            .iter()
            .rev()
            .find_map(|(n, b)| (n == name).then_some(b))
    }

    /// ` of the parameter 'X'` when the alias `name` was resolved to a
    /// parameter, else nothing: the rest of a message about an alias.
    fn of_its_parameter(&self, name: &str) -> String {
        self.model
            .aliases
            .iter()
            .find(|alias| alias.name == name)
            .map_or_else(String::new, |alias| {
                format!(
                    " of the parameter '{}'",
                    self.model.parameters[alias.parameter].name
                )
            })
    }

    fn declare_name(&mut self, name: &Name, binding: Binding) {
        let mark = self.marks.last().copied().unwrap_or(0);
        let conflict = self
            .names
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, (text, binding))| {
                let reserved = index >= mark || *binding == Binding::Alias;
                (reserved && text == &name.text).then_some(binding)
            });
        match conflict {
            Some(Binding::Alias) => self.report(
                DiagnosticKind::DuplicateSymbol,
                &name.site,
                format!(
                    "'{}' is an alias, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
                    name.text
                ),
            ),
            Some(_) => self.report(
                DiagnosticKind::DuplicateSymbol,
                &name.site,
                format!("'{}' is declared twice in one scope", name.text),
            ),
            None => {}
        }
        self.names.push((name.text.clone(), binding));
    }

    /// `aliasparam name = parameter;` (LRM 3.4.7). The alias is a name of
    /// the module's scope from here on, so a declaration that clashes with
    /// it is a duplicate. Which parameter it names is resolved once every
    /// module-level declaration is read, as the module items of Annex A.1.4
    /// may stand in any order.
    fn alias_declaration(&mut self, declaration: &AliasDeclaration) {
        self.check_attributes(&declaration.attributes);
        if self.names.iter().any(|(n, _)| n == &declaration.name.text) {
            self.report(
                DiagnosticKind::DuplicateSymbol,
                &declaration.name.site,
                format!(
                    "'{}' is already declared, and an alias name shall not occur elsewhere in the module (LRM 3.4.7)",
                    declaration.name.text
                ),
            );
            return;
        }
        self.names
            .push((declaration.name.text.clone(), Binding::Alias));
        self.pending_aliases
            .push((declaration.name.clone(), declaration.target.clone()));
    }

    /// Binds each alias to the parameter it names (LRM 3.4.7).
    fn resolve_aliases(&mut self) {
        for (name, target) in std::mem::take(&mut self.pending_aliases) {
            match target {
                AliasTarget::Parameter(parameter) => match self.lookup(&parameter.text).cloned() {
                    Some(Binding::Parameter(index)) => self.model.aliases.push(ParameterAlias {
                        name: name.text,
                        parameter: index,
                        site: name.site,
                    }),
                    found => {
                        let (kind, what) = match found {
                            None => (DiagnosticKind::UnknownSymbol, "is not declared"),
                            Some(Binding::Alias) => (
                                DiagnosticKind::InvalidDeclaration,
                                "is an alias, not a parameter",
                            ),
                            Some(_) => (DiagnosticKind::InvalidDeclaration, "is not a parameter"),
                        };
                        self.report(
                            kind,
                            &parameter.site,
                            format!(
                                "'{}' {what}: an alias names a parameter of the module (LRM 3.4.7)",
                                parameter.text
                            ),
                        );
                    }
                },
                AliasTarget::System(system) => self.alias_of_system_function(name, system),
            }
        }
    }

    /// An alias of a hierarchical parameter system function, such as
    /// `$mfactor` (LRM 3.4.7, 9.18): the name overrides the multiplier of
    /// the instance. The geometrical functions are not lowered, so neither
    /// are their aliases.
    fn alias_of_system_function(&mut self, alias: Name, system: Name) {
        const FUNCTIONS: &[&str] = &[
            "$mfactor",
            "$xposition",
            "$yposition",
            "$angle",
            "$hflip",
            "$vflip",
        ];
        if system.text == "$mfactor" {
            self.model.mfactor_aliases.push(MfactorAlias {
                name: alias.text,
                site: alias.site,
            });
        } else if FUNCTIONS.contains(&system.text.as_str()) {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                &system.site,
                format!(
                    "the alias '{}' of the hierarchical parameter system function '{}' is not lowered: the value of that function is not an input of the graph (LRM 3.4.7, 9.18)",
                    alias.text, system.text
                ),
            );
        } else {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                &system.site,
                format!(
                    "'{}' is not a hierarchical parameter system function: an alias names a parameter, or one of $mfactor, $xposition, $yposition, $angle, $hflip and $vflip (LRM 3.4.7, 9.18)",
                    system.text
                ),
            );
        }
    }

    // ---- nets, ports and branches ----

    fn declare_net(
        &mut self,
        name: &Name,
        discipline: Option<&Name>,
        direction: Option<Direction>,
        site: &Site,
    ) {
        let discipline = discipline.map(|discipline| {
            if self.run.discipline(&discipline.text).is_none() {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &discipline.site,
                    format!("the discipline '{}' is not declared", discipline.text),
                );
            }
            discipline.text.clone()
        });
        let declared_before = match self.lookup(&name.text) {
            Some(&Binding::Net(index)) => self.model.nets[index].discipline.is_some(),
            _ => false,
        };
        if let Some(discipline) = &discipline {
            let discrete = self
                .run
                .discipline(discipline)
                .is_some_and(|index| self.run.disciplines[index].discrete);
            // Verilog-A has no discrete domain, whether or not any branch
            // reaches the net (LRM Annex C.4).
            if discrete && !declared_before {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &name.site,
                    format!(
                        "the net '{}' is of the discrete discipline '{discipline}': an analog signal needs a continuous discipline",
                        name.text
                    ),
                );
            }
        }
        if let Some(&Binding::Net(index)) = self.lookup(&name.text) {
            let existing = self.model.nets[index].discipline.clone();
            if let Some(new) = discipline {
                match &existing {
                    Some(old) if *old != new => self.report(
                        DiagnosticKind::DuplicateSymbol,
                        site,
                        format!(
                            "the net '{}' is declared with two disciplines, '{old}' and '{new}'",
                            name.text
                        ),
                    ),
                    _ => self.model.nets[index].discipline = Some(new),
                }
            }
            if direction.is_some() {
                if self.model.nets[index].direction.is_some() {
                    self.report(
                        DiagnosticKind::DuplicateSymbol,
                        &name.site,
                        format!(
                            "the direction of the port '{}' is declared twice",
                            name.text
                        ),
                    );
                } else {
                    self.model.nets[index].direction = direction;
                }
            }
            return;
        }
        if self.lookup(&name.text).is_some() {
            self.report(
                DiagnosticKind::DuplicateSymbol,
                &name.site,
                format!("'{}' is declared twice in one scope", name.text),
            );
        }
        self.names
            .push((name.text.clone(), Binding::Net(self.model.nets.len())));
        self.model.nets.push(Net {
            name: name.text.clone(),
            discipline,
            direction,
            site: site.clone(),
        });
    }

    fn port_declaration(&mut self, declaration: &PortDeclaration) {
        for name in &declaration.names {
            let in_header = self
                .model
                .net(&name.text)
                .is_some_and(|net| self.model.ports.contains(&net));
            if !in_header {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &name.site,
                    format!(
                        "'{}' has a port direction but is not a port of the module header",
                        name.text
                    ),
                );
                continue;
            }
            self.declare_net(
                name,
                declaration.discipline.as_ref(),
                Some(declaration.direction),
                &declaration.site,
            );
        }
    }

    /// Check direction and discipline together after reconciling the
    /// declarations in the header and the body (LRM 1.3.4, 6.5.2.2).
    fn check_ports(&mut self, module: &Module) {
        for port in &module.ports {
            let net = &self.model.nets[self.model.net(&port.name.text).expect("declared port")];
            match net.direction {
                None => self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &port.name.site,
                    format!(
                        "the port '{}' needs a direction (LRM 6.5.2.2)",
                        port.name.text
                    ),
                ),
                Some(Direction::Inout) => {
                    let discipline = net
                        .discipline
                        .as_deref()
                        .and_then(|name| self.run.discipline(name));
                    if discipline.is_some_and(|index| {
                        let info = &self.run.disciplines[index];
                        info.potential.is_some() != info.flow.is_some()
                    }) {
                        self.report(
                            DiagnosticKind::InvalidDeclaration,
                            &port.name.site,
                            format!(
                                "the signal-flow port '{}' must be input or output (LRM 1.3.4)",
                                port.name.text
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn net_declaration(&mut self, declaration: &NetDeclaration) {
        for name in &declaration.names {
            self.declare_net(name, Some(&declaration.discipline), None, &declaration.site);
        }
    }

    /// Both a named branch and a direct access require distinct terminals.
    fn distinct_terminals(&mut self, plus: usize, minus: usize, site: &Site) -> bool {
        if plus != minus {
            return true;
        }
        self.report(
            DiagnosticKind::InvalidBranch,
            site,
            format!(
                "a signal access over '{}' and over the same net is not a branch",
                self.model.nets[plus].name
            ),
        );
        false
    }

    fn branch_declaration(&mut self, declaration: &BranchDeclaration) {
        self.check_attributes(&declaration.attributes);
        let mut terminals = Vec::new();
        let mut port = false;
        for terminal in &declaration.terminals {
            let name = terminal.name();
            match self.lookup(&name.text) {
                Some(Binding::Net(index)) => terminals.push(*index),
                _ => self.report(
                    DiagnosticKind::InvalidBranch,
                    &name.site,
                    format!(
                        "'{}' is not a declared net: a branch terminal is a net",
                        name.text
                    ),
                ),
            }
            if matches!(terminal, Terminal::Port(_)) {
                port = true;
                let is_port = self
                    .model
                    .net(&name.text)
                    .is_some_and(|net| self.model.ports.contains(&net));
                if !is_port {
                    self.report(
                        DiagnosticKind::InvalidBranch,
                        &name.site,
                        format!("'{}' is not a port of the module", name.text),
                    );
                }
            }
        }
        let (plus, minus) = match terminals.as_slice() {
            [plus] => (*plus, None),
            [plus, minus] => {
                if !self.distinct_terminals(*plus, *minus, &declaration.terminals[1].name().site) {
                    return;
                }
                (*plus, Some(*minus))
            }
            _ => return,
        };
        let bindings =
            self.resolve_terminals(plus, minus, &declaration.site)
                .map(|mut bindings| {
                    // A port branch only has a flow across the port boundary (LRM 3.12.1).
                    if port {
                        bindings.potential = None;
                    }
                    bindings
                });
        let voltage = bindings.and_then(|b| self.branch_voltage(plus, minus, b, &declaration.site));
        for name in &declaration.names {
            self.branch_bindings.push(bindings);
            self.declare_name(name, Binding::Branch(self.model.branches.len()));
            self.model.branches.push(Branch {
                plus,
                minus,
                name: Some(name.text.clone()),
                voltage,
                port,
                site: declaration.site.clone(),
            });
        }
    }

    /// The voltage of the pair of nets `(plus, minus)`, whichever way round
    /// it is written, created at its first reference in the direction
    /// written there.
    fn branch_voltage(
        &mut self,
        plus: usize,
        minus: Option<usize>,
        bindings: BranchBindings,
        site: &Site,
    ) -> Option<usize> {
        bindings.potential?;
        let reversed = minus.map(|minus| (minus, Some(plus)));
        if let Some(index) =
            self.model.voltages.iter().position(|v| {
                (v.plus, v.minus) == (plus, minus) || Some((v.plus, v.minus)) == reversed
            })
        {
            return Some(index);
        }
        let index = self.model.voltages.len();
        let node = self
            .model
            .graph
            .input(Input::Voltage(index), Type::Real, site.clone());
        self.model.voltages.push(Voltage {
            plus,
            minus,
            node,
            site: site.clone(),
        });
        Some(index)
    }

    /// The unnamed branch between `plus` and `minus`, created at its first
    /// reference in the direction written there (LRM 5.4.1: one unnamed
    /// branch between any two nets). A new branch gets a voltage input
    /// unless `voltage` is false: a `ddx` probe to ground names the branch
    /// without one. A subsequent ordinary access needs the voltage for
    /// reading the potential or stamping a flow contribution's gmin.
    fn unnamed_branch(
        &mut self,
        plus: usize,
        minus: Option<usize>,
        site: &Site,
        access_site: &Site,
        voltage: bool,
    ) -> Option<usize> {
        let reversed = minus.map(|minus| (minus, Some(plus)));
        if let Some(index) = self.model.branches.iter().position(|b| {
            b.name.is_none()
                && ((b.plus, b.minus) == (plus, minus) || Some((b.plus, b.minus)) == reversed)
        }) {
            if voltage && self.model.branches[index].voltage.is_none() {
                let bindings = self.branch_bindings[index]?;
                self.model.branches[index].voltage =
                    self.branch_voltage(plus, minus, bindings, site);
            }
            return Some(index);
        }
        let bindings = self.resolve_terminals(plus, minus, access_site)?;
        let voltage = if voltage {
            self.branch_voltage(plus, minus, bindings, site)
        } else {
            None
        };
        self.branch_bindings.push(Some(bindings));
        let index = self.model.branches.len();
        self.model.branches.push(Branch {
            plus,
            minus,
            name: None,
            voltage,
            port: false,
            site: site.clone(),
        });
        Some(index)
    }

    /// The continuous, compatible terminal disciplines (LRM 3.11.1, 3.12).
    /// A branch to ground takes its discipline from the explicit terminal.
    fn resolve_terminals(
        &mut self,
        plus: usize,
        minus: Option<usize>,
        site: &Site,
    ) -> Option<BranchBindings> {
        let mut discipline_of = |index: usize| {
            let net = &self.model.nets[index];
            if let Some(name) = &net.discipline {
                return self.run.discipline(name);
            }
            self.report(
                DiagnosticKind::InvalidBranch,
                site,
                format!(
                    "the net '{}' has no discipline: declare it with one, as 'electrical {};'",
                    net.name, net.name
                ),
            );
            None
        };
        let first = discipline_of(plus)?;
        let second = match minus {
            Some(minus) => discipline_of(minus)?,
            None => first,
        };
        let (a, b) = (&self.run.disciplines[first], &self.run.disciplines[second]);
        let [pa, fa] = self.run.terminal_natures(a)?;
        let [pb, fb] = self.run.terminal_natures(b)?;
        let potential = pa.zip(pb);
        let flow = fa.zip(fb);
        if let Some(minus) = minus {
            // A shared aspect must have compatible natures: a common base
            // or equal declared units (LRM 3.11.1).
            let compatible = |(left, right): (usize, usize)| {
                let units = &self.run.natures[left].units;
                left == right || (units.is_some() && *units == self.run.natures[right].units)
            };
            if a.discrete != b.discrete
                || !potential.is_none_or(compatible)
                || !flow.is_none_or(compatible)
            {
                self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    format!(
                        "the nets '{}' and '{}' have the disciplines '{}' and '{}', which are not compatible",
                        self.model.nets[plus].name, self.model.nets[minus].name, a.name, b.name
                    ),
                );
                return None;
            }
        }
        // Already diagnosed where the net is declared.
        if a.discrete {
            return None;
        }
        if potential.is_none() && flow.is_none() {
            self.report(
                DiagnosticKind::InvalidBranch,
                site,
                "the branch terminals share neither a potential nor a flow nature (LRM 3.12)",
            );
            return None;
        }
        Some(BranchBindings {
            disciplines: [first, second],
            potential,
            flow,
        })
    }

    /// Resolves a signal access `callee(arguments)`: the branch it names
    /// and the aspect its access function is bound to in the discipline of
    /// the branch (LRM 4.4, 5.5.1). The generic `potential` and `flow`
    /// name an aspect whatever the natures declare. A `ddx` probe resolves
    /// the same way, but a net it names to ground gets no voltage input:
    /// the probe is the identity of an unknown, not a read of it.
    fn access(
        &mut self,
        callee: &Callee,
        arguments: &[Expr],
        site: &Site,
        probe: bool,
    ) -> Option<Access> {
        let generic = match callee {
            Callee::Keyword("potential") => Some(Aspect::Potential),
            Callee::Keyword("flow") => Some(Aspect::Flow),
            Callee::Keyword(word) => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    format!("'{word}' is not an access function"),
                );
                return None;
            }
            Callee::System(name) => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    format!("'{name}' is not an access function"),
                );
                return None;
            }
            Callee::Identifier(_) => None,
        };
        let callee_site = match callee {
            Callee::Identifier(name) => name.site.clone(),
            _ => site.clone(),
        };
        let name = match callee {
            // A parameter or a variable of the same name keeps the module's
            // namespace, and the nature's access function is not available
            // (LRM 3.13.2).
            Callee::Identifier(name)
                if matches!(
                    self.lookup(&name.text),
                    Some(Binding::Parameter(_)) | Some(Binding::Variable { .. })
                ) =>
            {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &callee_site,
                    format!(
                        "'{}' is a parameter or a variable here, so it is not an access function or a supported function",
                        name.text
                    ),
                );
                return None;
            }
            Callee::Identifier(name) if self.lookup(&name.text) == Some(&Binding::Block) => {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &callee_site,
                    format!(
                        "'{}' is a named block here, so it is not an access function or a supported function",
                        name.text
                    ),
                );
                return None;
            }
            Callee::Identifier(name) if self.lookup(&name.text) == Some(&Binding::Alias) => {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &callee_site,
                    format!(
                        "'{}' is an alias here, so it is not an access function or a supported function",
                        name.text
                    ),
                );
                return None;
            }
            Callee::Identifier(name) if self.lookup(&name.text) == Some(&Binding::Function) => {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &callee_site,
                    format!(
                        "'{}' is an analog function here, so it is not an access function",
                        name.text
                    ),
                );
                return None;
            }
            Callee::Identifier(name) if self.lookup(&name.text).is_some() => {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    &callee_site,
                    format!(
                        "'{}' is a net or a branch here, so it is not an access function or a supported function",
                        name.text
                    ),
                );
                return None;
            }
            Callee::Identifier(name) => Some(name.text.clone()),
            _ => None,
        };
        // The branch the arguments name, in the direction they write it.
        let (branch, plus, minus) = match arguments {
            [Expr {
                kind: ExprKind::Ident(name),
                ..
            }] => {
                let binding = self.lookup(&name.text).cloned();
                let index = match binding {
                    Some(Binding::Branch(index)) => index,
                    Some(Binding::Net(index)) => {
                        self.unnamed_branch(index, None, &name.site, site, !probe)?
                    }
                    _ => {
                        self.report(
                            DiagnosticKind::InvalidBranch,
                            &name.site,
                            format!("'{}' is not a net or a branch", name.text),
                        );
                        return None;
                    }
                };
                (index, None, None)
            }
            [Expr {
                kind: ExprKind::Ident(first),
                ..
            }, Expr {
                kind: ExprKind::Ident(second),
                ..
            }] => {
                let bindings = (
                    self.lookup(&first.text).cloned(),
                    self.lookup(&second.text).cloned(),
                );
                let (Some(Binding::Net(plus)), Some(Binding::Net(minus))) = bindings else {
                    for name in [first, second] {
                        if !matches!(self.lookup(&name.text), Some(Binding::Net(_))) {
                            self.report(
                                DiagnosticKind::InvalidBranch,
                                &name.site,
                                format!(
                                    "'{}' is not a net: the two terminals of a signal access are nets",
                                    name.text
                                ),
                            );
                        }
                    }
                    return None;
                };
                if !self.distinct_terminals(plus, minus, &second.site) {
                    return None;
                }
                (
                    self.unnamed_branch(plus, Some(minus), &first.site, site, true)?,
                    Some(plus),
                    Some(minus),
                )
            }
            _ => {
                match &name {
                    Some(name) => self.report(
                        DiagnosticKind::UnknownSymbol,
                        &callee_site,
                        format!(
                            "'{name}' is neither an access function nor a supported function: a signal access takes one branch, or one net or two nets"
                        ),
                    ),
                    None => self.report(
                        DiagnosticKind::InvalidBranch,
                        site,
                        "a signal access takes one branch, or one net or two nets",
                    ),
                }
                return None;
            }
        };
        let bindings = self.branch_bindings[branch]?;
        let [first, second] = bindings.disciplines;
        let (a, b) = (&self.run.disciplines[first], &self.run.disciplines[second]);
        let own = &self.model.branches[branch];
        let description = if own.port {
            let name = own.name.as_deref().expect("a port branch has a name");
            format!("the port branch '{name}'")
        } else if first == second {
            format!("the discipline '{}'", a.name)
        } else {
            format!(
                "the branch between disciplines '{}' and '{}'",
                a.name, b.name
            )
        };
        let aspect = if let Some(aspect) = generic {
            let bound = match aspect {
                Aspect::Potential => bindings.potential,
                Aspect::Flow => bindings.flow,
            };
            if bound.is_none() {
                self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    format!(
                        "{description} binds no {} nature, so it has no {} access function",
                        aspect.keyword(),
                        aspect.keyword()
                    ),
                );
                return None;
            }
            if arguments.len() == 2 && first != second {
                self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    "generic access on an unnamed two-net branch requires the same discipline on both nets (LRM 5.5.1)",
                );
                return None;
            }
            aspect
        } else {
            let name = name.as_deref()?;
            // A nature-specific access name must match both terminals (LRM
            // 4.4). Distinct base natures can have equal units and different
            // access names, in which case a named branch allows generic access.
            let shared_access = |(left, right): (usize, usize)| {
                if left == right {
                    self.run.natures[left].access.as_deref()
                } else {
                    None
                }
            };
            let potential = bindings.potential.and_then(shared_access);
            let flow = bindings.flow.and_then(shared_access);
            match (potential == Some(name), flow == Some(name)) {
                (true, false) => Aspect::Potential,
                (false, true) => Aspect::Flow,
                (true, true) => {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &callee_site,
                        format!("'{name}' names both the potential and the flow of {description}"),
                    );
                    return None;
                }
                (false, false) => {
                    let list = match (potential, flow) {
                        (Some(p), Some(f)) => format!("{p} for the potential and {f} for the flow"),
                        (Some(p), None) => format!("{p} for the potential, and none for the flow"),
                        (None, Some(f)) => format!("none for the potential, and {f} for the flow"),
                        (None, None) => "no access function".to_string(),
                    };
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &callee_site,
                        format!(
                            "'{name}' is neither an access function of {description} ({list}) nor a supported function"
                        ),
                    );
                    return None;
                }
            }
        };
        Some(Access {
            branch,
            plus: plus.unwrap_or(own.plus),
            minus: minus.or(own.minus),
            aspect,
        })
    }

    /// The module's equations cannot read or drive a port branch's flow.
    /// Resolving the identity of the probe (in ddx) needs neither.
    fn reject_port_branch(&mut self, access: &Access, site: &Site) -> bool {
        let branch = &self.model.branches[access.branch];
        if branch.port {
            let name = branch.name.as_deref().expect("a port branch has a name");
            self.report(
                DiagnosticKind::ImplicitEquation,
                site,
                format!(
                    "the port branch '{name}' carries the current into its port from outside the module, which the module's equations do not determine"
                ),
            );
            return true;
        }
        false
    }

    // ---- declarations ----

    fn declaration(&mut self, declaration: &Declaration, in_block: bool) {
        match declaration {
            Declaration::Parameter(parameters) => self.parameters(parameters, in_block),
            Declaration::Variables(variables) => {
                let context = if in_block {
                    "a block initialiser"
                } else {
                    "a module-level initialiser"
                };
                self.declare_variables(variables, |this, variable, ty| {
                    this.initial_value(variable, ty, context)
                });
            }
        }
    }

    fn declare_variables(
        &mut self,
        declaration: &VariableDeclaration,
        mut value: impl FnMut(&mut Self, &Variable, Type) -> Number,
    ) {
        self.check_attributes(&declaration.attributes);
        let ty = match declaration.r#type {
            VariableType::Real => Type::Real,
            VariableType::Integer => Type::Integer,
        };
        for variable in &declaration.variables {
            let number = value(self, variable, ty);
            self.declare_variable(&variable.name, number);
        }
    }

    fn initial_value(&mut self, variable: &Variable, ty: Type, context: &'static str) -> Number {
        let site = &variable.name.site;
        let Some(initial) = &variable.initial else {
            let zero = self.zero(ty, site);
            return Number::from_node(&self.model.graph, zero);
        };
        // Every declaration initialiser is a constant expression (LRM 3.2, 5.3).
        let number = self
            .in_constant(context, |this| this.resolve(initial, Some(ty)))
            .unwrap_or(Number::unlowered(ty, true))
            .map(ty, |node| self.converted(node, ty, site));
        if let Some(node) = number.node {
            // Initialisation happens whether or not the block runs, but that
            // of a function's local only when and where the function is called.
            if self.calls.is_empty() {
                self.model.statement_checks.push(StatementCheck {
                    guard: None,
                    value: node,
                    branch_assignment: None,
                    control: None,
                });
            } else {
                self.check_statement(node);
            }
        }
        number
    }

    fn parameters(&mut self, declaration: &ParameterDeclaration, local: bool) {
        self.check_attributes(&declaration.attributes);
        let declared = declaration.r#type.map(|ty| match ty {
            ParameterType::Integer => Type::Integer,
            ParameterType::Real => Type::Real,
            ParameterType::String => Type::String,
            ParameterType::Realtime | ParameterType::Time => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &declaration.site,
                    "a parameter of type 'realtime' or 'time' is not supported: use 'real'",
                );
                Type::Real
            }
        });
        // A default is resolved when the model is bound, also in a named
        // block under '@(initial_step)': it is no part of the event.
        let enclosing = std::mem::replace(&mut self.write_context, WriteContext::Analog);
        for assignment in &declaration.assignments {
            let index = self.model.parameters.len();
            let site = assignment.name.site.clone();
            let (ty, default) = if declared == Some(Type::String) {
                (Type::String, self.text_default(assignment))
            } else {
                let number = if let ExprKind::String(_) = ungroup(&assignment.value).kind {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &assignment.value.site,
                        "a string is not the default of a numeric parameter: no conversion applies to strings (LRM 3.4.1)",
                    );
                    None
                } else {
                    self.in_constant(PARAMETER_DEFAULT, |this| {
                        this.resolve(&assignment.value, declared)
                    })
                };
                // The type of an untyped parameter follows its default
                // even when the expression has no graph node (LRM 3.4.1).
                let ty = declared
                    .or(number.map(|number| number.ty))
                    .unwrap_or(Type::Real);
                let default = number
                    .and_then(|number| number.node)
                    .map_or(ParameterDefault::Unlowered, |node| {
                        ParameterDefault::Number(self.converted(node, ty, &site))
                    });
                (ty, default)
            };
            let input = (ty != Type::String).then(|| {
                self.model
                    .graph
                    .input(Input::Parameter(index), ty, site.clone())
            });
            let ranges = self.ranges(ty, &assignment.ranges);
            if let Some(input) = input.filter(|_| ty == Type::Integer && !ranges.is_empty()) {
                self.reach.integer_ranges(&self.model.graph, input, &ranges);
            }
            self.model.parameters.push(Parameter {
                name: assignment.name.text.clone(),
                site: site.clone(),
                keyword: declaration.keyword,
                ty,
                typed: declared.is_some(),
                local,
                input,
                default,
                ranges,
            });
            // The parameter is bound after its default is read, so a
            // default can name only the parameters declared before it
            // (LRM 3.4), never itself.
            self.declare_name(&assignment.name, Binding::Parameter(index));
        }
        self.write_context = enclosing;
    }

    /// The default of a string parameter: a string literal, or a string
    /// parameter declared before it.
    fn text_default(&mut self, assignment: &ParameterAssignment) -> ParameterDefault {
        match &ungroup(&assignment.value).kind {
            ExprKind::String(text) => ParameterDefault::Text(text.clone()),
            ExprKind::Ident(name) => match self.lookup(&name.text).cloned() {
                Some(Binding::Parameter(index)) => match self.model.parameters[index].ty {
                    Type::String => ParameterDefault::TextParameter(index),
                    Type::Integer | Type::Real => {
                        self.report(
                            DiagnosticKind::InvalidType,
                            &name.site,
                            format!(
                                "the string parameter '{}' cannot default to the numeric parameter '{}': no conversion applies to strings (LRM 3.4.1)",
                                assignment.name.text, name.text
                            ),
                        );
                        ParameterDefault::Text(String::new())
                    }
                },
                _ => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &name.site,
                        format!(
                            "'{}' is not a string parameter declared before this one",
                            name.text
                        ),
                    );
                    ParameterDefault::Text(String::new())
                }
            },
            _ => {
                self.report(
                    DiagnosticKind::InvalidType,
                    &assignment.value.site,
                    "a string parameter defaults to a string literal or a string parameter: no conversion applies to strings (LRM 3.4.1)",
                );
                ParameterDefault::Text(String::new())
            }
        }
    }

    fn ranges(&mut self, ty: Type, ranges: &[ValueRange]) -> Vec<Range> {
        if ty == Type::String {
            for range in ranges {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &range.site,
                    "a string parameter cannot have a numeric range (LRM 3.4.2)",
                );
            }
            return Vec::new();
        }
        ranges
            .iter()
            .map(|range| {
                let bound = match &range.bound {
                    crate::ast::RangeBound::Interval(interval) => RangeBound::Interval(Interval {
                        low: self.bound(&interval.low),
                        high: self.bound(&interval.high),
                        low_included: interval.low_included,
                        high_included: interval.high_included,
                    }),
                    crate::ast::RangeBound::Single(single) => RangeBound::Single(
                        self.in_constant("a range bound", |this| this.expression(single))
                            .unwrap_or_else(|| self.zero(Type::Real, &range.site)),
                    ),
                };
                Range {
                    keyword: range.keyword,
                    bound,
                    site: range.site.clone(),
                }
            })
            .collect()
    }

    fn bound(&mut self, bound: &crate::ast::Bound) -> Bound {
        match bound {
            crate::ast::Bound::NegInf => Bound::NegInf,
            crate::ast::Bound::Inf => Bound::Inf,
            crate::ast::Bound::Expr(expr) => Bound::Value(
                self.in_constant("a range bound", |this| this.expression(expr))
                    .unwrap_or_else(|| self.zero(Type::Real, &expr.site)),
            ),
        }
    }

    // ---- statements ----

    fn statement(&mut self, statement: &Statement) {
        self.check_attributes(&statement.attributes);
        match &statement.kind {
            StatementKind::Assignment { target, value } => self.assignment(target, value),
            StatementKind::Contribution { target, value } => {
                self.contribution(target, value, &statement.site)
            }
            StatementKind::Block(block) => self.block(block),
            StatementKind::If(if_statement) => self.if_statement(if_statement, &statement.site),
            StatementKind::Case(case) => self.case_statement(case, &statement.site),
            StatementKind::While { condition, body } => {
                self.while_statement(condition, body, &statement.site)
            }
            StatementKind::SystemTask { name, arguments } => {
                self.system_task(name, arguments, &statement.site)
            }
            StatementKind::InitialStep(body) => self.initial_step(body, &statement.site),
            StatementKind::Empty => {}
        }
    }

    /// Lowers `@(initial_step) s` as `s`, run at every evaluation. The block
    /// keeps no variables between evaluations. Replay can reproduce the
    /// values retained from the event when the body computes the same values
    /// each time, writes its variables exclusively, and has no side effects.
    fn initial_step(&mut self, body: &Statement, site: &Site) {
        let restriction = if !self.calls.is_empty() {
            Some("an analog event control statement cannot stand in an analog function (LRM 4.7.1)")
        } else if self.in_loop() || self.conditionals > 0 {
            Some("'@(initial_step)' is not supported in a loop or in a conditional statement whose condition can change during the simulation")
        } else if self.in_initial_step() {
            Some("a nested '@(initial_step)' is not supported")
        } else {
            None
        };
        if let Some(message) = restriction {
            self.report(DiagnosticKind::UnsupportedOperation, site, message);
        }
        self.initial_steps += 1;
        let enclosing = std::mem::replace(
            &mut self.write_context,
            WriteContext::InitialStep(self.initial_steps),
        );
        self.statement(body);
        self.write_context = enclosing;
    }

    fn in_initial_step(&self) -> bool {
        self.write_context != WriteContext::Analog
    }

    /// Reports an operation that cannot be replayed under `@(initial_step)`.
    fn refuse_in_initial_step(&mut self, what: &str, site: &Site) -> bool {
        if !self.in_initial_step() {
            return false;
        }
        self.report(
            DiagnosticKind::UnsupportedOperation,
            site,
            format!("{what} is not supported under '@(initial_step)'"),
        );
        true
    }

    /// Declares, in the current scope, the names of the blocks `statement`
    /// puts there. An unnamed block without declarations opens no scope.
    fn declare_block_names(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Block(block) => match &block.name {
                Some(name) => self.declare_name(name, Binding::Block),
                None if block.declarations.is_empty() => {
                    for statement in &block.statements {
                        self.declare_block_names(statement);
                    }
                }
                None => {}
            },
            StatementKind::If(if_statement) => {
                for (_, arm) in &if_statement.arms {
                    self.declare_block_names(arm);
                }
                if let Some(otherwise) = &if_statement.otherwise {
                    self.declare_block_names(otherwise);
                }
            }
            StatementKind::Case(case) => {
                for body in case_bodies(case) {
                    self.declare_block_names(body);
                }
            }
            StatementKind::While { body, .. } | StatementKind::InitialStep(body) => {
                self.declare_block_names(body)
            }
            _ => {}
        }
    }

    fn block(&mut self, block: &Block) {
        if let Some(name) = block.name.as_ref().filter(|_| !self.calls.is_empty()) {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                &name.site,
                "a named block cannot stand in an analog function (LRM 4.7.1)",
            );
        }
        let scope = block.name.is_some() || !block.declarations.is_empty();
        if scope {
            self.marks.push(self.names.len());
            for declaration in &block.declarations {
                self.declaration(declaration, true);
            }
            for statement in &block.statements {
                self.declare_block_names(statement);
            }
        }
        for statement in &block.statements {
            self.statement(statement);
        }
        if scope {
            let mark = self.marks.pop().expect("a block pushed a mark");
            self.names.truncate(mark);
        }
    }

    fn assignment(&mut self, target: &Expr, value: &Expr) {
        let ExprKind::Ident(name) = &target.kind else {
            return;
        };
        let binding = self.names.iter().rposition(|(text, _)| *text == name.text);
        match binding.map(|position| (position, self.names[position].1.clone())) {
            Some((
                position,
                Binding::Variable {
                    index,
                    value: previous,
                },
            )) => {
                let ty = previous.number.ty;
                // Reading the target to compute its next value observes
                // nothing (see `carried_reads`).
                let carried = if ty == Type::Real {
                    carried_reads(value, &name.text)
                } else {
                    HashSet::new()
                };
                let carries = !carried.is_empty();
                let outer = std::mem::replace(&mut self.carried_reads, carried);
                let number = self
                    .resolve(value, Some(ty))
                    .unwrap_or(Number::unlowered(ty, false))
                    .map(ty, |node| self.converted(node, ty, &name.site));
                if let Some(node) = number.node {
                    self.check_statement(node);
                }
                self.carried_reads = outer;
                self.assign(position, index, name, number);
                if carries {
                    // The new value is as much this evaluation's own as the
                    // old one was: a later read of it is checked as such.
                    if let Binding::Variable { value, .. } = &mut self.names[position].1 {
                        value.assigned = previous.assigned;
                    }
                }
                return;
            }
            Some((_, Binding::Parameter(_))) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!(
                    "'{}' is a parameter, and a parameter cannot be assigned (LRM 3.4)",
                    name.text
                ),
            ),
            Some((_, Binding::Alias)) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!(
                    "'{}' is an alias{}, and an alias cannot be assigned (LRM 3.4.7)",
                    name.text,
                    self.of_its_parameter(&name.text)
                ),
            ),
            Some((_, Binding::Block)) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!("'{}' is a named block and cannot be assigned", name.text),
            ),
            Some((_, Binding::Function)) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!(
                    "'{}' is an analog function and cannot be assigned",
                    name.text
                ),
            ),
            Some((_, Binding::Net(_) | Binding::Branch(_))) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!(
                    "'{}' is a net or a branch and cannot be assigned",
                    name.text
                ),
            ),
            None => self.report(
                DiagnosticKind::UnknownSymbol,
                &name.site,
                format!("'{}' is not declared", name.text),
            ),
        }
        // A bad target does not prevent name resolution on the right.
        self.resolve(value, None);
    }

    fn contribution(&mut self, target: &Expr, value: &Expr, site: &Site) {
        if !self.calls.is_empty() {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "a contribution cannot stand in an analog function (LRM 4.7.1)",
            );
            self.resolve(value, None);
            return;
        }
        self.refuse_in_initial_step("a contribution", site);
        let access = self.contribution_target(target, site);
        let value_is_zero = is_zero_literal(value);
        let node = self.expression_for(value, Some(Type::Real));
        let (Some(access), Some(node)) = (access, node) else {
            return;
        };
        let node = self.as_real(node, site);
        let (own_plus, own_minus) = {
            let branch = &self.model.branches[access.branch];
            (branch.plus, branch.minus)
        };
        // A contribution against the direction of the branch is
        // the negation of its flow or potential (LRM 5.6.1.1).
        let value = if (own_plus, own_minus) != (access.plus, access.minus) {
            self.model.graph.push(
                NodeKind::Unary(UnaryOp::Minus, node),
                Type::Real,
                site.clone(),
            )
        } else {
            node
        };
        if access.aspect == Aspect::Potential {
            self.accumulate_potential(access.branch, value, value_is_zero, target, site);
            return;
        }
        let equation = value;
        // The simulator multiplies every contribution to a branch flow by
        // the multiplier of the instance, and a model cannot turn that off
        // (LRM 6.3.6).
        let mfactor = self.mfactor_input(site);
        let value = self.model.graph.push(
            NodeKind::Binary(BinaryOp::Multiply, mfactor, value),
            Type::Real,
            site.clone(),
        );
        self.accumulate_flow(access.branch, equation, value, site);
        self.frames
            .last_mut()
            .expect("the root frame")
            .push(Contribution {
                branch: access.branch,
                value,
                site: site.clone(),
            });
    }

    fn contribution_target(&mut self, target: &Expr, site: &Site) -> Option<Access> {
        let ExprKind::Call(call) = &target.kind else {
            return None;
        };
        let access = self
            .access(&call.callee, &call.arguments, &target.site, false)
            .filter(|access| !self.reject_port_branch(access, &target.site));
        if self.in_loop() {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "a contribution cannot stand in a 'while' loop (LRM 5.9)",
            );
            return None;
        }
        let access = access?;
        for net in [Some(access.plus), access.minus].into_iter().flatten() {
            if self.model.nets[net].direction == Some(Direction::Input) {
                self.report(
                    DiagnosticKind::InvalidBranch,
                    &target.site,
                    format!(
                        "a contribution cannot touch the input port '{}'",
                        self.model.nets[net].name
                    ),
                );
                return None;
            }
        }
        Some(access)
    }

    /// `V(a, b) <+ value`: the branch is a potential source whose potential
    /// is the sum of its contributions, and it discards any accumulated
    /// flow (LRM 5.6.1.3).
    fn accumulate_potential(
        &mut self,
        branch: usize,
        value: NodeId,
        value_is_zero: bool,
        target: &Expr,
        site: &Site,
    ) {
        let varying = self
            .guard
            .filter(|&guard| !self.model.graph.node(guard).constant)
            .map(|_| (target.site.clone(), target.to_string()));
        self.sources
            .resize(self.model.branches.len(), BranchState::default());
        let source = &mut self.sources[branch];
        if let Some(flow) = source.flow.take() {
            self.model.discarded_flows.push(flow.stamp);
        }
        let previous = source.potential.take();
        let sum = previous.as_ref().and_then(|p| p.value);
        let sum = if value_is_zero {
            sum
        } else {
            // An executed statement must still be checked if a later flow
            // contribution discards its potential.
            let total = add(&mut self.model.graph, sum, value, site);
            self.model.statement_checks.push(StatementCheck {
                guard: self.guard,
                value: total,
                branch_assignment: Some(site.start),
                control: None,
            });
            Some(total)
        };
        self.sources[branch].potential = Some(PotentialState {
            guard: None,
            value: sum,
            site: target.site.clone(),
            target: target.to_string(),
            varying: varying.or(previous.and_then(|p| p.varying)),
        });
    }

    fn check_statement(&mut self, value: NodeId) {
        self.record(StatementCheck {
            guard: self.guard,
            value,
            branch_assignment: None,
            control: None,
        });
    }

    /// A statement of a loop body runs once per iteration, so its check
    /// belongs to the innermost loop; any other runs once per evaluation.
    fn record(&mut self, check: StatementCheck) {
        match self.loop_runs.last_mut() {
            Some(run) => run.checks.push(check),
            None => self.model.statement_checks.push(check),
        }
    }

    fn in_loop(&self) -> bool {
        !self.loop_runs.is_empty()
    }

    fn accumulate_flow(&mut self, branch: usize, equation: NodeId, stamp: NodeId, site: &Site) {
        self.sources
            .resize(self.model.branches.len(), BranchState::default());
        let source = &mut self.sources[branch];
        let equation = add(
            &mut self.model.graph,
            source.flow.map(|flow| flow.equation),
            equation,
            site,
        );
        let stamp = add(
            &mut self.model.graph,
            source.flow.map(|flow| flow.stamp),
            stamp,
            site,
        );
        // An executed statement must still be checked if a later potential
        // contribution discards its flow (LRM 5.6.1.3).
        self.model.statement_checks.push(StatementCheck {
            guard: self.guard,
            value: stamp,
            branch_assignment: Some(site.start),
            control: None,
        });
        *source = BranchState {
            flow: Some(BranchFlow { equation, stamp }),
            potential: None,
        };
    }

    /// Narrows the path to where `node` is `when`, for an operand evaluated
    /// only then; returns the path to restore.
    fn narrow(&mut self, node: Option<NodeId>, when: bool) -> Formula {
        let enclosing = self.path;
        let mut formula = self.formula(node);
        if !when {
            formula = self.reach.not(formula);
        }
        self.path = self.reach.and(enclosing, formula);
        enclosing
    }

    /// When the condition `node` holds; `None` for one with no graph node.
    fn formula(&mut self, node: Option<NodeId>) -> Formula {
        match node {
            Some(node) => self.reach.truth(&self.model.graph, node),
            None => self.reach.unknown_condition(),
        }
    }

    /// Conjoin a test with the enclosing path. The logical operator skips
    /// the test when the enclosing path is inactive.
    fn extend_guard(&mut self, parent: Option<NodeId>, test: NodeId, site: &Site) -> NodeId {
        match parent {
            None => test,
            Some(parent) => self.model.graph.push(
                NodeKind::Binary(BinaryOp::LogicalAnd, parent, test),
                Type::Integer,
                site.clone(),
            ),
        }
    }

    /// The system tasks of the analog block (LRM 9.7). `$strobe`, `$warning`
    /// and `$error` print at run time and add nothing to the graph; their
    /// arguments are lowered so that a name they cannot resolve is still
    /// diagnosed. `$finish`, `$fatal` and `$stop` end or suspend the
    /// simulation: each records a check that carries the task, so that a
    /// reached one is [`EvalError::Control`] (LRM 9.7), and its argument is
    /// read for its errors alone. A wrong argument form is a diagnostic.
    /// Every other system task is not supported.
    fn system_task(&mut self, name: &Name, arguments: &[Expr], site: &Site) {
        self.refuse_in_initial_step("a system task", site);
        let task = name.text.as_str();
        let control = match task {
            "$strobe" => {
                self.message(task, arguments, true, site);
                None
            }
            "$warning" | "$error" => {
                self.message(task, arguments, false, site);
                None
            }
            "$finish" | "$stop" => {
                if arguments.len() > 1 {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        format!(
                            "'{task}' takes at most one argument, a number, {} given",
                            arguments.len()
                        ),
                    );
                }
                let number = arguments
                    .iter()
                    .filter_map(|argument| self.number_of(task, argument))
                    .next();
                Some((
                    if task == "$finish" {
                        ControlTask::Finish
                    } else {
                        ControlTask::Stop
                    },
                    number,
                ))
            }
            "$fatal" => {
                // `$fatal [ ( finish_number [ , message... ] ) ]` (LRM 9.7.3).
                let (number, message) = arguments
                    .split_first()
                    .map_or((None, &[][..]), |(first, rest)| {
                        (self.number_of(task, first), rest)
                    });
                if !message.is_empty() {
                    self.message(task, message, true, site);
                }
                Some((ControlTask::Fatal, number))
            }
            _ => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &name.site,
                    format!("the system task '{task}' is not supported"),
                );
                return;
            }
        };
        let Some((task, number)) = control else {
            return;
        };
        let value = number.unwrap_or_else(|| self.model.graph.integer(0, site.clone()));
        self.record(StatementCheck {
            guard: self.guard,
            value,
            branch_assignment: None,
            control: Some(Control {
                task,
                span: site.start,
            }),
        });
    }

    /// The arguments of a task that prints (LRM 9.7.3): a format string,
    /// then expressions. Without `required` a call with no argument is fine,
    /// as the message of `$warning` and `$error` is optional.
    fn message(&mut self, task: &str, arguments: &[Expr], required: bool, site: &Site) {
        match arguments.first().map(ungroup) {
            Some(Expr {
                kind: ExprKind::String(_),
                ..
            }) => {}
            Some(argument) => self.report(
                DiagnosticKind::InvalidType,
                &argument.site,
                format!("the format of '{task}' is a string literal"),
            ),
            None if required => self.report(
                DiagnosticKind::InvalidType,
                site,
                format!("'{task}' takes a format string"),
            ),
            None => {}
        }
        // Nothing evaluates what is only printed, so the statements a
        // function call in it executes are not checked either.
        let module_checks = self.model.statement_checks.len();
        let loop_checks = self.loop_runs.last().map_or(0, |run| run.checks.len());
        for argument in arguments.iter().skip(1) {
            self.expression(argument);
        }
        self.model.statement_checks.truncate(module_checks);
        if let Some(run) = self.loop_runs.last_mut() {
            run.checks.truncate(loop_checks);
        }
    }

    /// `argument` as the number a control task takes (LRM 9.7.1, 9.7.2,
    /// 9.7.3): the node it gives, lowered for the names it uses, or `None`
    /// when a string literal stands where the number does.
    fn number_of(&mut self, task: &str, argument: &Expr) -> Option<NodeId> {
        if matches!(ungroup(argument).kind, ExprKind::String(_)) {
            self.report(
                DiagnosticKind::InvalidType,
                &argument.site,
                format!("the argument of '{task}' is a number, as {task}(1)"),
            );
            None
        } else {
            self.expression(argument)
        }
    }

    fn if_statement(&mut self, statement: &IfStatement, site: &Site) {
        let arms = statement
            .arms
            .iter()
            .map(|(test, body)| (Test::Condition(test), &**body))
            .collect::<Vec<_>>();
        self.arms(&arms, statement.otherwise.as_deref(), site);
    }

    /// Lowers `case` as the `if` chain it stands for (LRM 5.8.3): one arm
    /// per item, taken when the selector equals any of its expressions, and
    /// the `default` as the final `else`. The selector is lowered once.
    fn case_statement(&mut self, statement: &CaseStatement, site: &Site) {
        let selector = self.resolve(&statement.selector, None);
        if let Some(node) = selector.and_then(|selector| selector.node) {
            self.check_statement(node);
        }
        let selector = selector.unwrap_or(Number::unlowered(Type::Integer, false));
        let arms = statement
            .items
            .iter()
            .map(|item| {
                let test = Test::Matches {
                    written: &statement.selector,
                    selector,
                    values: &item.values,
                };
                (test, &*item.body)
            })
            .collect::<Vec<_>>();
        self.arms(&arms, statement.default.as_deref(), site);
    }

    /// Search the values in order (LRM 5.8.3). The synthetic ORs stop at
    /// the first match. Only logical expressions written within a value
    /// can require all operands because of an analog operator (LRM 4.2.3).
    fn matches(&mut self, written: &Expr, selector: Number, values: &[Expr]) -> Option<Number> {
        let mut test: Option<Number> = None;
        // Every value is resolved, so that each one's problems are reported.
        let mut failed = false;
        for value in values {
            // What a function called in a later value executes is checked
            // only if no earlier value matched.
            let path = test.map(|test| self.narrow(test.node, false));
            let number = match test.and_then(|test| test.node) {
                Some(node) if self.calls_function(value) => self.resolve_when(node, false, value),
                _ => self.resolve(value, None),
            };
            self.path = path.unwrap_or(self.path);
            let equal = number
                .and_then(|number| self.equality(written, selector, value, number, &value.site));
            test = match (test, equal) {
                (None, equal) => equal,
                (Some(left), Some(right)) => {
                    self.binary(BinaryOp::LogicalOr, left, right, &value.site)
                }
                (left, None) => left,
            };
            failed |= equal.is_none();
        }
        test.filter(|_| !failed)
    }

    /// `==` or `!=` between two resolved operands, which also refuses the
    /// mix of a truth value and an integer (see [`mixes_truth`]).
    fn equality(
        &mut self,
        left: &Expr,
        left_number: Number,
        right: &Expr,
        right_number: Number,
        site: &Site,
    ) -> Option<Number> {
        if mixes_truth(left, right)
            && self.refuses_truth_mix(BinaryOp::Equal, left_number, right_number, site)
        {
            return None;
        }
        self.binary(BinaryOp::Equal, left_number, right_number, site)
    }

    /// Reports, and returns true for, a truth value compared with an integer.
    fn refuses_truth_mix(
        &mut self,
        op: BinaryOp,
        left: Number,
        right: Number,
        site: &Site,
    ) -> bool {
        let refused = left.ty == Type::Integer && right.ty == Type::Integer;
        if refused {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                format!(
                    "one operand of '{}' is a comparison or logical result and the other an integer: convert the first through an integer variable or parameter",
                    op.symbol()
                ),
            );
        }
        refused
    }

    /// Lowers the arms of an `if` chain or a `case` and merges what they do.
    fn arms(
        &mut self,
        chain: &[(Test<'_>, &Statement)],
        otherwise: Option<&Statement>,
        site: &Site,
    ) {
        // Else-if chains and case items are stored flat. Lower in source order so
        // earlier conditions guard later operators, then merge backwards
        // so each false arm selects the remainder of the chain.
        let scope = self.names.len();
        let before = self
            .names
            .iter()
            .enumerate()
            .filter_map(|(index, (_, binding))| match binding {
                Binding::Variable { value, .. } => Some((index, *value)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let depth = self.conditionals;
        let enclosing_guard = self.guard;
        let enclosing_path = self.path;
        // Like variables, each arm starts with the incoming flows. Keep
        // the running sum in statement order within the arm, then select
        // the complete result. Guards still control the statement checks.
        let incoming_sources = self.sources.clone();
        let mut arms = Vec::new();
        for (test, body) in chain {
            let (condition, test_site) = match *test {
                Test::Condition(test) => (self.resolve(test, None), &test.site),
                Test::Matches {
                    written,
                    selector,
                    values,
                } => (self.matches(written, selector, values), &values[0].site),
            };
            let condition = condition.unwrap_or(Number::unlowered(Type::Integer, false));
            // A varying condition restricts analog operators even when
            // the condition itself has no graph node yet.
            self.conditionals += usize::from(!condition.constant);
            let before_test = self.guard;
            let path_before_test = self.path;
            let formula = self.formula(condition.node);
            self.path = self.reach.and(path_before_test, formula);
            if let Some(node) = condition.node {
                self.check_statement(node);
                self.guard = Some(self.extend_guard(before_test, node, test_site));
            }
            self.frames.push(Vec::new());
            self.statement(body);
            if let Some(node) = condition.node {
                let failed = self.model.graph.push(
                    NodeKind::Unary(UnaryOp::LogicalNot, node),
                    Type::Integer,
                    test_site.clone(),
                );
                self.guard = Some(self.extend_guard(before_test, failed, test_site));
            }
            let fails = self.reach.not(formula);
            self.path = self.reach.and(path_before_test, fails);
            let contributions = self.frames.pop().expect("the arm's frame");
            // Save variable values only. Nets, branches and parameters
            // do not change, and every arm starts with the same scope.
            self.names.truncate(scope);
            let mut bindings = Vec::with_capacity(before.len());
            for &(index, previous) in &before {
                let Binding::Variable { value, .. } = &mut self.names[index].1 else {
                    unreachable!("the variable stays in scope");
                };
                bindings.push((index, std::mem::replace(value, previous)));
            }
            let sources = std::mem::replace(&mut self.sources, incoming_sources.clone());
            arms.push((condition, formula, bindings, contributions, sources));
        }
        self.frames.push(Vec::new());
        if let Some(otherwise) = otherwise {
            self.statement(otherwise);
        }
        self.names.truncate(scope);
        self.conditionals = depth;
        self.guard = enclosing_guard;
        self.path = enclosing_path;
        for (condition, formula, then_bindings, then_contributions, then_sources) in
            arms.into_iter().rev()
        {
            self.merge_arm(
                condition,
                formula,
                &then_bindings,
                &then_contributions,
                &then_sources,
                site,
            );
        }
        let merged = self.frames.pop().expect("the merged frame");
        self.frames
            .last_mut()
            .expect("the parent frame")
            .extend(merged);
    }

    fn merge_arm(
        &mut self,
        condition: Number,
        formula: Formula,
        then_bindings: &[(usize, VariableValue)],
        then_contributions: &[Contribution],
        then_sources: &[BranchState],
        site: &Site,
    ) {
        for &(index, then) in then_bindings {
            let Binding::Variable { value, .. } = &mut self.names[index].1 else {
                unreachable!("an arm can assign only a variable");
            };
            let same_node = then.number.node.is_some() && then.number.node == value.number.node;
            if then.last_write != value.last_write && !same_node {
                value.number =
                    condition.select(&mut self.model.graph, then.number, value.number, site);
            }
            value.last_write = value.last_write.max(then.last_write);
            value.assigned = self.reach.choose(formula, then.assigned, value.assigned);
        }
        let else_contributions = std::mem::take(self.frames.last_mut().expect("the merged frame"));
        // Without a lowered condition there is no selected flow to publish.
        let Some(condition) = condition.node else {
            return;
        };
        // Merge the source state as well as the inspection entries. A
        // potential contribution can change a branch even without a flow
        // contribution in either arm.
        let branches: HashSet<_> = then_contributions
            .iter()
            .chain(&else_contributions)
            .map(|c| c.branch)
            .collect();
        self.sources
            .resize(self.model.branches.len(), BranchState::default());
        let empty = BranchState::default();
        for branch in 0..self.sources.len() {
            let then = then_sources.get(branch).unwrap_or(&empty);
            let otherwise = self.sources[branch].clone();
            let potential = self.merge_potential(
                condition,
                then.potential.as_ref(),
                otherwise.potential.as_ref(),
            );
            let mut merged_contribution = None;
            let flow = if branches.contains(&branch) || then.flow != otherwise.flow {
                let graph = &mut self.model.graph;
                let mut total = |contributions: &[Contribution]| {
                    contributions.iter().filter(|c| c.branch == branch).fold(
                        None,
                        |total, contribution| {
                            Some(add(graph, total, contribution.value, &contribution.site))
                        },
                    )
                };
                let terms = (total(then_contributions), total(&else_contributions));
                merged_contribution = select_flow(graph, condition, terms, site);
                let stamps = (then.flow.map(|f| f.stamp), otherwise.flow.map(|f| f.stamp));
                let stamp = if stamps == terms {
                    merged_contribution
                } else {
                    select_flow(graph, condition, stamps, site)
                };
                stamp.map(|stamp| {
                    let equations = (
                        then.flow.map(|f| f.equation),
                        otherwise.flow.map(|f| f.equation),
                    );
                    let equation = select_flow(graph, condition, equations, site)
                        .expect("a stamped flow has an equation");
                    BranchFlow { equation, stamp }
                })
            } else {
                otherwise.flow
            };
            self.sources[branch] = BranchState { flow, potential };
            if let Some(value) = merged_contribution {
                self.frames
                    .last_mut()
                    .expect("the parent frame")
                    .push(Contribution {
                        branch,
                        value,
                        site: site.clone(),
                    });
            }
        }
    }

    /// The potential of a branch after `if (condition)`, from what each
    /// side leaves.
    fn merge_potential(
        &mut self,
        condition: NodeId,
        then: Option<&PotentialState>,
        otherwise: Option<&PotentialState>,
    ) -> Option<PotentialState> {
        let either = then.or(otherwise)?;
        let graph = &mut self.model.graph;
        match graph.node(condition).kind {
            NodeKind::Integer(value) => return if value != 0 { then } else { otherwise }.cloned(),
            NodeKind::Real(value) => return if value != 0.0 { then } else { otherwise }.cloned(),
            _ => {}
        }
        let mut merged = either.clone();
        merged.varying = then
            .and_then(|p| p.varying.clone())
            .or_else(|| otherwise.and_then(|p| p.varying.clone()));
        let condition_site = graph.node(condition).site.clone();
        let site = &condition_site;
        let values = (then.and_then(|p| p.value), otherwise.and_then(|p| p.value));
        merged.value = select_flow(graph, condition, values, site);
        // The same source type is already selected on both paths, including
        // when no contribution changed the incoming source type.
        if then.map(|p| p.guard) == otherwise.map(|p| p.guard) {
            return Some(merged);
        }
        let mut guard = |potential: Option<&PotentialState>| match potential {
            None => graph.integer(0, site.clone()),
            Some(potential) => potential
                .guard
                .unwrap_or_else(|| graph.integer(1, site.clone())),
        };
        let then = guard(then);
        let otherwise = guard(otherwise);
        merged.guard = Some(
            match (&graph.node(then).kind, &graph.node(otherwise).kind) {
                (NodeKind::Integer(1), NodeKind::Integer(0)) => {
                    if graph.node(condition).ty == Type::Integer {
                        condition
                    } else {
                        let zero = graph.real(0.0, site.clone());
                        graph.push(
                            NodeKind::Binary(BinaryOp::NotEqual, condition, zero),
                            Type::Integer,
                            site.clone(),
                        )
                    }
                }
                (NodeKind::Integer(0), NodeKind::Integer(1)) => graph.push(
                    NodeKind::Unary(UnaryOp::LogicalNot, condition),
                    Type::Integer,
                    site.clone(),
                ),
                _ => graph.push(
                    NodeKind::Select {
                        condition,
                        then,
                        otherwise,
                    },
                    Type::Integer,
                    site.clone(),
                ),
            },
        );
        Some(merged)
    }

    // ---- loops ----

    /// What lowering the statements that follow changes, so that
    /// [`restore`](Self::restore) can undo it.
    fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            expression: self.expression_mark(),
            names: self.names.clone(),
            variables: self.variables.clone(),
            parameters: self.model.parameters.len(),
            sources: self.sources.clone(),
            frame: self.frames.last().map_or(0, Vec::len),
        }
    }

    /// Restores the saved graph and resolution state. The diagnostics
    /// already reported stay, and a problem reported again at the same place
    /// is reported once.
    fn restore(&mut self, saved: Checkpoint) {
        self.discard_to(saved.expression);
        self.names = saved.names;
        self.variables = saved.variables;
        self.model.parameters.truncate(saved.parameters);
        self.sources = saved.sources;
        if let Some(frame) = self.frames.last_mut() {
            frame.truncate(saved.frame);
        }
    }

    /// Lowers `while (condition) body` (LRM 5.9.1): the test runs before
    /// each execution of the body and the loop exits when it is false, so
    /// the body runs zero, one or more times. A variable the body assigns
    /// is carried through the loop: the test and the body read it through
    /// a placeholder that holds its entry value at the first test and its
    /// value after the last iteration at every later test, and after the
    /// loop the variable is the loop's result. A contribution in the body
    /// and `ddt` in the test or the body are diagnosed where they stand
    /// (5.9, 4.5.15). A variable the body assigns is assigned after the
    /// loop when it was on entry, or the first test holds and the body
    /// assigns it (see the `retention` module).
    fn while_statement(&mut self, condition: &Expr, body: &Statement, site: &Site) {
        let saved = self.checkpoint();
        // Resolve the first test before introducing the placeholders. Its
        // literal truth controls definite assignment, and its expression lets
        // binding decide a zero-trip loop from instance parameters.
        self.loop_runs.push(LoopRun {
            carried: Vec::new(),
            checks: Vec::new(),
        });
        let entry_test = self.resolve(condition, None);
        self.loop_runs.pop();
        let first_test = entry_test.and_then(|test| test.literal_condition(&self.model.graph));
        // The body runs, and assigns, only when the first test holds.
        let entered = self.formula(entry_test.and_then(|test| test.node));
        let enclosing_path = self.path;
        let assigned = assigned_names(body);
        let first = self.model.graph.len();
        let mut run = LoopRun {
            carried: Vec::new(),
            checks: Vec::new(),
        };
        // Every variable in scope that the body assigns is carried from its
        // value on entry. A value with no node has been diagnosed already,
        // and a variable assigned through one keeps no placeholder. A
        // variable the body declares is local to it, and goes out of scope
        // with it: a read of it before an assignment may need the value a
        // previous evaluation retained, and is refused as any such read is.
        let mut deferred = Vec::new();
        for position in 0..self.names.len() {
            let (name, binding) = &self.names[position];
            let Binding::Variable { index, value } = binding.clone() else {
                continue;
            };
            if !assigned.contains(name) {
                continue;
            }
            let usage = &self.variables[index];
            let start = usage.unassigned_reads.len();
            let mut pending = Pending {
                variable: index,
                position,
                placeholder: None,
                entry: value,
                writes: usage.writes,
                test_reads: start..start,
            };
            if value.number.node.is_none() {
                deferred.push(pending);
                continue;
            }
            let placeholder = self.model.graph.carried(
                run.carried.len(),
                value.number.ty,
                value.number.constant,
                site.clone(),
            );
            self.names[position].1 = Binding::Variable {
                index,
                value: VariableValue {
                    number: Number::from_node(&self.model.graph, placeholder),
                    ..value
                },
            };
            pending.placeholder = Some(placeholder);
            run.carried.push(pending);
        }
        // The entry predicate already recorded reads before the first body.
        // Later tests run only after entry, with any assignments made by the
        // body. Keep their reads separate until those assignments are known.
        self.path = self.reach.and(enclosing_path, entered);
        self.loop_runs.push(run);
        let test = self.resolve(condition, None);
        // What the predicate's function calls execute runs at every test.
        let run = self.loop_runs.last_mut().expect("the loop being lowered");
        let test_checks = std::mem::take(&mut run.checks);
        for pending in run.carried.iter_mut().chain(&mut deferred) {
            pending.test_reads.end = self.variables[pending.variable].unassigned_reads.len();
        }
        self.statement(body);
        self.path = enclosing_path;
        let run = self.loop_runs.pop().expect("the loop being lowered");
        // What the body did to each variable it was to carry: its binding
        // after the body, when the body assigned it.
        let mut updated = Vec::with_capacity(run.carried.len() + deferred.len());
        for pending in run.carried.iter().chain(&deferred) {
            let after = match &self.names[pending.position].1 {
                Binding::Variable { index, value } if *index == pending.variable => Some(value),
                _ => None,
            }
            .filter(|_| self.variables[pending.variable].writes != pending.writes)
            .copied();
            if let Some(after) = after.filter(|_| !pending.test_reads.is_empty()) {
                let missing = self.reach.not(after.assigned);
                let missing = self.reach.in_previous_iteration(missing);
                let reads = &mut self.variables[pending.variable].unassigned_reads;
                for (_, path) in &mut reads[pending.test_reads.clone()] {
                    *path = self.reach.and(*path, missing);
                }
            }
            updated.push(after);
        }
        let Some(condition) = test.as_ref().and_then(|test| test.node) else {
            // The loop has no test to run on. Its names were resolved; its
            // nodes have no value and are not kept.
            let mut usage = std::mem::take(&mut self.variables);
            usage.truncate(saved.variables.len());
            self.restore(saved);
            self.variables = usage;
            let constant = test.as_ref().is_none_or(|test| test.constant);
            for (pending, after) in run.carried.iter().chain(&deferred).zip(&updated) {
                let Some(after) = after else { continue };
                let constant = constant && after.number.constant;
                let Binding::Variable { value, .. } = &mut self.names[pending.position].1 else {
                    unreachable!("a variable")
                };
                value.number = Number::unlowered(after.number.ty, constant);
                value.last_write = after.last_write;
                value.assigned = pending.entry.assigned;
            }
            return;
        };
        let mut carried = Vec::with_capacity(run.carried.len());
        let mut results = Vec::new();
        let mut unlowered = Vec::new();
        for (pending, after) in run.carried.iter().zip(&updated) {
            let placeholder = pending.placeholder.expect("a carried variable");
            let initial = pending.entry.number.node.expect("a node");
            let Some(after) = after else {
                // Not assigned after all: a refused assignment, or a name
                // the body declares anew. The variable keeps its entry value.
                carried.push(Carried {
                    placeholder,
                    initial,
                    updated: placeholder,
                });
                self.names[pending.position].1 = Binding::Variable {
                    index: pending.variable,
                    value: pending.entry,
                };
                continue;
            };
            carried.push(match after.number.node {
                Some(node) => Carried {
                    placeholder,
                    initial,
                    updated: node,
                },
                // Assigned through a value with no node, which was diagnosed:
                // the placeholder stands for it, and the variable has no
                // result.
                None => Carried {
                    placeholder,
                    initial,
                    updated: placeholder,
                },
            });
            match after.number.node {
                Some(_) => results.push((carried.len() - 1, pending, after)),
                None => unlowered.push((pending, after)),
            }
        }
        for (pending, after) in deferred.iter().zip(&updated[run.carried.len()..]) {
            if let Some(after) = after {
                unlowered.push((pending, after));
            }
        }
        let test = test.expect("the condition has a node");
        for (pending, after) in &unlowered {
            let constant = pending.entry.number.constant && test.constant && after.number.constant;
            let Binding::Variable { value, .. } = &mut self.names[pending.position].1 else {
                unreachable!("a variable")
            };
            value.number = Number::unlowered(after.number.ty, constant);
            value.last_write = after.last_write;
            value.assigned = pending.entry.assigned;
        }
        let node = self.model.graph.push(
            NodeKind::Loop(Box::new(Loop {
                first,
                carried,
                entry_condition: entry_test.and_then(|test| test.node).unwrap_or(condition),
                condition,
                test_checks,
                checks: run.checks,
            })),
            Type::Integer,
            site.clone(),
        );
        for (index, pending, after) in results {
            // A loop whose first test is a literal false never runs, so
            // each variable keeps its entry value (LRM 5.9.1).
            let number = if first_test == Some(false) {
                Number::from_node(
                    &self.model.graph,
                    pending.entry.number.node.expect("a node"),
                )
            } else {
                let result = self.model.graph.push(
                    NodeKind::LoopResult { of: node, index },
                    after.number.ty,
                    site.clone(),
                );
                Number::from_node(&self.model.graph, result)
            };
            let Binding::Variable { value, .. } = &mut self.names[pending.position].1 else {
                unreachable!("a variable in scope after its loop")
            };
            *value = VariableValue {
                number,
                last_write: after.last_write,
                assigned: self
                    .reach
                    .choose(entered, after.assigned, pending.entry.assigned),
            };
        }
        self.check_statement(node);
    }

    // ---- expressions ----

    fn expression(&mut self, expr: &Expr) -> Option<NodeId> {
        self.expression_for(expr, None)
    }

    fn literal(
        &mut self,
        literal: Result<(NodeKind, Type), String>,
        site: &Site,
    ) -> Option<Number> {
        match literal {
            Ok((kind, ty)) => {
                let id = self.model.graph.push(kind, ty, site.clone());
                Some(Number::from_node(&self.model.graph, id))
            }
            Err(problem) => {
                self.report(DiagnosticKind::InvalidType, site, problem);
                None
            }
        }
    }

    /// A literal assigned directly to a known numeric type can be extended
    /// to that type. Inside an operator its own width and signedness matter.
    fn expression_for(&mut self, expr: &Expr, target: Option<Type>) -> Option<NodeId> {
        self.resolve(expr, target)?.node
    }

    /// Resolve a number even when emitting its graph node is deferred. An
    /// invalid operand is reported and has no resolved number.
    fn resolve(&mut self, expr: &Expr, target: Option<Type>) -> Option<Number> {
        let site = &expr.site;
        let before = self.analog_operators;
        let number = match &expr.kind {
            ExprKind::Integer(text) => self.literal(decimal_literal(text, target), site),
            ExprKind::Real(text) => match lexer::real_value(text) {
                Some(value) => {
                    let id = self.model.graph.real(value, site.clone());
                    Some(Number::from_node(&self.model.graph, id))
                }
                None => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        format!("'{text}' is not a number"),
                    );
                    None
                }
            },
            ExprKind::Based {
                size,
                base,
                signed,
                digits,
            } => self.literal(
                based_literal(size.as_deref(), *base, *signed, digits, target),
                site,
            ),
            ExprKind::String(_) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    "a string is not a value in an analog expression",
                );
                None
            }
            ExprKind::Ident(name) => self.name_value(name),
            ExprKind::Paren(inner) => self.resolve(inner, target),
            ExprKind::Unary(op, operand) => {
                let boolean = truth(operand) == Truth::Boolean;
                let operand = self.resolve(operand, None)?;
                let ty = operand.ty;
                let result = match op {
                    UnaryOp::Plus => return Some(operand),
                    UnaryOp::Minus => ty,
                    UnaryOp::LogicalNot => Type::Integer,
                    // The reference compiler complements a boolean as one,
                    // which is not the integer complement of 0 or 1.
                    UnaryOp::BitwiseNot if boolean => {
                        self.report(
                            DiagnosticKind::UnsupportedOperation,
                            site,
                            "'~' of a comparison or logical result is not supported: convert it through an integer variable or parameter",
                        );
                        return None;
                    }
                    UnaryOp::BitwiseNot if ty == Type::Integer => Type::Integer,
                    UnaryOp::BitwiseNot => {
                        self.report(
                            DiagnosticKind::InvalidType,
                            site,
                            "the operator '~' needs an integer operand (LRM Table 4-2)",
                        );
                        return None;
                    }
                    reduction => {
                        self.report(
                            DiagnosticKind::UnsupportedOperation,
                            site,
                            format!(
                                "the reduction operator '{}' cannot be used inside the analog block (LRM 4.2.10)",
                                reduction.symbol()
                            ),
                        );
                        return None;
                    }
                };
                Some(operand.map(result, |node| {
                    self.model
                        .graph
                        .push(NodeKind::Unary(*op, node), result, site.clone())
                }))
            }
            ExprKind::Binary(op, left, right) => {
                let mixed =
                    matches!(op, BinaryOp::Equal | BinaryOp::NotEqual) && mixes_truth(left, right);
                let lazy = matches!(op, BinaryOp::LogicalAnd | BinaryOp::LogicalOr)
                    && !has_analog_operator(expr);
                let guarded = lazy && self.calls_function(right);
                let left = self.resolve(left, None);
                let when = *op == BinaryOp::LogicalAnd;
                let path = lazy.then(|| self.narrow(left.and_then(|left| left.node), when));
                let right = match left.and_then(|left| left.node).filter(|_| guarded) {
                    Some(test) => self.resolve_when(test, when, right),
                    None => self.resolve(right, None),
                };
                self.path = path.unwrap_or(self.path);
                let (left, right) = (left?, right?);
                if mixed && self.refuses_truth_mix(*op, left, right, site) {
                    return None;
                }
                self.binary(*op, left, right, site)
            }
            ExprKind::Conditional(condition, then_arm, otherwise_arm) => {
                let condition = self.resolve(condition, None);
                let nonconstant = condition.is_none_or(|c| !c.constant);
                self.conditionals += usize::from(nonconstant);
                let node = condition.and_then(|condition| condition.node);
                let lazy = !has_analog_operator(expr);
                let test = node.filter(|_| {
                    lazy && (self.calls_function(then_arm) || self.calls_function(otherwise_arm))
                });
                // One condition for both arms, also when it has no node.
                let enclosing = self.path;
                let formula = if lazy {
                    self.formula(node)
                } else {
                    Formula::TRUE
                };
                let [then, otherwise] =
                    [(then_arm, true), (otherwise_arm, false)].map(|(arm, when)| {
                        if lazy {
                            let holds = if when {
                                formula
                            } else {
                                self.reach.not(formula)
                            };
                            self.path = self.reach.and(enclosing, holds);
                        }
                        match test {
                            Some(test) => self.resolve_when(test, when, arm),
                            None => self.resolve(arm, None),
                        }
                    });
                self.path = enclosing;
                self.conditionals -= usize::from(nonconstant);
                let (condition, then, otherwise) = (condition?, then?, otherwise?);
                let integers = then.ty == Type::Integer && otherwise.ty == Type::Integer;
                if integers && mixes_truth(then_arm, otherwise_arm) {
                    self.report(
                        DiagnosticKind::UnsupportedOperation,
                        site,
                        "one arm of '?:' is a comparison or logical result and the other an integer: convert the first through an integer variable or parameter",
                    );
                    return None;
                }
                let (then, otherwise) = self.common(then, otherwise, site);
                Some(condition.select(&mut self.model.graph, then, otherwise, site))
            }
            ExprKind::Call(call) => self.call(call, site),
            ExprKind::PortProbe(probe) => {
                self.report(
                    DiagnosticKind::ImplicitEquation,
                    site,
                    format!(
                        "{}(<{}>) is the current into the port from outside the module, which the module's equations do not determine",
                        probe.function.name(),
                        probe.port.text
                    ),
                );
                None
            }
        }?;
        if self.in_initial_step() && !number.constant {
            let what = match &expr.kind {
                ExprKind::Ident(name) => {
                    format!(
                        "reading '{}', whose value can change during the simulation,",
                        name.text
                    )
                }
                ExprKind::Call(call) => {
                    format!(
                        "calling '{}', whose result can change during the simulation,",
                        call.callee.name()
                    )
                }
                _ => "an expression whose value can change during the simulation".to_string(),
            };
            self.refuse_in_initial_step(&what, site);
            return None;
        }
        if before != self.analog_operators
            && matches!(
                expr.kind,
                ExprKind::Binary(BinaryOp::LogicalAnd | BinaryOp::LogicalOr, _, _)
                    | ExprKind::Conditional(_, _, _)
            )
        {
            if let Some(id) = number.node {
                self.model.graph.require_all_operands(id);
            }
        }
        Some(number)
    }

    // ---- analog functions ----

    fn declare_function(&mut self, function: &Arc<AnalogFunction>) {
        let name = &function.name;
        self.declare_name(name, Binding::Function);
        self.functions
            .entry(name.text.clone())
            .or_insert_with(|| Arc::clone(function));
    }

    /// Lowers the body of a function once, on arguments of zero, and keeps
    /// nothing but its diagnostics, so that a function no statement calls is
    /// checked too.
    fn check_function(&mut self, function: &AnalogFunction) {
        self.check_attributes(&function.attributes);
        self.check_attributes(&function.input_attributes);
        if function.inputs.is_empty() {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                &function.name.site,
                format!(
                    "the analog function '{}' declares no argument (LRM 4.7.1)",
                    function.name.text
                ),
            );
        }
        let mut listed = HashSet::new();
        for input in &function.inputs {
            if !listed.insert(&input.text) || input.text == function.name.text {
                self.report(
                    DiagnosticKind::DuplicateSymbol,
                    &input.site,
                    format!("'{}' is declared twice in one scope", input.text),
                );
            } else if declared_type(function, &input.text).is_none() {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &input.site,
                    format!(
                        "the argument '{}' has no 'real' or 'integer' declaration (LRM 4.7.1)",
                        input.text
                    ),
                );
            }
        }
        let saved = self.checkpoint();
        self.expanded = 0;
        self.expand(function, None, &function.name.site);
        self.expanded = 0;
        self.restore(saved);
    }

    /// Whether `expr` calls an analog function anywhere in it.
    fn calls_function(&self, expr: &Expr) -> bool {
        if self.functions.is_empty() {
            return false;
        }
        let mut found = false;
        expr.walk(&mut |expr| {
            if let ExprKind::Call(call) = &expr.kind {
                if let Callee::Identifier(name) = &call.callee {
                    found |= self.functions.contains_key(&name.text);
                }
            }
        });
        found
    }

    /// Resolves an operand that is evaluated only when `test` is `when`, so
    /// that the statements of a function it calls are checked only then.
    fn resolve_when(&mut self, test: NodeId, when: bool, expr: &Expr) -> Option<Number> {
        let before = self.guard;
        let test = if when {
            test
        } else {
            self.model.graph.push(
                NodeKind::Unary(UnaryOp::LogicalNot, test),
                Type::Integer,
                expr.site.clone(),
            )
        };
        self.guard = Some(self.extend_guard(before, test, &expr.site));
        let number = self.resolve(expr, None);
        self.guard = before;
        number
    }

    fn function_call(
        &mut self,
        function: &AnalogFunction,
        arguments: &[Expr],
        site: &Site,
    ) -> Option<Number> {
        let name = &function.name.text;
        // The arguments belong to the caller, and resolve in its scope, each
        // as assigned to its formal argument (LRM 4.7.3).
        let values: Vec<_> = arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                let formal = function.inputs.get(index);
                let target = formal.and_then(|input| declared_type(function, &input.text));
                let value = self.resolve(argument, target)?;
                let (input, ty) = (formal?, target?);
                let value = value.map(ty, |node| self.converted(node, ty, &input.site));
                if let Some(node) = value.node {
                    self.check_statement(node);
                }
                Some(value)
            })
            .collect();
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("{what} must be a constant expression: a call of the analog function '{name}' is not supported there"),
            );
            return None;
        }
        let expected = function.inputs.len();
        if values.len() != expected {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "the analog function '{name}' takes {expected} argument{}, {} given",
                    if expected == 1 { "" } else { "s" },
                    values.len()
                ),
            );
            return None;
        }
        self.expand(function, Some(&values), site)
    }

    /// Inlines one call: the body is lowered as statements in a scope of its
    /// own, which holds the functions and parameters of the module, the
    /// return variable, the arguments and the locals. With no actuals, this
    /// checks the declaration using zero for each input. The return variable
    /// after the body is the value of the call (LRM 4.7.2.1).
    fn expand(
        &mut self,
        function: &AnalogFunction,
        arguments: Option<&[Option<Number>]>,
        site: &Site,
    ) -> Option<Number> {
        let name = &function.name.text;
        if self.calls.contains(name) {
            let mut path = self.calls.clone();
            path.push(name.clone());
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                format!(
                    "the analog function '{name}' calls itself ({}): recursion is not permitted (LRM 4.7.3)",
                    path.join(" -> ")
                ),
            );
            return None;
        }
        self.expanded += 1;
        if self.calls.len() >= MAX_CALL_DEPTH || self.expanded > MAX_CALLS {
            self.report(
                DiagnosticKind::NestingTooDeep,
                site,
                format!(
                    "the calls of analog functions expand past {MAX_CALL_DEPTH} levels or {MAX_CALLS} calls"
                ),
            );
            return None;
        }

        // The scope of the function: of the names around the call, only the
        // functions and the parameters of the module are visible in it, with
        // the alias names, which the module reserves (LRM 3.4.7).
        let module_end = self.marks.first().copied().unwrap_or(self.names.len());
        let visible = self.names[..module_end]
            .iter()
            .filter(|(_, binding)| {
                matches!(
                    binding,
                    Binding::Function | Binding::Parameter(_) | Binding::Alias
                )
            })
            .cloned()
            .collect();
        let outer_names = std::mem::replace(&mut self.names, visible);
        // A function body called from a function body sees the same module
        // names, which stand before the first mark of the outer body.
        let saved_marks = std::mem::take(&mut self.marks);
        self.marks.push(self.names.len());
        self.calls.push(name.clone());

        let ty = match function.r#type {
            Some(VariableType::Integer) => Type::Integer,
            Some(VariableType::Real) | None => Type::Real,
        };
        let zero = self.zero(ty, &function.name.site);
        let zero = Number::from_node(&self.model.graph, zero);
        let result = self.declare_variable(&function.name, zero);
        for declaration in &function.declarations {
            match declaration {
                Declaration::Parameter(parameter) => self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &parameter.site,
                    "a parameter declared in an analog function is not supported",
                ),
                Declaration::Variables(variables) => {
                    self.declare_variables(variables, |this, variable, ty| {
                        let input = function
                            .inputs
                            .iter()
                            .position(|name| name.text == variable.name.text);
                        let Some(index) = input else {
                            return this.initial_value(variable, ty, "a block initialiser");
                        };
                        if let Some(arguments) = arguments {
                            return arguments[index].unwrap_or(Number::unlowered(ty, false));
                        }
                        // Check a formal's initializer in declaration scope.
                        // At a call the actual alone supplies the input (4.7.3).
                        if let Some(initial) = &variable.initial {
                            this.in_constant("a block initialiser", |this| {
                                this.resolve(initial, Some(ty))
                            });
                        }
                        let zero = this.zero(ty, &variable.name.site);
                        Number::from_node(&this.model.graph, zero)
                    });
                }
            }
        }
        self.declare_block_names(&function.body);
        self.statement(&function.body);
        let value = match self.names[result].1 {
            Binding::Variable { value, .. } => value.number,
            _ => unreachable!("the return variable stays in scope"),
        };

        self.calls.pop();
        self.marks = saved_marks;
        self.names = outer_names;
        Some(value)
    }

    /// Declares a variable that holds `number` from its declaration on, and
    /// returns where its binding stands in `names`.
    fn declare_variable(&mut self, name: &Name, number: Number) -> usize {
        let index = self.variables.len();
        self.variables.push(VariableUsage {
            name: name.text.clone(),
            writes: 0,
            first_write: None,
            assigned_elsewhere: Formula::FALSE,
            unassigned_reads: Vec::new(),
        });
        let position = self.names.len();
        self.declare_name(
            name,
            Binding::Variable {
                index,
                value: VariableValue {
                    number,
                    last_write: 0,
                    // A function starts again at every call.
                    assigned: if self.calls.is_empty() {
                        Formula::FALSE
                    } else {
                        Formula::TRUE
                    },
                },
            },
        );
        position
    }

    /// Writes `number` to the variable whose binding stands at `position`.
    fn assign(&mut self, position: usize, index: usize, name: &Name, number: Number) {
        let first = *self.variables[index]
            .first_write
            .get_or_insert(self.write_context);
        if first != self.write_context {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                &name.site,
                format!(
                    "'{}' has competing writes involving '@(initial_step)'. Assign it only within the same initial event",
                    name.text
                ),
            );
        }
        self.variables[index].writes += 1;
        let here = self.reach.elsewhere(self.path);
        let elsewhere = self.variables[index].assigned_elsewhere;
        self.variables[index].assigned_elsewhere = self.reach.or(elsewhere, here);
        self.names[position].1 = Binding::Variable {
            index,
            value: VariableValue {
                number,
                last_write: self.variables[index].writes,
                assigned: Formula::TRUE,
            },
        };
    }

    /// The value of a name in an expression: a variable's current node or
    /// a parameter's input. A net, a branch or a string has no value.
    fn name_value(&mut self, name: &Name) -> Option<Number> {
        let site = &name.site;
        match self.lookup(&name.text).cloned() {
            Some(Binding::Variable { index, value, .. }) => {
                if let Some(what) = self.constant {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        site,
                        format!(
                            "{what} must be a constant expression: '{}' is a variable (LRM 3.4)",
                            name.text
                        ),
                    );
                    return None;
                }
                let missing = self.reach.not(value.assigned);
                let unassigned = self.reach.and(self.path, missing);
                if unassigned != Formula::FALSE && !self.carried_reads.contains(&(name as *const _))
                {
                    self.variables[index]
                        .unassigned_reads
                        .push((site.clone(), unassigned));
                }
                Some(value.number)
            }
            Some(Binding::Parameter(index)) => {
                let parameter = &self.model.parameters[index];
                match parameter.input {
                    Some(input) => Some(Number::from_node(&self.model.graph, input)),
                    None => {
                        self.report(
                            DiagnosticKind::InvalidType,
                            site,
                            format!("the string parameter '{}' has no numeric value", name.text),
                        );
                        None
                    }
                }
            }
            Some(Binding::Block) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    format!("'{}' is a named block and has no value", name.text),
                );
                None
            }
            Some(Binding::Function) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    format!(
                        "'{}' is an analog function: call it with its arguments",
                        name.text
                    ),
                );
                None
            }
            Some(Binding::Alias) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    format!(
                        "'{}' is an alias{}: the equations of a module name a parameter by its original name, not by its alias (LRM 3.4.7)",
                        name.text,
                        self.of_its_parameter(&name.text)
                    ),
                );
                None
            }
            Some(Binding::Net(_) | Binding::Branch(_)) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    format!(
                        "'{}' is a net or a branch: read it through an access function, as V({})",
                        name.text, name.text
                    ),
                );
                None
            }
            None if !self.calls.is_empty() => {
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    site,
                    format!(
                        "'{}' is not declared in the function: it can name only its arguments, its locals and the parameters of the module (LRM 4.7.1)",
                        name.text
                    ),
                );
                None
            }
            None => {
                let hint = match self.constant {
                    Some("an attribute value") => {
                        ": an attribute value is a constant expression (LRM 2.9)"
                    }
                    Some("abstol") => ": abstol is a constant outside every module (LRM 3.6.1.2)",
                    Some(_) => ": a parameter default can name only the parameters declared before it (LRM 3.4)",
                    None => "",
                };
                self.report(
                    DiagnosticKind::UnknownSymbol,
                    site,
                    format!("'{}' is not declared{hint}", name.text),
                );
                None
            }
        }
    }

    fn call(&mut self, call: &crate::ast::Call, site: &Site) -> Option<Number> {
        // The nearest binding of the name decides what is called, and an
        // access function of a nature is the fallback (LRM 3.13.2).
        if let Callee::Identifier(name) = &call.callee {
            if let Some(function) = self.functions.get(&name.text).cloned() {
                match self.lookup(&name.text) {
                    Some(Binding::Function) => {
                        return self.function_call(&function, &call.arguments, site);
                    }
                    // The return variable of the function being expanded
                    // bears its name: a call of it is recursion.
                    Some(Binding::Variable { .. }) if self.calls.last() == Some(&name.text) => {
                        return self.function_call(&function, &call.arguments, site);
                    }
                    Some(_) => {
                        self.report(
                            DiagnosticKind::UnknownSymbol,
                            &name.site,
                            format!(
                                "'{}' is declared here as something else, which hides the analog function of that name",
                                name.text
                            ),
                        );
                        return None;
                    }
                    None => {}
                }
            }
        }
        if !self.calls.is_empty() {
            let access = match &call.callee {
                Callee::Identifier(name) => {
                    let name = name.text.as_str();
                    if !self.run.is_access_function(name) {
                        self.report(
                            DiagnosticKind::UnknownSymbol,
                            site,
                            format!("'{name}' is not a declared function"),
                        );
                        return None;
                    }
                    true
                }
                Callee::Keyword(word) => matches!(*word, "potential" | "flow"),
                Callee::System(_) => false,
            };
            if access {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    "an analog function cannot use an access function (LRM 4.7.1)",
                );
                return None;
            }
            if let Callee::Keyword(word) = &call.callee {
                if function_of(word).is_none() {
                    self.report(
                        DiagnosticKind::UnsupportedOperation,
                        site,
                        format!("'{word}' cannot stand in an analog function: it takes no analog operator or noise source (LRM 4.7.1)"),
                    );
                    return None;
                }
            }
        }
        match &call.callee {
            Callee::Identifier(_) | Callee::Keyword("potential" | "flow") => {
                let access = self.access(&call.callee, &call.arguments, site, false)?;
                self.signal(&access, site)
            }
            Callee::Keyword(word) => match function_of(word) {
                Some(function) => self.math_function(function, &call.arguments, site),
                None if *word == "ddt" => self.ddt(&call.arguments, site),
                None if *word == "ddx" => self.ddx(&call.arguments, site),
                None if *word == "idt" => self.idt(&call.arguments, site),
                None if matches!(*word, "white_noise" | "flicker_noise") => {
                    self.noise(word, &call.arguments, site)
                }
                None => {
                    self.report(
                        DiagnosticKind::UnsupportedOperation,
                        site,
                        format!(
                            "'{word}' is not supported: the lowering reads the mathematical functions of LRM 4.3, ddt, ddx and idt"
                        ),
                    );
                    None
                }
            },
            Callee::System(name) => self.system_function(name, &call.arguments, site),
        }
    }

    /// The value of a resolved signal access in an expression: a potential
    /// is an input of the graph, negated when the access runs against the
    /// direction of its nets. A flow source reads its completed equation.
    fn signal(&mut self, access: &Access, site: &Site) -> Option<Number> {
        if self.reject_port_branch(access, site) {
            return Some(Number::unlowered(Type::Real, false));
        }
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("{what} must be a constant expression: it cannot read a signal (LRM 3.4)"),
            );
            return None;
        }
        if self.refuse_in_initial_step("reading a signal", site) {
            return None;
        }
        match access.aspect {
            Aspect::Potential => {
                let (node, plus, minus) = {
                    let voltage =
                        &self.model.voltages[self.model.branches[access.branch].voltage?];
                    (voltage.node, voltage.plus, voltage.minus)
                };
                let id = if (plus, minus) != (access.plus, access.minus) {
                    self.model.graph.push(
                        NodeKind::Unary(UnaryOp::Minus, node),
                        Type::Real,
                        site.clone(),
                    )
                } else {
                    node
                };
                Some(Number::from_node(&self.model.graph, id))
            }
            Aspect::Flow => {
                let key = self.branch_key(access.branch);
                // A potential source's flow is an unknown of the circuit,
                // read as any input, whichever source type the branch ends
                // as.
                if self.potential_sources.contains(&key) {
                    let branch = &self.model.branches[access.branch];
                    let reversed = (branch.plus, branch.minus) != (access.plus, access.minus);
                    let unknown = self.unknown(access.branch, site);
                    let node = self.model.unknowns[unknown].node;
                    let id = if reversed {
                        self.model.graph.push(
                            NodeKind::Unary(UnaryOp::Minus, node),
                            Type::Real,
                            site.clone(),
                        )
                    } else {
                        node
                    };
                    return Some(Number::from_node(&self.model.graph, id));
                }
                if self.flow_sources.contains(&key) {
                    return Some(self.defer(*access, site));
                }
                self.report(
                    DiagnosticKind::ImplicitEquation,
                    site,
                    "a flow such as I(a, b) cannot be read in an expression: nothing contributes to the branch anywhere in the module, so it is a probe whose flow the circuit determines, and that needs an implicit equation",
                );
                Some(Number::unlowered(Type::Real, false))
            }
        }
    }

    fn math_function(
        &mut self,
        function: Function,
        arguments: &[Expr],
        site: &Site,
    ) -> Option<Number> {
        let arity = function.arity();
        if arguments.len() != arity {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "{} takes {} argument{}, {} given",
                    function.name(),
                    arity,
                    if arity == 1 { "" } else { "s" },
                    arguments.len()
                ),
            );
            return None;
        }
        let args: Vec<_> = arguments
            .iter()
            .filter_map(|arg| self.resolve(arg, None))
            .collect();
        if args.len() != arity {
            return None;
        }
        // abs, min and max keep an integer result for integer arguments (4.3.1).
        let integers = matches!(function, Function::Abs | Function::Min | Function::Max)
            && args.iter().all(|arg| arg.ty == Type::Integer);
        let ty = if integers { Type::Integer } else { Type::Real };
        let constant = args.iter().all(|arg| arg.constant);
        let nodes: Option<Vec<_>> = args
            .into_iter()
            .map(|arg| arg.node.map(|id| self.converted(id, ty, site)))
            .collect();
        let node = nodes.map(|args| {
            self.model
                .graph
                .push(NodeKind::Call(function, args), ty, site.clone())
        });
        Some(Number { ty, constant, node })
    }

    fn ddt(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        if arguments.len() != 1 {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "ddt takes one argument here: its optional abstol and nature forms are not supported",
            );
            return None;
        }
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!(
                    "{what} must be a constant expression: ddt is an analog operator (LRM 3.4)"
                ),
            );
            return None;
        }
        let restriction = if self.in_initial_step() {
            Some("ddt is not supported under '@(initial_step)'")
        } else if self.in_loop() {
            Some("ddt cannot stand in a 'while' loop (LRM 4.5.15, 5.9)")
        } else if self.conditionals > 0 {
            Some("ddt cannot stand in a conditional statement whose condition can change during the simulation (LRM 4.5.15, 5.8.1)")
        } else {
            None
        };
        if let Some(message) = restriction {
            self.report(DiagnosticKind::UnsupportedOperation, site, message);
            self.resolve(&arguments[0], None);
            return None;
        }
        let operand = self.resolve(&arguments[0], None)?;
        self.analog_operators += 1;
        Some(operand.map(Type::Real, |node| {
            let node = self.as_real(node, site);
            self.model
                .graph
                .push(NodeKind::Ddt(node), Type::Real, site.clone())
        }))
    }

    /// `idt(expr [, ic [, assert [, abstol | nature]]])`: the time integral
    /// of `expr` (LRM 4.5.4). Its value is the potential of a new internal
    /// net, whose equation [`Self::stamp_integrals`] writes at the end of the
    /// module.
    fn idt(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        if !(1..=4).contains(&arguments.len()) {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!("idt takes 1 to 4 arguments, {} given", arguments.len()),
            );
            return None;
        }
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!(
                    "{what} must be a constant expression: idt is an analog operator (LRM 3.4)"
                ),
            );
            return None;
        }
        let restriction = if self.in_initial_step() {
            Some("idt is not supported under '@(initial_step)'")
        } else if self.in_loop() {
            Some("idt cannot stand in a 'while' loop (LRM 4.5.15, 5.9)")
        } else if self.conditionals > 0 {
            Some("idt cannot stand in a conditional statement whose condition can change during the simulation (LRM 4.5.15, 5.8.1)")
        } else {
            None
        };
        if let Some(message) = restriction {
            self.report(DiagnosticKind::UnsupportedOperation, site, message);
            for argument in arguments.iter().take(3) {
                self.resolve(argument, None);
            }
            return None;
        }
        let mut values = [None; 3];
        let mut failed = false;
        for (at, argument) in arguments.iter().take(3).enumerate() {
            match self.resolve(argument, None).and_then(|number| number.node) {
                Some(node) => values[at] = Some(self.as_real(node, &argument.site)),
                None => failed = true,
            }
        }
        let mut tolerance_checks = Vec::new();
        let tolerance = match arguments.get(3) {
            Some(argument) => {
                let checks = self.model.statement_checks.len();
                let node = self.integral_tolerance(argument);
                tolerance_checks = self.model.statement_checks.split_off(checks);
                failed |= node.is_none();
                node
            }
            None => None,
        };
        self.analog_operators += 1;
        if failed {
            return Some(Number::unlowered(Type::Real, false));
        }
        let reads = self.model.graph.reads_ddt();
        if values.iter().flatten().any(|node| reads[node.index()]) {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "an argument of idt that reads ddt is not supported",
            );
            return Some(Number::unlowered(Type::Real, false));
        }
        let net = self.model.nets.len();
        self.model.nets.push(Net {
            // No identifier holds a '#', so this names no declared net.
            name: format!("idt#{}", self.model.integrals.len()),
            discipline: None,
            direction: None,
            site: site.clone(),
        });
        let index = self.model.voltages.len();
        let value = self
            .model
            .graph
            .input(Input::Voltage(index), Type::Real, site.clone());
        self.model.voltages.push(Voltage {
            plus: net,
            minus: None,
            node: value,
            site: site.clone(),
        });
        let [integrand, initial, reset] = values;
        self.model.integrals.push(Integral {
            net,
            value,
            integrand: integrand.expect("an integrand"),
            initial,
            reset,
            tolerance,
            tolerance_checks,
            guard: self.guard,
            site: site.clone(),
        });
        Some(Number::from_node(&self.model.graph, value))
    }

    /// The fourth argument of `idt`: the name of a nature, whose `abstol`
    /// applies, or a numeric expression (LRM 4.5.4, 4.5.14).
    fn integral_tolerance(&mut self, argument: &Expr) -> Option<NodeId> {
        if let ExprKind::Ident(name) = &argument.kind {
            if self.lookup(&name.text).is_none() {
                let Some(nature) = self.run.nature(&name.text) else {
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &argument.site,
                        format!(
                            "'{}' is neither a declared nature nor a declared value: the fourth argument of idt is an abstol or a nature",
                            name.text
                        ),
                    );
                    return None;
                };
                let Some(abstol) = self.run.nature_abstol(nature) else {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        &argument.site,
                        format!("the nature '{}' has no usable abstol", name.text),
                    );
                    return None;
                };
                return self
                    .positive_tolerance(abstol, &argument.site)
                    .then(|| self.model.graph.real(abstol, argument.site.clone()));
            }
        }
        let number = self.resolve(argument, None)?;
        Some(self.as_real(number.node?, &argument.site))
    }

    /// Checks each tolerance that reads no input, once the reads of branch
    /// flows are resolved. Any other one is sampled and checked at the start
    /// of each analysis (LRM 4.5.14).
    fn check_tolerances(&mut self) {
        for integral in self.model.integrals.clone() {
            let Some(node) = integral.tolerance else {
                continue;
            };
            let graph = &self.model.graph;
            let reads_input = |root| {
                let reached = graph.reachable([root]);
                graph.nodes().iter().zip(reached).any(|(node, reached)| {
                    reached && matches!(node.kind, NodeKind::Input(_) | NodeKind::Simparam { .. })
                })
            };
            // A statement that may not run says nothing here: its tolerance
            // is checked where it is sampled.
            let runs = integral.guard.is_none_or(|guard| {
                !reads_input(guard)
                    && graph
                        .evaluation()
                        .read(guard, &Inputs::new(&[], &[], 0.0))
                        .is_ok_and(|value| !value.is_zero())
            });
            if !runs || reads_input(node) {
                continue;
            }
            let value = graph
                .evaluation()
                .read(node, &Inputs::new(&[], &[], 0.0))
                .map(|value| value.to_real());
            let site = graph.node(node).site.clone();
            match value {
                Ok(value) => {
                    self.positive_tolerance(value, &site);
                }
                Err(error) => self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &site,
                    format!("the abstol of idt has no value: {error}"),
                ),
            }
        }
    }

    fn positive_tolerance(&mut self, value: f64, site: &Site) -> bool {
        let valid = value > 0.0 && value.is_finite();
        if !valid {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("the abstol of idt must be positive and finite, {value} given"),
            );
        }
        valid
    }

    /// Writes the equation of every `idt` as the current of its net: see
    /// [`Integral`].
    fn stamp_integrals(&mut self) {
        for integral in self.model.integrals.clone() {
            let site = &integral.site;
            let graph = &mut self.model.graph;
            let y = integral.value;
            let negated = graph.push(
                NodeKind::Unary(UnaryOp::Minus, integral.integrand),
                Type::Real,
                site.clone(),
            );
            let mut residual = negated;
            if let Some(initial) = integral.initial {
                let held = graph.push(
                    NodeKind::Binary(BinaryOp::Subtract, y, initial),
                    Type::Real,
                    site.clone(),
                );
                let dynamic = graph.input(Input::Dynamic, Type::Integer, site.clone());
                residual = match integral.reset {
                    None => graph.push(
                        NodeKind::Select {
                            condition: dynamic,
                            then: negated,
                            otherwise: held,
                        },
                        Type::Real,
                        site.clone(),
                    ),
                    Some(reset) => {
                        let zero = graph.real(0.0, site.clone());
                        let asserted = graph.push(
                            NodeKind::Binary(BinaryOp::NotEqual, reset, zero),
                            Type::Integer,
                            site.clone(),
                        );
                        let one = graph.integer(1, site.clone());
                        let fixed = graph.push(
                            NodeKind::Select {
                                condition: dynamic,
                                then: asserted,
                                otherwise: one,
                            },
                            Type::Integer,
                            site.clone(),
                        );
                        graph.push(
                            NodeKind::Select {
                                condition: fixed,
                                then: held,
                                otherwise: negated,
                            },
                            Type::Real,
                            site.clone(),
                        )
                    }
                };
            }
            let derivative = graph.push(NodeKind::Ddt(y), Type::Real, site.clone());
            let mut current = graph
                .net_sum(vec![residual, derivative], site)
                .expect("two terms");
            if let Some(guard) = integral.guard {
                current = graph.push(
                    NodeKind::Select {
                        condition: guard,
                        then: current,
                        otherwise: y,
                    },
                    Type::Real,
                    site.clone(),
                );
            }
            self.model.currents[integral.net] = Some(current);
        }
    }

    /// `ddx(expr, probe)`: the derivative of `expr` with respect to the
    /// potential of the net the probe names, held fixed for every other
    /// net (LRM 4.5.6). The probe is resolved as any signal access is, so
    /// its names and disciplines are checked, but a net it names to ground
    /// gets no voltage input: the derivative is taken along the inputs the
    /// expression already reads, as a subgraph of ordinary nodes
    /// ([`derivative`](crate::derivative)). A branch flow is a probe the
    /// LRM allows and the graph has no input for, and the derivative of a
    /// real remainder, probe-dependent loop, or live carried value has no
    /// symbolic derivative here.
    fn ddx(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        let [value, probe] = arguments else {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!("ddx takes 2 arguments, {} given", arguments.len()),
            );
            return None;
        };
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!(
                    "{what} must be a constant expression: ddx is an analog operator (LRM 3.4)"
                ),
            );
            return None;
        }
        // The LRM exempts ddx from the restrictions on analog operators in
        // conditionals and loops, as it keeps no state (4.5.15). A string
        // or an unknown name in the expression is diagnosed where it stands.
        let value = self.resolve(value, None);
        let access = self.probe(probe)?;
        if access.aspect == Aspect::Flow {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                &probe.site,
                format!(
                    "ddx with respect to the branch flow {probe} is not supported: a flow is not an input of the graph, so there is no derivative with respect to one; differentiate with respect to the potential of a net, as V(a) (LRM 4.5.6)"
                ),
            );
            return None;
        }
        if access.minus.is_some() {
            self.report(DiagnosticKind::InvalidType, &probe.site, DDX_PROBE);
            return None;
        }
        let node = value?.node?;
        self.analog_operators += 1;
        if self.reads_deferred(node) {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "ddx of an expression that reads a branch flow is not supported: the flow is a probe of its own, which the branch equation that stands for it in the graph does not keep apart (LRM 4.5.6)",
            );
            return Some(Number::unlowered(Type::Real, false));
        }
        let node = match self
            .derivatives
            .of(&mut self.model, node, access.plus, site)
        {
            Ok(Some(derivative)) => derivative,
            Ok(None) => self.model.graph.real(0.0, site.clone()),
            Err(DerivativeError::RealRemainder(at)) => {
                let at = self.model.graph.node(at).site.clone();
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &at,
                    "the real remainder '%' has no derivative inside ddx: at a wrap it is not a chain-rule expression, which is all a symbolic derivative carries",
                );
                return Some(Number::unlowered(Type::Real, false));
            }
            Err(DerivativeError::LoopDependency) => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    "ddx cannot differentiate a live carried value or a loop that depends on the probe",
                );
                return Some(Number::unlowered(Type::Real, false));
            }
        };
        Some(Number::from_node(&self.model.graph, node))
    }

    /// The unknown of `branch`'s flow, created at its first use. Its
    /// equation is written when the module ends.
    fn unknown(&mut self, branch: usize, site: &Site) -> usize {
        if let Some(index) = self.model.unknowns.iter().position(|u| u.branch == branch) {
            return index;
        }
        let index = self.model.unknowns.len();
        let node = self
            .model
            .graph
            .input(Input::Flow(index), Type::Real, site.clone());
        self.model.unknowns.push(FlowUnknown {
            branch,
            node,
            potential: Potential::Never,
            residual: node,
            site: site.clone(),
        });
        index
    }

    fn defer(&mut self, value: Access, site: &Site) -> Number {
        let node = self.model.graph.unresolved_real(site);
        let branch = &self.model.branches[value.branch];
        let reversed = (branch.plus, branch.minus) != (value.plus, value.minus);
        self.reach
            .flow_read(&self.model.graph, node, value.branch, reversed);
        self.deferred.push((node, value));
        Number::from_node(&self.model.graph, node)
    }

    fn reads_deferred(&self, root: NodeId) -> bool {
        let Some(&(first, _)) = self.deferred.first() else {
            return false;
        };
        let mut pending = vec![root];
        let mut seen = HashSet::new();
        while let Some(id) = pending.pop() {
            if id < first || !seen.insert(id) {
                continue;
            }
            if self
                .deferred
                .binary_search_by_key(&id, |&(node, _)| node)
                .is_ok()
            {
                return true;
            }
            self.model
                .graph
                .node(id)
                .kind
                .each_operand(|operand| pending.push(operand));
        }
        false
    }

    /// The branch probe of a `ddx`: a scalar node potential or a branch
    /// flow, by its access function (LRM 4.5.6, Syntax 4-3). Anything
    /// else is `invalid_type` at the probe.
    fn probe(&mut self, probe: &Expr) -> Option<Access> {
        match &ungroup(probe).kind {
            ExprKind::Call(call)
                if matches!(
                    &call.callee,
                    Callee::Identifier(_) | Callee::Keyword("potential" | "flow")
                ) =>
            {
                self.access(&call.callee, &call.arguments, &probe.site, true)
            }
            _ => {
                self.report(DiagnosticKind::InvalidType, &probe.site, DDX_PROBE);
                None
            }
        }
    }

    /// What lowering an expression changes besides the names it resolves:
    /// the graph length and everything that holds one of its nodes (the
    /// single input nodes, branches, voltages, checks and derivatives it
    /// may have created) and its count of analog operators.
    fn expression_mark(&self) -> ExpressionMark {
        ExpressionMark {
            len: self.model.graph.len(),
            temperature: self.temperature,
            mfactor: self.mfactor,
            operators: self.analog_operators,
            branches: self.model.branches.len(),
            voltages: self.model.voltages.len(),
            unknowns: self.model.unknowns.len(),
            checks: self.model.statement_checks.len(),
            loop_checks: self.loop_runs.last().map_or(0, |run| run.checks.len()),
            discarded_flows: self.model.discarded_flows.len(),
            deferred: self.deferred.len(),
            integrals: self.model.integrals.len(),
            nets: self.model.nets.len(),
            derivatives: self.derivatives.clone(),
        }
    }

    /// Drops what lowering an expression built since `mark`: an expression
    /// that is resolved for the names and types it uses but has no value
    /// of its own. The single input nodes it created go with it.
    fn discard_to(&mut self, mark: ExpressionMark) {
        self.model.graph.truncate(mark.len);
        self.reach.truncate(mark.len);
        self.temperature = mark.temperature;
        self.mfactor = mark.mfactor;
        self.analog_operators = mark.operators;
        self.model.integrals.truncate(mark.integrals);
        self.model.nets.truncate(mark.nets);
        self.model.branches.truncate(mark.branches);
        self.branch_bindings.truncate(mark.branches);
        self.model.voltages.truncate(mark.voltages);
        self.model.unknowns.truncate(mark.unknowns);
        // A branch to ground that was named before the mark, and whose
        // potential was first read after it, loses that voltage; a later
        // read gives it one again.
        for branch in &mut self.model.branches {
            if branch.voltage.is_some_and(|index| index >= mark.voltages) {
                branch.voltage = None;
            }
        }
        self.model.statement_checks.truncate(mark.checks);
        if let Some(run) = self.loop_runs.last_mut() {
            run.checks.truncate(mark.loop_checks);
        }
        self.model.discarded_flows.truncate(mark.discarded_flows);
        self.deferred.truncate(mark.deferred);
        self.derivatives = mark.derivatives;
    }

    /// `white_noise(pwr [, name])` or `flicker_noise(pwr, exp [, name])`
    /// (LRM 4.6.4). The arguments are resolved, so that a name in them is
    /// diagnosed; the source itself is zero outside a small-signal noise
    /// analysis, which the graph does not evaluate, so its arguments
    /// leave no node.
    fn noise(&mut self, word: &'static str, arguments: &[Expr], site: &Site) -> Option<Number> {
        let required = match word {
            "white_noise" => 1,
            _ => 2,
        };
        if arguments.len() != required && arguments.len() != required + 1 {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "{word} takes {required} or {} arguments, {} given",
                    required + 1,
                    arguments.len()
                ),
            );
            return None;
        }
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("{what} must be a constant expression: {word} is not one (LRM 3.4)"),
            );
            return None;
        }
        let mark = self.expression_mark();
        // A refused argument, a string or an unknown name, is diagnosed
        // where it stands.
        let mut valid = true;
        for argument in &arguments[..required] {
            valid &= self.resolve(argument, None).is_some();
        }
        if let Some(label) = arguments.get(required) {
            if !matches!(ungroup(label).kind, ExprKind::String(_)) {
                self.report(
                    DiagnosticKind::InvalidType,
                    &label.site,
                    format!(
                        "the name of a '{word}' source is a string literal, as {word}(1.0, \"thermal\")"
                    ),
                );
                valid = false;
            }
        }
        // A noise source is active in a small-signal noise analysis only,
        // and returns zero otherwise (LRM 4.6.4), which is the only value
        // the graph has for it: the nodes its arguments built are dropped,
        // as the power is not evaluated at an operating point.
        self.discard_to(mark);
        if !valid {
            return None;
        }
        let zero = self.model.graph.real(0.0, site.clone());
        Some(Number::from_node(&self.model.graph, zero))
    }

    fn system_function(&mut self, name: &str, arguments: &[Expr], site: &Site) -> Option<Number> {
        if matches!(
            name,
            "$temperature" | "$vt" | "$mfactor" | "$simparam" | "$param_given" | "$port_connected"
        ) {
            // A parameter default is resolved when the model is bound, so it
            // can read the simulation parameters given there.
            let bound_late = name == "$simparam" && self.constant == Some(PARAMETER_DEFAULT);
            if let Some(what) = self.constant.filter(|_| !bound_late) {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    site,
                    format!("{what} must be a constant expression: {name} is not one (LRM 3.4)"),
                );
                // An instance input keeps its type as a deferred value, so
                // that the default it stands in still checks its uses.
                return match name {
                    "$mfactor" => Some(Number::unlowered(Type::Real, true)),
                    "$simparam" => Some(Number::unlowered(Type::Real, false)),
                    "$param_given" | "$port_connected" => {
                        Some(Number::unlowered(Type::Integer, true))
                    }
                    _ => None,
                };
            }
        }
        match name {
            "$temperature" if arguments.is_empty() => {
                let node = match self.temperature {
                    Some(node) => node,
                    None => {
                        let node =
                            self.model
                                .graph
                                .input(Input::Temperature, Type::Real, site.clone());
                        self.temperature = Some(node);
                        node
                    }
                };
                Some(Number::from_node(&self.model.graph, node))
            }
            "$vt" if arguments.len() <= 1 => {
                let temperature = match arguments.first() {
                    Some(argument) => self.resolve(argument, None)?,
                    None => self.system_function("$temperature", &[], site)?,
                };
                Some(temperature.map(Type::Real, |id| {
                    let node = self.as_real(id, site);
                    self.model.graph.push(
                        NodeKind::Call(Function::Vt, vec![node]),
                        Type::Real,
                        site.clone(),
                    )
                }))
            }
            "$temperature" => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    "$temperature takes no argument",
                );
                None
            }
            "$vt" => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    "$vt takes at most one argument, a temperature",
                );
                None
            }
            "$mfactor" => {
                if !arguments.is_empty() {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        format!("$mfactor takes no argument, {} given", arguments.len()),
                    );
                    return None;
                }
                let node = self.mfactor_input(site);
                Some(Number::from_node(&self.model.graph, node))
            }
            "$simparam" => self.simparam(arguments, site),
            "$param_given" => self.param_given(arguments, site),
            "$port_connected" => self.port_connected(arguments, site),
            _ => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    format!("the system function '{name}' is not supported"),
                );
                None
            }
        }
    }

    /// `$simparam(name [, fallback])` (LRM 9.15): the value of the real
    /// simulation parameter the string `name` names, which the simulator
    /// supplies with the inputs, or of the fallback when it supplies none.
    /// A call without a fallback names a parameter the inputs must supply,
    /// or evaluation fails naming it.
    fn simparam(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        if arguments.is_empty() || arguments.len() > 2 {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "$simparam takes a parameter name and an optional fallback: 1 or 2 arguments, {} given",
                    arguments.len()
                ),
            );
            return None;
        }
        let name = &arguments[0];
        let string = match &ungroup(name).kind {
            ExprKind::String(text) => Some(SimparamName::Literal(text.clone())),
            // A string parameter; a string variable is not in the subset.
            ExprKind::Ident(ident) => match self.lookup(&ident.text) {
                Some(Binding::Parameter(index))
                    if self.model.parameters[*index].ty == Type::String =>
                {
                    Some(SimparamName::Parameter(*index))
                }
                _ => None,
            },
            _ => None,
        };
        if string.is_none() {
            self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                "the first argument of $simparam is a string, as $simparam(\"gmin\", 1e-12) (LRM 9.15)",
            );
        }
        // The fallback's names resolve whether or not the name is a string.
        let fallback = match arguments.get(1) {
            Some(argument) => Some(self.resolve(argument, None)?),
            None => None,
        };
        let string = string?;
        let initial = match &string {
            SimparamName::Literal(name) if self.in_initial_step() => self
                .run
                .initial_simparams
                .iter()
                .find(|parameter| parameter.name == *name && parameter.value.is_finite()),
            _ => None,
        };
        if let Some(parameter) = initial {
            let node = self.model.graph.real(parameter.value, site.clone());
            return Some(Number::from_node(&self.model.graph, node));
        }
        let fallback = match fallback {
            None => None,
            // A fallback with no graph node gives the call no value either.
            Some(fallback) if fallback.node.is_none() => {
                return Some(Number::unlowered(Type::Real, false))
            }
            Some(fallback) => fallback.node.map(|node| self.as_real(node, site)),
        };
        let node = self.model.graph.push(
            NodeKind::Simparam {
                name: string,
                fallback,
            },
            Type::Real,
            site.clone(),
        );
        Some(Number::from_node(&self.model.graph, node))
    }

    /// `$param_given(p)` (LRM 9.19): whether the instance overrides the
    /// parameter `p`, an input the simulator fixes at elaboration: 1 or 0.
    fn param_given(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        if arguments.len() != 1 {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "$param_given takes 1 argument, a parameter, {} given",
                    arguments.len()
                ),
            );
            return None;
        }
        let argument = &arguments[0];
        let named = match &ungroup(argument).kind {
            ExprKind::Ident(name) => match self.lookup(&name.text).cloned() {
                Some(Binding::Parameter(index)) if !self.model.parameters[index].local => {
                    Some(index)
                }
                Some(Binding::Parameter(_)) => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &name.site,
                        format!(
                            "'{}' is a parameter of a named block, and $param_given names a parameter of the module (LRM 9.19)",
                            name.text
                        ),
                    );
                    None
                }
                Some(Binding::Alias) => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &name.site,
                        format!(
                            "'{}' is an alias{}, and $param_given names the parameter itself (LRM 9.19)",
                            name.text,
                            self.of_its_parameter(&name.text)
                        ),
                    );
                    None
                }
                Some(_) => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &name.site,
                        format!(
                            "'{}' is not a parameter: $param_given takes a parameter identifier (LRM 9.19)",
                            name.text
                        ),
                    );
                    None
                }
                None => {
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &name.site,
                        format!("'{}' is not declared", name.text),
                    );
                    None
                }
            },
            _ => {
                self.report(
                    DiagnosticKind::InvalidType,
                    &argument.site,
                    "the argument of $param_given is a parameter identifier, as $param_given(r) (LRM 9.19)",
                );
                None
            }
        };
        let index = named?;
        // A localparam is never overridden, whatever the inputs carry.
        let node = if self.model.parameters[index].keyword == ParameterKeyword::Localparam {
            self.model.graph.integer(0, site.clone())
        } else {
            self.model
                .graph
                .input(Input::Given(index), Type::Integer, site.clone())
        };
        Some(Number::from_node(&self.model.graph, node))
    }

    /// `$port_connected(p)` (LRM 9.19): whether the instance connects the
    /// port `p` to a net, an input fixed at elaboration: 1 or 0.
    fn port_connected(&mut self, arguments: &[Expr], site: &Site) -> Option<Number> {
        if arguments.len() != 1 {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!(
                    "$port_connected takes 1 argument, a port, {} given (LRM 9.19)",
                    arguments.len()
                ),
            );
            return None;
        }
        let argument = &arguments[0];
        let port = match &ungroup(argument).kind {
            ExprKind::Ident(name) => match self.lookup(&name.text).cloned() {
                Some(Binding::Net(net)) => {
                    match self.model.ports.iter().position(|&port| port == net) {
                        Some(position) => Some(position),
                        None => {
                            self.report(
                                DiagnosticKind::InvalidType,
                                &name.site,
                                format!(
                                    "'{}' is a net of the module, and $port_connected names a port (LRM 9.19)",
                                    name.text
                                ),
                            );
                            None
                        }
                    }
                }
                Some(_) => {
                    self.report(
                        DiagnosticKind::InvalidType,
                        &name.site,
                        format!(
                            "'{}' is not a port: $port_connected takes a port identifier (LRM 9.19)",
                            name.text
                        ),
                    );
                    None
                }
                None => {
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &name.site,
                        format!("'{}' is not declared", name.text),
                    );
                    None
                }
            },
            _ => {
                self.report(
                    DiagnosticKind::InvalidType,
                    &argument.site,
                    "the argument of $port_connected is a port identifier, as $port_connected(dt) (LRM 9.19)",
                );
                None
            }
        };
        let port = port?;
        let node = self
            .model
            .graph
            .input(Input::Connected(port), Type::Integer, site.clone());
        Some(Number::from_node(&self.model.graph, node))
    }

    /// A binary operator over two lowered operands, with the conversions of
    /// LRM 4.2.1: if either operand is real both become real, integer
    /// division stays integer, and the operators Table 4-2 leaves out for
    /// reals need integer operands.
    fn binary(&mut self, op: BinaryOp, left: Number, right: Number, site: &Site) -> Option<Number> {
        let ty = match op {
            BinaryOp::Add
            | BinaryOp::Subtract
            | BinaryOp::Multiply
            | BinaryOp::Divide
            | BinaryOp::Modulo
            | BinaryOp::Power => {
                if left.ty == Type::Integer && right.ty == Type::Integer {
                    Type::Integer
                } else {
                    Type::Real
                }
            }
            BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
            | BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::LogicalAnd
            | BinaryOp::LogicalOr => Type::Integer,
            BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight
            | BinaryOp::BitwiseAnd
            | BinaryOp::BitwiseXor
            | BinaryOp::BitwiseXnor
            | BinaryOp::BitwiseOr => {
                if left.ty != Type::Integer || right.ty != Type::Integer {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        format!(
                            "the operator '{}' needs integer operands (LRM Table 4-2)",
                            op.symbol()
                        ),
                    );
                    return None;
                }
                Type::Integer
            }
            BinaryOp::CaseEqual | BinaryOp::CaseNotEqual => {
                self.report(DiagnosticKind::UnsupportedOperation, site,
                    "the case equality operators '===' and '!==' are not supported in an analog expression");
                return None;
            }
            BinaryOp::ArithmeticShiftLeft | BinaryOp::ArithmeticShiftRight => {
                self.report(DiagnosticKind::UnsupportedOperation, site,
                    "the arithmetic shift operators '<<<' and '>>>' cannot be used inside the analog block (LRM 4.2.11)");
                return None;
            }
        };
        let (left, right) = self.common(left, right, site);
        let node = left.node.zip(right.node).map(|(a, b)| {
            self.model
                .graph
                .push(NodeKind::Binary(op, a, b), ty, site.clone())
        });
        Some(Number {
            ty,
            constant: left.constant && right.constant,
            node,
        })
    }

    /// A mixed numeric pair is promoted to real (LRM 4.2.1.3).
    fn common(&mut self, left: Number, right: Number, site: &Site) -> (Number, Number) {
        if left.ty == right.ty {
            (left, right)
        } else {
            (
                left.map(Type::Real, |n| self.as_real(n, site)),
                right.map(Type::Real, |n| self.as_real(n, site)),
            )
        }
    }

    /// Resolve branch reads against the completed equations and restore the
    /// topological ordering required by every graph consumer. A forward
    /// reference can introduce a cycle even through a condition, variable,
    /// or derivative, so walk those edges together with ordinary operands.
    fn resolve_deferred(&mut self) -> bool {
        if self.deferred.is_empty() {
            return true;
        }
        let old = std::mem::take(&mut self.model.graph);
        let mut deferred = vec![None; old.len()];
        for (node, value) in std::mem::take(&mut self.deferred) {
            deferred[node.index()] = Some(value);
        }
        let mut remapped = vec![None; old.len()];
        let mut active = vec![None; old.len()];
        let mut path: Vec<NodeId> = Vec::new();
        let mut stack = Vec::new();
        for index in 0..old.len() {
            stack.push((NodeId::from_index(index), false));
            while let Some((id, emit)) = stack.pop() {
                let index = id.index();
                if remapped[index].is_some() {
                    continue;
                }
                let node = old.node(id);
                let pending = deferred[index];
                let equation = match pending {
                    Some(access) => self
                        .sources
                        .get(access.branch)
                        .and_then(|source| source.flow)
                        .map(|flow| flow.equation),
                    None => None,
                };
                if !emit {
                    if let Some(start) = active[index] {
                        let read = path[start..]
                            .iter()
                            .copied()
                            .find(|id| deferred[id.index()].is_some())
                            .expect("only a flow read can refer to a later graph node");
                        self.report(
                            DiagnosticKind::ImplicitEquation,
                            &old.node(read).site,
                            "this flow read creates a circular branch dependency, which requires an implicit equation",
                        );
                        return false;
                    }
                    active[index] = Some(path.len());
                    path.push(id);
                    stack.push((id, true));
                    if let Some(equation) = equation {
                        stack.push((equation, false));
                    } else if pending.is_none() {
                        node.kind
                            .each_operand(|operand| stack.push((operand, false)));
                        // A read can pull a loop forward. What the loop takes
                        // from before it goes first, then its own nodes in
                        // their order, so that they stay one run.
                        if let NodeKind::Loop(this) = &node.kind {
                            let body = this.first..index;
                            stack.extend(
                                body.clone().rev().map(|at| (NodeId::from_index(at), false)),
                            );
                            for at in body.chain([index]) {
                                old.node(NodeId::from_index(at))
                                    .kind
                                    .each_operand(|operand| {
                                        if operand.index() < this.first {
                                            stack.push((operand, false));
                                        }
                                    });
                            }
                        }
                    }
                    continue;
                }

                let mapped = |operand: NodeId| remapped[operand.index()].expect("resolved operand");
                let new = match pending {
                    Some(access) => match equation {
                        Some(equation) => {
                            let branch = &self.model.branches[access.branch];
                            let value = mapped(equation);
                            if (branch.plus, branch.minus) == (access.plus, access.minus) {
                                value
                            } else {
                                self.model.graph.push(
                                    NodeKind::Unary(UnaryOp::Minus, value),
                                    Type::Real,
                                    node.site.clone(),
                                )
                            }
                        }
                        None => self.zero(Type::Real, &node.site),
                    },
                    None => {
                        let mut kind = node.kind.clone();
                        kind.remap_operands(mapped);
                        let graph = &mut self.model.graph;
                        let new = match kind {
                            NodeKind::Carried { index } => {
                                graph.carried(index, node.ty, node.constant, node.site.clone())
                            }
                            kind => graph.push(kind, node.ty, node.site.clone()),
                        };
                        if !node.short_circuit {
                            self.model.graph.require_all_operands(new);
                        }
                        new
                    }
                };
                active[index] = None;
                path.pop();
                remapped[index] = Some(new);
            }
        }

        let mapped = |id: NodeId| remapped[id.index()].expect("resolved graph");
        // A loop is evaluated as the run of nodes from its first to itself,
        // so its operations must stay together. A flow read can resolve to
        // an earlier expression. A model input is shared by its users
        // regardless of where it was first named: it can move out of a loop
        // without moving any computation or loop-carried state.
        let scope_bound = |at: usize| {
            deferred[at].is_none() && !matches!(old.nodes()[at].kind, NodeKind::Input(_))
        };
        for (index, node) in old.nodes().iter().enumerate() {
            let NodeKind::Loop(this) = &node.kind else {
                continue;
            };
            let new = |at: usize| mapped(NodeId::from_index(at)).index();
            let end = mapped(NodeId::from_index(index));
            let first = (this.first..=index)
                .filter(|&at| scope_bound(at))
                .map(new)
                .min()
                .expect("a loop has its own node");
            let apart = (0..old.len()).filter(|&at| scope_bound(at)).any(|at| {
                (this.first..=index).contains(&at) != (first..=end.index()).contains(&new(at))
            });
            if apart {
                self.report(
                    DiagnosticKind::ImplicitEquation,
                    &node.site,
                    "a flow read in or through this loop refers to a contribution written after it, which cannot be moved ahead of the read",
                );
                return false;
            }
            self.model.graph.set_loop_first(end, first);
        }
        self.mfactor = self.mfactor.map(mapped);
        for voltage in &mut self.model.voltages {
            voltage.node = mapped(voltage.node);
        }
        for parameter in &mut self.model.parameters {
            parameter.input = parameter.input.map(mapped);
            if let ParameterDefault::Number(node) = &mut parameter.default {
                *node = mapped(*node);
            }
            for range in &mut parameter.ranges {
                match &mut range.bound {
                    RangeBound::Single(node) => *node = mapped(*node),
                    RangeBound::Interval(interval) => {
                        for bound in [&mut interval.low, &mut interval.high] {
                            if let Bound::Value(node) = bound {
                                *node = mapped(*node);
                            }
                        }
                    }
                }
            }
        }
        for contribution in &mut self.model.contributions {
            contribution.value = mapped(contribution.value);
        }
        for check in &mut self.model.statement_checks {
            check.value = mapped(check.value);
            check.guard = check.guard.map(mapped);
        }
        for flow in self.model.flows.iter_mut().flatten() {
            *flow = mapped(*flow);
        }
        for flow in &mut self.model.discarded_flows {
            *flow = mapped(*flow);
        }
        for integral in &mut self.model.integrals {
            integral.value = mapped(integral.value);
            integral.integrand = mapped(integral.integrand);
            for node in [
                &mut integral.initial,
                &mut integral.reset,
                &mut integral.tolerance,
                &mut integral.guard,
            ] {
                *node = node.map(mapped);
            }
            for check in &mut integral.tolerance_checks {
                check.value = mapped(check.value);
                check.guard = check.guard.map(mapped);
            }
        }
        for source in &mut self.sources {
            if let Some(flow) = &mut source.flow {
                flow.equation = mapped(flow.equation);
                flow.stamp = mapped(flow.stamp);
            }
            if let Some(potential) = &mut source.potential {
                potential.guard = potential.guard.map(mapped);
                potential.value = potential.value.map(mapped);
            }
        }
        for unknown in &mut self.model.unknowns {
            unknown.node = mapped(unknown.node);
        }
        true
    }

    /// Decides what the final source type of `branch` is in the circuit: a
    /// collapse of its nets, an unknown flow with its equation, or the flow
    /// already summed.
    fn close_branch(&mut self, branch: usize) {
        let state = self.sources[branch].clone();
        let read = self.model.unknowns.iter().any(|u| u.branch == branch);
        let potential = state.potential;
        if potential.is_none() && !read {
            return;
        }
        if let Some(potential) = &potential {
            let guard = potential
                .guard
                .filter(|&guard| !self.model.graph.node(guard).constant);
            if let Some((site, target)) = &potential.varying {
                if potential.value.is_none() && guard.is_some() {
                    let message = format!(
                        "a contribution to the potential {target} is zero under a condition that can change during the simulation: a collapse must be decided when the instance binds"
                    );
                    self.report(DiagnosticKind::ImplicitEquation, site, message);
                    return;
                }
            }
            if let Some(guard) = guard {
                let site = self.model.graph.node(guard).site.clone();
                let message = if potential.value.is_none() && !read {
                    "the branch changes between a short and a flow under a condition that can change during the simulation: a collapse must be decided when the instance binds"
                } else {
                    "the branch changes between a potential and a flow source under a condition that can change during the simulation: the switch must be decided when the instance binds"
                };
                self.report(DiagnosticKind::ImplicitEquation, &site, message);
                return;
            }
            // A short whose flow nothing reads needs no unknown: its two
            // nets are one node.
            if potential.value.is_none() && !read {
                let grounded = self.model.branches[branch].minus.is_none();
                if grounded {
                    let target = &potential.target;
                    let message = format!(
                        "a contribution to the potential {target} is zero: grounding a net is not supported, as a block has no terminal for the ground"
                    );
                    self.report(DiagnosticKind::ImplicitEquation, &potential.site, message);
                    return;
                }
                self.model.collapses.push(Collapse {
                    branch,
                    guard: potential.guard,
                    site: potential.site.clone(),
                });
                return;
            }
        }
        let site = potential.as_ref().map_or_else(
            || self.model.branches[branch].site.clone(),
            |p| p.site.clone(),
        );
        let index = self.unknown(branch, &site);
        let current = self.model.unknowns[index].node;
        let kind = match &potential {
            None => Potential::Never,
            Some(PotentialState { guard: None, .. }) => Potential::Always,
            Some(PotentialState {
                guard: Some(guard), ..
            }) => Potential::When(*guard),
        };
        let minus = |graph: &mut Graph, a: NodeId, b: Option<NodeId>| match b {
            None => a,
            Some(b) => graph.push(
                NodeKind::Binary(BinaryOp::Subtract, a, b),
                Type::Real,
                site.clone(),
            ),
        };
        let potential_residual = potential.map(|potential| {
            let voltage = self.branch_potential(branch, &site);
            minus(&mut self.model.graph, voltage, potential.value)
        });
        let flow_residual = (kind != Potential::Always).then(|| {
            let equation = state.flow.map(|flow| flow.equation);
            minus(&mut self.model.graph, current, equation)
        });
        let residual = match (kind, potential_residual, flow_residual) {
            (Potential::When(condition), Some(then), Some(otherwise)) => self.model.graph.push(
                NodeKind::Select {
                    condition,
                    then,
                    otherwise,
                },
                Type::Real,
                site.clone(),
            ),
            (_, then, otherwise) => then.or(otherwise).expect("one equation"),
        };
        let mfactor = self.mfactor_input(&site);
        let stamp = self.model.graph.push(
            NodeKind::Binary(BinaryOp::Multiply, mfactor, current),
            Type::Real,
            site,
        );
        self.model.flows[branch] = Some(stamp);
        let unknown = &mut self.model.unknowns[index];
        unknown.potential = kind;
        unknown.residual = residual;
    }

    /// The potential of `branch` in its own direction, as a node.
    fn branch_potential(&mut self, branch: usize, site: &Site) -> NodeId {
        if self.model.branches[branch].voltage.is_none() {
            let (plus, minus) = {
                let branch = &self.model.branches[branch];
                (branch.plus, branch.minus)
            };
            let bindings = self.branch_bindings[branch].expect("a contributed branch binds");
            self.model.branches[branch].voltage = self.branch_voltage(plus, minus, bindings, site);
        }
        let (node, reversed) = self
            .model
            .voltage_of(branch)
            .expect("a potential source has a potential");
        if reversed {
            self.model.graph.push(
                NodeKind::Unary(UnaryOp::Minus, node),
                Type::Real,
                site.clone(),
            )
        } else {
            node
        }
    }

    // ---- the end of a module ----

    /// Checks for reads that require instance state and combines the branch
    /// flows into the current out of each net (LRM 5.6.1.1, 5.6.1.2).
    fn finish(&mut self) {
        for variable in std::mem::take(&mut self.variables) {
            // The first read that one evaluation can reach unassigned while
            // another evaluation of the same instance assigns.
            let elsewhere = variable.assigned_elsewhere;
            let retained = variable.unassigned_reads.into_iter().find(|&(_, here)| {
                let both = self.reach.and(here, elsewhere);
                self.reach.satisfiable(both)
            });
            if let Some((site, _)) = retained {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    &site,
                    format!("'{}' may read a value retained from a previous analog evaluation (LRM 3.2, 5.3.2)", variable.name),
                );
            }
        }
        self.model.contributions = self.frames.pop().expect("the root frame");
        self.model.flows = self
            .sources
            .iter()
            .map(|state| state.flow.map(|flow| flow.stamp))
            .collect();
        self.model.flows.resize(self.model.branches.len(), None);
        if !self.resolve_deferred() {
            return;
        }
        self.sources
            .resize(self.model.branches.len(), BranchState::default());
        for branch in 0..self.sources.len() {
            self.close_branch(branch);
        }
        let mut net_terms: Vec<_> = self
            .model
            .nets
            .iter()
            .map(|net| (Vec::new(), &net.site))
            .collect();
        for (branch, &flow) in self.model.branches.iter().zip(&self.model.flows) {
            let Some(flow) = flow else { continue };
            let mut add_term = |net: usize, term| {
                let (terms, site) = &mut net_terms[net];
                terms.push(term);
                *site = &branch.site;
            };
            add_term(branch.plus, flow);
            if let Some(minus) = branch.minus {
                let negative = self.model.graph.push(
                    NodeKind::Unary(UnaryOp::Minus, flow),
                    Type::Real,
                    branch.site.clone(),
                );
                add_term(minus, negative);
            }
        }
        self.model.currents = net_terms
            .into_iter()
            .map(|(terms, site)| self.model.graph.net_sum(terms, site))
            .collect();
        self.check_tolerances();
        self.stamp_integrals();
    }
}

/// The statements of the items of a `case`, the `default` last.
fn case_bodies(case: &CaseStatement) -> impl Iterator<Item = &Statement> {
    case.items
        .iter()
        .map(|item| &*item.body)
        .chain(case.default.as_deref())
}

/// The names the statement assigns, the statements of its blocks, arms and
/// loops included.
fn assigned_names(statement: &Statement) -> HashSet<String> {
    fn walk(statement: &Statement, names: &mut HashSet<String>) {
        match &statement.kind {
            StatementKind::Assignment { target, .. } => {
                if let ExprKind::Ident(name) = &target.kind {
                    names.insert(name.text.clone());
                }
            }
            StatementKind::Block(block) => {
                for statement in &block.statements {
                    walk(statement, names);
                }
            }
            StatementKind::If(if_statement) => {
                for (_, arm) in &if_statement.arms {
                    walk(arm, names);
                }
                if let Some(otherwise) = &if_statement.otherwise {
                    walk(otherwise, names);
                }
            }
            StatementKind::Case(case) => {
                for body in case_bodies(case) {
                    walk(body, names);
                }
            }
            StatementKind::While { body, .. } | StatementKind::InitialStep(body) => {
                walk(body, names)
            }
            StatementKind::Contribution { .. }
            | StatementKind::SystemTask { .. }
            | StatementKind::Empty => {}
        }
    }
    let mut names = HashSet::new();
    walk(statement, &mut names);
    names
}

/// A string, a name or a port probe, which no constant expression outside
/// a module turns into a number.
/// How the reference compiler types an integer expression as written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Truth {
    /// A comparison, a logical operation, or a choice between such values.
    Boolean,
    /// The literal 0 or 1, which reads the same either way.
    Either,
    Other,
}

/// The graph types a comparison as an integer. The reference compiler types
/// it as a boolean, and where it meets an integer in `?:`, `==` or `!=` reads
/// that integer as true or false: `c ? -1 : (a < b)` is 1 there, not -1.
/// Such a mix is refused.
fn mixes_truth(left: &Expr, right: &Expr) -> bool {
    matches!(
        (truth(left), truth(right)),
        (Truth::Boolean, Truth::Other) | (Truth::Other, Truth::Boolean)
    )
}

fn truth(expr: &Expr) -> Truth {
    match &ungroup(expr).kind {
        ExprKind::Integer(text) if matches!(text.as_str(), "0" | "1") => Truth::Either,
        ExprKind::Unary(UnaryOp::LogicalNot, _) => Truth::Boolean,
        ExprKind::Unary(UnaryOp::Plus, operand) => truth(operand),
        ExprKind::Binary(
            BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
            | BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::LogicalAnd
            | BinaryOp::LogicalOr,
            _,
            _,
        ) => Truth::Boolean,
        ExprKind::Conditional(_, then, otherwise) => match (truth(then), truth(otherwise)) {
            (Truth::Other, _) | (_, Truth::Other) => Truth::Other,
            (Truth::Either, Truth::Either) => Truth::Either,
            _ => Truth::Boolean,
        },
        _ => Truth::Other,
    }
}

fn is_never_a_number(expr: &Expr) -> bool {
    matches!(
        ungroup(expr).kind,
        ExprKind::String(_) | ExprKind::Ident(_) | ExprKind::PortProbe(_)
    )
}

/// The literal zero, `0` or `0.0`: a shorted branch where it is contributed
/// to a potential.
fn is_zero_literal(expr: &Expr) -> bool {
    match &ungroup(expr).kind {
        ExprKind::Integer(digits) => digits.replace('_', "").parse::<i32>() == Ok(0),
        ExprKind::Real(text) => lexer::real_value(text) == Some(0.0),
        _ => false,
    }
}

fn ungroup(mut expr: &Expr) -> &Expr {
    while let ExprKind::Paren(inner) = &expr.kind {
        expr = inner;
    }
    expr
}

/// `total + term`, or `term` when there is no total yet.
fn select_flow(
    graph: &mut Graph,
    condition: NodeId,
    (then, otherwise): (Option<NodeId>, Option<NodeId>),
    site: &Site,
) -> Option<NodeId> {
    if then == otherwise {
        return then;
    }
    let mut value = |node: Option<NodeId>| node.unwrap_or_else(|| graph.real(0.0, site.clone()));
    let then = value(then);
    let otherwise = value(otherwise);
    Some(graph.push(
        NodeKind::Select {
            condition,
            then,
            otherwise,
        },
        Type::Real,
        site.clone(),
    ))
}

fn add(graph: &mut Graph, total: Option<NodeId>, term: NodeId, site: &Site) -> NodeId {
    match total {
        None => term,
        Some(total) => graph.push(
            NodeKind::Binary(BinaryOp::Add, total, term),
            Type::Real,
            site.clone(),
        ),
    }
}

/// The mathematical function a reserved word names (LRM 4.3).
fn function_of(word: &str) -> Option<Function> {
    Some(match word {
        "ln" => Function::Ln,
        "log" => Function::Log10,
        "exp" => Function::Exp,
        "sqrt" => Function::Sqrt,
        "abs" => Function::Abs,
        "floor" => Function::Floor,
        "ceil" => Function::Ceil,
        "min" => Function::Min,
        "max" => Function::Max,
        "pow" => Function::Pow,
        "sin" => Function::Sin,
        "cos" => Function::Cos,
        "tan" => Function::Tan,
        "asin" => Function::Asin,
        "acos" => Function::Acos,
        "atan" => Function::Atan,
        "atan2" => Function::Atan2,
        "sinh" => Function::Sinh,
        "cosh" => Function::Cosh,
        "tanh" => Function::Tanh,
        "asinh" => Function::Asinh,
        "acosh" => Function::Acosh,
        "atanh" => Function::Atanh,
        "hypot" => Function::Hypot,
        _ => return None,
    })
}

/// An unsized decimal carries its magnitude until the assignment conversion.
/// Only an explicit integer destination discards high bits (LRM 2.6.1, 3.2).
/// The type a variable declaration of `function` gives `name`.
fn declared_type(function: &AnalogFunction, name: &str) -> Option<Type> {
    function.declarations.iter().find_map(|declaration| {
        let Declaration::Variables(variables) = declaration else {
            return None;
        };
        variables
            .variables
            .iter()
            .any(|variable| variable.name.text == name)
            .then_some(match variables.r#type {
                VariableType::Integer => Type::Integer,
                VariableType::Real => Type::Real,
            })
    })
}

/// Whether `expr` applies an analog operator, which makes its operation
/// evaluate every operand (LRM 4.2.3). One in the arguments of a noise
/// function does not count: the lowering drops them ([`ModelRun::noise`]).
fn has_analog_operator(expr: &Expr) -> bool {
    let mut operators = Vec::new();
    let mut dropped = HashSet::new();
    expr.walk(&mut |expr| {
        if let ExprKind::Call(call) = &expr.kind {
            match call.callee {
                Callee::Keyword("ddt" | "ddx" | "idt") => operators.push(std::ptr::from_ref(expr)),
                Callee::Keyword("white_noise" | "flicker_noise") => {
                    for argument in &call.arguments {
                        argument.walk(&mut |inner| {
                            dropped.insert(std::ptr::from_ref(inner));
                        });
                    }
                }
                _ => {}
            }
        }
    });
    operators.iter().any(|operator| !dropped.contains(operator))
}

fn decimal_literal(text: &str, target: Option<Type>) -> Result<(NodeKind, Type), String> {
    let digits = text.replace('_', "");
    if let Ok(value) = digits.parse::<i32>() {
        return Ok((NodeKind::Integer(value), Type::Integer));
    }
    match target {
        Some(Type::Real) => digits
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| (NodeKind::Real(value), Type::Real))
            .ok_or_else(|| "decimal integer is outside the finite real range".to_string()),
        Some(Type::Integer) => {
            // The lexer checked the digits. Accumulate modulo 2^32 even
            // when the magnitude exceeds the host's widest integer.
            let low = digits.bytes().fold(0i32, |value, digit| {
                value.wrapping_mul(10).wrapping_add(i32::from(digit - b'0'))
            });
            Ok((NodeKind::Integer(low), Type::Integer))
        }
        _ => Err(
            "decimal integer in this expression exceeds the signed 32-bit graph type".to_string(),
        ),
    }
}

/// An explicit assignment converts the literal at its own width before
/// entering the graph. In a compound expression, only a signed 32-bit
/// literal already has the graph's integer type (LRM 2.6.1, 3.2).
fn based_literal(
    size: Option<&str>,
    base: Base,
    signed: bool,
    digits: &str,
    target: Option<Type>,
) -> Result<(NodeKind, Type), String> {
    let digits = digits.replace('_', "");
    if digits
        .bytes()
        .any(|c| matches!(c, b'x' | b'X' | b'z' | b'Z' | b'?'))
    {
        return Err(
            "a based constant with an x, a z or a ? digit has no value in an analog expression"
                .to_string(),
        );
    }
    let radix: u32 = match base {
        Base::Binary => 2,
        Base::Octal => 8,
        Base::Decimal => 10,
        Base::Hex => 16,
    };
    let too_wide = "based constants wider than 128 bits are not supported";
    let (bits, width) = if let Some(size) = size {
        let width = size.replace('_', "").parse::<u32>().map_err(|_| too_wide)?;
        // Extra digits on the left of a sized literal are discarded,
        // even when there are more than 128 written bits.
        let bits = digits
            .chars()
            .try_fold(0u128, |bits, c| {
                c.to_digit(radix).map(|digit| {
                    bits.wrapping_mul(u128::from(radix))
                        .wrapping_add(u128::from(digit))
                })
            })
            .ok_or_else(|| format!("'{digits}' is not a {radix}-digit number"))?;
        (bits, width)
    } else {
        let bits = u128::from_str_radix(&digits, radix).map_err(|_| too_wide)?;
        // Unsized literals have at least 32 bits. Binary, octal and hex
        // digits specify bits, including leading zeros. A signed decimal
        // magnitude needs an additional sign bit.
        let width = match base {
            Base::Decimal => u128::BITS - bits.leading_zeros() + u32::from(signed),
            _ => u32::try_from(digits.len())
                .map_err(|_| too_wide)?
                .saturating_mul(radix.ilog2()),
        };
        (bits, width.max(32))
    };
    if width == 0 {
        return Err("the size of a based constant is not zero".to_string());
    }
    let shift = u128::BITS.checked_sub(width).ok_or(too_wide)?;
    let aligned = bits << shift;
    let unsigned_value = aligned >> shift;
    let signed_value = (aligned as i128) >> shift;

    if target == Some(Type::Real) {
        let value = if signed {
            signed_value as f64
        } else {
            unsigned_value as f64
        };
        return Ok((NodeKind::Real(value), Type::Real));
    }
    if target.is_none() {
        if !signed {
            return Err("an unsigned based constant in an expression needs unsigned arithmetic, which is not supported".to_string());
        }
        if width != 32 {
            return Err(format!("a {width}-bit signed based constant in an expression needs sized arithmetic, which is not supported"));
        }
    }
    // Assignment to an integer sign- or zero-extends a narrow literal
    // and discards the high bits of a wider one.
    let value = if signed {
        signed_value as i32
    } else {
        unsigned_value as i32
    };
    Ok((NodeKind::Integer(value), Type::Integer))
}
