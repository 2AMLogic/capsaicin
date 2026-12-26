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

pub mod waveform;

use std::fmt;
use std::mem::swap;

use crate::mna::{stamp, Assembly, Matrix, NO_SLOT};
use crate::solver::left_looking::LeftLooking;
use crate::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};

pub use waveform::Waveform;

/// The length of the solve across a jump, as a fraction of the step
/// ceiling.
const JUMP_STEP: f64 = 1e-6;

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
    /// The circuit has a nonlinear instance; this analysis is linear.
    Nonlinear,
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
            Self::Nonlinear => write!(f, "the circuit has a nonlinear instance"),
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
    /// The voltage of each capacitor at the accepted point before that.
    capacitor_voltage_prev: Vec<f64>,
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
/// A capacitor of `C` farads is an admittance `a0 C` in parallel with a
/// current `a1 C v_n + a2 C v_(n-1) - kappa i_n` from its positive to its
/// negative node; an inductor of `L` henries is the impedance `a0 L` with
/// the history term `a1 L i_n + a2 L i_(n-1) - kappa v_n`, and a coupling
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

impl Coefficients {
    /// The coefficients of a step `h` after steps `h1` and `h2`, and the
    /// factor the error estimate takes.
    fn new(method: Method, order: usize, h: f64, h1: f64, h2: f64) -> Self {
        if order == 1 {
            let predictor = 0.5 * (h + h1) / h;
            return Self {
                a0: 1.0 / h,
                a1: -1.0 / h,
                a2: 0.0,
                kappa: 0.0,
                error_factor: 0.5 / (0.5 + predictor),
            };
        }
        let predictor = (h + h1) * (h + h1 + h2) / (6.0 * h * h);
        match method {
            Method::Trapezoidal => Self {
                a0: 2.0 / h,
                a1: -2.0 / h,
                a2: 0.0,
                kappa: 1.0,
                error_factor: (1.0 / 12.0) / (1.0 / 12.0 + predictor),
            },
            Method::Gear2 => {
                let ratio = h / h1;
                let scale = 1.0 / (1.0 + ratio);
                let error = (1.0 + ratio) * (1.0 + ratio) / (6.0 * ratio * (1.0 + 2.0 * ratio));
                Self {
                    a0: (1.0 + 2.0 * ratio) * scale / h,
                    a1: -(1.0 + ratio) / h,
                    a2: ratio * ratio * scale / h,
                    kappa: 0.0,
                    error_factor: error / (error + predictor),
                }
            }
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
    capacitor_source: Vec<f64>,
    inductor_impedance: Vec<f64>,
    inductor_history: Vec<f64>,
    coupling_impedance: Vec<f64>,
    voltage_values: Vec<f64>,
    current_values: Vec<f64>,
    predicted: Vec<f64>,
    /// The end of a step that lands on a jump, while it is solved.
    before_jump: Option<f64>,
    solved: Vec<f64>,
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

impl<'a, S: SparseLu<Value = f64>> TransientAnalysis<'a, S> {
    /// Prepares the run: the symbolic analysis of the pattern, the
    /// waveforms and the initial conditions resolved to the circuit, and
    /// the operating point when `uic` is not set.
    ///
    /// # Errors
    ///
    /// [`TranError::Nonlinear`] for a circuit with a nonlinear instance,
    /// [`TranError::Structure`] for a pattern that is singular whatever
    /// its values, [`TranError::BadTran`] for a card or an initial
    /// condition that cannot be used, [`TranError::UnknownSource`],
    /// [`TranError::UnknownNode`] and [`TranError::InitialCondition`] for a
    /// name the circuit does not hold, and [`TranError::Singular`] or
    /// [`TranError::NotFinite`] when the operating point cannot be solved.
    pub fn with_solver(
        assembly: &'a Assembly,
        tran: Tran,
        sources: &Sources,
        initial: &InitialConditions,
    ) -> Result<Self, TranError> {
        if !assembly.nonlinear.is_empty() {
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
                capacitor_voltage_prev: vec![0.0; capacitors],
                capacitor_current: vec![0.0; capacitors],
                accepted: 0,
                rejected: 0,
                restarts: 0,
                started: false,
                finished: false,
            },
            admittance: vec![0.0; capacitors],
            capacitor_source: vec![0.0; capacitors],
            inductor_impedance: vec![0.0; inductors],
            inductor_history: vec![0.0; inductors],
            coupling_impedance: vec![0.0; assembly.couplings.len()],
            voltage_values: vec![0.0; assembly.voltage_sources.len()],
            current_values: vec![0.0; assembly.current_sources.len()],
            predicted: vec![0.0; n],
            before_jump: None,
            solved: vec![0.0; n],
        };
        analysis.initialize(&nodes, &capacitor_initial, &inductor_initial)?;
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
        Ok(())
    }

    /// Forces the `.ic` nodes, as if each were held by an equal, very large
    /// conductance to a source of its value. A floating capacitor may have
    /// no DC solution until then. The temporary pattern also covers nodes
    /// without a diagonal slot.
    ///
    /// Nodes that the voltage-defined branches tie to one another form a
    /// group. A group tied to ground keeps its KCL rows: the branches
    /// decide the voltages, as the oracle's sources do. In any other group
    /// each constrained node takes the same forcing current `f`, so the
    /// rows of the group become the differences of their KCL equations,
    /// which eliminates `f`, and one equation that sets the sum of the
    /// constrained voltages to the sum of their values. A group of one node
    /// is the equation `v(node) = value`.
    fn force(&mut self, nodes: &[(u32, f64)]) -> Result<(), TranError> {
        let m = &mut self.matrix;
        let ties = voltage_ties(self.assembly);
        let ground = self.assembly.node_count();
        // The first node of each group, by the root of the group, and the
        // group each constrained node's row belongs to.
        let mut first = vec![None; ground + 1];
        let mut group = vec![None; m.dimension()];
        let mut sums = vec![0.0; m.dimension()];
        for &(node, value) in nodes {
            let node = node as usize;
            let tied = root(&ties, node);
            if tied == root(&ties, ground) || group[node].is_some() {
                continue;
            }
            let head = *first[tied].get_or_insert(node);
            group[node] = Some(head);
            sums[head] += value;
        }
        let mut entries = Vec::with_capacity(2 * m.pattern().nonzeros() + nodes.len());
        let mut rhs = m.rhs_values().to_vec();
        for (row, col, slot) in m.pattern().entries() {
            let value = m.values()[slot as usize];
            match group[row as usize] {
                None => entries.push((row, col, value)),
                // The first node's KCL equation is subtracted from the
                // others of its group.
                Some(head) if head == row as usize => {
                    for (other, _) in group
                        .iter()
                        .enumerate()
                        .filter(|&(other, &g)| g == Some(head) && other != head)
                    {
                        entries.push((other as u32, col, -value));
                    }
                }
                Some(_) => entries.push((row, col, value)),
            }
        }
        for (row, &head) in group.iter().enumerate() {
            match head {
                Some(head) if head == row => rhs[row] = sums[head],
                Some(head) => rhs[row] -= m.rhs_values()[head],
                None => {}
            }
            if let Some(head) = head {
                entries.push((head as u32, row as u32, 1.0));
            }
        }
        let (pattern, values) = Pattern::from_triplets(m.dimension(), &entries);
        let symbolic = S::analyze(&pattern).map_err(|_| TranError::Singular { time: 0.0 })?;
        solve::<S>(&symbolic, &mut None, &values, &rhs, &mut self.solved, 0.0)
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
        let landed = proposal >= distance || t + proposal >= stop;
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
        self.load(t_new, &coefficients);
        self.solve(t_new)?;
        let mut ratio = self.tran.max_growth;
        let checked = if predicted {
            Some(self.error(coefficients.error_factor))
        } else {
            self.halving_error(t_new, &coefficients)?
        };
        if let Some((estimate, worst)) = checked {
            ratio = if estimate.is_finite() {
                (SAFETY * (1.0 / estimate).powf(1.0 / (order + 1) as f64)).min(self.tran.max_growth)
            } else {
                0.0
            };
            if !estimate.is_finite() || estimate > 1.0 {
                self.state.rejected += 1;
                self.state.rejections += 1;
                let floor = FLOOR * t;
                if proposal <= floor || h <= floor {
                    return Err(TranError::StepTooSmall {
                        time: t,
                        step: h,
                        worst: self.worst_name(worst),
                    });
                }
                self.state.step = (h * ratio.clamp(SMALLEST_CUT, LARGEST_CUT)).max(floor);
                if self.state.rejections >= REJECTION_LIMIT {
                    return Err(TranError::TooManyRejections {
                        time: t,
                        worst: self.worst_name(worst),
                    });
                }
                return Ok(false);
            }
        }
        self.before_jump = None;
        self.commit(t_new, h, (landed && breakpoint) || jumped, ratio);
        if jumped {
            self.cross_jump(t_new)?;
        }
        Ok(true)
    }

    /// Replaces the accepted point at `t` by the one after the sources have
    /// jumped there: the capacitor voltages and inductor currents stay and
    /// the other unknowns follow the new values. It is one backward Euler
    /// solve over a step short enough not to move the states and long
    /// enough to keep the matrix solvable; time does not advance.
    fn cross_jump(&mut self, t: f64) -> Result<(), TranError> {
        let h = self.max_step * JUMP_STEP;
        let coefficients = Coefficients::new(self.tran.method, 1, h, 0.0, 0.0);
        self.load(t, &coefficients);
        self.solve(t)?;
        let s = &mut self.state;
        swap(&mut s.x, &mut self.solved);
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            let v = difference(&s.x, (slot.p, slot.m));
            s.capacitor_voltage[k] = v;
            s.capacitor_current[k] = self.admittance[k] * v + self.capacitor_source[k];
        }
        Ok(())
    }

    /// The error estimate of a step with no history to predict from: the
    /// step again as two half steps of backward Euler. The difference of the
    /// results is half the local error of the whole step, taken in the
    /// capacitor voltages and inductor currents. The other unknowns follow
    /// from those and the sources, and a jump that an inconsistent initial
    /// state forces on them does not shrink with the step.
    ///
    /// Leaves the whole step in `solved` and the history as it was. `None`
    /// when no time lies between the ends of the step.
    fn halving_error(
        &mut self,
        t_new: f64,
        whole: &Coefficients,
    ) -> Result<Option<(f64, Option<usize>)>, TranError> {
        let t = self.state.time;
        let middle = t + 0.5 * (t_new - t);
        if middle <= t || middle >= t_new {
            return Ok(None);
        }
        self.predicted.copy_from_slice(&self.solved);
        let half = |h| Coefficients::new(self.tran.method, 1, h, 0.0, 0.0);
        let (first, second) = (half(middle - t), half(t_new - middle));

        self.load(middle, &first);
        self.solve(middle)?;
        // Stand the middle point in for the last accepted one. A first
        // step reads nothing older, so `x_prev` can hold the accepted
        // point meanwhile; a commit overwrites it.
        let s = &mut self.state;
        swap(&mut s.x, &mut s.x_prev);
        s.x.copy_from_slice(&self.solved);
        swap(&mut s.capacitor_voltage_prev, &mut s.capacitor_voltage);
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            s.capacitor_voltage[k] = difference(&s.x, (slot.p, slot.m));
        }
        self.load(t_new, &second);
        let halves = self.solve(t_new);
        let s = &mut self.state;
        swap(&mut s.x, &mut s.x_prev);
        swap(&mut s.capacitor_voltage_prev, &mut s.capacitor_voltage);
        halves?;
        let estimate = self.state_difference();
        self.solved.copy_from_slice(&self.predicted);
        // The companion values of the step that may be committed.
        self.load(t_new, whole);
        Ok(Some(estimate))
    }

    /// The weighted RMS norm of twice the difference between the whole
    /// step in `predicted` and the two halves in `solved`, over the
    /// capacitor voltages and inductor currents, and the unknown with the
    /// largest share.
    fn state_difference(&self) -> (f64, Option<usize>) {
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
        let mut sum = 0.0;
        let mut count = 0;
        let mut largest = 0.0;
        let mut worst = None;
        for (old, whole, halves, absolute, unknown) in capacitors.chain(inductors) {
            // A state that starts at zero is weighed by where it arrives.
            let weight = self.tran.reltol * old.abs().max(whole.abs()) + absolute;
            let scaled = (2.0 * (whole - halves) / weight).abs();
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

    fn commit(&mut self, t_new: f64, h: f64, restart: bool, ratio: f64) {
        let s = &mut self.state;
        swap(&mut s.x_prev2, &mut s.x_prev);
        swap(&mut s.x_prev, &mut s.x);
        swap(&mut s.x, &mut self.solved);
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
        swap(&mut s.capacitor_voltage_prev, &mut s.capacitor_voltage);
        for (k, slot) in self.assembly.capacitors.current.iter().enumerate() {
            let v = difference(&s.x, (slot.p, slot.m));
            s.capacitor_voltage[k] = v;
            s.capacitor_current[k] = self.admittance[k] * v + self.capacitor_source[k];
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
    fn error(&self, factor: f64) -> (f64, Option<usize>) {
        let nodes = self.assembly.node_count();
        let mut sum = 0.0;
        let mut largest = 0.0;
        let mut worst = None;
        for i in 0..self.solved.len() {
            let absolute = if i < nodes {
                self.tran.vntol
            } else {
                self.tran.abstol
            };
            let weight = self.tran.reltol * self.state.x[i].abs() + absolute;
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

    fn worst_name(&self, index: Option<usize>) -> String {
        index.map_or_else(|| "time".to_owned(), |i| self.assembly.unknown_name(i))
    }

    /// Stamps the system of a step at `t_new` with `c`: the companion
    /// models, the controlled sources and the independent sources at
    /// `t_new`. Allocates nothing.
    fn load(&mut self, t_new: f64, c: &Coefficients) {
        self.load_sources(t_new);
        let a = self.assembly;
        let s = &self.state;
        for k in 0..self.admittance.len() {
            let farads = a.capacitors.farads[k];
            self.admittance[k] = c.a0 * farads;
            self.capacitor_source[k] = c.a1 * farads * s.capacitor_voltage[k]
                + c.a2 * farads * s.capacitor_voltage_prev[k]
                - c.kappa * s.capacitor_current[k];
        }
        for k in 0..self.inductor_impedance.len() {
            let henries = a.inductors.henries[k];
            let branch = a.inductors.slots[k].branch.rhs as usize;
            self.inductor_impedance[k] = c.a0 * henries;
            self.inductor_history[k] = c.a1 * henries * s.x[branch]
                + c.a2 * henries * s.x_prev[branch]
                - c.kappa * difference(&s.x, a.inductors.nodes[k]);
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
        stamp::admittances(&a.capacitors.slots, &self.admittance, m);
        stamp::currents(&a.capacitors.current, &self.capacitor_source, m);
        stamp::inductors(
            &a.inductors.slots,
            &self.inductor_impedance,
            &self.inductor_history,
            m,
        );
        stamp::couplings(&a.couplings.slots, &self.coupling_impedance, m);
        for (j, &(row_a, row_b)) in a.couplings.branches.iter().enumerate() {
            let mutual = a.couplings.mutual_henries[j];
            let (i_a, i_b) = (s.x[row_a as usize], s.x[row_b as usize]);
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

    /// Factors the stamped system and solves it into `solved`.
    fn solve(&mut self, time: f64) -> Result<(), TranError> {
        solve::<S>(
            &self.symbolic,
            &mut self.numeric,
            self.matrix.values(),
            self.matrix.rhs_values(),
            &mut self.solved,
            time,
        )
    }
}

/// Reuse the sparse factors while their pivots remain acceptable. Check
/// the stamped data before factorization so a NaN cannot look singular.
fn solve<S: SparseLu<Value = f64>>(
    symbolic: &S::Symbolic,
    numeric: &mut Option<S::Numeric>,
    values: &[f64],
    rhs: &[f64],
    out: &mut [f64],
    time: f64,
) -> Result<(), TranError> {
    if out.is_empty() {
        return Ok(());
    }
    if !values.iter().chain(rhs).all(|v| v.is_finite()) {
        return Err(TranError::NotFinite { time });
    }
    let failed = |error| match error {
        FactorizeError::OutOfMemory => TranError::OutOfMemory,
        _ => TranError::Singular { time },
    };
    let factors = match numeric {
        Some(factors) => {
            if S::refactor(symbolic, factors, values).is_err() || S::needs_new_pivots(factors) {
                if let Err(error) = S::repivot(symbolic, factors, values) {
                    *numeric = None;
                    return Err(failed(error));
                }
            }
            factors
        }
        empty => empty.insert(S::factor(symbolic, values).map_err(failed)?),
    };
    S::solve(factors, rhs, out);
    if !out.iter().all(|v| v.is_finite()) {
        return Err(TranError::NotFinite { time });
    }
    Ok(())
}

/// The sets of nodes joined by branches that define a voltage at DC:
/// voltage sources, inductors and the outputs of controlled voltage
/// sources. The last element stands for ground.
fn voltage_ties(a: &Assembly) -> Vec<usize> {
    let ground = a.node_count();
    let mut ties: Vec<usize> = (0..=ground).collect();
    let branches = (a.voltage_sources.slots.iter())
        .chain(a.inductors.slots.iter().map(|slots| &slots.branch))
        .chain(a.vcvss.slots.iter().map(|slots| &slots.branch))
        .chain(a.ccvss.slots.iter().map(|slots| &slots.branch));
    for branch in branches {
        // The KCL rows that hold the branch current are those of its ends.
        let end = |slot: u32| {
            if slot == NO_SLOT {
                ground
            } else {
                a.pattern().row_of_slot(slot) as usize
            }
        };
        join(&mut ties, end(branch.pb), end(branch.mb));
    }
    ties
}

/// The root of the set that holds `k`.
fn root(ties: &[usize], mut k: usize) -> usize {
    while ties[k] != k {
        k = ties[k];
    }
    k
}

/// Joins the sets of `a` and `b`.
fn join(ties: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(ties, a), root(ties, b));
    ties[a] = b;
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
