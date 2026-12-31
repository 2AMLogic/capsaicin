//! The device path of a block that carries a charge: the current of every
//! terminal over a prescribed voltage waveform, from the resistive part of
//! the block, its charge and the history of the accepted points.
//!
//! A [`Block`] evaluates nothing but its arguments
//! ([`newton`](crate::newton)), so the history lives here, one
//! [`ChargeHistory`] per block and run, and a trial point evaluates
//! through `&self`: [`ChargeHistory::linearize`] reads the accepted
//! history and writes a [`Trial`], and only [`ChargeHistory::accept`]
//! advances the history. A step the caller rejects, and every iteration of
//! a Newton loop at one time point, therefore leaves the accepted history
//! as it was. The circuit path of a transient (`super::blocks`) gives
//! each placed block one history and drives it the same way.
//!
//! The rule is a [`Rule`]: backward Euler, the trapezoidal rule or Gear-2,
//! the three rows of the companion equations in
//! [`docs/transient.md`](https://github.com/2AMLogic/capsaicin/blob/main/docs/transient.md),
//! "Companion equations", whose coefficients the linear analysis of this
//! module shares. For the charge `q` of a terminal and its derivative
//! `d = dq/dt`, a step `h` after the accepted step `h1` gives
//!
//! ```text
//! d_(n+1) = a0 q_(n+1) + a1 q_n + a2 q_(n-1) - kappa d_n
//! ```
//!
//! evaluated as `a0 (q_(n+1) - q_n) - a2 (q_n - q_(n-1)) - kappa d_n`,
//! the same sum since `a1 = -(a0 + a2)`: a constant charge then gives
//! exactly zero, whatever its size.
//!
//! | Rule | `h a0` | `h a1` | `h a2` | `kappa` |
//! |---|---:|---:|---:|---:|
//! | Backward Euler | 1 | −1 | 0 | 0 |
//! | Trapezoidal | 2 | −2 | 0 | 1 |
//! | Gear-2 | `(1 + 2r)/(1 + r)` | `-(1 + r)` | `r²/(1 + r)`, `r = h/h1` | 0 |
//!
//! The current of the terminal is then its resistive current plus `d`, and
//! its conductance `dI/dV` the resistive conductance plus `a0 dQ/dV`.
//!
//! ```
//! use capsaicin::newton::{Block, Linearized};
//! use capsaicin::transient::{ChargeHistory, Rule, Trial};
//!
//! struct Capacitor(f64);
//!
//! impl Block for Capacitor {
//!     fn terminals(&self) -> usize {
//!         2
//!     }
//!     fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
//!         out.clear();
//!     }
//!     fn has_charge(&self) -> bool {
//!         true
//!     }
//!     fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {
//!         for lane in 0..out.lanes() {
//!             let voltage = v[lane] - v[out.lanes() + lane];
//!             out.set_charge(0, lane, self.0 * voltage);
//!             out.set_charge(1, lane, -self.0 * voltage);
//!             out.set_capacitance(0, 0, lane, self.0);
//!             out.set_capacitance(0, 1, lane, -self.0);
//!             out.set_capacitance(1, 0, lane, -self.0);
//!             out.set_capacitance(1, 1, lane, self.0);
//!         }
//!     }
//! }
//!
//! let block = Capacitor(1e-12);
//! let mut history = ChargeHistory::new(2, 1, Rule::Trapezoidal);
//! let mut trial = Trial::new(2, 1);
//! // A ramp of 1 V/ns: the current is C dv/dt, 1 mA into terminal 0.
//! for k in 0..=5 {
//!     let time = k as f64 * 1e-9;
//!     history.linearize(&block, time, &[time * 1e9, 0.0], 0.0, &mut trial);
//!     let expected = if k == 0 { 0.0 } else { 1e-3 };
//!     assert!((trial.derivative(0, 0) - expected).abs() < 1e-17);
//!     assert!((trial.linearized().current(0, 0) - expected).abs() < 1e-17);
//!     if k == 1 {
//!         // The first step uses backward Euler: C / (1 ns) = 1 mS.
//!         assert!((trial.conductance(0, 0, 0) - 1e-3).abs() < 1e-17);
//!         assert!((trial.conductance(0, 1, 0) + 1e-3).abs() < 1e-17);
//!         assert!((trial.conductance(1, 0, 0) + 1e-3).abs() < 1e-17);
//!         assert!((trial.conductance(1, 1, 0) - 1e-3).abs() < 1e-17);
//!     }
//!     history.accept(&trial);
//! }
//! assert_eq!(history.accepted_time(), Some(5e-9));
//! ```

use std::num::NonZeroU64;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::newton::{Block, Charges, Linearized};
use crate::transient::companion;

use super::Method;

/// The integration rule of a [`ChargeHistory`]: which companion equation
/// turns the charge into a current.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Backward Euler, of order one, at every step.
    BackwardEuler,
    /// The trapezoidal rule at order two.
    Trapezoidal,
    /// The second-order backward differentiation formula at order two.
    Gear2,
}

impl Rule {
    /// The method whose order-two coefficients the rule uses, in the
    /// form the linear analysis takes them. Backward Euler never reaches
    /// order two, so its entry is never read.
    fn method(self) -> Method {
        match self {
            Rule::BackwardEuler | Rule::Trapezoidal => Method::Trapezoidal,
            Rule::Gear2 => Method::Gear2,
        }
    }

    fn second_order(self) -> bool {
        self != Rule::BackwardEuler
    }
}

/// Identifies an accepted snapshot, including the empty history. Clones
/// share this ID until they accept or restart independently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HistoryStateId(NonZeroU64);

impl HistoryStateId {
    fn fresh() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        // The counter only provides uniqueness. It need not synchronize
        // access to the history itself.
        let id = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("exhausted charge history state identifiers");
        Self(NonZeroU64::new(id).unwrap())
    }
}

/// One time point of a block, as [`ChargeHistory::linearize`] writes it:
/// the linearised device, the charge and the time derivative of the charge.
///
/// A caller lends the same buffers to every trial. A block with additional
/// transient states sizes its scratch space on first use.
#[derive(Debug, Clone)]
pub struct Trial {
    time: f64,
    /// Additional device states at this trial, in `[field][lane]` order.
    device_state: Vec<f64>,
    /// The accepted snapshot used by a completed linearization.
    state: Option<HistoryStateId>,
    /// The device at the trial point: the resistive currents and
    /// conductances of [`Block::evaluate`], with the companion of the
    /// charge added, `d = a0 q + a1 q_n + a2 q_(n-1) - kappa d_n` to every
    /// current and `a0 dQ_i/dV_j` to every conductance. What a Newton
    /// iteration stamps.
    linearized: Linearized,
    /// The charge into each terminal and the capacitances at the trial
    /// point, as [`Block::evaluate_charge`] writes them.
    charges: Charges,
    /// `dq/dt` of each terminal, `[terminal][lane]`: the current that the
    /// charge contributes, apart from the resistive part.
    derivative: Vec<f64>,
}

impl PartialEq for Trial {
    fn eq(&self, other: &Self) -> bool {
        // Compare the computed results and their readiness. Acceptance
        // checks the source snapshot separately.
        self.time == other.time
            && self.state.is_some() == other.state.is_some()
            && self.device_state == other.device_state
            && self.linearized == other.linearized
            && self.charges == other.charges
            && self.derivative == other.derivative
    }
}

impl Trial {
    /// A zeroed trial for a block of `terminals` terminals and `lanes`
    /// instances.
    pub fn new(terminals: usize, lanes: usize) -> Self {
        Self {
            time: 0.0,
            state: None,
            device_state: Vec::new(),
            linearized: Linearized::new(terminals, lanes),
            charges: Charges::new(terminals, lanes),
            derivative: vec![0.0; terminals * lanes],
        }
    }

    /// The time of the last completed linearization, or zero before the
    /// first.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The additional device states at this trial.
    pub(super) fn device_state(&self) -> &[f64] {
        &self.device_state
    }

    /// The device currents and conductances, including the charge companion.
    pub fn linearized(&self) -> &Linearized {
        &self.linearized
    }

    /// The terminal charges and capacitances from the same evaluation as
    /// [`Self::derivative`]. Re-evaluate the whole trial to change them.
    ///
    /// ```compile_fail
    /// use capsaicin::transient::Trial;
    /// let mut trial = Trial::new(2, 1);
    /// trial.charges().set_charge(0, 0, 2.0);
    /// ```
    pub fn charges(&self) -> &Charges {
        &self.charges
    }

    /// The number of terminals.
    pub fn terminals(&self) -> usize {
        self.linearized.terminals()
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.linearized.lanes()
    }

    /// The current into `terminal` of instance `lane`: the resistive part
    /// and the companion of the charge.
    pub fn current(&self, terminal: usize, lane: usize) -> f64 {
        self.linearized.current(terminal, lane)
    }

    /// The conductance `dI_i/dV_j` of instance `lane`: the resistive part
    /// and `a0 dQ_i/dV_j`.
    pub fn conductance(&self, into: usize, with_respect_to: usize, lane: usize) -> f64 {
        self.linearized.conductance(into, with_respect_to, lane)
    }

    /// `dq/dt` of `terminal`, the current the charge contributes to it, of
    /// instance `lane`.
    pub fn derivative(&self, terminal: usize, lane: usize) -> f64 {
        self.derivative[terminal * self.lanes() + lane]
    }

    /// `true` after a completed linearization when every current,
    /// conductance, charge, capacitance, `dq/dt` and device state of instance `lane`
    /// is finite.
    pub fn is_finite(&self, lane: usize) -> bool {
        self.history_is_finite(lane)
            && self.linearized.is_finite(lane)
            && self.derivative[lane..]
                .iter()
                .step_by(self.lanes())
                .all(|value| value.is_finite())
    }

    /// As [`Self::is_finite`], for what an initial history takes from the
    /// trial: the charges, capacitances and device states of instance `lane`.
    pub(super) fn history_is_finite(&self, lane: usize) -> bool {
        self.state.is_some()
            && self
                .device_state
                .chunks_exact(self.lanes())
                .all(|field| field[lane].is_finite())
            && self.charges.is_finite(lane)
    }
}

/// The accepted history of the charge of one block, and the rule that
/// turns the charge at a trial point into a current.
///
/// One history belongs to one block and one run. It holds the last two
/// accepted points of every lane, the charge at each and `dq/dt` at the
/// last, and the rule. Only [`accept`](Self::accept) advances these points.
///
/// - **The initial history.** The first point given to the history, at
///   time zero or wherever the run starts, is an operating point: `dq/dt`
///   is zero there, whatever the charge is (LRM 4.5.3), and its linearized
///   device is the resistive part alone.
/// - **The order.** As in the linear analysis, the rule takes two backward
///   Euler steps before it uses order two: from the initial point, and
///   again after every [`restart`](Self::restart). Backward Euler itself
///   stays at order one.
/// - **Stale trials.** A trial holds only for the accepted snapshot used to
///   compute it. A clone shares that snapshot until it accepts or restarts.
///   Independent runs and diverged clones have distinct snapshots.
/// - **What advances the history.** Only an accepted trial: every trial
///   evaluation reads the history through a shared reference, however many
///   there are at one time point and whatever their times.
#[derive(Debug)]
pub struct ChargeHistory {
    terminals: usize,
    lanes: usize,
    rule: Rule,
    state: HistoryStateId,
    /// Additional state of the device at the last accepted time.
    device_state: Vec<f64>,
    /// The additional states at the accepted point before that one.
    device_state_before: Vec<f64>,
    /// The accepted steps since the initial point or the last restart.
    steps: usize,
    /// The time of the last accepted point and of the one before it.
    time: [Option<f64>; 2],
    /// The charge at the last accepted point, then at the one before it,
    /// each `[terminal][lane]`.
    charge: Vec<f64>,
    /// `dq/dt` at the last accepted point, `[terminal][lane]`.
    derivative: Vec<f64>,
    /// Which time integrals were held at the last accepted point,
    /// `[terminal][lane]`.
    held: Vec<bool>,
}

impl Clone for ChargeHistory {
    fn clone(&self) -> Self {
        Self {
            terminals: self.terminals,
            lanes: self.lanes,
            rule: self.rule,
            state: self.state,
            device_state: self.device_state.clone(),
            device_state_before: self.device_state_before.clone(),
            steps: self.steps,
            time: self.time,
            charge: self.charge.clone(),
            derivative: self.derivative.clone(),
            held: self.held.clone(),
        }
    }

    /// Keeps the buffers: the circuit path of a transient copies a history
    /// at every first-step check, and a step allocates nothing.
    fn clone_from(&mut self, source: &Self) {
        self.terminals = source.terminals;
        self.lanes = source.lanes;
        self.rule = source.rule;
        self.state = source.state;
        self.device_state.clone_from(&source.device_state);
        self.device_state_before
            .clone_from(&source.device_state_before);
        self.steps = source.steps;
        self.time = source.time;
        self.charge.clone_from(&source.charge);
        self.derivative.clone_from(&source.derivative);
        self.held.clone_from(&source.held);
    }
}

impl PartialEq for ChargeHistory {
    fn eq(&self, other: &Self) -> bool {
        // Equality describes the integration data. The snapshot ID only
        // governs which trials each history can accept.
        self.terminals == other.terminals
            && self.lanes == other.lanes
            && self.rule == other.rule
            && self.steps == other.steps
            && self.time == other.time
            && self.device_state == other.device_state
            && self.device_state_before == other.device_state_before
            && self.charge == other.charge
            && self.derivative == other.derivative
            && self.held == other.held
    }
}

/// Which device equations to use when forming a charge companion.
pub(super) enum Companion {
    OperatingPoint,
    /// Backward Euler from zero bias for physical charges and fluxes. Time
    /// integrals keep their DC constraints until physical time advances.
    Startup(f64),
    Step([f64; 4]),
}

impl ChargeHistory {
    /// An empty history for the first `lanes` instances of a block with
    /// `terminals` terminals, integrating by `rule`.
    pub fn new(terminals: usize, lanes: usize, rule: Rule) -> Self {
        let points = terminals * lanes;
        Self {
            terminals,
            lanes,
            rule,
            state: HistoryStateId::fresh(),
            device_state: Vec::new(),
            device_state_before: Vec::new(),
            steps: 0,
            time: [None, None],
            charge: vec![0.0; 2 * points],
            derivative: vec![0.0; points],
            held: vec![false; points],
        }
    }

    /// Size the circuit's history and trial together at placement, before
    /// cloning either for step halving and zero-time redistribution.
    pub(super) fn for_block(block: &dyn Block, lanes: usize, rule: Rule) -> (Self, Trial) {
        let mut trial = Trial::new(block.terminals(), lanes);
        trial
            .device_state
            .resize(block.transient_states() * lanes, 0.0);
        let mut history = Self::new(block.terminals(), lanes, rule);
        history.device_state.clone_from(&trial.device_state);
        history.device_state_before.clone_from(&trial.device_state);
        (history, trial)
    }

    /// The rule the history integrates by.
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// The order of the next step: one until two steps are accepted since
    /// the initial point or the last restart, and always under backward
    /// Euler; else two.
    pub fn order(&self) -> usize {
        if self.rule.second_order() && self.steps >= 2 {
            2
        } else {
            1
        }
    }

    /// The number of terminals.
    pub fn terminals(&self) -> usize {
        self.terminals
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.lanes
    }

    /// The additional device states at the last accepted point.
    pub(super) fn device_state(&self) -> &[f64] {
        &self.device_state
    }

    /// The additional device states at the accepted point before the last.
    pub(super) fn device_state_before(&self) -> &[f64] {
        &self.device_state_before
    }

    /// The time of the last accepted point, `None` before the first.
    pub fn accepted_time(&self) -> Option<f64> {
        self.time[0]
    }

    /// The accepted steps since the initial point or the last restart. The
    /// initial point itself is not a step.
    pub fn accepted_steps(&self) -> usize {
        self.steps
    }

    /// The charge into `terminal` of instance `lane` at the last accepted
    /// point, `None` before the first.
    pub fn accepted_charge(&self, terminal: usize, lane: usize) -> Option<f64> {
        self.time[0]?;
        Some(self.charge[terminal * self.lanes + lane])
    }

    /// `dq/dt` of `terminal` of instance `lane` at the last accepted
    /// point, `None` before the first.
    pub fn accepted_derivative(&self, terminal: usize, lane: usize) -> Option<f64> {
        self.time[0]?;
        Some(self.derivative[terminal * self.lanes + lane])
    }

    /// The linearised device of `block` at `time` at the terminal voltages
    /// `v`, in the `[terminal][lane]` layout, written to `trial`. The
    /// history's lane count sets the stride of `v` and the size of the
    /// trial. A generated block with additional bound instances evaluates
    /// only the first `self.lanes()` instances.
    ///
    /// The block's resistive part is evaluated with `gmin`, as
    /// [`Block::evaluate`] takes it, and its charge by
    /// [`Block::evaluate_charge`]. The charge becomes a current by the
    /// rule, from the charges and `dq/dt` of the accepted points alone:
    /// the history is read, never written, so the trials of one time
    /// point, accepted or rejected, see the same history.
    ///
    /// # Panics
    ///
    /// Panics if the terminal counts differ, the trial's lane count differs
    /// from the history's, or `v` has a length other than `terminals * lanes`.
    /// A generated block panics if it has fewer bound instances than requested.
    /// The time and the step must be finite, and the time must advance past
    /// the last accepted point. Any panic invalidates the trial, including
    /// a panic in a block evaluator.
    pub fn linearize(&self, block: &dyn Block, time: f64, v: &[f64], gmin: f64, trial: &mut Trial) {
        trial.state = None;
        assert!(
            time.is_finite(),
            "a trial at {time} is not at a finite time"
        );
        let coefficients = self.time[0].map_or(Companion::OperatingPoint, |last| {
            assert!(
                time > last,
                "a trial at {time} does not advance past the accepted time {last}"
            );
            let h = time - last;
            assert!(
                h.is_finite(),
                "the step from {last} to {time} is not finite"
            );
            // The previous step, which only Gear-2 at order two reads.
            let h1 = self.time[1].map_or(0.0, |before| last - before);
            Companion::Step(companion(self.rule.method(), self.order(), h, h1))
        });
        self.linearize_with_companion(block, time, v, gmin, coefficients, trial);
    }

    /// The circuit supplies its own companion, including for the
    /// artificial steps at a jump that share one physical timestamp.
    pub(super) fn linearize_with_companion(
        &self,
        block: &dyn Block,
        time: f64,
        v: &[f64],
        gmin: f64,
        coefficients: Companion,
        trial: &mut Trial,
    ) {
        trial.state = None;
        self.check(block, trial);
        assert_eq!(
            v.len(),
            self.terminals * self.lanes,
            "{lanes} instances of {terminals} terminals read {points} voltages, {given} given",
            lanes = self.lanes,
            terminals = self.terminals,
            points = self.terminals * self.lanes,
            given = v.len()
        );
        // A block writes every entry; clearing first keeps a block that
        // leaves some alone from carrying the last trial's values over.
        trial.linearized.clear();
        trial.charges.clear();
        if matches!(coefficients, Companion::Step(_)) {
            block.evaluate_dynamic(v, gmin, &mut trial.linearized);
        } else {
            block.evaluate(v, gmin, &mut trial.linearized);
        }
        trial
            .device_state
            .resize(self.lanes * block.transient_states(), 0.0);
        if !trial.device_state.is_empty() {
            // A startup companion solves for the steady state. Its zero-bias
            // history is provisional and must not hold the device there.
            let previous = match coefficients {
                Companion::Step(_) => {
                    self.time[0].map(|last| (time - last, self.device_state.as_slice()))
                }
                Companion::OperatingPoint | Companion::Startup(_) => None,
            };
            block.update_transient(v, previous, &mut trial.device_state, &mut trial.linearized);
        }
        block.evaluate_charge(v, &mut trial.charges);
        // An evaluator can replace an output buffer. Check its shape before
        // indexing it or publishing a completed trial, even at the initial point.
        self.check_trial(trial);
        match coefficients {
            Companion::OperatingPoint => trial.derivative.fill(0.0),
            Companion::Startup(a0) => self.add_companion(trial, [a0, 0.0, 0.0, 0.0], false),
            Companion::Step(coefficients) => self.add_companion(trial, coefficients, true),
        }
        trial.time = time;
        trial.state = Some(self.state);
    }

    fn add_companion(
        &self,
        trial: &mut Trial,
        [a0, _, a2, kappa]: [f64; 4],
        integrate_states: bool,
    ) {
        // a1 is -(a0 + a2), which the differences below use.
        let lanes = self.lanes;
        for terminal in 0..self.terminals {
            for lane in 0..lanes {
                let index = terminal * lanes + lane;
                if trial
                    .charges
                    .integral(terminal, lane)
                    .is_some_and(|state| state.held || !integrate_states)
                {
                    trial.derivative[index] = 0.0;
                    continue;
                }
                let charge = trial.charges.charge(terminal, lane);
                let last_charge = self.charge[index];
                // A zero weight must not propagate a non-finite value from
                // an earlier point outside this rule's history.
                let mut derivative = a0 * (charge - last_charge);
                if a2 != 0.0 {
                    let older_charge = self.charge[lanes * self.terminals + index];
                    derivative -= a2 * (last_charge - older_charge);
                }
                if kappa != 0.0 {
                    derivative -= kappa * self.derivative[index];
                }
                trial.derivative[index] = derivative;
                trial.linearized.set_current(
                    terminal,
                    lane,
                    trial.linearized.current(terminal, lane) + derivative,
                );
                for other in 0..self.terminals {
                    let capacitance = trial.charges.capacitance(terminal, other, lane);
                    trial.linearized.set_conductance(
                        terminal,
                        other,
                        lane,
                        trial.linearized.conductance(terminal, other, lane) + a0 * capacitance,
                    );
                }
            }
        }
    }

    /// Makes `trial` the last accepted point: its charge and `dq/dt` become
    /// the history the next step reads, and the one before them moves to
    /// the older slot.
    ///
    /// # Panics
    ///
    /// When any trial buffer has dimensions inconsistent with the history,
    /// or the trial was not successfully computed by
    /// [`linearize`](Self::linearize) from the current accepted snapshot.
    pub fn accept(&mut self, trial: &Trial) {
        self.check_trial(trial);
        assert!(
            trial.state == Some(self.state),
            "the trial must be linearized successfully from the current charge history"
        );
        let switched = self.switches(trial);
        for terminal in 0..self.terminals {
            for lane in 0..self.lanes {
                self.held[terminal * self.lanes + lane] = is_held(&trial.charges, terminal, lane);
            }
        }
        let state = HistoryStateId::fresh();
        let points = self.terminals * self.lanes;
        self.charge.copy_within(0..points, points);
        for terminal in 0..self.terminals {
            for lane in 0..self.lanes {
                let index = terminal * self.lanes + lane;
                self.charge[index] = trial.charges.charge(terminal, lane);
            }
        }
        self.derivative.copy_from_slice(&trial.derivative);
        self.device_state_before.clone_from(&self.device_state);
        self.device_state.clone_from(&trial.device_state);
        self.time = [Some(trial.time), self.time[0]];
        // The first point is the initial point, not a step.
        // A reset that engaged or released since the point before leaves no
        // smooth history behind it.
        self.steps = if self.time[1].is_some() && !switched {
            self.steps + 1
        } else {
            0
        };
        self.state = state;
    }

    /// Whether a time integral is held at `trial` and was not at the last
    /// accepted point, or the reverse.
    pub(super) fn switches(&self, trial: &Trial) -> bool {
        self.time[0].is_some()
            && (0..self.terminals).any(|terminal| {
                (0..self.lanes).any(|lane| {
                    self.held[terminal * self.lanes + lane]
                        != is_held(&trial.charges, terminal, lane)
                })
            })
    }

    /// Whether the time integral `terminal` of instance `lane` was held at
    /// the last accepted point and is not at `trial`.
    pub(super) fn releases(&self, trial: &Trial, terminal: usize, lane: usize) -> bool {
        self.time[0].is_some()
            && self.held[terminal * self.lanes + lane]
            && !is_held(&trial.charges, terminal, lane)
    }

    /// Restarts the rule at order one, with backward Euler, from the last
    /// accepted point: the next two steps take backward Euler before the
    /// rule returns to order two. Call it at a breakpoint, the corner of a
    /// waveform, where the derivative of the charge jumps and the history
    /// of the other side of the corner would mislead the rule. Before the
    /// first accepted point it changes nothing.
    pub fn restart(&mut self) {
        if self.time[0].is_some() {
            self.state = HistoryStateId::fresh();
        }
        self.steps = 0;
    }

    fn check(&self, block: &dyn Block, trial: &Trial) {
        assert_eq!(
            block.terminals(),
            self.terminals,
            "the block has {} terminals, the history {}",
            block.terminals(),
            self.terminals
        );
        self.check_trial(trial);
    }

    fn check_trial(&self, trial: &Trial) {
        assert_eq!(
            trial.terminals(),
            self.terminals,
            "the trial has {} terminals, the history {}",
            trial.terminals(),
            self.terminals
        );
        assert_eq!(
            trial.lanes(),
            self.lanes,
            "the trial has {} instances, the history {}",
            trial.lanes(),
            self.lanes
        );
        assert_eq!(
            (trial.charges.terminals(), trial.charges.lanes()),
            (self.terminals, self.lanes),
            "the trial charge dimensions must match the history"
        );
        assert_eq!(
            trial.derivative.len(),
            self.derivative.len(),
            "the trial derivative length must match the history"
        );
    }
}

fn is_held(charges: &Charges, terminal: usize, lane: usize) -> bool {
    charges
        .integral(terminal, lane)
        .is_some_and(|state| state.held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_trial_buffers_are_rejected_before_any_history_write() {
        let mut history = ChargeHistory::new(2, 1, Rule::BackwardEuler);
        let mut trial = Trial::new(2, 1);
        trial.state = Some(history.state);
        trial.charges.set_charge(0, 0, 2.0);
        history.accept(&trial);
        let before = history.clone();

        trial.state = Some(history.state);
        trial.time = 1.0;
        trial.charges.set_charge(0, 0, 3.0);
        let mut wrong_terminals = trial.clone();
        wrong_terminals.charges = Charges::new(1, 1);
        wrong_terminals.charges.set_charge(0, 0, 3.0);
        let mut wrong_lanes = trial.clone();
        wrong_lanes.charges = Charges::new(2, 2);
        let mut short_derivative = trial.clone();
        short_derivative.derivative.pop();
        for malformed in [wrong_terminals, wrong_lanes, short_derivative] {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                history.accept(&malformed);
            }));
            assert!(result.is_err());
            assert_eq!(history, before);
        }
        history.accept(&trial);
        assert_eq!(history.accepted_charge(0, 0), Some(3.0));
    }
}
