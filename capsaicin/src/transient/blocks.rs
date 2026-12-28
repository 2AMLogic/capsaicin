//! The circuit end of a nonlinear transient: the Newton iteration at a
//! trial time point, over the placed blocks of the circuit.
//!
//! A circuit with nonlinear instances runs the controller of a linear one
//! ([`super`]); what changes is the solve of a trial point. The linear
//! part is stamped with its companion models, and each block is linearised
//! at its expansion point through its [`ChargeHistory`]: the trial the
//! history writes holds the resistive current and conductance with the
//! companion of the charge added, which is what the step stamps. The
//! iteration is that of the operating point
//! ([`newton`](crate::newton)): gather, limit, evaluate, stamp, solve the
//! update `J dx = b - J x`, apply, and stop when every unknown and every
//! device current has settled. The system has the circuit's own pattern,
//! over the sparse solver the run already holds.
//!
//! Only a committed point advances the histories. Every trial of a time
//! point reads them through a shared reference: the iterations of the
//! Newton loop, a rejected retry of another length, and the first-step
//! check and the two passes across a jump all leave accepted history in
//! place. Intermediate points are staged in separate buffers.

use crate::mna::NO_SLOT;
use crate::newton::block::{gather, predict_currents, Placed};
use crate::newton::tolerance::within;
use crate::newton::{Options, Reason};
use crate::solver::{FactorizeError, SparseLu};
use std::mem::swap;

use super::charge::{ChargeHistory, Trial};
use super::{Coefficients, Rule, StepStart, TranError, TransientAnalysis};

/// The Newton iterations one trial point may take: the oracle's `itl4`,
/// its transient time-point iteration limit (ngspice-47 manual,
/// section 11.1.2). A point that needs more is a rejected trial.
pub(super) const TRIAL_ITERATIONS: usize = 10;

/// The options of the iteration at a trial point and at the initial
/// operating point: the card's tolerances, and the gmin, the iteration
/// limit and the stepping aids of the operating point's defaults.
pub(super) fn options(card: &super::Tran) -> Options {
    Options {
        reltol: card.reltol,
        abstol: card.abstol,
        vntol: card.vntol,
        ..Options::default()
    }
}

/// One block of the circuit over the instances it evaluates, with the
/// voltages the iteration limits and expands at, and the charge history
/// of the run.
pub(super) struct Group<'a> {
    pub placed: Placed<'a>,
    /// The solution's terminal voltages while they are limited, then the
    /// expansion point before the last one: `[terminal][instance]`.
    present: Vec<f64>,
    /// The expansion point of the last evaluation: `[terminal][instance]`.
    expansion: Vec<f64>,
    /// Currents the last linearisation predicts at the candidate solution.
    predicted: Vec<f64>,
    pub history: ChargeHistory,
    pub trial: Trial,
    /// The history at a midpoint or between the two passes across a jump.
    pub(super) staged_history: ChargeHistory,
    /// The complete endpoint trial while the two half steps are being solved.
    pub(super) whole_trial: Trial,
}

impl<'a> Group<'a> {
    pub(super) fn new(placed: Placed<'a>, rule: Rule) -> Self {
        let (terminals, lanes) = (placed.terminals, placed.lanes);
        let history = ChargeHistory::new(terminals, lanes, rule);
        let staged_history = history.clone();
        let trial = Trial::new(terminals, lanes);
        let whole_trial = trial.clone();
        let points = terminals * lanes;
        Self {
            placed,
            present: vec![0.0; points],
            expansion: vec![0.0; points],
            predicted: vec![0.0; points],
            history,
            trial,
            staged_history,
            whole_trial,
        }
    }

    /// Charge states in the circuit equations for the step-doubling check.
    /// Convert the voltage tolerance to coulombs with the largest terminal
    /// capacitance in the row. The integrated current tolerance supplies
    /// a floor even where the differential capacitance vanishes.
    pub(super) fn charge_states(
        &self,
        vntol: f64,
        current_floor: f64,
    ) -> impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)> + '_ {
        let whole = self.whole_trial.charges();
        let halves = self.trial.charges();
        (0..self.placed.lanes).flat_map(move |lane| {
            (0..self.placed.terminals).filter_map(move |row| {
                let node = self.placed.node(lane, row);
                if node == NO_SLOT {
                    return None;
                }
                let capacitance = (0..self.placed.terminals)
                    .map(|col| whole.capacitance(row, col, lane).abs())
                    .fold(0.0, f64::max);
                let old = self
                    .history
                    .accepted_charge(row, lane)
                    .expect("seeded charge");
                let q = whole.charge(row, lane);
                let q_half = halves.charge(row, lane);
                if capacitance == 0.0 && old == q && q == q_half {
                    return None;
                }
                Some((
                    old,
                    q,
                    q_half,
                    (vntol * capacitance).max(current_floor),
                    Some(node as usize),
                ))
            })
        })
    }

    /// The index, in the assembly, of the instance of `lane`.
    pub(super) fn instance(&self, lane: usize) -> usize {
        self.placed.instances[lane]
    }
}

impl<'a, S: SparseLu<Value = f64>> TransientAnalysis<'a, S> {
    /// Solves the point at `time` by the Newton iteration: the iterate
    /// starts from the guess in `solved`, and the converged point is left
    /// there with each group's trial at it. The linear part of the system
    /// is [`load`](TransientAnalysis::load)ed at every iteration, and the
    /// blocks use the same companion coefficients and starting point as
    /// the linear elements, including the artificial duration at a jump.
    ///
    /// `Ok(None)` is a converged point and `Ok(Some(reason))` a trial the
    /// controller rejects; the error is the solver's own.
    pub(super) fn newton(
        &mut self,
        time: f64,
        c: &Coefficients,
        start: StepStart,
    ) -> Result<Option<Reason>, TranError> {
        for group in &mut self.groups {
            gather(
                &self.solved,
                &group.placed.nodes,
                group.placed.terminals,
                group.placed.lanes,
                &mut group.expansion,
            );
        }
        let mut check_currents = false;
        for _ in 0..TRIAL_ITERATIONS {
            match self.load_newton(time, c, start, check_currents) {
                Ok(true) => return Ok(None),
                Err(reason) => return Ok(Some(reason)),
                Ok(false) => {}
            }
            self.form_update();
            if let Some(reason) = self.solve_update()? {
                return Ok(Some(reason));
            }
            check_currents = match self.apply_update() {
                Ok(settled) => settled,
                Err(reason) => return Ok(Some(reason)),
            };
        }
        // The last allowed solve can still produce a valid candidate.
        if !check_currents {
            return Ok(Some(Reason::IterationLimit));
        }
        Ok(match self.load_newton(time, c, start, true) {
            Ok(true) => None,
            Ok(false) => Some(Reason::IterationLimit),
            Err(reason) => Some(reason),
        })
    }

    /// Stamps the linear part at `time` and every block at its expansion
    /// point, and checks the previous tangent against the actual device
    /// currents when the unknowns have settled. Returns true on convergence
    /// and leaves the matrix ready for the next solve on a mismatch.
    fn load_newton(
        &mut self,
        time: f64,
        c: &Coefficients,
        start: StepStart,
        check_currents: bool,
    ) -> Result<bool, Reason> {
        self.load(time, c, start);
        let mut converged = check_currents;
        for group in &mut self.groups {
            let (terminals, lanes) = (group.placed.terminals, group.placed.lanes);
            gather(
                &self.solved,
                &group.placed.nodes,
                terminals,
                lanes,
                &mut group.present,
            );
            let limited = group.placed.limit(&mut group.present, &group.expansion);
            converged &= !limited;
            if converged {
                converged = predict_currents(
                    group.trial.linearized(),
                    &group.present,
                    &group.expansion,
                    &mut group.predicted,
                    &self.newton_options,
                );
            }
            // The solution's voltages, limited where a limiter applied, are
            // the new expansion point; the one before becomes history.
            swap(&mut group.present, &mut group.expansion);

            let history = match start {
                StepStart::Accepted => &group.history,
                StepStart::Staged => &group.staged_history,
            };
            history.linearize_with_companion(
                group.placed.block,
                time,
                &group.expansion,
                self.newton_options.gmin,
                Some([c.a0, c.a1, c.a2, c.kappa]),
                &mut group.trial,
            );
            for lane in 0..lanes {
                if !group.trial.is_finite(lane) {
                    return Err(Reason::NonFinite {
                        instance: Some(group.instance(lane)),
                    });
                }
            }

            let output = group.trial.linearized();
            for lane in 0..lanes {
                for row in 0..terminals {
                    if converged {
                        converged = within(
                            output.current(row, lane),
                            group.predicted[row * lanes + lane],
                            self.newton_options.reltol,
                            self.newton_options.abstol,
                        );
                    }
                    let node = group.placed.node(lane, row);
                    if node == NO_SLOT {
                        continue;
                    }
                    let mut rhs = 0.0;
                    for col in 0..terminals {
                        let conductance = output.conductance(row, col, lane);
                        self.matrix
                            .add(group.placed.slot(lane, row, col), conductance);
                        rhs += conductance * group.expansion[col * lanes + lane];
                    }
                    self.matrix.add_rhs(node, rhs - output.current(row, lane));
                }
            }
        }
        Ok(converged)
    }

    /// The right-hand side of the update, `b - J x`, for the iterate in
    /// `solved`.
    fn form_update(&mut self) {
        self.newton_rhs.copy_from_slice(self.matrix.rhs_values());
        for (row, col, slot) in self.matrix.pattern().entries() {
            self.newton_rhs[row as usize] -=
                self.matrix.values()[slot as usize] * self.solved[col as usize];
        }
    }

    /// Factors the stamped Jacobian and solves the update into `update`.
    /// A singular Jacobian or a value that is not finite fails the trial;
    /// a solver that cannot allocate its workspace fails the run.
    fn solve_update(&mut self) -> Result<Option<Reason>, TranError> {
        let values = self.matrix.values();
        if !values.iter().chain(&self.newton_rhs).all(|v| v.is_finite()) {
            return Ok(Some(Reason::NonFinite { instance: None }));
        }
        let failure = match &mut self.numeric {
            Some(factors) => {
                if S::refactor(&self.symbolic, factors, values).is_err()
                    || S::needs_new_pivots(factors)
                {
                    S::repivot(&self.symbolic, factors, values).err()
                } else {
                    None
                }
            }
            empty => match S::factor(&self.symbolic, values) {
                Ok(factors) => {
                    *empty = Some(factors);
                    None
                }
                Err(error) => Some(error),
            },
        };
        if let Some(error) = failure {
            self.numeric = None;
            if error == FactorizeError::OutOfMemory {
                return Err(TranError::OutOfMemory);
            }
            // The column of the failed pivot, as the operating point
            // reports it. One system cannot have a wrong batch length.
            let FactorizeError::Singular { column } = error else {
                unreachable!("one system has one value set")
            };
            return Ok(Some(Reason::Singular { unknown: column }));
        }
        let Some(factors) = self.numeric.as_mut() else {
            unreachable!("a factored Jacobian has numeric factors")
        };
        S::solve(factors, &self.newton_rhs, &mut self.update);
        if !self.update.iter().all(|v| v.is_finite()) {
            return Ok(Some(Reason::NonFinite { instance: None }));
        }
        Ok(None)
    }

    /// Applies the update and checks every unknown at its own tolerance.
    fn apply_update(&mut self) -> Result<bool, Reason> {
        let node_count = self.assembly.node_count();
        let mut settled = true;
        for (k, &update) in self.update.iter().enumerate() {
            let next = self.solved[k] + update;
            if !next.is_finite() {
                return Err(Reason::NonFinite { instance: None });
            }
            let absolute = if k < node_count {
                self.newton_options.vntol
            } else {
                self.newton_options.abstol
            };
            settled &= within(next, self.solved[k], self.newton_options.reltol, absolute);
            self.solved[k] = next;
        }
        Ok(settled)
    }

    /// Commits the endpoint trial against the history it was solved from.
    pub(super) fn accept_blocks(&mut self, jumped: bool, restart: bool) {
        for group in &mut self.groups {
            if jumped {
                swap(&mut group.history, &mut group.staged_history);
            }
            group.history.accept(&group.trial);
            if restart {
                group.history.restart();
            }
        }
    }

    /// Seeds the charge history of each block at the initial solution:
    /// the initial point is an operating point, where the derivative of a
    /// charge is zero whatever the charge is.
    pub(super) fn seed_blocks(&mut self) {
        for group in &mut self.groups {
            gather(
                &self.state.x,
                &group.placed.nodes,
                group.placed.terminals,
                group.placed.lanes,
                &mut group.expansion,
            );
            group.history.linearize(
                group.placed.block,
                0.0,
                &group.expansion,
                self.newton_options.gmin,
                &mut group.trial,
            );
            group.history.accept(&group.trial);
        }
    }
}
