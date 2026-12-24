//! Toy device models for the Verilog-A route study.
//!
//! These models are written here for the measurement in
//! `docs/verilog-a.md`. They are not compact models, are derived from no
//! published model code, and make no claim against the ngspice oracle.
//! Their job is to carry a known amount of arithmetic and transcendental
//! calls through the evaluation forms in [`super::modes`].

/// Thermal voltage at 300 K, in volts.
pub const VT: f64 = 0.025_85;

/// A linear resistor: the floor for what one evaluation can cost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resistor {
    /// Resistance in ohms.
    pub r: f64,
}

/// Resistor parameters after one-time preparation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResistorParams {
    /// Conductance `1 / r` in siemens.
    pub g: f64,
}

/// Resistor terminal quantities.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResistorIn {
    /// Voltage across the resistor, in volts.
    pub v: f64,
}

/// Resistor current and its derivative.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResistorOut {
    /// Current in amperes.
    pub i: f64,
    /// Derivative of the current with respect to the voltage, in siemens.
    pub g: f64,
}

impl Resistor {
    /// The per-instance parameters a simulator computes once at setup.
    pub fn prepare(&self) -> ResistorParams {
        ResistorParams { g: 1.0 / self.r }
    }
}

/// `i = v / r`, by way of the prepared conductance.
#[inline(always)]
pub fn resistor_core(p: &ResistorParams, i: &ResistorIn) -> ResistorOut {
    ResistorOut {
        i: i.v * p.g,
        g: p.g,
    }
}

/// Floor on `phi - vbs`, in volts.
const PHI_FLOOR: f64 = 0.05;

/// Half-width of the smooth minimum that joins triode and saturation, in volts.
const SMOOTH_MIN: f64 = 0.04;

/// Toy n-MOSFET parameters as a netlist gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToyMosfet {
    /// Zero-bias threshold, in volts.
    pub vt0: f64,
    /// Transconductance, in A/V^2.
    pub kp: f64,
    /// Body-effect coefficient, in V^0.5.
    pub gamma: f64,
    /// Surface potential, in volts.
    pub phi: f64,
    /// Channel-length modulation, in 1/V.
    pub lam: f64,
    /// Width, in metres.
    pub w: f64,
    /// Length, in metres.
    pub l: f64,
    /// Subthreshold coefficient.
    pub n: f64,
}

/// Toy n-MOSFET parameters after one-time preparation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MosfetParams {
    /// `kp * w / l`, in A/V^2.
    pub k: f64,
    /// Zero-bias threshold, in volts.
    pub vt0: f64,
    /// Body-effect coefficient, in V^0.5.
    pub gamma: f64,
    /// `sqrt(phi)`, in V^0.5.
    pub sqrt_phi: f64,
    /// Surface potential, in volts.
    pub phi: f64,
    /// Channel-length modulation, in 1/V.
    pub lam: f64,
    /// `n * vt`, in volts.
    pub n_vt: f64,
}

/// Toy n-MOSFET terminal quantities.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MosfetIn {
    /// Gate-source voltage, in volts.
    pub vgs: f64,
    /// Drain-source voltage, in volts.
    pub vds: f64,
    /// Bulk-source voltage, in volts.
    pub vbs: f64,
}

/// Toy n-MOSFET drain current and its derivatives.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MosfetOut {
    /// Drain current, in amperes.
    pub id: f64,
    /// `d(id) / d(vgs)`, in siemens.
    pub gm: f64,
    /// `d(id) / d(vds)`, in siemens.
    pub gds: f64,
    /// `d(id) / d(vbs)`, in siemens.
    pub gmb: f64,
}

impl ToyMosfet {
    /// The per-instance parameters a simulator computes once at setup.
    pub fn prepare(&self) -> MosfetParams {
        MosfetParams {
            k: self.kp * self.w / self.l,
            vt0: self.vt0,
            gamma: self.gamma,
            sqrt_phi: self.phi.sqrt(),
            phi: self.phi,
            lam: self.lam,
            n_vt: self.n * VT,
        }
    }
}

/// Toy n-MOSFET: a threshold with body effect, an overdrive `s`, a smooth
/// minimum of `s` and `vds` for the triode-saturation join, and
/// channel-length modulation. `SMOOTH` makes `s` a softplus of the
/// overdrive, which adds one `exp` and one `ln_1p` and gives a subthreshold
/// tail; without it `s` is the hard maximum of the overdrive and zero.
#[inline(always)]
pub fn mosfet_core<const SMOOTH: bool>(p: &MosfetParams, i: &MosfetIn) -> MosfetOut {
    let x = p.phi - i.vbs;
    let sx = x.max(PHI_FLOOR).sqrt();
    let dvth = if x > PHI_FLOOR {
        -p.gamma / (2.0 * sx)
    } else {
        0.0
    };
    let vth = p.vt0 + p.gamma * (sx - p.sqrt_phi);
    let u = i.vgs - vth;
    let (s, ds) = if SMOOTH {
        let e = (u / p.n_vt).exp();
        (p.n_vt * e.ln_1p(), e / (1.0 + e))
    } else if u > 0.0 {
        (u, 1.0)
    } else {
        (0.0, 0.0)
    };
    let d = s - i.vds;
    let q = (d * d + SMOOTH_MIN * SMOOTH_MIN).sqrt();
    let m = 0.5 * (s + i.vds - q);
    let ms = 0.5 * (1.0 - d / q);
    let mv = 1.0 - ms;
    let c = 1.0 + p.lam * i.vds;
    let g = s * m - 0.5 * m * m;
    let gs = m + (s - m) * ms;
    let gv = (s - m) * mv;
    let kc = p.k * c;
    MosfetOut {
        id: kc * g,
        gm: kc * gs * ds,
        gds: p.k * (p.lam * g + c * gv),
        gmb: kc * gs * ds * (-dvth),
    }
}
