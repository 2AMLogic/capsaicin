//! The DC operating point: the Newton iteration, its convergence test and
//! the stepping aids that find an operating point when the direct
//! iteration does not.
//!
//! The circuit is an [`Assembly`] whose nonlinear instances each belong to
//! one [`Block`]. An iteration gathers every block's terminal voltages
//! from the solution vector, limits them against the previous expansion
//! point, evaluates the block there, and stamps the linearised device: the
//! conductances into the matrix and, into the right-hand side, the current
//! that the linearisation at the expansion point draws at the present
//! solution. With the linear elements and the sources that makes the
//! square system `J x = b` whose solution is the next iterate, and the
//! update `J dx = b - J x` is what is solved.
//!
//! The iteration has converged when every node voltage moved by less than
//! `reltol` of its magnitude or `vntol`, every branch current by less than
//! `reltol` or `abstol`, and each device's predicted current change meets
//! the current tolerance. At the candidate itself, the device's actual
//! current must also agree with that prediction. The oracle describes
//! the voltage and current criteria in its manual
//! (ngspice-47, section 1.4). For a block's flow unknown
//! ([`Block::flows`]) the two swap: the unknown is a current, held to
//! `abstol`, and its equation a voltage, held to `vntol`.
//!
//! When the direct iteration fails, the operating point is sought along a
//! path of easier circuits ([`OperatingPoint::solve`]):
//!
//! - **gmin stepping** raises the conductance the devices place across
//!   their nonlinear branches to ten decades above its final value and
//!   steps it down, each solve starting from the one before.
//! - **source stepping** scales every independent source by a factor that
//!   rises from zero to one.
//!
//! A failed step on either path is retried from the last converged
//! solution with a smaller step.
//!
//! A solution the iteration converged to at the options' gmin with the
//! sources unscaled is the circuit's operating point
//! ([`OperatingPoint::is_converged`]); a step of either path leaves the
//! solution at another circuit's. The small-signal analysis
//! ([`crate::ac`]) evaluates the blocks once more at such a solution for
//! the conductances and capacitances it stamps.

use std::fmt;

use crate::ac::AcError;
use crate::mna::{Assembly, Complex, Matrix, GROUND, NO_SLOT};

use super::block::{gather, predict_currents, rounding_floor, Block, Charges, Linearized, Placed};
use super::schedule::{GminSchedule, SourceSchedule};
use super::solver::{DenseLu, LinearSolver, Singular};
use super::tolerance::within;

/// The tolerances and limits of the iteration. The defaults are the
/// oracle's: `reltol`, `abstol`, `vntol`, `gmin`, `itl1`, `gminsteps` and
/// `srcsteps` (ngspice-47 manual, section 11.1.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// The relative tolerance on every converged quantity.
    pub reltol: f64,
    /// The absolute tolerance on a current, in amperes.
    pub abstol: f64,
    /// The absolute tolerance on a voltage, in volts.
    pub vntol: f64,
    /// The conductance, in siemens, the devices place across their
    /// nonlinear branches; the end of gmin stepping.
    pub gmin: f64,
    /// The Newton iterations one solve may take.
    pub max_iterations: usize,
    /// The decades gmin stepping starts above the final gmin. Zero skips
    /// gmin stepping.
    pub gmin_steps: usize,
    /// The raises source stepping ramps the sources in. Zero skips source
    /// stepping.
    pub source_steps: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            reltol: 1e-3,
            abstol: 1e-12,
            vntol: 1e-6,
            gmin: 1e-12,
            max_iterations: 100,
            gmin_steps: 10,
            source_steps: 10,
        }
    }
}

impl Options {
    /// The absolute tolerance on a row of the system: a current, or for the
    /// equation of a flow a voltage.
    pub(crate) fn residual_tolerance(&self, flow: bool) -> f64 {
        if flow {
            self.vntol
        } else {
            self.abstol
        }
    }
}

/// The path an operating point was sought along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Path {
    /// The circuit as it is, from the initial guess.
    Direct,
    /// The devices' gmin stepped down from ten decades above its value.
    GminStepping,
    /// The independent sources scaled up from zero.
    SourceStepping,
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direct => write!(f, "the direct iteration"),
            Self::GminStepping => write!(f, "gmin stepping"),
            Self::SourceStepping => write!(f, "source stepping"),
        }
    }
}

/// Why a solve did not converge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// The nonlinear instance at this assembly index has no device block.
    UnplacedInstance(usize),
    /// The requested gmin schedule has no finite, nonnegative starting point.
    InvalidGminSchedule,
    /// The requested source schedule has no finite, positive raise (zero steps).
    InvalidSourceSchedule,
    /// The iteration limit was reached.
    IterationLimit,
    /// The Jacobian had no acceptable pivot for `unknown`.
    Singular {
        /// The unknown whose column ran out of pivots.
        unknown: usize,
    },
    /// A device current or a solution value was not finite. `instance` is
    /// the first nonlinear instance whose current overflowed, when one did.
    NonFinite {
        /// The index of the instance in [`NonlinearInstances`](crate::mna::NonlinearInstances).
        instance: Option<usize>,
    },
    /// The tolerance on the integrand of an active time integral is not
    /// positive and finite.
    InvalidTolerance {
        /// The index of the instance in [`NonlinearInstances`](crate::mna::NonlinearInstances).
        instance: usize,
    },
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnplacedInstance(instance) => {
                write!(f, "nonlinear instance {instance} has no block")
            }
            Self::InvalidGminSchedule => write!(
                f,
                "gmin stepping needs a finite nonnegative starting conductance"
            ),
            Self::InvalidSourceSchedule => {
                write!(f, "source stepping needs at least one step")
            }
            Self::IterationLimit => write!(f, "the iteration limit was reached"),
            Self::Singular { unknown } => {
                write!(f, "the Jacobian is singular at unknown {unknown}")
            }
            Self::NonFinite { instance } => match instance {
                Some(instance) => write!(
                    f,
                    "the current of nonlinear instance {instance} is not finite"
                ),
                None => write!(f, "the solution is not finite"),
            },
            Self::InvalidTolerance { instance } => write!(
                f,
                "the idt tolerance of nonlinear instance {instance} is not positive and finite"
            ),
        }
    }
}

/// One solve that did not converge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attempt {
    /// The path the solve belonged to.
    pub path: Path,
    /// Why it did not converge.
    pub reason: Reason,
}

/// No path found an operating point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonConvergence {
    /// Every solve that failed, in the order they were tried.
    pub attempts: Vec<Attempt>,
}

impl fmt::Display for NonConvergence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no operating point: ")?;
        for (index, attempt) in self.attempts.iter().enumerate() {
            if index > 0 {
                write!(f, "; ")?;
            }
            write!(f, "{}: {}", attempt.path, attempt.reason)?;
        }
        Ok(())
    }
}

impl std::error::Error for NonConvergence {}

/// An operating point was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Converged {
    /// The path that found it.
    pub path: Path,
    /// Linear solves attempted on this path, including failed steps and retries.
    pub iterations: usize,
    /// The steps of the path: zero for the direct iteration.
    pub steps: usize,
}

/// The circuit and its blocks do not make a system the iteration can run on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupError {
    /// No nonlinear instance has this index.
    UnknownInstance(usize),
    /// The instance already belongs to a block.
    InstancePlacedTwice(usize),
    /// The instance and the block disagree on the number of terminals.
    TerminalCount {
        /// The instance.
        instance: usize,
        /// The block's number of terminals.
        block: usize,
    },
    /// A short names a terminal outside the instance.
    ShortTerminal {
        /// The instance.
        instance: usize,
        /// The out-of-range terminal.
        terminal: usize,
    },
    /// Two terminals shorted by the block have distinct circuit nodes.
    UnmergedShort {
        /// The instance.
        instance: usize,
        /// The shorted terminals, in the order the block reports them.
        terminals: (usize, usize),
    },
    /// A limiter has parameters for a different number of instances than
    /// the block was given.
    LimiterLength {
        /// The limiter, in the order the block lists them.
        limiter: usize,
        /// One parameter per instance.
        expected: usize,
        /// What the limiter carries.
        got: usize,
    },
    /// A limiter names a terminal the block does not have.
    LimiterTerminal {
        /// The limiter, in the order the block lists them.
        limiter: usize,
        /// The terminal.
        terminal: usize,
    },
    /// A limiter rewrites a terminal that an earlier limiter of the same
    /// block reads, so it could undo the earlier limit. List the limiter
    /// that rewrites the shared terminal first, or junction limiters that
    /// share their positive terminal one after the other.
    LimiterOrder {
        /// The later limiter, in the order the block lists them.
        limiter: usize,
        /// The earlier limiter whose terminal it rewrites.
        earlier: usize,
    },
    /// The block says more of its terminals are flows than it has after its
    /// ports.
    FlowCount {
        /// The block's number of flows.
        flows: usize,
        /// Its number of terminals.
        terminals: usize,
    },
    /// The terminal of a flow is the ground, or something else connects to
    /// it too.
    FlowTerminal {
        /// The instance.
        instance: usize,
        /// The terminal of the flow.
        terminal: usize,
    },
    /// These nonlinear instances belong to no block, by name.
    UnplacedInstances(Vec<String>),
    /// The initial guess does not have one value per unknown.
    InitialGuess {
        /// One value per unknown.
        expected: usize,
        /// What was given.
        got: usize,
    },
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownInstance(instance) => write!(f, "no nonlinear instance {instance}"),
            Self::InstancePlacedTwice(instance) => {
                write!(f, "nonlinear instance {instance} is in two blocks")
            }
            Self::TerminalCount { instance, block } => write!(
                f,
                "nonlinear instance {instance} does not have the {block} terminals its block reads"
            ),
            Self::ShortTerminal { instance, terminal } => write!(
                f,
                "a short in nonlinear instance {instance} names missing terminal {terminal}"
            ),
            Self::UnmergedShort { instance, terminals: (a, b) } => write!(
                f,
                "shorted terminals {a} and {b} of nonlinear instance {instance} must share a circuit node"
            ),
            Self::LimiterLength {
                limiter,
                expected,
                got,
            } => write!(
                f,
                "limiter {limiter} has {got} parameters for {expected} instances"
            ),
            Self::LimiterTerminal { limiter, terminal } => {
                write!(
                    f,
                    "limiter {limiter} names terminal {terminal}, which the block does not have"
                )
            }
            Self::LimiterOrder { limiter, earlier } => write!(
                f,
                "limiter {limiter} rewrites a terminal limiter {earlier} reads; list it before limiter {earlier}"
            ),
            Self::FlowCount { flows, terminals } => write!(
                f,
                "a block of {terminals} terminals cannot have {flows} flows after its ports"
            ),
            Self::FlowTerminal { instance, terminal } => write!(
                f,
                "terminal {terminal} of nonlinear instance {instance} is a flow: connect it to a name of its own, not the ground and used by nothing else"
            ),
            Self::UnplacedInstances(names) => {
                write!(f, "nonlinear instances in no block: {}", names.join(", "))
            }
            Self::InitialGuess { expected, got } => {
                write!(
                    f,
                    "the initial guess has {got} values for {expected} unknowns"
                )
            }
        }
    }
}

impl std::error::Error for SetupError {}

/// The operating point could not be found: the system is incomplete, or
/// no path converged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveError {
    /// The circuit's nonlinear instances are not all in blocks.
    Setup(SetupError),
    /// Every path was tried and none converged.
    NonConvergence(NonConvergence),
}

impl fmt::Display for SolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setup(error) => write!(f, "{error}"),
            Self::NonConvergence(failure) => write!(f, "{failure}"),
        }
    }
}

impl std::error::Error for SolveError {}

/// One block and the instances it evaluates.
struct Group<'a> {
    placed: Placed<'a>,
    /// The solution's terminal voltages while they are limited, then the
    /// expansion point before the last one: `[terminal][instance]`.
    present: Vec<f64>,
    /// The expansion point of the last evaluation, the limited voltages:
    /// `[terminal][instance]`.
    expansion: Vec<f64>,
    /// Currents the last linearisation predicts at the candidate solution.
    predicted: Vec<f64>,
    /// The absolute tolerance on every current: `[terminal][instance]`.
    absolute: Vec<f64>,
    /// The time integrals among those currents, as their index in
    /// `absolute` and the tolerance on the integrand.
    integrals: Vec<(usize, f64)>,
    /// Whether `integrals` has been sampled, which may have found none.
    sampled: bool,

    /// The rounding allowance of each predicted current.
    rounding: Vec<f64>,
    output: Linearized,
}

/// The small-signal model of every placed instance at a converged solution:
/// the conductance `g_ij = dI_i / dV_j` and the capacitance `c_ij = dQ_i / dV_j`
/// each block evaluates to at the solution voltages, in the order of the
/// groups and, within a group, `[instance][i][j]`, beside the slot of the
/// matrix entry `A[t_i][t_j]` each belongs in.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct SmallSignal {
    slots: Vec<u32>,
    conductance: Vec<f64>,
    capacitance: Vec<f64>,
    delayed: Vec<DelayedStamp>,
}

/// The four slots of a controlled-current stamp, in ++, +-, -+, -- order.
#[derive(Debug, PartialEq)]
struct DelayedStamp {
    slots: [u32; 4],
    gain: f64,
    delay: f64,
}

impl SmallSignal {
    /// Stamps `G + j omega C` and the phase correction for any delayed
    /// gain into the slots assembly reserved. Allocates nothing.
    pub(crate) fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        for ((&slot, &g), &c) in self
            .slots
            .iter()
            .zip(&self.conductance)
            .zip(&self.capacitance)
        {
            m.add(slot, Complex::new(g, omega * c));
        }
        for stamp in &self.delayed {
            let (sin, cos) = (omega * stamp.delay).sin_cos();
            let correction = Complex::new(cos - 1.0, -sin) * stamp.gain;
            let [pp, pn, np, nn] = stamp.slots;
            m.add(pp, correction);
            m.add(pn, -correction);
            m.add(np, -correction);
            m.add(nn, correction);
        }
    }
}

/// A circuit with its nonlinear blocks, ready for the Newton iteration.
///
/// ```
/// # use capsaicin::mna::Circuit;
/// # use capsaicin::newton::{Block, Linearized, OperatingPoint, Options, Path};
/// # struct Cubic { g: f64, b: f64 }
/// # impl Block for Cubic {
/// #     fn terminals(&self) -> usize { 2 }
/// #     fn evaluate(&self, v: &[f64], _: f64, out: &mut Linearized) {
/// #         for lane in 0..out.lanes() {
/// #             let voltage = v[lane] - v[out.lanes() + lane];
/// #             let current = self.g * voltage + self.b * voltage.powi(3);
/// #             let conductance = self.g + 3.0 * self.b * voltage * voltage;
/// #             out.set_current(0, lane, current);
/// #             out.set_current(1, lane, -current);
/// #             out.set_conductance(0, 0, lane, conductance);
/// #             out.set_conductance(0, 1, lane, -conductance);
/// #             out.set_conductance(1, 0, lane, -conductance);
/// #             out.set_conductance(1, 1, lane, conductance);
/// #         }
/// #     }
/// # }
/// let mut circuit = Circuit::new();
/// circuit
///     .voltage_source("v1", "in", "0", 5.0)
///     .resistor("r1", "in", "a", 1e3)
///     .nonlinear("n1", ["a", "0"]);
/// let assembly = circuit.assemble()?;
/// let block = Cubic { g: 1e-3, b: 1e-4 };
///
/// let mut op = OperatingPoint::new(&assembly, &Options::default());
/// op.block(&block, &[0])?;
/// let converged = op.solve()?;
///
/// // (5 - v) / 1k = 1e-3 v + 1e-4 v^3.
/// assert_eq!(converged.path, Path::Direct);
/// assert!((op.node_voltage("a").unwrap() - 2.0617770665).abs() < 1e-6);
/// assert!((op.branch_current("v1").unwrap() + 2.9382229e-3).abs() < 1e-8);
/// // The solution is now the circuit's operating point.
/// assert!(op.is_converged());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct OperatingPoint<'a, S = DenseLu> {
    assembly: &'a Assembly,
    /// Full-strength source values for every path, including source stepping.
    voltage: &'a [f64],
    current: &'a [f64],
    options: Options,
    solver: S,
    groups: Vec<Group<'a>>,
    /// The group of every nonlinear instance, `None` while unplaced.
    placed: Vec<Option<usize>>,
    initial: Vec<f64>,
    matrix: Matrix<f64>,
    x: Vec<f64>,
    update: Vec<f64>,
    newton_rhs: Vec<f64>,
    saved: Vec<f64>,
    /// Which unknowns are flows of a block, weighed as currents.
    flows: Vec<bool>,
    /// Whether `x` is a converged operating point of the circuit as it
    /// is: an iteration at [`Options::gmin`] with unscaled sources found
    /// it, and nothing has moved it since.
    converged: bool,
}

impl<S> fmt::Debug for OperatingPoint<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OperatingPoint")
            .field("unknowns", &self.x.len())
            .field("nonlinear_instances", &self.placed.len())
            .field("blocks", &self.groups.len())
            .field("options", &self.options)
            .field("solution", &self.x)
            .finish()
    }
}

impl<'a> OperatingPoint<'a, DenseLu> {
    /// An operating point of `assembly`, solved with a dense LU.
    pub fn new(assembly: &'a Assembly, options: &Options) -> Self {
        Self::with_solver(assembly, options, DenseLu::new(assembly.dimension()))
    }
}

impl<'a, S: LinearSolver> OperatingPoint<'a, S> {
    /// An operating point of `assembly` whose linear systems `solver`
    /// solves.
    pub fn with_solver(assembly: &'a Assembly, options: &Options, solver: S) -> Self {
        let n = assembly.dimension();
        Self {
            assembly,
            voltage: &assembly.voltage_sources.dc,
            current: &assembly.current_sources.dc,
            options: options.clone(),
            solver,
            groups: Vec::new(),
            placed: vec![None; assembly.nonlinear.len()],
            initial: vec![0.0; n],
            matrix: assembly.matrix(),
            x: vec![0.0; n],
            update: vec![0.0; n],
            newton_rhs: vec![0.0; n],
            saved: vec![0.0; n],
            flows: vec![false; n],
            converged: false,
        }
    }

    /// Uses the transient sources at time zero for the initial operating point.
    pub(crate) fn with_source_values(mut self, voltage: &'a [f64], current: &'a [f64]) -> Self {
        assert_eq!(voltage.len(), self.assembly.voltage_sources.len());
        assert_eq!(current.len(), self.assembly.current_sources.len());
        self.voltage = voltage;
        self.current = current;
        self.converged = false;
        self
    }

    /// Starts every path from `guess`, one value per unknown in the
    /// assembly's order, instead of zero.
    ///
    /// # Errors
    ///
    /// [`SetupError::InitialGuess`] when `guess` does not have one value
    /// per unknown.
    pub fn with_initial_guess(mut self, guess: Vec<f64>) -> Result<Self, SetupError> {
        let expected = self.initial.len();
        if guess.len() != expected {
            return Err(SetupError::InitialGuess {
                expected,
                got: guess.len(),
            });
        }
        self.x.copy_from_slice(&guess);
        self.initial = guess;
        // It starts another analysis, which samples its own tolerances.
        self.forget_tolerances();
        // The guess replaced the solution, so there is none any more.
        self.converged = false;
        Ok(self)
    }

    /// The options the iteration runs with.
    pub fn options(&self) -> &Options {
        &self.options
    }

    /// Places the nonlinear instances `instances`, by their index in
    /// [`assembly.nonlinear`](crate::mna::NonlinearInstances), in `block`,
    /// which evaluates them together.
    ///
    /// # Errors
    ///
    /// [`SetupError`] when an instance does not exist or is already in a
    /// block, when the block does not have the instance's number of
    /// terminals, when a short names a missing terminal or connects distinct
    /// circuit nodes, or when a limiter does not fit the instances.
    pub fn block(&mut self, block: &'a dyn Block, instances: &[usize]) -> Result<(), SetupError> {
        let placed = Placed::new(
            self.assembly,
            block,
            instances,
            &mut self.placed,
            self.groups.len(),
        )?;
        let lanes = instances.len();
        placed.mark_flows(&mut self.flows);
        self.groups.push(Group {
            placed,
            present: vec![0.0; lanes * block.terminals()],
            expansion: vec![0.0; lanes * block.terminals()],
            predicted: vec![0.0; lanes * block.terminals()],
            absolute: (0..block.terminals())
                .flat_map(|row| {
                    let flow = row >= block.terminals() - block.flows();
                    std::iter::repeat_n(self.options.residual_tolerance(flow), lanes)
                })
                .collect(),
            integrals: Vec::new(),
            sampled: false,
            rounding: vec![0.0; lanes * block.terminals()],
            output: Linearized::new(block.terminals(), lanes),
        });
        Ok(())
    }

    /// Runs the Newton iteration at `gmin`, with every independent source
    /// scaled by `source_scale`, from the present solution, and leaves the
    /// solution at the operating point it finds.
    ///
    /// # Errors
    ///
    /// [`Reason::UnplacedInstance`] when a device has no block, or the
    /// numerical reason the iteration could not converge.
    pub fn iterate(&mut self, gmin: f64, source_scale: f64) -> Result<usize, Reason> {
        let mut iterations = 0;
        self.run_iterations(gmin, source_scale, &mut iterations)?;
        Ok(iterations)
    }

    fn run_iterations(
        &mut self,
        gmin: f64,
        source_scale: f64,
        total: &mut usize,
    ) -> Result<(), Reason> {
        self.converged = false;
        if let Some(instance) = self.placed.iter().position(Option::is_none) {
            return Err(Reason::UnplacedInstance(instance));
        }
        for group in &mut self.groups {
            gather(
                &self.x,
                &group.placed.nodes,
                group.placed.terminals,
                group.placed.lanes,
                &mut group.expansion,
            );
            // The tolerances of the time integrals are sampled at the start
            // of the analysis (LRM 4.5.14), which the charge evaluation
            // states, and kept by the gmin and source steps.
            if !group.sampled && group.placed.block.has_charge() {
                let (terminals, lanes) = (group.placed.terminals, group.placed.lanes);
                let mut charges = Charges::new(terminals, lanes);
                (group.placed.block).evaluate_charge(&group.expansion, &mut charges);
                let mut integrals = Vec::new();
                for terminal in 0..terminals {
                    for (lane, &instance) in group.placed.instances.iter().enumerate() {
                        if let Some(state) = charges.integral(terminal, lane) {
                            let tolerance = state.tolerance.unwrap_or(self.options.abstol);
                            // A caller's own `abstol` is not checked here.
                            if state.tolerance.is_some()
                                && !(tolerance > 0.0 && tolerance.is_finite())
                            {
                                return Err(Reason::InvalidTolerance { instance });
                            }
                            integrals.push((terminal * lanes + lane, tolerance));
                        }
                    }
                }
                group.integrals = integrals;
                group.sampled = true;
            }
        }
        let mut check_currents = false;
        for _ in 0..self.options.max_iterations {
            if self.load(gmin, source_scale, check_currents)? {
                self.record_convergence(gmin, source_scale);
                return Ok(());
            }
            self.form_update();
            *total += 1;
            self.solver
                .solve(&self.matrix, &self.newton_rhs, &mut self.update)
                .map_err(|Singular { unknown }| Reason::Singular { unknown })?;
            check_currents = self.apply_update()?;
            if check_currents && self.groups.is_empty() {
                self.record_convergence(gmin, source_scale);
                return Ok(());
            }
        }
        // The last allowed solve can still produce a valid candidate.
        if check_currents && self.load(gmin, source_scale, true)? {
            self.record_convergence(gmin, source_scale);
            Ok(())
        } else {
            Err(Reason::IterationLimit)
        }
    }

    /// Records that an iteration converged at `gmin` with the sources
    /// scaled by `source_scale`. The solution is the operating point of
    /// the circuit as it is only when both are the options' own; a step
    /// of gmin or source stepping leaves it at another circuit's.
    fn record_convergence(&mut self, gmin: f64, source_scale: f64) {
        self.converged = gmin == self.options.gmin && source_scale == 1.0;
    }

    /// Stamps the linear circuit and every block at the solution, and
    /// checks the previous tangent against actual device currents when the
    /// unknowns have settled. On a mismatch the matrix is ready for the next solve.
    ///
    /// The linear circuit is written passives, controlled sources,
    /// independent sources, each source scaled by `source_scale` before it
    /// is stamped. The order is kept as it is: in round-off it is visible
    /// where two stamps share an entry, and it is not the order of
    /// [`Assembly::stamp_dc`].
    fn load(&mut self, gmin: f64, source_scale: f64, check_currents: bool) -> Result<bool, Reason> {
        let assembly = self.assembly;
        let matrix = &mut self.matrix;
        matrix.clear();
        assembly.stamp_dc_passives(matrix);
        assembly.stamp_controlled(matrix);
        assembly
            .voltage_sources
            .stamp_scaled(self.voltage, source_scale, matrix);
        assembly
            .current_sources
            .stamp_scaled(self.current, source_scale, matrix);

        let mut converged = check_currents;
        for group in &mut self.groups {
            let (terminals, lanes) = (group.placed.terminals, group.placed.lanes);
            gather(
                &self.x,
                &group.placed.nodes,
                terminals,
                lanes,
                &mut group.present,
            );
            let limited = group.placed.limit(&mut group.present, &group.expansion);
            converged &= !limited;
            if converged {
                converged = predict_currents(
                    &group.output,
                    &group.present,
                    &group.expansion,
                    &mut group.predicted,
                    &mut group.rounding,
                    &self.options,
                    &group.absolute,
                );
            }
            // The solution's voltages, limited where a limiter applied, are
            // the new expansion point; the one before becomes history.
            std::mem::swap(&mut group.present, &mut group.expansion);

            group.output.clear();
            let gmin = if gmin <= self.options.gmin {
                group.placed.solved_gmin(gmin)
            } else {
                gmin
            };
            (group.placed.block).evaluate(&group.expansion, gmin, &mut group.output);
            for lane in 0..lanes {
                if !group.output.is_finite(lane) {
                    return Err(Reason::NonFinite {
                        instance: Some(group.placed.instances[lane]),
                    });
                }
            }

            for &(at, tolerance) in &group.integrals {
                let floor = rounding_floor(&group.output, &group.expansion, at / lanes, at % lanes);
                group.absolute[at] = tolerance + floor;
            }

            let output = &group.output;
            for lane in 0..lanes {
                for row in 0..terminals {
                    if converged {
                        converged = within(
                            output.current(row, lane),
                            group.predicted[row * lanes + lane],
                            self.options.reltol,
                            group.absolute[row * lanes + lane] + group.rounding[row * lanes + lane],
                        );
                    }
                    let node = group.placed.node(lane, row);
                    if node == NO_SLOT {
                        continue;
                    }
                    let mut rhs = 0.0;
                    for col in 0..terminals {
                        let conductance = output.conductance(row, col, lane);
                        matrix.add(group.placed.slot(lane, row, col), conductance);
                        rhs += conductance * group.expansion[col * lanes + lane];
                    }
                    matrix.add_rhs(node, rhs - output.current(row, lane));
                }
            }
        }
        Ok(converged)
    }

    /// The right-hand side of the update, `b - J x`.
    fn form_update(&mut self) {
        self.newton_rhs.copy_from_slice(self.matrix.rhs_values());
        for (row, col, slot) in self.matrix.pattern().entries() {
            self.newton_rhs[row as usize] -=
                self.matrix.values()[slot as usize] * self.x[col as usize];
        }
    }

    /// Applies the update and checks every unknown at its own tolerance.
    fn apply_update(&mut self) -> Result<bool, Reason> {
        let options = &self.options;
        let node_count = self.assembly.node_count();
        let mut settled = true;
        for (k, &update) in self.update.iter().enumerate() {
            let next = self.x[k] + update;
            if !next.is_finite() {
                return Err(Reason::NonFinite { instance: None });
            }
            let absolute = if k < node_count && !self.flows[k] {
                options.vntol
            } else {
                options.abstol
            };
            settled &= within(next, self.x[k], options.reltol, absolute);
            self.x[k] = next;
        }
        Ok(settled)
    }

    /// The solution vector: every node voltage, then every branch current,
    /// in the assembly's order.
    pub fn solution(&self) -> &[f64] {
        &self.x
    }

    /// The voltage of the node called `node`: zero for the ground, `None`
    /// for a node the circuit does not have.
    pub fn node_voltage(&self, node: &str) -> Option<f64> {
        match self.assembly.node_unknown(node) {
            Some(k) => Some(self.x[k as usize]),
            None if node == GROUND => Some(0.0),
            None => None,
        }
    }

    /// The current through the element called `element`, flowing from its
    /// positive node through it to its negative node, as `docs/mna.md`
    /// numbers it; `None` for an element without a branch current.
    pub fn branch_current(&self, element: &str) -> Option<f64> {
        let k = self.assembly.branch_unknown(element)?;
        Some(self.x[k as usize])
    }

    /// Whether the solution is a converged operating point of the circuit
    /// as it is: found by an iteration at [`Options::gmin`] with unscaled
    /// sources, and unchanged since. `false` before a solve, after a
    /// failed one, and after [`iterate`](Self::iterate) converged at
    /// another gmin or source scale.
    pub fn is_converged(&self) -> bool {
        self.converged
    }

    /// The circuit whose operating point this is.
    pub(crate) fn assembly(&self) -> &'a Assembly {
        self.assembly
    }

    /// The small-signal model of every block at the solution: each is
    /// evaluated once more at the solution voltages, its time-dependent
    /// resistive part ([`Block::evaluate_dynamic`]) with its solved branch shunt
    /// and its charge, into the conductances and
    /// capacitances of its instances.
    ///
    /// # Errors
    ///
    /// [`AcError::NotConverged`] unless the solution converged, and
    /// [`AcError::DelayedTerminal`] for a delayed gain that names a
    /// terminal its block does not have.
    pub(crate) fn small_signal(&self) -> Result<SmallSignal, AcError> {
        if !self.converged {
            return Err(AcError::NotConverged);
        }
        let mut small_signal = SmallSignal::default();
        for group in &self.groups {
            let (terminals, lanes) = (group.placed.terminals, group.placed.lanes);
            let mut v = vec![0.0; lanes * terminals];
            gather(&self.x, &group.placed.nodes, terminals, lanes, &mut v);
            let mut output = Linearized::new(terminals, lanes);
            let gmin = group.placed.solved_gmin(self.options.gmin);
            (group.placed.block).evaluate_dynamic(&v, gmin, &mut output);
            let mut charges = Charges::new(terminals, lanes);
            (group.placed.block).evaluate_charge(&v, &mut charges);
            small_signal
                .slots
                .extend(group.placed.slots.iter().copied());
            for lane in 0..lanes {
                if let Some(branch) = group.placed.block.delayed_gain(lane, &output) {
                    let slot =
                        |row, col| group.placed.slots[(lane * terminals + row) * terminals + col];
                    let [p, n] = branch.output;
                    let [a, b] = branch.input;
                    // An out-of-range terminal would index another
                    // instance's slots.
                    if let Some(terminal) = [p, n, a, b].into_iter().find(|&t| t >= terminals) {
                        let instance = group.placed.instances[lane];
                        return Err(AcError::DelayedTerminal {
                            instance: self.assembly.nonlinear.names[instance].clone(),
                            terminal,
                        });
                    }
                    small_signal.delayed.push(DelayedStamp {
                        slots: [slot(p, a), slot(p, b), slot(n, a), slot(n, b)],
                        gain: branch.gain,
                        delay: branch.delay,
                    });
                }
                for row in 0..terminals {
                    for col in 0..terminals {
                        small_signal
                            .conductance
                            .push(output.conductance(row, col, lane));
                        // A held integral has no time derivative in
                        // its equation.
                        let held = charges.integral(row, lane).is_some_and(|s| s.held);
                        small_signal.capacitance.push(if held {
                            0.0
                        } else {
                            charges.capacitance(row, col, lane)
                        });
                    }
                }
            }
        }
        Ok(small_signal)
    }

    /// Drops the sampled tolerances of the time integrals, so the next
    /// iteration samples them again.
    fn forget_tolerances(&mut self) {
        for group in &mut self.groups {
            group.integrals.clear();
            group.sampled = false;
        }
    }

    /// Restores the initial guess.
    fn reset(&mut self) {
        self.x.copy_from_slice(&self.initial);
        self.update.fill(0.0);
        self.converged = false;
    }

    /// Whether every nonlinear instance is in a block.
    fn check_placed(&self) -> Result<(), SetupError> {
        let unplaced = self
            .placed
            .iter()
            .enumerate()
            .filter(|(_, group)| group.is_none())
            .map(|(instance, _)| self.assembly.nonlinear.names[instance].clone())
            .collect();
        match self.placed.iter().any(Option::is_none) {
            true => Err(SetupError::UnplacedInstances(unplaced)),
            false => Ok(()),
        }
    }

    /// Finds the operating point with gmin stepping, from the initial
    /// guess.
    ///
    /// # Errors
    ///
    /// The reason the schedule could not start, or the failed attempts
    /// when the iteration did not reach the final gmin.
    pub fn gmin_stepping(&mut self) -> Result<Converged, NonConvergence> {
        self.reset();
        let mut schedule = GminSchedule::new(self.options.gmin, self.options.gmin_steps);
        if schedule.next().is_none() {
            return Err(NonConvergence {
                attempts: vec![Attempt {
                    path: Path::GminStepping,
                    reason: Reason::InvalidGminSchedule,
                }],
            });
        }
        let mut attempts = Vec::new();
        let mut iterations = 0;
        while let Some(gmin) = schedule.next() {
            match self.run_iterations(gmin, 1.0, &mut iterations) {
                Ok(()) => {
                    self.saved.copy_from_slice(&self.x);
                    schedule.advance();
                }
                Err(reason) => {
                    attempts.push(Attempt {
                        path: Path::GminStepping,
                        reason,
                    });
                    if !schedule.retreat() {
                        return Err(NonConvergence { attempts });
                    }
                    self.x.copy_from_slice(&self.saved);
                }
            }
        }
        Ok(Converged {
            path: Path::GminStepping,
            iterations,
            steps: schedule.steps(),
        })
    }

    /// Finds the operating point with source stepping, from the initial
    /// guess.
    ///
    /// # Errors
    ///
    /// Every solve that failed, when the sources were not solved at full
    /// scale.
    pub fn source_stepping(&mut self) -> Result<Converged, NonConvergence> {
        self.reset();
        let mut schedule = SourceSchedule::new(self.options.source_steps);
        if !schedule.is_valid() {
            return Err(NonConvergence {
                attempts: vec![Attempt {
                    path: Path::SourceStepping,
                    reason: Reason::InvalidSourceSchedule,
                }],
            });
        }
        let gmin = self.options.gmin;
        let mut attempts = Vec::new();
        let mut iterations = 0;
        let mut steps = 0;
        while let Some(scale) = schedule.next() {
            match self.run_iterations(gmin, scale, &mut iterations) {
                Ok(()) => {
                    self.saved.copy_from_slice(&self.x);
                    if scale > 0.0 {
                        steps += 1;
                    }
                    schedule.advance();
                }
                Err(reason) => {
                    attempts.push(Attempt {
                        path: Path::SourceStepping,
                        reason,
                    });
                    if !schedule.retreat() {
                        return Err(NonConvergence { attempts });
                    }
                    self.x.copy_from_slice(&self.saved);
                }
            }
        }
        Ok(Converged {
            path: Path::SourceStepping,
            iterations,
            steps,
        })
    }

    /// Finds the operating point: the direct iteration, then gmin stepping
    /// and source stepping as the options allow, each from the initial
    /// guess.
    ///
    /// # Errors
    ///
    /// [`SolveError::Setup`] when a nonlinear instance is in no block;
    /// [`SolveError::NonConvergence`] when every path failed.
    pub fn solve(&mut self) -> Result<Converged, SolveError> {
        self.check_placed().map_err(SolveError::Setup)?;
        let mut attempts = Vec::new();
        self.reset();
        self.forget_tolerances();
        match self.iterate(self.options.gmin, 1.0) {
            Ok(iterations) => {
                return Ok(Converged {
                    path: Path::Direct,
                    iterations,
                    steps: 0,
                })
            }
            Err(reason) => attempts.push(Attempt {
                path: Path::Direct,
                reason,
            }),
        }
        if self.options.gmin > 0.0 && self.options.gmin_steps > 0 {
            match self.gmin_stepping() {
                Ok(converged) => return Ok(converged),
                Err(failure) => attempts.extend(failure.attempts),
            }
        }
        if self.options.source_steps > 0 {
            match self.source_stepping() {
                Ok(converged) => return Ok(converged),
                Err(failure) => attempts.extend(failure.attempts),
            }
        }
        Err(SolveError::NonConvergence(NonConvergence { attempts }))
    }
}
