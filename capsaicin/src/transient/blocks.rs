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
//! check and the passes across a jump all leave accepted history in
//! place. Intermediate points are staged in separate buffers.

use crate::mna::NO_SLOT;
use crate::newton::block::{gather, predict_currents, rounding_floor, Placed};
use crate::newton::tolerance::within;
use crate::newton::{Charges, Linearized, Options, Reason};
use crate::solver::{FactorizeError, SparseLu};
use std::mem::swap;

use super::charge::{ChargeHistory, Companion, Trial};
use super::{
    slope_change, solve_sparse, voltage_source_unknowns, Coefficients, Rule, SparseSolveError,
    StepStart, TranError, TransientAnalysis,
};

/// The unknowns that `flows` marks as a block's flows.
pub(super) fn flow_unknowns(flows: &[bool]) -> impl Iterator<Item = usize> + '_ {
    flows
        .iter()
        .enumerate()
        .filter_map(|(k, &flow)| flow.then_some(k))
}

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
    /// The charges at the accepted point, to compare a trial's
    /// capacitances against.
    pub(super) before: Charges,
    /// The lanes [`capacitance_varies`](TransientAnalysis::capacitance_varies)
    /// marked.
    pub(super) moving: Vec<bool>,
    /// The expansion point of the last evaluation: `[terminal][instance]`.
    expansion: Vec<f64>,
    /// Currents the last linearisation predicts at the candidate solution.
    predicted: Vec<f64>,
    /// The absolute tolerance on every current of the last evaluation:
    /// `[terminal][instance]`.
    absolute: Vec<f64>,
    /// The tolerance of each time integral on its integrand, as sampled at
    /// the start of the analysis: `[terminal][instance]`.
    tolerances: Vec<Option<f64>>,

    /// The rounding allowance of each predicted current.
    rounding: Vec<f64>,
    pub history: ChargeHistory,
    pub trial: Trial,
    /// The history at a midpoint or during a jump.
    pub(super) staged_history: ChargeHistory,
    /// The complete endpoint trial while the two half steps are being solved.
    pub(super) whole_trial: Trial,
}

impl<'a> Group<'a> {
    pub(super) fn new(placed: Placed<'a>, rule: Rule) -> Self {
        let (terminals, lanes) = (placed.terminals, placed.lanes);
        let (history, trial) = ChargeHistory::for_block(placed.block, lanes, rule);
        let staged_history = history.clone();
        let whole_trial = trial.clone();
        let points = terminals * lanes;
        Self {
            placed,
            present: vec![0.0; points],
            before: Charges::new(terminals, lanes),
            moving: vec![false; lanes],
            expansion: vec![0.0; points],
            predicted: vec![0.0; points],
            absolute: vec![0.0; points],
            tolerances: vec![None; points],
            rounding: vec![0.0; points],
            history,
            trial,
            staged_history,
            whole_trial,
        }
    }

    /// Charge states in the circuit equations for the step-doubling check,
    /// as `(old, whole, halves, absolute, unknown)`. `old` and `whole` are
    /// `sum_j C_ij v_j` at the accepted solution `before` and at the whole
    /// step's `after`, the magnitude a relative tolerance weighs: for a
    /// linear capacitor it is the charge without its arbitrary constant.
    /// `halves` differs from `whole` as the two charges differ. Convert the
    /// voltage tolerance to coulombs with the largest terminal capacitance
    /// in the row. The integrated current tolerance supplies a floor even
    /// where the differential capacitance vanishes. The row of a flow holds
    /// a flux, against a current: its tolerance is the current one times the
    /// largest inductance, above the integrated voltage tolerance. A time
    /// integral with a tolerance on its integrand takes that tolerance over
    /// the step `h`.
    pub(super) fn charge_states<'s>(
        &'s self,
        before: &'s [f64],
        after: &'s [f64],
        vntol: f64,
        abstol: f64,
        h: f64,
    ) -> impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)> + 's {
        let whole = self.whole_trial.charges();
        let halves = self.trial.charges();
        let first_flow = self.placed.first_flow();
        (0..self.placed.lanes).flat_map(move |lane| {
            (0..self.placed.terminals).filter_map(move |row| {
                let node = self.placed.node(lane, row);
                if node == NO_SLOT {
                    return None;
                }
                let (mut capacitance, mut old, mut new) = (0.0_f64, 0.0, 0.0);
                for col in 0..self.placed.terminals {
                    let c = whole.capacitance(row, col, lane);
                    capacitance = capacitance.max(c.abs());
                    let at = self.placed.node(lane, col);
                    if at != NO_SLOT {
                        old += c * before[at as usize];
                        new += c * after[at as usize];
                    }
                }
                let accepted = self
                    .history
                    .accepted_charge(row, lane)
                    .expect("seeded charge");
                let q = whole.charge(row, lane);
                let q_half = halves.charge(row, lane);
                if capacitance == 0.0 && accepted == q && q == q_half {
                    return None;
                }
                Some((
                    old,
                    new,
                    new - (q - q_half),
                    self.tolerances[row * self.placed.lanes + lane].map_or_else(
                        || {
                            if row < first_flow {
                                (vntol * capacitance).max(h * abstol)
                            } else {
                                (abstol * capacitance).max(h * vntol)
                            }
                        },
                        |tolerance| h * tolerance,
                    ),
                    Some(node as usize),
                ))
            })
        })
    }

    /// The additional device states of each lane for the step error, as
    /// `(accepted, whole step, half steps, absolute tolerance, unknown)`.
    pub(super) fn halved_states<'s>(
        &'s self,
        reltol: f64,
        abstol: f64,
    ) -> impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)> + 's {
        let halves = self.trial.device_state();
        let whole = self.whole_trial.device_state();
        self.device_states(whole, move |at| halves[at], reltol, abstol)
    }

    /// The additional device states of each lane for the error of an
    /// ordinary step, as `(accepted, trial, predicted, absolute tolerance,
    /// unknown)`. The prediction is the line through the last two accepted
    /// points, `slope` being the step over the one before it.
    pub(super) fn predicted_states<'s>(
        &'s self,
        slope: f64,
        reltol: f64,
        abstol: f64,
    ) -> impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)> + 's {
        let accepted = self.history.device_state();
        let before = self.history.device_state_before();
        let predicted = move |at: usize| accepted[at] + slope * (accepted[at] - before[at]);
        self.device_states(self.trial.device_state(), predicted, reltol, abstol)
    }

    /// Pairs the states `new` at the end of a step with the `other`
    /// solution of them that the step's error is measured against. The
    /// states are currents, and the first field of a lane sets the scale
    /// its other fields are weighed by. A lane whose states are all zero
    /// has none to weigh.
    fn device_states<'s>(
        &'s self,
        new: &'s [f64],
        other: impl Fn(usize) -> f64 + Copy + 's,
        reltol: f64,
        abstol: f64,
    ) -> impl Iterator<Item = (f64, f64, f64, f64, Option<usize>)> + 's {
        let accepted = self.history.device_state();
        let lanes = self.placed.lanes;
        // A group of no instances has no states.
        let fields = new.len().checked_div(lanes).unwrap_or(0);
        (0..lanes).flat_map(move |lane| {
            let unknown = (0..self.placed.terminals)
                .map(|terminal| self.placed.node(lane, terminal))
                .find(|&node| node != NO_SLOT)
                .map(|node| node as usize);
            (0..fields).filter_map(move |field| {
                let at = field * lanes + lane;
                let (old, new_value, other) = (accepted[at], new[at], other(at));
                if old == 0.0 && new_value == 0.0 && other == 0.0 {
                    return None;
                }
                let scale = if field == 0 {
                    0.0
                } else {
                    accepted[lane].abs().max(new[lane].abs())
                };
                Some((old, new_value, other, abstol + reltol * scale, unknown))
            })
        })
    }

    /// Sample each integral's tolerance at the actual initial solution (LRM
    /// 4.5.14). A zero-bias trial used to find that solution is provisional.
    fn sample_tolerances(&mut self, integrals: &mut Vec<(usize, f64)>) -> Result<(), TranError> {
        let lanes = self.placed.lanes;
        for lane in 0..lanes {
            for terminal in 0..self.placed.terminals {
                let Some(state) = self.trial.charges().integral(terminal, lane) else {
                    continue;
                };
                let node = self.placed.node(lane, terminal);
                if node == NO_SLOT {
                    continue;
                }
                if let Some(tolerance) = state.tolerance {
                    if !(tolerance > 0.0 && tolerance.is_finite()) {
                        return Err(TranError::NonConvergence {
                            time: 0.0,
                            reason: Reason::InvalidTolerance {
                                instance: self.instance(lane),
                            },
                        });
                    }
                    self.tolerances[terminal * lanes + lane] = Some(tolerance);
                    integrals.push((node as usize, tolerance));
                }
            }
        }
        Ok(())
    }

    /// The index, in the assembly, of the instance of `lane`.
    pub(super) fn instance(&self, lane: usize) -> usize {
        self.placed.instances[lane]
    }
}

impl<'a, S: SparseLu<Value = f64>> TransientAnalysis<'a, S> {
    /// Resolve a singular DC initialization using the dynamic elements.
    /// A backward Euler companion against the zero-bias state gives the
    /// floating capacitor nodes their charge balance. Increase the
    /// companion interval until the result also satisfies the static
    /// equations, so ordinary RC nodes start at their DC bias. All solves
    /// see the time-zero sources and leave the accepted history untouched.
    ///
    /// `guess` is where the Newton iteration starts, one value per unknown,
    /// or empty for zero. It does not enter the zero-bias history.
    pub(super) fn start_with_charge(&mut self, guess: &[f64]) -> Result<(), TranError> {
        self.seed_blocks(StepStart::Startup)?;
        if !guess.is_empty() {
            self.solved.copy_from_slice(guess);
        }
        let dc = Coefficients {
            a0: 0.0,
            a1: 0.0,
            a2: 0.0,
            kappa: 0.0,
            error_factor: 0.0,
        };
        let error = |reason| TranError::NonConvergence { time: 0.0, reason };
        let mut interval = self.state.step;
        for _ in 0..self.newton_options.max_iterations {
            let c = Coefficients::new(self.tran.method, 1, interval, 0.0, 0.0);
            if let Some(reason) = self.newton(0.0, &c, StepStart::Startup)? {
                return Err(error(reason));
            }
            self.load_newton(0.0, &dc, StepStart::Startup, false)
                .map_err(error)?;
            let nodes = self.assembly.node_count();
            if self.newton_rhs.iter().enumerate().all(|(row, residual)| {
                let voltage = row >= nodes || self.flows[row];
                residual.abs() <= self.newton_options.residual_tolerance(voltage)
            }) {
                swap(&mut self.state.x, &mut self.solved);
                return Ok(());
            }
            interval *= 10.0;
            if !interval.is_finite() {
                break;
            }
        }
        Err(error(Reason::IterationLimit))
    }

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
    pub(super) fn load_newton(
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
                    &mut group.rounding,
                    &self.newton_options,
                    &group.absolute,
                );
            }
            // The solution's voltages, limited where a limiter applied, are
            // the new expansion point; the one before becomes history.
            swap(&mut group.present, &mut group.expansion);

            let history = match start {
                StepStart::Accepted => &group.history,
                StepStart::Startup | StepStart::Staged => &group.staged_history,
            };
            history.linearize_with_companion(
                group.placed.block,
                time,
                &group.expansion,
                group.placed.solved_gmin(self.newton_options.gmin),
                match start {
                    StepStart::Startup => Companion::Startup(c.a0),
                    _ => Companion::Step([c.a0, c.a1, c.a2, c.kappa]),
                },
                &mut group.trial,
            );
            for lane in 0..lanes {
                if !group.trial.is_finite(lane) {
                    return Err(Reason::NonFinite {
                        instance: Some(group.instance(lane)),
                    });
                }
            }

            for lane in 0..lanes {
                for row in 0..terminals {
                    let at = row * lanes + lane;
                    group.absolute[at] = match group.trial.charges().integral(row, lane) {
                        // The two terms of an integral's equation cancel at
                        // its solution: weigh the residual by their size.
                        Some(_) => {
                            group.tolerances[at].unwrap_or(self.newton_options.abstol)
                                + self.newton_options.reltol
                                    * group.trial.derivative(row, lane).abs()
                                + rounding_floor(
                                    group.trial.linearized(),
                                    &group.expansion,
                                    row,
                                    lane,
                                )
                        }
                        None => {
                            let base = self
                                .newton_options
                                .residual_tolerance(row >= group.placed.first_flow());
                            // The companion subtracts two independently evaluated charges.
                            // At very short steps their rounding alone can exceed abstol,
                            // as can that of the voltages a charge is formed from. Only
                            // charge terms: a resistive term adds nothing here, and
                            // [`predict_currents`] covers its voltage rounding.
                            let charges = group.trial.charges();
                            let scale = group.placed.block.charge_voltage_scale();
                            // Terminals tied to one node enter as one: their
                            // capacitances cancel before the voltage rounds.
                            let terms: f64 = (0..terminals)
                                .map(|col| {
                                    let at = group.placed.node(lane, col);
                                    let tied =
                                        |other: &usize| group.placed.node(lane, *other) == at;
                                    if at == NO_SLOT || (0..col).any(|other| tied(&other)) {
                                        return 0.0;
                                    }
                                    let c: f64 = (col..terminals)
                                        .filter(tied)
                                        .map(|other| charges.capacitance(row, other, lane))
                                        .sum();
                                    let v = group.expansion[col * lanes + lane];
                                    c.abs() * v.abs().max(scale)
                                })
                                .sum();
                            // Distinct nodes at one potential cancel too, which only
                            // the charge shows: a charge evaluated as zero cannot
                            // hide a residual. A device with voltages of its own
                            // rounds them even where its charge cancels.
                            let charge = charges.charge(row, lane);
                            let allowed = 64.0 * f64::EPSILON * terms;
                            let allowed = if scale > 0.0 {
                                allowed
                            } else {
                                // The rounding shows in the difference from
                                // the accepted charge, and is no larger than
                                // it: a charge that has not moved, however
                                // large, hides no residual of a short step.
                                let moved = history
                                    .accepted_charge(row, lane)
                                    .map_or(f64::INFINITY, |last| (charge - last).abs());
                                (64.0 * f64::EPSILON * terms.min(charge.abs())).min(moved)
                            };
                            base + c.a0.abs() * allowed
                        }
                    };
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
                            group.absolute[row * lanes + lane] + group.rounding[row * lanes + lane],
                        );
                    }
                    let node = group.placed.node(lane, row);
                    if node == NO_SLOT {
                        continue;
                    }
                    // `b - J x` of the block: its current carried from
                    // the expansion point to the iterate.
                    let mut current = output.current(row, lane);
                    for col in 0..terminals {
                        let conductance = output.conductance(row, col, lane);
                        self.matrix
                            .add(group.placed.slot(lane, row, col), conductance);
                        let at = group.placed.node(lane, col);
                        if at != NO_SLOT {
                            current += conductance
                                * (self.solved[at as usize] - group.expansion[col * lanes + lane]);
                        } else {
                            current -= conductance * group.expansion[col * lanes + lane];
                        }
                    }
                    self.newton_rhs[node as usize] -= current;
                }
            }
        }
        Ok(converged)
    }

    /// Factors the stamped Jacobian and solves the update into `update`.
    /// A singular Jacobian or a value that is not finite fails the trial;
    /// a solver that cannot allocate its workspace fails the run.
    pub(super) fn solve_update(&mut self) -> Result<Option<Reason>, TranError> {
        match solve_sparse::<S>(
            &self.symbolic,
            &mut self.numeric,
            self.matrix.values(),
            &self.newton_rhs,
            &mut self.update,
        ) {
            Ok(()) => Ok(None),
            Err(SparseSolveError::NotFinite) => Ok(Some(Reason::NonFinite { instance: None })),
            Err(SparseSolveError::Factor(FactorizeError::Singular { column })) => {
                let unknown = S::original_column(&self.symbolic, column);
                Ok(Some(Reason::Singular { unknown }))
            }
            Err(SparseSolveError::Factor(FactorizeError::OutOfMemory)) => {
                Err(TranError::OutOfMemory)
            }
            Err(SparseSolveError::Factor(FactorizeError::BatchLength { .. })) => {
                unreachable!("one system has one value set")
            }
        }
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
            let absolute = if k < node_count && !self.flows[k] {
                self.newton_options.vntol
            } else {
                self.newton_options.abstol
            };
            settled &= within(next, self.solved[k], self.newton_options.reltol, absolute);
            self.solved[k] = next;
        }
        Ok(settled)
    }

    /// [`TransientAnalysis::predict_restart_currents`] for a circuit with
    /// blocks. Use the Jacobian at the restart point with only the change
    /// in source slopes as drive. Twice the response at half the duration
    /// minus the response at the full duration cancels the current of a
    /// resistor across a source, which is proportional to the duration.
    pub(super) fn predict_restart_currents_blocks(&mut self, t_new: f64) -> Result<(), TranError> {
        let a = self.assembly;
        let flows = flow_unknowns(&self.flows);
        let mut branches = voltage_source_unknowns(a).chain(flows).peekable();
        if branches.peek().is_none() {
            return Ok(());
        }
        for branch in branches {
            self.predicted[branch] = self.state.x[branch];
        }
        let t = self.state.time;
        // A step that straddles a capacitance corner gives a current
        // averaged across the corner. Extrapolate back from the first
        // half and the whole step on the new side, both backward Euler.
        if t.next_up() < t_new && (self.after_crossing || self.capacitance_crossing()) {
            for branch in voltage_source_unknowns(a) {
                self.predicted[branch] = 2.0 * self.staged_x[branch] - self.solved[branch];
            }
            return Ok(());
        }
        if !self.tran.breakpoints
            || !self
                .voltage
                .iter()
                .chain(&self.current)
                .any(|w| slope_change(w, t, self.flat_before) != 0.0)
        {
            return Ok(());
        }
        let h = self.block_jump_step();
        // The whole step's solution and trials are still to be committed.
        self.staged_x.copy_from_slice(&self.solved);
        self.solved.copy_from_slice(&self.state.x);
        for group in &mut self.groups {
            swap(&mut group.whole_trial, &mut group.trial);
            gather(
                &self.solved,
                &group.placed.nodes,
                group.placed.terminals,
                group.placed.lanes,
                &mut group.expansion,
            );
        }
        let result = self.restart_response(t, h);
        for group in &mut self.groups {
            swap(&mut group.whole_trial, &mut group.trial);
        }
        self.solved.copy_from_slice(&self.staged_x);
        result
    }

    fn restart_response(&mut self, t: f64, h: f64) -> Result<(), TranError> {
        let a = self.assembly;
        if !self.solve_slope_change(t, h)? {
            return Ok(());
        }
        for branch in voltage_source_unknowns(a).chain(flow_unknowns(&self.flows)) {
            self.predicted[branch] = self.update[branch];
        }
        let solved = self.solve_slope_change(t, 0.5 * h)?;
        for branch in voltage_source_unknowns(a).chain(flow_unknowns(&self.flows)) {
            let change = if solved {
                2.0 * self.update[branch] - self.predicted[branch]
            } else {
                0.0
            };
            self.predicted[branch] = self.state.x[branch] + change;
        }
        Ok(())
    }

    /// Solve the response to a change of slope alone. A failed tangent
    /// solve leaves the restart predictor with the published currents.
    fn solve_slope_change(&mut self, t: f64, duration: f64) -> Result<bool, TranError> {
        let coefficients = Coefficients::new(self.tran.method, 1, duration, 0.0, 0.0);
        if self
            .load_newton(t, &coefficients, StepStart::Accepted, false)
            .is_err()
        {
            return Ok(false);
        }
        self.newton_rhs.fill(0.0);
        let a = self.assembly;
        for (slots, waveform) in a.voltage_sources.slots.iter().zip(&self.voltage) {
            self.newton_rhs[slots.rhs as usize] +=
                duration * slope_change(waveform, t, self.flat_before);
        }
        for (slot, waveform) in a.current_sources.slots.iter().zip(&self.current) {
            let change = duration * slope_change(waveform, t, self.flat_before);
            if slot.p != NO_SLOT {
                self.newton_rhs[slot.p as usize] -= change;
            }
            if slot.m != NO_SLOT {
                self.newton_rhs[slot.m as usize] += change;
            }
        }
        Ok(self.solve_update()?.is_none())
    }

    /// Whether a time integral engages or releases its reset between the
    /// accepted point and the trial.
    pub(super) fn switches(&self) -> bool {
        self.groups
            .iter()
            .any(|group| group.history.switches(&group.trial))
    }

    /// Whether every integral that the endpoint trial releases would capture
    /// the value it was held at: its initial condition at the endpoint
    /// agrees with the one at the last accepted point. A released integral
    /// keeps the latter, so a difference beyond the tolerance says the
    /// release is not yet located.
    pub(super) fn releases_resolved(&mut self) -> bool {
        let options = &self.newton_options;
        self.groups.iter_mut().all(|group| {
            if !group.history.switches(&group.trial) {
                return true;
            }
            let (terminals, lanes) = (group.placed.terminals, group.placed.lanes);
            gather(
                &self.solved,
                &group.placed.nodes,
                terminals,
                lanes,
                &mut group.expansion,
            );
            // Without the dynamics the residual of an integral with an
            // initial condition is `y - ic`, whatever its reset.
            let mut fixed = Linearized::new(terminals, lanes);
            let gmin = group.placed.solved_gmin(options.gmin);
            (group.placed.block).evaluate(&group.expansion, gmin, &mut fixed);
            (0..terminals).all(|terminal| {
                (0..lanes).all(|lane| {
                    let node = group.placed.node(lane, terminal);
                    if node == NO_SLOT || !group.history.releases(&group.trial, terminal, lane) {
                        return true;
                    }
                    let initial =
                        group.expansion[terminal * lanes + lane] - fixed.current(terminal, lane);
                    // A value that is not finite cannot be located.
                    !initial.is_finite()
                        || within(
                            initial,
                            self.state.x[node as usize],
                            options.reltol,
                            options.vntol,
                        )
                })
            })
        })
    }

    /// A capacitance corner belongs to this trial only. Use the converged
    /// voltages, not a limited Newton iterate or a rejected prediction.
    pub(super) fn capacitance_crossing(&mut self) -> bool {
        self.groups.iter_mut().any(|group| {
            let placed = &group.placed;
            gather(
                &self.state.x,
                &placed.nodes,
                placed.terminals,
                placed.lanes,
                &mut group.present,
            );
            gather(
                &self.solved,
                &placed.nodes,
                placed.terminals,
                placed.lanes,
                &mut group.expansion,
            );
            placed
                .block
                .capacitance_crossing(&group.present, &group.expansion)
        })
    }

    /// Marks each lane of a block that can jump whose capacitance differs
    /// between the accepted point and the trial by more than `fraction` of
    /// its own. True when any lane is marked.
    pub(super) fn capacitance_varies(&mut self, fraction: f64) -> bool {
        let mut any = false;
        for group in &mut self.groups {
            let p = &group.placed;
            group.moving.fill(false);
            if !p.block.capacitance_may_jump() {
                continue;
            }
            let (t, l) = (p.terminals, p.lanes);
            gather(&self.state.x, &p.nodes, t, l, &mut group.present);
            gather(&self.solved, &p.nodes, t, l, &mut group.expansion);
            p.block.evaluate_charge(&group.present, &mut group.before);
            let now = group.trial.charges();
            for (lane, moving) in group.moving.iter_mut().enumerate() {
                *moving = (0..t).any(|row| {
                    (0..t).any(|col| {
                        let (a, b) = (
                            group.before.capacitance(row, col, lane),
                            now.capacitance(row, col, lane),
                        );
                        (a - b).abs() > fraction * now.capacitance(row, row, lane).abs()
                    })
                });
                any |= *moving;
            }
        }
        any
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

    /// Without an operating point, a time integral with an initial
    /// condition starts there: its equation is `y - y0` at time zero. An
    /// initial condition may read another integral, of this block or of
    /// another, so the values are passed on until none of them moves.
    pub(super) fn initial_integrals(&mut self) -> Result<(), TranError> {
        for _ in 0..self.newton_options.max_iterations {
            let mut moved = false;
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
                    group.placed.solved_gmin(self.newton_options.gmin),
                    &mut group.trial,
                );
                for lane in 0..group.placed.lanes {
                    for terminal in 0..group.placed.terminals {
                        let initialized = group
                            .trial
                            .charges()
                            .integral(terminal, lane)
                            .is_some_and(|state| state.initialized);
                        let node = group.placed.node(lane, terminal);
                        if !initialized || node == NO_SLOT {
                            continue;
                        }
                        let residual = group.trial.linearized().current(terminal, lane);
                        // A value that is not finite is reported by the seed.
                        if !residual.is_finite() {
                            continue;
                        }
                        let old = self.state.x[node as usize];
                        self.state.x[node as usize] = old - residual;
                        // The residuals of this pass read the values before
                        // it, and another integral may scale a change in one
                        // without limit: only a pass that changes nothing
                        // beyond rounding shows them consistent.
                        let new = old - residual;
                        moved |= (new - old).abs() > 4.0 * f64::EPSILON * new.abs().max(old.abs());
                    }
                }
            }
            if !moved {
                return Ok(());
            }
        }
        Err(TranError::NonConvergence {
            time: 0.0,
            reason: Reason::IterationLimit,
        })
    }

    /// Seeds the charge history of each block at the initial solution:
    /// the initial point is an operating point, where the derivative of a
    /// charge is zero whatever the charge is.
    ///
    /// A block whose current or charge is not finite there fails the
    /// initialization. The zero-bias history of a charge-based startup is
    /// the exception for the current, which that history does not hold: a
    /// block need not have a finite current at zero bias to start from a
    /// guess elsewhere.
    pub(super) fn seed_blocks(&mut self, start: StepStart) -> Result<(), TranError> {
        let x = match start {
            StepStart::Accepted => &self.state.x,
            StepStart::Startup | StepStart::Staged => &self.staged_x,
        };
        for group in &mut self.groups {
            gather(
                x,
                &group.placed.nodes,
                group.placed.terminals,
                group.placed.lanes,
                &mut group.expansion,
            );
            let history = match start {
                StepStart::Accepted => &mut group.history,
                StepStart::Startup | StepStart::Staged => &mut group.staged_history,
            };
            history.linearize(
                group.placed.block,
                0.0,
                &group.expansion,
                group.placed.solved_gmin(self.newton_options.gmin),
                &mut group.trial,
            );
            let finite = |lane| match start {
                StepStart::Startup => group.trial.history_is_finite(lane),
                StepStart::Accepted | StepStart::Staged => group.trial.is_finite(lane),
            };
            if let Some(lane) = (0..group.placed.lanes).find(|&k| !finite(k)) {
                return Err(TranError::NonConvergence {
                    time: 0.0,
                    reason: Reason::NonFinite {
                        instance: Some(group.instance(lane)),
                    },
                });
            }
            history.accept(&group.trial);
            if matches!(start, StepStart::Accepted) {
                group.sample_tolerances(&mut self.integrals)?;
            }
        }
        Ok(())
    }
}
