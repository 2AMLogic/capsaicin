//! The device blocks the Newton iteration is driven by.
//!
//! A block is the instances of one nonlinear device model, evaluated in
//! one call: a struct-of-arrays evaluator reads every instance's terminal
//! voltages and writes every instance's currents and conductances. The
//! iteration gathers the voltages from its solution vector in the block's
//! layout, applies the block's limiters, calls the evaluator once, and
//! scatters the result into the matrix through the slots assembly
//! reserved. The evaluator never writes the matrix and keeps no state
//! outside its arguments, so any thread may call it.
//!
//! The layout is `[field][lane]`: the value for instance `lane` of field
//! `k` is at `k * lanes + lane`, so that an instance reads and writes
//! contiguous lanes. The voltages are `[terminal][lane]`, the currents
//! `[terminal][lane]` and the conductances `[terminal][terminal][lane]`.
//!
//! ```
//! use capsaicin::newton::{Block, Linearized};
//!
//! /// A two-terminal resistor of `i = g v`, in series with a diode-like
//! /// `b v^3`.
//! struct Cubic { g: f64, b: f64 }
//!
//! impl Block for Cubic {
//!     fn terminals(&self) -> usize {
//!         2
//!     }
//!
//!     fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
//!         for lane in 0..out.lanes() {
//!             let voltage = v[lane] - v[out.lanes() + lane];
//!             let current = self.g * voltage + self.b * voltage.powi(3);
//!             let conductance = self.g + 3.0 * self.b * voltage * voltage;
//!             out.set_current(0, lane, current);
//!             out.set_current(1, lane, -current);
//!             out.set_conductance(0, 0, lane, conductance);
//!             out.set_conductance(0, 1, lane, -conductance);
//!             out.set_conductance(1, 0, lane, -conductance);
//!             out.set_conductance(1, 1, lane, conductance);
//!         }
//!     }
//! }
//!
//! let cubic = Cubic { g: 1e-3, b: 1e-4 };
//! let mut out = Linearized::new(cubic.terminals(), 3);
//! // The voltages of three instances, terminal 0 then terminal 1.
//! cubic.evaluate(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0], 0.0, &mut out);
//! assert_eq!(out.terminals(), 2);
//! assert_eq!(out.lanes(), 3);
//! // Instance 1: 1e-3 * 2 + 1e-4 * 2^3 amperes into terminal 0.
//! assert!((out.current(0, 1) - 2.8e-3).abs() < 1e-15);
//! assert_eq!(out.current(1, 1), -out.current(0, 1));
//! // Instance 2: the slope 1e-3 + 3e-4 * 3^2.
//! assert!((out.conductance(0, 0, 2) - 3.7e-3).abs() < 1e-15);
//! assert_eq!(out.conductance(1, 0, 2), -out.conductance(0, 0, 2));
//! ```
//!
//! A block whose instances carry a charge, a capacitor, keeps it apart from
//! the resistive part: `evaluate` writes what a direct current sees, in
//! which the time derivative of the charge is zero, and
//! [`evaluate_charge`](Block::evaluate_charge) writes the charge into each
//! terminal and its derivatives, the capacitances, into a [`Charges`].
//! [`capsaicin::transient::ChargeHistory`](crate::transient::ChargeHistory)
//! turns the two into the current at a time point.
//!
//! ```
//! use capsaicin::newton::{Block, Charges, Linearized};
//!
//! /// A linear capacitor of `c` farads in parallel with a conductance.
//! struct Leaky { c: f64, g: f64 }
//!
//! impl Block for Leaky {
//!     fn terminals(&self) -> usize {
//!         2
//!     }
//!
//!     fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
//!         for lane in 0..out.lanes() {
//!             let voltage = v[lane] - v[out.lanes() + lane];
//!             let current = self.g * voltage;
//!             out.set_current(0, lane, current);
//!             out.set_current(1, lane, -current);
//!             out.set_conductance(0, 0, lane, self.g);
//!             out.set_conductance(0, 1, lane, -self.g);
//!             out.set_conductance(1, 0, lane, -self.g);
//!             out.set_conductance(1, 1, lane, self.g);
//!         }
//!     }
//!
//!     fn has_charge(&self) -> bool {
//!         true
//!     }
//!
//!     fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
//!         for lane in 0..out.lanes() {
//!             let voltage = v[lane] - v[out.lanes() + lane];
//!             out.set_charge(0, lane, self.c * voltage);
//!             out.set_charge(1, lane, -self.c * voltage);
//!             out.set_capacitance(0, 0, lane, self.c);
//!             out.set_capacitance(0, 1, lane, -self.c);
//!             out.set_capacitance(1, 0, lane, -self.c);
//!             out.set_capacitance(1, 1, lane, self.c);
//!         }
//!     }
//! }
//!
//! let leaky = Leaky { c: 1e-12, g: 1e-9 };
//! // At 1 V the charge is 1 pC into terminal 0 and out of terminal 1.
//! let mut charges = Charges::new(2, 1);
//! leaky.evaluate_charge(&[1.0, 0.0], &mut charges);
//! assert_eq!(charges.charge(0, 0), 1e-12);
//! assert_eq!(charges.charge(1, 0), -1e-12);
//! assert_eq!(charges.capacitance(0, 0, 0), 1e-12);
//! assert_eq!(charges.capacitance(0, 1, 0), -1e-12);
//! assert!(charges.is_finite(0));
//! ```
//!
//! An internal node of the device is a terminal after the ports
//! ([`ports`](Block::ports)): the circuit solves for its potential as for
//! any node, and no other device connects to it. A short inside the
//! device, which a Verilog-A model writes as `V(a, b) <+ 0.0`, is stated
//! per lane ([`shorts`](Block::shorts)), and the circuit gives the two
//! terminals one node.
//!
//! ```
//! use capsaicin::newton::{Block, Linearized};
//!
//! /// A resistance from terminal 0 to an internal node, terminal 2, which a
//! /// zero resistance shorts, and 1 ohm from there to terminal 1.
//! struct Line { r: Vec<f64> }
//!
//! impl Block for Line {
//!     fn terminals(&self) -> usize { 3 }
//!
//!     fn ports(&self) -> usize { 2 }
//!
//!     fn shorts(&self, lane: usize) -> &[(usize, usize)] {
//!         if self.r[lane] == 0.0 { &[(2, 0)] } else { &[] }
//!     }
//!
//!     fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
//!         for lane in 0..out.lanes() {
//!             let lanes = out.lanes();
//!             let (p, n, m) = (v[lane], v[lanes + lane], v[2 * lanes + lane]);
//!             let shorted = self.r[lane] == 0.0;
//!             // A collapsed branch carries no current of the block's own.
//!             let current = if shorted { 0.0 } else { (p - m) / self.r[lane] };
//!             let conductance = if shorted { 0.0 } else { 1.0 / self.r[lane] };
//!             out.set_current(0, lane, current);
//!             out.set_current(2, lane, (m - n) - current);
//!             out.set_current(1, lane, n - m);
//!             out.set_conductance(0, 0, lane, conductance);
//!             out.set_conductance(0, 2, lane, -conductance);
//!             out.set_conductance(2, 0, lane, -conductance);
//!             out.set_conductance(2, 2, lane, 1.0 + conductance);
//!             out.set_conductance(2, 1, lane, -1.0);
//!             out.set_conductance(1, 2, lane, -1.0);
//!             out.set_conductance(1, 1, lane, 1.0);
//!         }
//!     }
//! }
//!
//! let line = Line { r: vec![0.0, 1.0e3] };
//! // Two instances, the first shorted and the second resistive.
//! assert_eq!(line.terminals(), 3);
//! assert_eq!(line.ports(), 2);
//! assert_eq!(line.shorts(0), [(2, 0)]);
//! assert!(line.shorts(1).is_empty());
//! // A circuit gives terminal 2 of the first lane the node of terminal 0,
//! // so the two read one potential: the short has no voltage drop.
//! let mut out = Linearized::new(3, 2);
//! line.evaluate(&[1.0, 1.0, 0.0, 0.5, 1.0, 0.75], 0.0, &mut out);
//! assert_eq!(out.current(0, 0), 0.0);
//! assert_eq!(out.current(2, 0), 1.0);
//! assert!((out.current(0, 1) - 2.5e-4).abs() < 1e-15);
//! ```

use crate::mna::{Assembly, Matrix, NO_SLOT};

use super::limiting::{apply_limiters, breakdown_junction, fet, junction};
use super::operating_point::SetupError;

/// A voltage-controlled branch current whose small-signal gain acquires a
/// phase lag. The real conductance matrix already contains its DC gain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelayedGain {
    /// Positive and negative terminals of the output current.
    pub output: [usize; 2],
    /// Positive and negative terminals of the controlling voltage.
    pub input: [usize; 2],
    /// Small-signal gain in siemens.
    pub gain: f64,
    /// Delay in seconds.
    pub delay: f64,
}

/// The linearised device of every instance of a block, as the evaluator
/// writes it: the currents into each terminal, and the conductances
/// `g_ij = dI_i / dV_j`.
#[derive(Debug, Clone, PartialEq)]
pub struct Linearized {
    terminals: usize,
    lanes: usize,
    current: Vec<f64>,
    conductance: Vec<f64>,
}

impl Linearized {
    /// A zeroed output for a block of `terminals` terminals and `lanes`
    /// instances.
    pub fn new(terminals: usize, lanes: usize) -> Self {
        Self {
            terminals,
            lanes,
            current: vec![0.0; terminals * lanes],
            conductance: vec![0.0; terminals * terminals * lanes],
        }
    }

    /// Sets every current and conductance to zero.
    pub fn clear(&mut self) {
        self.current.fill(0.0);
        self.conductance.fill(0.0);
    }

    /// The number of terminals.
    pub fn terminals(&self) -> usize {
        self.terminals
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.lanes
    }

    /// The current into `terminal` of instance `lane`.
    pub fn current(&self, terminal: usize, lane: usize) -> f64 {
        self.current[terminal * self.lanes + lane]
    }

    /// The current into `terminal` of instance `lane`.
    pub fn set_current(&mut self, terminal: usize, lane: usize, current: f64) {
        self.current[terminal * self.lanes + lane] = current;
    }

    /// `true` when every current and conductance of instance `lane` is
    /// finite.
    pub fn is_finite(&self, lane: usize) -> bool {
        self.current[lane..]
            .iter()
            .step_by(self.lanes)
            .all(|value| value.is_finite())
            && self.conductance[lane..]
                .iter()
                .step_by(self.lanes)
                .all(|value| value.is_finite())
    }

    /// The conductance `dI_i / dV_j` of instance `lane`, for the current
    /// into terminal `into` and the voltage of terminal
    /// `with_respect_to`.
    pub fn conductance(&self, into: usize, with_respect_to: usize, lane: usize) -> f64 {
        self.conductance[(into * self.terminals + with_respect_to) * self.lanes + lane]
    }

    /// See [`conductance`](Self::conductance).
    pub fn set_conductance(
        &mut self,
        into: usize,
        with_respect_to: usize,
        lane: usize,
        conductance: f64,
    ) {
        self.conductance[(into * self.terminals + with_respect_to) * self.lanes + lane] =
            conductance;
    }
}

/// The charge of every instance of a block, as the evaluator of a charge
/// writes it: the charge into each terminal, in coulombs, and the
/// capacitances `C_ij = dQ_i / dV_j`, in farads. The layout is that of
/// [`Linearized`]: the charges `[terminal][lane]` and the capacitances
/// `[terminal][terminal][lane]`.
///
/// The charge is kept apart from the resistive current because a simulator
/// stamps the two apart: at an operating point the time derivative of the
/// charge is zero, and in a transient analysis the current is the resistive
/// part plus a companion model built from the charge and its history
/// ([`capsaicin::transient::ChargeHistory`](crate::transient::ChargeHistory)).
#[derive(Debug, Clone, PartialEq)]
pub struct Charges {
    output: Linearized,
    /// `[terminal][lane]`: the time integral the terminal solves, if it does.
    integrals: Vec<Option<IntegralState>>,
}

/// The state of a time integral, as an evaluator of a charge reports it for
/// the internal terminal that solves it ([`Charges::set_integral`]).
///
/// The terminal's potential is the integral `y`, its charge is `y` itself,
/// and its current is the residual of the integral's equation: `y - y0` where
/// the value is fixed at `y0`, and `-x` for the integrand `x` otherwise, so
/// that the companion of the charge makes the equation `dy/dt = x`
/// ([`Block::evaluate_dynamic`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct IntegralState {
    /// The integral has an initial condition: a run that starts without an
    /// operating point starts `y` there.
    pub initialized: bool,
    /// The integral is held at its initial value, as an active reset holds
    /// it: the companion of the charge stays out of the equation, and a
    /// change of this between two time points restarts the integration rule.
    pub held: bool,
    /// The absolute tolerance on the integrand, when one is given: the
    /// tolerance of the equation's residual, and per unit of time step that
    /// of the integral. `None` leaves the solver's own tolerances.
    pub tolerance: Option<f64>,
}

impl Charges {
    /// A zeroed output for a block of `terminals` terminals and `lanes`
    /// instances.
    pub fn new(terminals: usize, lanes: usize) -> Self {
        Self {
            output: Linearized::new(terminals, lanes),
            integrals: vec![None; terminals * lanes],
        }
    }

    /// Sets every charge and capacitance to zero.
    pub fn clear(&mut self) {
        self.output.clear();
        self.integrals.fill(None);
    }

    /// The time integral `terminal` of instance `lane` solves, if it does.
    pub fn integral(&self, terminal: usize, lane: usize) -> Option<IntegralState> {
        self.integrals[terminal * self.lanes() + lane]
    }

    /// States that `terminal` of instance `lane` solves a time integral.
    pub fn set_integral(&mut self, terminal: usize, lane: usize, state: IntegralState) {
        let index = terminal * self.lanes() + lane;
        self.integrals[index] = Some(state);
    }

    /// The number of terminals.
    pub fn terminals(&self) -> usize {
        self.output.terminals()
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.output.lanes()
    }

    /// The charge into `terminal` of instance `lane`, in coulombs.
    pub fn charge(&self, terminal: usize, lane: usize) -> f64 {
        self.output.current(terminal, lane)
    }

    /// Sets the charge into `terminal` of instance `lane`.
    pub fn set_charge(&mut self, terminal: usize, lane: usize, charge: f64) {
        self.output.set_current(terminal, lane, charge);
    }

    /// `true` when every charge and capacitance of instance `lane` is
    /// finite.
    pub fn is_finite(&self, lane: usize) -> bool {
        self.output.is_finite(lane)
    }

    /// The capacitance `dQ_i / dV_j` of instance `lane`, for the charge
    /// into terminal `into` with respect to the voltage of terminal
    /// `with_respect_to`, in farads.
    pub fn capacitance(&self, into: usize, with_respect_to: usize, lane: usize) -> f64 {
        self.output.conductance(into, with_respect_to, lane)
    }

    /// See [`capacitance`](Self::capacitance).
    pub fn set_capacitance(
        &mut self,
        into: usize,
        with_respect_to: usize,
        lane: usize,
        capacitance: f64,
    ) {
        self.output
            .set_conductance(into, with_respect_to, lane, capacitance);
    }
}

/// A limit on how far one voltage of a block's instances moves in one
/// iteration. The voltage is between two terminals of the instance, and
/// each instance carries its own parameters.
///
/// A limiter lowers or raises the voltage by rewriting its positive
/// terminal, so a block lists a limiter before any other that reads that
/// terminal ([`OperatingPoint::block`](crate::newton::OperatingPoint::block)).
/// Junction limiters that share their positive terminal, listed one after
/// the other, are limited together instead: the bulk-drain and bulk-source
/// junctions of a four-terminal FET, or the two junctions of a BJT. Each
/// asks for the shared terminal at its own limit, and the lowest request
/// wins. A junction limiter only ever lowers its terminal, so the lowest
/// request leaves every junction of the set at or below its own limit.
#[derive(Debug, Clone, PartialEq)]
pub enum Limiter {
    /// A pn junction between `positive` and `negative`: limited by
    /// [`junction`] with the thermal voltage `vt` and the critical voltage
    /// `vcrit` of each instance, in volts.
    Junction {
        /// The terminal at the positive side of the junction.
        positive: usize,
        /// The terminal at the negative side.
        negative: usize,
        /// The thermal voltage of each instance.
        vt: Vec<f64>,
        /// The critical voltage of each instance.
        vcrit: Vec<f64>,
    },
    /// A FET control voltage between `positive` and `negative`: limited
    /// by [`fet`] about the `reference` voltage of each instance, in volts.
    Fet {
        /// The terminal at the positive side of the voltage.
        positive: usize,
        /// The terminal at the negative side.
        negative: usize,
        /// The reference voltage of each instance.
        reference: Vec<f64>,
    },
    /// The junction limiter of a device of either polarity: the junction
    /// voltage is `sign * (v_positive - v_negative)`, with a `sign` of `1`
    /// or `-1` per instance, and is limited by [`junction`]. The positive
    /// terminal is the one rewritten in both cases, so the bulk-source and
    /// bulk-drain junctions of a p-channel FET list the bulk there, as
    /// those of an n-channel one do, and are limited together.
    PolarJunction {
        /// The terminal the limiter rewrites, such as the bulk.
        positive: usize,
        /// The other terminal of the junction.
        negative: usize,
        /// `1` where `positive` is the anode and `-1` where it is the
        /// cathode, per instance.
        sign: Vec<f64>,
        /// The thermal voltage of each instance.
        vt: Vec<f64>,
        /// The critical voltage of each instance.
        vcrit: Vec<f64>,
    },
    /// A pn junction with reverse breakdown between `positive` and
    /// `negative`: limited as [`Junction`](Self::Junction) in forward bias
    /// and, near and beyond the breakdown voltage, as a junction of the
    /// reversed voltage measured from it
    /// ([`breakdown_junction`](super::limiting::breakdown_junction)).
    Breakdown {
        /// The terminal at the positive side of the junction.
        positive: usize,
        /// The terminal at the negative side.
        negative: usize,
        /// The forward thermal voltage of each instance.
        vt: Vec<f64>,
        /// The forward critical voltage of each instance.
        vcrit: Vec<f64>,
        /// The breakdown voltage of each instance, positive, or infinite
        /// for none.
        voltage: Vec<f64>,
        /// The thermal voltage of each instance's breakdown.
        breakdown_vt: Vec<f64>,
        /// The critical voltage of each instance's breakdown.
        breakdown_vcrit: Vec<f64>,
    },
}

impl Limiter {
    /// A junction limiter between two terminals.
    pub fn junction(positive: usize, negative: usize, vt: Vec<f64>, vcrit: Vec<f64>) -> Self {
        Self::Junction {
            positive,
            negative,
            vt,
            vcrit,
        }
    }

    /// A FET limiter between two terminals.
    pub fn fet(positive: usize, negative: usize, reference: Vec<f64>) -> Self {
        Self::Fet {
            positive,
            negative,
            reference,
        }
    }

    /// The terminals the voltage is taken between.
    pub fn terminals(&self) -> (usize, usize) {
        match self {
            Self::Junction {
                positive, negative, ..
            }
            | Self::Fet {
                positive, negative, ..
            }
            | Self::Breakdown {
                positive, negative, ..
            }
            | Self::PolarJunction {
                positive, negative, ..
            } => (*positive, *negative),
        }
    }

    /// Whether this limiter and `next` are junction limiters that rewrite
    /// the same terminal. Listed one after the other they are limited
    /// together: each asks for the shared terminal from its own junction,
    /// and the lowest request leaves both junctions at or below their
    /// limits. A FET limiter's bound is two-sided, so none is.
    pub(crate) fn limited_with(&self, next: &Limiter) -> bool {
        match (self, next) {
            (Self::Junction { positive: a, .. }, Self::Junction { positive: b, .. }) => a == b,
            // The members of a set must agree on which request is the
            // limiting one, instance by instance.
            (
                Self::PolarJunction {
                    positive: a,
                    sign: s,
                    ..
                },
                Self::PolarJunction {
                    positive: b,
                    sign: t,
                    ..
                },
            ) => a == b && s == t,
            _ => false,
        }
    }

    /// The direction of the junction voltage of `lane` against the voltage
    /// between the terminals: `-1` where the limiter raises its positive
    /// terminal.
    pub(crate) fn sign(&self, lane: usize) -> f64 {
        match self {
            Self::PolarJunction { sign, .. } => sign[lane],
            _ => 1.0,
        }
    }

    /// The number of instances the limiter has parameters for.
    pub fn lanes(&self) -> usize {
        match self {
            Self::Junction { vt, .. }
            | Self::Breakdown { vt, .. }
            | Self::PolarJunction { vt, .. } => vt.len(),
            Self::Fet { reference, .. } => reference.len(),
        }
    }

    /// The length of the first per-instance parameter that does not fit.
    pub(crate) fn mismatched_length(&self, expected: usize) -> Option<usize> {
        if self.lanes() != expected {
            return Some(self.lanes());
        }
        match self {
            Self::Junction { vcrit, .. } if vcrit.len() != expected => Some(vcrit.len()),
            Self::PolarJunction { sign, vcrit, .. } => [sign, vcrit]
                .into_iter()
                .map(Vec::len)
                .find(|&length| length != expected),
            Self::Breakdown {
                vcrit,
                voltage,
                breakdown_vt,
                breakdown_vcrit,
                ..
            } => [vcrit, voltage, breakdown_vt, breakdown_vcrit]
                .into_iter()
                .map(Vec::len)
                .find(|&length| length != expected),
            _ => None,
        }
    }

    /// The limited voltage of `lane`.
    pub(crate) fn limit(&self, lane: usize, vnew: f64, vold: f64) -> f64 {
        match self {
            Self::Junction { vt, vcrit, .. } => junction(vnew, vold, vt[lane], vcrit[lane]),
            Self::Fet { reference, .. } => fet(vnew, vold, reference[lane]),
            Self::PolarJunction {
                sign, vt, vcrit, ..
            } => {
                let sign = sign[lane];
                sign * junction(sign * vnew, sign * vold, vt[lane], vcrit[lane])
            }
            Self::Breakdown {
                vt,
                vcrit,
                voltage,
                breakdown_vt,
                breakdown_vcrit,
                ..
            } => breakdown_junction(
                vnew,
                vold,
                (vt[lane], vcrit[lane]),
                voltage[lane],
                (breakdown_vt[lane], breakdown_vcrit[lane]),
            ),
        }
    }
}

/// A block of instances of one nonlinear device model, evaluated together.
pub trait Block {
    /// The number of terminals an instance reads.
    fn terminals(&self) -> usize;

    /// The number of leading terminals that are ports of the device, which
    /// other devices connect to. The terminals after them are internal
    /// nodes of the device: the circuit solves for their potentials, as for
    /// any node, and no other device connects to them. Every terminal is a
    /// port by default.
    fn ports(&self) -> usize {
        self.terminals()
    }

    /// The number of trailing terminals that are branch flows: unknowns of
    /// the circuit that no node has, such as the current of a voltage the
    /// device sets. None by default.
    ///
    /// The circuit connects each to a name of its own, which nothing else
    /// connects to and which is not the ground
    /// ([`OperatingPoint::block`](super::OperatingPoint::block) checks
    /// this). For such a terminal the "voltage" the evaluator reads is the
    /// flow, in amperes, and the "current" it writes is the residual of the
    /// flow's equation, zero at a solution: for `v(a) - v(b) = e`, the
    /// residual `v(a) - v(b) - e` in volts, with its derivatives as the
    /// conductances. Its charge is what the equation differentiates in time,
    /// such as the flux of an inductor with its sign. The current the flow
    /// carries is written into the device's other terminals. The iteration
    /// weighs the unknown as a current and the residual as a voltage.
    fn flows(&self) -> usize {
        0
    }

    /// Pairs of terminals shorted together in `lane`. Either terminal can
    /// supply the shared circuit node. Both orders describe the same connection.
    /// The default is an empty slice.
    ///
    /// A block decides which shorts hold when it binds its instances.
    /// The circuit assigns each pair one node before assembly, so the
    /// short has zero voltage drop and needs no additional unknown.
    /// [`OperatingPoint::block`](super::OperatingPoint::block) checks the
    /// connections when placing the instances.
    fn shorts(&self, _lane: usize) -> &[(usize, usize)] {
        &[]
    }

    /// The limits on how far the instances' voltages move in one
    /// iteration. None by default.
    ///
    /// Each is applied in turn and rewrites its positive terminal, so a
    /// limiter must be listed before any other that reads that terminal:
    /// a FET's `v_ds` limiter rewrites the drain its bulk-drain junction
    /// reads, so it comes first. Junction limiters that share their
    /// positive terminal are the exception when listed one after the
    /// other: they are limited together.
    fn limiters(&self) -> &[Limiter] {
        &[]
    }

    /// Evaluates every instance at the terminal voltages `v`, in volts in
    /// the `[terminal][lane]` layout, and writes its currents into each
    /// terminal and its conductances to `out`. `gmin` is the conductance,
    /// in siemens, the device places across its nonlinear branches; it is
    /// the circuit's gmin, raised while gmin stepping runs. A block that
    /// [takes gmin only while stepping](Self::gmin_only_while_stepping) is
    /// handed zero when the requested gmin is at or below the circuit's value.
    ///
    /// The currents are positive into the device and follow
    /// [`mna`](crate::mna)'s convention: the current into terminal `i`
    /// leaves the node terminal `i` is connected to.
    ///
    /// An instance that carries a charge has no current from it here: the
    /// time derivative of a charge is zero at an operating point, so
    /// `evaluate` writes the resistive part alone, and
    /// [`evaluate_charge`](Self::evaluate_charge) the charge.
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized);

    /// Whether the solved circuit has no gmin across this block's branches,
    /// as the oracle has none across those of a compiled model: the
    /// analyses then hand [`evaluate`](Self::evaluate) a gmin of zero,
    /// except where gmin stepping has raised it above the circuit's value.
    /// `false` by default: the block is handed the circuit's gmin, as a
    /// device with a junction takes it. A block that wraps another one
    /// forwards this.
    fn gmin_only_while_stepping(&self) -> bool {
        false
    }

    /// The resistive part as a time-dependent analysis sees it: every
    /// time point of a transient after the initial one, and the small-signal
    /// linearization of an AC analysis. [`evaluate`](Self::evaluate) gives
    /// the initial and operating points.
    ///
    /// The two differ for a block that integrates over time, whose equation
    /// at DC is not the DC form of its equation in time: see
    /// [`IntegralState`]. The default is `evaluate`.
    fn evaluate_dynamic(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        self.evaluate(v, gmin, out);
    }

    /// The component of the operating-point gain of `lane` to multiply by
    /// `exp(-j omega delay)` in AC. Sampled once for the entire sweep.
    fn delayed_gain(&self, _lane: usize, _linearized: &Linearized) -> Option<DelayedGain> {
        None
    }

    /// Number of additional transient state variables per lane. The history
    /// owns their accepted values, and each trial has its own output buffer.
    /// The states are currents in amperes, and the step error estimate
    /// weighs them: the first field of a lane sets the scale of the others.
    fn transient_states(&self) -> usize {
        0
    }

    /// Writes the trial state and adds its current and tangent to `out`.
    /// State buffers use the same `[field][lane]` layout as the voltages.
    /// `previous` gives the physical step in seconds and the last accepted
    /// state. At initialization, including every iteration of a charge-based
    /// startup, it is `None`: seed the state at steady bias.
    /// At a zero-time redistribution the step is zero.
    fn update_transient(
        &self,
        _v: &[f64],
        _previous: Option<(f64, &[f64])>,
        _state: &mut [f64],
        _out: &mut Linearized,
    ) {
    }

    /// Whether a capacitance of the block can jump while its charge stays
    /// continuous. The transient then allows the current of a source that
    /// supplies this block's charge for the step it takes at such a corner,
    /// which no shorter step reduces. A smooth block keeps the default.
    fn capacitance_may_jump(&self) -> bool {
        false
    }

    /// Whether the step from `before` to `after` crosses a discontinuity
    /// of a capacitance with continuous charge. Both slices hold terminal
    /// voltages in the same layout as [`Self::evaluate_charge`]. A crossing
    /// starts new integration history at the corner.
    fn capacitance_crossing(&self, _before: &[f64], _after: &[f64]) -> bool {
        false
    }

    /// The least voltage, in volts, a charge is formed from, for its
    /// rounding allowance. A device that holds charge at zero terminal
    /// voltage, as a MOSFET does, forms it from internal voltages of its
    /// own; other blocks keep zero. The actual change in charge caps the
    /// rounding allowance at every scale.
    fn charge_voltage_scale(&self) -> f64 {
        0.0
    }

    /// Whether the instances carry a charge, which
    /// [`evaluate_charge`](Self::evaluate_charge) then writes. `false` by
    /// default, for a block that is resistive only.
    fn has_charge(&self) -> bool {
        false
    }

    /// Evaluates the charge into every terminal of each instance at the
    /// terminal voltages `v`, in volts in the `[terminal][lane]` layout,
    /// and writes the charges into `out`, in coulombs, and the
    /// capacitances `dQ_i / dV_j`, in farads. The charge into a terminal
    /// is positive into the device, like the current, and no `gmin` enters
    /// it: gmin is a conductance, part of the resistive current.
    ///
    /// Like `evaluate`, this keeps no state outside its arguments, so any
    /// thread may call it. The default clears `out`: a block that carries
    /// no charge has zero charge.
    fn evaluate_charge(&self, _v: &[f64], out: &mut Charges) {
        out.clear();
    }
}

/// A block placed over the nonlinear instances it evaluates: the
/// connection to the circuit that every Newton iteration over a circuit
/// needs, shared by the operating point and the transient analysis.
pub(crate) struct Placed<'a> {
    pub block: &'a dyn Block,
    /// The instances, by their index in [`NonlinearInstances`](crate::mna::NonlinearInstances).
    pub instances: Vec<usize>,
    pub terminals: usize,
    pub lanes: usize,
    /// The unknown of every terminal of every instance: `[instance][terminal]`.
    pub nodes: Vec<u32>,
    /// The slot of `A[t_i][t_j]` of every instance: `[instance][i][j]`.
    pub slots: Vec<u32>,
}

impl<'a> Placed<'a> {
    /// The block's branch shunt when stepping has not raised `gmin`.
    pub fn solved_gmin(&self, gmin: f64) -> f64 {
        if self.block.gmin_only_while_stepping() {
            0.0
        } else {
            gmin
        }
    }

    /// Places `instances` in `block`, checking the connection as
    /// [`OperatingPoint::block`](super::OperatingPoint::block) documents it,
    /// and marks each instance as belonging to `group` in `placed`.
    ///
    /// # Errors
    ///
    /// [`SetupError`] when an instance does not exist or is already in a
    /// block, when the block does not have the instance's number of
    /// terminals, when a short names a missing terminal or connects distinct
    /// circuit nodes, or when a limiter does not fit the instances.
    pub fn new(
        assembly: &Assembly,
        block: &'a dyn Block,
        instances: &[usize],
        placed: &mut [Option<usize>],
        group: usize,
    ) -> Result<Self, SetupError> {
        let nonlinear = &assembly.nonlinear;
        let terminals = block.terminals();
        let flows = block.flows();
        let first_flow = terminals.saturating_sub(flows);
        if flows > terminals.saturating_sub(block.ports()) {
            return Err(SetupError::FlowCount { flows, terminals });
        }
        // How many times anything connects to each unknown, for the flows.
        let uses = (flows > 0).then(|| connections(assembly));
        for (index, &instance) in instances.iter().enumerate() {
            if instances[..index].contains(&instance) {
                return Err(SetupError::InstancePlacedTwice(instance));
            }
            if instance >= nonlinear.len() {
                return Err(SetupError::UnknownInstance(instance));
            }
            if placed[instance].is_some() {
                return Err(SetupError::InstancePlacedTwice(instance));
            }
            let nodes = nonlinear.terminals(instance);
            if nodes.len() != terminals {
                return Err(SetupError::TerminalCount {
                    instance,
                    block: terminals,
                });
            }
            if let Some(uses) = &uses {
                for (terminal, &node) in nodes.iter().enumerate().skip(first_flow) {
                    if node == NO_SLOT || uses[node as usize] != 1 {
                        return Err(SetupError::FlowTerminal { instance, terminal });
                    }
                }
            }
            for &(a, b) in block.shorts(index) {
                for terminal in [a, b] {
                    if terminal >= first_flow {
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
        for &instance in instances {
            placed[instance] = Some(group);
        }
        Ok(Self {
            block,
            instances: instances.to_vec(),
            terminals,
            lanes,
            nodes,
            slots,
        })
    }

    /// The block's limiters applied to the solution's voltages in
    /// `present`, `[terminal][instance]`, against the expansion point
    /// `expansion`: the limited voltages replace `present`, and the result
    /// says whether any limiter changed a voltage.
    pub fn limit(&self, present: &mut [f64], expansion: &[f64]) -> bool {
        apply_limiters(self.block.limiters(), self.lanes, present, expansion)
    }

    /// The terminals before the first flow.
    pub fn first_flow(&self) -> usize {
        self.terminals - self.block.flows()
    }

    /// Marks in `flows`, one entry per unknown, those that are flows of this
    /// block's instances.
    pub fn mark_flows(&self, flows: &mut [bool]) {
        for lane in 0..self.lanes {
            for terminal in self.first_flow()..self.terminals {
                flows[self.node(lane, terminal) as usize] = true;
            }
        }
    }

    /// The slot of `A[t_row][t_col]` of `lane`.
    pub fn slot(&self, lane: usize, row: usize, col: usize) -> u32 {
        self.slots[(lane * self.terminals + row) * self.terminals + col]
    }

    /// The circuit unknown of `terminal` of `lane`, [`NO_SLOT`] for the ground.
    pub fn node(&self, lane: usize, terminal: usize) -> u32 {
        self.nodes[lane * self.terminals + terminal]
    }
}

/// How many terminals and linear elements connect to each unknown.
fn connections(assembly: &Assembly) -> Vec<usize> {
    let mut uses = vec![0; assembly.dimension()];
    let nonlinear = &assembly.nonlinear;
    for instance in 0..nonlinear.len() {
        for &node in nonlinear.terminals(instance) {
            if node != NO_SLOT {
                uses[node as usize] += 1;
            }
        }
    }
    // A linear element other than a current source writes a matrix entry in
    // the row or the column of each node it touches, shared with no
    // nonlinear instance's own pair unless it joins the same two nodes, in
    // which case it uses each of them too. Count it from its stamp.
    let mut matrix: Matrix<f64> = assembly.matrix();
    matrix.clear();
    assembly.stamp_dc_passives(&mut matrix);
    assembly.stamp_controlled(&mut matrix);
    let ones = vec![1.0; assembly.voltage_sources.len()];
    assembly
        .voltage_sources
        .stamp_scaled(&ones, 1.0, &mut matrix);
    let values = matrix.values();
    for (row, col, slot) in matrix.pattern().entries() {
        if values[slot as usize] != 0.0 {
            uses[row as usize] += 1;
            uses[col as usize] += 1;
        }
    }
    let capacitors = assembly.capacitors.current.iter().map(|s| [s.p, s.m]);
    let sources = assembly.current_sources.slots.iter().map(|s| [s.p, s.m]);
    for node in capacitors.chain(sources).flatten() {
        if node != NO_SLOT {
            uses[node as usize] += 1;
        }
    }
    uses
}

/// Reads every instance's terminal voltages out of the solution into the
/// `[terminal][instance]` layout; the ground reads as zero.
pub(crate) fn gather(x: &[f64], nodes: &[u32], terminals: usize, lanes: usize, out: &mut [f64]) {
    for lane in 0..lanes {
        for terminal in 0..terminals {
            out[terminal * lanes + lane] = match nodes[lane * terminals + terminal] {
                NO_SLOT => 0.0,
                node => x[node as usize],
            };
        }
    }
}

/// The rounding in the residual of a time integral's equation at the
/// expansion point `v`: its terms, `G_ij v_j`, cancel at the solution and
/// have the integrand's units and size, which a current tolerance says
/// nothing about.
pub(crate) fn rounding_floor(output: &Linearized, v: &[f64], row: usize, lane: usize) -> f64 {
    let terms: f64 = (0..output.terminals())
        .map(|col| (output.conductance(row, col, lane) * v[col * output.lanes() + lane]).abs())
        .sum();
    ROUNDINGS * f64::EPSILON * terms
}

/// The roundings of its largest terms a residual is allowed.
const ROUNDINGS: f64 = 64.0;

/// The largest voltage move, in units of the machine epsilon of the
/// voltage, that [`current_rounding`] takes for rounding: the voltage, its
/// difference from the accepted point, the product and the update each
/// round once.
const VOLTAGE_ROUNDING: f64 = 4.0;

/// How far the tangent `output` moves the current into `row` of instance
/// `lane` through the voltages that moved from `expansion` to `present`,
/// both `[terminal][instance]`, by no more than their own rounding. No
/// iterate resolves the current more finely, so the current test adds this
/// to its absolute tolerance. It matters where a conductance is very large,
/// such as the companion `a0 C` of a node with a long time constant under a
/// short step.
///
/// The moves are summed with their signs: opposite conductances on
/// voltages that move together cancel, and a voltage that did not move
/// adds nothing, so neither widens the tolerance.
fn current_rounding(
    output: &Linearized,
    present: &[f64],
    expansion: &[f64],
    row: usize,
    lane: usize,
) -> f64 {
    let lanes = output.lanes();
    let moved: f64 = (0..output.terminals())
        .map(|col| {
            let index = col * lanes + lane;
            let step = present[index] - expansion[index];
            if step.abs() <= VOLTAGE_ROUNDING * f64::EPSILON * present[index].abs() {
                output.conductance(row, col, lane) * step
            } else {
                0.0
            }
        })
        .sum();
    // A sum that overflows says nothing about rounding.
    if moved.is_finite() {
        moved.abs()
    } else {
        0.0
    }
}

/// Check how far the old tangent `output` moves each current from the
/// expansion point `expansion` to the candidate `present`, both
/// `[terminal][instance]`: the prediction is saved to `predicted` for
/// comparison with the device evaluation at the candidate, along with the
/// current's [`current_rounding`] in `rounding`, and the result
/// says whether every current is within tolerance of the one before.
/// Each current is weighed against its own entry of `absolute`.
pub(crate) fn predict_currents(
    output: &Linearized,
    present: &[f64],
    expansion: &[f64],
    predicted: &mut [f64],
    rounding: &mut [f64],
    options: &super::operating_point::Options,
    absolute: &[f64],
) -> bool {
    let (terminals, lanes) = (output.terminals(), output.lanes());
    for lane in 0..lanes {
        for row in 0..terminals {
            let old = output.current(row, lane);
            let mut current = old;
            for col in 0..terminals {
                let index = col * lanes + lane;
                current += output.conductance(row, col, lane) * (present[index] - expansion[index]);
            }
            predicted[row * lanes + lane] = current;
            let noise = current_rounding(output, present, expansion, row, lane);
            rounding[row * lanes + lane] = noise;
            let absolute = absolute[row * lanes + lane] + noise;
            if !super::tolerance::within(current, old, options.reltol, absolute) {
                return false;
            }
        }
    }
    true
}
