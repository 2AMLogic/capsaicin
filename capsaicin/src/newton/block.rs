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
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized);
}
