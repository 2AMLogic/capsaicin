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
//! (ngspice-47, section 1.4).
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

use crate::mna::{Assembly, Complex, Matrix, GROUND, NO_SLOT};

use super::block::{Block, Charges, Limiter, Linearized};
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
    block: &'a dyn Block,
    instances: Vec<usize>,
    terminals: usize,
    lanes: usize,
    /// The unknown of every terminal of every instance: `[instance][terminal]`.
    nodes: Vec<u32>,
    /// The slot of `A[t_i][t_j]` of every instance: `[instance][i][j]`.
    slots: Vec<u32>,
    /// The solution's terminal voltages while they are limited, then the
    /// expansion point before the last one: `[terminal][instance]`.
    present: Vec<f64>,
    /// The expansion point of the last evaluation, the limited voltages:
    /// `[terminal][instance]`.
    expansion: Vec<f64>,
    /// Currents the last linearisation predicts at the candidate solution.
    predicted: Vec<f64>,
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
}

impl SmallSignal {
    /// Stamps every instance as `G + j omega C` into the slots assembly
    /// reserved, on top of what the matrix holds. Allocates nothing.
    pub(crate) fn stamp_ac(&self, omega: f64, m: &mut Matrix<Complex>) {
        for ((&slot, &g), &c) in self
            .slots
            .iter()
            .zip(&self.conductance)
            .zip(&self.capacitance)
        {
            m.add(slot, Complex::new(g, omega * c));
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
            converged: false,
        }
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
        let nonlinear = &self.assembly.nonlinear;
        let terminals = block.terminals();
        for (index, &instance) in instances.iter().enumerate() {
            if instances[..index].contains(&instance) {
                return Err(SetupError::InstancePlacedTwice(instance));
            }
            if instance >= nonlinear.len() {
                return Err(SetupError::UnknownInstance(instance));
            }
            if self.placed[instance].is_some() {
                return Err(SetupError::InstancePlacedTwice(instance));
            }
            let nodes = nonlinear.terminals(instance);
            if nodes.len() != terminals {
                return Err(SetupError::TerminalCount {
                    instance,
                    block: terminals,
                });
            }
            for &(a, b) in block.shorts(index) {
                for terminal in [a, b] {
                    if terminal >= terminals {
                        return Err(SetupError::ShortTerminal { instance, terminal });
                    }
                }
                if nodes[a] != nodes[b] {
                    return Err(SetupError::UnmergedShort {
                        instance,
                        terminals: (a, b),
                    });
                }
            }
        }
        for (index, limiter) in block.limiters().iter().enumerate() {
            if let Some(got) = limiter.mismatched_length(instances.len()) {
                return Err(SetupError::LimiterLength {
                    limiter: index,
                    expected: instances.len(),
                    got,
                });
            }
            for terminal in [limiter.terminals().0, limiter.terminals().1] {
                if terminal >= terminals {
                    return Err(SetupError::LimiterTerminal {
                        limiter: index,
                        terminal,
                    });
                }
            }
        }
        // A limiter rewrites its positive terminal. One that rewrites a
        // terminal an earlier limiter reads would change that limiter's
        // voltage after it was limited, past the limit it declared. The
        // junctions listed one after the other on the same terminal are
        // limited as one, so they do not count against each other. A group
        // rewrites the terminal of its first limiter, so that one is
        // checked, against the limiters listed before the group.
        let limiters = block.limiters();
        let mut first = 0;
        for together in limiters.chunk_by(Limiter::limited_with) {
            let rewritten = together[0].terminals().0;
            for (earlier, other) in limiters[..first].iter().enumerate() {
                let (positive, negative) = other.terminals();
                if rewritten == positive || rewritten == negative {
                    return Err(SetupError::LimiterOrder {
                        limiter: first,
                        earlier,
                    });
                }
            }
            first += together.len();
        }

        let lanes = instances.len();
        let mut nodes = Vec::with_capacity(lanes * terminals);
        let mut slots = Vec::with_capacity(lanes * terminals * terminals);
        for &instance in instances {
            nodes.extend(nonlinear.terminals(instance));
            for row in 0..terminals {
                for col in 0..terminals {
                    slots.push(nonlinear.slot(instance, row, col));
                }
            }
        }
        self.groups.push(Group {
            block,
            instances: instances.to_vec(),
            terminals,
            lanes,
            nodes,
            slots,
            present: vec![0.0; lanes * terminals],
            expansion: vec![0.0; lanes * terminals],
            predicted: vec![0.0; lanes * terminals],
            output: Linearized::new(terminals, lanes),
        });
        let group = self.groups.len() - 1;
        for &instance in instances {
            self.placed[instance] = Some(group);
        }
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
                &group.nodes,
                group.terminals,
                group.lanes,
                &mut group.expansion,
            );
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
        assembly.stamp_dc_independent_with(|dc| source_scale * dc, matrix);

        let mut converged = check_currents;
        for group in &mut self.groups {
            gather(
                &self.x,
                &group.nodes,
                group.terminals,
                group.lanes,
                &mut group.present,
            );
            let lanes = group.lanes;
            let mut limited = false;
            let limiters = group.block.limiters();
            // The junctions listed one after the other that rewrite the
            // same terminal are limited together.
            for together in limiters.chunk_by(Limiter::limited_with) {
                let (positive, _) = together[0].terminals();
                for lane in 0..lanes {
                    let shared = group.present[positive * lanes + lane];
                    let mut lowest = shared;
                    let mut changed = false;
                    for limiter in together {
                        let (_, negative) = limiter.terminals();
                        let present = group.present[negative * lanes + lane];
                        let new = shared - present;
                        let old = group.expansion[positive * lanes + lane]
                            - group.expansion[negative * lanes + lane];
                        let voltage = limiter.limit(lane, new, old);
                        if voltage != new {
                            let request = present + voltage;
                            lowest = if changed {
                                lowest.min(request)
                            } else {
                                request
                            };
                            changed = true;
                        }
                    }
                    if changed {
                        group.present[positive * lanes + lane] = lowest;
                        limited = true;
                    }
                }
            }
            converged &= !limited;
            if converged {
                converged = group.predict_currents(&self.options);
            }
            // The solution's voltages, limited where a limiter applied, are
            // the new expansion point; the one before becomes history.
            std::mem::swap(&mut group.present, &mut group.expansion);

            group.output.clear();
            (group.block).evaluate(&group.expansion, gmin, &mut group.output);
            for lane in 0..lanes {
                if !group.output.is_finite(lane) {
                    return Err(Reason::NonFinite {
                        instance: Some(group.instances[lane]),
                    });
                }
            }

            let terminals = group.terminals;
            let output = &group.output;
            for lane in 0..lanes {
                for row in 0..terminals {
                    if converged {
                        converged = within(
                            output.current(row, lane),
                            group.predicted[row * lanes + lane],
                            self.options.reltol,
                            self.options.abstol,
                        );
                    }
                    let node = group.nodes[lane * terminals + row];
                    if node == NO_SLOT {
                        continue;
                    }
                    let mut rhs = 0.0;
                    for col in 0..terminals {
                        let conductance = output.conductance(row, col, lane);
                        matrix.add(
                            group.slots[(lane * terminals + row) * terminals + col],
                            conductance,
                        );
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
            let absolute = if k < node_count {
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
    /// evaluated once more at the solution voltages, its resistive part
    /// with [`Options::gmin`] and its charge, into the conductances and
    /// capacitances of its instances. `None` unless the solution
    /// converged.
    pub(crate) fn small_signal(&self) -> Option<SmallSignal> {
        if !self.converged {
            return None;
        }
        let mut small_signal = SmallSignal::default();
        for group in &self.groups {
            let (terminals, lanes) = (group.terminals, group.lanes);
            let mut v = vec![0.0; lanes * terminals];
            gather(&self.x, &group.nodes, terminals, lanes, &mut v);
            let mut output = Linearized::new(terminals, lanes);
            (group.block).evaluate(&v, self.options.gmin, &mut output);
            let mut charges = Charges::new(terminals, lanes);
            (group.block).evaluate_charge(&v, &mut charges);
            small_signal.slots.extend(group.slots.iter().copied());
            for lane in 0..lanes {
                for row in 0..terminals {
                    for col in 0..terminals {
                        small_signal
                            .conductance
                            .push(output.conductance(row, col, lane));
                        small_signal
                            .capacitance
                            .push(charges.capacitance(row, col, lane));
                    }
                }
            }
        }
        Some(small_signal)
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

impl Group<'_> {
    /// Check how far the old tangent moves each current and save its prediction
    /// for comparison with the device evaluation at the candidate.
    fn predict_currents(&mut self, options: &Options) -> bool {
        for lane in 0..self.lanes {
            for row in 0..self.terminals {
                let old = self.output.current(row, lane);
                let mut current = old;
                for col in 0..self.terminals {
                    let index = col * self.lanes + lane;
                    current += self.output.conductance(row, col, lane)
                        * (self.present[index] - self.expansion[index]);
                }
                self.predicted[row * self.lanes + lane] = current;
                if !within(current, old, options.reltol, options.abstol) {
                    return false;
                }
            }
        }
        true
    }
}

/// Reads every instance's terminal voltages out of the solution into the
/// `[terminal][instance]` layout; the ground reads as zero.
fn gather(x: &[f64], nodes: &[u32], terminals: usize, lanes: usize, out: &mut [f64]) {
    for lane in 0..lanes {
        for terminal in 0..terminals {
            out[terminal * lanes + lane] = match nodes[lane * terminals + terminal] {
                NO_SLOT => 0.0,
                node => x[node as usize],
            };
        }
    }
}
