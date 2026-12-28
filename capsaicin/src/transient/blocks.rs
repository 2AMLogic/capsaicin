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
//! Newton loop, a rejected retry of another length, and the two half steps
//! of the first-step check, for which the middle point stands in for the
//! last accepted one between [`TransientAnalysis::stand_in_middle`] and
//! [`TransientAnalysis::unstand_middle`].

use crate::mna::NO_SLOT;
use crate::newton::block::{gather, predict_currents, Placed};
use crate::newton::tolerance::within;
use crate::newton::{Options, Reason};
use crate::solver::{FactorizeError, SparseLu};
use std::mem::swap;

use super::charge::{ChargeHistory, Trial};
use super::{Coefficients, Rule, TranError, TransientAnalysis};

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
    /// The accepted history while the half-step check stands its middle
    /// point in for the last accepted one.
    saved_history: ChargeHistory,
    /// The trial of the whole step while that check runs.
    saved_trial: Trial,
}

impl<'a> Group<'a> {
    pub(super) fn new(placed: Placed<'a>, rule: Rule) -> Self {
        let (terminals, lanes) = (placed.terminals, placed.lanes);
        let history = ChargeHistory::new(terminals, lanes, rule);
        let saved_history = history.clone();
        let trial = Trial::new(terminals, lanes);
        let saved_trial = trial.clone();
        let points = terminals * lanes;
        Self {
            placed,
            present: vec![0.0; points],
            expansion: vec![0.0; points],
            predicted: vec![0.0; points],
            history,
            trial,
            saved_history,
            saved_trial,
        }
    }

    /// The index, in the assembly, of the instance of `lane`.
    pub(super) fn instance(&self, lane: usize) -> usize {
        self.placed.instances[lane]
    }
}

impl<'a, S: SparseLu<Value = f64>> TransientAnalysis<'a, S> {
    /// Keeps the whole step's trial before the half steps of the
    /// first-step check overwrite it.
    pub(super) fn save_whole_trial(&mut self) {
        for group in &mut self.groups {
            group.saved_trial.clone_from(&group.trial);
        }
    }

    /// Stands the middle point of the half-step check in for the last
    /// accepted one: every history advances to the middle point's trial.
    pub(super) fn stand_in_middle(&mut self) {
        for group in &mut self.groups {
            group.saved_history.clone_from(&group.history);
            group.history.accept(&group.trial);
        }
    }

    /// Ends the stand-in: the accepted history and the whole step's trial
    /// are back, and the history's snapshot is the one the whole step's
    /// trial was computed from.
    pub(super) fn unstand_middle(&mut self) {
        for group in &mut self.groups {
            group.history.clone_from(&group.saved_history);
            group.trial.clone_from(&group.saved_trial);
        }
    }

    /// Solves the point at `time` by the Newton iteration: the iterate
    /// starts from the guess in `solved`, and the converged point is left
    /// there with each group's trial at it. The linear part of the system
    /// is [`load`](TransientAnalysis::load)ed at every iteration, and the
    /// blocks read their histories at `charge_time` with the companion of
    /// order `order`: the point's own time, but the step of no length past
    /// a jump for the point after it.
    ///
    /// `Ok(None)` is a converged point and `Ok(Some(reason))` a trial the
    /// controller rejects; the error is the solver's own.
    pub(super) fn newton(
        &mut self,
        time: f64,
        charge_time: f64,
        c: &Coefficients,
        order: usize,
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
            let Some(failure) = self.load_newton(time, charge_time, c, order, check_currents)?
            else {
                return Ok(None);
            };
            self.form_update();
            if let Some(reason) = failure {
                return Ok(Some(reason));
            }
            if let Some(reason) = self.solve_update()? {
                return Ok(Some(reason));
            }
            check_currents = match self.apply_update() {
                Ok(settled) => settled,
                Err(reason) => return Ok(Some(reason)),
            };
        }
        // The last allowed solve can still produce a valid candidate.
        match self.load_newton(time, charge_time, c, order, true)? {
            None => Ok(None),
            Some(reason) => Ok(Some(reason.unwrap_or(Reason::IterationLimit))),
        }
    }

    /// Stamps the linear part at `time` and every block at its expansion
    /// point, and checks the previous tangent against the actual device
    /// currents when the unknowns have settled. On a mismatch the matrix
    /// is ready for the next solve.
    ///
    /// `Ok(None)` is a converged point; `Ok(Some(None))` a point that
    /// needs another iteration; a device value that is not finite is
    /// `Ok(Some(Some(reason)))`.
    fn load_newton(
        &mut self,
        time: f64,
        charge_time: f64,
        c: &Coefficients,
        order: usize,
        check_currents: bool,
    ) -> Result<Option<Option<Reason>>, TranError> {
        self.load(time, c);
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

            group.history.linearize_at_order(
                group.placed.block,
                charge_time,
                &group.expansion,
                self.newton_options.gmin,
                order,
                &mut group.trial,
            );
            for lane in 0..lanes {
                if !group.trial.is_finite(lane) {
                    return Ok(Some(Some(Reason::NonFinite {
                        instance: Some(group.instance(lane)),
                    })));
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
        Ok((!converged).then_some(None))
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

    /// Makes the trial of each group the last accepted point. The point
    /// after a source jump lies at the jump's `time` though its trial was
    /// integrated past it; a breakpoint or a jump restarts the rule.
    pub(super) fn accept_blocks(&mut self, time: f64, jumped: bool, restart: bool) {
        for group in &mut self.groups {
            if jumped {
                group.history.accept_at(&group.trial, time);
            } else {
                group.history.accept(&group.trial);
            }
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
