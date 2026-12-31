//! The fifth stage: the Rust device of a lowered model.
//!
//! [`emit`] writes a model that the derivative stage can split
//! ([`Model::split_flows`](crate::lower::Model::split_flows)) as one Rust
//! module: a block of instances that implements
//! `capsaicin::newton::Block`, the batched device interface the Newton
//! iteration drives. Nothing walks the graph at evaluation time. The module
//! holds:
//!
//! - the device struct, its per-instance columns (struct of arrays, one
//!   `Vec` per parameter, one for the temperature, one for the multiplier
//!   of the instance, one flag per parameter `$param_given` reads and one
//!   per port `$port_connected` reads) and
//!   one instance (array of structs), so parameters, temperature and
//!   multiplier bind per instance;
//! - a `bind` that evaluates the parameter defaults in declaration order,
//!   applies overrides by name and checks every value against the
//!   parameter's ranges, naming the parameter in every error, so no invalid
//!   value reaches `evaluate`;
//! - the `Block` implementation: for each lane, the value of every node the
//!   terminal currents read, as one `let` each, then the derivative of each real
//!   node with respect to the potential of each terminal, by the chain
//!   rule of the derivative stage, as one `let` each; then the currents
//!   into the terminals and the conductances, in the `Linearized` layout.
//!   A `while` loop is a Rust `loop` over the lane: the variables it
//!   carries are locals it reads in place of the placeholders, the
//!   test breaks out of the loop, each iteration runs the body and updates
//!   them, and a count stops the loop at
//!   [`MAX_LOOP_ITERATIONS`](crate::graph::MAX_LOOP_ITERATIONS) with the
//!   lane marked invalid, as the interpreter's
//!   [`EvalError::IterationBound`](crate::graph::EvalError::IterationBound).
//!   A reached `$finish`, `$fatal` or `$stop` marks the lane invalid too,
//!   as the interpreter's [`EvalError::Control`](crate::graph::EvalError::Control):
//!   a block has no channel to end a simulation, so the circuit's
//!   iteration fails for that lane, and what the caller sees is that.
//!   A flow with a charge, `ddt(q)`, contributes nothing to these: the
//!   time derivative of a charge is zero at an operating point (LRM
//!   4.5.3), so `evaluate` writes the resistive part alone, and the block
//!   also has `evaluate_charge`, which writes the charge into each
//!   terminal and its derivatives, the capacitances, in the `Charges`
//!   layout. The two together are what
//!   `capsaicin::transient::ChargeHistory` turns into a current in time.
//!
//! The values follow the graph's evaluation rule for rule; the derivatives
//! follow the conventions of [`diff`](crate::diff) in plain `f64`
//! arithmetic, with exact accumulation at terminal sums: a chain-rule term
//! whose operand has derivative zero is left out at run time (the `term`
//! and `over` helpers of the generated crate), an integer node has
//! derivative zero, a select takes the selected arm's derivative, and
//! `pow` and `atan2` keep their special cases. The generated device is
//! therefore expected to agree with [`Model::jacobian`] to rounding, and
//! the generated crate's tests hold it to that. A `ddx` is ordinary
//! nodes by the time the emitter reads the model
//! ([`derivative`](crate::derivative)): its derivative is the second
//! derivative of the expression, by the same rules, and its probe names a
//! net to ground without adding a voltage input.
//!
//! The terminals of the block are the ports of the module, then each
//! internal net the equations touch, which the circuit solves for as for
//! any node, then the flow of each potential source, which the circuit
//! solves for as an unknown ([`Block::flows`](capsaicin::newton::Block::flows)):
//! the row of such a terminal is the branch's equation. A branch whose final
//! contribution is `V(a, b) <+ 0.0`, and whose flow nothing reads,
//! shorts its endpoints in each instance where that path is selected.
//! The block states each lane's shorts through
//! [`Block::shorts`](capsaicin::newton::Block::shorts), and the circuit
//! gives the two terminals one node. Nets used only to connect shorts
//! are removed after their connections have been carried through to the
//! terminals. A discarded voltage read alone needs no terminal.
//!
//! What the emitter refuses, with the construct and its site named: a port
//! that is not `inout`, a module with no port, a collapse decided by a
//! branch voltage or simulation parameter, the integer `/`, `%` and `**`,
//! the real `%`, a varying real converted to an integer, and a `ddt` that
//! reaches a value no flow reads, where it has no operating-point value.
//! A flow the derivative stage cannot split is [`EmitError::Split`]. Nothing
//! is dropped silently.
//!
//! The output is deterministic: the same model and the same `source`
//! string give byte-identical text. It is Rust that the toolchain's
//! `rustfmt` reads and lays out, which is the second step of the command
//! that writes a committed device; the generated crate runs both steps
//! again in a test and fails on a difference.
//!
//! A model whose source is pinned outside the repository, and whose Rust
//! is therefore never committed here, is written by [`emit_pinned`]: the
//! header names the repository, the revision and the command that writes
//! the file again, and carries the notices of the source's files, in place
//! of the regeneration instruction of a committed device.
//!
//! [`emit_pinned`]: crate::emit::emit_pinned
//!
//! The generated code calls the support module of the generated crate
//! (`crate::support`) for the functions of LRM 4.3 whose conventions
//! differ from Rust's (`min`, `max`, `atan2(0, 0)`), for the choices of
//! a select, for the chain-rule terms and for marking a lane invalid;
//! the emitter writes the calls, the generated crate holds the
//! definitions.
//!
//! [`Model::jacobian`]: crate::lower::Model::jacobian
//!
//! [`EmitError::Split`]: EmitError::Split

use std::fmt::{self, Write as _};

use std::collections::HashMap;

use crate::ast::{BinaryOp, Direction, ParameterKeyword, RangeKeyword, Site, UnaryOp};
use crate::diff::FlowParts;
use crate::diff::FlowSplitError;
use crate::graph::{
    Carried, Function, Input, Loop, NodeId, NodeKind, SimparamName, StatementCheck, Type,
    MAX_LOOP_ITERATIONS,
};
use crate::lower::{Bound, Model, Parameter, ParameterDefault, Potential, RangeBound};

mod split;

/// The Rust device of `model`, a module lowered and split, as the text of
/// one module file. `source` names the Verilog-A file in the header, as a
/// path from the repository root; it is the only text that is not the
/// model's own.
///
/// The model is split first ([`Model::split_flows`]), which can append
/// nodes, so the model is taken by `&mut`. The block struct is the module
/// name in upper camel case; its columns and instance types add
/// `Columns` and `Instance`. A module whose flows carry charges, as a
/// capacitor's, gives a block with `evaluate_charge` beside `evaluate`;
/// [`EmitError::Split`] names a flow the split cannot take apart.
///
/// ```
/// use capsaicin_verilog_a::{Config, EmitError, Lowerer, MemProvider, Parser, Preprocessor};
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mut files = MemProvider::new();
/// files.add("d.va", "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n");
/// let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
///     "diode.va",
///     "`include \"d.va\"\nmodule d(a, c);\n  inout a, c;\n  electrical a, c;\n  parameter real is = 1.0e-14;\n  analog I(a, c) <+ is * (exp(V(a, c) / $vt) - 1.0);\nendmodule\n",
/// )?;
/// let mut model = Lowerer::new().lower(&Parser::default().parse(stream)?)?.remove(0);
/// let text = capsaicin_verilog_a::emit(&mut model, "diode.va")?;
/// assert!(text.contains("impl Block for D {"));
/// assert!(text.contains("self.constants.boltzmann * n"));
/// assert!(text.contains(" = 1.0;") && text.contains(" = -1.0;"));
/// // A module with no charge has no charge evaluation.
/// assert!(!text.contains("fn evaluate_charge("));
/// # let mut files = MemProvider::new();
/// # files.add("d.va", "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n");
/// let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
///     "c.va",
///     "`include \"d.va\"\nmodule c(p, n);\n  inout p, n;\n  electrical p, n;\n  analog I(p, n) <+ ddt(1.0p * V(p, n));\nendmodule\n",
/// )?;
/// let mut model = Lowerer::new().lower(&Parser::default().parse(stream)?)?.remove(0);
/// let text = capsaicin_verilog_a::emit(&mut model, "c.va")?;
/// assert!(text.contains("impl Block for C {"));
/// // The charge of each terminal, and its derivative, beside the resistive part.
/// assert!(text.contains("fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {"));
/// assert!(text.contains("out.set_charge(0, lane, n7);"));
/// assert!(text.contains("out.set_capacitance(0, 0, lane, d0_n7);"));
/// // A flow with a charge alone has no resistive part: gmin only, which the
/// // multiplier of the instance scales as it scales every current.
/// assert!(text.contains("out.set_current(0, lane, 0.0 + gmin * n4 * n0);"));
/// // A product of a ddt and a voltage has no resistive part and charge.
/// # let mut files = MemProvider::new();
/// # files.add("d.va", "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n");
/// let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
///     "c.va",
///     "`include \"d.va\"\nmodule c(p, n);\n  inout p, n;\n  electrical p, n;\n  analog I(p, n) <+ V(p, n) * ddt(V(p, n));\nendmodule\n",
/// )?;
/// let mut model = Lowerer::new().lower(&Parser::default().parse(stream)?)?.remove(0);
/// assert!(matches!(capsaicin_verilog_a::emit(&mut model, "c.va"), Err(EmitError::Split(_))));
/// # Ok(())
/// # }
/// ```
pub fn emit(model: &mut Model, source: &str) -> Result<String, EmitError> {
    emit_with_options(model, source, &[])
}

/// Emit with the arguments used to prepare the model. The generated
/// header records these arguments so the same input can be reproduced.
pub fn emit_with_options(
    model: &mut Model,
    source: &str,
    options: &[String],
) -> Result<String, EmitError> {
    emit_from(model, source, options, None)
}

/// Where a model outside this repository comes from, for a device that
/// [`emit_pinned`] writes outside it too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    /// The repository the source is from, as `owner/name`.
    pub repository: String,
    /// The revision of that repository the source is at, a full commit SHA.
    pub revision: String,
    /// The committed command that writes the file again.
    pub command: String,
    /// The notices the source's files carry, one per line, as their comment
    /// lines state them.
    pub notices: Vec<String>,
}

/// Emit a model from a pinned source outside this repository, for a file
/// that is written outside it too and never committed: the Rust is derived
/// from the source, under the terms the source's notices state, which the
/// header carries in full. The header names the repository and the revision
/// and the `command` that writes the file again, and gives no regeneration
/// instruction for a file of `capsaicin-verilog-a-devices`.
///
/// `source` and `options` are recorded as given, so name them relative to
/// the root of a checkout: two checkouts in different directories then give
/// byte-identical text.
pub fn emit_pinned(
    model: &mut Model,
    source: &str,
    options: &[String],
    provenance: &Provenance,
) -> Result<String, EmitError> {
    emit_from(model, source, options, Some(provenance))
}

fn emit_from(
    model: &mut Model,
    source: &str,
    options: &[String],
    provenance: Option<&Provenance>,
) -> Result<String, EmitError> {
    let module = model.name.clone();
    let unsupported = |what: String, site: &Site| EmitError::Unsupported {
        module: module.clone(),
        what,
        site: site.clone(),
    };
    if model.ports.is_empty() {
        return Err(unsupported(
            "the module has no port, so its block would have no terminal".to_owned(),
            &model.site,
        ));
    }
    for &port in &model.ports {
        let net = &model.nets[port];
        if net.direction != Some(Direction::Inout) {
            return Err(unsupported(
                format!(
                    "the port '{}' is not inout, and a block terminal reads a voltage and writes a current",
                    net.name
                ),
                &net.site,
            ));
        }
    }
    model.split_flows().map_err(EmitError::Split)?;
    let (fields, given, shorts_field, mut claimed) = parameter_fields(&model.parameters);
    let mut emitter = Emitter {
        fields,
        given,
        shorts_field,
        model,
        terminals: Vec::new(),
        terminal: Vec::new(),
        probe_nets: Vec::new(),
        needed: Vec::new(),
        needed_charge: Vec::new(),
        dynamic: Default::default(),
        flow_nodes: Vec::new(),
        reads_ddt: Vec::new(),
        depends: Vec::new(),
        slopes: Vec::new(),
        loops: Vec::new(),
        carried_of: HashMap::new(),
        results_of: HashMap::new(),
        variants: Vec::new(),
        queried: Vec::new(),
        connected: Vec::new(),
        named: Vec::new(),
        simulated: Vec::new(),
        simparams_field: "bound_simparams".to_owned(),
        provenance,
    };
    emitter.queried = vec![false; model.parameters.len()];
    emitter.connected = vec![None; model.ports.len()];
    emitter.named = vec![false; model.parameters.len()];
    for node in model.graph.nodes() {
        match &node.kind {
            NodeKind::Input(Input::Given(k)) => emitter.queried[*k] = true,
            NodeKind::Input(Input::Connected(p)) => {
                if emitter.connected[*p].is_none() {
                    let port = ident(&model.nets[model.ports[*p]].name);
                    let mut name = format!("{port}_connected");
                    while !claimed.insert(name.trim_start_matches("r#").to_owned()) {
                        name.push('_');
                    }
                    emitter.connected[*p] = Some(name);
                }
            }
            // The string parameter whose value a lane reads for the name
            // gets a column.
            NodeKind::Simparam {
                name: SimparamName::Parameter(k),
                ..
            }
            | NodeKind::SimparamAbsent {
                name: SimparamName::Parameter(k),
            } => match emitter.name_source(*k) {
                Some(NameSource::Column(k)) => emitter.named[k] = true,
                Some(NameSource::Literal(_)) => {}
                None => {
                    return Err(unsupported(
                        format!(
                            "the name of $simparam is the string parameter '{}', whose value the block cannot resolve",
                            model.parameters[*k].name
                        ),
                        &node.site,
                    ));
                }
            },
            _ => {}
        }
    }
    while !claimed.insert(emitter.simparams_field.clone()) {
        emitter.simparams_field.push('_');
    }
    emitter.simulated = emitter.find_simulated();
    emitter.write(source, options)
}

/// Why a model has no Rust device.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum EmitError {
    /// A flow reads `ddt` in a form the split cannot take apart.
    Split(FlowSplitError),
    /// A construct the emitter does not support.
    Unsupported {
        /// The module.
        module: String,
        /// The construct, as a clause the reader can find in the source.
        what: String,
        /// Where the construct stands.
        site: Site,
    },
}

impl EmitError {
    /// Where in the source the construct stands, when the error has a site.
    pub fn site(&self) -> Option<Site> {
        match self {
            EmitError::Split(error) => Some(Site::at(error.span)),
            EmitError::Unsupported { site, .. } => Some(site.clone()),
        }
    }
}

impl std::error::Error for EmitError {}

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let at = |f: &mut fmt::Formatter<'_>, site: &Site| {
            write!(
                f,
                " (source file {}, byte {})",
                site.start.file, site.start.start
            )
        };
        match self {
            EmitError::Split(error) => write!(f, "{error}"),
            EmitError::Unsupported { module, what, site } => {
                write!(f, "{module}: {what}").and_then(|_| at(f, site))
            }
        }
    }
}

/// One pass over a model that has passed the checks of [`emit`].
struct Emitter<'a> {
    /// Which linearization of [`Input::Dynamic`] is being written.
    dynamic: std::cell::Cell<bool>,
    model: &'a Model,
    fields: Vec<String>,
    /// The name of each parameter's `given` flag.
    given: Vec<String>,
    shorts_field: String,
    /// The net of each terminal, ports first, then the internal nodes, then
    /// the flow unknowns, numbered after the nets.
    terminals: Vec<usize>,
    /// The terminal of each net: its index when it is one.
    terminal: Vec<Option<usize>>,
    /// Observed private nets with no current or charge stamp of their own.
    /// An active short must connect each to a port or a stamped net.
    /// Each entry is the net, the probe's position and its voltage input.
    probe_nets: Vec<(usize, crate::source::Span, NodeId)>,
    /// The nodes `evaluate` reads.
    needed: Vec<Demand>,
    /// The nodes `evaluate_charge` reads.
    needed_charge: Vec<Demand>,
    /// Operands of the model's current flow roots, including the roots.
    flow_nodes: Vec<bool>,
    /// For each node, whether it is a `ddt` or reads one.
    reads_ddt: Vec<bool>,
    /// For each node, whether it reads a voltage input that touches each net.
    depends: Vec<Vec<bool>>,
    /// The derivative of each real node with respect to each net, or `None`
    /// where that derivative is zero by construction.
    slopes: Vec<Vec<Option<Slope>>>,
    /// For each parameter, whether a `$param_given` reads it, so that the
    /// instance and the columns carry whether it was overridden.
    queried: Vec<bool>,
    /// For each port, the name of its `connected` flag when a
    /// `$port_connected` reads it, so that the instance and the columns
    /// carry whether it is connected.
    connected: Vec<Option<String>>,
    /// For each string parameter, whether a `$simparam` names it, so that
    /// the columns carry its value for `evaluate` to read.
    named: Vec<bool>,
    /// Every `while` loop of the graph, by its node: `first`, its carried
    /// variables and its checks.
    loops: Vec<(NodeId, &'a Loop)>,
    /// For each placeholder and each result, its loop and the place of its
    /// carried variable there.
    carried_of: HashMap<NodeId, (NodeId, usize)>,
    /// For each loop, its results: the place of the carried variable and
    /// the node that holds its value after the loop.
    results_of: HashMap<NodeId, Vec<(usize, NodeId)>>,
    /// For each node, whether its value can change from one iteration of
    /// the loop it stands in to the next: it reads a placeholder, or reads
    /// a node that does.
    variants: Vec<bool>,
    /// Where a model outside this repository comes from, when the file is
    /// written outside it too; `None` for a device of the generated crate.
    provenance: Option<&'a Provenance>,
    /// Whether the default of each parameter reads a simulation parameter,
    /// itself or through a `localparam`.
    simulated: Vec<bool>,
    /// The field of an instance that keeps what `bind_with` was given.
    simparams_field: String,
}

/// Locals emitted alongside node values on one pass through the graph.
struct NodeFlags {
    /// Nodes with a generated error flag.
    fallible: Vec<bool>,
    /// Nodes whose error can name a missing simulation parameter. Empty
    /// when writing currents or charges, which only need the error flag.
    naming: Vec<bool>,
}

impl NodeFlags {
    fn new(nodes: usize) -> Self {
        Self {
            fallible: vec![false; nodes],
            naming: Vec::new(),
        }
    }

    fn names(&self, id: NodeId) -> bool {
        self.naming.get(id.index()).copied().unwrap_or(false)
    }
}

/// A loop whose Rust `loop` is open in the text being written.
struct Open<'a> {
    id: NodeId,
    this: &'a Loop,
    /// The carried variables whose local is declared.
    live: Vec<bool>,
    /// Whether the test has been written.
    tested: bool,
}

/// The derivative of one node with respect to the potential of one net: its
/// Rust text, and the node IDs whose derivatives it needs at that net.
/// A carried local needs the derivatives used to initialize and update it.
#[derive(Clone, PartialEq)]
struct Slope {
    text: String,
    reads: Vec<NodeId>,
}

/// Where the block reads the value of a string parameter.
enum NameSource<'a> {
    /// The column of a parameter an instance can set.
    Column(usize),
    /// The fixed text of a `localparam`.
    Literal(&'a str),
}

/// What an evaluation reads of a node, from least to most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Demand {
    None,
    /// Only whether it is in error.
    Errors,
    Value,
}

/// Where an expression stands: in `evaluate`, over the columns of a lane,
/// or in `bind`, over the values `p0, p1, ...` of the parameters bound so
/// far.
#[derive(Clone, Copy)]
enum Context {
    Evaluate,
    Bind(BindTarget),
}

#[derive(Clone, Copy)]
enum BindTarget {
    Parameter(usize),
    Collapse,
}

impl Emitter<'_> {
    fn var(id: NodeId) -> String {
        format!("n{}", id.index())
    }

    fn unsupported(&self, what: String, site: &Site) -> EmitError {
        EmitError::Unsupported {
            module: self.model.name.clone(),
            what,
            site: site.clone(),
        }
    }

    /// Follows a string `localparam` to its text, or to the parameter an
    /// instance can set that gives it.
    fn name_source(&self, mut k: usize) -> Option<NameSource<'_>> {
        loop {
            let parameter = &self.model.parameters[k];
            if !Self::is_fixed(parameter) {
                return Some(NameSource::Column(k));
            }
            match &parameter.default {
                ParameterDefault::Text(text) => return Some(NameSource::Literal(text)),
                // A source is declared earlier, so the walk ends.
                ParameterDefault::TextParameter(source) if *source < k => k = *source,
                _ => return None,
            }
        }
    }

    /// The simulation parameter a `$simparam` call names, as `context`
    /// reads it: a literal, or a string parameter of the lane or of the
    /// instance being bound.
    fn simparam_name(&self, name: &SimparamName, context: Context) -> String {
        let column = |k: usize| format!("&self.columns.{}[lane]", self.fields[k]);
        match name {
            SimparamName::Literal(name) => format!("{name:?}"),
            SimparamName::Parameter(k) if matches!(context, Context::Bind(_)) => {
                format!("&p{k}")
            }
            SimparamName::Parameter(k) => match self.name_source(*k) {
                Some(NameSource::Literal(text)) => format!("{text:?}"),
                Some(NameSource::Column(k)) => column(k),
                None => unreachable!("refused before the pass"),
            },
        }
    }

    /// What a block solves for, as the emitter numbers it: each net, then
    /// each flow unknown of the model.
    fn unknowns(&self) -> usize {
        self.model.nets.len() + self.model.unknowns.len()
    }

    /// The parts of every row of the block, in the order of
    /// [`unknowns`](Self::unknowns): the current out of each net, then each
    /// unknown's equation.
    fn row_parts(&self) -> impl Iterator<Item = &Option<FlowParts>> + '_ {
        (self.model.current_parts.iter()).chain(&self.model.residual_parts)
    }

    /// The parts of the row of unknown `at`.
    fn parts_of(&self, at: usize) -> Option<FlowParts> {
        match at.checked_sub(self.model.nets.len()) {
            None => self.model.current_parts[at],
            Some(flow) => self.model.residual_parts[flow],
        }
    }

    /// Every row as the source wrote it.
    fn unsplit_rows(&self) -> impl Iterator<Item = Option<NodeId>> + '_ {
        (self.model.currents.iter().copied())
            .chain(self.model.unknowns.iter().map(|u| Some(u.residual)))
    }

    /// The name of unknown `at`, as a terminal states it.
    fn unknown_name(&self, at: usize) -> String {
        let nets = &self.model.nets;
        let Some(flow) = at.checked_sub(nets.len()) else {
            return nets[at].name.clone();
        };
        let branch = &self.model.branches[self.model.unknowns[flow].branch];
        match (&branch.name, branch.minus) {
            (Some(name), _) => format!("flow({name})"),
            (None, Some(minus)) => {
                format!("flow({}, {})", nets[branch.plus].name, nets[minus].name)
            }
            (None, None) => format!("flow({})", nets[branch.plus].name),
        }
    }

    /// The resistive current of each row: what `evaluate` writes.
    fn roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.row_parts()
            .filter_map(|parts| parts.and_then(|p| p.resistive))
    }

    /// The charge out of each terminal: what `evaluate_charge` writes.
    fn charge_roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.row_parts()
            .filter_map(|parts| parts.and_then(|p| p.charge))
    }

    fn charged(&self) -> bool {
        self.charge_roots().next().is_some()
    }

    /// What `evaluate_charge` reads of the integrals beside their charges.
    fn integral_roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.model.integrals.iter().flat_map(|i| {
            let checks = i.tolerance_checks.iter();
            [i.reset, i.tolerance, i.guard].into_iter().flatten().chain(
                checks
                    .flat_map(|check| [Some(check.value), check.guard])
                    .flatten(),
            )
        })
    }

    /// The terminal currents that read `ddt`, as the source wrote them. The
    /// resistive part drops the `ddt` terms, so `evaluate` reads these too:
    /// their operating-point errors are the interpreter's.
    fn unsplit_currents(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.unsplit_rows()
            .zip(self.row_parts())
            .filter_map(|(current, parts)| {
                parts.and_then(|p| p.charge)?;
                current
            })
    }

    fn has_shorts(&self) -> bool {
        !self.model.collapses.is_empty()
    }

    /// The ports, followed by internal nets used by a stamp or evaluation.
    /// A private net used only as the endpoint of a short is eliminated at
    /// bind time, when we know which paths connect the retained terminals.
    fn find_terminals(&mut self) -> Result<(), EmitError> {
        // Only ports and nets with a KCL stamp have a circuit connection
        // of their own. Reading a potential never supplies its matrix row.
        let mut used: Vec<_> = self.model.currents.iter().map(Option::is_some).collect();
        for &net in &self.model.ports {
            used[net] = true;
        }
        let stamped = used.clone();
        let mut short_endpoint = vec![false; used.len()];
        for collapse in &self.model.collapses {
            let branch = &self.model.branches[collapse.branch];
            short_endpoint[branch.plus] = true;
            if let Some(minus) = branch.minus {
                short_endpoint[minus] = true;
            }
        }
        for voltage in &self.model.voltages {
            if !self.is_needed(voltage.node.index()) {
                continue;
            }
            for net in [Some(voltage.plus), voltage.minus].into_iter().flatten() {
                if stamped[net] {
                    continue;
                }
                // A probe without any possible short is already undetermined.
                // Otherwise check its actual connection when the lane binds.
                if !short_endpoint[net] {
                    return Err(self.unsupported(
                        format!(
                            "a voltage probe reads the undetermined potential of internal net '{}'",
                            self.model.nets[net].name
                        ),
                        &voltage.site,
                    ));
                }
                self.probe_nets
                    .push((net, voltage.site.start, voltage.node));
                used[net] = true;
            }
        }
        self.terminals.clone_from(&self.model.ports);
        self.terminals.extend(
            used.iter().enumerate().filter_map(|(net, &used)| {
                (used && !self.model.ports.contains(&net)).then_some(net)
            }),
        );
        // The flow unknowns follow the nodes.
        self.terminals
            .extend(self.model.nets.len()..self.unknowns());
        self.terminal.resize(self.unknowns(), None);
        for (index, &net) in self.terminals.iter().enumerate() {
            self.terminal[net] = Some(index);
        }
        Ok(())
    }

    /// The branches with a flow and a voltage, across which the block places
    /// `gmin`: none that is always a potential source.
    fn gmin_branches(&self) -> Vec<GminBranch> {
        (0..self.model.branches.len())
            .filter(|&index| self.model.flows[index].is_some())
            .filter_map(|index| {
                let (node, reversed) = self.model.voltage_of(index)?;
                let branch = &self.model.branches[index];
                let unknown = self.model.unknowns.iter().find(|u| u.branch == index);
                let off = match unknown.map(|u| u.potential) {
                    Some(Potential::Always) => return None,
                    Some(Potential::When(condition)) => Some(condition),
                    Some(Potential::Never) | None => None,
                };
                Some((branch.plus, branch.minus, node, reversed, off))
            })
            .collect()
    }

    fn is_fixed(parameter: &Parameter) -> bool {
        parameter.local || parameter.keyword == ParameterKeyword::Localparam
    }

    /// Whether the node can itself be in error, or be refused, so that
    /// reading it for its errors still needs the values of its operands.
    fn can_fail(&self, id: NodeId) -> bool {
        match &self.model.graph.node(id).kind {
            NodeKind::Binary(op, a, _) => match op {
                BinaryOp::Divide => self.model.graph.node(*a).ty == Type::Integer,
                BinaryOp::Power | BinaryOp::Modulo => true,
                _ => false,
            },
            NodeKind::Call(function, _) => function.domain().is_some(),
            NodeKind::Simparam { fallback, .. } => fallback.is_none(),
            NodeKind::ToInteger(_) | NodeKind::Ddt(_) | NodeKind::Loop(_) => true,
            NodeKind::Input(_)
            | NodeKind::Integer(_)
            | NodeKind::Real(_)
            | NodeKind::Unary(..)
            | NodeKind::ToReal(_)
            | NodeKind::Select { .. }
            | NodeKind::NetSum(_)
            | NodeKind::SimparamAbsent { .. }
            | NodeKind::Carried { .. }
            | NodeKind::LoopResult { .. } => false,
        }
    }

    /// For each node, whether it must be read for its errors alone.
    fn needs_check(&self) -> Vec<bool> {
        // A discarded ordinary expression needs only its errors. In particular
        // a bare voltage read (or arithmetic using it) has no effect. Keep
        // operators that can fail or require an emission diagnostic, together
        // with the guards deciding whether their statements execute.
        let mut needs_check = vec![false; self.model.graph.len()];
        for (at, node) in self.model.graph.nodes().iter().enumerate() {
            let mut required = self.can_fail(NodeId::from_index(at));
            node.kind
                .each_operand(|id| required |= needs_check[id.index()]);
            needs_check[at] = required;
        }
        needs_check
    }

    /// The reads kept solely to check executed statements, inside or outside
    /// a loop. A discarded, infallible value needs only errors from its guard.
    fn checked_reads(
        checks: &[StatementCheck],
        needs_check: &[bool],
        mut read: impl FnMut(NodeId, Option<NodeId>, Demand),
    ) {
        for check in checks {
            // A reached control task ends the evaluation, whether or not
            // its argument can fail, as a branch assignment is always
            // checked.
            let assigned = check.branch_assignment.is_some();
            // A reached control task ends the evaluation, whether or not
            // its argument can fail, so its guard is always read.
            let checked = assigned || check.control.is_some() || needs_check[check.value.index()];
            if let Some(guard) = check.guard {
                if checked {
                    // The statement's error is reported under its guard.
                    read(guard, None, Demand::Value);
                } else if needs_check[guard.index()] {
                    read(guard, None, Demand::Errors);
                }
            }
            if checked {
                // A branch flow is tested for finiteness. Any other discarded
                // value is read for its errors alone.
                let demand = if assigned {
                    Demand::Value
                } else {
                    Demand::Errors
                };
                read(check.value, check.guard, demand);
            }
        }
    }

    /// The operands an ordinary node reads to meet `demand`, each with the
    /// short-circuit conditions under which it reads them. An error-only
    /// read skips every operand that cannot be in error.
    fn operand_reads(
        &self,
        id: NodeId,
        demand: Demand,
        needs_check: &[bool],
        mut read: impl FnMut(NodeId, Demand, &[(NodeId, bool)]),
    ) {
        let node = self.model.graph.node(id);
        let whole = demand == Demand::Value || self.can_fail(id);
        let of = |operand: NodeId| {
            if whole {
                Demand::Value
            } else if needs_check[operand.index()] {
                Demand::Errors
            } else {
                Demand::None
            }
        };
        // A condition choosing a fallible operand is needed for its value.
        let choosing = |condition: NodeId, chosen: bool| {
            if chosen {
                Demand::Value
            } else {
                of(condition)
            }
        };
        match &node.kind {
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } if node.short_circuit => {
                let chosen = needs_check[then.index()] || needs_check[otherwise.index()];
                read(*condition, choosing(*condition, chosen), &[]);
                read(*then, of(*then), &[(*condition, true)]);
                read(*otherwise, of(*otherwise), &[(*condition, false)]);
            }
            NodeKind::Binary(op @ (BinaryOp::LogicalAnd | BinaryOp::LogicalOr), a, b)
                if node.short_circuit =>
            {
                read(*a, choosing(*a, needs_check[b.index()]), &[]);
                read(*b, of(*b), &[(*a, *op == BinaryOp::LogicalAnd)]);
            }
            kind => kind.each_operand(|operand| read(operand, of(operand), &[])),
        }
    }

    /// The nodes `evaluate` starts from, each with the guard of the statement
    /// that reads it, or `None` where it is always read, and what is read.
    fn evaluate_roots(&self, needs_check: &[bool]) -> Vec<(NodeId, Option<NodeId>, Demand)> {
        let value = |id| (id, None, Demand::Value);
        let mut roots: Vec<_> = self.roots().map(value).collect();
        Self::checked_reads(
            &self.model.statement_checks,
            needs_check,
            |id, guard, demand| roots.push((id, guard, demand)),
        );
        roots.extend(self.unsplit_currents().map(value));
        let gmin = self.gmin_branches().into_iter();
        roots.extend(
            gmin.flat_map(|(_, _, node, _, off)| [Some(node), off])
                .flatten()
                .map(value),
        );
        roots
    }

    /// Emit the possible truth values of the conditions that guard a private
    /// probe. A runtime value admits either outcome, but a logical expression
    /// containing it can still be decided by the lane (e.g. `en && V(p)`).
    fn bind_probe_conditions(
        &self,
        mut needed: Vec<[bool; 2]>,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        let graph = &self.model.graph;
        let mut bound = vec![false; graph.len()];
        for (at, node) in graph.nodes().iter().enumerate() {
            // Even an instance-constant expression may need loop evaluation
            // or the physical constants that the block supplies to $vt.
            let mut available = node.constant
                && !matches!(
                    node.kind,
                    NodeKind::Call(Function::Vt, _)
                        | NodeKind::Ddt(_)
                        | NodeKind::Carried { .. }
                        | NodeKind::Loop(_)
                        | NodeKind::LoopResult { .. }
                );
            node.kind.each_operand(|id| available &= bound[id.index()]);
            bound[at] = available;
        }

        // Walk from users to operands. Stop at an exact value or an opaque
        // runtime expression. Name shared subexpressions once in the output.
        let mut exact = Vec::new();
        let mut partial = Vec::new();
        for (at, node) in graph.nodes().iter().enumerate().rev() {
            let id = NodeId::from_index(at);
            for truth in [false, true] {
                if !needed[at][usize::from(truth)] {
                    continue;
                }
                if bound[at] {
                    exact.push((id, truth));
                    continue;
                }
                let mut may = |operand: NodeId, value: bool| {
                    needed[operand.index()][usize::from(value)] = true;
                    format!("may_{value}_{operand}")
                };
                let test = match node.kind {
                    NodeKind::Unary(UnaryOp::LogicalNot, a) => may(a, !truth),
                    NodeKind::Binary(op @ (BinaryOp::LogicalAnd | BinaryOp::LogicalOr), a, b) => {
                        // AND needs both operands to be true. OR needs both to be false.
                        let both = matches!(
                            (op, truth),
                            (BinaryOp::LogicalAnd, true) | (BinaryOp::LogicalOr, false)
                        );
                        let join = if both { "&&" } else { "||" };
                        format!("{} {join} {}", may(a, truth), may(b, truth))
                    }
                    NodeKind::Select {
                        condition,
                        then,
                        otherwise,
                    } => format!(
                        "({} && {}) || ({} && {})",
                        may(condition, true),
                        may(then, truth),
                        may(condition, false),
                        may(otherwise, truth)
                    ),
                    _ => "true".into(),
                };
                partial.push(format!("        let may_{truth}_{id} = {test};"));
            }
        }

        let mut fallible = vec![false; graph.len()];
        for (at, read) in graph
            .reachable(exact.iter().map(|&(id, _)| id))
            .into_iter()
            .enumerate()
        {
            if read {
                self.write_value(
                    NodeId::from_index(at),
                    Demand::Value,
                    Context::Bind(BindTarget::Collapse),
                    "        ",
                    &mut fallible,
                    lines,
                )?;
            }
        }
        for (id, truth) in exact {
            let compare = if truth { "!=" } else { "==" };
            let zero = zero_of(graph.node(id).ty);
            // An invalid bound value cannot rule out a path.
            let bad = if fallible[id.index()] {
                format!("bad_{id} || ")
            } else {
                String::new()
            };
            lines.push(format!(
                "        let may_{truth}_{id} = {bad}{id} {compare} {zero};"
            ));
        }
        lines.extend(partial.into_iter().rev());
        Ok(())
    }

    /// Writes into `bind` whether each probe of a private net can be read by
    /// the lane, as `live_n` for its voltage node `n`.
    fn bind_probe_reads(&self, lines: &mut Vec<String>) -> Result<(), EmitError> {
        if self.probe_nets.is_empty() {
            return Ok(());
        }
        let graph = &self.model.graph;
        let mut probing = vec![false; graph.len()];
        for &(_, _, node) in &self.probe_nets {
            probing[node.index()] = true;
        }
        // A carried variable reads what enters its loop and what the body
        // leaves in it, so the pass repeats until no node changes.
        let mut changed = true;
        while changed {
            changed = false;
            for (at, node) in graph.nodes().iter().enumerate() {
                let mut reads = probing[at];
                node.kind.each_operand(|id| reads |= probing[id.index()]);
                if let Some(&(of, place)) = self.carried_of.get(&NodeId::from_index(at)) {
                    let carried = self.carried(of, place);
                    reads |= probing[carried.initial.index()] || probing[carried.updated.index()];
                }
                changed |= reads != probing[at];
                probing[at] = reads;
            }
        }

        let mut conditions = vec![[false; 2]; graph.len()];
        let mut may = |id: NodeId, truth: bool| {
            conditions[id.index()][usize::from(truth)] = true;
            format!("may_{truth}_{id}")
        };
        let needs_check = self.needs_check();
        let mut ways: Vec<Vec<String>> = vec![Vec::new(); graph.len()];
        for (id, guard, _) in self
            .evaluate_roots(&needs_check)
            .into_iter()
            .chain(self.charge_roots().map(|id| (id, None, Demand::Value)))
        {
            if probing[id.index()] {
                ways[id.index()].push(guard.map_or_else(|| "true".into(), |id| may(id, true)));
            }
        }

        // Propagate each user's liveness to the operands it would actually
        // read. A loop tests its condition even if its body never executes.
        let mut liveness = Vec::new();
        for (at, node) in graph.nodes().iter().enumerate().rev() {
            if ways[at].is_empty() {
                continue;
            }
            let id = NodeId::from_index(at);
            let live = format!("live_{id}");
            liveness.push(format!("        let {live} = {};", ways[at].join(" || ")));
            let mut read = |operand: NodeId, guards: &[(NodeId, bool)]| {
                if probing[operand.index()] {
                    let mut path = live.clone();
                    for &(guard, truth) in guards {
                        path.push_str(" && ");
                        path.push_str(&may(guard, truth));
                    }
                    ways[operand.index()].push(path);
                }
            };
            // What a loop carries is read on entry only for a consumer in
            // the body or after the loop, under that consumer's conditions.
            if self.is_needed(at) {
                if let Some(&(of, place)) = self.carried_of.get(&id) {
                    read(self.carried(of, place).initial, &[]);
                }
            }
            match &node.kind {
                NodeKind::Loop(body) => {
                    let enters = (body.entry_condition, true);
                    read(body.entry_condition, &[]);
                    read(body.condition, &[enters]);
                    // The predicate's statements run at the first test too.
                    Self::checked_reads(&body.test_checks, &needs_check, |value, guard, _| {
                        match guard {
                            Some(guard) => read(value, &[(guard, true)]),
                            None => read(value, &[]),
                        }
                    });
                    for (place, carried) in body.carried.iter().enumerate() {
                        if self.carry_is_read(id, place, |at| self.is_needed(at)) {
                            read(carried.updated, &[enters]);
                        }
                    }
                    Self::checked_reads(&body.checks, &needs_check, |value, guard, _| {
                        if let Some(guard) = guard {
                            read(value, &[enters, (guard, true)]);
                        } else {
                            read(value, &[enters]);
                        }
                    });
                }
                _ => {
                    let demand = self.demand(at);
                    self.operand_reads(id, demand, &needs_check, |operand, demand, guards| {
                        if demand != Demand::None {
                            read(operand, guards);
                        }
                    });
                }
            }
        }

        self.bind_probe_conditions(conditions, lines)?;
        lines.extend(liveness);
        Ok(())
    }

    /// Follow what an evaluation reads, including the checks that can fail:
    /// for each node, whether its value, its errors or nothing is read. A
    /// loop needs its test and effects even if it returns no value. A read of
    /// a carried value (in the body or after exit) keeps its entry and update,
    /// which can in turn read other carried variables.
    fn evaluation_nodes(
        &self,
        roots: impl IntoIterator<Item = (NodeId, Demand)>,
        needs_check: &[bool],
    ) -> Vec<Demand> {
        let graph = &self.model.graph;
        let mut demands = vec![Demand::None; graph.len()];
        let mut pending: Vec<_> = roots.into_iter().collect();
        while let Some((id, mut demand)) = pending.pop() {
            // A node that can fail is evaluated to test it.
            if demand == Demand::Errors && self.can_fail(id) {
                demand = Demand::Value;
            }
            if demand <= demands[id.index()] {
                continue;
            }
            demands[id.index()] = demand;
            match &graph.node(id).kind {
                NodeKind::Loop(body) => {
                    pending.push((body.entry_condition, Demand::Value));
                    pending.push((body.condition, Demand::Value));
                    let checks: Vec<_> = body
                        .test_checks
                        .iter()
                        .chain(&body.checks)
                        .copied()
                        .collect();
                    Self::checked_reads(&checks, needs_check, |id, _, demand| {
                        pending.push((id, demand));
                    });
                }
                NodeKind::Carried { .. } | NodeKind::LoopResult { .. }
                    if demand == Demand::Value =>
                {
                    let (of, place) = self.carried_of[&id];
                    let carried = self.carried(of, place);
                    pending.extend(
                        [of, carried.initial, carried.updated].map(|id| (id, Demand::Value)),
                    );
                }
                _ => self.operand_reads(id, demand, needs_check, |operand, demand, _| {
                    pending.push((operand, demand));
                }),
            }
        }
        demands
    }

    /// Marks what `evaluate` reads of every node: the resistive part of the
    /// terminal currents, both parts of the values and guards of executed
    /// statements, and the branch voltages used by `gmin`; and what
    /// `evaluate_charge` reads: the charge of the terminal currents.
    fn find_needed(&mut self) {
        let needs_check = self.needs_check();
        let roots = self
            .evaluate_roots(&needs_check)
            .into_iter()
            .map(|(id, _, demand)| (id, demand));
        let graph = &self.model.graph;
        self.needed = self.evaluation_nodes(roots, &needs_check);
        self.needed_charge = self.evaluation_nodes(
            self.charge_roots()
                .chain(self.integral_roots())
                .map(|id| (id, Demand::Value)),
            &needs_check,
        );
        self.flow_nodes = graph.reachable(
            self.model
                .flows
                .iter()
                .chain(&self.model.currents)
                .flatten()
                .chain(self.model.unknowns.iter().map(|u| &u.residual))
                .chain(&self.model.discarded_flows)
                .copied(),
        );
        self.reads_ddt = graph.reads_ddt();
    }

    /// Collects the loops of the graph and what stands in them. Operands
    /// precede their users, so a placeholder and the results of a loop are
    /// known once its node is reached.
    fn find_loops(&mut self) {
        let mut loops = Vec::new();
        let mut carried_of = HashMap::new();
        let mut results_of: HashMap<NodeId, Vec<(usize, NodeId)>> = HashMap::new();
        let mut variants = vec![false; self.model.graph.len()];
        for index in 0..self.model.graph.len() {
            let id = NodeId::from_index(index);
            let node = self.model.graph.node(id);
            variants[index] = matches!(node.kind, NodeKind::Carried { .. }) || {
                let mut variant = false;
                node.kind
                    .each_operand(|operand| variant |= variants[operand.index()]);
                variant
            };
            match &node.kind {
                NodeKind::Loop(this) => {
                    for (place, carried) in this.carried.iter().enumerate() {
                        carried_of.insert(carried.placeholder, (id, place));
                    }
                    results_of.insert(id, Vec::new());
                    loops.push((id, this.as_ref()));
                }
                NodeKind::LoopResult { of, index: place } => {
                    carried_of.insert(id, (*of, *place));
                    results_of.entry(*of).or_default().push((*place, id));
                }
                _ => {}
            }
        }
        self.loops = loops;
        self.carried_of = carried_of;
        self.results_of = results_of;
        self.variants = variants;
    }

    /// The refusal of a test for an error that reads `ddt`. `evaluate` holds
    /// every `ddt` at zero and has no history, so in a transient step it
    /// would report the status of another point.
    fn ddt_decides_an_error(&self, site: &Site) -> EmitError {
        self.unsupported(
            "the time derivative `ddt` decides whether an evaluation is in error: the emitted `evaluate` holds `ddt` at zero and has no history, so it cannot report that error in a transient step"
                .to_owned(),
            site,
        )
    }

    /// What the two evaluations read of node `index`.
    fn demand(&self, index: usize) -> Demand {
        self.needed[index].max(self.needed_charge[index])
    }

    /// Whether either evaluation reads the value of node `index`.
    fn is_needed(&self, index: usize) -> bool {
        self.demand(index) == Demand::Value
    }

    /// For each node, whether it reads a voltage input that touches each net.
    /// A placeholder reads what the variable carries into the loop and what
    /// the body carries out, and the body is settled before both are known,
    /// so the pass repeats until no placeholder changes.
    fn find_dependencies(&mut self) {
        let nets = self.unknowns();
        let mut depends = vec![vec![false; nets]; self.model.graph.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for index in 0..self.model.graph.len() {
                if !self.is_needed(index) {
                    continue;
                }
                let id = NodeId::from_index(index);
                let node = self.model.graph.node(id);
                if let NodeKind::Carried { .. } = node.kind {
                    continue;
                }
                if let NodeKind::Input(Input::Flow(k)) = node.kind {
                    depends[index][self.model.nets.len() + k] = true;
                    continue;
                }
                if let NodeKind::Input(Input::Voltage(k)) = node.kind {
                    let voltage = &self.model.voltages[k];
                    depends[index][voltage.plus] = true;
                    if let Some(minus) = voltage.minus {
                        depends[index][minus] = true;
                    }
                    continue;
                }
                let mut row = vec![false; nets];
                node.kind.each_operand(|operand| {
                    for net in 0..nets {
                        row[net] |= depends[operand.index()][net];
                    }
                });
                if row != depends[index] {
                    depends[index] = row;
                    changed = true;
                }
                if let NodeKind::Loop(this) = &node.kind {
                    for carried in &this.carried {
                        for net in 0..nets {
                            let varies = depends[carried.initial.index()][net]
                                || depends[carried.updated.index()][net];
                            let placeholder = &mut depends[carried.placeholder.index()][net];
                            if varies && !*placeholder {
                                *placeholder = true;
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        self.depends = depends;
    }

    /// The derivative of every node with respect to every net. A loop's
    /// placeholder reads the derivative of its updated value, which may
    /// itself depend on a placeholder. Repeat until those edges settle.
    fn find_slopes(&mut self) {
        let nets = self.unknowns();
        let mut slopes = vec![vec![None; nets]; self.model.graph.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for index in 0..self.model.graph.len() {
                if !self.is_needed(index) {
                    continue;
                }
                for net in 0..nets {
                    let slope = self.slope_rule(NodeId::from_index(index), net, &slopes);
                    if slope != slopes[index][net] {
                        slopes[index][net] = slope;
                        changed = true;
                    }
                }
            }
        }
        self.slopes = slopes;
    }

    /// The variable holding the derivative of `operand` with respect to `net`,
    /// when that derivative is not zero by construction.
    fn slope_of(operand: NodeId, net: usize, slopes: &[Vec<Option<Slope>>]) -> Option<String> {
        slopes[operand.index()][net]
            .as_ref()
            .map(|_| format!("d{net}_n{}", operand.index()))
    }

    /// Which derivatives the current or charge roots need, including the
    /// entry and update derivatives of any carried locals they read.
    fn kept_slopes(&self, roots: impl Iterator<Item = NodeId>) -> Vec<Vec<bool>> {
        let nets = self.unknowns();
        let mut kept = vec![vec![false; nets]; self.model.graph.len()];
        let mut pending = Vec::new();
        for root in roots {
            for (net, slope) in self.slopes[root.index()].iter().enumerate() {
                if slope.is_some() {
                    pending.push((root, net));
                }
            }
        }
        while let Some((id, net)) = pending.pop() {
            if kept[id.index()][net] {
                continue;
            }
            kept[id.index()][net] = true;
            let slope = self.slopes[id.index()][net].as_ref().expect("a kept slope");
            pending.extend(slope.reads.iter().map(|&operand| (operand, net)));
        }
        kept
    }

    /// Rust for the exponent's dependence on this net after binding.
    fn exponent_activity(&self, y: NodeId, net: usize) -> Option<String> {
        use crate::activity::{Activity, Bit, Test};
        let (plan, active) = Activity::exponent(&self.model.graph, y, |input| match input {
            Input::Voltage(i) => {
                let v = &self.model.voltages[i];
                v.plus == net || v.minus == Some(net)
            }
            Input::Flow(i) => self.model.nets.len() + i == net,
            _ => false,
        });
        let name = |bit| match bit {
            Bit::Constant(b) => b.to_string(),
            Bit::Test(i) => format!("a{i}"),
        };
        if let Bit::Constant(b) = active {
            return b.then(|| "true".to_string());
        }
        let nonzero = |id| format!("{id} != {}", zero_of(self.model.graph.node(id).ty));
        let mut code = String::from("{ ");
        for (i, test) in plan.tests.iter().enumerate() {
            let expr = match *test {
                Test::Differs(id, value) => format!("f64::from({id}) != {value}.0"),
                Test::And(a, b) => format!("{} && {}", name(a), name(b)),
                Test::Or(a, b) => format!("{} || {}", name(a), name(b)),
                Test::Select(c, a, b) => {
                    format!("if {} {{ {} }} else {{ {} }}", nonzero(c), name(a), name(b))
                }
                Test::SimparamAbsent(ref name) => format!(
                    "!support::has_simparameter(&self.simparams, {})",
                    self.simparam_name(name, Context::Evaluate)
                ),
            };
            write!(code, "let a{i} = {expr}; ").unwrap();
        }
        write!(code, "{} }}", name(active)).unwrap();
        Some(code)
    }

    /// The derivative of `id` with respect to the potential of `net`, by the
    /// rules of the derivative stage in plain arithmetic: `None` where it is
    /// zero by construction. `slopes` holds the derivatives found so far.
    fn slope_rule(&self, id: NodeId, net: usize, slopes: &[Vec<Option<Slope>>]) -> Option<Slope> {
        fn either(text: String, varies: bool) -> Option<String> {
            varies.then_some(text)
        }
        let index = id.index();
        if !self.depends[index][net] || self.model.graph.node(id).ty == Type::Integer {
            return None;
        }
        let mut reads = Vec::new();
        let mut d = |operand: NodeId| {
            let slope = Self::slope_of(operand, net, slopes);
            if slope.is_some() {
                reads.push(operand);
            }
            slope
        };
        let term = |slope: Option<String>, partial: String| {
            slope.map(|slope| format!("support::term({slope}, {partial})"))
        };
        let over = |slope: Option<String>, divisor: String| {
            slope.map(|slope| format!("support::over({slope}, {divisor})"))
        };
        let value = |operand: NodeId| Self::var(operand);
        let real = |operand: NodeId| {
            if self.model.graph.node(operand).ty == Type::Integer {
                format!("f64::from({})", Self::var(operand))
            } else {
                Self::var(operand)
            }
        };
        let zero = |slope: Option<String>| slope.unwrap_or_else(|| "0.0".to_owned());
        let node = self.model.graph.node(id);
        let power = |a, b, da: Option<String>, db: Option<String>| {
            let (x, y, result) = (real(a), real(b), value(id));
            match self.exponent_activity(b, net) {
                None => da.map(|da| format!("support::power_slope({x}, {y}, {result}, {da}, 0.0)")),
                Some(active) => Some(format!(
                    "support::bound_power_slope({x}, {y}, {result}, {}, {}, {active})",
                    zero(da),
                    zero(db)
                )),
            }
        };
        let text = match &node.kind {
            NodeKind::Input(Input::Voltage(k)) => {
                let voltage = &self.model.voltages[*k];
                Some(if voltage.plus == net {
                    "1.0".to_owned()
                } else {
                    "-1.0".to_owned()
                })
            }
            NodeKind::Input(Input::Flow(_)) => Some("1.0".to_owned()),
            NodeKind::Input(_)
            | NodeKind::Integer(_)
            | NodeKind::Real(_)
            | NodeKind::SimparamAbsent { .. } => None,
            NodeKind::Unary(UnaryOp::Plus, a) | NodeKind::ToReal(a) => d(*a),
            NodeKind::Unary(UnaryOp::Minus, a) => d(*a).map(|slope| format!("-{slope}")),
            NodeKind::Unary(..) | NodeKind::ToInteger(_) => None,
            NodeKind::NetSum(terms) => {
                let parts: Vec<String> = terms.iter().filter_map(|&t| d(t)).collect();
                (!parts.is_empty()).then(|| terminal_sum(&parts))
            }
            NodeKind::Binary(BinaryOp::Add, a, b) => match (d(*a), d(*b)) {
                (None, None) => None,
                (Some(only), None) | (None, Some(only)) => Some(only),
                (Some(a), Some(b)) => Some(format!("{a} + {b}")),
            },
            NodeKind::Binary(BinaryOp::Subtract, a, b) => match (d(*a), d(*b)) {
                (None, None) => None,
                (Some(only), None) => Some(only),
                (None, Some(only)) => Some(format!("-{only}")),
                (Some(a), Some(b)) => Some(format!("{a} - {b}")),
            },
            NodeKind::Binary(BinaryOp::Multiply, a, b) => match (d(*a), d(*b)) {
                (None, None) => None,
                (Some(only), None) => Some(format!("{only} * {}", value(*b))),
                (None, Some(only)) => Some(format!("{only} * {}", value(*a))),
                (Some(da), Some(db)) => Some(format!(
                    "support::product_slope({}, {}, {da}, {db})",
                    value(*a),
                    value(*b)
                )),
            }
            .map(|slope| {
                if let Some((base, factor)) =
                    crate::diff::removable_power_product(&self.model.graph, *a, *b)
                {
                    format!("if {base} == 0.0 && {factor} == 0.0 {{ 0.0 }} else {{ {slope} }}")
                } else {
                    slope
                }
            }),
            NodeKind::Binary(BinaryOp::Divide, a, b) => match d(*b) {
                None => over(d(*a), value(*b)),
                Some(db) => Some(format!(
                    "support::quotient_slope({}, {}, {}, {db})",
                    value(*a),
                    value(*b),
                    zero(d(*a))
                )),
            },
            NodeKind::Binary(BinaryOp::Power, a, b) => power(*a, *b, d(*a), d(*b)),
            NodeKind::Binary(..) => None,
            NodeKind::Call(function, args) => {
                let x = real(args[0]);
                let dx = d(args[0]);
                let y = || real(args[1]);
                let mut dy = || d(args[1]);
                let own = value(id);
                match function {
                    Function::Ln => over(dx, x),
                    Function::Log10 => dx.map(|dx| format!("support::log10_slope({x}, {dx})")),
                    Function::Exp => term(dx, own),
                    Function::Sqrt => over(dx, format!("2.0 * {own}")),
                    Function::Abs => dx.map(|dx| format!("support::abs_slope({x}, {dx})")),
                    Function::Floor | Function::Ceil => None,
                    Function::Vt => term(
                        dx,
                        "self.constants.boltzmann / self.constants.charge".to_owned(),
                    ),
                    Function::Min => {
                        let (y, dy) = (y(), dy());
                        let varies = dx.is_some() || dy.is_some();
                        either(
                            format!("support::min_slope({x}, {y}, {}, {})", zero(dx), zero(dy)),
                            varies,
                        )
                    }
                    Function::Max => {
                        let (y, dy) = (y(), dy());
                        let varies = dx.is_some() || dy.is_some();
                        either(
                            format!("support::max_slope({x}, {y}, {}, {})", zero(dx), zero(dy)),
                            varies,
                        )
                    }
                    Function::Pow => power(args[0], args[1], dx, dy()),
                    Function::Sin => term(dx, format!("{x}.cos()")),
                    Function::Cos => term(dx, format!("-{x}.sin()")),
                    Function::Tan => term(dx, format!("1.0 + {own} * {own}")),
                    Function::Asin => over(dx, format!("((1.0 - {x}) * (1.0 + {x})).sqrt()")),
                    Function::Acos => over(dx, format!("((1.0 - {x}) * (1.0 + {x})).sqrt()"))
                        .map(|slope| format!("-{slope}")),
                    Function::Atan => {
                        dx.map(|dx| format!("support::atan2_slope({x}, 1.0, {dx}, 0.0)"))
                    }
                    Function::Atan2 => {
                        let (y, dy) = (y(), dy());
                        let varies = dx.is_some() || dy.is_some();
                        either(
                            format!("support::atan2_slope({x}, {y}, {}, {})", zero(dx), zero(dy)),
                            varies,
                        )
                    }
                    Function::Sinh => term(dx, format!("{x}.cosh()")),
                    Function::Cosh => term(dx, format!("{x}.sinh()")),
                    Function::Tanh => over(over(dx, format!("{x}.cosh()")), format!("{x}.cosh()")),
                    Function::Asinh => over(dx, format!("{x}.hypot(1.0)")),
                    Function::Acosh => over(dx, format!("({x} - 1.0).sqrt() * ({x} + 1.0).sqrt()")),
                    Function::Atanh => over(dx, format!("(1.0 - {x}) * (1.0 + {x})")),
                    Function::Hypot => {
                        let (y, dy) = (y(), dy());
                        let varies = dx.is_some() || dy.is_some();
                        either(
                            format!(
                                "support::hypot_slope({x}, {y}, {own}, {}, {})",
                                zero(dx),
                                zero(dy)
                            ),
                            varies,
                        )
                    }
                }
            }
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => {
                let (then, otherwise) = (d(*then), d(*otherwise));
                let varies = then.is_some() || otherwise.is_some();
                either(
                    self.select(*condition, &zero(then), &zero(otherwise), Type::Real),
                    varies,
                )
            }
            // A supplied simulation parameter does not vary with the
            // voltages; otherwise the fallback's derivative is the call's.
            NodeKind::Simparam { name, fallback } => {
                let slope = fallback.and_then(d)?;
                Some(format!(
                    "support::simparameter_slope(&self.simparams, {}, {slope})",
                    self.simparam_name(name, Context::Evaluate)
                ))
            }
            // At an operating point `ddt` has zero voltage derivative.
            NodeKind::Ddt(_) => None,
            // A carried variable, in the body or after the loop, has the
            // derivative of the local the loop keeps it in.
            NodeKind::Carried { .. } | NodeKind::LoopResult { .. } => {
                let (of, place) = self.carried_of[&id];
                let carried = self.carried(of, place);
                // An identity update keeps the derivative in the same local.
                reads.extend(
                    [carried.initial, carried.updated]
                        .into_iter()
                        .filter(|&end| {
                            end != carried.placeholder && slopes[end.index()][net].is_some()
                        }),
                );
                (!reads.is_empty()).then(|| format!("d{net}_c{}", carried.placeholder.index()))
            }
            // A loop counts its iterations.
            NodeKind::Loop(_) => None,
        };
        text.map(|text| Slope { text, reads })
    }

    /// The `place`th carried variable of loop `of`.
    fn carried(&self, of: NodeId, place: usize) -> &Carried {
        let NodeKind::Loop(this) = &self.model.graph.node(of).kind else {
            unreachable!("a loop");
        };
        &this.carried[place]
    }

    /// Whether the derivative of the `place`th carried variable of a loop
    /// with respect to `net` is written: the body reads it through the
    /// placeholder, or a root reads it after the loop.
    fn carried_slope_needed(
        &self,
        of: NodeId,
        place: usize,
        net: usize,
        kept: &[Vec<bool>],
    ) -> bool {
        kept[self.carried(of, place).placeholder.index()][net]
            || self.results_of[&of]
                .iter()
                .any(|(at, result)| *at == place && kept[result.index()][net])
    }
}

impl Emitter<'_> {
    /// A numeric operand in a real-valued operation.
    fn real(&self, id: NodeId) -> String {
        if self.model.graph.node(id).ty == Type::Integer {
            format!("f64::from({id})")
        } else {
            id.to_string()
        }
    }

    /// Every non-leaf expression reads typed node variables in both the
    /// binder and the evaluator. Only leaf inputs depend on the context.
    fn expression(&self, id: NodeId, context: Context) -> Result<String, EmitError> {
        let node = self.model.graph.node(id);
        let ty = node.ty;
        let text = match &node.kind {
            NodeKind::Input(input) => self.input(*input, context, &node.site)?,
            NodeKind::Integer(i) => i.to_string(),
            NodeKind::Real(x) => format!("{x:?}"),
            NodeKind::Unary(UnaryOp::Plus, a) => a.to_string(),
            NodeKind::Unary(UnaryOp::Minus, a) if ty == Type::Integer => {
                format!("{a}.wrapping_neg()")
            }
            NodeKind::Unary(UnaryOp::Minus, a) => format!("-{a}"),
            NodeKind::Unary(UnaryOp::LogicalNot, a) => {
                format!(
                    "i32::from({a} == {})",
                    zero_of(self.model.graph.node(*a).ty)
                )
            }
            NodeKind::Unary(UnaryOp::BitwiseNot, a) => format!("!{a}"),
            NodeKind::Unary(UnaryOp::ReductionAnd, a) => format!("i32::from({a} == -1)"),
            NodeKind::Unary(UnaryOp::ReductionNand, a) => format!("i32::from({a} != -1)"),
            NodeKind::Unary(UnaryOp::ReductionOr, a) => format!("i32::from({a} != 0)"),
            NodeKind::Unary(UnaryOp::ReductionNor, a) => format!("i32::from({a} == 0)"),
            NodeKind::Unary(UnaryOp::ReductionXor, a) => {
                format!("i32::from({a}.count_ones() % 2 == 1)")
            }
            NodeKind::Unary(UnaryOp::ReductionXnor, a) => {
                format!("i32::from({a}.count_ones() % 2 == 0)")
            }
            NodeKind::NetSum(terms) => {
                let parts: Vec<_> = terms.iter().map(|&term| self.real(term)).collect();
                terminal_sum(&parts)
            }
            NodeKind::ToReal(a) => format!("f64::from({a})"),
            NodeKind::ToInteger(a) => return self.to_integer(*a, context, &node.site),
            NodeKind::Binary(op, a, b) => self.binary(*op, *a, *b, &node.site)?,
            NodeKind::Call(function, args) => {
                self.call(*function, args, ty, context, &node.site)?
            }
            NodeKind::Simparam { name, fallback } => {
                let simparams = match context {
                    Context::Evaluate => "&self.simparams",
                    Context::Bind(BindTarget::Parameter(_)) => "simparams",
                    Context::Bind(BindTarget::Collapse) => {
                        return Err(self.unsupported(
                            "a collapse cannot depend on a simulation parameter".to_owned(),
                            &node.site,
                        ));
                    }
                };
                let fallback = match fallback {
                    Some(fallback) => format!("Some({fallback})"),
                    None => "None".to_owned(),
                };
                format!(
                    "support::simparameter({simparams}, {}, {fallback})",
                    self.simparam_name(name, context)
                )
            }
            NodeKind::SimparamAbsent { name } => match context {
                Context::Evaluate => format!(
                    "i32::from(!support::has_simparameter(&self.simparams, {}))",
                    self.simparam_name(name, context)
                ),
                Context::Bind(_) => {
                    return Err(self.unsupported(
                        "a bound value cannot depend on a simulation parameter".to_owned(),
                        &node.site,
                    ));
                }
            },
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => self.select(*condition, &then.to_string(), &otherwise.to_string(), ty),
            // Only a successfully split flow gives `ddt` a charge term.
            // Its operating-point value is zero (LRM 4.5.3).
            NodeKind::Ddt(_) if self.flow_nodes[id.index()] => "0.0".to_owned(),
            NodeKind::Ddt(_) => {
                return Err(self.unsupported(
                    "the time derivative `ddt` reaches a value no flow reads: the emitter writes a `ddt` only as the charge of a flow, which the split separates first, and such a value has no operating-point form"
                        .to_owned(),
                    &node.site,
                ))
            }
            // A loop is written where its node stands (see `write_nodes`);
            // its parts name the local of the variable it carries.
            NodeKind::Carried { .. } => match context {
                Context::Evaluate => format!("c{}", id.index()),
                Context::Bind(_) => return Err(self.no_loop(context, &node.site)),
            },
            NodeKind::LoopResult { of, index: place } => match context {
                Context::Evaluate => format!("c{}", self.carried(*of, *place).placeholder.index()),
                Context::Bind(_) => return Err(self.no_loop(context, &node.site)),
            },
            NodeKind::Loop(_) => match context {
                Context::Evaluate => format!("count_{id}"),
                Context::Bind(_) => return Err(self.no_loop(context, &node.site)),
            },
        };
        Ok(text)
    }

    /// A loop stands in no constant expression: the lowering allows none.
    fn no_loop(&self, context: Context, site: &Site) -> EmitError {
        match context {
            Context::Bind(BindTarget::Parameter(parameter)) => self.unsupported(
                format!(
                    "the default or a range of parameter '{}' holds a loop, which is not a constant expression",
                    self.model.parameters[parameter].name
                ),
                site,
            ),
            Context::Bind(BindTarget::Collapse) => self.unsupported(
                "the condition of a zero potential contribution holds a loop, which is not supported"
                    .to_owned(),
                site,
            ),
            Context::Evaluate => unreachable!("`write_nodes` writes a loop where its node stands"),
        }
    }

    fn select(&self, condition: NodeId, then: &str, otherwise: &str, ty: Type) -> String {
        let zero = zero_of(self.model.graph.node(condition).ty);
        let choose = if ty == Type::Integer {
            "choose_i32"
        } else {
            "choose"
        };
        format!("support::{choose}({condition} == {zero}, {then}, {otherwise})")
    }

    /// Write a value and, only when reading it can fail, a separate error flag.
    /// Keeping errors apart from IEEE values lets comparisons and min/max use
    /// their specified NaN behavior without concealing a domain violation.
    fn write_value(
        &self,
        id: NodeId,
        demand: Demand,
        context: Context,
        pad: &str,
        fallible: &mut [bool],
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        let node = self.model.graph.node(id);
        if demand == Demand::Value {
            let value = self.expression(id, context)?;
            lines.push(format!("{pad}let {id}: {} = {value};", rust_type(node.ty)));
        }
        let bad = |arg: NodeId| format!("bad_{arg}");
        let truth = |arg: NodeId| format!("{arg} != {}", zero_of(self.model.graph.node(arg).ty));
        let mut errors = Vec::new();
        match &node.kind {
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } if node.short_circuit => {
                if fallible[condition.index()] {
                    errors.push(bad(*condition));
                }
                if fallible[then.index()] || fallible[otherwise.index()] {
                    if self.reads_ddt[condition.index()] {
                        return Err(self.ddt_decides_an_error(&node.site));
                    }
                    let arm = |arg: NodeId| {
                        if fallible[arg.index()] {
                            bad(arg)
                        } else {
                            "false".into()
                        }
                    };
                    errors.push(format!(
                        "if {} {{ {} }} else {{ {} }}",
                        truth(*condition),
                        arm(*then),
                        arm(*otherwise)
                    ));
                }
            }
            NodeKind::Binary(op @ (BinaryOp::LogicalAnd | BinaryOp::LogicalOr), a, b)
                if node.short_circuit =>
            {
                if fallible[a.index()] {
                    errors.push(bad(*a));
                }
                if fallible[b.index()] {
                    if self.reads_ddt[a.index()] {
                        return Err(self.ddt_decides_an_error(&node.site));
                    }
                    let read_right = if *op == BinaryOp::LogicalAnd {
                        truth(*a)
                    } else {
                        format!("!({})", truth(*a))
                    };
                    errors.push(format!("{read_right} && {}", bad(*b)));
                }
            }
            _ => node.kind.each_operand(|arg| {
                if fallible[arg.index()] {
                    errors.push(bad(arg));
                }
            }),
        }
        if matches!(node.kind, NodeKind::Binary(BinaryOp::Power, ..)) && self.reads_ddt[id.index()]
        {
            return Err(self.ddt_decides_an_error(&node.site));
        }
        match &node.kind {
            NodeKind::Call(function, args) => {
                if let Some(domain) = function.domain() {
                    if args.iter().any(|arg| self.reads_ddt[arg.index()]) {
                        return Err(self.ddt_decides_an_error(&node.site));
                    }
                    let x = args[0];
                    let y = args
                        .get(1)
                        .map(|arg| format!("f64::from({arg})"))
                        .unwrap_or_else(|| "0.0".into());
                    errors.push(format!(
                        "support::Domain::{domain:?}.excludes(f64::from({x}), {y})"
                    ));
                }
            }
            NodeKind::Binary(BinaryOp::Power, x, y) => errors.push(format!(
                "support::Domain::Power.excludes(f64::from({x}), f64::from({y}))"
            )),
            NodeKind::ToInteger(x) if matches!(context, Context::Bind(_)) => errors.push(format!(
                "!(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&{x}.round())"
            )),
            // Without a fallback a missing simulation parameter is an error
            // the block reports by invalidating the lane.
            NodeKind::Simparam {
                name,
                fallback: None,
            } => errors.push(format!(
                "!support::has_simparameter({}, {})",
                simparams_of(context),
                self.simparam_name(name, context)
            )),
            _ => {}
        }
        if !errors.is_empty() {
            fallible[id.index()] = true;
            // The splitter recognizes unannotated bad_ locals as bool.
            lines.push(format!("{pad}let bad_{id} = {};", errors.join(" || ")));
        }
        Ok(())
    }

    /// The expression of one input: a branch voltage, a parameter or the
    /// temperature, as `evaluate` or `bind` reads it.
    fn input(&self, input: Input, context: Context, site: &Site) -> Result<String, EmitError> {
        Ok(match (input, context) {
            (Input::Dynamic, Context::Evaluate) => i32::from(self.dynamic.get()).to_string(),
            (Input::Dynamic, Context::Bind(_)) => {
                return Err(self.unsupported(
                    "the equation of an idt is read as an instance binds".to_owned(),
                    site,
                ));
            }
            (Input::Voltage(k), Context::Evaluate) => {
                let voltage = &self.model.voltages[k];
                let plus = self.terminal[voltage.plus].expect("a terminal");
                let Some(minus) = voltage.minus else {
                    // A branch to ground reads the potential of its net.
                    return Ok(format!("v[{plus} * lanes + lane]"));
                };
                let minus = self.terminal[minus].expect("a terminal");
                format!("v[{plus} * lanes + lane] - v[{minus} * lanes + lane]")
            }
            (Input::Flow(k), Context::Evaluate) => {
                let at = self.terminal[self.model.nets.len() + k].expect("a flow terminal");
                format!("v[{at} * lanes + lane]")
            }
            (Input::Temperature, Context::Evaluate) => "self.columns.temperature[lane]".to_owned(),
            (Input::Mfactor, Context::Evaluate) => "self.columns.mfactor[lane]".to_owned(),
            (Input::Given(k), Context::Evaluate) => {
                let parameter = &self.model.parameters[k];
                // A localparam is never overridden (LRM 3.4).
                if Self::is_fixed(parameter) {
                    "0".to_owned()
                } else {
                    format!("i32::from(self.columns.{}[lane])", self.given[k])
                }
            }
            (Input::Mfactor, Context::Bind(BindTarget::Collapse)) => "mfactor".to_owned(),
            (Input::Given(k), Context::Bind(BindTarget::Collapse)) => {
                if Self::is_fixed(&self.model.parameters[k]) {
                    "0".to_owned()
                } else {
                    format!("i32::from({})", self.given[k])
                }
            }
            (Input::Connected(p), Context::Evaluate) => format!(
                "i32::from(self.columns.{}[lane])",
                self.connected[p].as_deref().expect("a connected flag")
            ),
            (Input::Connected(p), Context::Bind(BindTarget::Collapse)) => format!(
                "i32::from({})",
                self.connected[p].as_deref().expect("a connected flag")
            ),
            (Input::Connected(_), Context::Bind(BindTarget::Parameter(parameter))) => {
                let parameter = &self.model.parameters[parameter];
                return Err(self.unsupported(
                    format!(
                        "the default or a range of parameter '{}' reads $port_connected, which binds no connection",
                        parameter.name
                    ),
                    &parameter.site,
                ));
            }
            (Input::Mfactor, Context::Bind(BindTarget::Parameter(parameter))) => {
                let parameter = &self.model.parameters[parameter];
                return Err(self.unsupported(
                    format!(
                        "the default or a range of parameter '{}' reads $mfactor, which binds no multiplier: the emitter binds parameters without it",
                        parameter.name
                    ),
                    &parameter.site,
                ));
            }
            (Input::Given(_), Context::Bind(BindTarget::Parameter(parameter))) => {
                let parameter = &self.model.parameters[parameter];
                return Err(self.unsupported(
                    format!(
                        "the default or a range of parameter '{}' reads $param_given, which the emitter binds no value for",
                        parameter.name
                    ),
                    &parameter.site,
                ));
            }
            (Input::Parameter(k), Context::Evaluate) => {
                let field = &self.fields[k];
                if Self::is_fixed(&self.model.parameters[k]) {
                    format!("self.{field}[lane]")
                } else {
                    format!("self.columns.{field}[lane]")
                }
            }
            (Input::Parameter(k), Context::Bind(_)) => format!("p{k}"),
            (Input::Temperature, Context::Bind(_)) => "temperature".to_owned(),
            (Input::Flow(_), Context::Bind(BindTarget::Parameter(parameter))) => {
                let parameter = &self.model.parameters[parameter];
                return Err(self.unsupported(
                    format!(
                        "the default or a range of parameter '{}' reads a branch flow, which is not a constant",
                        parameter.name
                    ),
                    &parameter.site,
                ));
            }
            (Input::Flow(_), Context::Bind(BindTarget::Collapse)) => {
                return Err(self.unsupported(
                    "a zero potential contribution is decided by a branch flow, and the collapse of its nodes is bound per instance, before any flow is known"
                        .to_owned(),
                    site,
                ));
            }
            (Input::Voltage(_), Context::Bind(BindTarget::Parameter(parameter))) => {
                let parameter = &self.model.parameters[parameter];
                return Err(self.unsupported(
                    format!(
                        "the default or a range of parameter '{}' reads a branch voltage, which is not a constant",
                        parameter.name
                    ),
                    &parameter.site,
                ));
            }
            (Input::Voltage(_), Context::Bind(BindTarget::Collapse)) => {
                return Err(self.unsupported(
                    "a zero potential contribution is decided by a branch voltage, and the collapse of its nodes is bound per instance, before any voltage is known"
                        .to_owned(),
                    site,
                ));
            }
        })
    }

    /// A real as an integer (LRM 4.2.1.1). In `bind` the conversion can fail
    /// and names the parameter; in `evaluate` the emitter converts a literal
    /// only, as a varying real may have no integer value and the block
    /// returns no error.
    fn to_integer(&self, a: NodeId, context: Context, site: &Site) -> Result<String, EmitError> {
        match context {
            // The domain flag carries a failed conversion through the selected
            // path; an unused default or unselected arm cannot fail binding.
            Context::Bind(_) => Ok(format!("{}.round() as i32", Self::var(a))),
            Context::Evaluate => match self.model.graph.node(a).kind {
                NodeKind::Real(x)
                    if x.round() >= f64::from(i32::MIN) && x.round() <= f64::from(i32::MAX) =>
                {
                    Ok(format!("{}", x.round() as i32))
                }
                _ => Err(self.unsupported(
                    "a real converted to an integer that is not a literal: a varying real may have no integer value, and the emitter writes no trap for it"
                        .to_owned(),
                    site,
                )),
            },
        }
    }

    fn binary(&self, op: BinaryOp, a: NodeId, b: NodeId, site: &Site) -> Result<String, EmitError> {
        let text = if self.model.graph.node(a).ty == Type::Integer
            && self.model.graph.node(b).ty == Type::Integer
        {
            let (x, y) = (a, b);
            match op {
                BinaryOp::Add => format!("{x}.wrapping_add({y})"),
                BinaryOp::Subtract => format!("{x}.wrapping_sub({y})"),
                BinaryOp::Multiply => format!("{x}.wrapping_mul({y})"),
                BinaryOp::BitwiseAnd => format!("{x} & {y}"),
                BinaryOp::BitwiseOr => format!("{x} | {y}"),
                BinaryOp::BitwiseXor => format!("{x} ^ {y}"),
                BinaryOp::BitwiseXnor => format!("!({x} ^ {y})"),
                BinaryOp::ShiftLeft | BinaryOp::ArithmeticShiftLeft => {
                    format!("{x}.checked_shl({y} as u32).unwrap_or(0)")
                }
                BinaryOp::ShiftRight => format!(
                    "({x} as u32).checked_shr({y} as u32).unwrap_or(0) as i32"
                ),
                BinaryOp::ArithmeticShiftRight => format!("{x} >> ({y} as u32).min(31)"),
                BinaryOp::Less => format!("i32::from({x} < {y})"),
                BinaryOp::LessEqual => format!("i32::from({x} <= {y})"),
                BinaryOp::Greater => format!("i32::from({x} > {y})"),
                BinaryOp::GreaterEqual => format!("i32::from({x} >= {y})"),
                BinaryOp::Equal => format!("i32::from({x} == {y})"),
                BinaryOp::NotEqual => format!("i32::from({x} != {y})"),
                BinaryOp::LogicalAnd => format!("i32::from({x} != 0 && {y} != 0)"),
                BinaryOp::LogicalOr => format!("i32::from({x} != 0 || {y} != 0)"),
                BinaryOp::Divide => {
                    return Err(self.unsupported(
                        "integer division '/': a zero divisor has no value, and the emitter writes no trap for it"
                            .to_owned(),
                        site,
                    ))
                }
                BinaryOp::Modulo => {
                    return Err(self.unsupported(
                        "the integer remainder '%': a zero divisor has no value, and the emitter writes no trap for it"
                            .to_owned(),
                        site,
                    ))
                }
                BinaryOp::Power => {
                    return Err(self.unsupported(
                        "integer '**': a negative exponent has no integer value, and the emitter writes no trap for it"
                            .to_owned(),
                        site,
                    ))
                }
                other => {
                    return Err(self.unsupported(
                        format!("the operator '{}' over integers", other.symbol()),
                        site,
                    ))
                }
            }
        } else {
            let (x, y) = (self.real(a), self.real(b));
            match op {
                BinaryOp::Power => format!("{x}.powf({y})"),
                BinaryOp::Multiply => format!("{x} * {y}"),
                BinaryOp::Divide => format!("{x} / {y}"),
                BinaryOp::Add => format!("{x} + {y}"),
                BinaryOp::Subtract => format!("{x} - {y}"),
                BinaryOp::Less => format!("i32::from({x} < {y})"),
                BinaryOp::LessEqual => format!("i32::from({x} <= {y})"),
                BinaryOp::Greater => format!("i32::from({x} > {y})"),
                BinaryOp::GreaterEqual => format!("i32::from({x} >= {y})"),
                BinaryOp::Equal => format!("i32::from({x} == {y})"),
                BinaryOp::NotEqual => format!("i32::from({x} != {y})"),
                BinaryOp::LogicalAnd => format!("i32::from({x} != 0.0 && {y} != 0.0)"),
                BinaryOp::LogicalOr => format!("i32::from({x} != 0.0 || {y} != 0.0)"),
                BinaryOp::Modulo => {
                    return Err(self.unsupported(
                        "the real remainder '%': its derivative at a wrap needs the graph, which the emitted code does not carry"
                            .to_owned(),
                        site,
                    ))
                }
                other => {
                    return Err(self.unsupported(
                        format!("the operator '{}' over reals", other.symbol()),
                        site,
                    ))
                }
            }
        };
        Ok(text)
    }

    fn call(
        &self,
        function: Function,
        args: &[NodeId],
        ty: Type,
        context: Context,
        site: &Site,
    ) -> Result<String, EmitError> {
        let x = self.real(args[0]);
        let y = || self.real(args[1]);
        let integers = || format!("{}.{}({})", args[0], function.name(), args[1]);
        Ok(match function {
            Function::Ln => format!("{x}.ln()"),
            Function::Log10 => format!("{x}.log10()"),
            Function::Exp => format!("{x}.exp()"),
            Function::Sqrt => format!("{x}.sqrt()"),
            Function::Abs if ty == Type::Integer => format!("{}.wrapping_abs()", args[0]),
            Function::Abs => format!("{x}.abs()"),
            Function::Floor => format!("{x}.floor()"),
            Function::Ceil => format!("{x}.ceil()"),
            Function::Min if ty == Type::Integer => integers(),
            Function::Min => format!("support::min({x}, {})", y()),
            Function::Max if ty == Type::Integer => integers(),
            Function::Max => format!("support::max({x}, {})", y()),
            Function::Pow => format!("{x}.powf({})", y()),
            Function::Sin => format!("{x}.sin()"),
            Function::Cos => format!("{x}.cos()"),
            Function::Tan => format!("{x}.tan()"),
            Function::Asin => format!("{x}.asin()"),
            Function::Acos => format!("{x}.acos()"),
            Function::Atan => format!("{x}.atan()"),
            Function::Atan2 => format!("support::atan2({x}, {})", y()),
            Function::Sinh => format!("{x}.sinh()"),
            Function::Cosh => format!("{x}.cosh()"),
            Function::Tanh => format!("{x}.tanh()"),
            Function::Asinh => format!("{x}.asinh()"),
            Function::Acosh => format!("{x}.acosh()"),
            Function::Atanh => format!("{x}.atanh()"),
            Function::Hypot => format!("{x}.hypot({})", y()),
            Function::Vt => match context {
                Context::Evaluate => {
                    format!("self.constants.boltzmann * {x} / self.constants.charge")
                }
                Context::Bind(_) => {
                    return Err(self.unsupported(
                        "`$vt` in a constant expression: the emitter binds parameters without constants"
                            .to_owned(),
                        site,
                    ))
                }
            },
        })
    }
}

impl<'a> Emitter<'a> {
    /// The module file: header, the three types, `bind`, the constructors
    /// and the `Block`.
    fn write(&mut self, source: &str, options: &[String]) -> Result<String, EmitError> {
        self.find_loops();
        self.find_needed();
        self.find_terminals()?;
        self.find_dependencies();
        self.find_slopes();
        let model = self.model;
        let module = &model.name;
        let struct_name = type_name(module);
        let public: Vec<_> = model
            .parameters
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.local)
            .collect();
        let local_parameters: Vec<_> = public
            .iter()
            .filter(|(_, p)| Self::is_fixed(p))
            .map(|(_, p)| p.name.as_str())
            .collect();
        // A string parameter has no column unless `$simparam` names it or
        // `$param_given` reads it.
        let columns: Vec<_> = public
            .iter()
            .copied()
            .filter(|(k, p)| {
                !Self::is_fixed(p) && (p.ty != Type::String || self.named[*k] || self.queried[*k])
            })
            .collect();
        let ports = model.ports.len();
        let terminals = &self.terminals;
        let internal = terminals.len() - ports;
        let terminal_names: Vec<String> = terminals
            .iter()
            .map(|&at| format!("{:?}", self.unknown_name(at)))
            .collect();
        let flows = model.unknowns.len();
        let internal = internal - flows;
        let internal_names: Vec<String> = terminals[ports..ports + internal]
            .iter()
            .map(|&net| format!("{:?}", model.nets[net].name))
            .collect();
        let parameter_names: Vec<String> = public
            .iter()
            .map(|(_, p)| format!("{:?}", p.name))
            .collect();
        let module_doc = module.escape_debug();
        let source_doc = source.escape_debug();
        let mut args: Vec<_> = options.iter().map(|arg| shell_word(arg)).collect();
        args.extend(["--module".into(), shell_word(module), shell_word(source)]);
        let command = args.join(" ");
        let filename = ident(module);
        let mut lines: Vec<String> = Vec::new();
        match self.provenance {
            None => {
                lines.push(format!(
                    "//! The device `{module_doc}`, generated from `{source_doc}` by the `emit` example of"
                ));
                lines.push(
                    "//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate"
                        .to_owned(),
                );
                lines.push(
                    "//! regenerates the file and fails on a difference. From the repository root:"
                        .to_owned(),
                );
                lines.push("//!".to_owned());
                lines.push("//! ```text".to_owned());
                lines.push(format!(
                    "//! cargo run -p capsaicin-verilog-a --example emit -- {command} \\"
                ));
                lines.push(format!(
                    "//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/{filename}.rs"
                ));
                lines.push("//! ```".to_owned());
            }
            Some(provenance) => {
                let repository = provenance.repository.escape_debug();
                let revision = provenance.revision.escape_debug();
                let pinned_command = provenance.command.escape_debug();
                let arguments = if options.is_empty() {
                    String::new()
                } else {
                    format!(
                        " with the arguments `{}`",
                        options
                            .iter()
                            .map(|arg| shell_word(arg))
                            .collect::<Vec<_>>()
                            .join(" ")
                            .escape_debug()
                    )
                };
                lines.push(format!(
                    "//! The device `{module_doc}`, generated from `{source_doc}` of `{repository}` at"
                ));
                lines.push(format!(
                    "//! `{revision}` by the `emit` example of `capsaicin-verilog-a`{arguments} and laid out"
                ));
                lines.push(
                    "//! by `rustfmt`. The Rust is derived from the source, so it is written outside the"
                        .to_owned(),
                );
                lines.push(format!(
                    "//! repository and never committed: `{pinned_command}` writes it again. The notices"
                ));
                lines.push("//! the source's files carry, as they state them:".to_owned());
                lines.push("//!".to_owned());
                lines.push("//! ```text".to_owned());
                lines.extend(
                    provenance
                        .notices
                        .iter()
                        .map(|notice| format!("//! {notice}").trim_end().to_owned()),
                );
                lines.push("//! ```".to_owned());
            }
        }
        lines.push("#![allow(clippy::all)]".to_owned());
        lines.push(String::new());
        lines.push("use capsaicin::newton::{Block, Linearized};".to_owned());
        lines.push("use crate::support;".to_owned());
        lines.push(String::new());
        lines.push(format!(
            "/// The device `{module_doc}` as a block: one lane per instance, with the parameters"
        ));
        lines.push("/// and the temperature of each bound per instance in `columns`.".to_owned());
        if internal > 0 {
            lines.push(format!(
                "/// Its terminals are the {ports} ports, then the internal nodes {}.",
                internal_names.join(", ")
            ));
        }
        if flows > 0 {
            lines.push(format!(
                "/// Its last {flows} terminals are the branch flows the circuit solves for: each is"
            ));
            lines.push(
                "/// connected to an unknown of its own, whose value is the flow.".to_owned(),
            );
        }
        lines.push("#[derive(Debug, Clone, PartialEq)]".to_owned());
        lines.push(format!("pub struct {struct_name} {{"));
        lines.push(format!("    columns: {struct_name}Columns,"));
        for (k, p) in self.fixed_numbers() {
            lines.push(format!("    {}: Vec<{}>,", self.fields[k], rust_type(p.ty)));
        }
        if self.has_shorts() {
            lines.push(
                "    /// For each lane, the pairs of terminals that share a circuit node."
                    .to_owned(),
            );
            lines.push(format!(
                "    {}: Vec<Vec<(usize, usize)>>,",
                self.shorts_field
            ));
        }
        lines.push(
            "    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,"
                .to_owned(),
        );
        lines.push(
            "    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`."
                .to_owned(),
        );
        lines.push("    pub constants: support::Constants,".to_owned());
        lines.push(
            "    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until"
                .to_owned(),
        );
        lines.push(
            "    /// the circuit supplies them. A call naming one that is absent takes its fallback,"
                .to_owned(),
        );
        lines.push("    /// or marks the lane invalid when it writes none.".to_owned());
        lines.push("    pub simparams: Vec<support::Simparam>,".to_owned());
        lines.push("}".to_owned());
        lines.push(String::new());
        lines.push(format!(
            "/// One instance of `{module_doc}`: the value of each parameter it takes, and its"
        ));
        lines.push("/// temperature.".to_owned());
        lines.push("#[derive(Debug, Clone, PartialEq)]".to_owned());
        lines.push(format!("pub struct {struct_name}Instance {{"));
        for (k, parameter) in model.parameters.iter().enumerate() {
            if parameter.local && parameter.ty == Type::String {
                continue;
            }
            let public = if Self::is_fixed(parameter) {
                ""
            } else {
                "pub "
            };
            lines.push(format!(
                "    /// Parameter `{}`, {}.",
                parameter.name.escape_debug(),
                parameter.ty
            ));
            lines.push(format!(
                "    {public}{}: {},",
                self.fields[k],
                rust_type(parameter.ty)
            ));
            if self.queried[k] && !Self::is_fixed(parameter) {
                lines.push(format!(
                    "    /// Whether the instance overrides `{}`, as `$param_given` reads it (LRM 9.19).",
                    parameter.name.escape_debug()
                ));
                lines.push(format!("    pub {}: bool,", self.given[k]));
            }
        }
        lines.push("    /// `$temperature`, in kelvin.".to_owned());
        lines.push("    pub temperature: f64,".to_owned());
        if self.has_shorts() {
            lines.push(
                "    /// The terminals a zero potential contribution shorts in this instance."
                    .to_owned(),
            );
            lines.push(format!("    {}: Vec<(usize, usize)>,", self.shorts_field));
        }
        lines.push(
            "    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one."
                .to_owned(),
        );
        lines.push("    pub mfactor: f64,".to_owned());
        self.write_connected(&mut lines, false);
        if self.keeps_simparams() {
            lines.push(
                "    /// The simulation parameters the instance was bound with, from which a"
                    .to_owned(),
            );
            lines.push("    /// `localparam` is derived again for a block.".to_owned());
            lines.push(format!(
                "    {}: Vec<support::Simparam>,",
                self.simparams_field
            ));
        }
        lines.push("}".to_owned());
        lines.push(String::new());
        lines.push(format!(
            "/// The per-instance columns of a block of `{module_doc}`: one entry per lane."
        ));
        lines.push("#[derive(Debug, Clone, Default, PartialEq)]".to_owned());
        lines.push(format!("pub struct {struct_name}Columns {{"));
        for &(k, parameter) in &columns {
            lines.push(format!(
                "    /// The values of parameter `{}`, {}.",
                parameter.name.escape_debug(),
                parameter.ty
            ));
            lines.push(format!(
                "    pub {}: Vec<{}>,",
                self.fields[k],
                rust_type(parameter.ty)
            ));
            if self.queried[k] {
                lines.push(format!(
                    "    /// Whether each lane overrides parameter `{}`, as `$param_given` reads it.",
                    parameter.name.escape_debug()
                ));
                lines.push(format!("    pub {}: Vec<bool>,", self.given[k]));
            }
        }
        lines.push("    /// `$temperature` of each lane, in kelvin.".to_owned());
        lines.push("    pub temperature: Vec<f64>,".to_owned());
        lines.push("    /// `$mfactor` of each lane, the multiplier of the instance.".to_owned());
        lines.push("    pub mfactor: Vec<f64>,".to_owned());
        self.write_connected(&mut lines, true);
        lines.push("}".to_owned());
        lines.push(String::new());
        lines.extend(self.bind_body(&struct_name)?);
        lines.push(String::new());
        lines.push(format!("impl {struct_name} {{"));
        lines.push(
            "    /// The terminals of an instance: one per port of the module, in its order,"
                .to_owned(),
        );
        lines.push(
            "    /// then one per internal node the equations touch, in the order the module"
                .to_owned(),
        );
        lines.push("    /// declares them.".to_owned());
        lines.push(format!(
            "    pub const TERMINALS: usize = {};",
            terminals.len()
        ));
        lines.push(
            "    /// The name of each terminal: the port or the internal node whose potential"
                .to_owned(),
        );
        lines.push("    /// it reads.".to_owned());
        lines.push(format!(
            "    pub const TERMINAL_NAMES: [&'static str; {}] = [{}];",
            terminals.len(),
            terminal_names.join(", ")
        ));
        lines.push(
            "    /// The number of leading terminals that are ports, which other devices"
                .to_owned(),
        );
        lines.push(
            "    /// connect to. The rest are internal nodes: the circuit solves for their"
                .to_owned(),
        );
        lines.push("    /// potentials, and no other device connects to them.".to_owned());
        lines.push(format!("    pub const PORTS: usize = {ports};"));
        if flows > 0 {
            lines.push(
                "    /// The number of trailing terminals that are branch flows, in amperes."
                    .to_owned(),
            );
            lines.push(format!("    pub const FLOWS: usize = {flows};"));
        }
        lines.push(
            "    /// The parameters an instance binds by name, in the order the module declares them."
                .to_owned(),
        );
        lines.push(format!(
            "    pub const PARAMETERS: [&'static str; {}] = [{}];",
            public.len(),
            parameter_names.join(", ")
        ));
        lines.push(
            "    /// The parameters that are `localparam`, which an instance cannot override."
                .to_owned(),
        );
        lines.push(format!(
            "    pub const NOT_OVERRIDABLE: [&'static str; {}] = [{}];",
            local_parameters.len(),
            local_parameters
                .iter()
                .map(|name| format!("{name:?}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        let mut multiplier_names: Vec<String> = vec![format!("{:?}", "$mfactor")];
        multiplier_names.extend(
            model
                .mfactor_aliases
                .iter()
                .map(|alias| format!("{:?}", alias.name)),
        );
        lines.push(
            "    /// The names that override the multiplier of the instance (LRM 6.3.6, 9.18): the"
                .to_owned(),
        );
        lines.push(
            "    /// system parameter and each alias of it declared in the module.".to_owned(),
        );
        lines.push(format!(
            "    pub const MULTIPLIER_NAMES: [&'static str; {}] = [{}];",
            multiplier_names.len(),
            multiplier_names.join(", ")
        ));
        lines.push(String::new());
        lines.push("    /// The instances the block holds a column for.".to_owned());
        lines.push("    pub fn lanes(&self) -> usize {".to_owned());
        lines.push("        self.columns.temperature.len()".to_owned());
        lines.push("    }".to_owned());
        lines.push(String::new());
        lines.extend(self.new_body(&struct_name, &columns));
        lines.extend(self.missing_body()?);
        lines.push("}".to_owned());
        lines.push(String::new());
        lines.extend(self.evaluate_body(&struct_name)?);
        let mut text = lines.join("\n");
        text.push('\n');
        Ok(text)
    }

    fn free_parameters(&self) -> impl Iterator<Item = (usize, &Parameter)> {
        self.model
            .parameters
            .iter()
            .enumerate()
            .filter(|(_, p)| !Self::is_fixed(p))
    }

    /// The `connected` flag of each port a `$port_connected` reads (LRM
    /// 9.19), with the port's name: a `bool` on the instance, or a column
    /// of them.
    fn connected_ports(&self) -> impl Iterator<Item = (&str, &str)> {
        self.connected
            .iter()
            .enumerate()
            .filter_map(|(position, field)| {
                let field = field.as_deref()?;
                Some((
                    field,
                    self.model.nets[self.model.ports[position]].name.as_str(),
                ))
            })
    }

    /// The `connected` flag of each port a `$port_connected` reads: a
    /// `bool` on the instance, or a column of them.
    fn write_connected(&self, lines: &mut Vec<String>, column: bool) {
        for (field, port) in self.connected_ports() {
            if column {
                lines.push(format!(
                    "    /// Whether each lane connects the port `{}`, as `$port_connected` reads it.",
                    port.escape_debug()
                ));
                lines.push(format!("    pub {field}: Vec<bool>,"));
            } else {
                lines.push(format!(
                    "    /// Whether the instance connects the port `{}` to a net, as `$port_connected` reads it (LRM 9.19).",
                    port.escape_debug()
                ));
                lines.push(format!("    pub {field}: bool,"));
            }
        }
    }

    fn fixed_numbers(&self) -> impl Iterator<Item = (usize, &Parameter)> {
        self.model
            .parameters
            .iter()
            .enumerate()
            .filter(|(_, p)| Self::is_fixed(p) && p.ty != Type::String)
    }

    /// Computes `simulated`, visiting each node of the defaults once: a
    /// `localparam` is evaluated again from its default wherever the values
    /// bound before it are.
    fn find_simulated(&self) -> Vec<bool> {
        let graph = &self.model.graph;
        let mut simulated: Vec<bool> = Vec::with_capacity(self.model.parameters.len());
        // Whether each node reads a simulation parameter, once known.
        let mut reads: Vec<Option<bool>> = vec![None; graph.len()];
        let mut stack = Vec::new();
        for parameter in &self.model.parameters {
            let ParameterDefault::Number(root) = parameter.default else {
                simulated.push(false);
                continue;
            };
            stack.push(root);
            while let Some(&id) = stack.last() {
                if reads[id.index()].is_some() {
                    stack.pop();
                    continue;
                }
                let node = &graph.node(id).kind;
                let mut read = match *node {
                    NodeKind::Simparam { .. } => true,
                    NodeKind::Input(Input::Parameter(j)) => {
                        // A default names earlier parameters only.
                        Self::is_fixed(&self.model.parameters[j]) && simulated[j]
                    }
                    _ => false,
                };
                let pending = stack.len();
                node.each_operand(|arg| match reads[arg.index()] {
                    Some(arg) => read |= arg,
                    None => stack.push(arg),
                });
                if stack.len() == pending {
                    reads[id.index()] = Some(read);
                    stack.pop();
                }
            }
            simulated.push(reads[root.index()] == Some(true));
        }
        simulated
    }

    /// Whether some `localparam` depends on the simulation parameters, which
    /// the columns do not carry: an instance keeps those it was bound with.
    fn keeps_simparams(&self) -> bool {
        self.fixed_numbers().any(|(k, _)| self.simulated[k])
    }

    /// The `bind` of the instance type: defaults in declaration order,
    /// overrides by name, then the ranges.
    fn bind_body(&self, struct_name: &str) -> Result<Vec<String>, EmitError> {
        let module = &self.model.name;
        let mut lines = Vec::new();
        lines.push(format!("impl {struct_name}Instance {{"));
        lines.push(
            "    /// The instance at `temperature`, in kelvin, with `overrides` giving the"
                .to_owned(),
        );
        lines.push(
            "    /// value of a parameter by name; a parameter none of them names keeps its"
                .to_owned(),
        );
        lines.push(
            "    /// default. Each default is evaluated with the parameters declared before it"
                .to_owned(),
        );
        lines.push(
            "    /// (LRM 3.4), and every value is checked against the ranges of its parameter"
                .to_owned(),
        );
        lines.push(
            "    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`."
                .to_owned(),
        );
        if self.connected.iter().any(Option::is_some) {
            lines.push(
                "    /// Every port counts as connected (LRM 9.19), as a terminal of the block"
                    .to_owned(),
            );
            lines.push(
                "    /// always connects to a node of the circuit; an instance that leaves a port"
                    .to_owned(),
            );
            lines.push("    /// open sets its flag to `false` after binding.".to_owned());
        }
        let simulated = self.simulated.contains(&true);
        lines.push("    pub fn bind(".to_owned());
        lines.push("        temperature: f64,".to_owned());
        lines.push("        overrides: &[(&str, support::Argument)],".to_owned());
        lines.push("    ) -> Result<Self, support::BindError> {".to_owned());
        if simulated {
            lines.push("        Self::bind_with(temperature, overrides, &[])".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
            lines.extend(
                [
                    "    /// [`bind`](Self::bind) with the simulation parameters that a `$simparam`",
                    "    /// in a default reads (LRM 9.15). The values bound here do not change with",
                    "    /// the `simparams` of a block: set those to the same ones, so that binding",
                    "    /// and evaluation agree. A `localparam` of an instance edited afterwards is",
                    "    /// derived again, from the simulation parameters given here.",
                    "    pub fn bind_with(",
                    "        temperature: f64,",
                    "        overrides: &[(&str, support::Argument)],",
                    "        simparams: &[support::Simparam],",
                    "    ) -> Result<Self, support::BindError> {",
                ]
                .map(str::to_owned),
            );
        }
        lines.push(format!("        let module = {module:?};"));
        lines.push(format!(
            "        support::check_names(module, overrides, &{struct_name}::PARAMETERS, &{struct_name}::NOT_OVERRIDABLE, &{struct_name}::MULTIPLIER_NAMES)?;"
        ));
        lines.push(format!(
            "        let mfactor = support::multiplier(module, overrides, &{struct_name}::MULTIPLIER_NAMES)?;"
        ));
        let mut args = vec!["mfactor".to_owned(), "temperature".to_owned()];
        for (k, parameter) in self.free_parameters() {
            let name = &parameter.name;
            args.push(format!("p{k}"));
            let method = match parameter.ty {
                Type::Real => "real",
                Type::Integer => "integer",
                Type::String => "text",
            };
            let convert = if !parameter.typed && parameter.ty != Type::String {
                let variant = if parameter.ty == Type::Real {
                    "Real"
                } else {
                    "Integer"
                };
                format!("match value {{ support::Argument::{variant}(x) => Ok(*x), other => Err(support::BindError::wrong_type(module, {name:?}, other.clone())) }}")
            } else {
                format!("value.{method}(module, {name:?})")
            };
            lines.push(format!("        let p{k} = support::override_of(overrides, {name:?}).map(|value| {convert}).transpose()?;"));
        }
        for (k, parameter) in self.free_parameters() {
            if self.queried[k] {
                let field = &self.given[k];
                args.push(field.clone());
                lines.push(format!(
                    "        let {field} = support::override_of(overrides, {:?}).is_some();",
                    parameter.name
                ));
            }
        }
        // A terminal of the block always connects to a node of the circuit,
        // so `bind` counts every port connected; the instance's flag is
        // public for a caller that binds a port left open.
        for field in self.connected.iter().flatten() {
            args.push(field.clone());
            lines.push(format!("        let {field} = true;"));
        }
        if simulated {
            args.push("simparams".to_owned());
        }
        lines.push(format!("        Self::resolve({})", args.join(", ")));
        lines.push("    }".into());
        lines.push(String::new());
        let mut parameters = vec!["mfactor: f64".to_owned(), "temperature: f64".to_owned()];
        parameters.extend(
            self.free_parameters()
                .map(|(k, p)| format!("p{k}: Option<{}>", rust_type(p.ty))),
        );
        for (k, _) in self.free_parameters() {
            if self.queried[k] {
                parameters.push(format!("{}: bool", self.given[k]));
            }
        }
        parameters.extend(
            self.connected
                .iter()
                .flatten()
                .map(|field| format!("{field}: bool")),
        );
        if simulated {
            parameters.push("simparams: &[support::Simparam]".to_owned());
        }
        lines.push("    #[allow(unused_variables)]".into());
        lines.push(format!(
            "    fn resolve({}) -> Result<Self, support::BindError> {{",
            parameters.join(", ")
        ));
        lines.push(format!("        let module = {module:?};"));
        lines.push("        if !mfactor.is_finite() {".into());
        lines.push(
            "            return Err(support::BindError::not_finite(module, \"$mfactor\"));".into(),
        );
        lines.push("        }".into());
        lines.push("        if mfactor <= 0.0 {".into());
        lines.push(
            "            return Err(support::BindError::out_of_range(module, \"$mfactor\", mfactor.into()));"
                .into(),
        );
        lines.push("        }".into());
        lines.push("        if !temperature.is_finite() {".into());
        lines.push(
            "            return Err(support::BindError::not_finite(module, \"$temperature\"));"
                .into(),
        );
        lines.push("        }".into());
        for (k, parameter) in self.model.parameters.iter().enumerate() {
            let fixed = Self::is_fixed(parameter);
            let rust_ty = rust_type(parameter.ty);
            if fixed {
                lines.push(format!("        let p{k}: {rust_ty} = {{"));
            } else {
                lines.push(format!("        let p{k}: {rust_ty} = match p{k} {{"));
                lines.push("            Some(value) => value,".into());
                lines.push("            None => {".into());
            }
            let default = match &parameter.default {
                ParameterDefault::Number(node) => {
                    self.bind_value(*node, BindTarget::Parameter(k), 16, &mut lines)?
                }
                ParameterDefault::Unlowered => {
                    return Err(EmitError::Unsupported {
                        module: module.to_owned(),
                        what: format!(
                            "the default of parameter '{}' was not lowered",
                            parameter.name
                        ),
                        site: parameter.site.clone(),
                    });
                }
                ParameterDefault::Text(text) => format!("String::from({text:?})"),
                ParameterDefault::TextParameter(source) => format!("p{source}.clone()"),
            };
            lines.push(format!("                {default}"));
            if !fixed {
                lines.push("            }".into());
            }
            lines.push("        };".into());
            lines.extend(self.check_parameter(k, parameter)?);
        }
        // Which collapses hold is bound here, per instance, from what cannot
        // change during a simulation.
        if self.has_shorts() {
            let mut short_terms = Vec::new();
            let mut private_endpoint = false;
            for (k, collapse) in self.model.collapses.iter().enumerate() {
                match collapse.guard {
                    Some(guard) => {
                        let text = self.bind_value(guard, BindTarget::Collapse, 8, &mut lines)?;
                        let zero = zero_of(self.model.graph.node(guard).ty);
                        lines.push(format!("        let collapsed_{k} = {text} != {zero};"));
                    }
                    None => lines.push(format!("        let collapsed_{k} = true;")),
                }
                let branch = &self.model.branches[collapse.branch];
                let Some(minus_net) = branch.minus else {
                    return Err(self.unsupported(
                        "a zero potential contribution shorts a net to the ground, and a block has no terminal for the ground"
                            .to_owned(),
                        &collapse.site,
                    ));
                };
                // Give eliminated endpoints distinct indices after the terminals.
                let endpoint =
                    |net: usize| self.terminal[net].unwrap_or(self.terminals.len() + net);
                let plus = endpoint(branch.plus);
                let minus = endpoint(minus_net);
                private_endpoint |= plus >= self.terminals.len() || minus >= self.terminals.len();
                short_terms.push(format!("(({minus}, {plus}), collapsed_{k})"));
            }
            let held = format!(
                "[{}].into_iter().filter_map(|(short, holds)| holds.then_some(short))",
                short_terms.join(", ")
            );
            self.bind_probe_reads(&mut lines)?;
            let held = if private_endpoint || !self.probe_nets.is_empty() {
                let probes: Vec<_> = self
                    .probe_nets
                    .iter()
                    .map(|&(net, site, node)| {
                        let terminal = self.terminal[net].expect("a retained probe");
                        format!(
                            "({terminal}, {:?}, {}, {}, live_{node})",
                            self.model.nets[net].name, site.file, site.start
                        )
                    })
                    .collect();
                format!(
                    "support::project_shorts(module, {}, {held}, &[{}])?",
                    self.terminals.len(),
                    probes.join(", ")
                )
            } else {
                format!("{held}.collect()")
            };
            lines.push(format!(
                "        let {}: Vec<(usize, usize)> = {held};",
                self.shorts_field
            ));
        }
        lines.push("        Ok(Self {".to_owned());
        for (k, parameter) in self.model.parameters.iter().enumerate() {
            if !parameter.local || parameter.ty != Type::String {
                lines.push(format!("            {}: p{k},", self.fields[k]));
            }
            if self.queried[k] && !Self::is_fixed(parameter) {
                lines.push(format!("            {},", self.given[k]));
            }
        }
        for field in self.connected.iter().flatten() {
            lines.push(format!("            {field},"));
        }
        if self.has_shorts() {
            lines.push(format!("            {},", self.shorts_field));
        }
        lines.push("            temperature,".to_owned());
        lines.push("            mfactor,".to_owned());
        if self.keeps_simparams() {
            lines.push(format!(
                "            {}: simparams.to_vec(),",
                self.simparams_field
            ));
        }
        lines.push("        })".to_owned());
        lines.push("    }".to_owned());
        lines.push("}".to_owned());
        Ok(lines)
    }

    /// Emits each operand of a bound value once and returns its Rust expression.
    fn bind_value(
        &self,
        root: NodeId,
        target: BindTarget,
        indent: usize,
        lines: &mut Vec<String>,
    ) -> Result<String, EmitError> {
        if is_leaf(self.model.graph.node(root)) {
            return self.expression(root, Context::Bind(target));
        }
        let needed = self.model.graph.reachable([root]);
        let pad = " ".repeat(indent);
        let mut fallible = vec![false; needed.len()];
        // Which nodes can be lost to a missing simulation parameter, in a
        // default: the name is read along the path the error takes.
        let mut naming = vec![false; needed.len()];
        let context = Context::Bind(target);
        for (index, needed) in needed.into_iter().enumerate() {
            if needed {
                let id = NodeId::from_index(index);
                self.write_value(id, Demand::Value, context, &pad, &mut fallible, lines)?;
                let node = &self.model.graph.node(id).kind;
                let mut names = matches!(node, NodeKind::Simparam { fallback: None, .. });
                node.each_operand(|arg| names |= naming[arg.index()]);
                if names && matches!(target, BindTarget::Parameter(_)) {
                    naming[index] = true;
                    self.write_missing_name(id, &naming, context, &pad, lines);
                }
            }
        }
        if let (true, BindTarget::Parameter(k)) = (naming[root.index()], target) {
            let label = &self.model.parameters[k].name;
            lines.push(format!("{pad}if let Some(name) = lost_{root} {{ return Err(support::BindError::missing_simparam(module, {label:?}, name)); }}"));
        }
        if fallible[root.index()] {
            let label = match target {
                BindTarget::Parameter(k) => &self.model.parameters[k].name,
                BindTarget::Collapse => "the condition of a zero potential contribution",
            };
            lines.push(format!("{pad}if bad_{root} {{ return Err(support::BindError::no_default(module, {label:?})); }}"));
        }
        Ok(Self::var(root))
    }

    /// One end of an interval as `bind` reads it, with the lets of the nodes
    /// it reads pushed onto `lines`, and its value when it is a literal.
    fn bound(
        &self,
        bound: &Bound,
        k: usize,
        indent: usize,
        lines: &mut Vec<String>,
    ) -> Result<(String, Option<f64>), EmitError> {
        Ok(match bound {
            Bound::NegInf => ("f64::NEG_INFINITY".to_owned(), None),
            Bound::Inf => ("f64::INFINITY".to_owned(), None),
            Bound::Value(node) => {
                let integer = self.model.graph.node(*node).ty == Type::Integer;
                let literal = match self.model.graph.node(*node).kind {
                    NodeKind::Real(x) => Some(x),
                    NodeKind::Integer(i) => Some(f64::from(i)),
                    _ => None,
                };
                let text = self.bind_value(*node, BindTarget::Parameter(k), indent, lines)?;
                match &self.model.graph.node(*node).kind {
                    // The reference converts a bound to a real (3.4.2).
                    NodeKind::Integer(i) => (format!("{:?}", f64::from(*i)), literal),
                    _ if integer => (format!("f64::from({text})"), literal),
                    _ => (text, literal),
                }
            }
        })
    }

    /// Check this value before it can be used by a subsequent parameter.
    fn check_parameter(&self, k: usize, parameter: &Parameter) -> Result<Vec<String>, EmitError> {
        let mut lines = Vec::new();
        let name = &parameter.name;
        if parameter.ty == Type::Real {
            lines.push(format!("        if !p{k}.is_finite() {{"));
            lines.push(format!(
                "            return Err(support::BindError::not_finite(module, {name:?}));"
            ));
            lines.push("        }".to_owned());
        }
        if parameter.ranges.is_empty() {
            return Ok(lines);
        }
        let value = if parameter.ty == Type::Integer {
            format!("f64::from(p{k})")
        } else {
            format!("p{k}")
        };
        let has_from = parameter
            .ranges
            .iter()
            .any(|range| range.keyword == RangeKeyword::From);
        let has_exclude = parameter
            .ranges
            .iter()
            .any(|range| range.keyword == RangeKeyword::Exclude);
        lines.push(format!("        let value = {value};"));
        lines.push(format!(
            "        let {}allowed = {};",
            if has_from { "mut " } else { "" },
            !has_from
        ));
        lines.push(format!(
            "        let {}excluded = false;",
            if has_exclude { "mut " } else { "" }
        ));
        for range in &parameter.ranges {
            let set = match range.keyword {
                RangeKeyword::From => "allowed",
                RangeKeyword::Exclude => "excluded",
            };
            match &range.bound {
                RangeBound::Interval(interval) => {
                    let (low, low_literal) = self.bound(&interval.low, k, 12, &mut lines)?;
                    let (high, high_literal) = self.bound(&interval.high, k, 12, &mut lines)?;
                    lines.push(format!("            let low: f64 = {low};"));
                    lines.push(format!("            let high: f64 = {high};"));
                    let ordered = matches!(
                        (low_literal, high_literal),
                        (Some(low), Some(high)) if low < high
                    );
                    if !ordered {
                        lines.push(
                            "            if low >= high || low.is_nan() || high.is_nan() {"
                                .to_owned(),
                        );
                        lines.push(format!(
                                "                return Err(support::BindError::invalid_range(module, {name:?}));"
                            ));
                        lines.push("            }".to_owned());
                    }
                    let below = if interval.low_included { "<=" } else { "<" };
                    let above = if interval.high_included { "<=" } else { "<" };
                    lines.push(format!(
                        "            if low {below} value && value {above} high {{"
                    ));
                    lines.push(format!("                {set} = true;"));
                    lines.push("            }".to_owned());
                }
                RangeBound::Single(node) => {
                    let (text, _) = self.bound(&Bound::Value(*node), k, 12, &mut lines)?;
                    lines.push(format!("            if {text} == value {{"));
                    lines.push(format!("                {set} = true;"));
                    lines.push("            }".to_owned());
                }
            }
        }
        lines.push("        if !(allowed && !excluded) {".to_owned());
        lines.push(format!(
                "            return Err(support::BindError::out_of_range(module, {name:?}, p{k}.into()));"
            ));
        lines.push("        }".to_owned());
        Ok(lines)
    }

    /// `new` and `from_instances`.
    fn new_body(&self, struct_name: &str, columns: &[(usize, &Parameter)]) -> Vec<String> {
        let module = &self.model.name;
        let mut lines = Vec::new();
        lines.push(
            "    /// A block with one lane per entry of `columns`, after checking that every"
                .to_owned(),
        );
        lines.push(
            "    /// column has the length of `temperature` and every value is in range."
                .to_owned(),
        );
        let simulated = self.simulated.contains(&true);
        let keeps = self.keeps_simparams();
        lines.push(format!(
            "    pub fn new(columns: {struct_name}Columns) -> Result<Self, support::BindError> {{"
        ));
        if keeps {
            lines.push("        Self::assemble(columns, &[], &[])".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
            lines.push(
                "    /// [`new`](Self::new) with the simulation parameters that a `localparam`"
                    .to_owned(),
            );
            lines.push(
                "    /// reads through `$simparam` (LRM 9.15); the block's `simparams` are them."
                    .to_owned(),
            );
            lines.push("    pub fn new_with(".to_owned());
            lines.push(format!("        columns: {struct_name}Columns,"));
            lines.push("        simparams: Vec<support::Simparam>,".to_owned());
            lines.push("    ) -> Result<Self, support::BindError> {".to_owned());
            lines.push("        let mut block = Self::assemble(columns, &simparams, &[])?;".into());
            lines.push("        block.simparams = simparams;".to_owned());
            lines.push("        Ok(block)".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
            lines.push(
                "    /// The block of `columns`. A `localparam` of a lane reads the simulation"
                    .to_owned(),
            );
            lines.push(
                "    /// parameters its instance was bound with, or `simparams` without one."
                    .to_owned(),
            );
            lines.push("    fn assemble(".to_owned());
            lines.push(format!("        columns: {struct_name}Columns,"));
            lines.push("        simparams: &[support::Simparam],".to_owned());
            lines.push(format!("        instances: &[{struct_name}Instance],"));
            lines.push("    ) -> Result<Self, support::BindError> {".to_owned());
        }
        lines.push(format!("        let module = {module:?};"));
        lines.push("        let lanes = columns.temperature.len();".to_owned());
        let mut lengths: Vec<(String, String)> =
            vec![("mfactor".to_owned(), "$mfactor".to_owned())];
        for &(k, parameter) in columns {
            let column = &self.fields[k];
            if self.queried[k] {
                lengths.push((self.given[k].clone(), parameter.name.clone()));
            }
            lengths.push((column.clone(), parameter.name.clone()));
        }
        lengths.extend(
            self.connected_ports()
                .map(|(field, port)| (field.to_owned(), format!("$port_connected({port})"))),
        );
        for (column, name) in &lengths {
            lines.push(format!("        if columns.{column}.len() != lanes {{"));
            lines.push(format!(
                "            return Err(support::BindError::length(module, {name:?}, lanes, columns.{column}.len()));"
            ));
            lines.push("        }".to_owned());
        }
        for (k, _) in self.fixed_numbers() {
            lines.push(format!(
                "        let mut derived{k} = Vec::with_capacity(lanes);"
            ));
        }
        if self.has_shorts() {
            lines.push(format!(
                "        let mut {} = Vec::with_capacity(lanes);",
                self.shorts_field
            ));
        }
        let mut arguments = vec![
            "columns.mfactor[lane]".to_owned(),
            "columns.temperature[lane]".to_owned(),
        ];
        for (k, p) in self.free_parameters() {
            arguments.push(if p.ty == Type::String {
                // A `localparam` computed here can read the simulation
                // parameter a string parameter of the lane names.
                if keeps && self.named[k] {
                    format!("Some(columns.{}[lane].clone())", self.fields[k])
                } else {
                    "None".into()
                }
            } else {
                format!("Some(columns.{}[lane])", self.fields[k])
            });
        }
        // The flags follow every value, as `resolve` takes them.
        for (k, _) in self.free_parameters() {
            if self.queried[k] {
                arguments.push(format!("columns.{}[lane]", self.given[k]));
            }
        }
        arguments.extend(
            self.connected_ports()
                .map(|(field, _)| format!("columns.{field}[lane]")),
        );
        if simulated {
            // Every column gives its value, so only a `localparam` reads the
            // simulation parameters here.
            arguments.push(if keeps {
                format!(
                    "instances.get(lane).map_or(simparams, |instance| instance.{}.as_slice())",
                    self.simparams_field
                )
            } else {
                "&[]".to_owned()
            });
        }
        lines.push("        for lane in 0..lanes {".to_owned());
        let shorts = self.has_shorts();
        let bind = if self.fixed_numbers().next().is_some() || shorts {
            "let instance = "
        } else {
            ""
        };
        lines.push(format!(
            "            {bind}{struct_name}Instance::resolve({})?;",
            arguments.join(", ")
        ));
        for (k, _) in self.fixed_numbers() {
            lines.push(format!(
                "            derived{k}.push(instance.{});",
                self.fields[k]
            ));
        }
        if shorts {
            lines.push(format!(
                "            {field}.push(instance.{field});",
                field = self.shorts_field
            ));
        }
        lines.push("        }".to_owned());
        lines.push("        Ok(Self {".to_owned());
        for (k, _) in self.fixed_numbers() {
            lines.push(format!("            {}: derived{k},", self.fields[k]));
        }
        if shorts {
            lines.push(format!("            {},", self.shorts_field));
        }
        lines.push("            columns,".to_owned());
        lines.push("            constants: support::Constants::default(),".to_owned());
        lines.push("            simparams: Vec::new(),".to_owned());
        lines.push("        })".to_owned());
        lines.push("    }".to_owned());
        lines.push(String::new());
        lines.push(
            "    /// A block with one lane per instance, bound by the values of each.".to_owned(),
        );
        lines.push(format!(
            "    pub fn from_instances(instances: &[{struct_name}Instance]) -> Result<Self, support::BindError> {{"
        ));
        lines.push(format!(
            "        let mut columns = {struct_name}Columns::default();"
        ));
        lines.push("        for instance in instances {".to_owned());
        for &(k, parameter) in columns {
            let column = &self.fields[k];
            let clone = if parameter.ty == Type::String {
                ".clone()"
            } else {
                ""
            };
            lines.push(format!(
                "            columns.{column}.push(instance.{column}{clone});"
            ));
        }
        for &(k, _) in columns {
            if self.queried[k] {
                let column = &self.given[k];
                lines.push(format!(
                    "            columns.{column}.push(instance.{column});"
                ));
            }
        }
        for (column, _) in self.connected_ports() {
            lines.push(format!(
                "            columns.{column}.push(instance.{column});"
            ));
        }
        lines.push("            columns.temperature.push(instance.temperature);".to_owned());
        lines.push("            columns.mfactor.push(instance.mfactor);".to_owned());
        lines.push("        }".to_owned());
        lines.push(if !keeps {
            "        Self::new(columns)".to_owned()
        } else {
            "        Self::assemble(columns, &[], instances)".to_owned()
        });
        lines.push("    }".to_owned());
        lines
    }

    /// The values of the nodes `needed` reads, in index order, and the
    /// derivatives the roots keep, one `let` each, for one lane, at
    /// `indent`. `flags` records which can be in error. The units end
    /// between nodes with no loop open, so each loop stays together.
    ///
    /// A `while` loop is a Rust `loop`. It opens where the first node that
    /// changes from one iteration to the next stands, and closes at its own
    /// node. The nodes of its body that do not change between iterations are
    /// written before it opens, as the entry values of the variables it
    /// carries are; the test follows the condition; and at the close the
    /// body's statements are checked and the carried variables updated. A
    /// lane whose test is false leaves the loop at once, and one still
    /// running after [`MAX_LOOP_ITERATIONS`] iterations marks itself
    /// invalid, as the interpreter fails it.
    fn write_nodes(
        &self,
        needed: &[Demand],
        kept: &[Vec<bool>],
        indent: &str,
        flags: &mut NodeFlags,
    ) -> Result<Vec<Vec<String>>, EmitError> {
        let mut units = Vec::new();
        let mut lines = Vec::new();
        let mut written = vec![false; self.model.graph.len()];
        // The loops not open yet, outermost first.
        let mut pending: Vec<(usize, NodeId)> = self
            .loops
            .iter()
            .map(|(id, this)| (this.first, *id))
            .collect();
        pending.sort_unstable_by_key(|(first, id)| (*first, std::cmp::Reverse(*id)));
        let mut open: Vec<Open> = Vec::new();
        let mut pad = indent.to_owned();
        for index in 0..self.model.graph.len() {
            let id = NodeId::from_index(index);
            if open.is_empty() && !lines.is_empty() {
                units.push(std::mem::take(&mut lines));
            }
            let inside = |index: usize| {
                pending
                    .iter()
                    .any(|(first, of)| *first <= index && index < of.index())
            };
            if written[index] {
                continue;
            }
            if needed[index] == Demand::None {
                // A loop nothing reads is not written. The nodes of its
                // body that do not change between iterations were held back
                // for its opening: write them here, before what reads them.
                if let Some((_, this)) = self.loops.iter().find(|(of, _)| of.index() == index) {
                    for at in this.first..index {
                        if needed[at] != Demand::None && !written[at] {
                            debug_assert!(self.hoistable(at));
                            let at_id = NodeId::from_index(at);
                            self.write_one(at_id, needed[at], kept, &pad, flags, &mut lines)?;
                            written[at] = true;
                        }
                    }
                    pending.retain(|(_, of)| of.index() != index);
                }
                continue;
            }
            if let Some((of, _)) = self.loops.iter().find(|(of, _)| of.index() == index) {
                // Every loop that encloses this node and is still to open.
                while pending
                    .first()
                    .is_some_and(|(first, next)| *first <= index && index <= next.index())
                {
                    let next = pending[0].1;
                    self.open_loop(
                        next,
                        needed,
                        kept,
                        &mut written,
                        flags,
                        &mut pending,
                        &mut open,
                        &mut pad,
                        &mut lines,
                    )?;
                }
                let top = open.pop().expect("the loop being closed");
                debug_assert_eq!(top.id, *of);
                self.close_loop(&top, kept, &mut pad, flags, &mut lines)?;
                written[index] = true;
                self.write_due_test(&mut open, needed, &written, &pad, flags, &mut lines)?;
                continue;
            }
            // A node that does not change between the iterations of a loop
            // still to open is written when that loop opens.
            if inside(index) && self.hoistable(index) {
                continue;
            }
            while pending
                .first()
                .is_some_and(|(first, of)| *first <= index && index < of.index())
            {
                let next = pending[0].1;
                self.open_loop(
                    next,
                    needed,
                    kept,
                    &mut written,
                    flags,
                    &mut pending,
                    &mut open,
                    &mut pad,
                    &mut lines,
                )?;
            }
            self.write_one(id, needed[index], kept, &pad, flags, &mut lines)?;
            written[index] = true;
            self.write_due_test(&mut open, needed, &written, &pad, flags, &mut lines)?;
        }
        debug_assert!(pending.is_empty() && open.is_empty(), "every loop closed");
        if !lines.is_empty() {
            units.push(lines);
        }
        Ok(units)
    }

    /// Whether the node keeps its value from one iteration of the loop it
    /// stands in to the next, so that the loop writes it once, before it opens.
    fn hoistable(&self, index: usize) -> bool {
        !self.variants[index]
            && !matches!(
                self.model.graph.node(NodeId::from_index(index)).kind,
                NodeKind::Loop(_) | NodeKind::LoopResult { .. } | NodeKind::Carried { .. }
            )
    }

    /// One node as `evaluate` reads it, and the derivatives the roots keep.
    fn write_one(
        &self,
        id: NodeId,
        demand: Demand,
        kept: &[Vec<bool>],
        pad: &str,
        flags: &mut NodeFlags,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        self.write_value(
            id,
            demand,
            Context::Evaluate,
            pad,
            &mut flags.fallible,
            lines,
        )?;
        if flags.names(id) {
            self.write_missing_name(id, &flags.naming, Context::Evaluate, pad, lines);
        }
        for (net, kept) in kept[id.index()].iter().enumerate() {
            if *kept {
                let slope = &self.slopes[id.index()][net]
                    .as_ref()
                    .expect("a kept slope")
                    .text;
                // The splitter recognizes unannotated d-prefixed locals as f64.
                lines.push(format!("{pad}let d{net}_{} = {slope};", Self::var(id)));
            }
        }
        Ok(())
    }

    /// Whether the current iteration or a consumer of the result needs this
    /// variable to be carried through the loop.
    fn carry_is_read(&self, of: NodeId, place: usize, needed: impl Fn(usize) -> bool) -> bool {
        needed(self.carried(of, place).placeholder.index())
            || self.results_of[&of]
                .iter()
                .any(|&(at, result)| at == place && needed(result.index()))
    }

    /// Opens the Rust loop of `of`: the nodes of its body that do not change
    /// between iterations, the locals of the variables it carries, and the
    /// test when its condition is already written.
    #[allow(clippy::too_many_arguments)]
    fn open_loop(
        &self,
        of: NodeId,
        needed: &[Demand],
        kept: &[Vec<bool>],
        written: &mut [bool],
        flags: &mut NodeFlags,
        pending: &mut Vec<(usize, NodeId)>,
        open: &mut Vec<Open<'a>>,
        pad: &mut String,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        if needed[of.index()] == Demand::None {
            return Err(self.unsupported(
                "a node that requires an unused while loop cannot be emitted outside that loop"
                    .to_owned(),
                &self.model.graph.node(of).site,
            ));
        }
        pending.remove(0);
        let this = self
            .loops
            .iter()
            .find(|(id, _)| *id == of)
            .expect("a loop")
            .1;
        for at in this.first..of.index() {
            if needed[at] != Demand::None && !written[at] && self.hoistable(at) {
                let at_id = NodeId::from_index(at);
                self.write_one(at_id, needed[at], kept, pad, flags, lines)?;
                written[at] = true;
            }
        }
        let mut live = Vec::with_capacity(this.carried.len());
        for (place, carried) in this.carried.iter().enumerate() {
            let placeholder = carried.placeholder.index();
            let read = self.carry_is_read(of, place, |at| needed[at] == Demand::Value);
            live.push(read);
            if !read {
                continue;
            }
            let mutable = if carried.updated == carried.placeholder {
                ""
            } else {
                "mut "
            };
            // The splitter takes a carried value's type from this initial
            // local. It recognizes the d-prefixed slopes below as f64.
            lines.push(format!(
                "{pad}let {mutable}c{placeholder} = {};",
                Self::var(carried.initial)
            ));
            for net in 0..self.unknowns() {
                if self.carried_slope_needed(of, place, net, kept) {
                    let slope = Self::slope_of(carried.initial, net, &self.slopes)
                        .unwrap_or_else(|| "0.0".to_owned());
                    lines.push(format!(
                        "{pad}let {mutable}d{net}_c{placeholder} = {slope};"
                    ));
                }
            }
        }
        lines.push(format!("{pad}let mut count_{of}: i32 = 0;"));
        let initial_values = || {
            this.carried
                .iter()
                .zip(&live)
                .filter_map(|(carried, &read)| read.then_some(carried.initial))
        };
        let entry_errors: Vec<_> = initial_values()
            .filter(|id| flags.fallible[id.index()])
            .map(|id| format!("bad_{id}"))
            .collect();
        let initial_error = if entry_errors.is_empty() {
            "false".into()
        } else {
            entry_errors.join(" || ")
        };
        // Like the flags in write_value, the splitter recognizes bad_ as bool.
        lines.push(format!("{pad}let mut bad_{of} = {initial_error};"));
        if flags.names(of) {
            let name = self.missing_from(&[], initial_values(), flags);
            lines.push(format!("{pad}let mut lost_{of}: Option<&str> = {name};"));
        }
        flags.fallible[of.index()] = true;
        lines.push(format!("{pad}loop {{"));
        pad.push_str("    ");
        if !entry_errors.is_empty() {
            lines.push(format!("{pad}if bad_{of} {{ break; }}"));
        }
        open.push(Open {
            id: of,
            this,
            live,
            tested: false,
        });
        self.write_due_test(open, needed, written, pad, flags, lines)
    }

    /// Writes the test of the innermost open loop once its condition, and
    /// what the statements of its predicate read, are written.
    fn write_due_test(
        &self,
        open: &mut [Open<'a>],
        needed: &[Demand],
        written: &[bool],
        pad: &str,
        flags: &NodeFlags,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        let Some(top) = open.last_mut() else {
            return Ok(());
        };
        let ready = |id: NodeId| written[id.index()] || needed[id.index()] == Demand::None;
        if top.tested
            || !written[top.this.condition.index()]
            || !top
                .this
                .test_checks
                .iter()
                .all(|check| ready(check.value) && check.guard.is_none_or(ready))
        {
            return Ok(());
        }
        top.tested = true;
        self.write_test(top, pad, flags, lines)
    }

    /// The test of a loop, as the interpreter runs it: a condition in error
    /// fails the lane, a false condition exits the loop, and a true one
    /// past the iteration bound fails it.
    fn write_test(
        &self,
        top: &Open,
        pad: &str,
        flags: &NodeFlags,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        let of = top.id;
        let condition = top.this.condition;
        let mut invalid = self.statement_errors(&top.this.test_checks, flags)?;
        if flags.fallible[condition.index()] {
            invalid.push(format!("bad_{condition}"));
        }
        if !invalid.is_empty() {
            invalid.sort();
            invalid.dedup();
            let name = if !flags.names(of) {
                String::new()
            } else if !top.this.test_checks.is_empty() {
                let found =
                    self.missing_from(&top.this.test_checks, std::iter::once(condition), flags);
                format!("lost_{of} = {found}; ")
            } else if flags.names(condition) {
                format!("lost_{of} = lost_{condition}; ")
            } else {
                String::new()
            };
            lines.push(format!(
                "{pad}if {} {{ {name}bad_{of} = true; break; }}",
                invalid.join(" || ")
            ));
        }
        let zero = zero_of(self.model.graph.node(condition).ty);
        lines.push(format!("{pad}if {condition} == {zero} {{ break; }}"));
        lines.push(format!(
            "{pad}if count_{of} >= {} {{ bad_{of} = true; break; }}",
            MAX_LOOP_ITERATIONS as i32
        ));
        Ok(())
    }

    /// The error flags for statements reached at the operating point or in
    /// one iteration. A guarded assignment checks its value only when taken.
    fn statement_errors(
        &self,
        checks: &[StatementCheck],
        flags: &NodeFlags,
    ) -> Result<Vec<String>, EmitError> {
        let mut invalid = Vec::new();
        for check in checks {
            let value = check.value;
            let mut errors = Vec::new();
            if flags.fallible[value.index()] {
                errors.push(format!("bad_{value}"));
            }
            if check.branch_assignment.is_some() && self.model.graph.node(value).ty == Type::Real {
                errors.push(format!("!{value}.is_finite()"));
            }
            // A reached control task marks the lane invalid, as the
            // interpreter ends the evaluation there (LRM 9.7); its
            // argument's own errors are then implied.
            let control = check.control.is_some();
            if let Some(guard) = check.guard {
                if flags.fallible[guard.index()] {
                    invalid.push(format!("bad_{guard}"));
                }
                if control || !errors.is_empty() {
                    if self.reads_ddt[guard.index()] {
                        return Err(self.ddt_decides_an_error(&self.model.graph.node(guard).site));
                    }
                    let zero = zero_of(self.model.graph.node(guard).ty);
                    if control {
                        invalid.push(format!("{guard} != {zero}"));
                    } else {
                        let error = if errors.len() == 1 {
                            errors.pop().unwrap()
                        } else {
                            format!("({})", errors.join(" || "))
                        };
                        invalid.push(format!("{guard} != {zero} && {error}"));
                    }
                }
            } else {
                if control {
                    invalid.push("true".to_owned());
                }
                invalid.extend(errors);
            }
        }
        Ok(invalid)
    }

    /// Closes the Rust loop of `top`: the statements of the body are checked,
    /// as `evaluate` checks those of the block; the carried variables take
    /// their updated values, with their derivatives; and the loop's node
    /// holds the count after it.
    fn close_loop(
        &self,
        top: &Open,
        kept: &[Vec<bool>],
        pad: &mut String,
        flags: &NodeFlags,
        lines: &mut Vec<String>,
    ) -> Result<(), EmitError> {
        let of = top.id;
        let mut invalid = self.statement_errors(&top.this.checks, flags)?;
        let updated_values = || {
            top.this
                .carried
                .iter()
                .zip(&top.live)
                .filter_map(|(carried, &read)| read.then_some(carried.updated))
        };
        for value in updated_values() {
            if flags.fallible[value.index()] {
                invalid.push(format!("bad_{value}"));
            }
        }
        if !invalid.is_empty() {
            invalid.sort();
            invalid.dedup();
            let name = if flags.names(of) {
                let found = self.missing_from(&top.this.checks, updated_values(), flags);
                format!("lost_{of} = {found}; ")
            } else {
                String::new()
            };
            lines.push(format!(
                "{pad}if {} {{ {name}bad_{of} = true; break; }}",
                invalid.join(" || ")
            ));
        }
        for (place, carried) in top.this.carried.iter().enumerate() {
            if !top.live[place] || carried.updated == carried.placeholder {
                continue;
            }
            let placeholder = carried.placeholder.index();
            lines.push(format!(
                "{pad}c{placeholder} = {};",
                Self::var(carried.updated)
            ));
            for net in 0..self.unknowns() {
                if self.carried_slope_needed(of, place, net, kept) {
                    let slope = if !kept[carried.updated.index()][net] {
                        "0.0".to_owned()
                    } else {
                        format!("d{net}_{}", Self::var(carried.updated))
                    };
                    lines.push(format!("{pad}d{net}_c{placeholder} = {slope};"));
                }
            }
        }
        lines.push(format!("{pad}count_{of} += 1;"));
        pad.truncate(pad.len() - 4);
        lines.push(format!("{pad}}}"));
        lines.push(format!("{pad}let {of}: i32 = count_{of};"));
        Ok(())
    }

    /// `missing_simparameter`, for a module with a `$simparam` call that
    /// writes no fallback: the lane's values again, and beside each error
    /// flag the name a missing parameter leaves, along the same path.
    fn missing_body(&self) -> Result<Vec<String>, EmitError> {
        let needed: Vec<Demand> = (0..self.model.graph.len())
            .map(|at| self.demand(at))
            .collect();
        let graph = &self.model.graph;
        // Only this diagnostic method needs names. A loop checks its entry
        // values and every executed update before publishing a carried value,
        // so a placeholder always holds a successful value.
        if !graph.nodes().iter().zip(&needed).any(|(node, &used)| {
            used != Demand::None && matches!(node.kind, NodeKind::Simparam { fallback: None, .. })
        }) {
            return Ok(Vec::new());
        }
        let mut flags = NodeFlags::new(graph.len());
        for (node, &used) in graph.nodes().iter().zip(&needed) {
            let mut names = matches!(node.kind, NodeKind::Simparam { fallback: None, .. });
            node.kind.each_operand(|id| names |= flags.names(id));
            flags.naming.push(used != Demand::None && names);
        }
        let mut method = vec![
            String::new(),
            "    /// The simulation parameter that leaves `lane` without an operating point at"
                .to_owned(),
            "    /// `v`, laid out as `evaluate` takes it for every lane of the block: the"
                .to_owned(),
            "    /// name of a `$simparam` call without a fallback that the lane reaches and"
                .to_owned(),
            "    /// `simparams` does not carry. Ask it about a lane the block marked invalid."
                .to_owned(),
            "    #[allow(unused_variables)]".to_owned(),
            "    pub fn missing_simparameter(&self, v: &[f64], lane: usize) -> Option<&str> {"
                .to_owned(),
            "        let lanes = self.lanes();".to_owned(),
        ];
        let kept = vec![vec![false; self.unknowns()]; graph.len()];
        let units = self.write_nodes(&needed, &kept, "        ", &mut flags)?;
        method.extend(units.into_iter().flatten());
        let found = self.missing_from(
            &self.model.statement_checks,
            self.roots().chain(self.charge_roots()),
            &flags,
        );
        method.push(format!("        {found}"));
        method.push("    }".to_owned());
        Ok(method)
    }

    /// The name carried by an ordinary node, respecting short-circuit evaluation.
    fn write_missing_name(
        &self,
        id: NodeId,
        naming: &[bool],
        context: Context,
        pad: &str,
        lines: &mut Vec<String>,
    ) {
        let graph = &self.model.graph;
        let node = graph.node(id);
        let lost = |arg: NodeId| format!("lost_{arg}");
        let either = |arg: NodeId| {
            if naming[arg.index()] {
                lost(arg)
            } else {
                "None".to_owned()
            }
        };
        let truth = |arg: NodeId| format!("{arg} != {}", zero_of(graph.node(arg).ty));
        let mut parts = Vec::new();
        match &node.kind {
            NodeKind::Simparam {
                name,
                fallback: None,
            } => {
                let name = self.simparam_name(name, context);
                parts.push(format!(
                    "(!support::has_simparameter({}, {name})).then(|| -> &str {{ {name} }})",
                    simparams_of(context)
                ));
            }
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } if node.short_circuit => {
                if naming[condition.index()] {
                    parts.push(lost(*condition));
                }
                if naming[then.index()] || naming[otherwise.index()] {
                    parts.push(format!(
                        "if {} {{ {} }} else {{ {} }}",
                        truth(*condition),
                        either(*then),
                        either(*otherwise)
                    ));
                }
            }
            NodeKind::Binary(op @ (BinaryOp::LogicalAnd | BinaryOp::LogicalOr), a, b)
                if node.short_circuit =>
            {
                if naming[a.index()] {
                    parts.push(lost(*a));
                }
                if naming[b.index()] {
                    let not = if *op == BinaryOp::LogicalAnd { "" } else { "!" };
                    parts.push(format!(
                        "if {not}({}) {{ {} }} else {{ None }}",
                        truth(*a),
                        lost(*b)
                    ));
                }
            }
            kind => kind.each_operand(|arg| {
                if naming[arg.index()] {
                    parts.push(lost(arg));
                }
            }),
        }
        let name = first_missing(parts);
        lines.push(format!("{pad}let lost_{id}: Option<&str> = {name};"));
    }

    /// The first missing name among the reached statements and result values.
    fn missing_from(
        &self,
        checks: &[StatementCheck],
        roots: impl Iterator<Item = NodeId>,
        flags: &NodeFlags,
    ) -> String {
        let mut found = Vec::new();
        for check in checks {
            if let Some(guard) = check.guard {
                if flags.names(guard) {
                    found.push(format!("lost_{guard}"));
                }
                if flags.names(check.value) {
                    let zero = zero_of(self.model.graph.node(guard).ty);
                    found.push(format!(
                        "if {guard} != {zero} {{ lost_{} }} else {{ None }}",
                        check.value
                    ));
                }
            } else if flags.names(check.value) {
                found.push(format!("lost_{}", check.value));
            }
        }
        found.extend(
            roots
                .filter(|&root| flags.names(root))
                .map(|root| format!("lost_{root}")),
        );
        first_missing(found)
    }

    fn lanes_check(&self, lines: &mut Vec<String>, out: &str) {
        lines.push(format!("        let lanes = {out}.lanes();"));
        lines.push("        if lanes > self.lanes() {".to_owned());
        lines.push(format!(
            "            panic!(\"{{}}: {{lanes}} instances, {{}} lanes bound\", {:?}, self.lanes());",
            self.model.name
        ));
        lines.push("        }".to_owned());
    }

    /// The `Block`: every node the currents read and every derivative they
    /// read, one `let` each per lane, then the currents and the
    /// conductances; and, for a module whose flows carry charges, the
    /// charge of each terminal and its derivatives the same way.
    fn evaluate_body(&self, struct_name: &str) -> Result<Vec<String>, EmitError> {
        let mut parts = Vec::new();
        let ports = self.model.ports.len();
        let terminals = &self.terminals;
        let kept = self.kept_slopes(self.roots());
        let kept_charge = self
            .charged()
            .then(|| self.kept_slopes(self.charge_roots()));
        let mut lines = Vec::new();
        lines.push(format!("impl Block for {struct_name} {{"));
        lines.push("    fn terminals(&self) -> usize {".to_owned());
        lines.push("        Self::TERMINALS".to_owned());
        lines.push("    }".to_owned());
        if terminals.len() > ports {
            lines.push(String::new());
            lines.push(
                "    /// The ports come first; the terminals after them are internal nodes."
                    .to_owned(),
            );
            lines.push("    fn ports(&self) -> usize {".to_owned());
            lines.push("        Self::PORTS".to_owned());
            lines.push("    }".to_owned());
        }
        if self.has_shorts() {
            lines.push(String::new());
            lines.push(
                "    /// The zero potential contributions that hold in this instance, as bound."
                    .to_owned(),
            );
            lines.push("    fn shorts(&self, lane: usize) -> &[(usize, usize)] {".to_owned());
            lines.push(format!("        &self.{}[lane]", self.shorts_field));
            lines.push("    }".to_owned());
        }
        lines.push(String::new());
        if !self.model.unknowns.is_empty() {
            lines.push("    /// The trailing terminals are branch flows.".to_owned());
            lines.push("    fn flows(&self) -> usize {".to_owned());
            lines.push("        Self::FLOWS".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
        }
        if self.charged() {
            lines.push(
                "    /// The instances carry a charge, which `evaluate_charge` writes.".to_owned(),
            );
            lines.push("    fn has_charge(&self) -> bool {".to_owned());
            lines.push("        true".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
        }
        let gmin = self.gmin_branches();
        if !gmin.is_empty() {
            lines
                .push("    /// The oracle adds no gmin to a compiled model's branches.".to_owned());
            lines.push("    fn gmin_only_while_stepping(&self) -> bool {".to_owned());
            lines.push("        true".to_owned());
            lines.push("    }".to_owned());
            lines.push(String::new());
        }
        self.resistive_body(&mut lines, &mut parts, &kept, &gmin, false)?;
        if !self.model.integrals.is_empty() {
            lines.push(String::new());
            self.resistive_body(&mut lines, &mut parts, &kept, &gmin, true)?;
        }
        if let Some(kept_charge) = kept_charge {
            lines.push(String::new());
            let (charge, charge_parts) = self.charge_body(&kept_charge)?;
            lines.extend(charge);
            parts.extend(charge_parts);
        }
        lines.push("}".to_owned());
        if !parts.is_empty() {
            lines.push(String::new());
            lines.push(format!("impl {struct_name} {{"));
            // Each part starts with the blank line that separates it.
            lines.extend(parts.into_iter().skip(1));
            lines.push("}".to_owned());
        }
        Ok(lines)
    }

    /// `evaluate`, or with `dynamic` its counterpart `evaluate_dynamic`: the
    /// current out of each terminal and its conductances.
    fn resistive_body(
        &self,
        lines: &mut Vec<String>,
        parts: &mut Vec<String>,
        kept: &[Vec<bool>],
        gmin: &[GminBranch],
        dynamic: bool,
    ) -> Result<(), EmitError> {
        let terminals = &self.terminals;
        // The block is as many instances as the multiplier says, and each
        // carries its gmin shunt.
        let mfactor = self
            .model
            .mfactor
            .map(Self::var)
            .unwrap_or_else(|| "1.0".to_owned());
        // An executed but unused assignment can need only its error flag.
        lines.push("    #[allow(unused_variables)]".into());
        let name = if dynamic {
            "evaluate_dynamic"
        } else {
            "evaluate"
        };
        lines.push(format!(
            "    fn {name}(&self, v: &[f64], gmin: f64, out: &mut Linearized) {{"
        ));
        self.dynamic.set(dynamic);
        self.lanes_check(lines, "out");
        let mut flags = NodeFlags::new(self.model.graph.len());
        let mut units = self.write_nodes(&self.needed, kept, "            ", &mut flags)?;
        for (terminal, &net) in terminals.iter().enumerate() {
            let root = self.parts_of(net).and_then(|p| p.resistive);
            let shunt = |off: Option<NodeId>| match off {
                None => format!("gmin * {mfactor}"),
                Some(condition) => {
                    let zero = zero_of(self.model.graph.node(condition).ty);
                    let condition = Self::var(condition);
                    format!("if {condition} != {zero} {{ 0.0 }} else {{ gmin * {mfactor} }}")
                }
            };
            let mut current = vec![root.map(Self::var).unwrap_or_else(|| "0.0".to_owned())];
            for &(plus, minus, node, reversed, off) in gmin {
                let side = i32::from(plus == net) - i32::from(minus == Some(net));
                if side == 0 {
                    continue;
                }
                let sign = if (side < 0) != reversed { "-" } else { "" };
                let shunt = shunt(off);
                let shunt = if off.is_some() {
                    format!("({shunt})")
                } else {
                    shunt
                };
                current.push(format!("{sign}{shunt} * {}", Self::var(node)));
            }
            units.push(vec![format!(
                "            out.set_current({terminal}, lane, {});",
                terminal_sum(&current)
            )]);
            for (other, &other_net) in terminals.iter().enumerate() {
                let slope = root.and_then(|root| {
                    kept[root.index()][other_net]
                        .then(|| format!("d{other_net}_{}", Self::var(root)))
                });
                let mut conductance = vec![slope.unwrap_or_else(|| "0.0".to_owned())];
                for &(plus, minus, _, _, off) in gmin {
                    let side = i32::from(plus == net) - i32::from(minus == Some(net));
                    let other_side =
                        i32::from(plus == other_net) - i32::from(minus == Some(other_net));
                    match side * other_side {
                        0 => {}
                        product => {
                            let negative = product < 0;
                            conductance.push(match (off, negative) {
                                (None, false) => shunt(off),
                                (None, true) => format!("-{}", shunt(off)),
                                (Some(_), false) => format!("({})", shunt(off)),
                                (Some(_), true) => format!("-({})", shunt(off)),
                            });
                        }
                    }
                }
                units.push(vec![format!(
                    "            out.set_conductance({terminal}, {other}, lane, {});",
                    terminal_sum(&conductance)
                )]);
            }
        }
        // The interpreter checks every reached statement, including an
        // overwritten assignment and each intermediate update of a branch.
        // The checks read each value as the source wrote it, with `ddt`
        // zero, so that splitting a flow hides none of its errors.
        let mut invalid = self.statement_errors(&self.model.statement_checks, &flags)?;
        invalid.extend(
            self.roots()
                .filter(|id| flags.fallible[id.index()])
                .map(|id| format!("bad_{id}")),
        );
        for value in self.unsplit_currents() {
            if flags.fallible[value.index()] {
                invalid.push(format!("bad_{value}"));
            }
            invalid.push(format!("!{value}.is_finite()"));
        }
        invalid.sort();
        invalid.dedup();
        let method = split::Method {
            name,
            parameters: "gmin: f64, out: &mut Linearized",
            arguments: "gmin, out",
            invalidate: "support::invalidate_lane(out, lane);",
        };
        let body = split::write(&method, units, &invalid, split::PART_SIZE)
            .map_err(|what| self.unsupported(what, &self.model.site))?;
        self.dynamic.set(false);
        lines.extend(body.lane_loop);
        parts.extend(body.parts);
        lines.push("    }".to_owned());
        Ok(())
    }

    /// `evaluate_charge`: the charge out of each terminal and its derivative
    /// with respect to each terminal, from the nodes the charges read.
    /// A charge that is not finite marks the lane invalid, as an error in
    /// its expression does; a capacitance that is not finite shows in the
    /// output itself.
    fn charge_body(&self, kept: &[Vec<bool>]) -> Result<(Vec<String>, Vec<String>), EmitError> {
        let terminals = &self.terminals;
        let mut lines = Vec::new();
        lines.push("    #[allow(unused_variables)]".into());
        lines.push(
            "    fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {"
                .to_owned(),
        );
        self.lanes_check(&mut lines, "out");
        let mut flags = NodeFlags::new(self.model.graph.len());
        let mut units = self.write_nodes(&self.needed_charge, kept, "            ", &mut flags)?;
        for (terminal, &net) in terminals.iter().enumerate() {
            let root = self.parts_of(net).and_then(|p| p.charge);
            units.push(vec![format!(
                "            out.set_charge({terminal}, lane, {});",
                root.map(Self::var).unwrap_or_else(|| "0.0".to_owned())
            )]);
            for (other, &other_net) in terminals.iter().enumerate() {
                let slope = root.and_then(|root| {
                    kept[root.index()][other_net]
                        .then(|| format!("d{other_net}_{}", Self::var(root)))
                });
                units.push(vec![format!(
                    "            out.set_capacitance({terminal}, {other}, lane, {});",
                    slope.unwrap_or_else(|| "0.0".to_owned())
                )]);
            }
        }
        let mut invalid = Vec::new();
        for integral in &self.model.integrals {
            let terminal = self.terminal[integral.net].expect("a terminal");
            let nonzero = |id: NodeId| {
                format!(
                    "({} != {})",
                    Self::var(id),
                    zero_of(self.model.graph.node(id).ty)
                )
            };
            let guard = integral.guard.map(nonzero);
            let both = |condition: Option<String>| match (&guard, condition) {
                (Some(guard), Some(condition)) => format!("{guard} && {condition}"),
                (Some(guard), None) => guard.clone(),
                (None, Some(condition)) => condition,
                (None, None) => "true".to_owned(),
            };
            let initialized = match integral.initial {
                Some(_) => both(None),
                None => "false".to_owned(),
            };
            let held = match integral.reset {
                Some(reset) => both(Some(nonzero(reset))),
                None => "false".to_owned(),
            };
            // The solver samples the tolerance at the start of an analysis
            // and ignores it afterwards, so an error in its expression must
            // not invalidate the lane: it states a value that is not one.
            // So do the checks of the functions it calls.
            let mut errors = self.statement_errors(&integral.tolerance_checks, &flags)?;
            let sampled = integral.tolerance.map(|node| {
                if flags.fallible[node.index()] {
                    errors.push(format!("bad_{node}"));
                }
                errors.sort();
                errors.dedup();
                if errors.is_empty() {
                    Self::var(node)
                } else {
                    format!(
                        "if {} {{ f64::NAN }} else {{ {} }}",
                        errors.join(" || "),
                        Self::var(node)
                    )
                }
            });
            let tolerance = match (sampled, &guard) {
                (Some(value), Some(guard)) => {
                    // `if` takes the condition without its parentheses.
                    let condition = &guard[1..guard.len() - 1];
                    format!("if {condition} {{ Some({value}) }} else {{ None }}")
                }
                (Some(value), None) => format!("Some({value})"),
                (None, _) => "None".to_owned(),
            };
            units.push(vec![
                format!("            out.set_integral({terminal}, lane, capsaicin::newton::IntegralState {{"),
                format!("                initialized: {initialized},"),
                format!("                held: {held},"),
                format!("                tolerance: {tolerance},"),
                "            });".to_owned(),
            ]);
            // An error of a reset counts only where its statement runs; the
            // guard's own error counts everywhere.
            if let Some(root) = integral.guard {
                if flags.fallible[root.index()] {
                    invalid.push(format!("bad_{root}"));
                }
            }
            if let Some(root) = integral.reset {
                if flags.fallible[root.index()] {
                    invalid.push(both(Some(format!("bad_{root}"))));
                }
            }
        }
        for root in self.charge_roots() {
            let mut errors = Vec::new();
            if flags.fallible[root.index()] {
                errors.push(format!("bad_{root}"));
            }
            errors.push(format!("!{root}.is_finite()"));
            invalid.push(errors.join(" || "));
        }
        invalid.sort();
        invalid.dedup();
        let method = split::Method {
            name: "evaluate_charge",
            parameters: "out: &mut capsaicin::newton::Charges",
            arguments: "out",
            invalidate: "support::invalidate_charge(out, lane);",
        };
        let body = split::write(&method, units, &invalid, split::PART_SIZE)
            .map_err(|what| self.unsupported(what, &self.model.site))?;
        lines.extend(body.lane_loop);
        lines.push("    }".to_owned());
        Ok((lines, body.parts))
    }
}

/// An expression selecting the first missing parameter in evaluation order.
fn first_missing(names: Vec<String>) -> String {
    let mut result = "None".to_owned();
    for name in names {
        result.push_str(&format!(".or({name})"));
    }
    result
}

/// A branch the block places `gmin` across: the net its flow leaves, the
/// net it enters or `None` for the ground, the voltage input node, whether
/// the branch runs against that input's direction, and the condition under
/// which it is a potential source, which has no gmin.
type GminBranch = (usize, Option<usize>, NodeId, bool, Option<NodeId>);

/// Whether a node stands for itself: an input or a constant.
fn is_leaf(node: &crate::graph::Node) -> bool {
    matches!(
        node.kind,
        NodeKind::Input(_) | NodeKind::Integer(_) | NodeKind::Real(_)
    )
}

/// The simulation parameters an expression in `context` reads: the block's,
/// or those given to `bind_with`.
fn simparams_of(context: Context) -> &'static str {
    match context {
        Context::Evaluate => "&self.simparams",
        Context::Bind(_) => "simparams",
    }
}

/// The literal that is zero for a value of `ty`.
fn zero_of(ty: Type) -> &'static str {
    match ty {
        Type::Integer => "0",
        _ => "0.0",
    }
}

/// The Rust type of a parameter of type `ty`.
fn rust_type(ty: Type) -> &'static str {
    match ty {
        Type::Integer => "i32",
        Type::Real => "f64",
        Type::String => "String",
    }
}

/// Sum signed terminal contributions, including the circuit's gmin stamps.
fn terminal_sum(parts: &[String]) -> String {
    match parts {
        [] => "0.0".to_owned(),
        [only] => only.clone(),
        [a, b] => match b.strip_prefix('-') {
            Some(magnitude) => format!("{a} - {magnitude}"),
            None => format!("{a} + {b}"),
        },
        _ => format!("support::terminal_sum([{}].into_iter())", parts.join(", ")),
    }
}

/// Give every parameter a distinct field, including names that collide
/// after sanitization or with an implementation field. Allocate the
/// `given` flags and short storage in the same namespace, and return it
/// so that the `connected` flags of the ports can claim names there too.
fn parameter_fields(
    parameters: &[Parameter],
) -> (
    Vec<String>,
    Vec<String>,
    String,
    std::collections::HashSet<String>,
) {
    let mut used: std::collections::HashSet<String> = [
        "temperature",
        "mfactor",
        "columns",
        "constants",
        "simparams",
    ]
    .map(str::to_owned)
    .into();
    let mut claim = |mut name: String| {
        while !used.insert(name.trim_start_matches("r#").to_owned()) {
            name.push('_');
        }
        name
    };
    let fields: Vec<String> = parameters
        .iter()
        .enumerate()
        .map(|(k, p)| {
            claim(if p.local {
                format!("local_{k}")
            } else {
                ident(&p.name)
            })
        })
        .collect();
    let given = fields
        .iter()
        .map(|field| claim(format!("{}_given", field.trim_start_matches("r#"))))
        .collect();
    let shorts = claim("shorts".to_owned());
    (fields, given, shorts, used)
}

/// One Bash word on a single physical line, even when the argument contains
/// a line break. The common filename and option characters need no quoting.
fn shell_word(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_./=+-".contains(&b))
    {
        return value.to_owned();
    }
    let mut word = String::from("$'");
    for byte in value.bytes() {
        match byte {
            b'\'' => word.push_str("\\'"),
            b'\\' => word.push_str("\\\\"),
            b' '..=b'~' => word.push(char::from(byte)),
            _ => word.push_str(&format!("\\x{byte:02x}")),
        }
    }
    word.push('\'');
    word
}

/// The name of a Verilog identifier in Rust: every character Rust does not
/// take becomes `_`, a leading digit gets a prefix, and a keyword a `r#`.
fn ident(name: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "abstract", "struct", "as", "async", "await", "become", "box", "break", "const",
        "continue", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if",
        "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv",
        "pub", "ref", "return", "static", "trait", "true", "try", "type", "typeof", "union",
        "unsafe", "unsized", "use", "virtual", "where", "while", "yield", "gen",
    ];
    let mut clean: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() || clean.starts_with(|c: char| c.is_ascii_digit()) {
        clean = format!("_{clean}");
    }
    match clean.as_str() {
        "self" | "Self" | "super" | "crate" | "_" => format!("{clean}_"),
        other if KEYWORDS.contains(&other) => format!("r#{other}"),
        _ => clean,
    }
}

/// The Rust type name of a module: upper camel case over its parts.
fn type_name(module: &str) -> String {
    let mut name = String::with_capacity(module.len());
    for part in module.split(|c: char| !c.is_ascii_alphanumeric()) {
        if let Some(first) = part.chars().next() {
            name.extend(first.to_uppercase());
            name.push_str(&part[first.len_utf8()..]);
        }
    }
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || matches!(
            name.as_str(),
            "Self"
                | "Block"
                | "Linearized"
                | "Vec"
                | "String"
                | "Result"
                | "Option"
                | "Some"
                | "None"
                | "Ok"
                | "Err"
        )
    {
        name.insert_str(0, "Device");
    }
    name
}
