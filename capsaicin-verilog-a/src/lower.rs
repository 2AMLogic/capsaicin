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
//! [`Input::Parameter`] per parameter and [`Input::Temperature`] for
//! `$temperature` and `$vt`. The lowering follows the Verilog-AMS language
//! reference manual, version 2.4.0 ([`docs/sources.md`]): clause 3.4 for
//! parameters, 3.6 for natures, disciplines and access functions, 3.12 for
//! branches, 4.2 for the operators and their types, 4.3 for the functions,
//! 4.4 and 5.5 for signal access, 5.6 for contributions and 5.8 for the
//! conditional statement. What it does not lower is a diagnostic, so
//! nothing the parser accepted is dropped without one.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::fmt;

use crate::ast::{
    Aspect, BinaryOp, Block, BranchDeclaration, Callee, Declaration, Description, Direction,
    DisciplineItem, Expr, ExprKind, IfStatement, Item, Module, Name, NetDeclaration,
    ParameterAssignment, ParameterDeclaration, ParameterKeyword, ParameterType, Parent,
    PortDeclaration, RangeKeyword, Site, Statement, StatementKind, SyntaxTree, Terminal, UnaryOp,
    ValueRange, VariableType,
};
use crate::diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
use crate::graph::{
    Constants, EvalError, Function, Graph, Input, Inputs, NodeId, NodeKind, Type, Value,
};
use crate::lexer::{self, Base};
use crate::preprocess::MAX_DIAGNOSTICS;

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
        let mut run = Run {
            tree,
            natures: Vec::new(),
            disciplines: Vec::new(),
            broken: Vec::new(),
            diagnostics: Diagnostics::new(),
        };
        for description in &tree.descriptions {
            match description {
                Description::Nature(nature) => run.declare_nature(nature),
                Description::Discipline(discipline) => run.declare_discipline(discipline),
                Description::Module(_) => {}
            }
        }
        run.check_parents();
        let mut models = Vec::new();
        for description in &tree.descriptions {
            if let Description::Module(module) = description {
                models.push(ModelRun::lower(&mut run, module));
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
    natures: Vec<NatureInfo>,
    disciplines: Vec<DisciplineInfo>,
    /// The natures whose derivation is broken, reported once by
    /// [`check_parents`](Run::check_parents).
    broken: Vec<usize>,
    diagnostics: Diagnostics,
}

struct NatureInfo {
    name: String,
    site: Site,
    parent: Option<Parent>,
    /// The name of the access function the nature declares itself.
    access: Option<String>,
}

struct DisciplineInfo {
    name: String,
    site: Site,
    potential: Option<String>,
    flow: Option<String>,
    discrete: bool,
}

impl<'a> Run<'a> {
    fn full(&self) -> bool {
        self.diagnostics.len() >= MAX_DIAGNOSTICS
    }

    fn report(&mut self, kind: DiagnosticKind, site: &Site, message: impl Into<String>) {
        let message = message.into();
        // The same problem at the same place is reported once, however
        // many names lead there.
        let repeated = self.diagnostics.iter().any(|diagnostic| {
            diagnostic.span == site.start
                && diagnostic.kind == kind
                && diagnostic.message == message
        });
        if self.full() || repeated {
            return;
        }
        let diagnostic = Diagnostic::new(kind, site.start, self.tree.location(site), message)
            .with_notes(self.tree.notes(site));
        self.diagnostics.push(diagnostic);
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
        for attribute in &nature.attributes {
            if attribute.name.text != "access" {
                continue;
            }
            match attribute.value.as_ref().map(|value| &value.kind) {
                Some(ExprKind::Ident(name)) => access = Some(name.text.clone()),
                _ => self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &attribute.site,
                    "the access attribute of a nature is an identifier, as 'access = V;'",
                ),
            }
            if nature.parent.is_some() {
                self.report(
                    DiagnosticKind::InvalidDeclaration,
                    &attribute.site,
                    format!(
                        "the derived nature '{}' cannot change the access attribute it inherits from its parent",
                        nature.name.text
                    ),
                );
            }
        }
        self.natures.push(NatureInfo {
            name: nature.name.text.clone(),
            site: nature.name.site.clone(),
            parent: nature.parent.clone(),
            access,
        });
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
            site: discipline.name.site.clone(),
            potential: None,
            flow: None,
            discrete: false,
        };
        for item in &discipline.items {
            match item {
                DisciplineItem::Binding { aspect, nature, .. } => {
                    let slot = match aspect {
                        Aspect::Potential => &mut info.potential,
                        Aspect::Flow => &mut info.flow,
                    };
                    *slot = Some(nature.text.clone());
                }
                DisciplineItem::Domain { discrete, .. } => info.discrete = *discrete,
                DisciplineItem::Override { .. } => {}
            }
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
        // Every nature a discipline binds is declared (LRM 3.6.2.1).
        for discipline in 0..self.disciplines.len() {
            for bound in [
                self.disciplines[discipline].potential.clone(),
                self.disciplines[discipline].flow.clone(),
            ]
            .into_iter()
            .flatten()
            {
                if self.nature(&bound).is_none() {
                    let site = self.disciplines[discipline].site.clone();
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &site,
                        format!("the nature '{bound}' is not declared"),
                    );
                }
            }
        }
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
                    None => break,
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
                            self.broken.push(index);
                            break;
                        };
                        let bound = match aspect {
                            Aspect::Potential => &self.disciplines[found].potential,
                            Aspect::Flow => &self.disciplines[found].flow,
                        };
                        let Some(bound) = bound.clone() else {
                            self.report(
                                DiagnosticKind::InvalidDeclaration,
                                &discipline.site,
                                format!(
                                    "the discipline '{}' binds no {} nature to derive from",
                                    discipline.text,
                                    aspect.keyword()
                                ),
                            );
                            self.broken.push(index);
                            break;
                        };
                        match self.nature(&bound) {
                            Some(next) => current = next,
                            None => {
                                self.report(
                                    DiagnosticKind::UnknownSymbol,
                                    &discipline.site,
                                    format!("the nature '{bound}' is not declared"),
                                );
                                self.broken.push(index);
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
                    self.broken.push(index);
                    break;
                }
                visited.push(current);
            }
        }
    }

    fn nature(&self, name: &str) -> Option<usize> {
        self.natures.iter().position(|n| n.name == name)
    }

    fn discipline(&self, name: &str) -> Option<usize> {
        self.disciplines.iter().position(|d| d.name == name)
    }

    /// The access function name of a nature, inherited from its parent
    /// when it declares none (LRM 3.6.1.2). `None` when neither the nature
    /// nor its ancestors declare one, or when the parent is missing or
    /// cyclic, which [`check_parents`](Self::check_parents) reports.
    fn nature_access(&self, name: &str) -> Option<String> {
        let mut visited = Vec::new();
        let mut current = name.to_string();
        loop {
            let index = self.nature(&current)?;
            if visited.contains(&index) {
                return None;
            }
            visited.push(index);
            let nature = &self.natures[index];
            if let Some(access) = &nature.access {
                return Some(access.clone());
            }
            match &nature.parent {
                None => return None,
                Some(Parent::Nature(parent)) => current = parent.text.clone(),
                Some(Parent::Discipline { discipline, aspect }) => {
                    let index = self.discipline(&discipline.text)?;
                    let bound = match aspect {
                        Aspect::Potential => &self.disciplines[index].potential,
                        Aspect::Flow => &self.disciplines[index].flow,
                    };
                    current = bound.clone()?;
                }
            }
        }
    }

    /// The access function name of the nature a discipline binds to one
    /// aspect, or `None` after a diagnostic when it binds none there.
    fn access_name(&mut self, discipline: usize, aspect: Aspect, site: &Site) -> Option<String> {
        let nature = match aspect {
            Aspect::Potential => &self.disciplines[discipline].potential,
            Aspect::Flow => &self.disciplines[discipline].flow,
        }
        .clone();
        match nature {
            None => {
                self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    format!(
                        "the discipline '{}' binds no {} nature, so it has no {} access function",
                        self.disciplines[discipline].name,
                        aspect.keyword(),
                        aspect.keyword()
                    ),
                );
                None
            }
            Some(nature) => self.nature_access(&nature),
        }
    }
}

/// What a name in scope refers to.
#[derive(Debug, Clone, PartialEq)]
enum Binding {
    Net(usize),
    Branch(usize),
    /// A parameter: its index in the model.
    Parameter(usize),
    /// A variable: its type and the node holding its current value.
    Variable {
        ty: Type,
        node: NodeId,
    },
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
    /// One entry per pair of nets a branch covers, in the order of their
    /// first reference: the branch voltages, one graph input each.
    pub voltages: Vec<Voltage>,
    /// The named branches in the order of their declarations, then each
    /// unnamed branch the analog block refers to, in the order of its first
    /// reference.
    pub branches: Vec<Branch>,
    pub parameters: Vec<Parameter>,
    /// The contributions of the analog block in statement order, with the
    /// arms of an `if` merged into one contribution per branch.
    pub contributions: Vec<Contribution>,
    /// The flow of each branch: the sum of its contributions, or `None`
    /// when nothing contributes to it (LRM 5.4.4: then the flow is zero).
    pub flows: Vec<Option<NodeId>>,
    /// The flow out of each net: the sum of the flows of the branches it is
    /// the first terminal of, less those of the branches it is the second
    /// terminal of, or `None` when no branch with a flow touches it.
    pub currents: Vec<Option<NodeId>>,
    /// The typed expression graph: the parameter defaults, the analog
    /// block, then the sums above.
    pub graph: Graph,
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
    /// The voltage of these nets: an index into [`Model::voltages`].
    pub voltage: usize,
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
    Text(String),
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

/// The flows and currents of a model at one operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct OperatingPoint {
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
    /// A value of a type the parameter does not take.
    Type {
        parameter: usize,
        value: Value,
    },
    /// A value outside a `from` range or inside an `exclude`.
    OutOfRange {
        parameter: usize,
        value: Value,
    },
    /// An override of a `localparam`.
    NotOverridable(usize),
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
                    "parameter {parameter} is a localparam and cannot be overridden"
                )
            }
        }
    }
}

impl Model {
    /// The index of the parameter called `name`.
    pub fn parameter(&self, name: &str) -> Option<usize> {
        self.parameters.iter().position(|p| p.name == name)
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

    /// The voltage of `branch` as the branch reads it: the input node of
    /// its nets, and whether the branch runs against their direction, in
    /// which case the voltage is the negation of the node.
    pub fn voltage_of(&self, branch: usize) -> Option<(NodeId, bool)> {
        let branch = self.branches.get(branch)?;
        let voltage = &self.voltages[branch.voltage];
        let reversed = (branch.plus, branch.minus) != (voltage.plus, voltage.minus);
        Some((voltage.node, reversed))
    }

    /// The flows and currents of the model at `inputs`.
    pub fn operating_point(&self, inputs: &Inputs<'_>) -> Result<OperatingPoint, EvalError> {
        let values = self.graph.evaluate(inputs)?;
        let value = |id: Option<NodeId>| id.map(|id| values[id.index()].clone());
        Ok(OperatingPoint {
            flows: self.flows.iter().map(|f| value(*f)).collect(),
            currents: self.currents.iter().map(|c| value(*c)).collect(),
        })
    }

    /// The value of every parameter at `temperature`, with `overrides`
    /// giving the value of a parameter at its index, or `None` to keep its
    /// default. A default is evaluated with the parameters declared before
    /// it at their final values, so an override reaches the defaults that
    /// read it (LRM 3.4). Every value is checked against the ranges of its
    /// parameter (LRM 3.4.2), and a `localparam` cannot be overridden.
    pub fn parameter_values(
        &self,
        temperature: f64,
        overrides: &[Option<Value>],
    ) -> Result<Vec<Value>, ParameterError> {
        let mut values = vec![Value::Real(f64::NAN); self.parameters.len()];
        // No default reads a voltage, but every node is evaluated.
        let voltages = vec![f64::NAN; self.voltages.len()];
        for (index, parameter) in self.parameters.iter().enumerate() {
            let value = match overrides.get(index).cloned().flatten() {
                Some(value) => {
                    if parameter.keyword == ParameterKeyword::Localparam {
                        return Err(ParameterError::NotOverridable(index));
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
                    ParameterDefault::Text(text) => Value::String(text.clone()),
                    ParameterDefault::Number(node) => {
                        let inputs = Inputs {
                            voltages: &voltages,
                            parameters: &values,
                            temperature,
                            constants: Constants::default(),
                        };
                        self.graph.evaluate(&inputs)?[node.index()].clone()
                    }
                },
            };
            values[index] = value.clone();
            // A bound of a range is a node of the graph, evaluated with
            // every parameter read so.
            let inputs = Inputs {
                voltages: &voltages,
                parameters: &values,
                temperature,
                constants: Constants::default(),
            };
            let nodes = self.graph.evaluate(&inputs)?;
            if !self.within_ranges(&parameter.ranges, &value, &nodes)? {
                return Err(ParameterError::OutOfRange {
                    parameter: index,
                    value,
                });
            }
        }
        Ok(values)
    }

    fn within_ranges(
        &self,
        ranges: &[Range],
        value: &Value,
        nodes: &[Value],
    ) -> Result<bool, EvalError> {
        let value = value.to_real();
        for range in ranges {
            let bound = |bound: &Bound| -> Result<f64, EvalError> {
                Ok(match bound {
                    Bound::Value(node) => nodes[node.index()].to_real(),
                    Bound::NegInf => f64::NEG_INFINITY,
                    Bound::Inf => f64::INFINITY,
                })
            };
            let inside = |low: f64, high: f64, low_included: bool, high_included: bool| {
                (low < value || (low_included && low == value))
                    && (value < high || (high_included && value == high))
            };
            match (&range.keyword, &range.bound) {
                (RangeKeyword::From, RangeBound::Interval(interval)) => {
                    if !inside(
                        bound(&interval.low)?,
                        bound(&interval.high)?,
                        interval.low_included,
                        interval.high_included,
                    ) {
                        return Ok(false);
                    }
                }
                (RangeKeyword::Exclude, RangeBound::Single(single)) => {
                    if nodes[single.index()].to_real() == value {
                        return Ok(false);
                    }
                }
                (RangeKeyword::Exclude, RangeBound::Interval(interval)) => {
                    if inside(
                        bound(&interval.low)?,
                        bound(&interval.high)?,
                        interval.low_included,
                        interval.high_included,
                    ) {
                        return Ok(false);
                    }
                }
                (RangeKeyword::From, RangeBound::Single(_)) => {}
            }
        }
        Ok(true)
    }
}

/// A signal access, resolved: the branch it names, the direction the
/// access writes that branch in, which can run against the branch's own,
/// and the aspect of the discipline its access function is bound to.
struct Access {
    branch: usize,
    plus: usize,
    minus: Option<usize>,
    aspect: Aspect,
}

/// One module being lowered.
struct ModelRun<'a, 'b> {
    run: &'b mut Run<'a>,
    model: Model,
    /// The names in scope, innermost last.
    names: Vec<(String, Binding)>,
    /// Where each open block's names begin in `names`.
    marks: Vec<usize>,
    /// The contributions of each open statement list, innermost last.
    frames: Vec<Vec<Contribution>>,
    /// How many conditionals whose condition can change during a
    /// simulation enclose what is being lowered (LRM 4.5.15).
    conditionals: usize,
    /// Set while what is being lowered must be a constant expression,
    /// naming it for the diagnostic: a parameter default, a range bound or
    /// a module-level initialiser (LRM 3.4, Syntax 3-1).
    constant: Option<&'static str>,
    /// The one `$temperature` input node, when the module reads it.
    temperature: Option<NodeId>,
}

impl<'a, 'b> ModelRun<'a, 'b> {
    fn lower(run: &'b mut Run<'a>, module: &Module) -> Model {
        let mut this = Self {
            run,
            model: Model {
                name: module.name.text.clone(),
                site: module.site.clone(),
                ports: Vec::new(),
                nets: Vec::new(),
                voltages: Vec::new(),
                branches: Vec::new(),
                parameters: Vec::new(),
                contributions: Vec::new(),
                flows: Vec::new(),
                currents: Vec::new(),
                graph: Graph::new(),
            },
            names: Vec::new(),
            marks: Vec::new(),
            frames: vec![Vec::new()],
            conditionals: 0,
            constant: None,
            temperature: None,
        };
        // The nets and ports are declared first, then everything else in
        // source order, then the analog blocks: a branch can then stand
        // before the discipline of its nets, and a variable after the
        // block that reads it, as the module items of Annex A.1.4 may
        // stand in any order.
        for port in &module.ports {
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
        for item in &module.items {
            match item {
                Item::Branch(declaration) => this.branch_declaration(declaration),
                Item::Declaration(declaration) => this.declaration(declaration, false),
                _ => {}
            }
        }
        for item in &module.items {
            if let Item::Analog(block) = item {
                this.statement(&block.body);
            }
        }
        this.finish();
        this.model
    }

    fn report(&mut self, kind: DiagnosticKind, site: &Site, message: impl Into<String>) {
        self.run.report(kind, site, message);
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

    /// Lowers `read` as a constant expression, where a variable, a signal
    /// or `$temperature` is a diagnostic (LRM 3.4).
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

    fn declare_name(&mut self, name: &Name, binding: Binding) {
        let mark = self.marks.last().copied().unwrap_or(0);
        if self.names[mark..].iter().any(|(n, _)| n == &name.text) {
            self.report(
                DiagnosticKind::DuplicateSymbol,
                &name.site,
                format!("'{}' is declared twice in one scope", name.text),
            );
        }
        self.names.push((name.text.clone(), binding));
    }

    fn rebind(&mut self, name: &str, binding: Binding) {
        if let Some(entry) = self.names.iter_mut().rev().find(|(n, _)| n == name) {
            entry.1 = binding;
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
                self.model.nets[index].direction = direction;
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
            self.declare_net(
                name,
                declaration.discipline.as_ref(),
                Some(declaration.direction),
                &declaration.site,
            );
        }
    }

    fn net_declaration(&mut self, declaration: &NetDeclaration) {
        for name in &declaration.names {
            self.declare_net(name, Some(&declaration.discipline), None, &declaration.site);
        }
    }

    fn branch_declaration(&mut self, declaration: &BranchDeclaration) {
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
            port |= matches!(terminal, Terminal::Port(_));
        }
        let endpoints = match terminals.as_slice() {
            [plus] => Some((*plus, None)),
            [plus, minus] => Some((*plus, Some(*minus))),
            _ => None,
        };
        let Some((plus, minus)) = endpoints else {
            return;
        };
        let voltage = self.voltage(plus, minus, &declaration.site);
        for name in &declaration.names {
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
    fn voltage(&mut self, plus: usize, minus: Option<usize>, site: &Site) -> usize {
        let reversed = minus.map(|minus| (minus, Some(plus)));
        if let Some(index) =
            self.model.voltages.iter().position(|v| {
                (v.plus, v.minus) == (plus, minus) || Some((v.plus, v.minus)) == reversed
            })
        {
            return index;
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
        index
    }

    /// The unnamed branch between `plus` and `minus`, created at its first
    /// reference in the direction written there (LRM 5.4.1: one unnamed
    /// branch between any two nets).
    fn unnamed_branch(&mut self, plus: usize, minus: Option<usize>, site: &Site) -> usize {
        let reversed = minus.map(|minus| (minus, Some(plus)));
        if let Some(index) = self.model.branches.iter().position(|b| {
            b.name.is_none()
                && ((b.plus, b.minus) == (plus, minus) || Some((b.plus, b.minus)) == reversed)
        }) {
            return index;
        }
        let voltage = self.voltage(plus, minus, site);
        let index = self.model.branches.len();
        self.model.branches.push(Branch {
            plus,
            minus,
            name: None,
            voltage,
            port: false,
            site: site.clone(),
        });
        index
    }

    /// The discipline of the nets of `branch`, when each has one, they are
    /// the same and it is continuous.
    fn branch_discipline(&mut self, branch: usize, site: &Site) -> Option<usize> {
        let (plus_net, minus_net) = {
            let branch = &self.model.branches[branch];
            (branch.plus, branch.minus)
        };
        let plus = self.model.nets[plus_net].clone();
        let minus = minus_net.map(|net| self.model.nets[net].clone());
        let Some(plus_discipline) = plus.discipline.clone() else {
            self.report(
                DiagnosticKind::InvalidBranch,
                site,
                format!(
                    "the net '{}' has no discipline: declare it with one, as 'electrical {};'",
                    plus.name, plus.name
                ),
            );
            return None;
        };
        let index = self.run.discipline(&plus_discipline)?;
        if let Some(minus) = &minus {
            match &minus.discipline {
                None => self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    format!(
                        "the net '{}' has no discipline: declare it with one, as 'electrical {};'",
                        minus.name, minus.name
                    ),
                ),
                Some(discipline) if *discipline != plus_discipline => self.report(
                    DiagnosticKind::InvalidBranch,
                    site,
                    format!(
                        "the nets '{}' and '{}' have the disciplines '{}' and '{}', which are not compatible",
                        plus.name, minus.name, plus_discipline, discipline
                    ),
                ),
                _ => {}
            }
        }
        if self.run.disciplines[index].discrete {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                format!(
                    "the net '{}' is of the discrete discipline '{}': an analog signal needs a continuous discipline",
                    plus.name, plus_discipline
                ),
            );
            return None;
        }
        Some(index)
    }

    /// Resolves a signal access `callee(arguments)`: the branch it names
    /// and the aspect its access function is bound to in the discipline of
    /// the branch (LRM 4.4, 5.5.1). The generic `potential` and `flow`
    /// name an aspect whatever the natures declare.
    fn access(&mut self, callee: &Callee, arguments: &[Expr], site: &Site) -> Option<Access> {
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
                    Some(Binding::Net(index)) => self.unnamed_branch(index, None, &name.site),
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
                if plus == minus {
                    self.report(
                        DiagnosticKind::InvalidBranch,
                        &second.site,
                        format!(
                            "a signal access over '{}' and over the same net is not a branch",
                            first.text
                        ),
                    );
                    return None;
                }
                (
                    self.unnamed_branch(plus, Some(minus), &first.site),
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
        let (own_plus, own_minus, port, port_name) = {
            let b = &self.model.branches[branch];
            (b.plus, b.minus, b.port, b.name.clone())
        };
        if port {
            self.report(
                DiagnosticKind::ImplicitEquation,
                site,
                format!(
                    "the port branch '{}' carries the current into its port from outside the module, which the module's equations do not determine",
                    port_name.unwrap_or_default()
                ),
            );
            return None;
        }
        let discipline = self.branch_discipline(branch, site)?;
        let aspect = match (name.as_deref(), generic) {
            (_, Some(aspect)) => aspect,
            (Some(name), None) => {
                let discipline_name = self.run.disciplines[discipline].name.clone();
                let bound = [
                    self.run.disciplines[discipline].potential.clone(),
                    self.run.disciplines[discipline].flow.clone(),
                ];
                let missing = bound.iter().flatten().any(|nature| {
                    self.run
                        .nature(nature)
                        .is_none_or(|index| self.run.broken.contains(&index))
                });
                if missing {
                    // A nature the discipline binds is missing or derives
                    // from nothing: said by check_parents.
                    return None;
                }
                let potential = self.run.access_name(discipline, Aspect::Potential, site);
                let flow = self.run.access_name(discipline, Aspect::Flow, site);
                if potential.as_deref() == Some(name) {
                    Aspect::Potential
                } else if flow.as_deref() == Some(name) {
                    Aspect::Flow
                } else {
                    let list = match (&potential, &flow) {
                        (Some(p), Some(f)) => format!("{p} for the potential and {f} for the flow"),
                        (Some(p), None) => format!("{p} for the potential, and none for the flow"),
                        (None, Some(f)) => format!("none for the potential, and {f} for the flow"),
                        (None, None) => "no access function".to_string(),
                    };
                    self.report(
                        DiagnosticKind::UnknownSymbol,
                        &callee_site,
                        format!(
                            "'{name}' is neither an access function of the discipline '{discipline_name}' ({list}) nor a supported function"
                        ),
                    );
                    return None;
                }
            }
            (None, None) => return None,
        };
        Some(Access {
            branch,
            plus: plus.unwrap_or(own_plus),
            minus: minus.or(own_minus),
            aspect,
        })
    }

    // ---- declarations ----

    fn declaration(&mut self, declaration: &Declaration, in_block: bool) {
        match declaration {
            Declaration::Parameter(parameters) => self.parameters(parameters),
            Declaration::Variables(variables) => {
                let ty = match variables.r#type {
                    VariableType::Real => Type::Real,
                    VariableType::Integer => Type::Integer,
                };
                for variable in &variables.variables {
                    // A variable with no initialiser starts at zero (LRM 3.2).
                    let node = match &variable.initial {
                        Some(initial) if in_block => self
                            .expression(initial)
                            .map(|node| self.converted(node, ty, &variable.name.site))
                            .unwrap_or_else(|| self.zero(ty, &variable.name.site)),
                        Some(initial) => {
                            let node = self.in_constant("a module-level initialiser", |this| {
                                this.expression(initial)
                            });
                            node.map(|node| self.converted(node, ty, &variable.name.site))
                                .unwrap_or_else(|| self.zero(ty, &variable.name.site))
                        }
                        None => self.zero(ty, &variable.name.site),
                    };
                    self.declare_name(&variable.name, Binding::Variable { ty, node });
                }
            }
        }
    }

    fn parameters(&mut self, declaration: &ParameterDeclaration) {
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
        for assignment in &declaration.assignments {
            let index = self.model.parameters.len();
            let site = assignment.name.site.clone();
            let default = match declared {
                Some(Type::String) => self.text_default(assignment),
                ty => {
                    if let ExprKind::String(_) = assignment.value.kind {
                        self.report(
                            DiagnosticKind::InvalidType,
                            &assignment.value.site,
                            "a string is not the default of a numeric parameter: no conversion applies to strings (LRM 3.4.1)",
                        );
                        ParameterDefault::Number(self.zero(ty.unwrap_or(Type::Real), &site))
                    } else {
                        let node = self.in_constant("a parameter default", |this| {
                            this.expression(&assignment.value)
                        });
                        // The type of a parameter without one follows its
                        // default (LRM 3.4.1); a default of the other
                        // numeric type is converted to the parameter's.
                        match node {
                            Some(node) => {
                                let ty = ty.unwrap_or_else(|| self.ty(node));
                                ParameterDefault::Number(self.converted(node, ty, &site))
                            }
                            None => {
                                ParameterDefault::Number(self.zero(ty.unwrap_or(Type::Real), &site))
                            }
                        }
                    }
                }
            };
            let ty = match (&default, declared) {
                (ParameterDefault::Text(_), _) => Type::String,
                (_, Some(ty)) => ty,
                (ParameterDefault::Number(node), None) => self.ty(*node),
            };
            let input = (ty != Type::String).then(|| {
                self.model
                    .graph
                    .input(Input::Parameter(index), ty, site.clone())
            });
            let ranges = self.ranges(&assignment.ranges);
            self.model.parameters.push(Parameter {
                name: assignment.name.text.clone(),
                site: site.clone(),
                keyword: declaration.keyword,
                ty,
                input,
                default,
                ranges,
            });
            // The parameter is bound after its default is read, so a
            // default can name only the parameters declared before it
            // (LRM 3.4), never itself.
            self.declare_name(&assignment.name, Binding::Parameter(index));
        }
    }

    /// The default of a string parameter: a string literal, or a string
    /// parameter declared before it.
    fn text_default(&mut self, assignment: &ParameterAssignment) -> ParameterDefault {
        match &assignment.value.kind {
            ExprKind::String(text) => ParameterDefault::Text(text.clone()),
            ExprKind::Ident(name) => match self.lookup(&name.text).cloned() {
                Some(Binding::Parameter(index)) => match &self.model.parameters[index].default {
                    ParameterDefault::Text(text) => ParameterDefault::Text(text.clone()),
                    ParameterDefault::Number(_) => {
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

    fn ranges(&mut self, ranges: &[ValueRange]) -> Vec<Range> {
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
        match &statement.kind {
            StatementKind::Assignment { target, value } => self.assignment(target, value),
            StatementKind::Contribution { target, value } => {
                self.contribution(target, value, &statement.site)
            }
            StatementKind::Block(block) => self.block(block),
            StatementKind::If(if_statement) => self.if_statement(if_statement, &statement.site),
            StatementKind::SystemTask { name, arguments } => {
                self.system_task(name, arguments, &statement.site)
            }
            StatementKind::Empty => {}
        }
    }

    fn block(&mut self, block: &Block) {
        self.marks.push(self.names.len());
        for declaration in &block.declarations {
            self.declaration(declaration, true);
        }
        for statement in &block.statements {
            self.statement(statement);
        }
        let mark = self.marks.pop().expect("a block pushed a mark");
        self.names.truncate(mark);
    }

    fn assignment(&mut self, target: &Expr, value: &Expr) {
        let ExprKind::Ident(name) = &target.kind else {
            return;
        };
        match self.lookup(&name.text).cloned() {
            Some(Binding::Variable { ty, .. }) => {
                let Some(node) = self.expression(value) else {
                    return;
                };
                let node = self.converted(node, ty, &name.site);
                self.rebind(&name.text, Binding::Variable { ty, node });
            }
            Some(Binding::Parameter(_)) => self.report(
                DiagnosticKind::InvalidType,
                &name.site,
                format!(
                    "'{}' is a parameter, and a parameter cannot be assigned (LRM 3.4)",
                    name.text
                ),
            ),
            Some(Binding::Net(_) | Binding::Branch(_)) => self.report(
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
    }

    fn contribution(&mut self, target: &Expr, value: &Expr, site: &Site) {
        let ExprKind::Call(call) = &target.kind else {
            return;
        };
        let Some(access) = self.access(&call.callee, &call.arguments, &target.site) else {
            return;
        };
        match access.aspect {
            Aspect::Potential => self.report(
                DiagnosticKind::ImplicitEquation,
                &target.site,
                format!(
                    "a contribution to the potential {} fixes a branch voltage, which is not supported: contribute to a flow, as 'I(a, b) <+ ...;'",
                    target
                ),
            ),
            Aspect::Flow => {
                // A contribution cannot touch an input port (LRM 5.6.1).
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
                        return;
                    }
                }
                let Some(node) = self.expression(value) else {
                    return;
                };
                let node = self.as_real(node, site);
                let (own_plus, own_minus) = {
                    let branch = &self.model.branches[access.branch];
                    (branch.plus, branch.minus)
                };
                // A contribution against the direction of the branch is
                // the negation of its flow (LRM 5.6.1.1).
                let value = if (own_plus, own_minus) != (access.plus, access.minus) {
                    self.model.graph.push(
                        NodeKind::Unary(UnaryOp::Minus, node),
                        Type::Real,
                        site.clone(),
                    )
                } else {
                    node
                };
                self.frames
                    .last_mut()
                    .expect("the root frame")
                    .push(Contribution {
                        branch: access.branch,
                        value,
                        site: site.clone(),
                    });
            }
        }
    }

    /// `$strobe` prints at run time and adds nothing to the graph; its
    /// arguments are lowered so that a name they cannot resolve is still
    /// diagnosed. Every other system task is not supported.
    fn system_task(&mut self, name: &Name, arguments: &[Expr], site: &Site) {
        if name.text != "$strobe" {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                &name.site,
                format!("the system task '{}' is not supported", name.text),
            );
            return;
        }
        match arguments.first() {
            Some(Expr {
                kind: ExprKind::String(_),
                ..
            }) => {}
            Some(argument) => self.report(
                DiagnosticKind::InvalidType,
                &argument.site,
                "the format of '$strobe' is a string literal",
            ),
            None => self.report(
                DiagnosticKind::InvalidType,
                site,
                "'$strobe' takes a format string",
            ),
        }
        for argument in arguments.iter().skip(1) {
            self.expression(argument);
        }
    }

    fn if_statement(&mut self, statement: &IfStatement, site: &Site) {
        self.arms(&statement.arms, statement.otherwise.as_deref(), site);
    }

    /// The arms of an `if`, from `arms[0]` to the `else if` chain and the
    /// `else`: each arm is lowered on its own, from the values the
    /// variables have before the `if`, then the variables and the
    /// contributions are merged with a select on the condition.
    fn arms(
        &mut self,
        arms: &[(Expr, Box<Statement>)],
        otherwise: Option<&Statement>,
        site: &Site,
    ) {
        let condition = self
            .expression(&arms[0].0)
            .unwrap_or_else(|| self.model.graph.integer(0, site.clone()));
        if self.ty(condition) == Type::String {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                "the condition of 'if' is a number",
            );
            return;
        }
        // An analog operator may stand in a conditional whose condition
        // cannot change during the simulation (LRM 4.5.15, 5.8.1).
        let nonconstant = !self.model.graph.get(condition).is_none_or(|n| n.constant);
        self.conditionals += usize::from(nonconstant);
        let before = self.names.clone();
        self.frames.push(Vec::new());
        self.statement(&arms[0].1);
        let then_contributions = self.frames.pop().expect("the arm's frame");
        let mut then_bindings = std::mem::replace(&mut self.names, before.clone());
        then_bindings.truncate(before.len());
        self.frames.push(Vec::new());
        self.else_arm(arms, otherwise, site);
        let else_contributions = self.frames.pop().expect("the arm's frame");
        let mut else_bindings = std::mem::replace(&mut self.names, before.clone());
        else_bindings.truncate(before.len());
        self.conditionals -= usize::from(nonconstant);
        // Each variable any arm assigned takes the arm's value, or the one
        // before the `if` where an arm left it alone.
        let changed = |bindings: &[(String, Binding)]| {
            before
                .iter()
                .enumerate()
                .filter(|(index, binding)| bindings.get(*index) != Some(binding))
                .map(|(index, _)| index)
                .collect::<Vec<_>>()
        };
        let mut assigned = changed(&then_bindings);
        for index in changed(&else_bindings) {
            if !assigned.contains(&index) {
                assigned.push(index);
            }
        }
        for index in assigned {
            let (name, binding) = &before[index];
            let Binding::Variable { ty, node: previous } = binding else {
                continue;
            };
            let value = |bindings: &[(String, Binding)]| match bindings.get(index) {
                Some((_, Binding::Variable { node, .. })) => *node,
                _ => *previous,
            };
            let merged = self.model.graph.push(
                NodeKind::Select {
                    condition,
                    then: value(&then_bindings),
                    otherwise: value(&else_bindings),
                },
                *ty,
                site.clone(),
            );
            self.rebind(
                name,
                Binding::Variable {
                    ty: *ty,
                    node: merged,
                },
            );
        }
        // Each branch any arm contributes to gets one contribution: the
        // arm's total, or zero where an arm contributes nothing.
        let mut branches = then_contributions
            .iter()
            .map(|c| c.branch)
            .chain(else_contributions.iter().map(|c| c.branch))
            .collect::<Vec<_>>();
        branches.sort_unstable();
        branches.dedup();
        for branch in branches {
            let total = |this: &mut Self, contributions: &[Contribution]| {
                contributions.iter().filter(|c| c.branch == branch).fold(
                    None,
                    |total, contribution| {
                        Some(match total {
                            None => contribution.value,
                            Some(total) => this.model.graph.push(
                                NodeKind::Binary(BinaryOp::Add, total, contribution.value),
                                Type::Real,
                                contribution.site.clone(),
                            ),
                        })
                    },
                )
            };
            let then = total(self, &then_contributions);
            let otherwise = total(self, &else_contributions);
            let zero = self.model.graph.real(0.0, site.clone());
            let merged = self.model.graph.push(
                NodeKind::Select {
                    condition,
                    then: then.unwrap_or(zero),
                    otherwise: otherwise.unwrap_or(zero),
                },
                Type::Real,
                site.clone(),
            );
            self.frames
                .last_mut()
                .expect("the parent frame")
                .push(Contribution {
                    branch,
                    value: merged,
                    site: site.clone(),
                });
        }
    }

    /// The `else if` chain and the `else` of an `if`, lowered into the
    /// frame on top of the stack: the next arm is an `if` of its own when
    /// one follows, else the `else` statement when there is one.
    fn else_arm(
        &mut self,
        arms: &[(Expr, Box<Statement>)],
        otherwise: Option<&Statement>,
        site: &Site,
    ) {
        if let Some((_, rest)) = arms.split_first() {
            if !rest.is_empty() {
                self.arms(rest, otherwise, site);
                return;
            }
        }
        if let Some(statement) = otherwise {
            self.statement(statement);
        }
    }

    // ---- expressions ----

    fn expression(&mut self, expr: &Expr) -> Option<NodeId> {
        let site = &expr.site;
        match &expr.kind {
            ExprKind::Integer(text) => Some(
                self.model
                    .graph
                    .integer(integer_literal(text), site.clone()),
            ),
            ExprKind::Real(text) => match lexer::real_value(text) {
                Some(value) => Some(self.model.graph.real(value, site.clone())),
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
            } => match based_literal(size.as_deref(), *base, *signed, digits) {
                Ok(value) => Some(self.model.graph.integer(value, site.clone())),
                Err(problem) => {
                    self.report(DiagnosticKind::InvalidType, site, problem);
                    None
                }
            },
            ExprKind::String(_) => {
                self.report(
                    DiagnosticKind::InvalidType,
                    site,
                    "a string is not a value in an analog expression",
                );
                None
            }
            ExprKind::Ident(name) => self.name_value(name),
            ExprKind::Paren(inner) => self.expression(inner),
            ExprKind::Unary(op, operand) => {
                let operand = self.expression(operand)?;
                let ty = self.ty(operand);
                if ty == Type::String {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        format!("a string is not an operand of '{}'", op.symbol()),
                    );
                    return None;
                }
                Some(match op {
                    UnaryOp::Plus => operand,
                    UnaryOp::Minus => {
                        self.model
                            .graph
                            .push(NodeKind::Unary(*op, operand), ty, site.clone())
                    }
                    UnaryOp::LogicalNot => self.model.graph.push(
                        NodeKind::Unary(*op, operand),
                        Type::Integer,
                        site.clone(),
                    ),
                    UnaryOp::BitwiseNot if ty == Type::Integer => self.model.graph.push(
                        NodeKind::Unary(*op, operand),
                        Type::Integer,
                        site.clone(),
                    ),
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
                })
            }
            ExprKind::Binary(op, left, right) => {
                let left = self.expression(left)?;
                let right = self.expression(right)?;
                self.binary(*op, left, right, site)
            }
            ExprKind::Conditional(condition, then, otherwise) => {
                let condition = self.expression(condition)?;
                if self.ty(condition) == Type::String {
                    self.report(
                        DiagnosticKind::InvalidType,
                        site,
                        "the condition of '?:' is a number",
                    );
                    return None;
                }
                let nonconstant = !self.model.graph.get(condition).is_none_or(|n| n.constant);
                self.conditionals += usize::from(nonconstant);
                let then = self.expression(then);
                let otherwise = self.expression(otherwise);
                self.conditionals -= usize::from(nonconstant);
                let (then, otherwise) = (then?, otherwise?);
                let (then, otherwise, _) = self.common(then, otherwise, site);
                let ty = if self.ty(then) == Type::Integer && self.ty(otherwise) == Type::Integer {
                    Type::Integer
                } else {
                    Type::Real
                };
                Some(self.model.graph.push(
                    NodeKind::Select {
                        condition,
                        then,
                        otherwise,
                    },
                    ty,
                    site.clone(),
                ))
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
        }
    }

    /// The value of a name in an expression: a variable's current node or
    /// a parameter's input. A net, a branch or a string has no value.
    fn name_value(&mut self, name: &Name) -> Option<NodeId> {
        let site = &name.site;
        match self.lookup(&name.text).cloned() {
            Some(Binding::Variable { node, .. }) => {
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
                Some(node)
            }
            Some(Binding::Parameter(index)) => {
                let parameter = &self.model.parameters[index];
                match parameter.input {
                    Some(input) => Some(input),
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
            None => {
                let hint = if self.constant.is_some() {
                    ": a parameter default can name only the parameters declared before it (LRM 3.4)"
                } else {
                    ""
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

    fn call(&mut self, call: &crate::ast::Call, site: &Site) -> Option<NodeId> {
        match &call.callee {
            Callee::Identifier(_) | Callee::Keyword("potential" | "flow") => {
                let access = self.access(&call.callee, &call.arguments, site)?;
                self.signal(&access, site)
            }
            Callee::Keyword(word) => match function_of(word) {
                Some(function) => self.math_function(function, &call.arguments, site),
                None if *word == "ddt" => self.ddt(&call.arguments, site),
                None => {
                    self.report(
                        DiagnosticKind::UnsupportedOperation,
                        site,
                        format!(
                            "'{word}' is not supported: the lowering reads the mathematical functions of LRM 4.3 and ddt"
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
    /// direction of its nets; a flow would need an implicit equation.
    fn signal(&mut self, access: &Access, site: &Site) -> Option<NodeId> {
        if let Some(what) = self.constant {
            self.report(
                DiagnosticKind::InvalidDeclaration,
                site,
                format!("{what} must be a constant expression: it cannot read a signal (LRM 3.4)"),
            );
            return None;
        }
        match access.aspect {
            Aspect::Potential => {
                let (node, plus, minus) = {
                    let voltage = &self.model.voltages[self.model.branches[access.branch].voltage];
                    (voltage.node, voltage.plus, voltage.minus)
                };
                if (plus, minus) != (access.plus, access.minus) {
                    Some(self.model.graph.push(
                        NodeKind::Unary(UnaryOp::Minus, node),
                        Type::Real,
                        site.clone(),
                    ))
                } else {
                    Some(node)
                }
            }
            Aspect::Flow => {
                self.report(
                    DiagnosticKind::ImplicitEquation,
                    site,
                    "a flow such as I(a, b) cannot be read in an expression: where nothing contributes to the branch it is a probe, which needs an implicit equation, and the value of a contribution is not available to expressions",
                );
                None
            }
        }
    }

    fn math_function(
        &mut self,
        function: Function,
        arguments: &[Expr],
        site: &Site,
    ) -> Option<NodeId> {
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
        let mut nodes = Vec::with_capacity(arity);
        for argument in arguments {
            nodes.push(self.expression(argument)?);
        }
        if nodes.iter().any(|node| self.ty(*node) == Type::String) {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!("the arguments of '{}' are numbers", function.name()),
            );
            return None;
        }
        // abs, min and max keep an integer result when every argument is an
        // integer; every other function converts its arguments to real
        // (LRM 4.3.1).
        let keeps_integer = matches!(function, Function::Abs | Function::Min | Function::Max);
        let all_integers = nodes.iter().all(|node| self.ty(*node) == Type::Integer);
        let ty = if keeps_integer && all_integers {
            Type::Integer
        } else {
            for node in &mut nodes {
                *node = self.as_real(*node, site);
            }
            Type::Real
        };
        Some(
            self.model
                .graph
                .push(NodeKind::Call(function, nodes), ty, site.clone()),
        )
    }

    fn ddt(&mut self, arguments: &[Expr], site: &Site) -> Option<NodeId> {
        if arguments.len() != 1 {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "ddt takes one argument here: its optional abstol and nature forms are not supported",
            );
            return None;
        }
        if self.conditionals > 0 {
            self.report(
                DiagnosticKind::UnsupportedOperation,
                site,
                "ddt cannot stand in a conditional statement whose condition can change during the simulation (LRM 4.5.15, 5.8.1)",
            );
            return None;
        }
        let operand = self.expression(&arguments[0])?;
        let operand = self.as_real(operand, site);
        Some(
            self.model
                .graph
                .push(NodeKind::Ddt(operand), Type::Real, site.clone()),
        )
    }

    fn system_function(&mut self, name: &str, arguments: &[Expr], site: &Site) -> Option<NodeId> {
        match name {
            "$temperature" if arguments.is_empty() => {
                if let Some(what) = self.constant {
                    self.report(
                        DiagnosticKind::InvalidDeclaration,
                        site,
                        format!("{what} must be a constant expression: $temperature is not one (LRM 3.4)"),
                    );
                    return None;
                }
                Some(match self.temperature {
                    Some(node) => node,
                    None => {
                        let node =
                            self.model
                                .graph
                                .input(Input::Temperature, Type::Real, site.clone());
                        self.temperature = Some(node);
                        node
                    }
                })
            }
            "$vt" if arguments.len() <= 1 => {
                let temperature = match arguments.first() {
                    Some(argument) => {
                        let node = self.expression(argument)?;
                        self.as_real(node, site)
                    }
                    None => self.system_function("$temperature", &[], site)?,
                };
                Some(self.model.graph.push(
                    NodeKind::Call(Function::Vt, vec![temperature]),
                    Type::Real,
                    site.clone(),
                ))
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

    /// A binary operator over two lowered operands, with the conversions of
    /// LRM 4.2.1: if either operand is real both become real, integer
    /// division stays integer, and the operators Table 4-2 leaves out for
    /// reals need integer operands.
    fn binary(&mut self, op: BinaryOp, left: NodeId, right: NodeId, site: &Site) -> Option<NodeId> {
        if self.ty(left) == Type::String || self.ty(right) == Type::String {
            self.report(
                DiagnosticKind::InvalidType,
                site,
                format!("a string is not an operand of '{}'", op.symbol()),
            );
            return None;
        }
        match op {
            BinaryOp::Add
            | BinaryOp::Subtract
            | BinaryOp::Multiply
            | BinaryOp::Divide
            | BinaryOp::Modulo
            | BinaryOp::Power => {
                let (left, right, ty) = self.common(left, right, site);
                Some(
                    self.model
                        .graph
                        .push(NodeKind::Binary(op, left, right), ty, site.clone()),
                )
            }
            BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
            | BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::LogicalAnd
            | BinaryOp::LogicalOr => {
                let (left, right, _) = self.common(left, right, site);
                Some(self.model.graph.push(
                    NodeKind::Binary(op, left, right),
                    Type::Integer,
                    site.clone(),
                ))
            }
            BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight
            | BinaryOp::BitwiseAnd
            | BinaryOp::BitwiseXor
            | BinaryOp::BitwiseXnor
            | BinaryOp::BitwiseOr => {
                if self.ty(left) == Type::Real || self.ty(right) == Type::Real {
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
                Some(self.model.graph.push(
                    NodeKind::Binary(op, left, right),
                    Type::Integer,
                    site.clone(),
                ))
            }
            BinaryOp::CaseEqual | BinaryOp::CaseNotEqual => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    "the case equality operators '===' and '!==' are not supported in an analog expression",
                );
                None
            }
            BinaryOp::ArithmeticShiftLeft | BinaryOp::ArithmeticShiftRight => {
                self.report(
                    DiagnosticKind::UnsupportedOperation,
                    site,
                    "the arithmetic shift operators '<<<' and '>>>' cannot be used inside the analog block (LRM 4.2.11)",
                );
                None
            }
        }
    }

    /// Two operands at a common type (LRM 4.2.1.3): both real when either
    /// is, with the integer one converted.
    fn common(&mut self, left: NodeId, right: NodeId, site: &Site) -> (NodeId, NodeId, Type) {
        if self.ty(left) == Type::Real || self.ty(right) == Type::Real {
            (
                self.as_real(left, site),
                self.as_real(right, site),
                Type::Real,
            )
        } else {
            (left, right, Type::Integer)
        }
    }

    // ---- the end of a module ----

    /// Closes the root frame and sums the contributions into the flow of
    /// each branch and the current out of each net (LRM 5.6.1.1, 5.6.1.2).
    fn finish(&mut self) {
        self.model.contributions = self.frames.pop().expect("the root frame");
        for branch in 0..self.model.branches.len() {
            let mut flow = None;
            for contribution in self
                .model
                .contributions
                .iter()
                .filter(|c| c.branch == branch)
            {
                flow = Some(add(
                    &mut self.model.graph,
                    flow,
                    contribution.value,
                    &contribution.site,
                ));
            }
            self.model.flows.push(flow);
        }
        let touching: Vec<(NodeId, usize, Option<usize>, Site)> = self
            .model
            .branches
            .iter()
            .zip(&self.model.flows)
            .filter_map(|(branch, flow)| {
                flow.map(|flow| (flow, branch.plus, branch.minus, branch.site.clone()))
            })
            .collect();
        for net in 0..self.model.nets.len() {
            let mut current = None;
            for (flow, plus, minus, site) in &touching {
                if *plus == net {
                    current = Some(add(&mut self.model.graph, current, *flow, site));
                }
                if *minus == Some(net) {
                    let negative = self.model.graph.push(
                        NodeKind::Unary(UnaryOp::Minus, *flow),
                        Type::Real,
                        site.clone(),
                    );
                    current = Some(add(&mut self.model.graph, current, negative, site));
                }
            }
            self.model.currents.push(current);
        }
    }
}

/// `total + term`, or `term` when there is no total yet.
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

/// The value of a decimal integer as written, with its underscores
/// ignored, as a 32-bit two's complement integer (LRM 3.2).
fn integer_literal(text: &str) -> i32 {
    let magnitude = text.replace('_', "").parse::<u128>().unwrap_or(0);
    magnitude as u32 as i32
}

/// The value of a based constant (LRM 2.6.1): its digits in its base,
/// truncated or zero-extended to its size, sign-extended when it is signed,
/// as a 32-bit two's complement integer. `Err` for a digit with no value.
fn based_literal(
    size: Option<&str>,
    base: Base,
    signed: bool,
    digits: &str,
) -> Result<i32, String> {
    let digits: String = digits.chars().filter(|&c| c != '_').collect();
    let radix = match base {
        Base::Binary => 2,
        Base::Octal => 8,
        Base::Decimal => 10,
        Base::Hex => 16,
    };
    if digits
        .chars()
        .any(|c| matches!(c, 'x' | 'X' | 'z' | 'Z' | '?'))
    {
        return Err(
            "a based constant with an x, a z or a ? digit has no value in an analog expression"
                .to_string(),
        );
    }
    let magnitude = u128::from_str_radix(&digits, radix)
        .map_err(|_| format!("'{digits}' is not a {radix}-digit number"))?;
    let width = size
        .map(|size| size.replace('_', "").parse::<u32>().unwrap_or(32))
        .unwrap_or(32)
        .clamp(1, 32);
    let mask = if width == 32 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    };
    let masked = magnitude & mask;
    let extended = if signed && width > 0 && masked >> (width - 1) & 1 == 1 {
        masked | !mask
    } else {
        masked
    };
    Ok(extended as u32 as i32)
}
