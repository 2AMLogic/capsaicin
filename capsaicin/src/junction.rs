//! The junction laws the diode and the bipolar transistor share: the thermal
//! voltage, the depletion charge and the temperature law of a junction
//! potential.

/// CODATA 2014, the constants the oracle's junctions agree with.
pub(crate) const BOLTZMANN: f64 = 1.38064852e-23;
pub(crate) const CHARGE: f64 = 1.6021766208e-19;
pub(crate) const KELVIN_OFFSET: f64 = 273.15;
/// The reference temperature of the junction potential laws, kelvin.
pub(crate) const REFERENCE: f64 = 300.15;
/// The band gap at [`REFERENCE`], eV.
pub(crate) const REFERENCE_GAP: f64 = 1.1150877;
pub(crate) fn thermal(kelvin: f64) -> f64 {
    BOLTZMANN * kelvin / CHARGE
}

/// A depletion capacitance: `capacitance` at zero bias, junction potential
/// `potential`, grading `grading`, linearised above `fc * potential`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Depletion {
    pub capacitance: f64,
    pub potential: f64,
    pub grading: f64,
    pub fc: f64,
}

impl Depletion {
    /// The charge and the capacitance at `v` (eqs. 7.4 and 7.5, the charge
    /// their integral from zero).
    pub fn evaluate(&self, v: f64) -> (f64, f64) {
        let Self {
            capacitance: c0,
            potential: vj,
            grading: m,
            fc,
        } = *self;
        if c0 == 0.0 {
            return (0.0, 0.0);
        }
        let knee = fc * vj;
        if v < knee {
            let arg = 1.0 - v / vj;
            let power = arg.powf(-m);
            (c0 * vj * (1.0 - arg * power) / (1.0 - m), c0 * power)
        } else {
            let f1 = vj * (1.0 - (1.0 - fc).powf(1.0 - m)) / (1.0 - m);
            let f2 = (1.0 - fc).powf(1.0 + m);
            let f3 = 1.0 - fc * (1.0 + m);
            let charge = f1 + (f3 * (v - knee) + m / (2.0 * vj) * (v * v - knee * knee)) / f2;
            (c0 * charge, c0 / f2 * (f3 + m * v / vj))
        }
    }
}

/// The junction potential and capacitance factor of `tlevc = 0`: the
/// manual's eq. 7.12 carried from [`REFERENCE`], with the value at [`REFERENCE`]
/// found by inverting it from `tnom`.
pub(crate) struct Potential {
    pub tnom: f64,
    pub kelvin: f64,
    /// The band gap at 0 K that `gap1` and `gap2` lower, eV.
    pub gap_at_zero: f64,
    pub gap1: f64,
    pub gap2: f64,
}

impl Potential {
    fn shift(&self, t: f64) -> f64 {
        let gap = self.gap_at_zero - self.gap1 * t * t / (t + self.gap2);
        -2.0 * thermal(t)
            * (1.5 * (t / REFERENCE).ln()
                + CHARGE
                    * (REFERENCE_GAP / (BOLTZMANN * (REFERENCE + REFERENCE))
                        - gap / (2.0 * BOLTZMANN * t)))
    }

    /// The potential at the instance's temperature and the factor on the
    /// capacitance.
    pub fn apply(&self, potential: f64, grading: f64) -> (f64, f64) {
        let reference = (potential - self.shift(self.tnom)) / (self.tnom / REFERENCE);
        let at = reference * self.kelvin / REFERENCE + self.shift(self.kelvin);
        let factor =
            |t: f64, v: f64| 1.0 + grading * (4.0e-4 * (t - REFERENCE) - (v / reference - 1.0));
        (at, factor(self.kelvin, at) / factor(self.tnom, potential))
    }
}
