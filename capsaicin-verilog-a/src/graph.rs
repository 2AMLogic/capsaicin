//! The typed expression graph: what the lowering stage
//! ([`lower`](crate::lower)) builds from the syntax tree of a module's
//! analog block, and the input to automatic differentiation.
//!
//! A graph is a vector of [`Node`]s in the order they were built, so every
//! node comes after the nodes it reads. Each node has a [`Type`], which is
//! never [`Type::String`], and a [`NodeKind`]: an explicit [`Input`] (a
//! branch voltage, a parameter or `$temperature`), a constant, an
//! operator, a call to a mathematical [`Function`], a [`Select`](NodeKind::Select)
//! for the conditional operator and the merge of an `if`, the
//! [`Ddt`](NodeKind::Ddt) analog operator, a [`NetSum`](NodeKind::NetSum)
//! of signed branch terms, or a `while` loop (LRM 5.9.1) in three parts: a
//! [`Carried`](NodeKind::Carried) placeholder for each variable the body
//! assigns, which the condition and the body read as the value current at
//! the test; the [`Loop`](NodeKind::Loop) node that closes the body and
//! runs it, whose value is the number of iterations it executed; and a
//! [`LoopResult`](NodeKind::LoopResult) for each carried variable still in
//! scope after the loop. Parentheses are gone, integer and
//! real arithmetic are kept apart by explicit conversions
//! ([`ToReal`](NodeKind::ToReal), [`ToInteger`](NodeKind::ToInteger)), and a
//! variable that is assigned again is a new node, so a value read at a
//! statement is the value current at that statement. The instance inputs
//! the simulator supplies beside the voltages, the parameters and the
//! temperature are leaves too: whether a parameter was overridden
//! ([`Input::Given`]), whether a port is connected ([`Input::Connected`]),
//! the multiplier of the instance ([`Input::Mfactor`])
//! and a [`Simparam`](NodeKind::Simparam) call, which reads the simulation
//! parameters of [`Inputs`].
//!
//! [`evaluate`](Graph::evaluate) gives the graph its value at one operating
//! point, an [`Inputs`]: the branch potential inputs, the value of each
//! parameter and the temperature. It is the operating-point value, where
//! `ddt` is zero (LRM 4.5.3: "In DC analysis, ddt() returns zero (0)") and
//! both arms of a select are computed for inspection.
//! [Model evaluation](crate::lower::Model::operating_point) follows the
//! selected statement arm. Logical and conditional expressions containing
//! analog operators evaluate all operands (LRM 4.2.3).
//! [`tangents`](Graph::tangents) takes the derivative of every node along
//! one direction of the voltage inputs, by the forward-mode rules of
//! [`diff`](crate::diff), which also splits the flows of a model into a
//! resistive part and a charge and gives their Jacobian.
//! A loop runs at most [`MAX_LOOP_ITERATIONS`] iterations at one operating
//! point; one still running its test beyond that is
//! [`EvalError::IterationBound`]. A reached `$finish`, `$fatal` or `$stop`
//! (LRM 9.7) is [`EvalError::Control`]: the statement's check carries the
//! task, and the evaluation has no operating point past it.
//! The rules come from the Verilog-AMS
//! language reference manual, version 2.4.0 ([`docs/sources.md`]): clause
//! 3.2 for integer arithmetic and the initial value of a variable, 4.2.1 for
//! the conversions and the integer division, 4.2.4 for the modulus, 4.3 for
//! the functions, 4.5.3 for `ddt`, 5.9.1 for the `while` loop, 9.7 for the
//! simulation control tasks, 9.15 for `$vt` and 9.19 for `$port_connected`.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::HashMap;
use std::fmt;

use crate::ast::{BinaryOp, Site, UnaryOp};
use crate::diff::FlowParts;
use crate::diff::Slope;
use crate::source::Span;

/// The most iterations a `while` loop executes at one operating point.
///
/// A loop whose test is still true after this many iterations has no value:
/// [`EvalError::IterationBound`] names it in the interpreter, and the emitted
/// block marks its lane invalid. The bound is a limit on a loop that cannot
/// exit, not a cost: a loop that exits runs as many iterations as its test
/// asks for, and one that exits exactly here is fine.
pub const MAX_LOOP_ITERATIONS: usize = 10_000;

/// A system task that ends or suspends the simulation when its statement
/// executes (LRM 9.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlTask {
    /// `$finish`: the simulator exits once the current solution is
    /// complete (LRM 9.7.1).
    Finish,
    /// `$fatal`: a fatal error that ends the simulation, as an implicit
    /// `$finish` (LRM 9.7.3).
    Fatal,
    /// `$stop`: the simulation is suspended at a converged timepoint
    /// (LRM 9.7.2).
    Stop,
}

impl ControlTask {
    /// The task as written in the source, with its `$`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Finish => "$finish",
            Self::Fatal => "$fatal",
            Self::Stop => "$stop",
        }
    }
}

impl fmt::Display for ControlTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The simulation control task a reached statement executes (LRM 9.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Control {
    pub task: ControlTask,
    /// The span that locates the task in the source.
    pub span: Span,
}

/// A statement or condition that executes when its enclosing path is active.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatementCheck {
    /// The condition that must be nonzero for the statement to execute.
    pub guard: Option<NodeId>,
    /// The value the statement computes.
    pub value: NodeId,
    /// The assignment site when the value is an updated branch flow.
    pub branch_assignment: Option<Span>,
    /// The system task the statement executes, which ends or suspends the
    /// simulation (LRM 9.7); `None` for any other statement. Its `value`
    /// is the task's argument, read for its errors alone.
    pub control: Option<Control>,
}

/// One variable a `while` loop carries: a variable its body assigns, which
/// the test and the body read as the value current at each test (LRM 5.9.1).
#[derive(Debug, Clone, PartialEq)]
pub struct Carried {
    /// The node the condition and the body read the variable through.
    pub placeholder: NodeId,
    /// The value the variable has on entry to the loop.
    pub initial: NodeId,
    /// The value the variable has after one execution of the body.
    pub updated: NodeId,
}

/// A `while` loop: `while (condition) body`, executed as the LRM says, by
/// testing before each execution and exiting on a false test.
#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    /// The index of the first node of the loop: of its placeholders, of its
    /// condition when the condition reads one, and of its body. Every node
    /// from here up to the loop's own is evaluated again on each iteration.
    pub first: usize,
    /// The variables the body assigns, in the order of their placeholders.
    pub carried: Vec<Carried>,
    /// The first test, with the values the variables have on entry. Instance
    /// binding can use it before any loop-carried updates have executed.
    pub entry_condition: NodeId,
    /// The recurring test: the body runs while this is nonzero.
    pub condition: NodeId,
    /// The statements the condition executes, those of the functions it
    /// calls, in order: they run at every test, the failing one included.
    pub test_checks: Vec<StatementCheck>,
    /// The statements of the body in order, each executed when its guard,
    /// if it has one, is nonzero.
    pub checks: Vec<StatementCheck>,
}

impl Loop {
    /// Applies `operand` to every node the loop reads.
    pub fn each_operand(&self, mut operand: impl FnMut(NodeId)) {
        for carried in &self.carried {
            operand(carried.initial);
            operand(carried.updated);
        }
        operand(self.entry_condition);
        operand(self.condition);
        for check in self.test_checks.iter().chain(&self.checks) {
            check.guard.iter().copied().for_each(&mut operand);
            operand(check.value);
        }
    }
}

/// A value of the graph, or of a parameter: an integer, a real or a string
/// (LRM clause 3).
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A 32-bit two's complement integer (LRM 3.2).
    Integer(i32),
    Real(f64),
    String(String),
}

impl Value {
    /// The value as a real, converted as [`NodeKind::ToReal`] converts.
    pub fn to_real(&self) -> f64 {
        match self {
            Value::Integer(i) => f64::from(*i),
            Value::Real(x) => *x,
            Value::String(_) => f64::NAN,
        }
    }

    /// The type of the value.
    pub fn ty(&self) -> Type {
        match self {
            Value::Integer(_) => Type::Integer,
            Value::Real(_) => Type::Real,
            Value::String(_) => Type::String,
        }
    }

    /// The value as type `ty`, as the LRM converts on assignment (4.2.1):
    /// an integer becomes a real, a real becomes an integer by rounding
    /// half away from zero, and a string stays a string. `None` where no
    /// conversion exists (3.4.1) or the real does not fit an integer.
    pub fn convert(self, ty: Type) -> Option<Self> {
        match (self, ty) {
            (value, ty) if value.ty() == ty => Some(value),
            (Value::Integer(i), Type::Real) => Some(Value::Real(f64::from(i))),
            (Value::Real(x), Type::Integer) => {
                if !x.round().is_finite() {
                    return None;
                }
                i32::try_from(x.round() as i128).ok().map(Value::Integer)
            }
            _ => None,
        }
    }

    /// Whether the value is the zero a condition tests (LRM 4.2.12, 5.8.1).
    pub fn is_zero(&self) -> bool {
        match self {
            Value::Integer(i) => *i == 0,
            Value::Real(x) => *x == 0.0,
            Value::String(_) => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Integer(i) => write!(f, "{i}"),
            Value::Real(x) if x.is_nan() => f.write_str("nan"),
            Value::Real(x) if x.is_infinite() => write!(f, "{x}"),
            Value::Real(x) if x.fract() == 0.0 && x.abs() < 1e15 => write!(f, "{x:.1}"),
            Value::Real(x) => write!(f, "{x}"),
            Value::String(s) => write!(f, "\"{s}\""),
        }
    }
}

/// The type of a node: integer or real. A parameter can also be a string,
/// which is a [`Value`] and never a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Integer,
    Real,
    String,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Type::Integer => "integer",
            Type::Real => "real",
            Type::String => "string",
        })
    }
}

/// Boltzmann's constant and the elementary charge, the `k` and the `q` of
/// `$vt` (LRM 9.15: the thermal voltage `kT/q`).
///
/// The defaults are the values the LRM's `constants.vams` selects when no
/// `PHYSICAL_CONSTANTS_*` macro is defined (Annex D.2: `P_K_NIST1998` and
/// `P_Q_NIST1998`). An [`Inputs`] can carry others, as an oracle build
/// does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// Boltzmann's constant in J/K.
    pub boltzmann: f64,
    /// The elementary charge in C.
    pub charge: f64,
}

impl Default for Constants {
    fn default() -> Self {
        Self {
            boltzmann: 1.3806503e-23,
            charge: 1.602176462e-19,
        }
    }
}

/// An explicit input of the graph: a leaf the simulator supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Input {
    /// The potential of a branch, in the direction of its declaration or
    /// first reference: an index into [`Model::voltages`](crate::lower::Model::voltages).
    Voltage(usize),
    /// The value of a parameter: an index into
    /// [`Model::parameters`](crate::lower::Model::parameters).
    Parameter(usize),
    /// `$temperature`, in kelvin (LRM 9.15).
    Temperature,
    /// Whether the instance overrides the parameter at its index, as
    /// `$param_given` reads it (LRM 9.19): an integer, 0 or 1, that cannot
    /// change during a simulation.
    Given(usize),
    /// Whether the instance connects the port to a net, as
    /// `$port_connected` reads it (LRM 9.19): an integer, 0 or 1, fixed at
    /// elaboration. The index is the port's place in
    /// [`Model::ports`](crate::lower::Model::ports).
    Connected(usize),
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): a real that
    /// cannot change during a simulation.
    Mfactor,
    /// Whether the block is linearized for a time-dependent analysis
    /// (`Block::evaluate_dynamic` of the engine):
    /// an integer, 0 at the initial and operating points and 1 elsewhere. The
    /// equation of an [`idt`](crate::lower::Integral) selects on it; no source
    /// construct lowers to it.
    Dynamic,
    /// The flow of a branch the circuit solves for, a potential source's
    /// (LRM 5.6.1): an index into
    /// [`Model::unknowns`](crate::lower::Model::unknowns). It is the flow of
    /// one instance, before the multiplier, in the direction of the branch.
    Flow(usize),
}

/// The mathematical functions the graph evaluates (LRM 4.3, Tables 4-14 and
/// 4-15), with `$vt` (LRM 9.15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Function {
    Ln,
    Log10,
    Exp,
    Sqrt,
    Abs,
    Floor,
    Ceil,
    Min,
    Max,
    Pow,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Hypot,
    /// `$vt(t)`, the thermal voltage `k * t / q` at the temperature `t`.
    Vt,
}

/// Restricted domains of LRM Tables 4-14 and 4-15. Shared with emitted code.
#[derive(Debug, Clone, Copy)]
pub enum Domain {
    /// Positive arguments to logarithms.
    Positive,
    /// Nonnegative arguments to the square root.
    Nonnegative,
    /// Arguments from -1 through 1 for asin and acos.
    ClosedUnit,
    /// Arguments strictly between -1 and 1 for atanh.
    OpenUnit,
    /// Arguments at least 1 for acosh.
    AtLeastOne,
    /// Base and exponent pairs accepted by real powers, including `(0, 0)`.
    Power,
}

impl Domain {
    /// Whether the arguments give a domain error. Unary domains ignore `y`.
    pub fn excludes(self, x: f64, y: f64) -> bool {
        match self {
            Self::Positive => x <= 0.0,
            Self::Nonnegative => x < 0.0,
            Self::ClosedUnit => x.abs() > 1.0,
            Self::OpenUnit => x.abs() >= 1.0,
            Self::AtLeastOne => x < 1.0,
            Self::Power => !in_power_domain(x, y),
        }
    }
}

impl Function {
    pub(crate) fn domain(self) -> Option<Domain> {
        Some(match self {
            Self::Ln | Self::Log10 => Domain::Positive,
            Self::Sqrt => Domain::Nonnegative,
            Self::Asin | Self::Acos => Domain::ClosedUnit,
            Self::Acosh => Domain::AtLeastOne,
            Self::Atanh => Domain::OpenUnit,
            Self::Pow => Domain::Power,
            _ => return None,
        })
    }

    /// The number of arguments the function takes.
    pub fn arity(self) -> usize {
        match self {
            Function::Min | Function::Max | Function::Pow | Function::Atan2 | Function::Hypot => 2,
            _ => 1,
        }
    }

    /// The keyword or the system function that names it.
    pub fn name(self) -> &'static str {
        match self {
            Function::Ln => "ln",
            Function::Log10 => "log",
            Function::Exp => "exp",
            Function::Sqrt => "sqrt",
            Function::Abs => "abs",
            Function::Floor => "floor",
            Function::Ceil => "ceil",
            Function::Min => "min",
            Function::Max => "max",
            Function::Pow => "pow",
            Function::Sin => "sin",
            Function::Cos => "cos",
            Function::Tan => "tan",
            Function::Asin => "asin",
            Function::Acos => "acos",
            Function::Atan => "atan",
            Function::Atan2 => "atan2",
            Function::Sinh => "sinh",
            Function::Cosh => "cosh",
            Function::Tanh => "tanh",
            Function::Asinh => "asinh",
            Function::Acosh => "acosh",
            Function::Atanh => "atanh",
            Function::Hypot => "hypot",
            Function::Vt => "$vt",
        }
    }
}

/// What a node computes.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Input(Input),
    Integer(i32),
    Real(f64),
    Unary(UnaryOp, NodeId),
    Binary(BinaryOp, NodeId, NodeId),
    /// The signed branch terms of a net current or charge. Sum all terms
    /// before rounding, both for the value and for its derivative.
    NetSum(Vec<NodeId>),
    /// An integer as a real (LRM 4.2.1.2).
    ToReal(NodeId),
    /// A real as an integer, rounded to the nearest integer and away from
    /// zero at one half (LRM 4.2.1.1).
    ToInteger(NodeId),
    Call(Function, Vec<NodeId>),
    /// `then` when `condition` is nonzero, otherwise `otherwise`: the
    /// conditional operator (LRM 4.2.12) and the merge of an `if`.
    Select {
        condition: NodeId,
        then: NodeId,
        otherwise: NodeId,
    },
    /// `ddt(x)`, the time derivative of `x` (LRM 4.5.3).
    Ddt(NodeId),
    /// A variable carried through a `while` loop: at each test, the value
    /// the variable had on entry to the loop, or after the last executed
    /// iteration. It is the `index`th [`Carried`] of the [`Loop`](NodeKind::Loop)
    /// that lists it, and nothing but that loop's condition and body read it.
    Carried {
        index: usize,
    },
    /// `while (condition) body` (LRM 5.9.1). Its value is the number of
    /// iterations it executed at the operating point. It comes after its
    /// condition and its body, and runs them.
    Loop(Box<Loop>),
    /// The value of the `index`th carried variable of loop `of` after the
    /// loop exits: its entry value when the first test is false, else its
    /// value after the last iteration.
    LoopResult {
        of: NodeId,
        index: usize,
    },
    /// `$simparam(name [, fallback])` (LRM 9.15): the real value of the
    /// simulation parameter `name` names, or the `fallback` when the
    /// simulator supplies none and a fallback is written.
    Simparam {
        name: SimparamName,
        fallback: Option<NodeId>,
    },
    /// 1 when the simulator supplies no simulation parameter `name`, else
    /// 0: the derivative of a [`Simparam`](Self::Simparam) call selects the
    /// fallback's on it. No source construct lowers to it.
    SimparamAbsent {
        name: SimparamName,
    },
}

/// The simulation parameter a [`Simparam`](NodeKind::Simparam) call names.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimparamName {
    /// A string literal in the source.
    Literal(String),
    /// A string parameter, whose value at the operating point is the name.
    Parameter(usize),
}

impl NodeKind {
    /// Replaces operand IDs when lowering rebuilds the graph in dependency order.
    pub(crate) fn remap_operands(&mut self, mut remap: impl FnMut(NodeId) -> NodeId) {
        match self {
            Self::Input(_) | Self::Integer(_) | Self::Real(_) | Self::SimparamAbsent { .. } => {}
            Self::Unary(_, a) | Self::ToReal(a) | Self::ToInteger(a) | Self::Ddt(a) => {
                *a = remap(*a);
            }
            Self::Binary(_, a, b) => {
                *a = remap(*a);
                *b = remap(*b);
            }
            Self::Call(_, args) | Self::NetSum(args) => {
                for a in args {
                    *a = remap(*a);
                }
            }
            Self::Select {
                condition,
                then,
                otherwise,
            } => {
                *condition = remap(*condition);
                *then = remap(*then);
                *otherwise = remap(*otherwise);
            }
            Self::Simparam { fallback, .. } => *fallback = fallback.map(remap),
            Self::Carried { .. } => {}
            // `first` is a position rather than an operand: the caller moves
            // it with `Graph::set_loop_first`.
            Self::Loop(this) => {
                for carried in &mut this.carried {
                    carried.placeholder = remap(carried.placeholder);
                    carried.initial = remap(carried.initial);
                    carried.updated = remap(carried.updated);
                }
                this.entry_condition = remap(this.entry_condition);
                this.condition = remap(this.condition);
                for check in this.test_checks.iter_mut().chain(&mut this.checks) {
                    check.guard = check.guard.map(&mut remap);
                    check.value = remap(check.value);
                }
            }
            Self::LoopResult { of, .. } => *of = remap(*of),
        }
    }

    /// Applies `operand` to every node this one reads: for a `Select`,
    /// its condition and both arms, whether or not the value selects them.
    pub fn each_operand(&self, mut operand: impl FnMut(NodeId)) {
        match self {
            NodeKind::Input(_)
            | NodeKind::Integer(_)
            | NodeKind::Real(_)
            | NodeKind::SimparamAbsent { .. } => {}
            // A loop sets its carried variables before it reads the body.
            NodeKind::Carried { .. } => {}
            NodeKind::Unary(_, a)
            | NodeKind::ToReal(a)
            | NodeKind::ToInteger(a)
            | NodeKind::Ddt(a) => operand(*a),
            NodeKind::Simparam { fallback, .. } => fallback.iter().copied().for_each(operand),
            NodeKind::Binary(_, a, b) => {
                operand(*a);
                operand(*b);
            }
            NodeKind::Call(_, args) | NodeKind::NetSum(args) => {
                args.iter().copied().for_each(operand)
            }
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => {
                operand(*condition);
                operand(*then);
                operand(*otherwise);
            }
            NodeKind::Loop(this) => this.each_operand(operand),
            NodeKind::LoopResult { of, .. } => operand(*of),
        }
    }
}

/// One operation of the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    pub ty: Type,
    /// Whether the node's value cannot change during a simulation, as a
    /// literal or a parameter cannot: the condition the LRM asks for when
    /// an analog operator stands in a conditional statement (4.5.15).
    pub constant: bool,
    /// Whether a logical or conditional node may skip operands. An `if`
    /// merge always may. An expression containing an analog operator
    /// must evaluate every operand of the operation (LRM 4.2.3).
    pub short_circuit: bool,
    /// Where the construct the node lowers was written.
    pub site: Site,
}

/// A node's position in its [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(usize);

impl NodeId {
    /// The node at `index` in [`Graph::nodes`], which exists as long as the
    /// index is below [`Graph::len`].
    pub fn from_index(index: usize) -> Self {
        Self(index)
    }

    /// The node's index in [`Graph::nodes`].
    pub fn index(self) -> usize {
        self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "n{}", self.0)
    }
}

/// A typed expression graph in topological order.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    nodes: Vec<Node>,
    /// Decompositions of immutable nodes in this graph, keyed by source node.
    pub(crate) split_parts: HashMap<NodeId, FlowParts>,
}

impl PartialEq for Graph {
    fn eq(&self, other: &Self) -> bool {
        self.nodes == other.nodes
    }
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a node of type `ty`, after every node it reads. Its `constant`
    /// flag follows from its operands.
    pub fn push(&mut self, kind: NodeKind, ty: Type, site: Site) -> NodeId {
        let constant = match &kind {
            NodeKind::Input(Input::Voltage(_) | Input::Flow(_) | Input::Dynamic) => false,
            NodeKind::Input(_) | NodeKind::Integer(_) | NodeKind::Real(_) => true,
            NodeKind::Unary(_, a)
            | NodeKind::ToReal(a)
            | NodeKind::ToInteger(a)
            | NodeKind::Ddt(a) => self.nodes[a.0].constant,
            NodeKind::Binary(_, a, b) => self.nodes[a.0].constant && self.nodes[b.0].constant,
            NodeKind::Call(_, args) | NodeKind::NetSum(args) => {
                args.iter().all(|a| self.nodes[a.0].constant)
            }
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => {
                self.nodes[condition.0].constant
                    && self.nodes[then.0].constant
                    && self.nodes[otherwise.0].constant
            }
            NodeKind::Loop(this) => {
                let mut constant = true;
                this.each_operand(|operand| constant &= self.nodes[operand.0].constant);
                constant
            }
            NodeKind::LoopResult { of, .. } => self.nodes[of.0].constant,
            NodeKind::Carried { .. } => {
                unreachable!("a carried variable is pushed by `Graph::carried`")
            }
            // A simulation parameter can change during an analysis, as
            // gmin does under gmin stepping and as the iteration number
            // does at every step (LRM 4.5.14).
            NodeKind::Simparam { .. } | NodeKind::SimparamAbsent { .. } => false,
        };
        let short_circuit = matches!(
            kind,
            NodeKind::Binary(BinaryOp::LogicalAnd | BinaryOp::LogicalOr, _, _)
                | NodeKind::Select { .. }
        );
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            kind,
            ty,
            constant,
            short_circuit,
            site,
        });
        id
    }

    /// A temporary real whose dependencies are resolved after lowering all
    /// statements. It is neither a literal nor an instance constant during
    /// lowering, and is replaced before the graph is published.
    pub(crate) fn unresolved_real(&mut self, site: &Site) -> NodeId {
        let zero = self.real(0.0, site.clone());
        let id = self.push(
            NodeKind::Unary(UnaryOp::Plus, zero),
            Type::Real,
            site.clone(),
        );
        self.nodes[id.index()].constant = false;
        id
    }

    /// The current or charge at one net, from its already signed branch terms.
    pub(crate) fn net_sum(&mut self, terms: Vec<NodeId>, site: &Site) -> Option<NodeId> {
        let kind = match terms[..] {
            [] => return None,
            [only] => return Some(only),
            [a, b] => NodeKind::Binary(BinaryOp::Add, a, b),
            _ => NodeKind::NetSum(terms),
        };
        Some(self.push(kind, Type::Real, site.clone()))
    }

    /// Drops every node from index `len` on. No remaining node reads one of
    /// them, since a node comes after the nodes it reads: the placeholders,
    /// condition and body of a loop come before its [`Loop`](NodeKind::Loop)
    /// node, which comes before its results.
    pub(crate) fn truncate(&mut self, len: usize) {
        self.nodes.truncate(len);
    }

    /// Enforce eager evaluation for a source expression containing an
    /// analog operator. Variable references and statement merges are
    /// expression boundaries, so the lowerer supplies this distinction.
    pub(crate) fn require_all_operands(&mut self, id: NodeId) {
        self.nodes[id.0].short_circuit = false;
    }

    /// Moves the start of the loop at `id`, after lowering has rebuilt the
    /// graph.
    pub(crate) fn set_loop_first(&mut self, id: NodeId, first: usize) {
        if let NodeKind::Loop(this) = &mut self.nodes[id.0].kind {
            this.first = first;
        }
    }

    /// A variable carried through a loop, the `index`th of the loop that
    /// lists it: of type `ty`, and `constant` when the value it enters the
    /// loop with cannot change during a simulation.
    pub(crate) fn carried(&mut self, index: usize, ty: Type, constant: bool, site: Site) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            kind: NodeKind::Carried { index },
            ty,
            constant,
            short_circuit: false,
            site,
        });
        id
    }

    /// An integer constant.
    pub fn integer(&mut self, value: i32, site: Site) -> NodeId {
        self.push(NodeKind::Integer(value), Type::Integer, site)
    }

    /// A real constant.
    pub fn real(&mut self, value: f64, site: Site) -> NodeId {
        self.push(NodeKind::Real(value), Type::Real, site)
    }

    /// An input of type `ty`.
    pub fn input(&mut self, input: Input, ty: Type, site: Site) -> NodeId {
        let ty = match input {
            Input::Voltage(_) | Input::Flow(_) | Input::Temperature | Input::Mfactor => Type::Real,
            Input::Given(_) | Input::Connected(_) | Input::Dynamic => Type::Integer,
            Input::Parameter(_) => ty,
        };
        self.push(NodeKind::Input(input), ty, site)
    }

    /// The node `id`, or `None` when the graph has no such node.
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.0)
    }

    /// The node `id`, which exists as long as it came from [`Graph::push`].
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }

    /// The value of a node that is a literal, through a conversion of an
    /// integer literal.
    pub(crate) fn numeric_literal(&self, id: NodeId) -> Option<f64> {
        match &self.node(id).kind {
            NodeKind::Real(x) => Some(*x),
            NodeKind::Integer(i) => Some(f64::from(*i)),
            NodeKind::ToReal(a) => match &self.node(*a).kind {
                NodeKind::Integer(i) => Some(f64::from(*i)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The base and exponent of either spelling of a real power.
    pub(crate) fn power_operands(&self, id: NodeId) -> Option<(NodeId, NodeId)> {
        match &self.node(id).kind {
            NodeKind::Binary(BinaryOp::Power, x, y) if self.node(id).ty == Type::Real => {
                Some((*x, *y))
            }
            NodeKind::Call(Function::Pow, args) => Some((args[0], args[1])),
            _ => None,
        }
    }

    /// Every node, in order.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Whether each node is one of `roots`, or, recursively, an operand
    /// of one: the condition and both arms of a select included. Use an
    /// explicit stack because a chain of assignments can be arbitrarily
    /// deep.
    pub(crate) fn reachable(&self, roots: impl IntoIterator<Item = NodeId>) -> Vec<bool> {
        self.reachable_with(roots, |id, stack| {
            self.node(id)
                .kind
                .each_operand(|operand| stack.push(operand));
        })
    }

    /// Walk a caller's dependency edges, visiting each reachable node once.
    /// During emission, a loop needs only the carried values and statement
    /// checks that can affect an evaluation.
    pub(crate) fn reachable_with(
        &self,
        roots: impl IntoIterator<Item = NodeId>,
        mut dependencies: impl FnMut(NodeId, &mut Vec<NodeId>),
    ) -> Vec<bool> {
        let mut reached = vec![false; self.len()];
        let mut stack: Vec<NodeId> = roots.into_iter().collect();
        while let Some(node) = stack.pop() {
            if reached[node.index()] {
                continue;
            }
            reached[node.index()] = true;
            dependencies(node, &mut stack);
        }
        reached
    }

    /// Whether each node is a `ddt` or reads one, directly or through an
    /// operand. Operands precede their users, so one pass in index order
    /// settles it.
    pub(crate) fn reads_ddt(&self) -> Vec<bool> {
        let mut reads = Vec::with_capacity(self.len());
        for node in &self.nodes {
            let mut read = matches!(node.kind, NodeKind::Ddt(_));
            node.kind
                .each_operand(|operand| read |= reads[operand.index()]);
            reads.push(read);
        }
        reads
    }

    /// The value of every node at the operating point `inputs`, including
    /// inactive arms and unused defaults. For just the model outputs use
    /// [`Model::operating_point`](crate::lower::Model::operating_point).
    ///
    /// A loop runs here as it does in the model, and the nodes of its body
    /// then show the values they take at the exit test, with the carried
    /// variables at the values they leave the loop with: a body that leaves
    /// its domain there is an error of this inspection only, as an unselected
    /// arm of a `Select` is, and a loop that exceeds
    /// [`MAX_LOOP_ITERATIONS`] is one too.
    pub fn evaluate(&self, inputs: &Inputs<'_>) -> Result<Vec<Value>, EvalError> {
        Ok(self.inspect(inputs, None)?.0)
    }

    /// The value of every node, and along `direction` the derivative of
    /// every real node, with every operand evaluated as this graph's
    /// inspection does: in index order, inactive arms included, and each
    /// loop run when its first node is reached.
    pub(crate) fn inspect(
        &self,
        inputs: &Inputs<'_>,
        direction: Option<Vec<f64>>,
    ) -> Result<(Vec<Value>, Vec<Slope>), EvalError> {
        let mut evaluation = Evaluation {
            graph: self,
            values: vec![None; self.len()],
            direction,
            slopes: vec![Slope::default(); self.len()],
            eager: true,
            exits: HashMap::new(),
        };
        // Loops whose body starts at each index, outermost first: the one
        // with the later node encloses the other when both start together.
        let mut starts: Vec<(usize, NodeId)> = Vec::new();
        for (index, node) in self.nodes.iter().enumerate() {
            if let NodeKind::Loop(this) = &node.kind {
                starts.push((this.first, NodeId(index)));
            }
        }
        starts.sort_unstable_by_key(|(first, id)| (*first, std::cmp::Reverse(*id)));
        for index in 0..self.len() {
            while starts.first().is_some_and(|(first, _)| *first == index) {
                let (_, id) = starts.remove(0);
                evaluation.read(id, inputs)?;
            }
            let id = NodeId(index);
            if evaluation.values[index].is_none() {
                evaluation.read(id, inputs)?;
            }
        }
        let values = evaluation
            .values
            .into_iter()
            .map(|value| value.expect("every node inspected"))
            .collect();
        Ok((values, evaluation.slopes))
    }

    /// Cache only completed nodes. Parameter expressions can share this
    /// cache as binding progresses because they read only earlier parameters.
    pub(crate) fn evaluation(&self) -> Evaluation<'_> {
        Evaluation {
            graph: self,
            values: vec![None; self.len()],
            direction: None,
            slopes: Vec::new(),
            eager: false,
            exits: HashMap::new(),
        }
    }

    /// A demand-driven evaluation that also takes the derivative of every
    /// node it reads along `direction`, whose entry `k` is the rate of
    /// change of voltage input `k`. A voltage input the direction does not
    /// name does not change. Reading a node that reads `ddt` is an error.
    pub(crate) fn differentiation(&self, direction: Vec<f64>) -> Evaluation<'_> {
        Evaluation {
            graph: self,
            values: vec![None; self.len()],
            direction: Some(direction),
            slopes: vec![Slope::default(); self.len()],
            eager: false,
            exits: HashMap::new(),
        }
    }

    pub(crate) fn evaluate_node<'a>(
        &self,
        node: &Node,
        get: impl Fn(NodeId) -> &'a Value,
        inputs: &Inputs<'_>,
        id: NodeId,
    ) -> Result<Value, EvalError> {
        let value = |id| get(id).clone();
        let real = |id| get(id).to_real();
        let integer = |id| match get(id) {
            Value::Integer(i) => *i,
            other => other.to_real() as i32,
        };
        let result = match &node.kind {
            NodeKind::Input(Input::Voltage(index)) => Value::Real(
                inputs
                    .voltages
                    .get(*index)
                    .copied()
                    .ok_or(EvalError::MissingInput(id))?,
            ),
            NodeKind::Input(Input::Flow(index)) => Value::Real(
                inputs
                    .flows
                    .get(*index)
                    .copied()
                    .ok_or(EvalError::MissingInput(id))?,
            ),
            NodeKind::Input(Input::Parameter(index)) => inputs
                .parameters
                .get(*index)
                .cloned()
                .ok_or(EvalError::MissingInput(id))?,
            NodeKind::Input(Input::Temperature) => Value::Real(inputs.temperature),
            NodeKind::Input(Input::Mfactor) => Value::Real(inputs.mfactor),
            // The interpreter gives the operating point.
            NodeKind::Input(Input::Dynamic) => Value::Integer(0),
            NodeKind::Input(Input::Given(index)) => Value::Integer(i32::from(
                inputs.given.get(*index).copied().unwrap_or(false),
            )),
            NodeKind::Input(Input::Connected(index)) => Value::Integer(i32::from(
                inputs.connected.get(*index).copied().unwrap_or(true),
            )),
            NodeKind::SimparamAbsent { name } => {
                let name = match name {
                    SimparamName::Literal(name) => Ok(name.as_str()),
                    SimparamName::Parameter(index) => match inputs.parameters.get(*index) {
                        Some(Value::String(name)) => Ok(name.as_str()),
                        _ => Err(EvalError::MissingInput(id)),
                    },
                }?;
                let supplied = inputs.simparams.iter().any(|found| found.name == name);
                Value::Integer(i32::from(!supplied))
            }
            NodeKind::Simparam { name, fallback } => {
                let name = match name {
                    SimparamName::Literal(name) => Ok(name.as_str()),
                    SimparamName::Parameter(index) => match inputs.parameters.get(*index) {
                        Some(Value::String(name)) => Ok(name.as_str()),
                        _ => Err(EvalError::MissingInput(id)),
                    },
                }?;
                match inputs.simparams.iter().find(|found| found.name == name) {
                    Some(found) => Value::Real(found.value),
                    None => match fallback {
                        Some(fallback) => value(*fallback),
                        None => {
                            return Err(EvalError::MissingSimparam {
                                node: id,
                                name: name.to_owned(),
                            })
                        }
                    },
                }
            }
            NodeKind::NetSum(terms) => {
                Value::Real(crate::diff::terminal_sum(terms.iter().copied().map(real)))
            }
            NodeKind::Integer(i) => Value::Integer(*i),
            NodeKind::Real(x) => Value::Real(*x),
            NodeKind::ToReal(a) => Value::Real(real(*a)),
            NodeKind::ToInteger(a) => {
                let rounded = real(*a).round();
                if !rounded.is_finite() {
                    return Err(EvalError::RealOutOfRange(*a));
                }
                Value::Integer(
                    i32::try_from(rounded as i128).map_err(|_| EvalError::RealOutOfRange(*a))?,
                )
            }
            NodeKind::Unary(op, a) => match op {
                UnaryOp::Plus => value(*a),
                UnaryOp::Minus => match value(*a) {
                    Value::Integer(i) => Value::Integer(i.wrapping_neg()),
                    value => Value::Real(-value.to_real()),
                },
                UnaryOp::LogicalNot => Value::Integer(i32::from(value(*a).is_zero())),
                UnaryOp::BitwiseNot => Value::Integer(!integer(*a)),
                UnaryOp::ReductionAnd => Value::Integer(i32::from(integer(*a) == -1)),
                UnaryOp::ReductionNand => Value::Integer(i32::from(integer(*a) != -1)),
                UnaryOp::ReductionOr => Value::Integer(i32::from(integer(*a) != 0)),
                UnaryOp::ReductionNor => Value::Integer(i32::from(integer(*a) == 0)),
                UnaryOp::ReductionXor => Value::Integer((integer(*a).count_ones() % 2) as i32),
                UnaryOp::ReductionXnor => {
                    Value::Integer(i32::from(integer(*a).count_ones() % 2 == 0))
                }
            },
            // The traversal has already required both operands for an eager
            // logical expression. A short-circuited operand has no value.
            NodeKind::Binary(op @ (BinaryOp::LogicalAnd | BinaryOp::LogicalOr), a, b) => {
                let result =
                    decided_logical_value(*op, get(*a)).unwrap_or_else(|| !get(*b).is_zero());
                Value::Integer(i32::from(result))
            }
            NodeKind::Binary(op, a, b) => match (get(*a), get(*b)) {
                (Value::Integer(x), Value::Integer(y)) => Value::Integer(match op {
                    BinaryOp::Power if *y >= 0 => x.wrapping_pow(*y as u32),
                    BinaryOp::Power => match *x {
                        0 => return Err(EvalError::DivideByZero(*a)),
                        1 => 1,
                        -1 if y % 2 == 0 => 1,
                        -1 => -1,
                        _ => 0,
                    },
                    BinaryOp::Multiply => x.wrapping_mul(*y),
                    BinaryOp::Divide | BinaryOp::Modulo if *y == 0 => {
                        return Err(EvalError::DivideByZero(*a));
                    }
                    BinaryOp::Divide => x.wrapping_div(*y),
                    BinaryOp::Modulo => x.wrapping_rem(*y),
                    BinaryOp::Add => x.wrapping_add(*y),
                    BinaryOp::Subtract => x.wrapping_sub(*y),
                    // Shift counts are unsigned. Shifting out all 32 bits
                    // leaves only the fill bits (zero for logical shifts).
                    BinaryOp::ShiftLeft | BinaryOp::ArithmeticShiftLeft => {
                        x.checked_shl(*y as u32).unwrap_or(0)
                    }
                    BinaryOp::ShiftRight => (*x as u32).checked_shr(*y as u32).unwrap_or(0) as i32,
                    BinaryOp::ArithmeticShiftRight => x >> (*y as u32).min(31),
                    BinaryOp::Less => i32::from(x < y),
                    BinaryOp::LessEqual => i32::from(x <= y),
                    BinaryOp::Greater => i32::from(x > y),
                    BinaryOp::GreaterEqual => i32::from(x >= y),
                    BinaryOp::Equal | BinaryOp::CaseEqual => i32::from(x == y),
                    BinaryOp::NotEqual | BinaryOp::CaseNotEqual => i32::from(x != y),
                    BinaryOp::BitwiseAnd => x & y,
                    BinaryOp::BitwiseXor => x ^ y,
                    BinaryOp::BitwiseXnor => !(x ^ y),
                    BinaryOp::BitwiseOr => x | y,
                    BinaryOp::LogicalAnd | BinaryOp::LogicalOr => {
                        unreachable!("the logical operators are evaluated above")
                    }
                }),
                _ => match op {
                    BinaryOp::Power if !in_power_domain(real(*a), real(*b)) => {
                        return Err(EvalError::Domain(id));
                    }
                    BinaryOp::Modulo if real(*b) == 0.0 => {
                        return Err(EvalError::Domain(id));
                    }
                    BinaryOp::Power => Value::Real(real(*a).powf(real(*b))),
                    BinaryOp::Multiply => Value::Real(real(*a) * real(*b)),
                    BinaryOp::Divide => Value::Real(real(*a) / real(*b)),
                    BinaryOp::Modulo => {
                        // LRM 4.2.4: subtract the product using the
                        // quotient rounded toward zero.
                        let (x, y) = (real(*a), real(*b));
                        Value::Real(x - (x / y).trunc() * y)
                    }
                    BinaryOp::Add => Value::Real(real(*a) + real(*b)),
                    BinaryOp::Subtract => Value::Real(real(*a) - real(*b)),
                    BinaryOp::Less => Value::Integer(i32::from(real(*a) < real(*b))),
                    BinaryOp::LessEqual => Value::Integer(i32::from(real(*a) <= real(*b))),
                    BinaryOp::Greater => Value::Integer(i32::from(real(*a) > real(*b))),
                    BinaryOp::GreaterEqual => Value::Integer(i32::from(real(*a) >= real(*b))),
                    BinaryOp::Equal => Value::Integer(i32::from(real(*a) == real(*b))),
                    BinaryOp::NotEqual => Value::Integer(i32::from(real(*a) != real(*b))),
                    BinaryOp::LogicalAnd | BinaryOp::LogicalOr => {
                        unreachable!("the logical operators are evaluated above")
                    }
                    BinaryOp::ShiftLeft
                    | BinaryOp::ShiftRight
                    | BinaryOp::ArithmeticShiftLeft
                    | BinaryOp::ArithmeticShiftRight
                    | BinaryOp::CaseEqual
                    | BinaryOp::CaseNotEqual
                    | BinaryOp::BitwiseAnd
                    | BinaryOp::BitwiseXor
                    | BinaryOp::BitwiseXnor
                    | BinaryOp::BitwiseOr => return Err(EvalError::Unsupported(*a)),
                },
            },
            NodeKind::Call(function, args) => {
                let x = |index: usize| real(args[index]);
                let integers = || match (get(args[0]), get(args[1])) {
                    (Value::Integer(x), Value::Integer(y)) => Some((*x, *y)),
                    _ => None,
                };
                if let Some(domain) = function.domain() {
                    let y = args.get(1).map(|&arg| real(arg)).unwrap_or(0.0);
                    if domain.excludes(x(0), y) {
                        return Err(EvalError::Domain(id));
                    }
                }
                match function {
                    Function::Ln => Value::Real(x(0).ln()),
                    Function::Log10 => Value::Real(x(0).log10()),
                    Function::Exp => Value::Real(x(0).exp()),
                    Function::Sqrt => Value::Real(x(0).sqrt()),
                    Function::Abs => match get(args[0]) {
                        Value::Integer(i) => Value::Integer(i.wrapping_abs()),
                        _ => Value::Real(x(0).abs()),
                    },
                    Function::Floor => Value::Real(x(0).floor()),
                    Function::Ceil => Value::Real(x(0).ceil()),
                    // LRM 4.3.1 selects the second operand on a tie or
                    // an unordered real comparison.
                    Function::Min => match integers() {
                        Some((x, y)) => Value::Integer(x.min(y)),
                        None => {
                            let (left, right) = (x(0), x(1));
                            Value::Real(if left < right { left } else { right })
                        }
                    },
                    Function::Max => match integers() {
                        Some((x, y)) => Value::Integer(x.max(y)),
                        None => {
                            let (left, right) = (x(0), x(1));
                            Value::Real(if left > right { left } else { right })
                        }
                    },
                    Function::Pow => Value::Real(x(0).powf(x(1))),
                    Function::Sin => Value::Real(x(0).sin()),
                    Function::Cos => Value::Real(x(0).cos()),
                    Function::Tan => Value::Real(x(0).tan()),
                    Function::Asin => Value::Real(x(0).asin()),
                    Function::Acos => Value::Real(x(0).acos()),
                    Function::Atan => Value::Real(x(0).atan()),
                    // LRM Table 4-15: zero when both arguments are zero,
                    // whatever their signs.
                    Function::Atan2 if x(0) == 0.0 && x(1) == 0.0 => Value::Real(0.0),
                    Function::Atan2 => Value::Real(x(0).atan2(x(1))),
                    Function::Sinh => Value::Real(x(0).sinh()),
                    Function::Cosh => Value::Real(x(0).cosh()),
                    Function::Tanh => Value::Real(x(0).tanh()),
                    Function::Asinh => Value::Real(x(0).asinh()),
                    Function::Acosh => Value::Real(x(0).acosh()),
                    Function::Atanh => Value::Real(x(0).atanh()),
                    Function::Hypot => Value::Real(x(0).hypot(x(1))),
                    Function::Vt => {
                        Value::Real(inputs.constants.boltzmann * x(0) / inputs.constants.charge)
                    }
                }
            }
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => {
                if get(*condition).is_zero() {
                    value(*otherwise)
                } else {
                    value(*then)
                }
            }
            NodeKind::Ddt(_) => Value::Real(0.0),
            // A loop sets its carried variables before it reads its body,
            // and its results when it exits.
            NodeKind::Carried { .. } | NodeKind::Loop(_) | NodeKind::LoopResult { .. } => {
                unreachable!("a node of a loop is evaluated by the loop")
            }
        };
        // The next operation dispatches on the value's type. Reject a
        // mismatched input or operation here, at the node that produced it.
        if result.ty() != node.ty {
            return Err(EvalError::TypeMismatch(id));
        }
        Ok(result)
    }
}

/// The logical result when the left operand alone decides it.
fn decided_logical_value(op: BinaryOp, left: &Value) -> Option<bool> {
    match op {
        BinaryOp::LogicalAnd if left.is_zero() => Some(false),
        BinaryOp::LogicalOr if !left.is_zero() => Some(true),
        _ => None,
    }
}

/// LRM Table 4-14, extended to accept `pow(0, 0) = 1` as in the ngspice
/// oracle. Both real power operations use this domain.
fn in_power_domain(x: f64, y: f64) -> bool {
    if x == 0.0 {
        y >= 0.0
    } else {
        x > 0.0 || y.fract() == 0.0 || x.is_nan()
    }
}

/// A demand-driven evaluation for one set of inputs. Use an explicit
/// stack because a chain of assignments can be arbitrarily deep. With a
/// direction it is also a forward-mode differentiation
/// ([`diff`](crate::diff)).
pub(crate) struct Evaluation<'a> {
    graph: &'a Graph,
    values: Vec<Option<Value>>,
    /// The direction of the voltage inputs each node is differentiated
    /// along, or `None` to evaluate values only.
    direction: Option<Vec<f64>>,
    /// The derivative of each node read so far along `direction`.
    slopes: Vec<Slope>,
    /// Whether every operand is read, as [`Graph::evaluate`] does, or only
    /// those the selected path reads, as [`Model::operating_point`] does.
    eager: bool,
    /// The value, and the derivative when there is a direction, of each
    /// carried variable at the exit of every loop that has run, by loop node.
    exits: HashMap<NodeId, Vec<(Value, Option<Slope>)>>,
}

impl Evaluation<'_> {
    pub(crate) fn read(&mut self, root: NodeId, inputs: &Inputs<'_>) -> Result<Value, EvalError> {
        let mut stack = vec![root];
        while let Some(&id) = stack.last() {
            if self.values[id.0].is_some() {
                stack.pop();
                continue;
            }
            let node = self.graph.node(id);
            let missing = |id: &NodeId| self.values[id.0].is_none();
            let short = node.short_circuit && !self.eager;
            let next = match &node.kind {
                NodeKind::Unary(_, a) | NodeKind::ToReal(a) | NodeKind::ToInteger(a) => Some(*a),
                NodeKind::Binary(op, a, b) => match &self.values[a.0] {
                    None => Some(*a),
                    Some(left) if short && decided_logical_value(*op, left).is_some() => None,
                    Some(_) => Some(*b),
                },
                NodeKind::Call(_, args) | NodeKind::NetSum(args) => {
                    // Schedule all missing operands in evaluation order. A
                    // net can have arbitrarily many incident branches.
                    let depth = stack.len();
                    stack.extend(args.iter().rev().copied().filter(missing));
                    if stack.len() > depth {
                        continue;
                    }
                    None
                }
                NodeKind::Select {
                    condition,
                    then,
                    otherwise,
                } if !short => [*condition, *then, *otherwise].into_iter().find(missing),
                NodeKind::Select {
                    condition,
                    then,
                    otherwise,
                } => Some(match &self.values[condition.0] {
                    None => *condition,
                    Some(value) if value.is_zero() => *otherwise,
                    Some(_) => *then,
                }),
                // At an operating point ddt is zero, but its argument is still
                // evaluated, and can be in error (LRM 4.5.3).
                NodeKind::Ddt(a) => Some(*a),
                // A loop is run as a unit when it is reached.
                NodeKind::Loop(_) => {
                    stack.pop();
                    self.run_loop(id, inputs)?;
                    continue;
                }
                NodeKind::LoopResult { of, index } => {
                    if self.values[of.0].is_none() {
                        Some(*of)
                    } else {
                        let (value, slope) = self.exits[of][*index].clone();
                        self.values[id.0] = Some(value);
                        if let Some(slope) = slope {
                            self.slopes[id.0] = slope;
                        }
                        stack.pop();
                        continue;
                    }
                }
                // The loop sets each carried variable before it reads
                // anything that reads it.
                NodeKind::Carried { .. } => {
                    unreachable!("a loop sets its carried variables before it reads the body")
                }
                // The fallback is evaluated whether or not the simulator
                // supplies the parameter, so an error in it is reported.
                NodeKind::Simparam { fallback, .. } => *fallback,
                NodeKind::Input(_)
                | NodeKind::Integer(_)
                | NodeKind::Real(_)
                | NodeKind::SimparamAbsent { .. } => None,
            };
            if let Some(dependency) = next.filter(missing) {
                stack.push(dependency);
                continue;
            }
            let get = |id: NodeId| self.values[id.0].as_ref().expect("evaluated operand");
            let value = self.graph.evaluate_node(node, get, inputs, id)?;
            if let Some(direction) = &self.direction {
                let slope = |id: NodeId| &self.slopes[id.0];
                let slope = crate::diff::slope_node(
                    self.graph,
                    &value,
                    |id| self.values[id.0].as_ref(),
                    slope,
                    direction,
                    inputs,
                    id,
                )?;
                self.slopes[id.0] = slope;
            }
            self.values[id.0] = Some(value);
            stack.pop();
        }
        Ok(self.values[root.0].clone().expect("evaluated root"))
    }

    /// The derivative of `root` along the direction of a
    /// [`differentiation`](Graph::differentiation), which reads every node
    /// on the way as [`read`](Self::read) does, so an unselected arm is
    /// never differentiated.
    pub(crate) fn tangent(&mut self, root: NodeId, inputs: &Inputs<'_>) -> Result<f64, EvalError> {
        self.read(root, inputs)?;
        debug_assert!(self.direction.is_some(), "a derivative needs a direction");
        Ok(self.slopes[root.0].value())
    }

    /// Executes the statements of a loop whose guard is nonzero.
    fn run_checks(
        &mut self,
        checks: &[StatementCheck],
        inputs: &Inputs<'_>,
    ) -> Result<(), EvalError> {
        for check in checks {
            if let Some(guard) = check.guard {
                if self.read(guard, inputs)?.is_zero() {
                    continue;
                }
            }
            let value = self.read(check.value, inputs)?;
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
        Ok(())
    }

    /// Runs the loop `id` as the LRM says (5.9.1): test the condition, run
    /// the body while it is true, exit when it is false. Each carried
    /// variable enters with its initial value and leaves each iteration
    /// with its updated one. The nodes of the body are evaluated again on
    /// every iteration, with the derivatives along the direction, so the
    /// derivative of a result is the chain rule over the iterations that
    /// ran: it is the derivative of the loop where a small change of the
    /// inputs leaves the number of iterations unchanged.
    fn run_loop(&mut self, id: NodeId, inputs: &Inputs<'_>) -> Result<(), EvalError> {
        let NodeKind::Loop(this) = &self.graph.node(id).kind else {
            unreachable!("a loop node");
        };
        let slopes = self.direction.is_some();
        let mut current = Vec::with_capacity(this.carried.len());
        for carried in &this.carried {
            self.read(carried.initial, inputs)?;
            current.push((
                self.values[carried.initial.0]
                    .clone()
                    .expect("the initial value"),
                slopes.then(|| self.slopes[carried.initial.0].clone()),
            ));
        }
        let mut count: usize = 0;
        loop {
            // Everything the body computes is the previous iteration's until
            // it is read again.
            for value in &mut self.values[this.first..id.index()] {
                *value = None;
            }
            if slopes {
                for slope in &mut self.slopes[this.first..id.index()] {
                    *slope = Slope::default();
                }
            }
            for (carried, (value, slope)) in this.carried.iter().zip(&current) {
                self.values[carried.placeholder.0] = Some(value.clone());
                if let Some(slope) = slope {
                    self.slopes[carried.placeholder.0] = slope.clone();
                }
            }
            self.run_checks(&this.test_checks, inputs)?;
            if self.read(this.condition, inputs)?.is_zero() {
                break;
            }
            if count >= MAX_LOOP_ITERATIONS {
                return Err(EvalError::IterationBound {
                    node: id,
                    span: self.graph.node(id).site.start,
                });
            }
            self.run_checks(&this.checks, inputs)?;
            let mut next = Vec::with_capacity(this.carried.len());
            for carried in &this.carried {
                self.read(carried.updated, inputs)?;
                next.push((
                    self.values[carried.updated.0]
                        .clone()
                        .expect("the updated value"),
                    slopes.then(|| self.slopes[carried.updated.0].clone()),
                ));
            }
            current = next;
            count += 1;
        }
        self.exits.insert(id, current);
        self.values[id.0] = Some(Value::Integer(i32::try_from(count).unwrap_or(i32::MAX)));
        if slopes {
            self.slopes[id.0] = Slope::default();
        }
        Ok(())
    }
}

impl fmt::Display for Graph {
    /// One node per line: `n0 = V0`, `n3 = (* n1 n2)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, node) in self.nodes.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
            }
            write!(f, "n{index} = ")?;
            write_node(&node.kind, f)?;
        }
        Ok(())
    }
}

fn write_node(kind: &NodeKind, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match kind {
        NodeKind::Input(Input::Voltage(index)) => write!(f, "V{index}"),
        NodeKind::Input(Input::Parameter(index)) => write!(f, "P{index}"),
        NodeKind::Input(Input::Temperature) => f.write_str("$temperature"),
        NodeKind::Input(Input::Mfactor) => f.write_str("$mfactor"),
        NodeKind::Input(Input::Dynamic) => f.write_str("(dynamic)"),
        NodeKind::Input(Input::Flow(index)) => write!(f, "I{index}"),
        NodeKind::Input(Input::Given(index)) => write!(f, "($param_given P{index})"),
        NodeKind::Input(Input::Connected(index)) => write!(f, "($port_connected {index})"),
        NodeKind::Simparam { name, fallback } => {
            write!(f, "($simparam")?;
            match name {
                SimparamName::Literal(name) => write!(f, " {name:?}")?,
                SimparamName::Parameter(index) => write!(f, " P{index}")?,
            }
            if let Some(fallback) = fallback {
                write!(f, " {fallback}")?;
            }
            f.write_str(")")
        }
        NodeKind::SimparamAbsent { name } => match name {
            SimparamName::Literal(name) => write!(f, "($simparam_absent {name:?})"),
            SimparamName::Parameter(index) => write!(f, "($simparam_absent P{index})"),
        },
        NodeKind::Integer(i) => write!(f, "{i}"),
        NodeKind::Real(x) => write!(f, "{x:?}"),
        NodeKind::Unary(op, a) => write!(f, "({} {a})", op.symbol()),
        NodeKind::Binary(op, a, b) => write!(f, "({} {a} {b})", op.symbol()),
        NodeKind::ToReal(a) => write!(f, "(to_real {a})"),
        NodeKind::ToInteger(a) => write!(f, "(to_integer {a})"),
        NodeKind::Call(_, args) | NodeKind::NetSum(args) => {
            let name = if let NodeKind::Call(function, _) = kind {
                function.name()
            } else {
                "net_sum"
            };
            write!(f, "({name}")?;
            for a in args {
                write!(f, " {a}")?;
            }
            f.write_str(")")
        }
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } => write!(f, "(?: {condition} {then} {otherwise})"),
        NodeKind::Ddt(a) => write!(f, "(ddt {a})"),
        NodeKind::Carried { index } => write!(f, "(carried {index})"),
        NodeKind::Loop(this) => {
            write!(f, "(while {}", this.condition)?;
            for carried in &this.carried {
                write!(f, " {}", carried.updated)?;
            }
            f.write_str(")")
        }
        NodeKind::LoopResult { of, index } => write!(f, "(after {of} {index})"),
    }
}

/// A reached branch assignment must be finite (LRM 7.3.2.1).
pub(crate) fn finite_flow(value: Value, node: NodeId, span: Span) -> Result<Value, EvalError> {
    if value.to_real().is_finite() {
        Ok(value)
    } else {
        Err(EvalError::NonFiniteFlow { node, span })
    }
}

/// The inputs of a graph at one operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct Inputs<'a> {
    /// The potential inputs in the order of [`Model::voltages`](crate::lower::Model::voltages).
    pub voltages: &'a [f64],
    /// The flow inputs in the order of [`Model::unknowns`](crate::lower::Model::unknowns):
    /// empty for a model that has none.
    pub flows: &'a [f64],
    /// The value of each parameter of the model, in the model's order.
    pub parameters: &'a [Value],
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// The `k` and the `q` of `$vt`.
    pub constants: Constants,
    /// Whether the instance overrides each parameter, in the model's
    /// order: what `$param_given` reads (LRM 9.19). A parameter the slice
    /// does not name keeps its default.
    pub given: &'a [bool],
    /// Whether the instance connects each port to a net, in the order of
    /// [`Model::ports`](crate::lower::Model::ports): what `$port_connected`
    /// reads (LRM 9.19). A port the slice does not name counts as
    /// connected, as a terminal of a block always connects to a node.
    pub connected: &'a [bool],
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one
    /// instance.
    pub mfactor: f64,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name.
    pub simparams: &'a [Simparam],
}

/// A simulation parameter, as a simulator supplies it to [`Inputs`]: the
/// real value `$simparam` returns for its name (LRM 9.15).
#[derive(Debug, Clone, PartialEq)]
pub struct Simparam {
    /// The name, as written in `$simparam`.
    pub name: String,
    /// The value; a simulator converts an integer parameter to a real.
    pub value: f64,
}

impl<'a> Inputs<'a> {
    /// The inputs at `temperature` with the default [`Constants`]: no
    /// parameter overridden, every port connected, a multiplier of one and
    /// no simulation parameter.
    pub fn new(voltages: &'a [f64], parameters: &'a [Value], temperature: f64) -> Self {
        Self {
            voltages,
            flows: &[],
            parameters,
            temperature,
            constants: Constants::default(),
            given: &[],
            connected: &[],
            mfactor: 1.0,
            simparams: &[],
        }
    }
}

/// Why a graph has no value at an operating point.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EvalError {
    /// A branch or a parameter the inputs do not give.
    MissingInput(NodeId),
    /// A computed value differs in type from its node.
    TypeMismatch(NodeId),
    /// Integer division or remainder by zero, or zero to a negative integer power.
    DivideByZero(NodeId),
    /// A real that does not round to a 32-bit integer.
    RealOutOfRange(NodeId),
    /// An operator that has no value in an analog expression.
    Unsupported(NodeId),
    /// An argument outside the domain of a function or an operator: a zero
    /// real modulus divisor (LRM 4.2.4), or see LRM 4.3.
    Domain(NodeId),
    /// A reached branch assignment or terminal-current sum produced NaN
    /// or infinity. The span locates the assignment or sum in the source.
    NonFiniteFlow { node: NodeId, span: Span },
    /// A derivative was asked of a node that reads `ddt`: the time
    /// derivative has no derivative with respect to the voltages at an
    /// operating point. Split the flow first
    /// ([`Model::split_flows`](crate::lower::Model::split_flows)).
    Ddt(NodeId),
    /// A Jacobian entry of a flow was NaN or infinity at an operating
    /// point where the flow itself is finite: a singular point such as
    /// `sqrt(0)` under a varying argument. The span locates the part of
    /// the flow in the source.
    NonFiniteDerivative { node: NodeId, span: Span },
    /// A selected charge of a flow or a net current was NaN or infinity,
    /// although `ddt` of it is zero at an operating point. The span locates
    /// the charge in the source.
    NonFiniteCharge { node: NodeId, span: Span },
    /// A `while` loop was still running its test after
    /// [`MAX_LOOP_ITERATIONS`] iterations. The span locates the loop in the
    /// source.
    IterationBound { node: NodeId, span: Span },
    /// A `$simparam` call names a simulation parameter the inputs do not
    /// supply, and writes no fallback (LRM 9.15).
    MissingSimparam { node: NodeId, name: String },
    /// A reached statement runs `$finish`, `$fatal` or `$stop`, which ends
    /// or suspends the simulation (LRM 9.7), so the evaluation has no
    /// operating point past it. `node` is the task's argument. The span
    /// locates the task in the source.
    Control {
        task: ControlTask,
        node: NodeId,
        span: Span,
    },
}

impl std::error::Error for EvalError {}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::TypeMismatch(id) => write!(f, "the value at {id} has the wrong type"),
            EvalError::MissingInput(id) => {
                write!(f, "{id} reads an input the operating point does not give")
            }
            EvalError::DivideByZero(id) => {
                write!(f, "an integer operation divides by zero at {id}")
            }
            EvalError::RealOutOfRange(id) => write!(f, "the real at {id} does not fit an integer"),
            EvalError::Domain(id) => {
                write!(
                    f,
                    "an argument is outside the domain of the operation at {id}"
                )
            }
            EvalError::Unsupported(id) => write!(
                f,
                "the operator at {id} has no value in an analog expression"
            ),
            EvalError::NonFiniteFlow { node, span } => write!(
                f,
                "the analog flow at {node} is not finite (source file {}, byte {})",
                span.file, span.start
            ),
            EvalError::NonFiniteCharge { node, span } => write!(
                f,
                "the charge at {node} is not finite (source file {}, byte {})",
                span.file, span.start
            ),
            EvalError::Ddt(id) => write!(
                f,
                "the derivative at {id} reads ddt, which has no derivative with respect to the voltages at an operating point: split the flow into its resistive part and its charge"
            ),
            EvalError::IterationBound { node, span } => write!(
                f,
                "the 'while' loop at {node} was still running after {MAX_LOOP_ITERATIONS} iterations (source file {}, byte {})",
                span.file, span.start
            ),
            EvalError::NonFiniteDerivative { node, span } => write!(
                f,
                "the derivative at {node} is not finite (source file {}, byte {})",
                span.file, span.start
            ),
            EvalError::MissingSimparam { node, name } => write!(
                f,
                "the simulation parameter '{name}' that {node} reads with $simparam is not supplied, and the call has no fallback"
            ),
            EvalError::Control { task, node, span } => write!(
                f,
                "the statement at {node} runs {task}, which {} (source file {}, byte {})",
                match task {
                    ControlTask::Stop => "suspends the simulation",
                    _ => "ends the simulation",
                },
                span.file, span.start
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        Site::at(crate::source::Span::new(0, 0, 0))
    }

    /// `a + b * 2` over the first branch voltage and the first parameter,
    /// with the conversions an integer and a real operand need.
    #[test]
    fn a_graph_prints_and_evaluates_in_order() {
        let mut graph = Graph::new();
        let voltage = graph.input(Input::Voltage(0), Type::Real, site());
        let parameter = graph.input(Input::Parameter(0), Type::Integer, site());
        let two = graph.integer(2, site());
        let product = graph.push(
            NodeKind::Binary(BinaryOp::Multiply, parameter, two),
            Type::Integer,
            site(),
        );
        let converted = graph.push(NodeKind::ToReal(product), Type::Real, site());
        let sum = graph.push(
            NodeKind::Binary(BinaryOp::Add, voltage, converted),
            Type::Real,
            site(),
        );
        assert_eq!(sum.index(), 5);
        assert!(!graph.get(sum).unwrap().constant, "the sum reads a voltage");
        assert!(!graph.get(voltage).unwrap().constant);
        assert!(graph.get(product).unwrap().constant);
        assert_eq!(
            graph.to_string(),
            "n0 = V0\nn1 = P0\nn2 = 2\nn3 = (* n1 n2)\nn4 = (to_real n3)\nn5 = (+ n0 n4)"
        );
        let inputs = Inputs::new(&[0.5], &[Value::Integer(3)], 300.0);
        let values = graph.evaluate(&inputs).unwrap();
        assert_eq!(values[sum.index()], Value::Real(6.5));
        assert_eq!(values[product.index()], Value::Integer(6));
        assert!(!graph.is_empty() && graph.len() == 6);
        assert_eq!(graph.get(NodeId(99)), None);
    }

    #[test]
    fn integer_arithmetic_is_32_bit_and_truncating() {
        let mut graph = Graph::new();
        let a = graph.integer(7, site());
        let b = graph.integer(2, site());
        let quotient = graph.push(
            NodeKind::Binary(BinaryOp::Divide, a, b),
            Type::Integer,
            site(),
        );
        let big = graph.integer(i32::MAX, site());
        let one = graph.integer(1, site());
        let wrapped = graph.push(
            NodeKind::Binary(BinaryOp::Add, big, one),
            Type::Integer,
            site(),
        );
        let half = graph.real(2.5, site());
        let negative_half = graph.push(NodeKind::Unary(UnaryOp::Minus, half), Type::Real, site());
        let rounded = graph.push(NodeKind::ToInteger(half), Type::Integer, site());
        let rounded_negative =
            graph.push(NodeKind::ToInteger(negative_half), Type::Integer, site());
        let inputs = Inputs::new(&[], &[], 0.0);
        let values = graph.evaluate(&inputs).unwrap();
        assert_eq!(values[quotient.index()], Value::Integer(3));
        assert_eq!(values[wrapped.index()], Value::Integer(i32::MIN));
        assert_eq!(values[rounded.index()], Value::Integer(3));
        assert_eq!(values[rounded_negative.index()], Value::Integer(-3));

        let zero = graph.integer(0, site());
        graph.push(
            NodeKind::Binary(BinaryOp::Modulo, a, zero),
            Type::Integer,
            site(),
        );
        assert_eq!(graph.evaluate(&inputs), Err(EvalError::DivideByZero(a)));
    }

    #[test]
    fn a_missing_input_an_out_of_range_real_and_ddt() {
        let mut graph = Graph::new();
        let huge = graph.real(1e30, site());
        let out_of_range = graph.push(NodeKind::ToInteger(huge), Type::Integer, site());
        let inputs = Inputs::new(&[], &[], 300.0);
        assert_eq!(
            graph.evaluate(&inputs),
            Err(EvalError::RealOutOfRange(huge))
        );
        assert!(graph.get(out_of_range).unwrap().constant);
        let mut graph = Graph::new();
        let voltage = graph.input(Input::Voltage(0), Type::Real, site());
        let _ = graph.push(NodeKind::Ddt(voltage), Type::Real, site());
        assert_eq!(
            graph.evaluate(&inputs),
            Err(EvalError::MissingInput(voltage))
        );
        let inputs = Inputs {
            voltages: &[1.5],
            ..inputs
        };
        let values = graph.evaluate(&inputs).unwrap();
        assert_eq!(
            values[1],
            Value::Real(0.0),
            "ddt is zero at an operating point"
        );
    }

    #[test]
    fn the_thermal_voltage_and_the_functions_evaluate() {
        let mut graph = Graph::new();
        let temperature = graph.input(Input::Temperature, Type::Real, site());
        let vt = graph.push(
            NodeKind::Call(Function::Vt, vec![temperature]),
            Type::Real,
            site(),
        );
        let log = graph.integer(100, site());
        let decimal = graph.push(
            NodeKind::Call(Function::Log10, vec![log]),
            Type::Real,
            site(),
        );
        let one = graph.integer(1, site());
        let two = graph.integer(2, site());
        let smaller = graph.push(
            NodeKind::Call(Function::Min, vec![one, two]),
            Type::Integer,
            site(),
        );
        let inputs = Inputs::new(&[], &[], 300.0);
        let values = graph.evaluate(&inputs).unwrap();
        assert_eq!(
            values[vt.index()],
            Value::Real(1.3806503e-23 * 300.0 / 1.602176462e-19)
        );
        assert_eq!(values[decimal.index()], Value::Real(2.0));
        assert_eq!(values[smaller.index()], Value::Integer(1));
    }

    #[test]
    fn a_select_takes_the_arm_the_condition_names() {
        let mut graph = Graph::new();
        let condition = graph.input(Input::Voltage(0), Type::Real, site());
        let then = graph.real(1.0, site());
        let otherwise = graph.real(2.0, site());
        let select = graph.push(
            NodeKind::Select {
                condition,
                then,
                otherwise,
            },
            Type::Real,
            site(),
        );
        for (voltage, expected) in [(0.0, 2.0), (0.1, 1.0)] {
            let voltages = [voltage];
            let values = graph.evaluate(&Inputs::new(&voltages, &[], 0.0)).unwrap();
            assert_eq!(values[select.index()], Value::Real(expected));
        }
        assert!(!graph.get(select).unwrap().constant);
        assert_eq!(format!("{select}"), "n3");
        assert_eq!(Function::Max.arity(), 2);
        assert_eq!(Function::Exp.arity(), 1);
        assert_eq!(Value::Real(3.0).to_string(), "3.0");
        assert_eq!(Value::Real(f64::NAN).to_string(), "nan");
        assert_eq!(Value::String("a".into()).to_string(), "\"a\"");
        assert_eq!(Type::Integer.to_string(), "integer");
    }

    /// The two facts the flow splitter and the emitter share: the nodes a
    /// root reaches through every operand, a select's condition and both
    /// arms included, and the nodes that are a `ddt` or read one.
    #[test]
    fn reachability_and_ddt_readers_follow_every_operand() {
        let mut graph = Graph::new();
        let voltage = graph.input(Input::Voltage(0), Type::Real, site());
        let parameter = graph.input(Input::Parameter(0), Type::Real, site());
        let charge = graph.push(NodeKind::Ddt(voltage), Type::Real, site());
        let scaled = graph.push(
            NodeKind::Binary(BinaryOp::Multiply, parameter, charge),
            Type::Real,
            site(),
        );
        let select = graph.push(
            NodeKind::Select {
                condition: charge,
                then: scaled,
                otherwise: voltage,
            },
            Type::Real,
            site(),
        );
        let _unused = graph.real(1.0, site());
        assert_eq!(
            graph.reachable([select]),
            vec![true, true, true, true, true, false]
        );
        assert_eq!(
            graph.reachable([voltage]),
            vec![true, false, false, false, false, false]
        );
        assert_eq!(graph.reachable([]), vec![false; 6]);
        assert_eq!(
            graph.reads_ddt(),
            vec![false, false, true, true, true, false]
        );
    }
}
