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
//! in `docs/transient.md`.

pub mod waveform;

use std::fmt;
use std::mem::swap;

use crate::mna::{stamp, Assembly, Matrix, NO_SLOT};
use crate::solver::left_looking::LeftLooking;
use crate::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};

pub use waveform::Waveform;

/// Growth of the step per accepted step, at most.
const GROWTH: f64 = 2.0;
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
    /// Whether the next step is taken at order one, after a rejection.
    after_rejection: bool,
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
    /// The time of every point: zero, then one per accepted step.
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
    /// A stop time a caller asked the step to be cut to.
    cut: Option<f64>,
    state: Integration,
    capacitor_nodes: Vec<(u32, u32)>,
    inductor_nodes: Vec<(u32, u32)>,
    admittance: Vec<f64>,
    capacitor_source: Vec<f64>,
    capacitor_trial: Vec<f64>,
    inductor_impedance: Vec<f64>,
    inductor_history: Vec<f64>,
    coupling_impedance: Vec<f64>,
    voltage_values: Vec<f64>,
    current_values: Vec<f64>,
    predicted: Vec<f64>,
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
        let symbolic = S::analyze(&pattern).map_err(|error: AnalyzeError| TranError::Structure {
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
            cut: None,
            state: Integration {
                time: 0.0,
                time_prev: 0.0,
                time_prev2: 0.0,
                step: 0.0,
                depth: 0,
                after_rejection: false,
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
            capacitor_nodes: assembly.capacitors.current.iter().map(|s| (s.p, s.m)).collect(),
            inductor_nodes: assembly.inductors.nodes.clone(),
            admittance: vec![0.0; capacitors],
            capacitor_source: vec![0.0; capacitors],
            capacitor_trial: vec![0.0; capacitors],
            inductor_impedance: vec![0.0; inductors],
            inductor_history: vec![0.0; inductors],
            coupling_impedance: vec![0.0; assembly.couplings.len()],
            voltage_values: vec![0.0; assembly.voltage_sources.len()],
            current_values: vec![0.0; assembly.current_sources.len()],
            predicted: vec![0.0; n],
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
            self.cut = Some(time);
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

    /// Runs to the final time from wherever the run stands.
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
        if self.tran.uic {
            for &(unknown, value) in nodes {
                self.state.x[unknown as usize] = value;
            }
            for k in 0..self.inductor_nodes.len() {
                let branch = self.assembly.inductors.slots[k].branch.rhs;
                self.state.x[branch as usize] = inductor_initial[k];
            }
            for k in 0..self.capacitor_nodes.len() {
                self.state.capacitor_voltage[k] = capacitor_initial[k]
                    .unwrap_or_else(|| node_difference(nodes, self.capacitor_nodes[k]));
            }
            return Ok(());
        }
        self.load_sources(0.0);
        let a = self.assembly;
        let m = &mut self.matrix;
        m.clear();
        a.resistors.stamp_dc(m);
        a.capacitors.stamp_dc(m);
        a.inductors.stamp_dc(m);
        a.vcvss.stamp(m);
        a.vccss.stamp(m);
        a.ccvss.stamp(m);
        a.cccss.stamp(m);
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        stamp::currents(&a.current_sources.slots, &self.current_values, m);
        self.solve(0.0)?;
        if !nodes.is_empty() {
            self.force(nodes)?;
        }
        swap(&mut self.state.x, &mut self.solved);
        for k in 0..self.capacitor_nodes.len() {
            self.state.capacitor_voltage[k] = difference(&self.state.x, self.capacitor_nodes[k]);
        }
        Ok(())
    }

    /// Forces the `.ic` nodes of the operating point: holds them at their
    /// values with currents injected there, the rest of the solution
    /// following the circuit, as the oracle does.
    fn force(&mut self, nodes: &[(u32, f64)]) -> Result<(), TranError> {
        let n = self.solved.len();
        let numeric = self
            .numeric
            .as_mut()
            .expect("the operating point is factored");
        let mut unit = vec![0.0; n];
        let mut columns = Vec::with_capacity(nodes.len());
        for &(unknown, _) in nodes {
            unit.fill(0.0);
            unit[unknown as usize] = 1.0;
            let mut column = vec![0.0; n];
            S::solve(numeric, &unit, &mut column);
            columns.push(column);
        }
        let count = nodes.len();
        let mut small = vec![0.0; count * count];
        let mut rhs = vec![0.0; count];
        for (i, &(unknown, value)) in nodes.iter().enumerate() {
            for j in 0..count {
                small[i * count + j] = columns[j][unknown as usize];
            }
            rhs[i] = value - self.solved[unknown as usize];
        }
        for k in 0..count {
            let magnitude = |row: usize| small[row * count + k].abs();
            let pivot = (k..count).max_by(|&a, &b| magnitude(a).total_cmp(&magnitude(b)));
            let pivot = pivot.expect("k is a candidate");
            if !magnitude(pivot).is_finite() || magnitude(pivot) == 0.0 {
                return Err(TranError::Singular { time: 0.0 });
            }
            for j in 0..count {
                small.swap(k * count + j, pivot * count + j);
            }
            rhs.swap(k, pivot);
            for i in k + 1..count {
                let factor = small[i * count + k] / small[k * count + k];
                for j in k..count {
                    small[i * count + j] -= factor * small[k * count + j];
                }
                rhs[i] -= factor * rhs[k];
            }
        }
        for i in (0..count).rev() {
            for j in i + 1..count {
                rhs[i] -= small[i * count + j] * rhs[j];
            }
            rhs[i] /= small[i * count + i];
        }
        if !rhs.iter().all(|value| value.is_finite()) {
            return Err(TranError::NotFinite { time: 0.0 });
        }
        for (x, value) in self.solved.iter_mut().enumerate() {
            let mut sum = 0.0;
            for (j, column) in columns.iter().enumerate() {
                sum += rhs[j] * column[x];
            }
            *value += sum;
        }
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
        if let Some(cut) = self.cut {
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
        let h = proposal.min(distance);
        let landed = h >= distance;
        let t_new = if landed { stop } else { t + h };
        if !(t_new > t) {
            return Err(TranError::StepTooSmall {
                time: t,
                step: h,
                worst: self.worst_name(None),
            });
        }
        let order = if self.state.depth >= 2 && !self.state.after_rejection {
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
        let predicted = self.state.depth >= 1;
        if predicted {
            self.predict(order, t_new);
        }
        self.load(t_new, &coefficients);
        self.solve(t_new)?;
        let mut ratio = GROWTH;
        if predicted {
            let (estimate, worst) = self.error(coefficients.error_factor);
            if !(estimate <= 1.0) {
                self.state.rejected += 1;
                self.state.rejections += 1;
                self.state.after_rejection = true;
                let cut = if estimate.is_finite() {
                    (1.0 / estimate).powf(1.0 / (order + 1) as f64)
                } else {
                    0.0
                };
                self.state.step = (h * cut.clamp(SMALLEST_CUT, LARGEST_CUT)).min(proposal);
                if self.state.step <= FLOOR * t {
                    return Err(TranError::StepTooSmall {
                        time: t,
                        step: self.state.step,
                        worst: self.worst_name(worst),
                    });
                }
                if self.state.rejections >= REJECTION_LIMIT {
                    return Err(TranError::TooManyRejections {
                        time: t,
                        worst: self.worst_name(worst),
                    });
                }
                return Ok(false);
            }
            if estimate > 0.0 {
                ratio = (1.0 / estimate)
                    .powf(1.0 / (order + 1) as f64)
                    .min(GROWTH);
            }
        }
        self.commit(t_new, proposal, landed, breakpoint, ratio);
        Ok(true)
    }

    fn commit(&mut self, t_new: f64, proposal: f64, landed: bool, breakpoint: bool, ratio: f64) {
        for k in 0..self.capacitor_nodes.len() {
            let voltage = difference(&self.solved, self.capacitor_nodes[k]);
            self.capacitor_trial[k] = self.admittance[k] * voltage + self.capacitor_source[k];
        }
        let s = &mut self.state;
        let restart = landed && breakpoint;
        swap(&mut s.x_prev2, &mut s.x_prev);
        swap(&mut s.x_prev, &mut s.x);
        swap(&mut s.x, &mut self.solved);
        s.time_prev2 = s.time_prev;
        s.time_prev = s.time;
        s.time = t_new;
        s.depth = if restart { 0 } else { (s.depth + 1).min(2) };
        s.after_rejection = false;
        s.rejections = 0;
        s.accepted += 1;
        swap(&mut s.capacitor_voltage_prev, &mut s.capacitor_voltage);
        for k in 0..self.capacitor_nodes.len() {
            s.capacitor_voltage[k] = difference(&s.x, self.capacitor_nodes[k]);
        }
        swap(&mut s.capacitor_current, &mut self.capacitor_trial);
        if restart {
            s.restarts += 1;
        }
        s.step = if landed { proposal } else { proposal * ratio };
        if t_new >= self.tran.tstop {
            s.finished = true;
        }
        let (next, _) = self.next_stop();
        let restart_step = (proposal * RESTART_STEP).min((next - t_new) * FIRST_STEP);
        self.state.step = if restart {
            restart_step
        } else {
            self.state.step.min(self.max_step)
        };
        if landed && self.cut.is_some_and(|cut| cut == t_new) {
            self.cut = None;
        }
    }

    /// The polynomial of degree `order - 1` through the last accepted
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
        index.map_or_else(
            || "time".to_owned(),
            |i| self.assembly.unknown_name(i),
        )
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
                - c.kappa * difference(&s.x, self.inductor_nodes[k]);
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
            m.add_rhs(row_a, c.a1 * mutual * i_b + c.a2 * mutual * s.x_prev[row_b as usize]);
            m.add_rhs(row_b, c.a1 * mutual * i_a + c.a2 * mutual * s.x_prev[row_a as usize]);
        }
        a.vcvss.stamp(m);
        a.vccss.stamp(m);
        a.ccvss.stamp(m);
        a.cccss.stamp(m);
        stamp::voltage_sources(&a.voltage_sources.slots, &self.voltage_values, m);
        stamp::currents(&a.current_sources.slots, &self.current_values, m);
    }

    /// The value of every independent source at `t`: its waveform's, or
    /// its DC value when it has none.
    fn load_sources(&mut self, t: f64) {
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
        if self.solved.is_empty() {
            return Ok(());
        }
        let matrix = &self.matrix;
        let symbolic = &self.symbolic;
        let values = matrix.values();
        let reused = self.numeric.as_mut().is_some_and(|numeric| {
            S::refactor(symbolic, numeric, values).is_ok() && !S::needs_new_pivots(numeric)
        });
        if !reused {
            self.numeric = None;
        }
        let numeric = match &mut self.numeric {
            Some(numeric) => numeric,
            empty => empty.insert(
                S::factor(symbolic, values).map_err(|error| match error {
                    FactorizeError::Singular { .. } => TranError::Singular { time },
                    FactorizeError::OutOfMemory => TranError::OutOfMemory,
                    other => panic!("a factorization cannot fail otherwise: {other}"),
                })?,
            ),
        };
        S::solve(numeric, matrix.rhs_values(), &mut self.solved);
        if !self.solved.iter().all(|value| value.is_finite())
            || !values.iter().all(|value| value.is_finite())
            || !matrix.rhs_values().iter().all(|value| value.is_finite())
        {
            return Err(TranError::NotFinite { time });
        }
        Ok(())
    }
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

/// The difference of the `.ic` values of the nodes `(p, m)`, zero for a
/// node `.ic` does not list.
fn node_difference(nodes: &[(u32, f64)], (p, m): (u32, u32)) -> f64 {
    let read = |unknown: u32| {
        nodes
            .iter()
            .find(|&&(listed, _)| listed == unknown)
            .map_or(0.0, |&(_, value)| value)
    };
    read(p) - read(m)
}

#[cfg(test)]
mod tests;
