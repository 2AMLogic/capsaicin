//! Transient analysis of a linear circuit: the trapezoidal rule and Gear's
//! second-order method, with steps controlled by the local truncation
//! error and cut to land on the breakpoints of the sources.
//!
//! The circuit is integrated from its operating point, or from the given
//! initial conditions with `uic`. Each step stamps the companion models of
//! the capacitors, the inductors and the couplings into the fixed pattern
//! and solves the linear system once: nothing iterates, because nothing is
//! nonlinear. After every step the local truncation error is estimated
//! from the difference between the solution and a polynomial predictor, a
//! step above the tolerance is rejected and retried with a smaller step,
//! and the step grows at most by doubling. A step is cut to land exactly
//! on the next breakpoint, the corner of a waveform, where the integration
//! restarts at order one.
//!
//! ```
//! use capsaicin::mna::Circuit;
//! use capsaicin::transient::{Sources, TransientAnalysis, Tran, Waveform};
//!
//! let mut circuit = Circuit::new();
//! circuit
//!     .voltage_source("v1", "in", "0", 0.0)
//!     .resistor("r1", "in", "out", 10e3)
//!     .capacitor("c1", "out", "0", 1e-9);
//! let assembly = circuit.assemble()?;
//!
//! let tran = Tran::new(1e-9, 100e-9);
//! let sources = Sources::new([(
//!     "v1",
//!     Waveform::pulse(0.0, 1.0, None, None, None, None, None, tran.tstep, tran.tstop)?,
//! )]);
//! let mut analysis = TransientAnalysis::new(&assembly, tran, &sources, &Default::default())?;
//! let result = analysis.run()?;
//!
//! // One time constant is 10 us, so the capacitor has charged by about
//! // one percent of the step after 100 ns.
//! let out = result.signal("v(out)").unwrap();
//! assert!((out[out.len() - 1] - 0.0099).abs() < 1e-4);
//! assert!(result.times()[0] == 0.0 && result.times()[result.times().len() - 1] == 1e-7);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The rules, their constants and the published source of each formula are
//! in `docs/transient.md`. The charge equations, history and weighted norm
//! follow `docs/specs/xyce-transient.md`, sections 2–4.
//!
//! A circuit with nonlinear instances runs the same controller with its
//! blocks placed ([`TransientAnalysis::with_blocks`]): each trial point is
//! solved by the Newton iteration of [`newton`](crate::newton) over the
//! linear part and the linearised blocks, a block that carries a charge
//! through the charge history of [`charge`], and a trial the iteration
//! cannot solve is cut like one above the tolerance. Initialization tries
//! the nonlinear operating point, with a charge-based fallback when
//! removing generated branch shunts leaves it singular.
//!
//! A device block that carries a charge also has a path of its own over a
//! prescribed voltage waveform, [`charge`]: [`ChargeHistory`] keeps the
//! accepted points of the block and turns its charge into a current by the
//! same companion equations, without a circuit around it.

mod blocks;
pub mod charge;
pub mod waveform;

use std::fmt;
use std::mem::swap;

use crate::mna::{stamp, Assembly, Matrix, NO_SLOT};
use crate::newton::block::Placed;
use crate::newton::{OperatingPoint, Reason, SolveError};
use crate::solver::left_looking::LeftLooking;
use crate::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};

use blocks::Group;

pub use charge::{ChargeHistory, Rule, Trial};
pub use waveform::Waveform;

/// The length of the step whose limit is the point after a jump, as a
/// fraction of the step ceiling.
const JUMP_STEP: f64 = 1e-10;
/// The companion conductance, in siemens, of the smallest capacitance across
/// a jump of a circuit with blocks, and the impedance, in ohms, of the
/// smallest inductance. A resistance `R` moves a state across such a jump by
/// about `1 / (R * JUMP_STIFFNESS)` of the jump.
const JUMP_STIFFNESS: f64 = 1e6;
/// Successive approximations to the zero-duration jump. A quadratic
/// charge at zero bias moves in proportion to the square root of the
/// duration, so each refinement reduces that motion by a factor of four.
const JUMP_REFINEMENT: f64 = 1.0 / 16.0;
const JUMP_REFINEMENTS: usize = 16;
/// The resistance of the clamp that holds an `.ic` node. A clamp moves its
/// node by this times the current it carries, and two clamps that a branch
/// ties share a rounding of their voltages divided by it as current.
const FORCE_OHMS: f64 = 1e-7;

/// The largest response to the currents between an instance's terminals,
/// against that to the same currents from ground, that is rounding.
const DECOUPLED: f64 = 1e-9;

/// A capacitance of a block that can jump counts as varying over a step
/// when it moves by more than this fraction.
const CAPACITANCE_STEP: f64 = 1e-6;

/// Keep some margin for a changing error coefficient on the next step.
const SAFETY: f64 = 0.9;
/// The smallest factor a rejected step is scaled by.
const SMALLEST_CUT: f64 = 0.25;
/// The largest factor a rejected step is scaled by.
const LARGEST_CUT: f64 = 0.9;
/// Rejections in a row at one time point that end the analysis.
const REJECTION_LIMIT: usize = 15;
/// The first step, as a fraction of the smaller of `tstep` and the
/// distance to the first stop time.
const FIRST_STEP: f64 = 0.01;
/// The first step after a breakpoint, as a fraction of the uncut proposal
/// that was interrupted.
const RESTART_STEP: f64 = 0.1;
/// The smallest first step after a restart, as a fraction of the ceiling, so
/// that two adjacent corners do not leave the run at their spacing.
const SHORTEST_RESTART: f64 = 1e-9;
/// The floor of the step, as a multiple of the time: ten machine
/// epsilons, within round-off of the time itself.
const FLOOR: f64 = 10.0 * f64::EPSILON;
/// The longest step, as a fraction of the ceiling, over which a time
/// integral's reset may engage or release, at a `reltol` of [`RESET_RELTOL`]
/// or more; a tighter one shortens it in proportion. The value a released
/// integral keeps is the one of the point before the switch, so the
/// resolution of the switch is its accuracy, whatever the ceiling and
/// however fast the initial condition moves there. A longer step that
/// switches one is rejected.
const RESET_STEP: f64 = 1e-9;
/// The `reltol` at which [`RESET_STEP`] applies as it stands.
const RESET_RELTOL: f64 = 1e-3;

/// The time-integration method. Both start at order one, with backward
/// Euler, at time zero and after every breakpoint, and rise to order two
/// after two accepted steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// The trapezoidal rule at order two.
    Trapezoidal,
    /// The second-order backward differentiation formula at order two.
    Gear2,
}

/// A `.tran` card, with the method and the tolerances of the integration.
#[derive(Debug, Clone, PartialEq)]
pub struct Tran {
    /// The printing increment `tstep`: the step ceiling's default when
    /// `tmax` is absent, and the default of a waveform's omitted
    /// parameters.
    pub tstep: f64,
    /// The final time.
    pub tstop: f64,
    /// The output start `tstart`. The analysis always starts at zero;
    /// `tstart` enters the default of the step ceiling only.
    pub tstart: f64,
    /// The step ceiling `tmax`.
    pub tmax: Option<f64>,
    /// Growth limit between successive steps. A factor closer to one
    /// gives more samples on fast edges for linear output interpolation.
    pub max_growth: f64,
    /// `uic`: skip the operating point and start from the initial
    /// conditions.
    pub uic: bool,
    /// The integration method.
    pub method: Method,
    /// The relative tolerance of the error test.
    pub reltol: f64,
    /// The absolute tolerance of the error test for a node voltage.
    pub vntol: f64,
    /// The absolute tolerance of the error test for a branch current.
    pub abstol: f64,
    /// Whether the corners of the waveforms are breakpoints the step is
    /// cut to land on. Off, a waveform's edge is seen only through the
    /// error test.
    pub breakpoints: bool,
}

impl Tran {
    /// The card `.tran tstep tstop` with the rest at its defaults: the
    /// trapezoidal method, the oracle's default tolerances (`reltol`
    /// `1e-3`, `vntol` `1e-6` V, `abstol` `1e-12` A) and breakpoints on.
    pub fn new(tstep: f64, tstop: f64) -> Self {
        Self {
            tstep,
            tstop,
            tstart: 0.0,
            tmax: None,
            max_growth: 2.0,
            uic: false,
            method: Method::Trapezoidal,
            reltol: 1e-3,
            vntol: 1e-6,
            abstol: 1e-12,
            breakpoints: true,
        }
    }

    /// The step ceiling: `tmax`, or the smaller of `tstep` and a fiftieth
    /// of the span from `tstart` to `tstop`, the default the oracle's
    /// manual states.
    pub fn max_step(&self) -> f64 {
        self.tmax
            .unwrap_or_else(|| self.tstep.min((self.tstop - self.tstart) / 50.0))
    }

    fn validate(&self) -> Result<(), TranError> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if !positive(self.tstep) || !positive(self.tstop) {
            return Err(TranError::BadTran {
                reason: "tstep and tstop must be finite and positive",
            });
        }
        if !(self.tstart.is_finite() && self.tstart >= 0.0 && self.tstart < self.tstop) {
            return Err(TranError::BadTran {
                reason: "tstart must be finite, at least zero and below tstop",
            });
        }
        if self.tmax.is_some_and(|tmax| !positive(tmax)) {
            return Err(TranError::BadTran {
                reason: "tmax must be finite and positive",
            });
        }
        if !(1.0..=2.0).contains(&self.max_growth) {
            return Err(TranError::BadTran {
                reason: "max_growth must lie between one and two",
            });
        }
        if !(positive(self.reltol) && positive(self.vntol) && positive(self.abstol)) {
            return Err(TranError::BadTran {
                reason: "reltol, vntol and abstol must be finite and positive",
            });
        }
        Ok(())
    }
}

/// The transient waveform of each independent source that has one, by the
/// source's name. A source without an entry holds its DC value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sources {
    /// The source name and its waveform.
    pub waveforms: Vec<(String, Waveform)>,
}

impl Sources {
    /// The sources of `waveforms`.
    pub fn new(waveforms: impl IntoIterator<Item = (impl Into<String>, Waveform)>) -> Self {
        Self {
            waveforms: waveforms
                .into_iter()
                .map(|(name, waveform)| (name.into(), waveform))
                .collect(),
        }
    }
}

/// The initial conditions of a run: the node voltages of `.ic` and the
/// `ic=` of capacitors and inductors, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InitialConditions {
    /// `.ic v(node) = value`.
    pub nodes: Vec<(String, f64)>,
    /// `ic = value` of a capacitor (its voltage) or of an inductor (its
    /// current).
    pub elements: Vec<(String, f64)>,
}

/// Why a transient analysis could not run.
#[derive(Debug, Clone, PartialEq)]
pub enum TranError {
    /// The circuit has a nonlinear instance and no block was given for
    /// it: a circuit with blocks needs [`TransientAnalysis::with_blocks`].
    Nonlinear,
    /// A block could not be placed, or the operating point of a circuit
    /// with blocks was not found.
    OperatingPoint(SolveError),
    /// The Newton iteration of a trial point did not converge, and no
    /// step could be taken from `time`: fifteen trials in a row failed
    /// there, or the step was at the floor of the time.
    NonConvergence {
        /// The time the trials were taken from.
        time: f64,
        /// Why the last iteration stopped.
        reason: Reason,
    },
    /// The pattern of the circuit is singular whatever its values.
    Structure {
        /// The unknown of the column where the structural rank fell short.
        unknown: String,
    },
    /// The system is singular at `time`.
    Singular {
        /// The time of the step, zero for the operating point.
        time: f64,
    },
    /// A value of the system or of its solution is not finite at `time`.
    NotFinite {
        /// The time of the step, zero for the operating point.
        time: f64,
    },
    /// The solver could not allocate its workspace.
    OutOfMemory,
    /// The `.tran` card, or an initial condition, cannot be used.
    BadTran {
        /// What is wrong.
        reason: &'static str,
    },
    /// A waveform parameter cannot be used.
    BadWaveform {
        /// The waveform.
        waveform: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A waveform names a source the circuit does not hold.
    UnknownSource {
        /// The source's name.
        source: String,
    },
    /// An initial condition names a node the circuit does not hold.
    UnknownNode {
        /// The node's name.
        node: String,
    },
    /// An initial condition names an element that is neither a capacitor
    /// nor an inductor, or that the circuit does not hold.
    InitialCondition {
        /// The element's name.
        element: String,
    },
    /// A rejected step was retried at or below the floor of the time
    /// without meeting the tolerance.
    StepTooSmall {
        /// The time the step was taken from.
        time: f64,
        /// The step that failed.
        step: f64,
        /// The unknown with the largest error in the last rejected step.
        worst: String,
    },
    /// Fifteen steps in a row were rejected at one time point.
    TooManyRejections {
        /// The time the steps were taken from.
        time: f64,
        /// The unknown with the largest error in the last rejected step.
        worst: String,
    },
}

impl fmt::Display for TranError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nonlinear => write!(
                f,
                "the circuit has a nonlinear instance and no block was given for it"
            ),
            Self::OperatingPoint(error) => write!(f, "the operating point: {error}"),
            Self::NonConvergence { time, reason } => write!(
                f,
                "the Newton iteration at t = {time:e} s did not converge: {reason}"
            ),
            Self::Structure { unknown } => {
                write!(f, "the circuit is structurally singular at {unknown}")
            }
            Self::Singular { time } => write!(f, "the circuit is singular at t = {time} s"),
            Self::NotFinite { time } => {
                write!(f, "a value is not finite at t = {time} s")
            }
            Self::OutOfMemory => write!(f, "the solver could not allocate its workspace"),
            Self::BadTran { reason } => write!(f, ".tran: {reason}"),
            Self::BadWaveform { waveform, reason } => write!(f, "{waveform}: {reason}"),
            Self::UnknownSource { source } => write!(f, "no source called {source}"),
            Self::UnknownNode { node } => write!(f, "no node called {node}"),
            Self::InitialCondition { element } => {
                write!(f, "{element} is not a capacitor or an inductor")
            }
            Self::StepTooSmall {
                time,
                step,
                worst,
            } => write!(
                f,
                "the step {step:e} s at t = {time:e} s is at the floor and {worst} is still above the tolerance"
            ),
            Self::TooManyRejections { time, worst } => write!(
                f,
                "fifteen steps in a row were rejected at t = {time:e} s, {worst} above the tolerance"
            ),
        }
    }
}

impl std::error::Error for TranError {}

/// The integration state of one run: everything a step reads of the past
/// and writes for the future, in one value that a batch of variants
/// carries one of each (`docs/sweeps.md`, section 6).
#[derive(Debug, Clone, PartialEq)]
pub struct Integration {
    time: f64,
    time_prev: f64,
    time_prev2: f64,
    step: f64,
    /// The accepted points since the last restart, up to two.
    depth: usize,
    /// A source jumps just after the last restart, so the point there is
    /// on the other side of the jump from the one that follows.
    jump: bool,
    /// Next time requested by the caller, independent of source corners.
    cut: Option<f64>,
    /// Rejections in a row at the current time.
    rejections: usize,
    x: Vec<f64>,
    x_prev: Vec<f64>,
    x_prev2: Vec<f64>,
    /// The voltage of each capacitor at the last accepted point: the
    /// initial condition at the start.
    capacitor_voltage: Vec<f64>,
    /// The last change in each capacitor voltage, before rounding the
    /// absolute node voltages. Gear-2 uses it for its older history term.
    capacitor_delta: Vec<f64>,
    /// The current of each capacitor at the last accepted point, as the
    /// method that got there defines it.
    capacitor_current: Vec<f64>,
    accepted: usize,
    rejected: usize,
    restarts: usize,
    started: bool,
    finished: bool,
}

impl Integration {
    /// The time of the last accepted point.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The step the next attempt is sized with, before it is cut to a
    /// stop time.
    pub fn step(&self) -> f64 {
        self.step
    }

    /// The accepted steps so far.
    pub fn accepted(&self) -> usize {
        self.accepted
    }

    /// The rejected steps so far.
    pub fn rejected(&self) -> usize {
        self.rejected
    }

    /// The restarts so far: the accepted steps that landed on a
    /// breakpoint.
    pub fn restarts(&self) -> usize {
        self.restarts
    }
}

/// An accepted point: its time and every unknown, in the order of
/// [`Assembly::unknown_name`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<'a> {
    /// The time.
    pub time: f64,
    /// The node voltages, then the branch currents.
    pub values: &'a [f64],
}

/// The waveform of every unknown over a run.
#[derive(Debug, Clone, PartialEq)]
pub struct TranResult {
    times: Vec<f64>,
    names: Vec<String>,
    /// Every unknown of every point, point by point.
    values: Vec<f64>,
    accepted: usize,
    rejected: usize,
}

impl TranResult {
    /// Times returned by this run, starting at zero for a new analysis.
    pub fn times(&self) -> &[f64] {
        &self.times
    }

    /// The names of the unknowns: node voltages, then branch currents.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Every unknown of every point, point by point.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// The unknowns of point `k`.
    ///
    /// # Panics
    ///
    /// When `k` is not below the number of points.
    pub fn point(&self, k: usize) -> &[f64] {
        let n = self.names.len();
        &self.values[k * n..(k + 1) * n]
    }

    /// The unknown called `name` (`v(node)` or `i(element)`) at every
    /// point, or `None` when no unknown has that name.
    pub fn signal(&self, name: &str) -> Option<Vec<f64>> {
        let n = self.names.len();
        let k = self.names.iter().position(|candidate| candidate == name)?;
        Some(
            (0..self.times.len())
                .map(|point| self.values[point * n + k])
                .collect(),
        )
    }

    /// The accepted steps of the run.
    pub fn accepted(&self) -> usize {
        self.accepted
    }

    /// The rejected steps of the run.
    pub fn rejected(&self) -> usize {
        self.rejected
    }
}

/// The coefficients of one step: the charge form of the method, and the
/// weight of the past solution's static part.
///
/// A capacitor of `C` farads carries
/// `a0 C (v_new - v_n) - a2 C (v_n - v_(n-1)) - kappa i_n` from its
/// positive to its negative node. An inductor of `L` henries is the
/// impedance `a0 L` with the history term `a1 L i_n + a2 L i_(n-1) - kappa v_n`, and a coupling
/// uses the mutual inductance in place of `L`, without the `kappa` term.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Coefficients {
    a0: f64,
    a1: f64,
    a2: f64,
    kappa: f64,
    /// The factor of the weighted norm in the error estimate.
    error_factor: f64,
}

/// The charge form of one step of `method` at `order` over a step `h` that
/// follows a step `h1`: `[a0, a1, a2, kappa]`, the coefficients of
/// `d_(n+1) = a0 q_(n+1) + a1 q_n + a2 q_(n-1) - kappa d_n` in
/// [`docs/transient.md`](https://github.com/2AMLogic/capsaicin/blob/main/docs/transient.md),
/// "Companion equations". Order one is backward Euler for either method.
/// The device path of a charged block ([`charge`]) shares these with the
/// linear analysis.
///
/// [`charge`]: self::charge
pub(crate) fn companion(method: Method, order: usize, h: f64, h1: f64) -> [f64; 4] {
    if order == 1 {
        return [1.0 / h, -1.0 / h, 0.0, 0.0];
    }
    match method {
        Method::Trapezoidal => [2.0 / h, -2.0 / h, 0.0, 1.0],
        Method::Gear2 => {
            // Form h / (h + h1) using the larger step as the scale.
            // In particular, a2 = fraction / h1 avoids squaring h / h1.
            let fraction = if h > h1 {
                1.0 / (1.0 + h1 / h)
            } else {
                let ratio = h / h1;
                ratio / (1.0 + ratio)
            };
            [
                (1.0 + fraction) / h,
                -1.0 / h - 1.0 / h1,
                fraction / h1,
                0.0,
            ]
        }
    }
}

impl Coefficients {
    /// The coefficients of a step `h` after steps `h1` and `h2`, and the
    /// factor the error estimate takes.
    fn new(method: Method, order: usize, h: f64, h1: f64, h2: f64) -> Self {
        let [a0, a1, a2, kappa] = companion(method, order, h, h1);
        if order == 1 {
            let predictor = 0.5 * (h + h1) / h;
            return Self {
                a0,
                a1,
                a2,
                kappa,
                error_factor: 0.5 / (0.5 + predictor),
            };
        }
        let predictor = (h + h1) * (h + h1 + h2) / (6.0 * h * h);
        let error = match method {
            Method::Trapezoidal => 1.0 / 12.0,
            Method::Gear2 => {
                let ratio = h / h1;
                (1.0 + ratio) * (1.0 + ratio) / (6.0 * ratio * (1.0 + 2.0 * ratio))
            }
        };
        Self {
            a0,
            a1,
            a2,
            kappa,
            error_factor: error / (error + predictor),
        }
    }
}

/// The transient analysis of one assembled circuit, with the symbolic
/// analysis of its pattern, the storage that the steps reuse, and the
/// integration state of the run.
pub struct TransientAnalysis<'a, S: SparseLu<Value = f64> = LeftLooking> {
    assembly: &'a Assembly,
    tran: Tran,
    max_step: f64,
    symbolic: S::Symbolic,
    numeric: Option<S::Numeric>,
    matrix: Matrix<f64>,
    /// The waveform of each voltage source, in circuit order.
    voltage: Vec<Option<Waveform>>,
    /// The waveform of each current source, in circuit order.
    current: Vec<Option<Waveform>>,
    state: Integration,
    admittance: Vec<f64>,
    /// The history source of a linear solve, or the full companion current
    /// at the Newton iterate for a circuit with blocks.
    capacitor_source: Vec<f64>,
    /// The voltage unknowns from the candidate solve, before restoring
    /// absolute voltages when the solved unknowns are increments.
    step_voltages: Vec<f64>,
    /// The provisional starting point for a half step or a jump pass.
    staged_x: Vec<f64>,
    staged_capacitor_voltage: Vec<f64>,
    /// No source slope leads into the current point: it is the start, or
    /// was solved after a jump.
    flat_before: bool,
    /// A capacitance corner ended the last step. Its published current
    /// spans the corner, so the predictor needs a right-sided estimate.
    after_crossing: bool,
    inductor_impedance: Vec<f64>,
    inductor_history: Vec<f64>,
    coupling_impedance: Vec<f64>,
    voltage_values: Vec<f64>,
    current_values: Vec<f64>,
    predicted: Vec<f64>,
    /// The end of a step that lands on a jump, while it is solved.
    before_jump: Option<f64>,
    solved: Vec<f64>,
    /// The system of the point after a source jump, with each capacitor
    /// clamped to its voltage and each inductor to its current. Built when
    /// a waveform can jump, so that a jump allocates nothing.
    jump: Option<Clamped<S>>,
    /// The same system for a step half as long, which the restart history
    /// needs to tell a jump from a current in proportion to the length.
    half_jump: Option<Clamped<S>>,
    /// The placed blocks with their charge histories. Empty for a circuit
    /// without nonlinear instances, whose steps solve the linear system
    /// once.
    groups: Vec<Group<'a>>,
    /// The unknown and tolerance of every time integral of the blocks that
    /// has a tolerance on its integrand.
    integrals: Vec<(usize, f64)>,
    /// Which unknowns are flows of a block, weighed and predicted as the
    /// currents of voltage sources are.
    flows: Vec<bool>,
    /// The right-hand side of the Newton update, `b - J x`.
    newton_rhs: Vec<f64>,
    /// The update of one Newton iteration.
    update: Vec<f64>,
    /// What the error weight of each unknown gains from the response to
    /// the terminal charges at a step where a current may step.
    allowance: Vec<f64>,
    /// One instance's share of `response`, with its drives injected from
    /// ground and returned between its terminals.
    from_ground: Vec<f64>,
    between: Vec<f64>,
    /// The summed magnitudes of the responses to the charge errors.
    response: Vec<f64>,
    /// The tolerances of the iteration at a trial point and at the
    /// operating point.
    newton_options: crate::newton::Options,
}

/// Which history supplies the companion models of a trial.
#[derive(Clone, Copy)]
enum StepStart {
    /// The zero-bias staged history used to initialize a singular DC circuit.
    /// Time integrals still obey their operating-point equations here.
    Startup,
    Accepted,
    Staged,
}

/// Why a trial point was rejected: the error estimate was above the
/// tolerance, or the Newton iteration did not converge.
enum Failure {
    /// The unknown with the largest error in the trial.
    Error(Option<usize>),
    /// Why the iteration stopped.
    Newton(Reason),
}

enum StepCheck {
    Estimate((f64, Option<usize>)),
    NewtonFailure(Reason),
}

impl<'a> TransientAnalysis<'a> {
    /// Analyses `assembly` with the in-house solver.
    ///
    /// # Errors
    ///
    /// As [`TransientAnalysis::with_solver`].
    pub fn new(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
    ) -> Result<Self, TranError> {
        Self::with_solver(assembly, tran, sources, initial)
    }
}

impl<'a> TransientAnalysis<'a> {
    /// Analyses `assembly` with the in-house solver and the blocks of its
    /// nonlinear instances.
    ///
    /// # Errors
    ///
    /// As [`Self::with_solver_and_blocks`].
    pub fn with_blocks(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
        blocks: &[(&'a dyn crate::newton::Block, &[usize])],
    ) -> Result<Self, TranError> {
        Self::with_solver_and_blocks(assembly, tran, sources, initial, blocks)
    }

    /// As [`Self::with_blocks`], with the node voltages of `.nodeset`: the
    /// startup operating point of a circuit with blocks starts its Newton
    /// iteration from them, every other unknown at zero. They are a starting
    /// guess and hold no node. Use them where a device cannot be evaluated
    /// with all its terminals at zero volts. A run under `uic`, or of a
    /// circuit without blocks, solves no such point and ignores them.
    ///
    /// # Errors
    ///
    /// As [`Self::with_blocks`], [`TranError::UnknownNode`] for a name the
    /// circuit does not hold and [`TranError::BadTran`] for a value that is
    /// not finite.
    pub fn with_blocks_and_nodeset(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
        nodeset: &[(&str, f64)],
        blocks: &[(&'a dyn crate::newton::Block, &[usize])],
    ) -> Result<Self, TranError> {
        Self::prepare(assembly, tran, sources, initial, nodeset, blocks)
    }
}

impl<'a, S: SparseLu<Value = f64>> TransientAnalysis<'a, S> {
    /// Prepares the run: the symbolic analysis of the pattern, the
    /// waveforms and the initial conditions resolved to the circuit, and
    /// the operating point when `uic` is not set.
    ///
    /// A circuit with nonlinear instances needs its blocks:
    /// this constructor returns [`TranError::Nonlinear`] for one.
    ///
    /// # Errors
    ///
    /// As [`Self::with_solver_and_blocks`].
    pub fn with_solver(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
    ) -> Result<Self, TranError> {
        Self::with_solver_and_blocks(assembly, tran, sources, initial, &[])
    }

    /// Prepares the run of a circuit whose nonlinear instances each
    /// belong to one of `blocks`: the block, and the instances it
    /// evaluates by their index in
    /// [`assembly.nonlinear`](crate::mna::NonlinearInstances). The
    /// connection is checked as
    /// [`OperatingPoint::block`](crate::newton::OperatingPoint::block)
    /// checks it, and every instance must be in a block.
    ///
    /// Without `uic`, the initial point is the nonlinear operating point
    /// at the sources' time-zero values, found by the Newton iteration of
    /// [`newton`](crate::newton) with its stepping aids. If the DC
    /// Jacobian is singular in a circuit with generated branch shunts
    /// disabled, the startup solve uses the circuit's companion models
    /// to determine the initial voltages. Each block starts at the
    /// charge of that point. `.ic` nodes need
    /// `uic` here. Each trial time point is then solved by the Newton
    /// iteration: the linear part with its companion models, and every
    /// block at its expansion point, its charge through the companion of
    /// the step. A point the iteration cannot solve is cut like a point
    /// above the tolerance, and the rule of each block restarts at order
    /// one where the controller does. The operating point is solved by
    /// the dense LU of [`OperatingPoint`],
    /// once per run.
    ///
    /// # Errors
    ///
    /// [`TranError::OperatingPoint`] for a block that does not fit its
    /// instances, an instance in no block, or an operating point that was
    /// not found; [`TranError::Structure`] for a pattern that is singular
    /// whatever its values, [`TranError::BadTran`] for a card or an
    /// initial condition that cannot be used, [`TranError::UnknownSource`],
    /// [`TranError::UnknownNode`] and [`TranError::InitialCondition`] for a
    /// name the circuit does not hold, and [`TranError::Singular`] or
    /// [`TranError::NotFinite`] when the operating point cannot be solved.
    pub fn with_solver_and_blocks(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
        blocks: &[(&'a dyn crate::newton::Block, &[usize])],
    ) -> Result<Self, TranError> {
        Self::prepare(assembly, tran, sources, initial, &[], blocks)
    }

    fn prepare(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
        nodeset: &[(&str, f64)],
        blocks: &[(&'a dyn crate::newton::Block, &[usize])],
    ) -> Result<Self, TranError> {
        if !assembly.nonlinear.is_empty() && blocks.is_empty() {
            return Err(TranError::Nonlinear);
        }
        tran.validate()?;
        if !initial
            .elements
            .iter()
            .chain(&initial.nodes)
            .all(|(_, value)| value.is_finite())
        {
            return Err(TranError::BadTran {
                reason: "initial conditions must be finite",
            });
        }
        let n = assembly.dimension();
        let mna = assembly.pattern();
        let pattern = Pattern::new(
            mna.dimension(),
            mna.column_ptr().to_vec(),
            mna.rows().to_vec(),
        )
        .expect("the pattern of an assembly is a valid pattern");
        let symbolic =
            S::analyze(&pattern).map_err(|error: AnalyzeError| TranError::Structure {
                unknown: assembly.unknown_name(error.index),
            })?;

        let capacitors = assembly.capacitors.len();
        let inductors = assembly.inductors.len();
        let mut capacitor_initial = vec![None; capacitors];
        let mut inductor_initial = vec![0.0; inductors];
        for (name, value) in &initial.elements {
            if let Some(k) = position(&assembly.capacitors.names, name) {
                capacitor_initial[k] = Some(*value);
            } else if let Some(k) = position(&assembly.inductors.names, name) {
                inductor_initial[k] = *value;
            } else {
                return Err(TranError::InitialCondition {
                    element: name.clone(),
                });
            }
        }
        let mut voltage = vec![None; assembly.voltage_sources.len()];
        let mut current = vec![None; assembly.current_sources.len()];
        for (name, waveform) in &sources.waveforms {
            if let Some(k) = position(&assembly.voltage_sources.names, name) {
                voltage[k] = Some(waveform.clone());
            } else if let Some(k) = position(&assembly.current_sources.names, name) {
                current[k] = Some(waveform.clone());
            } else {
                return Err(TranError::UnknownSource {
                    source: name.clone(),
                });
            }
        }
        let mut nodes = Vec::with_capacity(initial.nodes.len());
        for (name, value) in &initial.nodes {
            let unknown = assembly
                .node_unknown(name)
                .ok_or_else(|| TranError::UnknownNode { node: name.clone() })?;
            nodes.push((unknown, *value));
        }
        let rule = match tran.method {
            Method::Trapezoidal => Rule::Trapezoidal,
            Method::Gear2 => Rule::Gear2,
        };
        let mut placed = vec![None; assembly.nonlinear.len()];
        let mut groups = Vec::with_capacity(blocks.len());
        let setup = |error| TranError::OperatingPoint(SolveError::Setup(error));
        for &(block, instances) in blocks {
            let placed_block = Placed::new(assembly, block, instances, &mut placed, groups.len())
                .map_err(setup)?;
            groups.push(Group::new(placed_block, rule));
        }
        let mut flows = vec![false; assembly.dimension()];
        for group in &groups {
            group.placed.mark_flows(&mut flows);
        }
        if placed.iter().any(Option::is_none) {
            let unplaced = placed
                .iter()
                .enumerate()
                .filter(|(_, group)| group.is_none())
                .map(|(instance, _)| assembly.nonlinear.names[instance].clone())
                .collect();
            return Err(setup(crate::newton::SetupError::UnplacedInstances(
                unplaced,
            )));
        }
        if !groups.is_empty() && !nodes.is_empty() && !tran.uic {
            return Err(TranError::BadTran {
                reason: ".ic on a circuit with blocks needs uic",
            });
        }

        let newton_options = blocks::options(&tran);
        let mut analysis = Self {
            assembly,
            max_step: tran.max_step(),
            tran,
            symbolic,
            numeric: None,
            matrix: assembly.matrix(),
            voltage,
            current,
            state: Integration {
                time: 0.0,
                time_prev: 0.0,
                time_prev2: 0.0,
                step: 0.0,
                depth: 0,
                jump: false,
                cut: None,
                rejections: 0,
                x: vec![0.0; n],
                x_prev: vec![0.0; n],
                x_prev2: vec![0.0; n],
                capacitor_voltage: vec![0.0; capacitors],
                capacitor_delta: vec![0.0; capacitors],
                capacitor_current: vec![0.0; capacitors],
                accepted: 0,
                rejected: 0,
                restarts: 0,
                started: false,
                finished: false,
            },
            admittance: vec![0.0; capacitors],
            capacitor_source: vec![0.0; capacitors],
            step_voltages: vec![0.0; assembly.node_count()],
            staged_x: vec![0.0; n],
            staged_capacitor_voltage: vec![0.0; capacitors],
            flat_before: true,
            after_crossing: false,
            inductor_impedance: vec![0.0; inductors],
            inductor_history: vec![0.0; inductors],
            coupling_impedance: vec![0.0; assembly.couplings.len()],
            voltage_values: vec![0.0; assembly.voltage_sources.len()],
            current_values: vec![0.0; assembly.current_sources.len()],
            predicted: vec![0.0; n],
            before_jump: None,
            solved: vec![0.0; n],
            jump: None,
            half_jump: None,
            groups,
            integrals: Vec::new(),
            flows,
            newton_rhs: vec![0.0; n],
            update: vec![0.0; n],
            allowance: vec![0.0; n],
            from_ground: vec![0.0; n],
            between: vec![0.0; n],
            response: vec![0.0; n],
            newton_options,
        };
        let mut guess = Vec::new();
        if !nodeset.is_empty() {
            guess.resize(n, 0.0);
            for &(name, value) in nodeset {
                if !value.is_finite() {
                    return Err(TranError::BadTran {
                        reason: ".nodeset values must be finite",
                    });
                }
                let unknown =
                    assembly
                        .node_unknown(name)
                        .ok_or_else(|| TranError::UnknownNode {
                            node: name.to_owned(),
                        })?;
                guess[unknown as usize] = value;
            }
        }
        analysis.initialize(&nodes, &capacitor_initial, &inductor_initial, guess)?;
        let h = analysis.max_step * JUMP_STEP;
        analysis.jump = analysis.jump_system(h);
        if !assembly.capacitors.is_empty() {
            analysis.half_jump = analysis.jump_system(0.5 * h);
        }
        Ok(analysis)
    }

    /// The integration state of the run.
    pub fn integration(&self) -> &Integration {
        &self.state
    }

    /// Asks the next step to be cut to land exactly on `time`, a time a
    /// caller found: the mixed-signal boundary needs the integration to
    /// reach a time the digital side named. The cut applies once and is
    /// not a restart: the order and the history stay. A `time` that is not
    /// after the current time, or not finite, is ignored.
    pub fn cut_at(&mut self, time: f64) {
        if time.is_finite() && time > self.state.time {
            self.state.cut = Some(time);
        }
    }

    /// Advances to the next point and returns it: the initial point on
    /// the first call, then one point per accepted step. `None` once the
    /// final time has been returned.
    ///
    /// After the first step, a step allocates nothing while the pivots of
    /// the last factorization stay acceptable.
    ///
    /// # Errors
    ///
    /// [`TranError::Singular`] or [`TranError::NotFinite`] when a step
    /// cannot be solved, [`TranError::StepTooSmall`] and
    /// [`TranError::TooManyRejections`] when no step meets the tolerance.
    pub fn step(&mut self) -> Result<Option<Point<'_>>, TranError> {
        if !self.state.started {
            self.state.started = true;
            return Ok(Some(self.point()));
        }
        if self.state.finished {
            return Ok(None);
        }
        while !self.attempt()? {}
        Ok(Some(self.point()))
    }

    /// Collects all remaining points to the final time. The counters
    /// include any calls to `step` before this call.
    ///
    /// # Errors
    ///
    /// As [`TransientAnalysis::step`].
    pub fn run(&mut self) -> Result<TranResult, TranError> {
        let n = self.assembly.dimension();
        let mut times = Vec::new();
        let mut values = Vec::new();
        while let Some(point) = self.step()? {
            times.push(point.time);
            values.extend_from_slice(point.values);
        }
        let state = &self.state;
        Ok(TranResult {
            times,
            names: (0..n).map(|k| self.assembly.unknown_name(k)).collect(),
            values,
            accepted: state.accepted,
            rejected: state.rejected,
        })
    }

    fn point(&self) -> Point<'_> {
        Point {
            time: self.state.time,
            values: &self.state.x,
        }
    }

    /// Solves the initial state: the operating point, with the `.ic`
    /// nodes forced, or the initial conditions under `uic`.
    fn initialize(
        &mut self,
        nodes: &[(u32, f64)],
        capacitor_initial: &[Option<f64>],
        inductor_initial: &[f64],
        guess: Vec<f64>,
    ) -> Result<(), TranError> {
        let (stop, _) = self.next_stop();
        self.state.step = (stop.min(self.tran.tstep) * FIRST_STEP).min(self.max_step);
        let a = self.assembly;
        if self.tran.uic {
            for &(unknown, value) in nodes {
                self.state.x[unknown as usize] = value;
            }
            for (slots, &value) in a.inductors.slots.iter().zip(inductor_initial) {
                self.state.x[slots.branch.rhs as usize] = value;
            }
        } else if !self.groups.is_empty() {
            self.operating_point(guess)?;
        } else {
            self.load_sources(0.0);
            let m = &mut self.matrix;
            a.stamp_dc_passives(m);
            a.stamp_controlled(m);
            stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
            stamp::currents(&a.current_sources.slots, &self.current_values, m);
            if nodes.is_empty() {
                self.solve(0.0)?;
            } else {
                self.force(nodes)?;
            }
            swap(&mut self.state.x, &mut self.solved);
        }
        for (k, slot) in a.capacitors.current.iter().enumerate() {
            let voltage = difference(&self.state.x, (slot.p, slot.m));
            self.state.capacitor_voltage[k] = if self.tran.uic {
                capacitor_initial[k].unwrap_or(voltage)
            } else {
                voltage
            };
        }
        if !self.groups.is_empty() {
            if self.tran.uic {
                self.initial_integrals()?;
            }
            self.seed_blocks(StepStart::Accepted)?;
        }
        Ok(())
    }

    /// The operating point of a circuit with blocks: the Newton iteration
    /// of `newton`, with its stepping aids, at the sources' time-zero values and
    /// the resistive part of every block. The dense LU of the operating
    /// point solves it, once per run.
    fn operating_point(&mut self, guess: Vec<f64>) -> Result<(), TranError> {
        self.load_sources(0.0);
        let mut operating_point = OperatingPoint::new(self.assembly, &self.newton_options)
            .with_source_values(&self.voltage_values, &self.current_values);
        if !guess.is_empty() {
            operating_point = operating_point
                .with_initial_guess(guess.clone())
                .map_err(|error| TranError::OperatingPoint(SolveError::Setup(error)))?;
        }
        for group in &self.groups {
            operating_point
                .block(group.placed.block, &group.placed.instances)
                .map_err(|error| TranError::OperatingPoint(SolveError::Setup(error)))?;
        }
        match operating_point.solve() {
            Ok(_) => {
                self.state.x.copy_from_slice(operating_point.solution());
                Ok(())
            }
            Err(SolveError::NonConvergence(failure))
                if matches!(failure.attempts[0].reason, Reason::Singular { .. })
                    && self
                        .groups
                        .iter()
                        .any(|group| group.placed.block.gmin_only_while_stepping()) =>
            {
                self.start_with_charge(&guess)
            }
            Err(error) => Err(TranError::OperatingPoint(error)),
        }
    }

    /// Forces the `.ic` nodes, as if each were held by an equal, very large
    /// conductance to a source of its value: a clamp of [`FORCE_OHMS`] on
    /// the node. The circuit's own equations decide what a clamp can move,
    /// so a node the sources or controlled sources fix keeps its voltage,
    /// and a floating capacitor gets the DC solution it lacks without one.
    ///
    /// The second solve clamps the nodes to the voltages of the first. The
    /// clamps then agree with the circuit and carry no current of their own
    /// beyond what holds the nodes, so no branch current is left with the
    /// large current of a clamp that contradicts a source.
    fn force(&mut self, nodes: &[(u32, f64)]) -> Result<(), TranError> {
        let mut clamps: Vec<((u32, u32), f64)> = Vec::with_capacity(nodes.len());
        let mut values = Vec::with_capacity(nodes.len());
        for &(node, value) in nodes {
            // The first assignment of a node holds.
            if !clamps.iter().any(|&((other, _), _)| other == node) {
                clamps.push(((node, NO_SLOT), FORCE_OHMS));
                values.push(value);
            }
        }
        let n = self.matrix.dimension();
        let scale = vec![1.0; n];
        let mut forced = Clamped::<S>::new(&self.matrix, &scale, &clamps, 0.0)?;
        forced.rhs[..n].copy_from_slice(self.matrix.rhs_values());
        forced.rhs[n..].copy_from_slice(&values);
        forced.solve(0.0)?;
        for (k, &(pair, _)) in clamps.iter().enumerate() {
            forced.rhs[n + k] = difference(&forced.out, pair);
        }
        forced.solve(0.0)?;
        self.solved.copy_from_slice(&forced.out[..n]);
        Ok(())
    }

    /// The next stop time, and whether it is a breakpoint: the first
    /// breakpoint after the current time, a caller's cut, or the final
    /// time.
    fn next_stop(&self) -> (f64, bool) {
        let t = self.state.time;
        let mut stop = self.tran.tstop;
        let mut breakpoint = false;
        if self.tran.breakpoints {
            for waveform in self.voltage.iter().chain(&self.current).flatten() {
                if let Some(corner) = waveform.next_breakpoint(t) {
                    if corner < stop {
                        stop = corner;
                        breakpoint = true;
                    }
                }
            }
        }
        if let Some(cut) = self.state.cut {
            if cut > t && cut < stop {
                stop = cut;
                breakpoint = false;
            }
        }
        (stop, breakpoint)
    }

    /// Attempts one step: `Ok(true)` when it was accepted, `Ok(false)`
    /// when it was rejected and the next attempt is due.
    fn attempt(&mut self) -> Result<bool, TranError> {
        let (stop, breakpoint) = self.next_stop();
        let t = self.state.time;
        let proposal = self.state.step;
        let distance = stop - t;
        // An endpoint within round-off of the stop lands on it: just short
        // of a breakpoint, that breakpoint lies a rounding after the time,
        // is passed over, and the step would cross it.
        let landed = proposal >= distance || t + proposal >= stop - stop.abs() * waveform::ROUNDING;
        let t_new = if landed { stop } else { t + proposal };
        let h = t_new - t;
        if h <= 0.0 {
            return Err(TranError::StepTooSmall {
                time: t,
                step: h,
                worst: self.worst_name(None),
            });
        }
        let order = if self.state.depth >= 2 && self.state.rejections == 0 {
            2
        } else {
            1
        };
        let coefficients = Coefficients::new(
            self.tran.method,
            order,
            h,
            t - self.state.time_prev,
            self.state.time_prev - self.state.time_prev2,
        );
        // A step that ends on a jump integrates the values before it; the
        // values after it are solved for once the step is accepted.
        let jumped = landed && self.tran.breakpoints && self.jumps(left_of(t_new), t_new);
        self.before_jump = jumped.then_some(t_new);
        let predicted = self.state.depth >= 1;
        if predicted {
            self.predict(order, t_new);
        }
        if !self.groups.is_empty() {
            let guess = if predicted {
                &self.predicted
            } else {
                &self.state.x
            };
            self.solved.copy_from_slice(guess);
        }
        if let Some(reason) = self.solve_step(t_new, true, &coefficients, StepStart::Accepted)? {
            return self.reject(t, proposal, h, 0.0, Failure::Newton(reason));
        }
        // A reset that engages or releases is a corner no source announces.
        // Close in on it by shorter steps, then take it as a breakpoint: the
        // error estimate measures a jump that does not shrink with the step.
        let switched = self.switches();
        let correction = predicted.then(|| self.error(coefficients.error_factor, h, false));
        // A derivative can jump across a corner with continuous charge.
        // Only look for a crossing when the ordinary test fails: roundoff
        // can move a quiescent junction either side of zero. The jumping
        // current can show in any unknown, through a controlled source.
        let failed = correction.is_some_and(|(error, _)| error > 1.0);
        let crossing = failed && self.capacitance_crossing();
        let accuracy = (self.newton_options.reltol / RESET_RELTOL).min(1.0);
        let resolution = self.max_step * RESET_STEP * accuracy;
        // The search also ends when no shorter step reaches an earlier
        // representable point: the shorter proposal must neither round to
        // this endpoint again nor land on the same stop.
        let shorter = (h * SMALLEST_CUT).max(FLOOR * t);
        let earlier_time = t + shorter;
        let earlier = earlier_time > t
            && earlier_time < t_new
            && earlier_time < stop - stop.abs() * waveform::ROUNDING;
        // A release also has to be close enough for the value it keeps,
        // however fast the initial condition moves there.
        let unresolved = switched
            && (h > resolution || (h > self.max_step * FLOOR && !self.releases_resolved()));
        if (unresolved || (crossing && h > self.max_step * self.tran.reltol.sqrt())) && earlier {
            // Locating a switch is not a failure to converge: it does not
            // count towards the rejection limit, and it ends at the
            // resolution.
            self.state.rejected += 1;
            self.state.step = shorter;
            return Ok(false);
        }
        let (estimate, worst) = if switched {
            (0.0, None)
        } else if let Some(error) = correction {
            if failed && self.charge_allowance(h, crossing)? {
                self.error(coefficients.error_factor, h, true)
            } else {
                error
            }
        } else {
            match self.halving_error(t_new)? {
                StepCheck::Estimate(error) => error,
                StepCheck::NewtonFailure(reason) => {
                    return self.reject(t, proposal, h, 0.0, Failure::Newton(reason));
                }
            }
        };
        let (state_estimate, state_worst) = if predicted && !switched {
            self.state_error(h)
        } else {
            (0.0, None)
        };
        let growth = |estimate: f64, order: usize| {
            if estimate.is_finite() {
                SAFETY * (1.0 / estimate).powf(1.0 / (order + 1) as f64)
            } else {
                0.0
            }
        };
        // Device states are first order whatever the rule of the circuit.
        let ratio = growth(estimate, order)
            .min(growth(state_estimate, 1))
            .min(self.tran.max_growth);
        let fits = |estimate: f64| estimate.is_finite() && estimate <= 1.0;
        if !fits(estimate) || !fits(state_estimate) {
            let worst = if state_estimate > estimate {
                state_worst
            } else {
                worst
            };
            return self.reject(t, proposal, h, ratio, Failure::Error(worst));
        }
        if !predicted {
            if self.groups.is_empty() {
                self.predict_restart_currents()?;
            } else {
                self.predict_restart_currents_blocks(t_new)?;
            }
            // The half steps and the restart predictor leave companions of
            // their own, and the commit reads those of the whole step.
            self.load_capacitor_companions(&coefficients, StepStart::Accepted);
        }
        self.before_jump = None;
        // Nothing of the step is published until the jump is solved too.
        if jumped {
            if self.groups.is_empty() {
                self.cross_jump(t_new)?;
            } else {
                self.cross_jump_blocks(t_new)?;
            }
        }
        let restart = (landed && breakpoint) || jumped || switched || crossing;
        self.commit(t_new, h, restart, jumped, ratio);
        self.flat_before = jumped;
        self.after_crossing = crossing && !jumped;
        if jumped && self.groups.is_empty() {
            self.apply_jump();
        }
        Ok(true)
    }

    /// A rejected trial at `t`, of length `h` and proposal `proposal`:
    /// the step shrinks by `ratio` within the cut bounds and the next
    /// attempt is due. A trial at the floor of the time, or the fifteenth
    /// in a row at one point, ends the analysis with the error of its
    /// failure, the error estimate's or the Newton iteration's.
    fn reject(
        &mut self,
        t: f64,
        proposal: f64,
        h: f64,
        ratio: f64,
        failure: Failure,
    ) -> Result<bool, TranError> {
        self.state.rejected += 1;
        self.state.rejections += 1;
        let floor = FLOOR * t;
        let at_floor = proposal <= floor || h <= floor;
        if at_floor || self.state.rejections >= REJECTION_LIMIT {
            return Err(match failure {
                Failure::Error(worst) if at_floor => TranError::StepTooSmall {
                    time: t,
                    step: h,
                    worst: self.worst_name(worst),
                },
                Failure::Error(worst) => TranError::TooManyRejections {
                    time: t,
                    worst: self.worst_name(worst),
                },
                Failure::Newton(reason) => TranError::NonConvergence { time: t, reason },
            });
        }
        self.state.step = (h * ratio.clamp(SMALLEST_CUT, LARGEST_CUT)).max(floor);
        Ok(false)
    }

    /// Builds the system of the point after a jump: the limit of a step of
    /// no length. A capacitor is a voltage source of its own voltage and an
    /// inductor a current source of its own current, each softened by the
    /// term of a backward Euler step of length `h`, [`JUMP_STEP`] of the
    /// ceiling or a part of it. The
    /// softening moves no state measurably, and it divides the charge of a
    /// loop of capacitors and sources, or the flux of a cutset of
    /// inductors, as the element values do. The states are branch unknowns,
    /// so a short step does not add a large conductance to a small one.
    ///
    /// `None` when no source has a waveform that could jump, or when the
    /// system cannot be factored: a jump then reports the singularity.
    fn jump_system(&mut self, h: f64) -> Option<Clamped<S>> {
        if !self.groups.is_empty() {
            return None;
        }
        let mut waveforms = self.voltage.iter().chain(&self.current).flatten();
        if !self.tran.breakpoints || waveforms.next().is_none() {
            return None;
        }
        let a = self.assembly;
        for (z, &henries) in self.inductor_impedance.iter_mut().zip(&a.inductors.henries) {
            *z = henries / h;
        }
        for (z, &mutual) in self
            .coupling_impedance
            .iter_mut()
            .zip(&a.couplings.mutual_henries)
        {
            *z = mutual / h;
        }
        self.inductor_history.fill(0.0);
        let m = &mut self.matrix;
        m.clear();
        a.resistors.stamp_dc(m);
        stamp::inductors(
            &a.inductors.slots,
            &self.inductor_impedance,
            &self.inductor_history,
            m,
        );
        stamp::couplings(&a.couplings.slots, &self.coupling_impedance, m);
        a.stamp_controlled(m);
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        // An inductor's row, divided by its impedance, states its current.
        let mut scale = vec![1.0; m.dimension()];
        for (slots, &henries) in a.inductors.slots.iter().zip(&a.inductors.henries) {
            scale[slots.branch.rhs as usize] = -h / henries;
        }
        let clamps: Vec<_> = a
            .capacitors
            .current
            .iter()
            .zip(&a.capacitors.farads)
            .map(|(slot, &farads)| ((slot.p, slot.m), h / farads))
            .collect();
        Clamped::new(&self.matrix, &scale, &clamps, 0.0).ok()
    }

    /// Solves the point at `t` after the sources have jumped there, from the
    /// states of the step in `solved`, which ends just before the jump. The
    /// first solve moves the states as far as the jump forces them; the
    /// second starts from the moved states, so that the branch currents it
    /// reports hold no impulse.
    fn cross_jump(&mut self, t: f64) -> Result<(), TranError> {
        self.load_sources(t);
        let a = self.assembly;
        let h = self.max_step * JUMP_STEP;
        let n = a.dimension();
        let Some(jump) = self.jump.as_mut() else {
            return Err(TranError::Singular { time: t });
        };
        let m = &mut self.matrix;
        m.clear();
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        stamp::currents(&a.current_sources.slots, &self.current_values, m);
        jump.rhs[..n].copy_from_slice(m.rhs_values());
        for pass in 0..2 {
            let x: &[f64] = if pass == 0 { &self.solved } else { &jump.out };
            let rhs = &mut jump.rhs;
            for slots in &a.inductors.slots {
                let branch = slots.branch.rhs as usize;
                rhs[branch] = x[branch];
            }
            for (&(row_a, row_b), &mutual) in
                a.couplings.branches.iter().zip(&a.couplings.mutual_henries)
            {
                let (row_a, row_b) = (row_a as usize, row_b as usize);
                rhs[row_a] -= jump.scale[row_a] * mutual / h * x[row_b];
                rhs[row_b] -= jump.scale[row_b] * mutual / h * x[row_a];
            }
            for (k, slot) in a.capacitors.current.iter().enumerate() {
                rhs[n + k] = difference(x, (slot.p, slot.m));
            }
            jump.solve(t)?;
        }
        Ok(())
    }

    /// Initial duration for the zero-time limit. A larger element must
    /// never lengthen the step seen by a smaller one.
    fn block_jump_step(&self) -> f64 {
        let a = self.assembly;
        let charges = self.groups.iter().flat_map(|group| {
            let charges = group.trial.charges();
            (0..group.placed.lanes).flat_map(move |lane| {
                (0..group.placed.terminals).map(move |k| charges.capacitance(k, k, lane))
            })
        });
        a.capacitors
            .farads
            .iter()
            .copied()
            .chain(a.inductors.henries.iter().copied())
            .chain(charges)
            .map(f64::abs)
            .filter(|&value| value > 0.0)
            .reduce(f64::min)
            .map_or(self.max_step * JUMP_STEP, |smallest| {
                smallest / JUMP_STIFFNESS
            })
    }

    /// Find the zero-time redistribution from the same pre-jump history
    /// at each duration. A block can have zero differential capacitance
    /// at rest yet store charge as soon as its voltage moves. Check the
    /// resulting voltages instead of assuming the first tangent suffices.
    /// Only the final pass takes the redistributed state as its history,
    /// so the published currents carry no impulse.
    fn cross_jump_blocks(&mut self, t: f64) -> Result<(), TranError> {
        let mut h = self.block_jump_step();
        self.stage_trial(StepStart::Accepted);
        self.solve_jump_pass(t, h)?;
        let nodes = self.assembly.node_count();
        for _ in 0..JUMP_REFINEMENTS {
            self.predicted[..nodes].copy_from_slice(&self.solved[..nodes]);
            h *= JUMP_REFINEMENT;
            self.solve_jump_pass(t, h)?;
            if self.solved[..nodes]
                .iter()
                .zip(&self.predicted)
                .zip(&self.flows)
                // A flow is a current, which no jump test reads.
                .all(|((now, before), &flow)| flow || (now - before).abs() <= self.tran.vntol)
            {
                self.stage_trial(StepStart::Staged);
                return self.solve_jump_pass(t, h);
            }
        }
        Err(TranError::NonConvergence {
            time: t,
            reason: Reason::IterationLimit,
        })
    }

    fn solve_jump_pass(&mut self, t: f64, h: f64) -> Result<(), TranError> {
        let coefficients = Coefficients::new(self.tran.method, 1, h, 0.0, 0.0);
        match self.newton(t, &coefficients, StepStart::Staged)? {
            Some(reason) => Err(TranError::NonConvergence { time: t, reason }),
            None => Ok(()),
        }
    }

    /// Makes the current trial the starting point for another solve.
    /// The accepted solution and every accepted history stay in place.
    fn stage_trial(&mut self, start: StepStart) {
        self.staged_x.copy_from_slice(&self.solved);
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            self.staged_capacitor_voltage[k] = difference(&self.solved, (slot.p, slot.m));
        }
        for group in &mut self.groups {
            if let StepStart::Accepted = start {
                group.staged_history.clone_from(&group.history);
            }
            group.staged_history.accept(&group.trial);
        }
    }

    /// Replaces the accepted point by the one [`Self::cross_jump`] solved.
    /// Time does not advance.
    fn apply_jump(&mut self) {
        let Some(jump) = &self.jump else { return };
        let n = self.assembly.dimension();
        let s = &mut self.state;
        s.x.copy_from_slice(&jump.out[..n]);
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            s.capacitor_voltage[k] = difference(&s.x, (slot.p, slot.m));
            s.capacitor_current[k] = jump.out[n + k];
        }
    }

    /// The error estimate of a step with no history to predict from: the
    /// step again as two half steps of backward Euler. The difference of the
    /// results is half the local error of the whole step, taken in the
    /// capacitor voltages, inductor currents, block terminal charges and
    /// additional device states.
    /// The other unknowns follow
    /// from those and the sources, and a jump that an inconsistent initial
    /// state forces on them does not shrink with the step.
    ///
    /// Leaves the whole step in `solved` and the history as it was, but not
    /// its system: an accepted step reloads its capacitor companions. When
    /// no time lies between the endpoints there is no correction to weigh.
    fn halving_error(&mut self, t_new: f64) -> Result<StepCheck, TranError> {
        let t = self.state.time;
        let middle = t + 0.5 * (t_new - t);
        if middle <= t || middle >= t_new {
            return Ok(StepCheck::Estimate((0.0, None)));
        }
        self.predicted.copy_from_slice(&self.solved);
        let half = |h| Coefficients::new(self.tran.method, 1, h, 0.0, 0.0);
        let (first, second) = (half(middle - t), half(t_new - middle));

        for group in &mut self.groups {
            swap(&mut group.whole_trial, &mut group.trial);
        }
        let mut failure = self.solve_step(middle, false, &first, StepStart::Accepted)?;
        if failure.is_none() {
            self.stage_trial(StepStart::Accepted);
            failure = self.solve_step(t_new, false, &second, StepStart::Staged)?;
        }
        let checked = if let Some(reason) = failure {
            StepCheck::NewtonFailure(reason)
        } else {
            StepCheck::Estimate(self.state_difference(t_new - t))
        };
        for group in &mut self.groups {
            swap(&mut group.whole_trial, &mut group.trial);
        }
        self.solved.copy_from_slice(&self.predicted);
        Ok(checked)
    }

    /// Stores the source currents on the right side of a restart in the
    /// prediction buffer, for the next step to use as history.
    ///
    /// The short-step system has zero stored state and is driven by the
    /// change of source slopes times its step length. Its response as that
    /// length goes to zero is the step in the capacitor currents and the
    /// branch currents that balance them. At a finite length it also holds
    /// currents in proportion to the length, such as that of a resistor
    /// across a source, which are no step. The system of half the length,
    /// with the same drive, gives twice the response at half the length,
    /// so its difference from the whole one drops those currents.
    fn predict_restart_currents(&mut self) -> Result<(), TranError> {
        let a = self.assembly;
        let mut branches = voltage_source_unknowns(a).peekable();
        if branches.peek().is_none() {
            return Ok(());
        }
        for branch in branches {
            self.predicted[branch] = self.state.x[branch];
        }
        let (Some(jump), Some(half)) = (self.jump.as_mut(), self.half_jump.as_mut()) else {
            return Ok(());
        };
        let h = self.max_step * JUMP_STEP;
        for (value, waveform) in self.voltage_values.iter_mut().zip(&self.voltage) {
            *value = h * slope_change(waveform, self.state.time, self.flat_before);
        }
        for (value, waveform) in self.current_values.iter_mut().zip(&self.current) {
            *value = h * slope_change(waveform, self.state.time, self.flat_before);
        }
        if self
            .voltage_values
            .iter()
            .chain(&self.current_values)
            .all(|&v| v == 0.0)
        {
            return Ok(());
        }

        let m = &mut self.matrix;
        m.clear();
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        stamp::currents(&a.current_sources.slots, &self.current_values, m);
        jump.rhs.fill(0.0);
        jump.rhs[..a.dimension()].copy_from_slice(m.rhs_values());
        half.rhs.copy_from_slice(&jump.rhs);
        jump.solve(self.state.time)?;
        half.solve(self.state.time)?;
        for branch in voltage_source_unknowns(a) {
            self.predicted[branch] += half.out[branch] - jump.out[branch];
        }
        Ok(())
    }

    /// The weighted RMS norm of twice the difference between the whole
    /// step in `predicted` and the two halves in `solved`, over the
    /// capacitor voltages, inductor currents, block charges and additional
    /// device states, each charge weighed by `C v` and so free of any
    /// constant in it, and the unknown with the largest share.
    fn state_difference(&self, h: f64) -> (f64, Option<usize>) {
        let a = self.assembly;
        let capacitors = a.capacitors.current.iter().map(|slot| {
            let pair = (slot.p, slot.m);
            let unknown = if slot.p == NO_SLOT { slot.m } else { slot.p };
            let read = |x: &[f64]| difference(x, pair);
            (
                read(&self.state.x),
                read(&self.predicted),
                read(&self.solved),
                self.tran.vntol,
                (unknown != NO_SLOT).then_some(unknown as usize),
            )
        });
        let inductors = a.inductors.slots.iter().map(|slots| {
            let i = slots.branch.rhs as usize;
            (
                self.state.x[i],
                self.predicted[i],
                self.solved[i],
                self.tran.abstol,
                Some(i),
            )
        });
        let charges = self
            .groups
            .iter()
            .filter(|g| g.placed.block.has_charge())
            .flat_map(|g| {
                g.charge_states(
                    &self.state.x,
                    &self.predicted,
                    self.tran.vntol,
                    self.tran.abstol,
                    h,
                )
            });
        let states = self
            .groups
            .iter()
            .flat_map(|g| g.halved_states(self.tran.reltol, self.tran.abstol));
        let all = capacitors.chain(inductors).chain(charges).chain(states);
        self.weighted_difference(2.0, all)
    }

    /// The error of the device states in an ordinary step of length `h`,
    /// whose circuit unknowns [`Self::error`] weighs. Their backward
    /// differences leave an error of `h / (2 h + h1)` of the distance from
    /// the line through the two accepted points before, `h1` apart.
    fn state_error(&self, h: f64) -> (f64, Option<usize>) {
        let h1 = self.state.time - self.state.time_prev;
        let states = self
            .groups
            .iter()
            .flat_map(|g| g.predicted_states(h / h1, self.tran.reltol, self.tran.abstol));
        self.weighted_difference(h / (2.0 * h + h1), states)
    }

    /// The weighted RMS norm of `factor` times the difference between the
    /// two solutions of each state in `all`, given as `(old, new, other,
    /// absolute tolerance, unknown)`, and the unknown with the largest
    /// share.
    fn weighted_difference(
        &self,
        factor: f64,
        all: impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)>,
    ) -> (f64, Option<usize>) {
        let mut sum = 0.0;
        let mut count = 0;
        let mut largest = 0.0;
        let mut worst = None;
        for (old, new, other, absolute, unknown) in all {
            // A state that starts at zero is weighed by where it arrives.
            let weight = self.tran.reltol * old.abs().max(new.abs()) + absolute;
            let scaled = (factor * (new - other) / weight).abs();
            if !scaled.is_finite() {
                return (f64::INFINITY, unknown);
            }
            sum += scaled * scaled;
            count += 1;
            if scaled > largest {
                largest = scaled;
                worst = unknown;
            }
        }
        ((sum / count.max(1) as f64).sqrt(), worst)
    }

    fn commit(&mut self, t_new: f64, h: f64, restart: bool, jumped: bool, ratio: f64) {
        if !self.groups.is_empty() {
            self.accept_blocks(jumped, restart);
        }
        let increments = self.groups.is_empty() && self.uses_voltage_increments();
        let s = &mut self.state;
        swap(&mut s.x_prev2, &mut s.x_prev);
        swap(&mut s.x_prev, &mut s.x);
        swap(&mut s.x, &mut self.solved);
        // A corner steps the current of a voltage source, and the point
        // solved there holds the value before the step. The predictor runs
        // through the value after it. Nothing else reads these currents of
        // an earlier point, and the published point keeps its own.
        if s.depth == 0 {
            for branch in
                voltage_source_unknowns(self.assembly).chain(blocks::flow_unknowns(&self.flows))
            {
                s.x_prev[branch] = self.predicted[branch];
            }
        }
        s.time_prev2 = s.time_prev;
        s.time_prev = s.time;
        s.time = t_new;
        // No prediction across a jump: the first step after it starts the
        // history again.
        s.depth = if restart || s.jump {
            0
        } else {
            (s.depth + 1).min(2)
        };
        s.jump = false;
        s.rejections = 0;
        s.accepted += 1;
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            let pair = (slot.p, slot.m);
            let step_voltage = difference(&self.step_voltages, pair);
            s.capacitor_delta[k] = if increments {
                step_voltage
            } else {
                step_voltage - s.capacitor_voltage[k]
            };
            s.capacitor_voltage[k] = difference(&s.x, pair);
            // Newton already formed the current from voltage differences,
            // including on the last pass of a jump. Reconstructing it from
            // absolute voltages can lose a small current to cancellation.
            s.capacitor_current[k] = if self.groups.is_empty() {
                self.admittance[k] * step_voltage + self.capacitor_source[k]
            } else {
                self.capacitor_source[k]
            };
        }
        s.finished = t_new >= self.tran.tstop;
        if s.cut == Some(t_new) {
            s.cut = None;
        }
        if restart {
            s.restarts += 1;
            let proposal = s.step;
            let (next, _) = self.next_stop();
            // Two corners can be adjacent floating-point times. Even
            // then, land on both instead of scaling the gap down to zero.
            self.state.step = (proposal * RESTART_STEP)
                .min((next - t_new) * FIRST_STEP)
                .max(t_new.next_up() - t_new)
                .max(self.max_step * SHORTEST_RESTART)
                .min(self.max_step);
            self.state.jump = self.jumps(t_new, t_new.next_up());
        } else {
            s.step = (h * ratio).min(self.max_step);
        }
    }

    /// Whether a source takes another value at `to` than at `from`, two
    /// times a rounding apart.
    fn jumps(&self, from: f64, to: f64) -> bool {
        let jumps = |sources: &[Option<Waveform>], absolute: f64| {
            sources.iter().flatten().any(|waveform| {
                let (old, new) = (waveform.value(from), waveform.value(to));
                (new - old).abs() > self.tran.reltol * old.abs().max(new.abs()) + absolute
            })
        };
        jumps(&self.voltage, self.tran.vntol) || jumps(&self.current, self.tran.abstol)
    }

    /// The polynomial of degree `order` through the last accepted
    /// points, at `t_new`.
    fn predict(&mut self, order: usize, t_new: f64) {
        let s = &self.state;
        let h = t_new - s.time;
        let h1 = s.time - s.time_prev;
        if order == 1 {
            let slope = h / h1;
            for ((p, &x), &x_prev) in self.predicted.iter_mut().zip(&s.x).zip(&s.x_prev) {
                *p = x + slope * (x - x_prev);
            }
        } else {
            let h2 = s.time_prev - s.time_prev2;
            let d1 = h + h1;
            let d2 = h + h1 + h2;
            let w0 = d1 * d2 / (h1 * (h1 + h2));
            let w1 = -h * d2 / (h1 * h2);
            let w2 = h * d1 / ((h1 + h2) * h2);
            for (((p, &x), &x_prev), &x_prev2) in self
                .predicted
                .iter_mut()
                .zip(&s.x)
                .zip(&s.x_prev)
                .zip(&s.x_prev2)
            {
                *p = w0 * x + w1 * x_prev + w2 * x_prev2;
            }
        }
    }

    /// The error estimate `E`, the weighted RMS norm of the correction
    /// scaled by `factor`, and the unknown with the largest share.
    fn error(&self, factor: f64, h: f64, charge: bool) -> (f64, Option<usize>) {
        let nodes = self.assembly.node_count();
        let mut sum = 0.0;
        let mut largest = 0.0;
        let mut worst = None;
        for i in 0..self.solved.len() {
            let weight =
                if let Some(&(_, tolerance)) = self.integrals.iter().find(|&&(at, _)| at == i) {
                    self.tran.reltol * self.state.x[i].abs() + h * tolerance
                } else if i < nodes && !self.flows[i] {
                    self.tran.reltol * self.state.x[i].abs() + self.tran.vntol
                } else {
                    self.tran.reltol * self.state.x[i].abs() + self.tran.abstol
                };
            let weight = if charge {
                weight + self.allowance[i]
            } else {
                weight
            };
            let scaled = ((self.solved[i] - self.predicted[i]) / weight).abs();
            if !scaled.is_finite() {
                return (f64::INFINITY, Some(i));
            }
            sum += scaled * scaled;
            if scaled > largest {
                largest = scaled;
                worst = Some(i);
            }
        }
        let count = self.solved.len().max(1) as f64;
        (factor * (sum / count).sqrt(), worst)
    }

    /// Fills `allowance` for a trial that failed the ordinary test, and
    /// returns whether any unknown earns one.
    ///
    /// The instances whose capacitance moves over the step are not linear
    /// in their voltages there: a current they draw may step, by about the
    /// change of the capacitance times the slew. The currents that follow
    /// one of them are allowed the response to that, and at a detected
    /// crossing the voltages that follow too. An unknown that has
    /// alternated over the last three steps, as the trapezoidal rule
    /// carries a step on, is allowed the response of every instance.
    fn charge_allowance(&mut self, h: f64, crossing: bool) -> Result<bool, TranError> {
        let nodes = self.assembly.node_count();
        self.allowance.fill(0.0);
        let mut earned = false;
        if self.capacitance_varies(CAPACITANCE_STEP) && self.charge_response(h, false)? {
            for (i, (allowance, update)) in
                self.allowance.iter_mut().zip(&self.response).enumerate()
            {
                if crossing || i >= nodes || self.flows[i] {
                    *allowance = *update;
                    earned = true;
                }
            }
        }
        if self.state.depth >= 2
            && (0..self.solved.len()).any(|i| self.alternates(i))
            && self.charge_response(h, true)?
        {
            for i in 0..self.solved.len() {
                if self.alternates(i) {
                    self.allowance[i] = self.allowance[i].max(self.response[i]);
                    earned = true;
                }
            }
        }
        Ok(earned)
    }

    /// Whether unknown `i` has alternated over the last three steps and
    /// this trial. Needs two accepted steps behind it.
    fn alternates(&self, i: usize) -> bool {
        let s = &self.state;
        let (a, b) = (self.solved[i], s.x[i]);
        let (c, d) = (s.x_prev[i], s.x_prev2[i]);
        let absolute = if i < self.assembly.node_count() && !self.flows[i] {
            self.tran.vntol
        } else {
            self.tran.abstol
        };
        (a - b) * (b - c) < 0.0
            && (b - c) * (c - d) < 0.0
            && (a - b).abs() > self.tran.reltol * a.abs() + absolute
    }

    /// Sums into `response` how far every unknown can move for a current at
    /// the terminals, divided by the step length: the change of capacitance
    /// times the change of voltage of the marked instances, or the
    /// capacitance times a voltage error of all that can jump. The response
    /// follows series and controlled sources alike. Each terminal of each
    /// instance is solved for on its own and the magnitudes added, so that
    /// opposite drives do not cancel in an observer of their difference.
    ///
    /// Each drive is injected from ground, but a charge current that enters
    /// a device at one terminal leaves it at another. An unknown that no
    /// current between the instance's terminals moves, as an ammeter in a
    /// return that a gate source closes locally, sees only the path to
    /// ground and is allowed nothing by that instance.
    ///
    /// A charge depends on voltage differences alone, so the drive takes
    /// every voltage relative to the terminal it feeds: voltages moving
    /// together add nothing.
    /// False when the Jacobian of the step cannot be solved.
    fn charge_response(&mut self, h: f64, all: bool) -> Result<bool, TranError> {
        self.response.fill(0.0);
        let mut factored = false;
        for g in 0..self.groups.len() {
            let placed = &self.groups[g].placed;
            // A smooth charge, such as a diode's, earns no allowance.
            if !placed.block.capacitance_may_jump() {
                continue;
            }
            let (terminals, lanes) = (placed.terminals, placed.lanes);
            for lane in 0..lanes {
                if !(all || self.groups[g].moving[lane]) {
                    continue;
                }
                self.from_ground.fill(0.0);
                self.between.fill(0.0);
                // The first driven terminal: every other returns to it.
                let mut back = None;
                for row in 0..terminals {
                    let Some((node, drive)) = self.charge_drive(g, lane, row, all) else {
                        continue;
                    };
                    let back = *back.get_or_insert(node);
                    for returned in [false, true] {
                        if returned && back == node {
                            continue;
                        }
                        self.newton_rhs.fill(0.0);
                        if node != NO_SLOT {
                            self.newton_rhs[node as usize] += drive / h;
                        }
                        if returned && back != NO_SLOT {
                            self.newton_rhs[back as usize] -= drive / h;
                        }
                        // The matrix is the same for every drive: factor once.
                        match self.numeric.as_mut() {
                            Some(factors) if factored && drive.is_finite() => {
                                S::solve(factors, &self.newton_rhs, &mut self.update);
                                if self.update.iter().any(|v| !v.is_finite()) {
                                    return Ok(false);
                                }
                            }
                            _ => {
                                if self.solve_update()?.is_some() {
                                    return Ok(false);
                                }
                                factored = true;
                            }
                        }
                        let sum = if returned {
                            &mut self.between
                        } else {
                            &mut self.from_ground
                        };
                        for (sum, update) in sum.iter_mut().zip(&self.update) {
                            *sum += update.abs();
                        }
                    }
                }
                for ((sum, &ground), &between) in self
                    .response
                    .iter_mut()
                    .zip(&self.from_ground)
                    .zip(&self.between)
                {
                    if between > DECOUPLED * ground {
                        *sum += ground;
                    }
                }
            }
        }
        Ok(true)
    }

    /// The node and the charge error that drives it at terminal `row` of
    /// instance `lane` of group `g`, for [`Self::charge_response`]. The
    /// ground is a node here: a current drawn there returns elsewhere.
    fn charge_drive(&self, g: usize, lane: usize, row: usize, all: bool) -> Option<(u32, f64)> {
        let group = &self.groups[g];
        let placed = &group.placed;
        let node = placed.node(lane, row);
        if group.trial.derivative(row, lane) == 0.0 {
            return None;
        }
        let charges = group.trial.charges();
        let voltage = |x: &[f64], col: usize| {
            let at = placed.node(lane, col);
            if at == NO_SLOT {
                0.0
            } else {
                x[at as usize]
            }
        };
        let drive: f64 = (0..placed.terminals)
            .map(|col| {
                let c = charges.capacitance(row, col, lane);
                let v = voltage(&self.solved, col);
                if all {
                    let across = v - voltage(&self.solved, row);
                    c.abs() * (self.tran.vntol + self.tran.reltol * across.abs())
                } else {
                    // A capacitance that moved over the step steps the
                    // current by its change times the slew.
                    let moved = |col| voltage(&self.solved, col) - voltage(&self.state.x, col);
                    (c - group.before.capacitance(row, col, lane)).abs()
                        * (moved(col) - moved(row)).abs()
                }
            })
            .sum();
        Some((node, drive.abs()))
    }

    fn worst_name(&self, index: Option<usize>) -> String {
        index.map_or_else(|| "time".to_owned(), |i| self.assembly.unknown_name(i))
    }

    /// A UIC start can prescribe node voltages inconsistent with a
    /// capacitor's initial voltage. Use absolute voltages until the first
    /// step establishes a consistent reference.
    fn uses_voltage_increments(&self) -> bool {
        !self.tran.uic || self.state.accepted > 0
    }

    /// Stamps the system of a step at `t_new` with `c`: the companion
    /// models, the controlled sources and the independent sources at
    /// `t_new`. Allocates nothing.
    fn load(&mut self, t_new: f64, c: &Coefficients, start: StepStart) {
        self.load_sources(t_new);
        self.load_capacitor_companions(c, start);
        // A circuit with blocks solves for the Newton update from absolute
        // voltages: the update is the increment.
        let increments = self.groups.is_empty() && self.uses_voltage_increments();
        let a = self.assembly;
        let s = &self.state;
        let x = match start {
            StepStart::Accepted => &s.x,
            StepStart::Startup | StepStart::Staged => &self.staged_x,
        };
        for k in 0..self.inductor_impedance.len() {
            let henries = a.inductors.henries[k];
            let branch = a.inductors.slots[k].branch.rhs as usize;
            self.inductor_impedance[k] = c.a0 * henries;
            self.inductor_history[k] = c.a1 * henries * x[branch]
                + c.a2 * henries * s.x_prev[branch]
                - c.kappa * difference(x, a.inductors.nodes[k]);
        }
        for (impedance, &mutual) in self
            .coupling_impedance
            .iter_mut()
            .zip(&a.couplings.mutual_henries)
        {
            *impedance = c.a0 * mutual;
        }
        let m = &mut self.matrix;
        m.clear();
        a.resistors.stamp_dc(m);
        stamp::inductors(
            &a.inductors.slots,
            &self.inductor_impedance,
            &self.inductor_history,
            m,
        );
        stamp::couplings(&a.couplings.slots, &self.coupling_impedance, m);
        for (j, &(row_a, row_b)) in a.couplings.branches.iter().enumerate() {
            let mutual = a.couplings.mutual_henries[j];
            let (i_a, i_b) = (x[row_a as usize], x[row_b as usize]);
            m.add_rhs(
                row_a,
                c.a1 * mutual * i_b + c.a2 * mutual * s.x_prev[row_b as usize],
            );
            m.add_rhs(
                row_b,
                c.a1 * mutual * i_a + c.a2 * mutual * s.x_prev[row_a as usize],
            );
        }
        a.stamp_controlled(m);
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        stamp::currents(&a.current_sources.slots, &self.current_values, m);
        if !self.groups.is_empty() {
            // The Newton residual `b - J x` of the linear part. A companion
            // of a very short step is large, and `b` and `J x` would each
            // hold it times an absolute value and round the static currents
            // away. Its terms are formed from differences instead.
            let r = &mut self.newton_rhs;
            r.copy_from_slice(m.rhs_values());
            for (row, col, slot) in m.pattern().entries() {
                r[row as usize] -= m.values()[slot as usize] * self.solved[col as usize];
            }
            let now = &self.solved;
            for (k, slots) in a.inductors.slots.iter().enumerate() {
                let branch = slots.branch.rhs as usize;
                let henries = a.inductors.henries[k];
                r[branch] = c.a0 * henries * (now[branch] - x[branch])
                    + c.a2 * henries * (s.x_prev[branch] - x[branch])
                    - c.kappa * difference(x, a.inductors.nodes[k])
                    - difference(now, a.inductors.nodes[k]);
            }
            for (j, &(row_a, row_b)) in a.couplings.branches.iter().enumerate() {
                let mutual = a.couplings.mutual_henries[j];
                let (row_a, row_b) = (row_a as usize, row_b as usize);
                for (row, other) in [(row_a, row_b), (row_b, row_a)] {
                    r[row] += c.a0 * mutual * (now[other] - x[other])
                        + c.a2 * mutual * (s.x_prev[other] - x[other]);
                }
            }
            for (slot, &current) in a.capacitors.current.iter().zip(&self.capacitor_source) {
                if slot.p != NO_SLOT {
                    r[slot.p as usize] -= current;
                }
                if slot.m != NO_SLOT {
                    r[slot.m as usize] += current;
                }
            }
        }
        if a.capacitors.is_empty() {
            return;
        }

        if increments {
            // Move the static contributions of the previous node voltages
            // to the RHS. The capacitor models already use increments.
            let pattern = a.pattern();
            for (col, &voltage) in x[..a.node_count()].iter().enumerate() {
                for slot in pattern.column(col) {
                    let value = m.values()[slot];
                    m.add_rhs(pattern.rows()[slot], -value * voltage);
                }
            }
        }
        stamp::admittances(&a.capacitors.slots, &self.admittance, m);
        if self.groups.is_empty() {
            stamp::currents(&a.capacitors.current, &self.capacitor_source, m);
        }
    }

    /// The admittance and equivalent source of each capacitor's companion
    /// model for a step with `c`. With blocks the source is the current at
    /// the iterate in `solved`.
    fn load_capacitor_companions(&mut self, c: &Coefficients, start: StepStart) {
        let increments = self.groups.is_empty() && self.uses_voltage_increments();
        let a = self.assembly;
        let s = &self.state;
        let capacitor_voltage = match start {
            StepStart::Accepted => &s.capacitor_voltage,
            StepStart::Startup | StepStart::Staged => &self.staged_capacitor_voltage,
        };
        for k in 0..self.admittance.len() {
            let farads = a.capacitors.farads[k];
            self.admittance[k] = c.a0 * farads;
            let voltage = if !self.groups.is_empty() {
                let slot = a.capacitors.current[k];
                difference(&self.solved, (slot.p, slot.m)) - capacitor_voltage[k]
            } else if increments {
                0.0
            } else {
                -capacitor_voltage[k]
            };
            self.capacitor_source[k] = self.admittance[k] * voltage
                - c.a2 * farads * s.capacitor_delta[k]
                - c.kappa * s.capacitor_current[k];
        }
    }

    /// The value of every independent source at `t`: its waveform's, or
    /// its DC value when it has none.
    fn load_sources(&mut self, t: f64) {
        let t = if self.before_jump == Some(t) {
            left_of(t)
        } else {
            t
        };
        let a = self.assembly;
        for k in 0..self.voltage_values.len() {
            self.voltage_values[k] = self.voltage[k]
                .as_ref()
                .map_or(a.voltage_sources.dc[k], |waveform| waveform.value(t));
        }
        for k in 0..self.current_values.len() {
            self.current_values[k] = self.current[k]
                .as_ref()
                .map_or(a.current_sources.dc[k], |waveform| waveform.value(t));
        }
    }

    /// Recover absolute voltages after solving for increments. Keep the
    /// whole step's voltage unknowns for capacitor currents and history.
    ///
    /// A circuit with blocks is solved by the Newton iteration from the
    /// guess in `solved` instead; the step's voltages are the iterate, and
    /// `Ok(Some(reason))` is a point the iteration did not converge at.
    fn solve_step(
        &mut self,
        time: f64,
        save_voltages: bool,
        c: &Coefficients,
        start: StepStart,
    ) -> Result<Option<Reason>, TranError> {
        if !self.groups.is_empty() {
            let failure = self.newton(time, c, start)?;
            if save_voltages {
                self.step_voltages
                    .copy_from_slice(&self.solved[..self.assembly.node_count()]);
            }
            return Ok(failure);
        }
        self.load(time, c, start);
        self.solve(time)?;
        if self.assembly.capacitors.is_empty() {
            return Ok(None);
        }
        let increments = self.uses_voltage_increments();
        let nodes = self.assembly.node_count();
        let voltages = &mut self.solved[..nodes];
        if save_voltages {
            self.step_voltages.copy_from_slice(voltages);
        }
        if !increments {
            return Ok(None);
        }
        let previous = match start {
            StepStart::Accepted => &self.state.x,
            StepStart::Startup | StepStart::Staged => &self.staged_x,
        };
        for (v, &previous) in voltages.iter_mut().zip(previous) {
            *v += previous;
        }
        if voltages.iter().all(|v| v.is_finite()) {
            Ok(None)
        } else {
            Err(TranError::NotFinite { time })
        }
    }

    /// Factors the stamped system and solves it into `solved`, reusing
    /// the pivot sequence while it remains acceptable.
    fn solve(&mut self, time: f64) -> Result<(), TranError> {
        if self.solved.is_empty() {
            return Ok(());
        }
        solve_sparse::<S>(
            &self.symbolic,
            &mut self.numeric,
            self.matrix.values(),
            self.matrix.rhs_values(),
            &mut self.solved,
        )
        .map_err(|error| match error {
            SparseSolveError::NotFinite => TranError::NotFinite { time },
            SparseSolveError::Factor(error) => factor_error(error, time),
        })
    }
}

enum SparseSolveError {
    NotFinite,
    Factor(FactorizeError),
}

/// Solves a newly stamped system, reusing its factors while the pivots hold.
fn solve_sparse<S: SparseLu<Value = f64>>(
    symbolic: &S::Symbolic,
    numeric: &mut Option<S::Numeric>,
    values: &[f64],
    rhs: &[f64],
    out: &mut [f64],
) -> Result<(), SparseSolveError> {
    // Check before factorization so a NaN cannot look singular.
    check_finite(values, SparseSolveError::NotFinite)?;
    check_finite(rhs, SparseSolveError::NotFinite)?;
    let factors = match numeric {
        Some(factors) => {
            if S::refactor(symbolic, factors, values).is_err() || S::needs_new_pivots(factors) {
                if let Err(error) = S::repivot(symbolic, factors, values) {
                    *numeric = None;
                    return Err(SparseSolveError::Factor(error));
                }
            }
            factors
        }
        empty => empty.insert(S::factor(symbolic, values).map_err(SparseSolveError::Factor)?),
    };
    S::solve(factors, rhs, out);
    check_finite(out, SparseSolveError::NotFinite)
}

fn factor_error(error: FactorizeError, time: f64) -> TranError {
    match error {
        FactorizeError::OutOfMemory => TranError::OutOfMemory,
        _ => TranError::Singular { time },
    }
}

fn check_finite<E>(values: &[f64], error: E) -> Result<(), E> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(error)
    }
}

/// A system with some branch voltages clamped: for each clamp `(p, m)` of
/// `r` ohms, an unknown current `i` from `p` to `m` and the equation
/// `v(p) - v(m) - r i = value`. Its values are fixed when it is built; a
/// solve changes only the right-hand side and allocates nothing.
struct Clamped<S: SparseLu<Value = f64>> {
    /// Factored once at construction. An empty system needs no factors.
    numeric: Option<S::Numeric>,
    /// The factor each row of the base system was multiplied by.
    scale: Vec<f64>,
    /// The rows of the base system, then one per clamp.
    rhs: Vec<f64>,
    /// The unknowns of the base system, then the clamp currents.
    out: Vec<f64>,
}

impl<S: SparseLu<Value = f64>> Clamped<S> {
    /// Adds `clamps` to the rows of `base` scaled by `scale`, and factors
    /// the result. `time` is the one an error names.
    fn new(
        base: &Matrix<f64>,
        scale: &[f64],
        clamps: &[((u32, u32), f64)],
        time: f64,
    ) -> Result<Self, TranError> {
        let n = base.dimension();
        let dimension = n + clamps.len();
        let mut entries: Vec<(u32, u32, f64)> = base
            .pattern()
            .entries()
            .map(|(row, col, slot)| {
                let value = base.values()[slot as usize] * scale[row as usize];
                (row, col, value)
            })
            .collect();
        for (k, &((p, m), ohms)) in clamps.iter().enumerate() {
            let branch = (n + k) as u32;
            for (node, sign) in [(p, 1.0), (m, -1.0)] {
                if node != NO_SLOT {
                    entries.push((node, branch, sign));
                    entries.push((branch, node, sign));
                }
            }
            entries.push((branch, branch, -ohms));
        }
        let (pattern, values) = Pattern::from_triplets(dimension, &entries);
        let symbolic = S::analyze(&pattern).map_err(|_| TranError::Singular { time })?;
        let numeric = if dimension == 0 {
            None
        } else {
            check_finite(&values, TranError::NotFinite { time })?;
            Some(S::factor(&symbolic, &values).map_err(|e| factor_error(e, time))?)
        };
        let mut clamped = Self {
            numeric,
            scale: scale.to_vec(),
            rhs: vec![0.0; dimension],
            out: vec![0.0; dimension],
        };
        // Require a finite solution on the zero right-hand side before use.
        clamped.solve(time)?;
        Ok(clamped)
    }

    /// Solves `rhs` into `out`.
    fn solve(&mut self, time: f64) -> Result<(), TranError> {
        let Some(factors) = &mut self.numeric else {
            return Ok(());
        };
        check_finite(&self.rhs, TranError::NotFinite { time })?;
        S::solve(factors, &self.rhs, &mut self.out);
        check_finite(&self.out, TranError::NotFinite { time })
    }
}

/// A time just before `t`, further from it than the rounding within which
/// a waveform takes a time for a period boundary.
fn left_of(t: f64) -> f64 {
    t - t.abs() * (4.0 * waveform::ROUNDING)
}

/// The index of `name` in `names`.
fn position(names: &[String], name: &str) -> Option<usize> {
    names.iter().position(|candidate| candidate == name)
}

/// Branch-current unknowns of independent and controlled voltage sources.
fn voltage_source_slots(assembly: &Assembly) -> impl Iterator<Item = stamp::BranchSlots> + '_ {
    assembly
        .voltage_sources
        .slots
        .iter()
        .copied()
        .chain(assembly.vcvss.slots.iter().map(|s| s.branch))
        .chain(assembly.ccvss.slots.iter().map(|s| s.branch))
}

fn voltage_source_unknowns(assembly: &Assembly) -> impl Iterator<Item = usize> + '_ {
    voltage_source_slots(assembly).map(|s| s.rhs as usize)
}

/// A restart at initialization or after a jump has no incoming slope.
fn slope_change(waveform: &Option<Waveform>, t: f64, flat_before: bool) -> f64 {
    waveform.as_ref().map_or(0.0, |waveform| {
        let left = if flat_before {
            0.0
        } else {
            waveform.slope(t, false)
        };
        waveform.slope(t, true) - left
    })
}

/// `x[p] - x[m]` for the unknowns `(p, m)`, the ground being zero.
fn difference(x: &[f64], (p, m): (u32, u32)) -> f64 {
    let read = |unknown: u32| {
        if unknown == NO_SLOT {
            0.0
        } else {
            x[unknown as usize]
        }
    };
    read(p) - read(m)
}

#[cfg(test)]
mod tests;
