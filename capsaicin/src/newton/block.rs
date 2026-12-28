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

use super::limiting::{fet, junction};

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
pub struct Charges(Linearized);

impl Charges {
    /// A zeroed output for a block of `terminals` terminals and `lanes`
    /// instances.
    pub fn new(terminals: usize, lanes: usize) -> Self {
        Self(Linearized::new(terminals, lanes))
    }

    /// Sets every charge and capacitance to zero.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The number of terminals.
    pub fn terminals(&self) -> usize {
        self.0.terminals()
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.0.lanes()
    }

    /// The charge into `terminal` of instance `lane`, in coulombs.
    pub fn charge(&self, terminal: usize, lane: usize) -> f64 {
        self.0.current(terminal, lane)
    }

    /// Sets the charge into `terminal` of instance `lane`.
    pub fn set_charge(&mut self, terminal: usize, lane: usize, charge: f64) {
        self.0.set_current(terminal, lane, charge);
    }

    /// `true` when every charge and capacitance of instance `lane` is
    /// finite.
    pub fn is_finite(&self, lane: usize) -> bool {
        self.0.is_finite(lane)
    }

    /// The capacitance `dQ_i / dV_j` of instance `lane`, for the charge
    /// into terminal `into` with respect to the voltage of terminal
    /// `with_respect_to`, in farads.
    pub fn capacitance(&self, into: usize, with_respect_to: usize, lane: usize) -> f64 {
        self.0.conductance(into, with_respect_to, lane)
    }

    /// See [`capacitance`](Self::capacitance).
    pub fn set_capacitance(
        &mut self,
        into: usize,
        with_respect_to: usize,
        lane: usize,
        capacitance: f64,
    ) {
        self.0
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
            _ => false,
        }
    }

    /// The number of instances the limiter has parameters for.
    pub fn lanes(&self) -> usize {
        match self {
            Self::Junction { vt, .. } => vt.len(),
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
            _ => None,
        }
    }

    /// The limited voltage of `lane`.
    pub(crate) fn limit(&self, lane: usize, vnew: f64, vold: f64) -> f64 {
        match self {
            Self::Junction { vt, vcrit, .. } => junction(vnew, vold, vt[lane], vcrit[lane]),
            Self::Fet { reference, .. } => fet(vnew, vold, reference[lane]),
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
    /// the circuit's gmin, raised while gmin stepping runs.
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
