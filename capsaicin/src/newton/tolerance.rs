//! The convergence criterion of the Newton iteration.
//!
//! A quantity has converged when its last update is within a relative
//! tolerance of its own magnitude, with an absolute floor for magnitudes
//! near zero. The oracle states the same criterion for its node voltages
//! and its nonlinear branch currents (ngspice-47 manual, section 1.4), with
//! `reltol`, `vntol` and `abstol` the tolerances.

/// `true` when `new` differs from `old` by at most
/// `relative * max(|new|, |old|) + absolute`. A value that is not finite
/// never passes.
pub fn within(new: f64, old: f64, relative: f64, absolute: f64) -> bool {
    new.is_finite()
        && old.is_finite()
        && relative.is_finite()
        && absolute.is_finite()
        && (new - old).abs() <= relative * new.abs().max(old.abs()) + absolute
}
